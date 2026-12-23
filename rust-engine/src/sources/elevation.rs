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
    let z = zoom.clamp(8, 15);
    let (tx0, ty0) = latlon_to_tile_f64(geo.bbox.north, geo.bbox.west, z);
    let (tx1, ty1) = latlon_to_tile_f64(geo.bbox.south, geo.bbox.east, z);

    let min_tx = tx0.min(tx1).floor() as i32;
    let max_tx = tx0.max(tx1).floor() as i32;
    let min_ty = ty0.min(ty1).floor() as i32;
    let max_ty = ty0.max(ty1).floor() as i32;

    // Protect against accidentally requesting hundreds of tiles (raised for 4096x4096 maps)
    let tile_count = ((max_tx - min_tx + 1) * (max_ty - min_ty + 1)).max(0) as usize;
    let eff_z = if tile_count > 100 { z.saturating_sub(2).max(8) } else if tile_count > 64 { z.saturating_sub(1).max(8) } else { z };

    let (tx0, ty0) = latlon_to_tile_f64(geo.bbox.north, geo.bbox.west, eff_z);
    let (tx1, ty1) = latlon_to_tile_f64(geo.bbox.south, geo.bbox.east, eff_z);
    let min_tx = tx0.min(tx1).floor() as i32;
    let max_tx = tx0.max(tx1).floor() as i32;
    let min_ty = ty0.min(ty1).floor() as i32;
    let max_ty = ty0.max(ty1).floor() as i32;

    let mut tiles: HashMap<(i32, i32), RgbImage> = HashMap::new();
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let url = format!(
                "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{eff_z}/{tx}/{ty}.png"
            );
            let cached_path = cache_dir.map(|d| d.join(format!("dem_{eff_z}_{tx}_{ty}.png")));

            let bytes = if let Some(ref p) = cached_path {
                if p.exists() {
                    fs::read(p).ok()
                } else {
                    None
                }
            } else {
                None
            };

            let raw = match bytes {
                Some(b) => b,
                None => {
                    let mut last_err = String::new();
                    let mut fetched = None;
                    for attempt in 0..2 {
                        match client.get(&url).send() {
                            Ok(resp) if resp.status().is_success() => {
                                match resp.bytes() {
                                    Ok(b) => {
                                        fetched = Some(b.to_vec());
                                        break;
                                    }
                                    Err(e) => last_err = e.to_string(),
                                }
                            }
                            Ok(resp) => last_err = format!("DEM HTTP {} for {url}", resp.status()),
                            Err(e) => last_err = format!("DEM fetch failed ({url}): {e}"),
                        }
                        if attempt == 0 {
                            std::thread::sleep(std::time::Duration::from_millis(300));
                        }
                    }
                    let b = fetched.ok_or(last_err)?;
                    if let Some(ref p) = cached_path {
                        if let Some(parent) = p.parent() {
                            fs::create_dir_all(parent).ok();
                        }
                        fs::write(p, &b).ok();
                    }
                    b
                }
            };

            let img = image::load_from_memory(&raw)
                .map_err(|e| format!("Failed to decode DEM PNG: {e}"))?
                .to_rgb8();
            tiles.insert((tx, ty), img);
        }
    }

    let sample = |fx: f64, fy: f64| -> f64 {
        let tx = fx.floor() as i32;
        let ty = fy.floor() as i32;
        let img = match tiles.get(&(tx, ty)) {
            Some(i) => i,
            None => return 0.0,
        };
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
        h0 * (1.0 - dy) + h1 * dy
    };

    let mut grid = vec![0.0f64; geo.width * geo.length];
    for z_idx in 0..geo.length {
        for x_idx in 0..geo.width {
            let (lat, lon) = geo.xz_to_latlon(x_idx as f64, z_idx as f64);
            let (ftx, fty) = latlon_to_tile_f64(lat, lon, eff_z);
            grid[z_idx * geo.width + x_idx] = sample(ftx, fty);
        }
    }
    Ok(grid)
}
