use crate::builders::{dist_point_to_segment, hash2d};
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

pub fn build_roads(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.roads.enabled {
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
    let sidewalk_id = if !cfg.palette.sidewalk_block.is_empty() && cfg.palette.sidewalk_block != "auto" {
        world.intern_block(&cfg.palette.sidewalk_block)
    } else {
        world.intern_block("minecraft:smooth_stone")
    };
    let curb_id = world.intern_block("minecraft:polished_andesite");
    let white_line_id = world.intern_block("minecraft:white_concrete");
    let yellow_line_id = world.intern_block("minecraft:yellow_concrete");
    let cobble_id = world.intern_block("minecraft:cobblestone");
    let andesite_cobble_id = world.intern_block("minecraft:andesite");
    let gravel_id = world.intern_block("minecraft:gravel");
    let dirt_id = world.intern_block("minecraft:coarse_dirt");
    let sand_id = world.intern_block("minecraft:sand");
    let wood_id = world.intern_block("minecraft:oak_planks");
    let concrete_road_id = world.intern_block("minecraft:light_gray_concrete");
    let fence_id = world.intern_block("minecraft:iron_bars");
    let pillar_id = world.intern_block("minecraft:stone_bricks");
    let air_id = 0u16;
    // Track every carriageway (asphalt/deck) pixel so streetlights NEVER spawn on a road or intersection!
    let mut road_deck_mask = vec![false; world.width * world.length];
    let mut lamp_candidates: Vec<(i32, i32)> = Vec::new();

    for road in &osm.roads {
        let base_w = (road.width_m / scale) * cfg.roads.highway_width_scale;
        let half_w = (base_w * 0.5).clamp(1.0, 14.0);
        let is_major = matches!(
            road.highway_type.as_str(),
            "motorway" | "trunk" | "primary" | "secondary" | "tertiary"
        );
        let is_path = matches!(
            road.highway_type.as_str(),
            "footway" | "path" | "cycleway" | "steps" | "track"
        );
        let has_sidewalk = cfg.roads.sidewalks && !is_path && half_w >= 2.2;
        let sidewalk_w = if has_sidewalk { 1.4 } else { 0.0 };
        let outer = (half_w + sidewalk_w).ceil() as i32 + 1;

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

            let deck_y_a = world.get_surface_y(ax.round() as i32, az.round() as i32);
            let deck_y_b = world.get_surface_y(bx.round() as i32, bz.round() as i32);

            for z in z0..=z1 {
                for x in x0..=x1 {
                    let px = x as f64 + 0.5;
                    let pz = z as f64 + 0.5;
                    let d = dist_point_to_segment(px, pz, ax, az, bx, bz);
                    if d > half_w + sidewalk_w {
                        continue;
                    }

                    let t = (((px - ax) * ux + (pz - az) * uz) / seg_len).clamp(0.0, 1.0);
                    let road_y = if road.is_bridge && cfg.roads.bridges {
                        let base_deck = (deck_y_a as f64 + (deck_y_b - deck_y_a) as f64 * t).round() as i32;
                        let local_surf = world.get_surface_y(x, z);
                        base_deck.max(local_surf) + 2
                    } else {
                        world.get_surface_y(x, z)
                    };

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

                    if d <= half_w {
                        let along = (px - ax) * ux + (pz - az) * uz;
                        let h = hash2d(x, z, cfg.seed);

                        let bid = if let Some(ref surf) = road.surface {
                            match surf.as_str() {
                                "cobblestone" | "sett" | "unhewn_cobblestone" => {
                                    if h % 3 == 0 { andesite_cobble_id } else { cobble_id }
                                }
                                "gravel" | "fine_gravel" | "compacted" | "pebblestone" => gravel_id,
                                "dirt" | "earth" | "ground" | "mud" | "unpaved" => dirt_id,
                                "sand" => sand_id,
                                "wood" | "timber" => wood_id,
                                "concrete" | "concrete:plates" | "paving_stones" => {
                                    if cfg.roads.crosswalks
                                        && !is_path
                                        && (along < 1.8 || along > seg_len - 1.8)
                                        && (d.round() as i32) % 2 == 0
                                    {
                                        white_line_id
                                    } else {
                                        concrete_road_id
                                    }
                                }
                                _ => {
                                    // Asphalt / default paved road
                                    let is_crosswalk = cfg.roads.crosswalks
                                        && is_major
                                        && (along < 2.2 || along > seg_len - 2.2)
                                        && ((d * 1.4).round() as i32) % 2 == 0;
                                    if is_crosswalk {
                                        white_line_id
                                    } else if cfg.roads.markings
                                        && is_major
                                        && d < 0.55
                                        && ((along as i32).rem_euclid(6) < 3)
                                    {
                                        if matches!(road.highway_type.as_str(), "motorway" | "trunk")
                                            || road.lanes.unwrap_or(0) >= 4
                                        {
                                            yellow_line_id
                                        } else {
                                            white_line_id
                                        }
                                    } else if cfg.roads.asphalt_weathering {
                                        match h % 9 {
                                            0 => asphalt_alt_id,
                                            1 => blackstone_id,
                                            _ => asphalt_id,
                                        }
                                    } else {
                                        asphalt_id
                                    }
                                }
                            }
                        } else if is_path {
                            match road.highway_type.as_str() {
                                "track" => gravel_id,
                                "pedestrian" | "steps" => cobble_id,
                                _ => sidewalk_id,
                            }
                        } else if cfg.roads.crosswalks
                            && is_major
                            && (along < 2.2 || along > seg_len - 2.2)
                            && ((d * 1.4).round() as i32) % 2 == 0
                        {
                            white_line_id
                        } else if cfg.roads.markings && is_major && d < 0.55 && ((along as i32).rem_euclid(6) < 3) {
                            if matches!(road.highway_type.as_str(), "motorway" | "trunk")
                                || road.lanes.unwrap_or(0) >= 4
                            {
                                yellow_line_id
                            } else {
                                white_line_id
                            }
                        } else if cfg.roads.asphalt_weathering {
                            match h % 9 {
                                0 => asphalt_alt_id,
                                1 => blackstone_id,
                                _ => asphalt_id,
                            }
                        } else {
                            asphalt_id
                        };

                        world.set_block_id(x, road_y, z, bid);
                        if !is_path {
                            road_deck_mask[z as usize * world.width + x as usize] = true;
                        }
                        // Clear air above road deck
                        if !road.is_tunnel {
                            for cy in (road_y + 1)..=(road_y + 4) {
                                world.set_block_id(x, cy, z, air_id);
                            }
                        }

                        // Bridge deck, railings & deep piers extending to solid riverbed
                        if road.is_bridge && cfg.roads.bridges {
                            world.set_block_id(x, road_y - 1, z, pillar_id);
                            if d >= half_w - 0.8 {
                                world.set_block_id(x, road_y + 1, z, fence_id);
                            }
                            if (along as i32).rem_euclid(10) == 0 && d >= half_w - 1.2 {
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
                    } else if has_sidewalk {
                        let is_curb = cfg.roads.curbs && d <= half_w + 0.65;
                        world.set_block_id(x, road_y, z, if is_curb { curb_id } else { sidewalk_id });
                        for cy in (road_y + 1)..=(road_y + 3) {
                            world.set_block_id(x, cy, z, air_id);
                        }
                    }
                }
            }

            // Collect streetlight candidates along major roads; place them in a post-pass after ALL roads are paved!
            if cfg.roads.streetlights && is_major && seg_len >= 6.0 {
                let spacing = cfg.roads.streetlight_spacing.max(6) as f64;
                let nx = -uz;
                let nz = ux;
                let mut dist_along = spacing * 0.5;
                let mut side = 1.0;
                while dist_along < seg_len {
                    let lx = (ax + ux * dist_along + nx * (half_w + 1.15) * side).round() as i32;
                    let lz = (az + uz * dist_along + nz * (half_w + 1.15) * side).round() as i32;
                    lamp_candidates.push((lx, lz));
                    dist_along += spacing;
                    side = -side;
                }
            }
        }
    }

    // Post-pass: place streetlights ONLY on true sidewalks/verges (never on asphalt, crosswalks or intersections!)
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
        for (lx, lz) in lamp_candidates {
            if !world.in_bounds_xz(lx, lz) || is_deck(lx, lz) {
                continue;
            }
            // Reject narrow triangular islands or road-adjacent corners (check all 8 neighbors!)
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
                        | "minecraft:cyan_terracotta"
                        | "minecraft:polished_blackstone"
                        | "minecraft:white_concrete"
                        | "minecraft:yellow_concrete"
                )
                || world.get_block_id(lx, ly + 1, lz) != 0
            {
                continue;
            }
            world.set_block(lx, ly + 1, lz, "minecraft:iron_bars");
            world.set_block(lx, ly + 2, lz, "minecraft:iron_bars");
            world.set_block(lx, ly + 3, lz, "minecraft:iron_bars");
            world.set_block(lx, ly + 4, lz, "minecraft:lantern");
        }
    }
}
