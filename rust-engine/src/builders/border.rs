//! International state border (`admin_level=2`) fortifications:
//! - Cleared gravel/dirt patrol strip (контрольно-следовая полоса)
//! - Serious 5-block reinforced border fence (concrete plinth + 3-block iron bars + security top rail + pillars)
//! - Elevated border watchtowers (вышки) with glass observation booth & floodlight
//! - High-detail Border Checkpoint / KPP (КПП) at every road crossing or OSM `border_control` point
//!   STRICTLY WITHOUT any horizontal barrier boom arm (без шлагбаума!) so lanes stay 100% open.

use crate::builders::dist_point_to_segment;
use crate::sources::osm::OsmData;
use crate::world::{ItemFrameEntity, VoxelWorld};
use std::collections::HashSet;

fn rasterize_polyline_4(pts: &[(f64, f64)], mut f: impl FnMut(i32, i32)) {
    let mut prev: Option<(i32, i32)> = None;
    for i in 0..pts.len().saturating_sub(1) {
        let (x0, z0) = pts[i];
        let (x1, z1) = pts[i + 1];
        let dx = x1 - x0;
        let dz = z1 - z0;
        let steps = dx.abs().max(dz.abs()).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let x = (x0 + dx * t).round() as i32;
            let z = (z0 + dz * t).round() as i32;
            if let Some((px, pz)) = prev {
                if px != x && pz != z {
                    f(x, pz);
                }
            }
            if prev != Some((x, z)) {
                f(x, z);
                prev = Some((x, z));
            }
        }
    }
}

/// Build a serious international border fence, watchtowers, and KPP checkpoint (NO boom arm!).
pub fn build_state_border(world: &mut VoxelWorld, osm: &OsmData, scale: f64) {
    if osm.border_lines.is_empty() && osm.border_posts.is_empty() {
        return;
    }

    let plinth_id = world.intern_block("minecraft:stone_bricks");
    let pillar_id = world.intern_block("minecraft:polished_andesite");
    let patrol_a = world.intern_block("minecraft:gravel");
    let patrol_b = world.intern_block("minecraft:coarse_dirt");
    let bars_id = world.intern_block("minecraft:iron_bars");
    let trap_top_id = world.intern_block("minecraft:stone_brick_slab[type=bottom]");
    let booth_wall = world.intern_block("minecraft:light_gray_concrete");
    let canopy_white = world.intern_block("minecraft:white_concrete");
    let canopy_roof = world.intern_block("minecraft:gray_concrete");
    let glass_id = world.intern_block("minecraft:light_blue_stained_glass");
    let sea_lantern_id = world.intern_block("minecraft:sea_lantern");
    let bollard_id = world.intern_block("minecraft:polished_andesite_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]");
    let road_pad = world.intern_block("minecraft:light_gray_concrete");
    let air_id = 0u16;

    // 1. Detect KPP checkpoint coordinates: real OSM `border_control` + every road × state-border crossing!
    let mut kpp_sites: Vec<(f64, f64, f64, f64)> = Vec::new(); // (x, z, road_ux, road_uz)
    let mut add_kpp = |kx: f64, kz: f64, ux: f64, uz: f64| {
        if kpp_sites.iter().any(|&(px, pz, _, _)| ((px - kx).powi(2) + (pz - kz).powi(2)).sqrt() < 26.0) {
            return;
        }
        kpp_sites.push((kx, kz, ux, uz));
    };

    for &(bx, bz) in &osm.border_posts {
        let mut best_d = f64::MAX;
        let mut best_u = (1.0, 0.0);
        for r in &osm.roads {
            for i in 0..r.points.len().saturating_sub(1) {
                let (ax, az) = r.points[i];
                let (cx, cz) = r.points[i + 1];
                let d = dist_point_to_segment(bx, bz, ax, az, cx, cz);
                if d < best_d {
                    let len = ((cx - ax).powi(2) + (cz - az).powi(2)).sqrt().max(1e-6);
                    best_d = d;
                    best_u = ((cx - ax) / len, (cz - az) / len);
                }
            }
        }
        add_kpp(bx, bz, best_u.0, best_u.1);
    }

    for line in &osm.border_lines {
        for bi in 0..line.len().saturating_sub(1) {
            let (b0x, b0z) = line[bi];
            let (b1x, b1z) = line[bi + 1];
            for r in &osm.roads {
                if matches!(r.highway_type.as_str(), "footway" | "path" | "cycleway" | "steps") {
                    continue;
                }
                for ri in 0..r.points.len().saturating_sub(1) {
                    let (a0x, a0z) = r.points[ri];
                    let (a1x, a1z) = r.points[ri + 1];
                    let d1x = b1x - b0x;
                    let d1z = b1z - b0z;
                    let d2x = a1x - a0x;
                    let d2z = a1z - a0z;
                    let denom = d1x * d2z - d1z * d2x;
                    if denom.abs() < 1e-6 {
                        continue;
                    }
                    let t = ((a0x - b0x) * d2z - (a0z - b0z) * d2x) / denom;
                    let u = ((a0x - b0x) * d1z - (a0z - b0z) * d1x) / denom;
                    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                        let ix = b0x + t * d1x;
                        let iz = b0z + t * d1z;
                        let len = (d2x * d2x + d2z * d2z).sqrt().max(1e-6);
                        add_kpp(ix, iz, d2x / len, d2z / len);
                    }
                }
            }
        }
    }

    // Helper: check if near a KPP opening (leave wide clear road opening!)
    let near_kpp = |x: i32, z: i32, pad_r: f64| -> bool {
        kpp_sites.iter().any(|&(kx, kz, _, _)| {
            ((x as f64 - kx).powi(2) + (z as f64 - kz).powi(2)).sqrt() < pad_r
        })
    };

    // Helper: check if near any road carriageway
    let near_road = |x: f64, z: f64| -> bool {
        for r in &osm.roads {
            let hw = (r.width_m / scale * 0.5).clamp(1.2, 14.0) + 1.5;
            for i in 0..r.points.len().saturating_sub(1) {
                if dist_point_to_segment(x, z, r.points[i].0, r.points[i].1, r.points[i + 1].0, r.points[i + 1].1) < hw {
                    return true;
                }
            }
        }
        false
    };

    // 2. Build serious 5-block reinforced border fence + cleared patrol strip + watchtowers!
    let mut fence_bars: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut tower_spots: Vec<(i32, i32)> = Vec::new();
    let mut step_counter = 0usize;

    for line in &osm.border_lines {
        rasterize_polyline_4(line, |x, z| {
            if !world.in_bounds_xz(x, z) || near_kpp(x, z, 9.0) || near_road(x as f64 + 0.5, z as f64 + 0.5) {
                return;
            }
            let sy = world.get_surface_y(x, z);
            if world.block_name(world.get_block_id(x, sy, z)).contains("water") {
                return;
            }

            // Cleared gravel/dirt patrol strip (контрольно-следовая полоса) ±2 blocks
            for dz in -2i32..=2 {
                for dx in -2i32..=2 {
                    let px = x + dx;
                    let pz = z + dz;
                    if !world.in_bounds_xz(px, pz) || (dx == 0 && dz == 0) {
                        continue;
                    }
                    let psy = world.get_surface_y(px, pz);
                    let g = world.block_name(world.get_block_id(px, psy, pz));
                    if !g.contains("water") && !g.contains("concrete") && !near_road(px as f64 + 0.5, pz as f64 + 0.5) {
                        world.set_block_id(px, psy, pz, if (px + pz) % 3 == 0 { patrol_b } else { patrol_a });
                        world.set_block_id(px, psy + 1, pz, air_id);
                    }
                }
            }

            let is_pillar = step_counter % 6 == 0;
            // Layer 1: heavy concrete plinth grounded on terrain
            world.set_block_id(x, sy + 1, z, if is_pillar { pillar_id } else { plinth_id });
            if is_pillar {
                // Reinforced concrete post every 6 blocks + floodlight cap
                for dy in 2..=5 {
                    world.set_block_id(x, sy + dy, z, pillar_id);
                }
                world.set_block_id(x, sy + 6, z, if step_counter % 12 == 0 { sea_lantern_id } else { trap_top_id });
            } else {
                // 3-block steel bars + top security slab cap
                for dy in 2..=4 {
                    world.set_block_id(x, sy + dy, z, bars_id);
                    fence_bars.insert((x, sy + dy, z));
                }
                world.set_block_id(x, sy + 5, z, trap_top_id);
            }

            if step_counter > 15 && step_counter % 55 == 0 {
                tower_spots.push((x, z));
            }
            step_counter += 1;
        });
    }

    // Connect all iron bars orthogonally across the border fence
    let is_bar_or_solid = |w: &VoxelWorld, px: i32, py: i32, pz: i32| -> bool {
        if !w.in_bounds(px, py, pz) {
            return false;
        }
        w.get_block_id(px, py, pz) != 0
    };
    for &(x, y, z) in &fence_bars {
        let east = is_bar_or_solid(world, x + 1, y, z);
        let west = is_bar_or_solid(world, x - 1, y, z);
        let north = is_bar_or_solid(world, x, y, z - 1);
        let south = is_bar_or_solid(world, x, y, z + 1);
        let st = format!("minecraft:iron_bars[east={east},north={north},south={south},waterlogged=false,west={west}]");
        world.set_block(x, y, z, &st);
    }

    // 3. Elevated border watchtowers (вышки)
    for (tx, tz) in tower_spots {
        if !world.in_bounds_xz(tx, tz) || near_kpp(tx, tz, 18.0) {
            continue;
        }
        let sy = world.get_surface_y(tx, tz);
        // 4 sturdy concrete legs
        for dy in 1..=6 {
            for (ox, oz) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
                world.set_block_id(tx + ox, sy + dy, tz + oz, pillar_id);
            }
        }
        // Platform deck & parapet
        for dz in -2i32..=2 {
            for dx in -2i32..=2 {
                world.set_block_id(tx + dx, sy + 7, tz + dz, plinth_id);
                let rim = dx.abs() == 2 || dz.abs() == 2;
                let corner = dx.abs() == 2 && dz.abs() == 2;
                if rim {
                    world.set_block_id(tx + dx, sy + 8, tz + dz, if corner { pillar_id } else { booth_wall });
                    world.set_block_id(tx + dx, sy + 9, tz + dz, if corner { pillar_id } else { glass_id });
                    world.set_block_id(tx + dx, sy + 10, tz + dz, canopy_roof);
                } else {
                    world.set_block_id(tx + dx, sy + 8, tz + dz, air_id);
                    world.set_block_id(tx + dx, sy + 9, tz + dz, air_id);
                }
                world.set_block_id(tx + dx, sy + 10, tz + dz, canopy_roof);
            }
        }
        world.set_block_id(tx, sy + 9, tz, sea_lantern_id);
        world.set_block_id(tx, sy + 11, tz, sea_lantern_id);
    }

    // 4. High-detail Border Checkpoint / KPP (КПП) — STRICTLY NO BARRIER BOOM ARM (без шлагбаума!)
    for (kx_f, kz_f, ux, uz) in kpp_sites {
        let kx = kx_f.round() as i32;
        let kz = kz_f.round() as i32;
        if !world.in_bounds_xz(kx, kz) {
            continue;
        }
        let sy = world.get_surface_y(kx, kz);
        let nx = -uz;
        let nz = ux;
        let clear_h = 6i32;

        // Concrete apron spanning ±6 along road, ±8 across (road lanes 100% open & unobstructed!)
        for v in -8i32..=8 {
            for u in -6i32..=6 {
                let wx = (kx as f64 + ux * u as f64 + nx * v as f64).round() as i32;
                let wz = (kz as f64 + uz * u as f64 + nz * v as f64).round() as i32;
                if !world.in_bounds_xz(wx, wz) {
                    continue;
                }
                // Flatten concrete apron cleanly at checkpoint height
                for yy in (world.get_surface_y(wx, wz).min(sy))..=sy {
                    world.set_block_id(wx, yy, wz, road_pad);
                }
                // Wide open headroom — ZERO boom arm / шлагбаум blocking traffic!
                for dy in 1..=(clear_h - 1) {
                    world.set_block_id(wx, sy + dy, wz, air_id);
                }
                // Steel-and-white overhead canopy roof with bright recessed lane lights
                if v.abs() <= 7 && u.abs() <= 4 {
                    let is_edge = v.abs() == 7 || u.abs() == 4;
                    let is_light = !is_edge && (u == 0) && (v.abs() == 2 || v == 0);
                    world.set_block_id(
                        wx,
                        sy + clear_h,
                        wz,
                        if is_light {
                            sea_lantern_id
                        } else if is_edge {
                            canopy_white
                        } else {
                            canopy_roof
                        },
                    );
                    if is_edge {
                        world.set_block_id(wx, sy + clear_h + 1, wz, canopy_white);
                    }
                }
            }
        }

        // Flanking inspection booths & canopy support columns on the OUTER islands (v = ±6..±7)
        for side in [-1.0f64, 1.0f64] {
            for du in [-3i32, 3i32] {
                let px = (kx as f64 + ux * du as f64 + nx * (6.5 * side)).round() as i32;
                let pz = (kz as f64 + uz * du as f64 + nz * (6.5 * side)).round() as i32;
                if world.in_bounds_xz(px, pz) {
                    for dy in 1..=clear_h {
                        world.set_block_id(px, sy + dy, pz, pillar_id);
                    }
                }
            }
            // Security bollards protecting booth island (NOT blocking vehicle lanes!)
            for du in [-4i32, 4i32] {
                let bx = (kx as f64 + ux * du as f64 + nx * (4.8 * side)).round() as i32;
                let bz = (kz as f64 + uz * du as f64 + nz * (4.8 * side)).round() as i32;
                if world.in_bounds_xz(bx, bz) {
                    world.set_block_id(bx, sy + 1, bz, bollard_id);
                }
            }

            // Inspection booth (3x3 concrete + glass observation windows + wooden door + interior light)
            let b_cx = (kx as f64 + nx * (6.5 * side)).round() as i32;
            let b_cz = (kz as f64 + nz * (6.5 * side)).round() as i32;
            if world.in_bounds_xz(b_cx, b_cz) {
                for dz in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let rim = dx.abs() == 1 || dz.abs() == 1;
                        let corner = dx.abs() == 1 && dz.abs() == 1;
                        if rim {
                            world.set_block_id(b_cx + dx, sy + 1, b_cz + dz, if corner { pillar_id } else { booth_wall });
                            world.set_block_id(b_cx + dx, sy + 2, b_cz + dz, if corner { pillar_id } else { glass_id });
                            world.set_block_id(b_cx + dx, sy + 3, b_cz + dz, booth_wall);
                        } else {
                            world.set_block_id(b_cx + dx, sy + 1, b_cz + dz, air_id);
                            world.set_block_id(b_cx + dx, sy + 2, b_cz + dz, air_id);
                            world.set_block_id(b_cx + dx, sy + 3, b_cz + dz, sea_lantern_id);
                        }
                        world.set_block_id(b_cx + dx, sy + 4, b_cz + dz, canopy_white);
                    }
                }
                // Door facing the road apron
                world.set_block(b_cx, sy + 1, b_cz + 1, "minecraft:dark_oak_door[facing=south,half=lower,hinge=left]");
                world.set_block(b_cx, sy + 2, b_cz + 1, "minecraft:dark_oak_door[facing=south,half=upper,hinge=left]");
                // Glowing KPP plaque frame mounted beside the booth window
                if world.in_bounds(b_cx + 2, sy + 2, b_cz) && world.get_block_id(b_cx + 2, sy + 2, b_cz) == 0 {
                    world.add_item_frame(ItemFrameEntity {
                        x: b_cx + 2,
                        y: sy + 2,
                        z: b_cz,
                        facing: 5,
                        kind: "border".to_string(),
                        title: "КПП".to_string(),
                        subtitle: "ГРАНИЦА".to_string(),
                    });
                }
            }
        }
    }
}
