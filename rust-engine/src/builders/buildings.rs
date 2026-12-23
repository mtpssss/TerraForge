use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::palette::{roof_block_from_osm, wall_block_from_osm};
use crate::sources::osm::{OsmBuilding, OsmData};
use crate::world::VoxelWorld;

/// Shoelace formula for polygon area in square blocks
fn polygon_area_blocks(poly: &[(f64, f64)]) -> f64 {
    let n = poly.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        let (x0, z0) = poly[i];
        let (x1, z1) = poly[(i + 1) % n];
        sum += x0 * z1 - x1 * z0;
    }
    (sum * 0.5).abs()
}

fn polygon_center(poly: &[(f64, f64)]) -> (f64, f64) {
    if poly.is_empty() {
        return (0.0, 0.0);
    }
    let (mut sx, mut sz) = (0.0, 0.0);
    for &(x, z) in poly {
        sx += x;
        sz += z;
    }
    (sx / poly.len() as f64, sz / poly.len() as f64)
}

/// Realistic floor-to-floor height in meters depending on building type/use
fn floor_height_for_type(btype: &str, buse: Option<&str>, default_mpl: f64) -> f64 {
    let key = if btype != "yes" { btype } else { buse.unwrap_or("yes") };
    match key {
        "garage" | "garages" | "shed" | "hut" | "cabin" | "kiosk" | "greenhouse" | "carport" => 2.9,
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" | "villa" => 3.0,
        "apartments" | "residential" | "dormitory" => default_mpl.clamp(2.9, 3.6),
        "office" | "hotel" | "hospital" | "university" | "college" => 3.9,
        "school" | "kindergarten" | "civic" | "public" | "townhall" => 3.8,
        "retail" | "supermarket" | "mall" | "commercial" => 4.6,
        "industrial" | "warehouse" | "hangar" | "factory" | "manufacture" => 6.2,
        "train_station" | "transportation" | "sports_hall" | "stadium" => 7.0,
        "church" | "cathedral" | "chapel" | "mosque" | "temple" | "synagogue" => 6.5,
        _ => default_mpl.clamp(2.8, 4.2),
    }
}

/// Infer realistic number of levels when OSM lacks explicit height & building:levels
fn infer_levels_from_type_and_area(
    b: &OsmBuilding,
    area_m2: f64,
    default_levels: u32,
) -> f64 {
    let key = if b.building_type != "yes" {
        b.building_type.as_str()
    } else {
        b.building_use.as_deref().unwrap_or("yes")
    };
    let jitter = ((b.id.wrapping_mul(2654435761)) % 100) as f64 / 100.0;

    match key {
        "garage" | "garages" | "shed" | "kiosk" | "hut" | "cabin" | "carport" | "outbuilding"
        | "greenhouse" | "roof" | "service" => 1.0,
        "bunker" => 1.0,
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" => {
            if area_m2 > 140.0 { 2.0 } else if area_m2 > 80.0 && jitter > 0.35 { 2.0 } else { 1.0 }
        }
        "villa" => 2.0 + if jitter > 0.5 { 1.0 } else { 0.0 },
        "retail" | "supermarket" => {
            if area_m2 > 1500.0 { 2.0 } else { 1.0 + if jitter > 0.7 { 1.0 } else { 0.0 } }
        }
        "mall" => 3.0 + if area_m2 > 3000.0 { 1.0 } else { 0.0 },
        "industrial" | "warehouse" | "hangar" | "factory" | "manufacture" => {
            if area_m2 > 1800.0 { 2.0 } else { 1.0 }
        }
        "school" | "kindergarten" => 2.0 + if area_m2 > 600.0 { 1.0 } else { 0.0 },
        "civic" | "public" | "townhall" | "university" | "college" | "hospital" => {
            if area_m2 > 1200.0 { 5.0 } else { 3.0 + (jitter * 2.0).floor() }
        }
        "office" | "hotel" => {
            let base = if area_m2 > 900.0 { 7.0 } else if area_m2 > 450.0 { 5.0 } else { 3.0 };
            base + (jitter * 4.0).floor()
        }
        "commercial" => {
            if area_m2 > 800.0 { 4.0 + (jitter * 2.0).floor() } else { 2.0 + (jitter * 2.0).floor() }
        }
        "apartments" | "residential" | "dormitory" => {
            if area_m2 > 1200.0 {
                7.0 + (jitter * 5.0).floor()
            } else if area_m2 > 600.0 {
                5.0 + (jitter * 4.0).floor()
            } else if area_m2 > 220.0 {
                3.0 + (jitter * 3.0).floor()
            } else {
                2.0 + (jitter * 2.0).floor()
            }
        }
        "church" | "cathedral" => 2.5,
        "chapel" | "mosque" | "temple" | "synagogue" => 2.0,
        "tower" | "water_tower" => 6.0 + (jitter * 3.0).floor(),
        "silo" => 3.5,
        "train_station" | "sports_hall" | "stadium" | "grandstand" => 1.8,
        _ => {
            // Generic "building=yes": scale sensibly by footprint size
            if area_m2 < 45.0 {
                1.0
            } else if area_m2 < 120.0 {
                (default_levels.min(2) as f64) + if jitter > 0.65 { 1.0 } else { 0.0 }
            } else if area_m2 < 450.0 {
                (default_levels as f64).max(2.0) + (jitter * 1.6).floor()
            } else {
                (default_levels as f64).max(4.0) + (jitter * 3.0).floor()
            }
        }
    }
}

/// Infer authentic roof shape when OSM doesn't specify roof:shape (avoids turning everything flat!)
fn infer_roof_shape(b: &OsmBuilding, area_m2: f64, default_style: &str) -> String {
    if b.has_explicit_roof_shape {
        return b.roof_shape.clone();
    }
    if default_style != "auto" && !default_style.is_empty() {
        return default_style.to_string();
    }
    let h = b.id.wrapping_mul(2654435761) % 100;
    match b.building_type.as_str() {
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" | "cabin" | "hut"
        | "shed" => if h < 70 { "gabled" } else { "hipped" }.to_string(),
        "villa" | "school" | "kindergarten" | "civic" | "public" | "townhall" => "hipped".to_string(),
        "church" | "cathedral" | "chapel" => "gabled".to_string(),
        "mosque" | "synagogue" => "dome".to_string(),
        "tower" | "water_tower" => "pyramidal".to_string(),
        "garage" | "garages" | "industrial" | "warehouse" | "hangar" => {
            if h < 45 { "gabled" } else { "flat" }.to_string()
        }
        "office" | "commercial" | "mall" | "supermarket" => "flat".to_string(),
        "apartments" | "residential" | "dormitory" => {
            if h < 45 {
                "hipped"
            } else if h < 75 {
                "gabled"
            } else {
                "flat"
            }
            .to_string()
        }
        _ => {
            // Generic "building=yes" — rich mix so neighborhoods never look flat and lifeless!
            if area_m2 < 240.0 {
                if h < 60 { "gabled" } else { "hipped" }.to_string()
            } else if area_m2 < 750.0 {
                if h < 45 {
                    "hipped"
                } else if h < 78 {
                    "gabled"
                } else {
                    "flat"
                }
                .to_string()
            } else if h < 35 {
                "hipped".to_string()
            } else {
                "flat".to_string()
            }
        }
    }
}

pub fn build_buildings(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.buildings.enabled {
        return;
    }

    let scale = cfg.scale_meters_per_block.max(0.25);
    let glass_id = if !cfg.palette.window_block.is_empty() && cfg.palette.window_block != "auto" {
        world.intern_block(&cfg.palette.window_block)
    } else {
        world.intern_block("minecraft:light_gray_stained_glass")
    };
    let tinted_glass_id = if cfg.palette.override_osm_materials && cfg.palette.window_block != "auto" {
        glass_id
    } else {
        world.intern_block("minecraft:gray_stained_glass")
    };
    let modern_glass_id = if cfg.palette.override_osm_materials && cfg.palette.window_block != "auto" {
        glass_id
    } else {
        world.intern_block("minecraft:cyan_stained_glass")
    };
    let floor_id = if !cfg.palette.floor_block.is_empty() && cfg.palette.floor_block != "auto" {
        world.intern_block(&cfg.palette.floor_block)
    } else {
        world.intern_block("minecraft:oak_planks")
    };
    let light_id = world.intern_block("minecraft:sea_lantern");
    let plinth_id = if !cfg.palette.plinth_block.is_empty() && cfg.palette.plinth_block != "auto" {
        world.intern_block(&cfg.palette.plinth_block)
    } else {
        world.intern_block("minecraft:polished_andesite")
    };
    let cornice_id = world.intern_block("minecraft:smooth_stone");
    let pilaster_id = world.intern_block("minecraft:stone_bricks");
    let door_lower_id = world.intern_block("minecraft:dark_oak_door[half=lower]");
    let door_upper_id = world.intern_block("minecraft:dark_oak_door[half=upper]");
    let parapet_id = world.intern_block("minecraft:smooth_stone_slab");
    let ac_id = world.intern_block("minecraft:polished_andesite");
    let skylight_id = world.intern_block("minecraft:glass");
    let spire_id = world.intern_block("minecraft:iron_bars");
    let air_id = 0u16;

    // Pass 1: Collect known heights from explicitly tagged buildings for spatial neighbor inference
    let known_heights: Vec<(f64, f64, f64)> = osm
        .buildings
        .iter()
        .filter_map(|b| {
            let fpl = floor_height_for_type(
                &b.building_type,
                b.building_use.as_deref(),
                cfg.buildings.meters_per_level,
            );
            let h = if b.height_m > 0.5 {
                b.height_m
            } else if b.levels > 0 {
                b.levels as f64 * fpl + b.roof_levels as f64 * 2.6
            } else {
                return None;
            };
            let (cx, cz) = polygon_center(&b.polygon);
            Some((cx, cz, h))
        })
        .collect();

    let neighbor_radius_sq = (85.0 / scale).powi(2);

    // Pass 2: Build each building with smart resolved height & architectural details
    for b in &osm.buildings {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(world.width as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(world.length as i32 - 1);
        if x1 <= x0 || z1 <= z0 {
            continue;
        }

        // Compute ground base Y using median of footprint elevations (prevents floating on slopes)
        let mut elevs: Vec<i32> = Vec::new();
        let mut low_y = i32::MAX;
        let mut footprint = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                let pz = z as f64 + 0.5;
                if point_in_polygon(px, pz, &b.polygon)
                    && !b.holes.iter().any(|h| point_in_polygon(px, pz, h))
                {
                    let sy = world.get_surface_y(x, z);
                    elevs.push(sy);
                    if sy < low_y { low_y = sy; }
                    footprint.push((x, z));
                }
            }
        }
        if footprint.is_empty() {
            continue;
        }
        elevs.sort_unstable();
        let base_y = elevs[elevs.len() / 2];

        let area_m2 = polygon_area_blocks(&b.polygon) * scale * scale;
        let floor_h_m = floor_height_for_type(
            &b.building_type,
            b.building_use.as_deref(),
            cfg.buildings.meters_per_level,
        );

        // Smart multi-signal height resolution
        let height_m = if b.height_m > 0.5 {
            // Priority 1: Explicit OSM height tag
            b.height_m
        } else if b.levels > 0 {
            // Priority 2: Explicit building:levels * type-aware floor height + attic levels
            b.levels as f64 * floor_h_m + b.roof_levels as f64 * 2.6
        } else {
            // Priority 3: Type + footprint area heuristic
            let type_est =
                infer_levels_from_type_and_area(b, area_m2, cfg.buildings.default_levels) * floor_h_m;

            // Priority 4: Blend with nearby buildings with known heights (for generic "yes" buildings)
            if b.building_type == "yes" && !known_heights.is_empty() {
                let (bcx, bcz) = polygon_center(&b.polygon);
                let mut w_sum = 0.0;
                let mut h_sum = 0.0;
                for &(kx, kz, kh) in &known_heights {
                    let d2 = (kx - bcx).powi(2) + (kz - bcz).powi(2);
                    if d2 <= neighbor_radius_sq {
                        let w = 1.0 / (d2 + 12.0);
                        w_sum += w;
                        h_sum += kh * w;
                    }
                }
                if w_sum > 0.0 {
                    let neighbor_avg = h_sum / w_sum;
                    // Smooth blend so nearby skyscrapers lift untagged buildings naturally
                    type_est * 0.35 + neighbor_avg * 0.65
                } else {
                    type_est
                }
            } else {
                type_est
            }
        };

        let wall_h = ((height_m * cfg.buildings.height_multiplier) / scale)
            .round()
            .clamp(3.0, 180.0) as i32;
        let level_h = (floor_h_m / scale).round().clamp(3.0, 7.0) as i32;

        let wall_name: &str = if cfg.palette.override_osm_materials
            && cfg.palette.wall_block != "auto"
            && !cfg.palette.wall_block.is_empty()
        {
            cfg.palette.wall_block.as_str()
        } else if b.material.is_none()
            && b.color.is_none()
            && cfg.palette.wall_block != "auto"
            && !cfg.palette.wall_block.is_empty()
        {
            cfg.palette.wall_block.as_str()
        } else {
            wall_block_from_osm(
                if cfg.buildings.use_osm_materials { b.material.as_deref() } else { None },
                if cfg.buildings.use_osm_colors { b.color.as_deref() } else { None },
                b.id,
            )
        };
        let roof_name: &str = if cfg.palette.override_osm_materials
            && cfg.palette.roof_block != "auto"
            && !cfg.palette.roof_block.is_empty()
        {
            cfg.palette.roof_block.as_str()
        } else if b.roof_material.is_none()
            && b.roof_color.is_none()
            && cfg.palette.roof_block != "auto"
            && !cfg.palette.roof_block.is_empty()
        {
            cfg.palette.roof_block.as_str()
        } else {
            roof_block_from_osm(
                if cfg.buildings.use_osm_materials { b.roof_material.as_deref() } else { None },
                if cfg.buildings.use_osm_colors { b.roof_color.as_deref() } else { None },
                b.id.wrapping_add(7),
            )
        };
        let wall_id = world.intern_block(wall_name);
        let roof_id = world.intern_block(roof_name);

        let min_h_effective = if b.min_height_m > 0.1 {
            b.min_height_m
        } else {
            b.min_level as f64 * floor_h_m
        };
        let min_y_off = ((min_h_effective / scale).round() as i32).max(0);
        let start_y = base_y + 1 + min_y_off;
        let top_y = (start_y + wall_h - 1).min(310);

        let resolved_roof = infer_roof_shape(b, area_m2, &cfg.palette.default_roof_style);
        let is_modern_glass = matches!(b.building_type.as_str(), "office" | "hotel")
            && b.material.as_deref() == Some("glass");
        let is_windowless = matches!(
            b.building_type.as_str(),
            "garage" | "garages" | "shed" | "silo" | "bunker"
        );
        let is_retail = matches!(b.building_type.as_str(), "retail" | "commercial" | "mall");
        let is_tall_tower = wall_h >= 24;
        let win_block = if is_modern_glass {
            modern_glass_id
        } else if is_tall_tower || matches!(b.building_type.as_str(), "office" | "hotel") {
            tinted_glass_id
        } else {
            glass_id
        };

        // Quick lookup mask for perimeter detection
        let fw = (x1 - x0 + 1) as usize;
        let fl = (z1 - z0 + 1) as usize;
        let mut inside = vec![false; fw * fl];
        for &(x, z) in &footprint {
            inside[(z - z0) as usize * fw + (x - x0) as usize] = true;
        }
        let is_in = |x: i32, z: i32| -> bool {
            if x < x0 || x > x1 || z < z0 || z > z1 {
                return false;
            }
            inside[(z - z0) as usize * fw + (x - x0) as usize]
        };

        let cx = (x0 + x1) / 2;
        let cx_f = (x0 + x1) as f64 * 0.5;
        let cz_f = (z0 + z1) as f64 * 0.5;
        let half_span_x = ((x1 - x0) as f64 * 0.5).max(1.0);
        let half_span_z = ((z1 - z0) as f64 * 0.5).max(1.0);

        // Pick a guaranteed real perimeter edge block for the entrance door
        let mut door_pos: Option<(i32, i32)> = None;
        if cfg.buildings.doors && footprint.len() >= 12 {
            let mut best_dist = i64::MAX;
            for &(x, z) in &footprint {
                let is_s_edge = !is_in(x, z + 1);
                let is_e = !is_in(x - 1, z) || !is_in(x + 1, z) || !is_in(x, z - 1) || is_s_edge;
                if is_e {
                    let score = ((x - cx) as i64).pow(2) + ((z - z1) as i64).pow(2) + if is_s_edge { 0 } else { 500 };
                    if score < best_dist {
                        best_dist = score;
                        door_pos = Some((x, z));
                    }
                }
            }
        }

        for &(x, z) in &footprint {
            let out_w = !is_in(x - 1, z);
            let out_e = !is_in(x + 1, z);
            let out_n = !is_in(x, z - 1);
            let out_s = !is_in(x, z + 1);
            let is_edge = out_w || out_e || out_n || out_s;
            let is_corner = (out_w || out_e) && (out_n || out_s);
            let is_ns_wall = out_n || out_s;

            // Solid foundation down to terrain on slopes
            if cfg.buildings.foundations && low_y < base_y {
                let sy = world.get_surface_y(x, z);
                for y in sy..start_y {
                    world.set_block_id(x, y, z, plinth_id);
                }
            }

            if is_edge {
                let win_step = if is_modern_glass {
                    2
                } else {
                    cfg.buildings.window_spacing.max(2) as i32
                };
                // Properly aligned orthogonal window grid (NO diagonal zebra stripes!)
                let coord_along = if is_ns_wall { x - x0 } else { z - z0 };
                let is_win_col = !is_corner && (coord_along.rem_euclid(win_step) == 1);
                let is_door_col = door_pos == Some((x, z));

                for y in start_y..=top_y {
                    let rel_y = y - start_y;
                    let is_floor_band = rel_y % level_h == 0;

                    if is_door_col && (rel_y == 0 || rel_y == 1) {
                        let facing = if out_s {
                            "south"
                        } else if out_n {
                            "north"
                        } else if out_e {
                            "east"
                        } else {
                            "west"
                        };
                        let half = if rel_y == 0 { "lower" } else { "upper" };
                        let door_str = format!("minecraft:dark_oak_door[facing={facing},half={half}]");
                        let _ = (door_lower_id, door_upper_id);
                        world.set_block(x, y, z, &door_str);
                        continue;
                    }

                    // Structural corner pilasters for crisp architectural definition
                    if is_corner && wall_h >= 6 && !is_modern_glass {
                        world.set_block_id(
                            x,
                            y,
                            z,
                            if rel_y == 0 || y == top_y { plinth_id } else { pilaster_id },
                        );
                        continue;
                    }

                    // Ground-floor stone plinth & top cornice band for taller buildings
                    if rel_y == 0 && wall_h >= 5 && !is_retail {
                        world.set_block_id(x, y, z, plinth_id);
                        continue;
                    }
                    if y == top_y && wall_h >= 8 && resolved_roof == "flat" {
                        world.set_block_id(x, y, z, cornice_id);
                        continue;
                    }

                    // Clean window row height inside each floor
                    let in_window_row = if level_h >= 4 {
                        (rel_y % level_h) >= 1 && (rel_y % level_h) <= (level_h - 2)
                    } else {
                        (rel_y % level_h) == 1
                    };

                    let use_glass = cfg.buildings.windows
                        && !is_windowless
                        && !is_floor_band
                        && rel_y >= 1
                        && rel_y < wall_h - 1
                        && ((is_win_col && in_window_row) || (is_retail && !is_corner && rel_y < level_h));
                    world.set_block_id(x, y, z, if use_glass { win_block } else { wall_id });
                }
            } else if cfg.buildings.interiors {
                for y in start_y..=top_y {
                    let rel_y = y - start_y;
                    if rel_y == 0 || rel_y % level_h == 0 {
                        world.set_block_id(x, y, z, floor_id);
                    } else if cfg.buildings.interior_lighting
                        && (rel_y % level_h == level_h - 1)
                        && (x % 5 == 0 && z % 5 == 0)
                    {
                        world.set_block_id(x, y, z, light_id);
                    } else {
                        world.set_block_id(x, y, z, air_id);
                    }
                }
            }

            // Roof generation
            let roof_y = top_y + 1;
            if cfg.buildings.roof_shapes {
                let dx = (x as f64 - cx_f).abs() / half_span_x;
                let dz = (z as f64 - cz_f).abs() / half_span_z;
                let rh = ((b.roof_height_m.max(4.4) / scale).round() as i32).clamp(3, 14);

                match resolved_roof.as_str() {
                    "gabled" => {
                        let along_x = half_span_x >= half_span_z;
                        let d = if along_x { dz } else { dx };
                        let is_gable_end = if along_x { out_w || out_e } else { out_n || out_s };
                        let extra = ((1.0 - d) * rh as f64).round() as i32;
                        let top_ry = (roof_y + extra).min(315);
                        if is_gable_end && top_ry > roof_y {
                            // Keep authentic triangular gable end wall with roof cap on top!
                            for ry in roof_y..top_ry {
                                world.set_block_id(x, ry, z, wall_id);
                            }
                            world.set_block_id(x, top_ry, z, roof_id);
                        } else {
                            // Hollow attic under sloped roof cap
                            if top_ry > roof_y {
                                for ry in roof_y..top_ry {
                                    world.set_block_id(x, ry, z, air_id);
                                }
                            }
                            world.set_block_id(x, top_ry, z, roof_id);
                            if top_ry > roof_y {
                                world.set_block_id(x, top_ry - 1, z, roof_id);
                            }
                        }
                    }
                    "hipped" | "pyramidal" => {
                        let d = dx.max(dz);
                        let extra = ((1.0 - d) * rh as f64).round() as i32;
                        let top_ry = (roof_y + extra).min(315);
                        if top_ry > roof_y + 1 {
                            for ry in roof_y..(top_ry - 1) {
                                world.set_block_id(x, ry, z, air_id);
                            }
                        }
                        for ry in (top_ry - 1).max(roof_y)..=top_ry {
                            world.set_block_id(x, ry, z, roof_id);
                        }
                    }
                    "dome" => {
                        let r2 = dx * dx + dz * dz;
                        let extra = ((1.0 - r2).max(0.0).sqrt() * rh as f64).round() as i32;
                        let top_ry = (roof_y + extra).min(315);
                        if top_ry > roof_y + 1 {
                            for ry in roof_y..(top_ry - 1) {
                                world.set_block_id(x, ry, z, air_id);
                            }
                        }
                        for ry in (top_ry - 1).max(roof_y)..=top_ry {
                            world.set_block_id(x, ry, z, roof_id);
                        }
                    }
                    _ => {
                        // Flat roof with clean perimeter parapet, skylights & grouped HVAC units
                        world.set_block_id(x, roof_y, z, roof_id);
                        if cfg.buildings.roof_details {
                            if is_corner {
                                world.set_block_id(x, roof_y + 1, z, cornice_id);
                            } else if is_edge {
                                world.set_block_id(x, roof_y + 1, z, parapet_id);
                            } else if (x - x0) % 9 >= 4 && (x - x0) % 9 <= 5 && (z - z0) % 9 >= 4 && (z - z0) % 9 <= 5 && fw > 12 && fl > 12 {
                                world.set_block_id(x, roof_y + 1, z, ac_id);
                            } else if hash2d(x / 3, z / 3, b.id) % 29 == 0 && (x - x0) > 2 && (x1 - x) > 2 && (z - z0) > 2 && (z1 - z) > 2 {
                                world.set_block_id(x, roof_y, z, skylight_id);
                            }
                        }
                    }
                }
            } else {
                world.set_block_id(x, roof_y, z, roof_id);
            }
        }

        // Add subtle spire finial on churches, cathedrals, mosques, towers
        if matches!(
            b.building_type.as_str(),
            "church" | "cathedral" | "mosque" | "tower" | "water_tower"
        ) {
            let sx = cx_f.round() as i32;
            let sz = cz_f.round() as i32;
            let (peak_y, _) = world.highest_solid_y(sx, sz);
            for dy in 1..=3 {
                world.set_block_id(sx, (peak_y + dy).min(318), sz, spire_id);
            }
        }
    }
}
