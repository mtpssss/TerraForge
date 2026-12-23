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
    let seagrass_id = world.intern_block("minecraft:seagrass");
    let lily_id = world.intern_block("minecraft:lily_pad");
    let air_id = 0u16;

    // Water polygons (lakes, ponds, reservoirs, fountains)
    for wp in &osm.water_polys {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&wp.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(world.width as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(world.length as i32 - 1);

        let depth = if wp.water_type == "fountain" {
            1
        } else {
            cfg.water.lake_depth.clamp(1, 10)
        };

        // Compute average rim water surface height
        let mut sum_y = 0i64;
        let mut cnt = 0i64;
        for &(px, pz) in &wp.polygon {
            sum_y += world.get_surface_y(px.round() as i32, pz.round() as i32) as i64;
            cnt += 1;
        }
        let water_y = if cnt > 0 { (sum_y / cnt) as i32 } else { cfg.elevation.sea_level };

        for z in z0..=z1 {
            for x in x0..=x1 {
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
                for y in (water_y - depth)..=water_y {
                    if y == water_y - depth {
                        world.set_block_id(x, y, z, bed_block);
                    } else {
                        world.set_block_id(x, y, z, water_id);
                    }
                }
                for y in (water_y + 1)..=(water_y + 4) {
                    world.set_block_id(x, y, z, air_id);
                }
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
    }

    // Waterways (rivers, canals, streams) with smooth monotonic water level (no sand terracing!)
    let scale = cfg.scale_meters_per_block.max(0.25);
    for ww in &osm.waterways {
        let half_w = ((ww.width_m / scale) * 0.5).max(1.2);
        let depth = cfg.water.river_depth.clamp(1, 8);
        let pad = (half_w.ceil() as i32) + 2;

        // Compute stable water elevation at each vertex (minimum of vertex and neighbors for downhill flow)
        let vertex_y: Vec<i32> = ww
            .points
            .iter()
            .map(|&(px, pz)| world.get_surface_y(px.round() as i32, pz.round() as i32))
            .collect();
        let min_y = vertex_y.iter().copied().min().unwrap_or(cfg.elevation.sea_level);
        let smooth_y: Vec<i32> = vertex_y
            .iter()
            .map(|&vy| vy.min(min_y + 1))
            .collect();

        // Two-pass waterway carving so sand banks from adjacent segments never overwrite river water
        for pass in 0..2 {
            for seg in 0..ww.points.len().saturating_sub(1) {
                let (ax, az) = ww.points[seg];
                let (bx, bz) = ww.points[seg + 1];
                let ya = smooth_y[seg];
                let yb = smooth_y[seg + 1];
                let seg_len = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt().max(1e-6);
                let ux = (bx - ax) / seg_len;
                let uz = (bz - az) / seg_len;

                let x0 = (ax.min(bx).floor() as i32 - pad).max(0);
                let x1 = (ax.max(bx).ceil() as i32 + pad).min(world.width as i32 - 1);
                let z0 = (az.min(bz).floor() as i32 - pad).max(0);
                let z1 = (az.max(bz).ceil() as i32 + pad).min(world.length as i32 - 1);

                for z in z0..=z1 {
                    for x in x0..=x1 {
                        let px = x as f64 + 0.5;
                        let pz = z as f64 + 0.5;
                        let d = dist_point_to_segment(px, pz, ax, az, bx, bz);
                        let sy = world.get_surface_y(x, z);
                        if pass == 0 {
                            if cfg.water.natural_banks && d > half_w && d <= half_w + 1.4 {
                                world.set_block_id(x, sy, z, sand_id);
                            }
                        } else if d <= half_w {
                            let t = (((px - ax) * ux + (pz - az) * uz) / seg_len).clamp(0.0, 1.0);
                            let water_y = (ya as f64 + (yb - ya) as f64 * t).round() as i32;
                            let local_d = (depth as f64 * (1.0 - (d / half_w) * 0.55)).round().max(1.0) as i32;
                            let h = hash2d(x, z, cfg.seed);
                            let bed = if h % 3 == 0 { gravel_id } else if h % 5 == 0 { clay_id } else { sand_id };

                            // Clear any terrain mound sitting above river surface
                            for y in (water_y + 1)..=(sy.max(water_y) + 2) {
                                world.set_block_id(x, y, z, air_id);
                            }
                            // Carve submerged bed and fill continuous water
                            world.set_block_id(x, water_y - local_d, z, bed);
                            for y in (water_y - local_d + 1)..=water_y {
                                world.set_block_id(x, y, z, water_id);
                            }
                            if cfg.water.aquatic_detail && h % 13 == 0 {
                                world.set_block_id(x, water_y - local_d + 1, z, seagrass_id);
                            }
                            if cfg.vegetation.biome_matching {
                                world.set_biome(x, z, "minecraft:river");
                            }
                        }
                    }
                }
            }
        }
    }
}
