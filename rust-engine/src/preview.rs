use crate::palette::block_preview_rgb;
use crate::world::VoxelWorld;
use image::{ImageBuffer, Rgb};
use std::path::Path;

/// Render a shaded top-down Minecraft preview image (hillshade + ambient occlusion)
/// and optionally a 64x64 world icon.png.
pub fn render_preview(
    world: &VoxelWorld,
    preview_path: &Path,
    icon_path: Option<&Path>,
    max_dim: u32,
) -> Result<(), String> {
    let w = world.width as u32;
    let h = world.length as u32;
    if w == 0 || h == 0 {
        return Ok(());
    }

    let mut heights = vec![0i32; (w * h) as usize];
    let mut colors = vec![[0u8; 3]; (w * h) as usize];

    for z in 0..h {
        for x in 0..w {
            let (ty, bid) = world.highest_solid_y(x as i32, z as i32);
            let idx = (z * w + x) as usize;
            heights[idx] = ty;
            colors[idx] = block_preview_rgb(world.block_name(bid));
        }
    }

    let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(w, h);
    for z in 0..h {
        for x in 0..w {
            let idx = (z * w + x) as usize;
            let base = colors[idx];
            let hc = heights[idx];

            // Northwest directional hillshade + subtle height contrast
            let h_nw = if x > 0 && z > 0 {
                heights[((z - 1) * w + (x - 1)) as usize]
            } else {
                hc
            };
            let h_n = if z > 0 {
                heights[((z - 1) * w + x) as usize]
            } else {
                hc
            };
            let h_w = if x > 0 {
                heights[(z * w + (x - 1)) as usize]
            } else {
                hc
            };

            let slope = ((hc - h_nw) as f32) * 0.45 + ((hc - h_n) as f32) * 0.28 + ((hc - h_w) as f32) * 0.27;
            let shade = (1.0 + slope * 0.095).clamp(0.58, 1.32);

            let r = (base[0] as f32 * shade).clamp(0.0, 255.0) as u8;
            let g = (base[1] as f32 * shade).clamp(0.0, 255.0) as u8;
            let b = (base[2] as f32 * shade).clamp(0.0, 255.0) as u8;
            img.put_pixel(x, z, Rgb([r, g, b]));
        }
    }

    let final_img = if w > max_dim || h > max_dim {
        let scale = max_dim as f32 / w.max(h) as f32;
        let nw = (w as f32 * scale).round().max(1.0) as u32;
        let nh = (h as f32 * scale).round().max(1.0) as u32;
        image::imageops::resize(&img, nw, nh, image::imageops::FilterType::CatmullRom)
    } else {
        img.clone()
    };

    final_img
        .save(preview_path)
        .map_err(|e| format!("Failed to save preview image: {e}"))?;

    if let Some(ip) = icon_path {
        let icon = image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Lanczos3);
        icon.save(ip).ok();
    }
    Ok(())
}
