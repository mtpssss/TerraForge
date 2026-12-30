use crate::builders::{dist_point_to_segment, hash2d};
use crate::config::GenerationConfig;
use crate::sources::osm::{OsmData, OsmRoad};
use crate::world::VoxelWorld;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoadStyle {
    Highway,     // motorway / trunk (wide asphalt, edge lines, multi-lane dashes, shoulders, guardrails)
    MajorUrban,  // primary / secondary / tertiary (weathered asphalt, markings, crosswalks, curbs, sidewalks)
    LocalAsphalt,// residential / living_street / unclassified / service (lighter urban asphalt, subtle curbs)
    Cobble,      // cobblestone / sett / historic street
    Concrete,    // concrete plates / slabs
    Gravel,      // gravel / compacted / track grade2-3 (textured gravel + andesite + dirt shoulders)
    Dirt,        // dirt / earth / mud / unpaved / track grade4-5 (coarse_dirt + packed_mud + dirt_path ruts)
    Sand,        // sand track
    Wood,        // boardwalk / timber
    Pedestrian,  // pedestrian plaza paving
    Cycleway,    // red/brown terracotta bike lane with white center stripe
    Footway,     // neat stone walkway
    Trail,       // forest/rural path (dirt_path / gravel)
    Steps,       // stone steps
}

fn classify_road(road: &OsmRoad) -> RoadStyle {
    let hw = road.highway_type.as_str();
    let surf = road.surface.as_deref().unwrap_or("").to_lowercase();
    let tt = road.tracktype.as_deref().unwrap_or("").to_lowercase();

    // Explicit OSM surface tag takes highest priority (except bridges/steps/cycleways)
    if hw == "steps" {
        return RoadStyle::Steps;
    }
    if hw == "cycleway" {
        return RoadStyle::Cycleway;
    }
    if matches!(surf.as_str(), "cobblestone" | "sett" | "unhewn_cobblestone" | "paving_stones:30") {
        return RoadStyle::Cobble;
    }
    if matches!(surf.as_str(), "gravel" | "fine_gravel" | "compacted" | "pebblestone" | "crushed_limestone") {
        return RoadStyle::Gravel;
    }
    if matches!(surf.as_str(), "dirt" | "earth" | "ground" | "mud" | "unpaved" | "grass" | "soil" | "clay") {
        return RoadStyle::Dirt;
    }
    if surf == "sand" {
        return RoadStyle::Sand;
    }
    if matches!(surf.as_str(), "wood" | "timber") {
        return RoadStyle::Wood;
    }
    if matches!(surf.as_str(), "concrete" | "concrete:plates" | "concrete:lanes") {
        return RoadStyle::Concrete;
    }

    match hw {
        "motorway" | "motorway_link" | "trunk" | "trunk_link" => RoadStyle::Highway,
        "primary" | "primary_link" | "secondary" | "secondary_link" | "tertiary" | "tertiary_link" => {
            RoadStyle::MajorUrban
        }
        "pedestrian" => RoadStyle::Pedestrian,
        "footway" => {
            if surf == "paving_stones" {
                RoadStyle::Pedestrian
            } else {
                RoadStyle::Footway
            }
        }
        "path" | "bridleway" => RoadStyle::Trail,
        "track" => match tt.as_str() {
            "grade1" => RoadStyle::Concrete,
            "grade2" | "grade3" => RoadStyle::Gravel,
            _ => RoadStyle::Dirt,
        },
        "residential" | "living_street" | "unclassified" | "service" => {
            if tt == "grade2" || tt == "grade3" {
                RoadStyle::Gravel
            } else if tt == "grade4" || tt == "grade5" {
                RoadStyle::Dirt
            } else {
                RoadStyle::LocalAsphalt
            }
        }
        _ => RoadStyle::LocalAsphalt,
    }
}

fn road_priority(style: RoadStyle, is_bridge: bool) -> u8 {
    let base = match style {
        RoadStyle::Trail | RoadStyle::Footway | RoadStyle::Steps => 0,
        RoadStyle::Dirt | RoadStyle::Sand | RoadStyle::Wood => 1,
        RoadStyle::Gravel => 2,
        RoadStyle::Cycleway | RoadStyle::Pedestrian => 3,
        RoadStyle::LocalAsphalt | RoadStyle::Cobble | RoadStyle::Concrete => 4,
        RoadStyle::MajorUrban => 5,
        RoadStyle::Highway => 6,
    };
    if is_bridge { base + 10 } else { base }
}

pub fn build_roads(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.roads.enabled || osm.roads.is_empty() {
        return;
    }

    let scale = cfg.scale_meters_per_block.max(0.25);
    let asphalt_id = if !cfg.palette.road_block.is_empty() && cfg.palette.road_block != "auto" {
        world.intern_block(&cfg.palette.road_block)
    } else {
        world.intern_block("minecraft:gray_concrete")
    };
    let asphalt_alt_id = if cfg.palette.override_osm_materials && cfg.palette.road_block != "auto" {
        asphalt_id
    } else {
        world.intern_block("minecraft:cyan_terracotta")
    };
    let blackstone_id = if cfg.palette.override_osm_materials && cfg.palette.road_block != "auto" {
        asphalt_id
    } else {
        world.intern_block("minecraft:polished_blackstone")
    };
    let local_asphalt_id = if cfg.palette.override_osm_materials && cfg.palette.road_block != "auto" {
        asphalt_id
    } else {
        world.intern_block("minecraft:gray_terracotta")
    };
    let sidewalk_id = if !cfg.palette.sidewalk_block.is_empty() && cfg.palette.sidewalk_block != "auto" {
        world.intern_block(&cfg.palette.sidewalk_block)
    } else {
        world.intern_block("minecraft:smooth_stone")
    };
    let curb_id = world.intern_block("minecraft:polished_andesite");
    let white_line_id = world.intern_block("minecraft:white_concrete");
    let yellow_line_id = world.intern_block("minecraft:yellow_concrete");
    let cobble_id = world.intern_block("minecraft:cobblestone");
    let mossy_cobble_id = world.intern_block("minecraft:mossy_cobblestone");
    let andesite_id = world.intern_block("minecraft:andesite");
    let gravel_id = world.intern_block("minecraft:gravel");
    let dirt_id = world.intern_block("minecraft:coarse_dirt");
    let packed_mud_id = world.intern_block("minecraft:packed_mud");
    let dirt_path_id = world.intern_block("minecraft:dirt_path");
    let sand_id = world.intern_block("minecraft:sand");
    let sandstone_id = world.intern_block("minecraft:sandstone");
    let wood_id = world.intern_block("minecraft:oak_planks");
    let concrete_road_id = world.intern_block("minecraft:light_gray_concrete");
    let stone_bricks_id = world.intern_block("minecraft:stone_bricks");
    let cycle_id = world.intern_block("minecraft:terracotta");
    let cycle_alt_id = world.intern_block("minecraft:brown_terracotta");
    let fence_id = world.intern_block("minecraft:iron_bars");
    let guardrail_id = world.intern_block("minecraft:stone_brick_wall");
    let pillar_id = world.intern_block("minecraft:stone_bricks");
    let embankment_dirt_id = world.intern_block("minecraft:dirt");
    let grass_bevel_id = world.intern_block("minecraft:grass_block");
    let air_id = 0u16;
    let _ = fence_id;

    // Track every road pixel so streetlights, trees & bushes NEVER spawn on a road or intersection!
    let mut road_deck_mask = vec![false; world.width * world.length];
    let mut parking_mask = vec![false; world.width * world.length];
    for lu in &osm.landuses {
        if lu.kind != "parking" || lu.polygon.len() < 3 {
            continue;
        }
        let (pmin_x, pmin_z, pmax_x, pmax_z) = crate::builders::polygon_bbox(&lu.polygon);
        let px0 = (pmin_x.floor() as i32).max(0);
        let pz0 = (pmin_z.floor() as i32).max(0);
        let px1 = (pmax_x.ceil() as i32).min(world.width as i32 - 1);
        let pz1 = (pmax_z.ceil() as i32).min(world.length as i32 - 1);
        for pz in pz0..=pz1 {
            for px in px0..=px1 {
                if crate::builders::point_in_polygon(px as f64 + 0.5, pz as f64 + 0.5, &lu.polygon) {
                    parking_mask[pz as usize * world.width + px as usize] = true;
                }
            }
        }
    }
    let mut lamp_candidates: Vec<(i32, i32, bool)> = Vec::new(); // (x, z, is_highway)
    let mut bridge_rail_cells: std::collections::HashSet<(i32, i32, i32)> =
        std::collections::HashSet::new();

    // Render order: trails/dirt/gravel FIRST, major highways & bridges LAST so intersections stay crisp!
    let mut order: Vec<(usize, RoadStyle, u8)> = osm
        .roads
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let st = classify_road(r);
            (i, st, road_priority(st, r.is_bridge))
        })
        .collect();
    order.sort_by_key(|&(_, _, p)| p);

    for (road_idx, style, _) in order {
        let road = &osm.roads[road_idx];
        let base_w = (road.width_m / scale) * cfg.roads.highway_width_scale;
        let half_w = match style {
            RoadStyle::Highway => (base_w * 0.5).clamp(3.2, 16.0),
            RoadStyle::MajorUrban => (base_w * 0.5).clamp(2.2, 12.0),
            RoadStyle::LocalAsphalt | RoadStyle::Cobble | RoadStyle::Concrete => {
                (base_w * 0.5).clamp(1.6, 8.0)
            }
            RoadStyle::Gravel => (base_w * 0.5).clamp(1.4, 5.5),
            RoadStyle::Dirt | RoadStyle::Sand => (base_w * 0.5).clamp(1.2, 4.0),
            RoadStyle::Pedestrian => (base_w * 0.5).clamp(1.8, 7.0),
            RoadStyle::Cycleway => (base_w * 0.5).clamp(1.0, 2.5),
            RoadStyle::Footway | RoadStyle::Trail | RoadStyle::Steps | RoadStyle::Wood => {
                (base_w * 0.5).clamp(0.85, 2.2)
            }
        };

        let is_major = matches!(style, RoadStyle::Highway | RoadStyle::MajorUrban);
        let is_highway = style == RoadStyle::Highway;
        let is_paved_street = matches!(
            style,
            RoadStyle::Highway | RoadStyle::MajorUrban | RoadStyle::LocalAsphalt | RoadStyle::Cobble | RoadStyle::Concrete
        );
        let is_unpaved = matches!(style, RoadStyle::Gravel | RoadStyle::Dirt | RoadStyle::Sand | RoadStyle::Trail);
        let has_shoulder = is_highway || (style == RoadStyle::Gravel && half_w >= 1.8) || (style == RoadStyle::Dirt && half_w >= 1.5);
        let shoulder_w: f64 = if is_highway {
            1.6
        } else if has_shoulder {
            0.95
        } else {
            0.0
        };
        let has_sidewalk = cfg.roads.sidewalks
            && matches!(style, RoadStyle::MajorUrban | RoadStyle::LocalAsphalt | RoadStyle::Cobble | RoadStyle::Concrete)
            && half_w >= 2.0;
        let sidewalk_w: f64 = if has_sidewalk { 1.45 } else { 0.0 };
        let outer_w = half_w + shoulder_w.max(sidewalk_w);
        let bevel_w = if is_major || has_shoulder || has_sidewalk { 2.0 } else { 0.0 };
        let scan_w = outer_w + bevel_w;
        let outer = scan_w.ceil() as i32 + 1;

        // Precompute full polyline arc-length & smoothed vertex elevations so roads glide smoothly
        // over raster DEM bumps and bridges connect flush (+0) at both approaches!
        let n_pts = road.points.len();
        let mut cum_len = vec![0.0f64; n_pts];
        for i in 1..n_pts {
            let dx = road.points[i].0 - road.points[i - 1].0;
            let dz = road.points[i].1 - road.points[i - 1].1;
            cum_len[i] = cum_len[i - 1] + (dx * dx + dz * dz).sqrt();
        }
        let total_len = *cum_len.last().unwrap_or(&0.0);

        let mut vertex_y: Vec<f64> = road
            .points
            .iter()
            .map(|&(px, pz)| world.get_surface_y(px.round() as i32, pz.round() as i32) as f64)
            .collect();
        if n_pts >= 3 && !road.is_bridge {
            for _ in 0..3 {
                let prev = vertex_y.clone();
                for i in 1..(n_pts - 1) {
                    vertex_y[i] = (prev[i - 1] + prev[i] * 2.0 + prev[i + 1]) * 0.25;
                }
            }
        }
        let bridge_y_start = vertex_y.first().copied().unwrap_or(64.0).round() as i32;
        let bridge_y_end = vertex_y.last().copied().unwrap_or(64.0).round() as i32;
        let is_active_bridge = road.is_bridge && cfg.roads.bridges && total_len >= 2.0;
        let bridge_has_water_below = if is_active_bridge {
            let mut found_low = false;
            for &(px, pz) in &road.points {
                let ix = px.round() as i32;
                let iz = pz.round() as i32;
                if world.in_bounds_xz(ix, iz) {
                    let sy = world.get_surface_y(ix, iz);
                    let nm = world.block_name(world.get_block_id(ix, sy, iz));
                    if nm.contains("water") {
                        found_low = true;
                        break;
                    }
                }
            }
            found_low
        } else {
            false
        };
        let bridge_arch_h: f64 = if !is_active_bridge {
            0.0
        } else if bridge_has_water_below && total_len >= 10.0 {
            1.0
        } else {
            0.0
        };
        let ramp_len = (total_len * 0.30).clamp(3.0, 6.0).min(total_len * 0.45);

        for seg in 0..road.points.len().saturating_sub(1) {
            let (ax, az) = road.points[seg];
            let (bx, bz) = road.points[seg + 1];
            let seg_len = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt().max(1e-6);
            let ux = (bx - ax) / seg_len;
            let uz = (bz - az) / seg_len;

            let x0 = (ax.min(bx).floor() as i32 - outer).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + outer).min(world.width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - outer).max(0);
            let z1 = (az.max(bz).ceil() as i32 + outer).min(world.length as i32 - 1);
            if x1 < x0 || z1 < z0 {
                continue;
            }

            let deck_y_a = vertex_y[seg];
            let deck_y_b = vertex_y[seg + 1];

            for z in z0..=z1 {
                for x in x0..=x1 {
                    let px = x as f64 + 0.5;
                    let pz = z as f64 + 0.5;
                    let d = dist_point_to_segment(px, pz, ax, az, bx, bz);
                    if d > scan_w {
                        continue;
                    }

                    let t = (((px - ax) * ux + (pz - az) * uz) / seg_len).clamp(0.0, 1.0);
                    let s_global = cum_len[seg] + t * seg_len;
                    let g_t = if total_len > 1e-4 { (s_global / total_len).clamp(0.0, 1.0) } else { 0.0 };
                    let interp_y = (deck_y_a + (deck_y_b - deck_y_a) * t).round() as i32;
                    let local_surf = world.get_surface_y(x, z);
                    let local_top_nm = world.block_name(world.get_block_id(x, local_surf, z));
                    let is_untagged_water_crossing = !is_active_bridge
                        && cfg.roads.bridges
                        && d <= outer_w
                        && local_top_nm.contains("water");

                    // Seamless road, bridge & auto-culvert elevation profile:
                    let road_y = if is_active_bridge {
                        let base_line = bridge_y_start as f64 + (bridge_y_end - bridge_y_start) as f64 * g_t;
                        let arch = if bridge_arch_h > 0.0 && ramp_len > 0.5 {
                            let edge_d = s_global.min(total_len - s_global).max(0.0);
                            let u = (edge_d / ramp_len).clamp(0.0, 1.0);
                            let smooth = u * u * (3.0 - 2.0 * u);
                            bridge_arch_h * smooth
                        } else {
                            0.0
                        };
                        let deck_i = (base_line + arch).round() as i32;
                        if s_global < 2.0 || (total_len - s_global) < 2.0 {
                            local_surf
                        } else {
                            deck_i
                        }
                    } else if is_untagged_water_crossing {
                        // Automatically bridge untagged stream/river crossings +1 above water (keeps river flowing underneath!)
                        local_surf + 1
                    } else if is_highway && (interp_y - local_surf).abs() <= 4 {
                        interp_y
                    } else if is_major && (interp_y - local_surf).abs() <= 3 {
                        ((interp_y + local_surf) as f64 * 0.5).round() as i32
                    } else if is_paved_street && (interp_y - local_surf).abs() <= 1 {
                        interp_y
                    } else {
                        local_surf
                    };

                    // Outer natural embankment/cut bevel (eliminates harsh 2-3 block vertical cliffs beside graded roads!)
                    if d > outer_w {
                        if !is_active_bridge
                            && !is_untagged_water_crossing
                            && !local_top_nm.contains("water")
                            && !road_deck_mask[z as usize * world.width + x as usize]
                            && (road_y - local_surf).abs() >= 2
                        {
                            let bt = ((d - outer_w) / bevel_w.max(0.5)).clamp(0.0, 1.0);
                            let target_y = (road_y as f64 + (local_surf - road_y) as f64 * bt).round() as i32;
                            if target_y > local_surf {
                                for fy in local_surf..target_y {
                                    world.set_block_id(x, fy, z, embankment_dirt_id);
                                }
                                world.set_block_id(x, target_y, z, grass_bevel_id);
                                world.set_surface_y(x, z, target_y);
                            } else if target_y < local_surf && world.get_block_id(x, local_surf + 1, z) == 0 {
                                for fy in (target_y + 1)..=local_surf {
                                    world.set_block_id(x, fy, z, air_id);
                                }
                                world.set_block_id(x, target_y, z, grass_bevel_id);
                                world.set_surface_y(x, z, target_y);
                            }
                        }
                        continue;
                    }

                    // Fill embankment beneath graded road deck so roads NEVER float over dry slopes
                    // (skip water cells so untagged culverts keep water flowing underneath!)
                    if !is_active_bridge && !is_untagged_water_crossing && road_y > local_surf {
                        let fill_bid = if is_unpaved { embankment_dirt_id } else { andesite_id };
                        for fy in local_surf..road_y {
                            world.set_block_id(x, fy, z, fill_bid);
                        }
                    }

                    // Ensure solid support underneath road bed (prevents hollow air gaps on steep ledges)
                    if !is_active_bridge && !is_untagged_water_crossing && world.get_block_id(x, road_y - 1, z) == 0 {
                        let base_fill = if is_unpaved { embankment_dirt_id } else { andesite_id };
                        world.set_block_id(x, road_y - 1, z, base_fill);
                    }

                    // Tunnel carving with concrete lining
                    if road.is_tunnel && cfg.roads.tunnels {
                        for cy in (road_y + 1)..=(road_y + 4) {
                            world.set_block_id(x, cy, z, air_id);
                        }
                        if d >= half_w - 0.6 {
                            for cy in (road_y + 1)..=(road_y + 4) {
                                world.set_block_id(x, cy, z, pillar_id);
                            }
                        }
                        world.set_block_id(x, road_y + 5, z, pillar_id);
                    }

                    let in_parking = parking_mask[z as usize * world.width + x as usize];
                    if d <= half_w {
                        // Never stamp bright concrete sidewalks/footways or curbs down the middle of an open parking lot!
                        if in_parking && matches!(style, RoadStyle::Footway | RoadStyle::Trail) {
                            continue;
                        }
                        let along = (px - ax) * ux + (pz - az) * uz;
                        let h = hash2d(x, z, cfg.seed);
                        let is_crosswalk = cfg.roads.crosswalks
                            && is_major
                            && !is_highway
                            && seg_len >= 14.0
                            && d <= half_w - 0.45
                            && ((seg > 0 && along >= 0.4 && along <= 2.2)
                                || (seg + 1 < road.points.len().saturating_sub(1)
                                    && along >= seg_len - 2.2
                                    && along <= seg_len - 0.4))
                            && ((d * 1.4).round() as i32) % 2 == 0;

                        let bid = match style {
                            RoadStyle::Highway => {
                                let lanes = road.lanes.unwrap_or(2).max(2);
                                let wide_divided = lanes >= 4 && half_w >= 4.5;
                                let is_edge_line = cfg.roads.markings
                                    && half_w >= 3.5
                                    && d >= half_w - 0.52
                                    && d <= half_w;
                                let is_median = cfg.roads.markings
                                    && wide_divided
                                    && d < 0.45;
                                let is_lane_dash = cfg.roads.markings
                                    && wide_divided
                                    && d >= half_w * 0.48
                                    && d <= half_w * 0.58
                                    && ((along.round() as i32).rem_euclid(7) < 3);
                                let is_center_dash = cfg.roads.markings
                                    && !wide_divided
                                    && half_w >= 2.6
                                    && d < 0.42
                                    && ((along.round() as i32).rem_euclid(6) < 3);

                                if is_median {
                                    yellow_line_id
                                } else if is_edge_line || is_lane_dash || is_center_dash {
                                    white_line_id
                                } else if cfg.roads.asphalt_weathering {
                                    match h % 12 {
                                        0 => blackstone_id,
                                        1 => asphalt_alt_id,
                                        _ => asphalt_id,
                                    }
                                } else {
                                    asphalt_id
                                }
                            }
                            RoadStyle::MajorUrban => {
                                if is_crosswalk {
                                    white_line_id
                                } else if cfg.roads.markings
                                    && half_w >= 2.6
                                    && d < 0.42
                                    && ((along.round() as i32).rem_euclid(6) < 3)
                                {
                                    white_line_id
                                } else if cfg.roads.asphalt_weathering {
                                    match h % 12 {
                                        0 => asphalt_alt_id,
                                        1 => blackstone_id,
                                        _ => asphalt_id,
                                    }
                                } else {
                                    asphalt_id
                                }
                            }
                            RoadStyle::LocalAsphalt => {
                                if cfg.roads.asphalt_weathering {
                                    match h % 7 {
                                        0 => asphalt_id,
                                        1 => asphalt_alt_id,
                                        _ => local_asphalt_id,
                                    }
                                } else {
                                    local_asphalt_id
                                }
                            }
                            RoadStyle::Cobble => match h % 5 {
                                0 => andesite_id,
                                1 => mossy_cobble_id,
                                _ => cobble_id,
                            },
                            RoadStyle::Concrete => {
                                if is_crosswalk {
                                    white_line_id
                                } else if (along as i32).rem_euclid(4) == 0 {
                                    curb_id
                                } else {
                                    concrete_road_id
                                }
                            }
                            RoadStyle::Gravel => {
                                // Realistic gravel road: compacted gravel center, andesite/cobble stones, dusty dirt rim
                                if d >= half_w - 0.55 && h % 2 == 0 {
                                    dirt_id
                                } else {
                                    match h % 7 {
                                        0 => andesite_id,
                                        1 => cobble_id,
                                        2 => dirt_id,
                                        _ => gravel_id,
                                    }
                                }
                            }
                            RoadStyle::Dirt => {
                                // Realistic country earth road: dirt_path wheel ruts + coarse_dirt + packed_mud!
                                let is_rut = half_w >= 1.5 && (d - half_w * 0.45).abs() < 0.52;
                                if is_rut {
                                    if h % 4 == 0 { packed_mud_id } else { dirt_path_id }
                                } else if d >= half_w - 0.4 && h % 3 == 0 {
                                    dirt_path_id
                                } else {
                                    match h % 6 {
                                        0 => packed_mud_id,
                                        1 => dirt_path_id,
                                        _ => dirt_id,
                                    }
                                }
                            }
                            RoadStyle::Sand => {
                                if h % 5 == 0 { sandstone_id } else { sand_id }
                            }
                            RoadStyle::Wood => wood_id,
                            RoadStyle::Pedestrian => {
                                if (x + z) % 2 == 0 {
                                    stone_bricks_id
                                } else if h % 4 == 0 {
                                    cobble_id
                                } else {
                                    curb_id
                                }
                            }
                            RoadStyle::Cycleway => {
                                if d < 0.35 && ((along as i32).rem_euclid(5) < 2) {
                                    white_line_id
                                } else if h % 6 == 0 {
                                    cycle_alt_id
                                } else {
                                    cycle_id
                                }
                            }
                            RoadStyle::Footway => {
                                if h % 5 == 0 { curb_id } else { sidewalk_id }
                            }
                            RoadStyle::Trail => match h % 5 {
                                0 => gravel_id,
                                1 => dirt_id,
                                _ => dirt_path_id,
                            },
                            RoadStyle::Steps => {
                                if (along as i32).rem_euclid(2) == 0 {
                                    stone_bricks_id
                                } else {
                                    cobble_id
                                }
                            }
                        };

                        world.set_block_id(x, road_y, z, bid);
                        if !is_active_bridge && !is_untagged_water_crossing {
                            world.set_surface_y(x, z, road_y);
                        }
                        if is_paved_street || matches!(style, RoadStyle::Gravel | RoadStyle::Dirt | RoadStyle::Sand) {
                            road_deck_mask[z as usize * world.width + x as usize] = true;
                        }
                        // Clear air above road deck (including tall canopies/vegetation over highways!)
                        if !road.is_tunnel {
                            let clear_h = if is_highway { 6 } else { 4 };
                            for cy in (road_y + 1)..=(road_y + clear_h) {
                                world.set_block_id(x, cy, z, air_id);
                            }
                        }

                        // Untagged stream/river culvert parapet along edges
                        if is_untagged_water_crossing && d >= half_w - 0.65 {
                            world.set_block_id(x, road_y + 1, z, guardrail_id);
                            bridge_rail_cells.insert((x, road_y + 1, z));
                        }

                        // Bridge deck underside, connected stone-wall parapets (NOT blocking road ends!) & deep piers
                        if is_active_bridge {
                            world.set_block_id(x, road_y - 1, z, pillar_id);
                            let in_bridge_mid = s_global >= 1.5 && (total_len - s_global) >= 1.5;
                            if in_bridge_mid && d >= half_w - 0.65 && d <= half_w {
                                world.set_block_id(x, road_y + 1, z, guardrail_id);
                                bridge_rail_cells.insert((x, road_y + 1, z));
                            }
                            if in_bridge_mid && (s_global.round() as i32).rem_euclid(10) == 0 && d >= half_w - 1.0 {
                                let mut py = road_y - 2;
                                let min_pier_y = (road_y - 28).max(-60);
                                while py >= min_pier_y {
                                    let existing = world.block_name(world.get_block_id(x, py, z));
                                    if existing != "minecraft:air" && !existing.contains("water") {
                                        break;
                                    }
                                    world.set_block_id(x, py, z, pillar_id);
                                    py -= 1;
                                }
                            }
                        }
                    } else if has_shoulder && d <= half_w + shoulder_w {
                        // NEVER overwrite an intersecting side street's road deck with a highway shoulder/guardrail!
                        if road_deck_mask[z as usize * world.width + x as usize] {
                            continue;
                        }
                        let h = hash2d(x, z, cfg.seed);
                        let sh_bid = if is_highway {
                            if h % 3 == 0 { andesite_id } else { gravel_id }
                        } else if style == RoadStyle::Gravel {
                            if h % 2 == 0 { dirt_id } else { gravel_id }
                        } else {
                            if h % 2 == 0 { dirt_path_id } else { dirt_id }
                        };
                        world.set_block_id(x, road_y, z, sh_bid);
                        if !is_active_bridge && !is_untagged_water_crossing {
                            world.set_surface_y(x, z, road_y);
                        }
                        for cy in (road_y + 1)..=(road_y + 3) {
                            world.set_block_id(x, cy, z, air_id);
                        }
                        if is_highway && !is_active_bridge && d >= half_w + shoulder_w - 0.7 && road_y > local_surf + 1 {
                            world.set_block_id(x, road_y + 1, z, guardrail_id);
                            bridge_rail_cells.insert((x, road_y + 1, z));
                        }
                    } else if has_sidewalk {
                        // CRITICAL: NEVER overwrite an intersecting road's asphalt deck OR draw sidewalks/curbs inside a parking lot!
                        let mask_idx = z as usize * world.width + x as usize;
                        if road_deck_mask[mask_idx] || parking_mask[mask_idx] {
                            continue;
                        }
                        let is_curb = cfg.roads.curbs && d <= half_w + 0.65;
                        world.set_block_id(x, road_y, z, if is_curb { curb_id } else { sidewalk_id });
                        if !is_active_bridge && !is_untagged_water_crossing {
                            world.set_surface_y(x, z, road_y);
                        }
                        for cy in (road_y + 1)..=(road_y + 3) {
                            world.set_block_id(x, cy, z, air_id);
                        }
                    }
                }
            }

            // Collect streetlight candidates along major roads; place them in a post-pass after ALL roads are paved!
            if cfg.roads.streetlights && is_major && seg_len >= 6.0 {
                let spacing = if is_highway {
                    (cfg.roads.streetlight_spacing.max(10) * 3 / 2) as f64
                } else {
                    cfg.roads.streetlight_spacing.max(6) as f64
                };
                let offset = half_w + if is_highway { shoulder_w + 0.4 } else { 1.15 };
                let nx = -uz;
                let nz = ux;
                let mut dist_along = spacing * 0.5;
                let mut side = 1.0;
                while dist_along < seg_len {
                    let lx = (ax + ux * dist_along + nx * offset * side).round() as i32;
                    let lz = (az + uz * dist_along + nz * offset * side).round() as i32;
                    lamp_candidates.push((lx, lz, is_highway));
                    dist_along += spacing;
                    side = -side;
                }
            }
        }
    }

    // Connect all placed bridge & highway parapet walls cleanly (zero spiky disconnected posts!)
    for &(rx, ry, rz) in &bridge_rail_cells {
        let is_conn = |px: i32, pz: i32| -> bool {
            bridge_rail_cells.contains(&(px, ry, pz))
                || (world.in_bounds(px, ry, pz)
                    && world.block_name(world.get_block_id(px, ry, pz)).contains("_wall"))
        };
        let e = is_conn(rx + 1, rz);
        let w = is_conn(rx - 1, rz);
        let n = is_conn(rx, rz - 1);
        let s = is_conn(rx, rz + 1);
        let straight_ns = n && s && !e && !w;
        let straight_ew = e && w && !n && !s;
        let up = !(straight_ns || straight_ew);
        let state = format!(
            "minecraft:stone_brick_wall[east={},north={},south={},up={up},waterlogged=false,west={}]",
            if e { "low" } else { "none" },
            if n { "low" } else { "none" },
            if s { "low" } else { "none" },
            if w { "low" } else { "none" },
        );
        world.set_block(rx, ry, rz, &state);
    }

    // Post-pass: place streetlights ONLY on true sidewalks/verges (never on asphalt, crosswalks, gravel, dirt, or intersections!)
    if cfg.roads.streetlights {
        let w_usize = world.width;
        let w = world.width as i32;
        let l = world.length as i32;
        let is_deck = |px: i32, pz: i32| -> bool {
            if px < 0 || pz < 0 || px >= w || pz >= l {
                return false;
            }
            road_deck_mask[pz as usize * w_usize + px as usize]
        };
        for (lx, lz, is_hw) in lamp_candidates {
            if !world.in_bounds_xz(lx, lz) || is_deck(lx, lz) {
                continue;
            }
            let road_neighbors = is_deck(lx + 1, lz) as u8
                + is_deck(lx - 1, lz) as u8
                + is_deck(lx, lz + 1) as u8
                + is_deck(lx, lz - 1) as u8;
            if road_neighbors >= 2 {
                continue;
            }
            let ly = world.get_surface_y(lx, lz);
            let ground_name = world.block_name(world.get_block_id(lx, ly, lz));
            if ground_name.contains("water")
                || matches!(
                    ground_name,
                    "minecraft:gray_concrete"
                        | "minecraft:gray_terracotta"
                        | "minecraft:cyan_terracotta"
                        | "minecraft:polished_blackstone"
                        | "minecraft:white_concrete"
                        | "minecraft:yellow_concrete"
                        | "minecraft:dirt_path"
                )
                || world.get_block_id(lx, ly + 1, lz) != 0
            {
                continue;
            }
            let pole_h = if is_hw { 5 } else { 3 };
            for dy in 1..=pole_h {
                world.set_block(lx, ly + dy, lz, "minecraft:iron_bars");
            }
            world.set_block(lx, ly + pole_h + 1, lz, "minecraft:lantern");
        }
    }
}
