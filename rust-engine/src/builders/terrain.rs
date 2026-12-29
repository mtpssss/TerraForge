use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::palette::{nearest_block, GROUND_PALETTE};
use crate::sources::osm::OsmData;
use crate::world::{VoxelWorld, MIN_Y};

pub fn build_terrain(
    world: &mut VoxelWorld,
    raw_elev: &[f64],
    satellite: Option<&[[u8; 3]]>,
    osm: &OsmData,
    cfg: &GenerationConfig,
) {
    let w = world.width;
    let l = world.length;

    let mut elev = raw_elev.to_vec();
    // Optional smoothing passes to reduce DEM stair-stepping
    for _ in 0..cfg.elevation.smoothing_passes {
        let prev = elev.clone();
        for z in 1..l.saturating_sub(1) {
            for x in 1..w.saturating_sub(1) {
                let sum = prev[(z - 1) * w + (x - 1)]
                    + prev[(z - 1) * w + x] * 2.0
                    + prev[(z - 1) * w + (x + 1)]
                    + prev[z * w + (x - 1)] * 2.0
                    + prev[z * w + x] * 4.0
                    + prev[z * w + (x + 1)] * 2.0
                    + prev[(z + 1) * w + (x - 1)]
                    + prev[(z + 1) * w + x] * 2.0
                    + prev[(z + 1) * w + (x + 1)];
                elev[z * w + x] = sum / 16.0;
            }
        }
    }

    // Outlier-resistant 1st-percentile min elevation so a single bad DEM pixel never flattens/shifts the map
    let mut valid_samples: Vec<f64> = Vec::with_capacity((elev.len() / 64).max(16));
    let stride = (elev.len() / 4096).max(1);
    for (i, &v) in elev.iter().enumerate() {
        if i % stride == 0 && v.is_finite() {
            valid_samples.push(v);
        }
    }
    let min_elev = if valid_samples.is_empty() {
        0.0
    } else {
        valid_samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx_p1 = valid_samples.len() / 100;
        valid_samples[idx_p1]
    };

    // Intern common strata blocks
    let bedrock_id = world.intern_block("minecraft:bedrock");
    let deepslate_id = world.intern_block("minecraft:deepslate");
    let stone_id = world.intern_block("minecraft:stone");
    let andesite_id = world.intern_block("minecraft:andesite");
    let dirt_id = world.intern_block("minecraft:dirt");
    let grass_id = if cfg.palette.ground_block != "auto" && !cfg.palette.ground_block.is_empty() {
        world.intern_block(&cfg.palette.ground_block)
    } else {
        world.intern_block("minecraft:grass_block")
    };
    let custom_ground_override = cfg.palette.override_osm_materials
        && cfg.palette.ground_block != "auto"
        && !cfg.palette.ground_block.is_empty();
    let snow_id = world.intern_block("minecraft:snow_block");
    let gravel_id = world.intern_block("minecraft:gravel");
    let tuff_id = world.intern_block("minecraft:tuff");
    let moss_id = world.intern_block("minecraft:moss_block");
    let podzol_id = world.intern_block("minecraft:podzol");
    let coarse_dirt_id = world.intern_block("minecraft:coarse_dirt");

    // Precompute near-building halo (~3.5m around OSM buildings) so satellite parallax roof glare
    // (bright red/blue/cyan/white metal roofs offset by 2-3m) NEVER paints red/blue blotches onto lawns!
    let scale_m = cfg.scale_meters_per_block.max(0.25);
    let halo_pad = (3.5 / scale_m).ceil().clamp(1.0, 5.0) as i32;
    let mut near_building = vec![false; w * l];
    for b in &osm.buildings {
        let (bmin_x, bmin_z, bmax_x, bmax_z) = polygon_bbox(&b.polygon);
        let bx0 = (bmin_x.floor() as i32 - halo_pad).max(0);
        let bz0 = (bmin_z.floor() as i32 - halo_pad).max(0);
        let bx1 = (bmax_x.ceil() as i32 + halo_pad).min(w as i32 - 1);
        let bz1 = (bmax_z.ceil() as i32 + halo_pad).min(l as i32 - 1);
        if bx1 < bx0 || bz1 < bz0 {
            continue;
        }
        for zz in (bz0 as usize)..=(bz1 as usize) {
            for xx in (bx0 as usize)..=(bx1 as usize) {
                near_building[zz * w + xx] = true;
            }
        }
    }

    let max_y = cfg.elevation.max_height_y.clamp(80, 318);
    // Preserve readable hills/valleys on large scaled-down maps (1:1 stays exact 1:1;
    // at 1:2..1:10 compress relief gently with scale^0.62 instead of crushing hills flat!).
    let vert_div = if scale_m > 1.25 {
        scale_m.powf(0.62)
    } else {
        scale_m
    };
    // Cap total vertical span cleanly below max_y so extreme mountain ranges never clip flat
    let max_sample = valid_samples.last().copied().unwrap_or(min_elev);
    let raw_span_blocks = ((max_sample - min_elev).max(0.0) * cfg.elevation.vertical_exaggeration) / vert_div;
    let avail_y = (max_y - cfg.elevation.base_height - 4).max(24) as f64;
    let span_fit = if raw_span_blocks > avail_y {
        avail_y / raw_span_blocks
    } else {
        1.0
    };

    for z in 0..l {
        for x in 0..w {
            let idx = z * w + x;
            let rel_m = (elev[idx] - min_elev).max(0.0);
            let y_f = if cfg.elevation.enabled {
                cfg.elevation.base_height as f64
                    + (rel_m * cfg.elevation.vertical_exaggeration * span_fit) / vert_div
            } else {
                cfg.elevation.base_height as f64
            };
            let sy = (y_f.round() as i32).clamp(MIN_Y + 8, max_y);
            world.set_surface_y(x as i32, z as i32, sy);

            // Compute local slope for cliff rock detection
            let h_l = if x > 0 { elev[idx - 1] } else { elev[idx] };
            let h_r = if x + 1 < w { elev[idx + 1] } else { elev[idx] };
            let h_u = if z > 0 { elev[idx - w] } else { elev[idx] };
            let h_d = if z + 1 < l { elev[idx + w] } else { elev[idx] };
            let slope = ((h_r - h_l).abs() + (h_d - h_u).abs()) / (2.0 * vert_div);

            let h = hash2d(x as i32, z as i32, cfg.seed);

            // Determine top block from elevation (feathered snow line), slope, or satellite RGB
            let snow_jitter = ((h % 100) as f64 - 50.0) * 0.9;
            let top_block_id = if cfg.elevation.enabled
                && elev[idx] + snow_jitter >= cfg.elevation.snow_line_meters
            {
                snow_id
            } else if slope >= cfg.elevation.cliff_rock_slope {
                if h % 4 == 0 { gravel_id } else if h % 3 == 0 { andesite_id } else { stone_id }
            } else if custom_ground_override {
                grass_id
            } else if let Some(sat) = satellite {
                if cfg.sources.use_satellite_color && cfg.sources.satellite_blend > 0.1 {
                    let rgb = sat[idx];
                    let lum = (rgb[0] as f64 * 0.299) + (rgb[1] as f64 * 0.587) + (rgb[2] as f64 * 0.114);
                    let max_c = rgb[0].max(rgb[1]).max(rgb[2]) as i32;
                    let min_c = rgb[0].min(rgb[1]).min(rgb[2]) as i32;
                    let green_bias = rgb[1] as i32 - rgb[0].max(rgb[2]) as i32;

                    // Lift dark satellite shadows cast by houses & trees into natural green/earth ground
                    // instead of painting black/mud/deepslate blotches all around every building!
                    let bid = if lum < 92.0 {
                        if green_bias >= -4 || (max_c - min_c) < 18 {
                            if h % 6 == 0 { moss_id } else { grass_id }
                        } else if h % 3 == 0 {
                            coarse_dirt_id
                        } else {
                            grass_id
                        }
                    } else {
                        let matched = nearest_block(GROUND_PALETTE, rgb[0], rgb[1], rgb[2]);
                        // Suppress satellite roof-color parallax bleed immediately around OSM buildings
                        let is_roof_bleed = near_building[idx]
                            && matches!(
                                matched,
                                "minecraft:terracotta"
                                    | "minecraft:brown_terracotta"
                                    | "minecraft:white_concrete"
                                    | "minecraft:light_gray_concrete"
                                    | "minecraft:calcite"
                                    | "minecraft:red_sand"
                            );
                        // Never paint deep black/charcoal/mud blotches from aerial shadows on dry terrain
                        if is_roof_bleed {
                            if green_bias >= -6 {
                                if h % 6 == 0 { moss_id } else { grass_id }
                            } else {
                                world.intern_block("minecraft:andesite")
                            }
                        } else if matches!(
                            matched,
                            "minecraft:mud"
                                | "minecraft:deepslate"
                                | "minecraft:gray_terracotta"
                                | "minecraft:gray_concrete"
                                | "minecraft:green_terracotta"
                        ) {
                            if green_bias >= 0 || lum < 108.0 {
                                if h % 5 == 0 { moss_id } else { grass_id }
                            } else {
                                world.intern_block("minecraft:andesite")
                            }
                        } else {
                            world.intern_block(matched)
                        }
                    };
                    // Subtle organic texture variation on natural green hills/plains
                    if slope >= cfg.elevation.cliff_rock_slope * 0.55 && h % 5 == 0 {
                        coarse_dirt_id
                    } else if bid == grass_id && h % 13 == 0 {
                        moss_id
                    } else if bid == grass_id && slope > 0.25 && h % 17 == 0 {
                        podzol_id
                    } else {
                        bid
                    }
                } else if slope >= cfg.elevation.cliff_rock_slope * 0.55 && h % 4 == 0 {
                    coarse_dirt_id
                } else if h % 9 == 0 {
                    moss_id
                } else {
                    grass_id
                }
            } else if slope >= cfg.elevation.cliff_rock_slope * 0.55 && h % 4 == 0 {
                coarse_dirt_id
            } else if h % 9 == 0 {
                moss_id
            } else {
                grass_id
            };

            // Deep strata fill (optimized: fill from deep enough base up to surface)
            let floor_y = if cfg.elevation.deep_strata {
                MIN_Y
            } else {
                (sy - 12).max(MIN_Y)
            };

            for y in floor_y..sy {
                let bid = if y == MIN_Y {
                    bedrock_id
                } else if y < MIN_Y + 4 && (hash2d(x as i32, z as i32 + y, cfg.seed) % 3 == 0) {
                    bedrock_id
                } else if y >= sy - 3 && top_block_id != stone_id && top_block_id != andesite_id {
                    dirt_id
                } else if y < 0 {
                    if cfg.elevation.carve_caves_hint && (hash2d(x as i32, y * 13 + z as i32, cfg.seed) % 19 == 0) {
                        tuff_id
                    } else {
                        deepslate_id
                    }
                } else if cfg.elevation.carve_caves_hint && (hash2d(x as i32, y * 17 + z as i32, cfg.seed) % 23 == 0) {
                    andesite_id
                } else {
                    stone_id
                };
                world.set_block_id(x as i32, y, z as i32, bid);
            }
            world.set_block_id(x as i32, sy, z as i32, top_block_id);

            // Default biome from elevation
            if cfg.vegetation.biome_matching {
                if elev[idx] >= cfg.elevation.snow_line_meters {
                    world.set_biome(x as i32, z as i32, "minecraft:frozen_peaks");
                } else if slope >= cfg.elevation.cliff_rock_slope {
                    world.set_biome(x as i32, z as i32, "minecraft:stony_peaks");
                }
            }
        }
    }

    // Sort landuse polygons so small detailed overlays (pitches, plazas, parking, gardens)
    // ALWAYS render on top of large background zones (residential, forest, commercial).
    let mut lu_indices: Vec<usize> = (0..osm.landuses.len()).collect();
    lu_indices.sort_by_key(|&i| match osm.landuses[i].kind.as_str() {
        "residential" | "commercial" | "retail" | "industrial" | "farmland" => 0u8,
        "forest" | "wood" | "scrub" | "wetland" | "bare_rock" | "scree" | "quarry" => 1u8,
        "park" | "meadow" | "grass" | "grassland" | "cemetery" | "construction" => 2u8,
        "sand" | "beach" => 3u8,
        _ => 4u8,
    });

    let moss_id = world.intern_block("minecraft:moss_block");
    let podzol_id = world.intern_block("minecraft:podzol");
    let coarse_dirt_id = world.intern_block("minecraft:coarse_dirt");
    let sandstone_id = world.intern_block("minecraft:sandstone");
    let stone_bricks_id = world.intern_block("minecraft:stone_bricks");
    let polished_andesite_id = world.intern_block("minecraft:polished_andesite");
    let farmland_wet_id = world.intern_block("minecraft:farmland[moisture=7]");
    let wheat_id = world.intern_block("minecraft:wheat[age=7]");
    let carrots_id = world.intern_block("minecraft:carrots[age=7]");
    let potatoes_id = world.intern_block("minecraft:potatoes[age=7]");
    let beetroots_id = world.intern_block("minecraft:beetroots[age=3]");
    let hay_id = world.intern_block("minecraft:hay_block[axis=y]");
    let water_id = world.intern_block("minecraft:water");
    let white_conc = world.intern_block("minecraft:white_concrete");
    let air_id = 0u16;

    // Apply OSM landuse surface overrides with natural multi-block texture variation
    for lu_idx in lu_indices {
        let lu = &osm.landuses[lu_idx];
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(w as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(l as i32 - 1);
        if x1 < x0 || z1 < z0 {
            continue;
        }

        let (block_name, biome_name) = match lu.kind.as_str() {
            "forest" | "wood" => ("minecraft:grass_block", Some("minecraft:forest")),
            "park" | "garden" | "meadow" | "grass" | "grassland" => {
                ("minecraft:grass_block", Some("minecraft:meadow"))
            }
            "farmland" => ("minecraft:farmland[moisture=7]", Some("minecraft:plains")),
            "sand" | "beach" => ("minecraft:sand", Some("minecraft:beach")),
            "bare_rock" | "scree" | "quarry" => ("minecraft:andesite", Some("minecraft:stony_peaks")),
            "parking" => ("minecraft:gray_concrete", None),
            "marketplace" | "pedestrian" | "plaza" => ("minecraft:light_gray_concrete", None),
            "industrial" | "construction" => ("minecraft:gravel", None),
            "wetland" => ("minecraft:mud", Some("minecraft:swamp")),
            "pitch" => ("minecraft:lime_concrete", None),
            "playground" => ("minecraft:smooth_sandstone", None),
            "cemetery" => ("minecraft:podzol", Some("minecraft:dark_forest")),
            "commercial" | "retail" => ("minecraft:polished_andesite", None),
            _ => continue,
        };

        let bid = world.intern_block(block_name);

        // PCA-oriented flat sports pitches (soccer/football/basketball fields aligned to real Earth angle!)
        if lu.kind == "pitch" {
            let mut pts: Vec<(i32, i32, i32)> = Vec::new();
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                        pts.push((x, z, world.get_surface_y(x, z)));
                    }
                }
            }
            if pts.len() >= 12 {
                let mut ys: Vec<i32> = pts.iter().map(|p| p.2).collect();
                ys.sort_unstable();
                let flat_y = ys[ys.len() / 2];
                let n_f = pts.len() as f64;
                let cx = pts.iter().map(|p| p.0 as f64 + 0.5).sum::<f64>() / n_f;
                let cz = pts.iter().map(|p| p.1 as f64 + 0.5).sum::<f64>() / n_f;
                let mut cxx = 0.0;
                let mut czz = 0.0;
                let mut cxz = 0.0;
                for &(px, pz, _) in &pts {
                    let dx = px as f64 + 0.5 - cx;
                    let dz = pz as f64 + 0.5 - cz;
                    cxx += dx * dx;
                    czz += dz * dz;
                    cxz += dx * dz;
                }
                let theta = 0.5 * (2.0 * cxz).atan2(cxx - czz);
                let ux = theta.cos();
                let uz = theta.sin();
                let nx = -uz;
                let nz = ux;
                let mut max_u = 1.0f64;
                let mut max_v = 1.0f64;
                for &(px, pz, _) in &pts {
                    let dx = px as f64 + 0.5 - cx;
                    let dz = pz as f64 + 0.5 - cz;
                    max_u = max_u.max((dx * ux + dz * uz).abs());
                    max_v = max_v.max((dx * nx + dz * nz).abs());
                }
                let green_alt = world.intern_block("minecraft:green_concrete");
                let span_diff = ys.last().copied().unwrap_or(flat_y) - ys.first().copied().unwrap_or(flat_y);
                let level_pitch = span_diff <= 4;

                for &(x, z, orig_sy) in &pts {
                    let py = if level_pitch {
                        if flat_y > orig_sy {
                            for fy in orig_sy..flat_y {
                                world.set_block_id(x, fy, z, dirt_id);
                            }
                        } else if flat_y < orig_sy {
                            for fy in (flat_y + 1)..=(orig_sy + 2) {
                                world.set_block_id(x, fy, z, air_id);
                            }
                        }
                        world.set_surface_y(x, z, flat_y);
                        flat_y
                    } else {
                        orig_sy
                    };
                    let dx = x as f64 + 0.5 - cx;
                    let dz = z as f64 + 0.5 - cz;
                    let u = dx * ux + dz * uz;
                    let v = dx * nx + dz * nz;
                    let is_border = (max_u - u.abs()).abs() < 0.75 && v.abs() <= max_v - 0.3
                        || (max_v - v.abs()).abs() < 0.75 && u.abs() <= max_u - 0.3;
                    let is_midline = max_u >= 8.0 && u.abs() < 0.52 && v.abs() <= max_v - 0.5;
                    let r_center = (u * u + v * v).sqrt();
                    let circle_r = (max_v * 0.28).clamp(2.2, 5.5);
                    let is_circle = max_u >= 10.0 && max_v >= 6.0 && (r_center - circle_r).abs() < 0.52;
                    let mowed_stripe = ((u / 3.0).floor() as i32).rem_euclid(2) == 0;
                    let turf = if mowed_stripe { bid } else { green_alt };
                    let out_b = if cfg.details.sports_pitches && (is_border || is_midline || is_circle) {
                        white_conc
                    } else {
                        turf
                    };
                    world.set_block_id(x, py, z, out_b);
                }
                continue;
            }
        }

        // Per-field crop selection & furrow angle so agricultural landscapes look rich & authentic!
        let field_hash = hash2d(x0, z0, cfg.seed.wrapping_add(lu_idx as u64 * 7919));
        let field_crop_id = match field_hash % 6 {
            0 | 1 => wheat_id,
            2 => carrots_id,
            3 => potatoes_id,
            4 => beetroots_id,
            _ => wheat_id,
        };
        let furrow_along_x = (field_hash >> 4) % 2 == 0;

        for z in z0..=z1 {
            for x in x0..=x1 {
                if !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                    continue;
                }
                let sy = world.get_surface_y(x, z);
                let h = hash2d(x, z, cfg.seed);

                // Clean parking lot with driving aisles & stalls
                if lu.kind == "parking" && cfg.details.parking_lots {
                    let in_row = z.rem_euclid(11) < 4 || (z.rem_euclid(11) >= 7 && z.rem_euclid(11) < 11);
                    let is_stall_line = in_row && x.rem_euclid(4) == 0 && x > x0 + 1 && x < x1 - 1 && z > z0 + 1 && z < z1 - 1;
                    let asphalt_var = if h % 9 == 0 { polished_andesite_id } else { bid };
                    world.set_block_id(x, sy, z, if is_stall_line { white_conc } else { asphalt_var });
                    continue;
                }

                // Natural multi-block surface dithering
                let varied_bid = match lu.kind.as_str() {
                    "forest" | "wood" => match h % 11 {
                        0 => podzol_id,
                        1 => coarse_dirt_id,
                        2 => moss_id,
                        _ => bid,
                    },
                    "park" | "garden" | "meadow" | "grass" | "grassland" => {
                        if h % 7 == 0 { moss_id } else { bid }
                    }
                    "sand" | "beach" => {
                        if h % 13 == 0 { sandstone_id } else { bid }
                    }
                    "marketplace" | "pedestrian" | "plaza" => {
                        if (x + z) % 2 == 0 {
                            bid
                        } else if h % 5 == 0 {
                            stone_bricks_id
                        } else {
                            polished_andesite_id
                        }
                    }
                    "wetland" => match h % 7 {
                        0 | 1 => bid,
                        2 | 3 => moss_id,
                        4 => podzol_id,
                        _ => grass_id,
                    },
                    "industrial" | "construction" => {
                        if h % 4 == 0 { andesite_id } else if h % 7 == 0 { coarse_dirt_id } else { bid }
                    }
                    "farmland" => farmland_wet_id,
                    _ => bid,
                };
                world.set_block_id(x, sy, z, varied_bid);

                // Farmland crops — NEVER place uncontained water on sloped hills (zero hillside floods!)
                if lu.kind == "farmland" && cfg.vegetation.crop_farmland {
                    let coord = if furrow_along_x { z } else { x };
                    let flat_basin = x > 0
                        && z > 0
                        && (x as usize) + 1 < w
                        && (z as usize) + 1 < l
                        && world.get_surface_y(x - 1, z) >= sy
                        && world.get_surface_y(x + 1, z) >= sy
                        && world.get_surface_y(x, z - 1) >= sy
                        && world.get_surface_y(x, z + 1) >= sy;
                    if coord.rem_euclid(9) == 0 && (x + z).rem_euclid(9) == 0 && flat_basin {
                        world.set_block_id(x, sy, z, water_id);
                    } else if coord.rem_euclid(7) == 3 {
                        // Tractor / walking furrow strip
                        if h % 160 == 0 && field_crop_id == wheat_id {
                            world.set_block_id(x, sy + 1, z, hay_id);
                        }
                    } else if h % 7 != 0 {
                        world.set_block_id(x, sy + 1, z, field_crop_id);
                    }
                }

                if let Some(bm) = biome_name {
                    if cfg.vegetation.biome_matching {
                        world.set_biome(x, z, bm);
                    }
                }
            }
        }
    }
}
