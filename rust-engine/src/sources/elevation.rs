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

pub fn fetch_elevation_grid(
    client: &Client,
    geo: &GeoTransform,
    zoom: u32,
    cache_dir: Option<&Path>,
) -> Result<Vec<f64>, String> {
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

    // Download DEM tiles concurrently (up to 6 worker threads) with retries;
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
                    let url = format!(
                        "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{eff_z}/{tx}/{ty}.png"
                    );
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
                            for attempt in 0..3 {
                                match cli.get(&url).send() {
                                    Ok(resp) if resp.status().is_success() => match resp.bytes() {
                                        Ok(b) if b.len() > 64 => {
                                            fetched = Some(b.to_vec());
                                            break;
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
                                if attempt < 2 {
                                    std::thread::sleep(std::time::Duration::from_millis(
                                        250 * (attempt as u64 + 1),
                                    ));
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
        return Err(if last_err.is_empty() {
            "All DEM tiles failed to download".to_string()
        } else {
            last_err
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
    Ok(grid)
}
