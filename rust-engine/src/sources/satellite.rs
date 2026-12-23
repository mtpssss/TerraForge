use crate::geo::{latlon_to_tile_f64, GeoTransform};
use image::RgbImage;
use reqwest::blocking::Client;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Fetch ESRI World Imagery satellite RGB tiles and sample color for each (x, z) block column.
pub fn fetch_satellite_grid(
    client: &Client,
    geo: &GeoTransform,
    zoom: u32,
    cache_dir: Option<&Path>,
) -> Result<Vec<[u8; 3]>, String> {
    let mut z = zoom.clamp(12, 18);
    let (tx0, ty0) = latlon_to_tile_f64(geo.bbox.north, geo.bbox.west, z);
    let (tx1, ty1) = latlon_to_tile_f64(geo.bbox.south, geo.bbox.east, z);
    let mut min_tx = tx0.min(tx1).floor() as i32;
    let mut max_tx = tx0.max(tx1).floor() as i32;
    let mut min_ty = ty0.min(ty1).floor() as i32;
    let mut max_ty = ty0.max(ty1).floor() as i32;

    while ((max_tx - min_tx + 1) * (max_ty - min_ty + 1)) > 100 && z > 12 {
        z -= 1;
        let (tx0, ty0) = latlon_to_tile_f64(geo.bbox.north, geo.bbox.west, z);
        let (tx1, ty1) = latlon_to_tile_f64(geo.bbox.south, geo.bbox.east, z);
        min_tx = tx0.min(tx1).floor() as i32;
        max_tx = tx0.max(tx1).floor() as i32;
        min_ty = ty0.min(ty1).floor() as i32;
        max_ty = ty0.max(ty1).floor() as i32;
    }

    let mut tiles: HashMap<(i32, i32), RgbImage> = HashMap::new();
    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            let url = format!(
                "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{ty}/{tx}"
            );
            let cached_path = cache_dir.map(|d| d.join(format!("sat_{z}_{tx}_{ty}.jpg")));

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
                    let resp = match client.get(&url).send() {
                        Ok(r) if r.status().is_success() => r,
                        _ => continue,
                    };
                    let b = match resp.bytes() {
                        Ok(v) => v.to_vec(),
                        Err(_) => continue,
                    };
                    if let Some(ref p) = cached_path {
                        if let Some(parent) = p.parent() {
                            fs::create_dir_all(parent).ok();
                        }
                        fs::write(p, &b).ok();
                    }
                    b
                }
            };

            if let Ok(img) = image::load_from_memory(&raw) {
                tiles.insert((tx, ty), img.to_rgb8());
            }
        }
    }

    if tiles.is_empty() {
        return Err("No satellite tiles could be downloaded".to_string());
    }

    let mut grid = vec![[109u8, 153u8, 67u8]; geo.width * geo.length];
    for z_idx in 0..geo.length {
        for x_idx in 0..geo.width {
            let (lat, lon) = geo.xz_to_latlon(x_idx as f64, z_idx as f64);
            let (ftx, fty) = latlon_to_tile_f64(lat, lon, z);
            let tx = ftx.floor() as i32;
            let ty = fty.floor() as i32;
            if let Some(img) = tiles.get(&(tx, ty)) {
                let px = ((ftx - tx as f64) * 255.0).clamp(0.0, 255.0) as u32;
                let py = ((fty - ty as f64) * 255.0).clamp(0.0, 255.0) as u32;
                let p = img.get_pixel(px, py);
                grid[z_idx * geo.width + x_idx] = [p[0], p[1], p[2]];
            }
        }
    }
    Ok(grid)
}
