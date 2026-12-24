use crate::geo::{latlon_to_tile_f64, GeoTransform};
use image::RgbImage;
use reqwest::blocking::Client;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Decode AWS Terrarium RGB pixel to elevation in meters:
/// elevation = (R * 256 + G + B / 256) - 32768
#[inline]
fn decode_terrarium(r: u8, g: u8, b: u8) -> f64 {
    (r as f64 * 256.0 + g as f64 + b as f64 / 256.0) - 32768.0
}

const TERRARIUM_MIRRORS: &[&str] = &[
    "https://elevation-tiles-prod.s3.amazonaws.com/terrarium",
    "https://s3.amazonaws.com/elevation-tiles-prod/terrarium",
];

/// Fallback keyless DEM via Open-Meteo (Copernicus/SRTM 30-90m) when AWS S3 is blocked/unreachable.
fn fetch_elevation_open_meteo(client: &Client, geo: &GeoTransform) -> Result<Vec<f64>, String> {
    let gs_x = 18usize.min(geo.width.max(4));
    let gs_z = 18usize.min(geo.length.max(4));
    let total = gs_x * gs_z;
    let mut lats = Vec::with_capacity(total);
    let mut lons = Vec::with_capacity(total);
    for gz in 0..gs_z {
        let wz = (gz as f64 / (gs_z - 1).max(1) as f64) * (geo.length.saturating_sub(1) as f64);
        for gx in 0..gs_x {
            let wx = (gx as f64 / (gs_x - 1).max(1) as f64) * (geo.width.saturating_sub(1) as f64);
            let (lat, lon) = geo.xz_to_latlon(wx, wz);
            lats.push(lat);
            lons.push(lon);
        }
    }

    let mut samples = vec![0.0f64; total];
    let mut got_any = false;
    // Open-Meteo supports up to 100 coordinates per GET request
    for chunk_start in (0..total).step_by(90) {
        let end = (chunk_start + 90).min(total);
        let lat_str = lats[chunk_start..end]
            .iter()
            .map(|v| format!("{v:.5}"))
            .collect::<Vec<_>>()
            .join(",");
        let lon_str = lons[chunk_start..end]
            .iter()
            .map(|v| format!("{v:.5}"))
            .collect::<Vec<_>>()
            .join(",");
        let url = format!(
            "https://api.open-meteo.com/v1/elevation?latitude={lat_str}&longitude={lon_str}"
        );
        let mut last_err = String::new();
        let mut ok_chunk = false;
        for attempt in 0..2 {
            match client.get(&url).send() {
                Ok(resp) if resp.status().is_success() => {
                    match resp.json::<serde_json::Value>() {
                        Ok(val) => {
                            if let Some(arr) = val.get("elevation").and_then(|v| v.as_array()) {
                                for (i, item) in arr.iter().enumerate() {
                                    if chunk_start + i < total {
                                        if let Some(h) = item.as_f64() {
                                            samples[chunk_start + i] = h;
                                            got_any = true;
                                        }
                                    }
                                }
                                ok_chunk = true;
                                break;
                            }
                            last_err = "Open-Meteo response missing 'elevation' array".to_string();
                        }
                        Err(e) => last_err = format!("Open-Meteo JSON error: {e}"),
                    }
                }
                Ok(resp) => last_err = format!("Open-Meteo HTTP {}", resp.status()),
                Err(e) => last_err = format!("Open-Meteo request failed: {e}"),
            }
            if attempt == 0 {
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
        if !ok_chunk && !got_any {
            return Err(last_err);
        }
    }

    if !got_any {
        return Err("Open-Meteo returned no elevation samples".to_string());
    }

    Ok(bilinear_upsample(&samples, gs_x, gs_z, geo.width, geo.length))
}

/// Secondary fallback keyless DEM via OpenTopoData SRTM90m (single 10x10 batch = 100 points).
fn fetch_elevation_opentopodata(client: &Client, geo: &GeoTransform) -> Result<Vec<f64>, String> {
    let gs_x = 10usize.min(geo.width.max(4));
    let gs_z = 10usize.min(geo.length.max(4));
    let mut locs = Vec::with_capacity(gs_x * gs_z);
    for gz in 0..gs_z {
        let wz = (gz as f64 / (gs_z - 1).max(1) as f64) * (geo.length.saturating_sub(1) as f64);
        for gx in 0..gs_x {
            let wx = (gx as f64 / (gs_x - 1).max(1) as f64) * (geo.width.saturating_sub(1) as f64);
            let (lat, lon) = geo.xz_to_latlon(wx, wz);
            locs.push(format!("{lat:.5},{lon:.5}"));
        }
    }
    let url = format!(
        "https://api.opentopodata.org/v1/srtm90m?locations={}",
        locs.join("|")
    );
    let resp = client
        .get(&url)
        .send()
        .map_err(|e| format!("OpenTopoData request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("OpenTopoData HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .map_err(|e| format!("OpenTopoData JSON error: {e}"))?;
    let results = val
        .get("results")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "OpenTopoData response missing 'results'".to_string())?;
    if results.is_empty() {
        return Err("OpenTopoData returned empty results".to_string());
    }
    let mut samples = vec![0.0f64; gs_x * gs_z];
    let mut valid_sum = 0.0;
    let mut valid_cnt = 0usize;
    for (i, item) in results.iter().enumerate() {
        if i >= samples.len() {
            break;
        }
        if let Some(h) = item.get("elevation").and_then(|v| v.as_f64()) {
            samples[i] = h;
            valid_sum += h;
            valid_cnt += 1;
        }
    }
    if valid_cnt == 0 {
        return Err("OpenTopoData returned null elevations".to_string());
    }
    let total_samples = samples.len();
    let avg = valid_sum / valid_cnt as f64;
    for v in &mut samples {
        if *v == 0.0 && valid_cnt < total_samples {
            *v = avg;
        }
    }
    Ok(bilinear_upsample(&samples, gs_x, gs_z, geo.width, geo.length))
}

fn bilinear_upsample(
    src: &[f64],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
) -> Vec<f64> {
    let mut out = vec![0.0f64; dw * dh];
    let sx_max = (sw.saturating_sub(1)) as f64;
    let sz_max = (sh.saturating_sub(1)) as f64;
    let dx_max = (dw.saturating_sub(1)).max(1) as f64;
    let dz_max = (dh.saturating_sub(1)).max(1) as f64;

    for z in 0..dh {
        let fz = (z as f64 / dz_max) * sz_max;
        let z0 = fz.floor() as usize;
        let z1 = (z0 + 1).min(sh - 1);
        let tz = fz - z0 as f64;
        for x in 0..dw {
            let fx = (x as f64 / dx_max) * sx_max;
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(sw - 1);
            let tx = fx - x0 as f64;

            let h00 = src[z0 * sw + x0];
            let h10 = src[z0 * sw + x1];
            let h01 = src[z1 * sw + x0];
            let h11 = src[z1 * sw + x1];
            let h0 = h00 * (1.0 - tx) + h10 * tx;
            let h1 = h01 * (1.0 - tx) + h11 * tx;
            out[z * dw + x] = h0 * (1.0 - tz) + h1 * tz;
        }
    }
    out
}

pub fn fetch_elevation_grid(
    client: &Client,
    geo: &GeoTransform,
    zoom: u32,
    cache_dir: Option<&Path>,
) -> Result<(Vec<f64>, &'static str), String> {
    // Choose optimal DEM zoom for the horizontal scale so huge maps don't blow tile limits
    // AWS Terrarium pixel size at equator is ~156543 / (2^z * 256) ≈ 611.5 / 2^z meters/px
    let mid_lat_rad = ((geo.bbox.south + geo.bbox.north) * 0.5).to_radians();
    let cos_lat = mid_lat_rad.cos().max(0.2);
    let ideal_z = (611.5 * cos_lat / geo.scale_meters_per_block.max(0.25))
        .log2()
        .ceil() as i32;
    let mut eff_z = zoom.min(ideal_z.clamp(8, 15) as u32 + 1).clamp(8, 15);

    let tile_bounds = |z: u32| -> (i32, i32, i32, i32, usize) {
        let (tx0, ty0) = latlon_to_tile_f64(geo.bbox.north, geo.bbox.west, z);
        let (tx1, ty1) = latlon_to_tile_f64(geo.bbox.south, geo.bbox.east, z);
        let min_tx = tx0.min(tx1).floor() as i32;
        let max_tx = tx0.max(tx1).floor() as i32;
        let min_ty = ty0.min(ty1).floor() as i32;
        let max_ty = ty0.max(ty1).floor() as i32;
        let count = ((max_tx - min_tx + 1) as usize).saturating_mul((max_ty - min_ty + 1) as usize);
        (min_tx, max_tx, min_ty, max_ty, count)
    };

    let (mut min_tx, mut max_tx, mut min_ty, mut max_ty, mut tile_count) = tile_bounds(eff_z);
    while tile_count > 64 && eff_z > 8 {
        eff_z -= 1;
        let b = tile_bounds(eff_z);
        min_tx = b.0;
        max_tx = b.1;
        min_ty = b.2;
        max_ty = b.3;
        tile_count = b.4;
    }

    let mut coords: Vec<(i32, i32)> = Vec::with_capacity(tile_count);
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            coords.push((tx, ty));
        }
    }

    // Download DEM tiles concurrently (up to 6 worker threads) across BOTH S3 mirror hosts;
    // NEVER abort the entire relief grid if a single tile times out or fails!
    let worker_count = coords.len().clamp(1, 6);
    let chunk_size = (coords.len() + worker_count - 1) / worker_count;
    let mut tiles: HashMap<(i32, i32), RgbImage> = HashMap::new();
    let mut last_err = String::new();

    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for batch in coords.chunks(chunk_size) {
            let cli = client.clone();
            handles.push(scope.spawn(move || {
                let mut local_ok: Vec<((i32, i32), RgbImage)> = Vec::new();
                let mut local_err = String::new();
                for &(tx, ty) in batch {
                    let cached_path = cache_dir.map(|d| d.join(format!("dem_{eff_z}_{tx}_{ty}.png")));

                    let bytes = cached_path.as_ref().and_then(|p| {
                        if p.exists() {
                            fs::read(p).ok().filter(|b| b.len() > 64)
                        } else {
                            None
                        }
                    });

                    let raw = match bytes {
                        Some(b) => Some(b),
                        None => {
                            let mut fetched = None;
                            'mirrors: for base in TERRARIUM_MIRRORS {
                                let url = format!("{base}/{eff_z}/{tx}/{ty}.png");
                                for attempt in 0..2 {
                                    match cli.get(&url).send() {
                                        Ok(resp) if resp.status().is_success() => match resp.bytes() {
                                            Ok(b) if b.len() > 64 => {
                                                fetched = Some(b.to_vec());
                                                break 'mirrors;
                                            }
                                            Ok(_) => local_err = format!("Empty DEM tile {url}"),
                                            Err(e) => local_err = e.to_string(),
                                        },
                                        Ok(resp) => {
                                            local_err = format!("DEM HTTP {} for {url}", resp.status())
                                        }
                                        Err(e) => {
                                            local_err = format!("DEM fetch failed ({url}): {e}")
                                        }
                                    }
                                    if attempt == 0 {
                                        std::thread::sleep(std::time::Duration::from_millis(220));
                                    }
                                }
                            }
                            if let Some(ref b) = fetched {
                                if let Some(ref p) = cached_path {
                                    if let Some(parent) = p.parent() {
                                        fs::create_dir_all(parent).ok();
                                    }
                                    fs::write(p, b).ok();
                                }
                            }
                            fetched
                        }
                    };

                    if let Some(b) = raw {
                        match image::load_from_memory(&b) {
                            Ok(img) => local_ok.push(((tx, ty), img.to_rgb8())),
                            Err(e) => local_err = format!("Failed to decode DEM PNG: {e}"),
                        }
                    }
                }
                (local_ok, local_err)
            }));
        }

        for h in handles {
            if let Ok((local_ok, local_err)) = h.join() {
                for (k, v) in local_ok {
                    tiles.insert(k, v);
                }
                if !local_err.is_empty() {
                    last_err = local_err;
                }
            }
        }
    });

    if tiles.is_empty() {
        // Automatic multi-provider fallback when AWS S3 is blocked or down!
        if let Ok(grid) = fetch_elevation_open_meteo(client, geo) {
            return Ok((grid, "Open-Meteo DEM"));
        }
        if let Ok(grid) = fetch_elevation_opentopodata(client, geo) {
            return Ok((grid, "OpenTopoData SRTM90m"));
        }
        return Err(if last_err.is_empty() {
            "All DEM providers failed (AWS Terrarium, Open-Meteo, OpenTopoData)".to_string()
        } else {
            format!("{last_err} | fallback DEM providers also unreachable")
        });
    }

    let sample = |fx: f64, fy: f64| -> Option<f64> {
        let tx = fx.floor() as i32;
        let ty = fy.floor() as i32;
        let img = tiles.get(&(tx, ty))?;
        let px = ((fx - tx as f64) * 256.0).clamp(0.0, 255.0);
        let py = ((fy - ty as f64) * 256.0).clamp(0.0, 255.0);
        let x0 = px.floor() as u32;
        let y0 = py.floor() as u32;
        let x1 = (x0 + 1).min(255);
        let y1 = (y0 + 1).min(255);
        let dx = px - x0 as f64;
        let dy = py - y0 as f64;

        let p00 = img.get_pixel(x0, y0);
        let p10 = img.get_pixel(x1, y0);
        let p01 = img.get_pixel(x0, y1);
        let p11 = img.get_pixel(x1, y1);

        let h00 = decode_terrarium(p00[0], p00[1], p00[2]);
        let h10 = decode_terrarium(p10[0], p10[1], p10[2]);
        let h01 = decode_terrarium(p01[0], p01[1], p01[2]);
        let h11 = decode_terrarium(p11[0], p11[1], p11[2]);

        let h0 = h00 * (1.0 - dx) + h10 * dx;
        let h1 = h01 * (1.0 - dx) + h11 * dx;
        Some(h0 * (1.0 - dy) + h1 * dy)
    };

    // Fallback average elevation in case a partial tile was unavailable
    let mut sum_sample = 0.0;
    let mut cnt_sample = 0usize;
    for img in tiles.values() {
        for sy in [64u32, 128, 192] {
            for sx in [64u32, 128, 192] {
                let p = img.get_pixel(sx, sy);
                let v = decode_terrarium(p[0], p[1], p[2]);
                if v.is_finite() && v > -1000.0 && v < 9000.0 {
                    sum_sample += v;
                    cnt_sample += 1;
                }
            }
        }
    }
    let avg_elev = if cnt_sample > 0 {
        sum_sample / cnt_sample as f64
    } else {
        0.0
    };

    let mut grid = vec![avg_elev; geo.width * geo.length];
    for z_idx in 0..geo.length {
        for x_idx in 0..geo.width {
            let (lat, lon) = geo.xz_to_latlon(x_idx as f64, z_idx as f64);
            let (ftx, fty) = latlon_to_tile_f64(lat, lon, eff_z);
            grid[z_idx * geo.width + x_idx] = sample(ftx, fty).unwrap_or(avg_elev);
        }
    }
    Ok((grid, "AWS Terrarium DEM"))
}
