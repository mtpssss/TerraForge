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

    let max_y = cfg.elevation.max_height_y.clamp(80, 318);
    let scale_m = cfg.scale_meters_per_block.max(0.25);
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
                        // Never paint deep black/charcoal/mud blotches from aerial shadows on dry terrain
                        if matches!(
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
    let wheat_id = world.intern_block("minecraft:wheat[age=7]");
    let white_conc = world.intern_block("minecraft:white_concrete");

    // Apply OSM landuse surface overrides with natural multi-block texture variation
    for lu_idx in lu_indices {
        let lu = &osm.landuses[lu_idx];
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(w as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(l as i32 - 1);

        let (block_name, biome_name) = match lu.kind.as_str() {
            "forest" | "wood" => ("minecraft:grass_block", Some("minecraft:forest")),
            "park" | "garden" | "meadow" | "grass" | "grassland" => {
                ("minecraft:grass_block", Some("minecraft:meadow"))
            }
            "farmland" => ("minecraft:farmland", Some("minecraft:plains")),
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

        for z in z0..=z1 {
            for x in x0..=x1 {
                if !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                    continue;
                }
                let sy = world.get_surface_y(x, z);
                let h = hash2d(x, z, cfg.seed);

                // Sports pitch painted lines
                if lu.kind == "pitch" && cfg.details.sports_pitches {
                    let is_edge = (x == x0 + 1 || x == x1 - 1 || z == z0 + 1 || z == z1 - 1)
                        || (z == (z0 + z1) / 2);
                    world.set_block_id(x, sy, z, if is_edge { white_conc } else { bid });
                    continue;
                }

                // Parking lot painted stalls
                if lu.kind == "parking" && cfg.details.parking_lots {
                    let is_line = (x % 4 == 0) && (z % 10 < 6);
                    world.set_block_id(x, sy, z, if is_line { white_conc } else { bid });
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
                    _ => bid,
                };
                world.set_block_id(x, sy, z, varied_bid);

                // Farmland crops
                if lu.kind == "farmland" && cfg.vegetation.crop_farmland {
                    if x % 8 == 0 {
                        world.set_block(x, sy, z, "minecraft:water");
                    } else if h % 2 == 0 {
                        world.set_block_id(x, sy + 1, z, wheat_id);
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
