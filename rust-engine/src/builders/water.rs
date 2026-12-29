use crate::builders::{dist_point_to_segment, hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

pub fn build_water(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.water.enabled {
        return;
    }

    let water_id = world.intern_block("minecraft:water");
    let sand_id = world.intern_block("minecraft:sand");
    let gravel_id = world.intern_block("minecraft:gravel");
    let clay_id = world.intern_block("minecraft:clay");
    let dirt_id = world.intern_block("minecraft:dirt");
    let grass_id = world.intern_block("minecraft:grass_block");
    let stone_id = world.intern_block("minecraft:stone");
    let seagrass_id = world.intern_block("minecraft:seagrass");
    let lily_id = world.intern_block("minecraft:lily_pad");
    let air_id = 0u16;

    // 1. Water polygons (lakes, ponds, reservoirs, fountains) with natural rim grading
    for wp in &osm.water_polys {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&wp.polygon);
        let rim_pad = if wp.water_type == "fountain" { 1 } else { 4 };
        let x0 = (min_x.floor() as i32 - rim_pad).max(0);
        let z0 = (min_z.floor() as i32 - rim_pad).max(0);
        let x1 = (max_x.ceil() as i32 + rim_pad).min(world.width as i32 - 1);
        let z1 = (max_z.ceil() as i32 + rim_pad).min(world.length as i32 - 1);
        if x1 < x0 || z1 < z0 {
            continue;
        }

        let depth = if wp.water_type == "fountain" {
            1
        } else {
            cfg.water.lake_depth.clamp(1, 10)
        };

        // Use 25th-percentile rim elevation so lakes sit naturally in basins (never floating over valleys!)
        let mut rim_ys: Vec<i32> = wp
            .polygon
            .iter()
            .filter(|&&(px, pz)| world.in_bounds_xz(px.round() as i32, pz.round() as i32))
            .map(|&(px, pz)| world.get_surface_y(px.round() as i32, pz.round() as i32))
            .collect();
        let water_y = if rim_ys.is_empty() {
            cfg.elevation.sea_level
        } else {
            rim_ys.sort_unstable();
            rim_ys[rim_ys.len() / 4]
        };

        // Carve water body & fill basin floor cleanly underneath if above low side
        for z in z0..=z1 {
            for x in x0..=x1 {
                if !world.is_clipped_in(x, z) {
                    continue;
                }
                if !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &wp.polygon) {
                    continue;
                }
                let h = hash2d(x, z, cfg.seed);
                let bed_block = if cfg.water.natural_banks {
                    match h % 3 {
                        0 => sand_id,
                        1 => gravel_id,
                        _ => clay_id,
                    }
                } else {
                    sand_id
                };
                let sy = world.get_surface_y(x, z);
                // Ensure solid earthen containment below bed so water never leaks over lower ground
                for y in sy.min(water_y - depth - 2)..(water_y - depth) {
                    world.set_block_id(x, y, z, stone_id);
                }
                for y in (water_y - depth)..=water_y {
                    if y == water_y - depth {
                        world.set_block_id(x, y, z, bed_block);
                    } else {
                        world.set_block_id(x, y, z, water_id);
                    }
                }
                for y in (water_y + 1)..=(sy.max(water_y) + 5) {
                    world.set_block_id(x, y, z, air_id);
                }
                world.set_surface_y(x, z, water_y);
                if cfg.water.aquatic_detail && wp.water_type != "fountain" {
                    if h % 11 == 0 {
                        world.set_block_id(x, water_y - depth + 1, z, seagrass_id);
                    } else if h % 47 == 0 {
                        world.set_block_id(x, water_y + 1, z, lily_id);
                    }
                }
                if cfg.vegetation.biome_matching {
                    world.set_biome(x, z, "minecraft:river");
                }
            }
        }

        // Smooth sloped bank ring around lakes/ponds (no sheer cliffs or floating water rims!)
        if wp.water_type != "fountain" {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if !world.is_clipped_in(x, z) {
                        continue;
                    }
                    if point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &wp.polygon) {
                        continue;
                    }
                    let mut min_d = f64::MAX;
                    let px = x as f64 + 0.5;
                    let pz = z as f64 + 0.5;
                    let n = wp.polygon.len();
                    for i in 0..n {
                        let (ax, az) = wp.polygon[i];
                        let (bx, bz) = wp.polygon[(i + 1) % n];
                        let d = dist_point_to_segment(px, pz, ax, az, bx, bz);
                        if d < min_d {
                            min_d = d;
                        }
                    }
                    if min_d > 4.0 {
                        continue;
                    }
                    let sy = world.get_surface_y(x, z);
                    // Build solid levee if terrain is lower than water level so lake never spills off hill
                    let target_y = if sy < water_y {
                        water_y + if min_d <= 1.6 { 0 } else { 0 }
                    } else {
                        let t = (min_d / 4.0).clamp(0.0, 1.0);
                        let smooth_t = t * t * (3.0 - 2.0 * t);
                        (water_y as f64 + (sy - water_y) as f64 * smooth_t).round() as i32
                    };
                    if target_y > sy {
                        for y in sy..target_y {
                            world.set_block_id(x, y, z, dirt_id);
                        }
                    } else if target_y < sy {
                        for y in (target_y + 1)..=(sy + 2) {
                            world.set_block_id(x, y, z, air_id);
                        }
                    }
                    let h = hash2d(x, z, cfg.seed);
                    let top_bid = if cfg.water.natural_banks && min_d <= 1.8 && target_y <= water_y + 1 {
                        if h % 3 == 0 { gravel_id } else { sand_id }
                    } else {
                        grass_id
                    };
                    world.set_block_id(x, target_y, z, top_bid);
                    world.set_surface_y(x, z, target_y);
                }
            }
        }
    }

    // 2. Waterways (rivers, canals, streams) with realistic smooth downhill profile & sloped banks!
    let scale = cfg.scale_meters_per_block.max(0.25);
    for ww in &osm.waterways {
        if ww.points.len() < 2 {
            continue;
        }
        let half_w = ((ww.width_m / scale) * 0.5).max(1.2);
        let bank_w = (half_w * 1.15).clamp(3.0, 7.0);
        let total_w = half_w + bank_w;
        let depth = cfg.water.river_depth.clamp(1, 8);
        let pad = total_w.ceil() as i32 + 1;

        // Sample true terrain elevation along the river centerline
        let raw_y: Vec<i32> = ww
            .points
            .iter()
            .map(|&(px, pz)| {
                world.get_surface_y(
                    px.round().clamp(0.0, (world.width.saturating_sub(1)) as f64) as i32,
                    pz.round().clamp(0.0, (world.length.saturating_sub(1)) as f64) as i32,
                )
            })
            .collect();

        // Smooth valley profile (3 passes) so rivers never carve 40-block sheer canyon cliffs!
        let mut smooth_f: Vec<f64> = raw_y.iter().map(|&v| v as f64).collect();
        for _ in 0..3 {
            let prev = smooth_f.clone();
            for i in 1..smooth_f.len().saturating_sub(1) {
                smooth_f[i] = (prev[i - 1] + prev[i] * 2.0 + prev[i + 1]) * 0.25;
            }
        }

        // Enforce gentle monotonic downhill flow in the dominant terrain direction
        let mut smooth_y: Vec<i32> = smooth_f.iter().map(|&v| (v - 1.0).round() as i32).collect();
        let max_v = smooth_y.iter().copied().max().unwrap_or(62);
        let min_v = smooth_y.iter().copied().min().unwrap_or(62);
        if max_v - min_v <= 5 {
            // Flatland river/canal: keep completely level at basin minimum (no artificial stair-steps)
            for v in &mut smooth_y {
                *v = min_v;
            }
        } else {
            // Hilly river: enforce gentle downhill progression without vertical drops
            let forward_down = smooth_y[0] >= *smooth_y.last().unwrap_or(&smooth_y[0]);
            if forward_down {
                for i in 1..smooth_y.len() {
                    if smooth_y[i] > smooth_y[i - 1] {
                        smooth_y[i] = smooth_y[i - 1];
                    }
                }
            } else {
                for i in (0..smooth_y.len().saturating_sub(1)).rev() {
                    if smooth_y[i] > smooth_y[i + 1] {
                        smooth_y[i] = smooth_y[i + 1];
                    }
                }
            }
        }

        // Precompute minimum distance from each affected column to ANY segment of this waterway
        // (avoids adjacent segments overwriting each other's banks/water!)
        let (bmin_x, bmin_z, bmax_x, bmax_z) = polygon_bbox(&ww.points);
        let gx0 = (bmin_x.floor() as i32 - pad).max(0);
        let gx1 = (bmax_x.ceil() as i32 + pad).min(world.width as i32 - 1);
        let gz0 = (bmin_z.floor() as i32 - pad).max(0);
        let gz1 = (bmax_z.ceil() as i32 + pad).min(world.length as i32 - 1);
        if gx1 < gx0 || gz1 < gz0 {
            continue;
        }
        let gw = (gx1 - gx0 + 1) as usize;
        let gl = (gz1 - gz0 + 1) as usize;
        let mut best_d = vec![f32::MAX; gw * gl];
        let mut best_wy = vec![0i32; gw * gl];

        for seg in 0..ww.points.len().saturating_sub(1) {
            let (ax, az) = ww.points[seg];
            let (bx, bz) = ww.points[seg + 1];
            let ya = smooth_y[seg];
            let yb = smooth_y[seg + 1];
            let seg_len = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt().max(1e-6);
            let ux = (bx - ax) / seg_len;
            let uz = (bz - az) / seg_len;

            let sx0 = (ax.min(bx).floor() as i32 - pad).max(gx0);
            let sx1 = (ax.max(bx).ceil() as i32 + pad).min(gx1);
            let sz0 = (az.min(bz).floor() as i32 - pad).max(gz0);
            let sz1 = (az.max(bz).ceil() as i32 + pad).min(gz1);

            for z in sz0..=sz1 {
                for x in sx0..=sx1 {
                    let px = x as f64 + 0.5;
                    let pz = z as f64 + 0.5;
                    let d = dist_point_to_segment(px, pz, ax, az, bx, bz) as f32;
                    let idx = (z - gz0) as usize * gw + (x - gx0) as usize;
                    if d < best_d[idx] {
                        let t = (((px - ax) * ux + (pz - az) * uz) / seg_len).clamp(0.0, 1.0);
                        best_d[idx] = d;
                        best_wy[idx] = (ya as f64 + (yb - ya) as f64 * t).round() as i32;
                    }
                }
            }
        }

        // Single clean carving pass: continuous channel water + gentle sloped earthen banks!
        for z in gz0..=gz1 {
            for x in gx0..=gx1 {
                if !world.is_clipped_in(x, z) {
                    continue;
                }
                let idx = (z - gz0) as usize * gw + (x - gx0) as usize;
                let d = best_d[idx] as f64;
                if d > total_w {
                    continue;
                }
                let water_y = best_wy[idx];
                let sy = world.get_surface_y(x, z);
                let h = hash2d(x, z, cfg.seed);

                if d <= half_w {
                    let local_d = (depth as f64 * (1.0 - (d / half_w) * 0.55))
                        .round()
                        .max(1.0) as i32;
                    let bed = if h % 3 == 0 {
                        gravel_id
                    } else if h % 5 == 0 {
                        clay_id
                    } else {
                        sand_id
                    };

                    // Ensure solid bed floor below water (never leaks on sloped hills!)
                    let bed_y = water_y - local_d;
                    for y in sy.min(bed_y - 1)..bed_y {
                        world.set_block_id(x, y, z, stone_id);
                    }
                    // Clear any terrain mound sitting above river surface
                    for y in (water_y + 1)..=(sy.max(water_y) + 5) {
                        world.set_block_id(x, y, z, air_id);
                    }
                    world.set_block_id(x, bed_y, z, bed);
                    for y in (bed_y + 1)..=water_y {
                        world.set_block_id(x, y, z, water_id);
                    }
                    world.set_surface_y(x, z, water_y);
                    if cfg.water.aquatic_detail && h % 13 == 0 {
                        world.set_block_id(x, bed_y + 1, z, seagrass_id);
                    }
                    if cfg.vegetation.biome_matching {
                        world.set_biome(x, z, "minecraft:river");
                    }
                } else {
                    // Natural sloped riverbank blending smoothly from water_y -> terrain height!
                    // Ensure bank height never dips below any adjacent water cell within 2 blocks (prevents diagonal step overflow!)
                    let mut bank_water_y = water_y;
                    for dz in -2i32..=2 {
                        let nz = z + dz;
                        if nz < gz0 || nz > gz1 {
                            continue;
                        }
                        for dx in -2i32..=2 {
                            let nx = x + dx;
                            if nx < gx0 || nx > gx1 {
                                continue;
                            }
                            let nidx = (nz - gz0) as usize * gw + (nx - gx0) as usize;
                            if (best_d[nidx] as f64) <= half_w && best_wy[nidx] > bank_water_y {
                                bank_water_y = best_wy[nidx];
                            }
                        }
                    }
                    let t = ((d - half_w) / bank_w).clamp(0.0, 1.0);
                    let smooth_t = t * t * (3.0 - 2.0 * t);
                    let target_y = if sy < bank_water_y {
                        // Gentle levee holding water inside channel on lower hillside
                        bank_water_y
                    } else {
                        (bank_water_y as f64 + (sy - bank_water_y) as f64 * smooth_t).round() as i32
                    };
                    if target_y > sy {
                        for y in sy..target_y {
                            world.set_block_id(x, y, z, dirt_id);
                        }
                    } else if target_y < sy {
                        for y in (target_y + 1)..=(sy + 3) {
                            world.set_block_id(x, y, z, air_id);
                        }
                    }
                    let bank_block = if cfg.water.natural_banks && t < 0.35 && target_y <= water_y + 1 {
                        if h % 3 == 0 { gravel_id } else { sand_id }
                    } else if t < 0.55 && h % 7 == 0 {
                        dirt_id
                    } else {
                        grass_id
                    };
                    world.set_block_id(x, target_y, z, bank_block);
                    world.set_surface_y(x, z, target_y);
                }
            }
        }
    }
}
