use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::{OsmBarrier, OsmData};
use crate::world::VoxelWorld;
use std::collections::HashSet;

#[inline]
fn is_connectable_solid(world: &VoxelWorld, x: i32, y: i32, z: i32) -> bool {
    if !world.in_bounds(x, y, z) {
        return false;
    }
    let id = world.get_block_id(x, y, z);
    if id == 0 {
        return false;
    }
    let name = world.block_name(id);
    if name.contains("water")
        || (name.contains("grass") && !name.contains("grass_block"))
        || name.contains("fern")
        || name.contains("poppy")
        || name.contains("dandelion")
        || name.contains("cornflower")
        || name.contains("daisy")
        || name.contains("wheat")
        || name.contains("carpet")
        || name.contains("torch")
        || name.contains("lantern")
        || name.contains("sign")
        || name.contains("button")
        || name.contains("_slab")
    {
        return false;
    }
    true
}

#[inline]
fn is_barrier_match(world: &VoxelWorld, x: i32, y: i32, z: i32, kind: u8) -> bool {
    if !world.in_bounds(x, y, z) {
        return false;
    }
    let raw = world.block_name(world.get_block_id(x, y, z));
    let name = raw.split('[').next().unwrap_or(raw);
    match kind {
        0 => name.contains("_fence") && !name.contains("fence_gate"),
        1 => name.contains("_wall"),
        _ => name == "minecraft:iron_bars",
    }
}

/// Trace a 4-connected orthogonal polyline (no diagonal gaps so Minecraft fences always join!).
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

/// Infer realistic fence/wall/hedge height (in blocks) and material from OSM tags & surrounding landuse!
fn infer_barrier_spec(bar: &OsmBarrier, osm: &OsmData, scale: f64) -> (&'static str, i32, u8) {
    // Check surrounding landuse at barrier midpoint
    let mid = bar.points.get(bar.points.len() / 2).copied().unwrap_or((0.0, 0.0));
    let mut zone_kind = "";
    for lu in &osm.landuses {
        if point_in_polygon(mid.0, mid.1, &lu.polygon) {
            if matches!(
                lu.kind.as_str(),
                "industrial" | "military" | "commercial" | "school" | "hospital" | "construction"
            ) {
                zone_kind = lu.kind.as_str();
                break;
            }
            if zone_kind.is_empty() {
                zone_kind = lu.kind.as_str();
            }
        }
    }
    let is_secure_zone = matches!(
        zone_kind,
        "industrial" | "military" | "construction" | "school" | "hospital" | "commercial"
    );
    let is_private_access = matches!(bar.access.as_deref(), Some("private" | "no"));
    let ft = bar.fence_type.as_deref().unwrap_or("").to_lowercase();

    match bar.kind.as_str() {
        "city_wall" => {
            let h = if bar.height_m > 0.3 {
                (bar.height_m / scale).round().clamp(2.0, 5.0) as i32
            } else {
                3
            };
            ("minecraft:stone_brick_wall", h, 1)
        }
        "wall" | "retaining_wall" => {
            let h = if bar.height_m > 0.3 {
                (bar.height_m / scale).round().clamp(1.0, 4.0) as i32
            } else if ft == "dry_stone" || zone_kind == "park" {
                1
            } else if is_secure_zone {
                2
            } else {
                2
            };
            ("minecraft:stone_brick_wall", h, 1)
        }
        "hedge" => {
            let h = if bar.height_m > 0.3 {
                (bar.height_m / scale).round().clamp(1.0, 3.0) as i32
            } else if zone_kind == "park" || zone_kind == "garden" {
                1
            } else {
                2
            };
            ("minecraft:azalea_leaves[persistent=true]", h, 3)
        }
        _ => {
            // Fence material & height: low 1-block garden/railing vs tall 2-block metal/concrete/security fence!
            let (mat, kind_code) = if ft.contains("concrete") || ft.contains("panel") || ft.contains("brick") {
                ("minecraft:stone_brick_wall", 1u8)
            } else if ft.contains("chain") || ft.contains("metal") || ft.contains("mesh") || ft.contains("iron") || is_secure_zone {
                ("minecraft:iron_bars", 2u8)
            } else if zone_kind == "residential" && !is_private_access {
                ("minecraft:spruce_fence", 0u8)
            } else {
                ("minecraft:oak_fence", 0u8)
            };

            let h = if bar.height_m > 0.3 {
                (bar.height_m / scale).round().clamp(1.0, 3.0) as i32
            } else if ft.contains("railing") || ft.contains("low") || ft.contains("picket") || zone_kind == "park" || zone_kind == "garden" {
                1
            } else if is_secure_zone || is_private_access || ft.contains("concrete") || ft.contains("security") || ft.contains("panel") {
                2
            } else {
                1
            };
            (mat, h, kind_code)
        }
    }
}

pub fn build_details(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.details.enabled {
        return;
    }

    let scale = cfg.scale_meters_per_block.max(0.25);
    let wall_cap_id = world.intern_block("minecraft:stone_brick_slab[type=bottom]");
    let oak_post_id = world.intern_block("minecraft:oak_log");
    let wall_post_id = world.intern_block("minecraft:stone_bricks");

    // Precompute building footprint mask (+1 block perimeter buffer) so park paths, fountains,
    // benches, playgrounds, fences & monuments NEVER carve into buildings or block doors!
    let w_usize = world.width;
    let l_usize = world.length;
    let mut bldg_mask = vec![false; w_usize * l_usize];
    for b in &osm.buildings {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
        let x0 = (min_x.floor() as i32 - 1).max(0);
        let z0 = (min_z.floor() as i32 - 1).max(0);
        let x1 = (max_x.ceil() as i32 + 1).min(w_usize as i32 - 1);
        let z1 = (max_z.ceil() as i32 + 1).min(l_usize as i32 - 1);
        if x1 < x0 || z1 < z0 {
            continue;
        }
        for z in z0..=z1 {
            for x in x0..=x1 {
                let near = point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &b.polygon)
                    || point_in_polygon(x as f64 - 0.5, z as f64 + 0.5, &b.polygon)
                    || point_in_polygon(x as f64 + 1.5, z as f64 + 0.5, &b.polygon)
                    || point_in_polygon(x as f64 + 0.5, z as f64 - 0.5, &b.polygon)
                    || point_in_polygon(x as f64 + 0.5, z as f64 + 1.5, &b.polygon);
                if near {
                    bldg_mask[z as usize * w_usize + x as usize] = true;
                }
            }
        }
    }
    let is_bldg_cell = |px: i32, pz: i32| -> bool {
        if px < 0 || pz < 0 || px >= w_usize as i32 || pz >= l_usize as i32 {
            return true;
        }
        bldg_mask[pz as usize * w_usize + px as usize]
    };

    // Helper: detect road asphalt / lane markings / rails so fences, walls, poles & lamps never spawn on roads!
    let is_road_ground = |w: &VoxelWorld, px: i32, py: i32, pz: i32| -> bool {
        let nm = w.block_name(w.get_block_id(px, py, pz));
        let above = w.block_name(w.get_block_id(px, py + 1, pz));
        above.contains("rail")
            || matches!(
                nm,
                "minecraft:gray_concrete"
                    | "minecraft:gray_terracotta"
                    | "minecraft:cyan_terracotta"
                    | "minecraft:polished_blackstone"
                    | "minecraft:white_concrete"
                    | "minecraft:yellow_concrete"
                    | "minecraft:smooth_stone"
                    | "minecraft:polished_andesite"
            )
    };

    // Track (x, y, z, base_name, kind_code: 0=fence, 1=wall, 2=iron_bars)
    let mut placed_barriers: HashSet<(i32, i32, i32, &'static str, u8)> = HashSet::new();

    for bar in &osm.barriers {
        match bar.kind.as_str() {
            "fence" | "wall" | "retaining_wall" | "city_wall" => {
                if !cfg.details.fences_walls { continue; }
            }
            "hedge" => {
                if !cfg.vegetation.hedges { continue; }
            }
            _ => continue,
        }
        let (mat, h_blocks, kind_code) = infer_barrier_spec(bar, osm, scale);
        let bid = world.intern_block(mat);
        let is_hedge = kind_code == 3;
        let is_masonry_wall = kind_code == 1;
        let is_wood_fence = kind_code == 0;

        let mut prev_pos: Option<(i32, i32, i32)> = None;
        let mut run_idx = 0usize;
        rasterize_polyline_4(&bar.points, |x, z| {
            if !world.in_bounds_xz(x, z) || is_bldg_cell(x, z) {
                prev_pos = None;
                return;
            }
            let sy = world.get_surface_y(x, z);
            let g_nm = world.block_name(world.get_block_id(x, sy, z));
            if is_road_ground(world, x, sy, z)
                || g_nm.contains("water")
                || world.get_block_id(x, sy + 1, z) != 0
            {
                prev_pos = None;
                return;
            }
            let y_base = sy + 1;
            let is_post = !is_hedge && h_blocks >= 2 && run_idx % 6 == 0;
            for dy in 0..h_blocks {
                let yy = y_base + dy;
                if is_post && is_masonry_wall {
                    world.set_block_id(x, yy, z, wall_post_id);
                } else if is_post && is_wood_fence {
                    world.set_block_id(x, yy, z, oak_post_id);
                } else {
                    world.set_block_id(x, yy, z, bid);
                    if !is_hedge {
                        placed_barriers.insert((x, yy, z, mat, kind_code));
                    }
                }
            }
            // Add crisp slab coping cap on top of tall masonry walls (2+ blocks)
            if is_masonry_wall && h_blocks >= 2 && world.in_bounds(x, y_base + h_blocks, z) {
                world.set_block_id(x, y_base + h_blocks, z, wall_cap_id);
            }
            // Step continuously across 1-block slopes so fences & walls never break vertically
            if !is_hedge {
                if let Some((_px, py, _pz)) = prev_pos {
                    if (y_base - py).abs() == 1 {
                        let lo_y = y_base.min(py);
                        let hi_y = y_base.max(py);
                        world.set_block_id(x, lo_y, z, bid);
                        world.set_block_id(x, hi_y, z, bid);
                        placed_barriers.insert((x, lo_y, z, mat, kind_code));
                        placed_barriers.insert((x, hi_y, z, mat, kind_code));
                    }
                }
            }
            prev_pos = Some((x, y_base, z));
            run_idx += 1;
        });
    }

    // Post-pass: compute exact Minecraft connection states on every stacked fence, wall & iron-bar layer!
    for &(x, y, z, mat, kind_code) in &placed_barriers {
        let east = is_barrier_match(world, x + 1, y, z, kind_code)
            || is_connectable_solid(world, x + 1, y, z);
        let west = is_barrier_match(world, x - 1, y, z, kind_code)
            || is_connectable_solid(world, x - 1, y, z);
        let north = is_barrier_match(world, x, y, z - 1, kind_code)
            || is_connectable_solid(world, x, y, z - 1);
        let south = is_barrier_match(world, x, y, z + 1, kind_code)
            || is_connectable_solid(world, x, y, z + 1);

        let state = if kind_code == 1 {
            let has_above = is_barrier_match(world, x, y + 1, z, 1)
                || is_connectable_solid(world, x, y + 1, z);
            let conn_h = if has_above { "tall" } else { "low" };
            let straight_ns = north && south && !east && !west;
            let straight_ew = east && west && !north && !south;
            let up = has_above || !(straight_ns || straight_ew);
            let e_s = if east { conn_h } else { "none" };
            let w_s = if west { conn_h } else { "none" };
            let n_s = if north { conn_h } else { "none" };
            let s_s = if south { conn_h } else { "none" };
            format!("{mat}[east={e_s},north={n_s},south={s_s},up={up},waterlogged=false,west={w_s}]")
        } else {
            format!("{mat}[east={east},north={north},south={south},waterlogged=false,west={west}]")
        };
        world.set_block(x, y, z, &state);
    }

    // Helper: detect road asphalt / lane markings so poles & lamps never spawn in the middle of a road
    let find_verge_spot = |w: &VoxelWorld, ox: i32, oz: i32| -> Option<(i32, i32, i32)> {
        let osy = w.get_surface_y(ox, oz);
        if !is_road_ground(w, ox, osy, oz)
            && !w.block_name(w.get_block_id(ox, osy, oz)).contains("water")
            && w.get_block_id(ox, osy + 1, oz) == 0
        {
            return Some((ox, osy, oz));
        }
        for r in 1i32..=4 {
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dz.abs() != r {
                        continue;
                    }
                    let nx = ox + dx;
                    let nz = oz + dz;
                    if !w.in_bounds_xz(nx, nz) {
                        continue;
                    }
                    let nsy = w.get_surface_y(nx, nz);
                    if !is_road_ground(w, nx, nsy, nz)
                        && !w.block_name(w.get_block_id(nx, nsy, nz)).contains("water")
                        && w.get_block_id(nx, nsy + 1, nz) == 0
                    {
                        return Some((nx, nsy, nz));
                    }
                }
            }
        }
        None
    };

    // Populate parks, gardens, plazas, playgrounds & cemeteries so they never feel empty!
    let path_stone = world.intern_block("minecraft:smooth_stone");
    let path_gravel = world.intern_block("minecraft:gravel");
    let flower_bed_moss = world.intern_block("minecraft:moss_block");
    let flowers = [
        world.intern_block("minecraft:poppy"),
        world.intern_block("minecraft:dandelion"),
        world.intern_block("minecraft:cornflower"),
        world.intern_block("minecraft:oxeye_daisy"),
    ];
    let bench_e = world.intern_block("minecraft:oak_stairs[facing=east,half=bottom]");
    let trash_id = world.intern_block("minecraft:cauldron");
    let headstone_id = world.intern_block("minecraft:stone_brick_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]");
    let slide_wood = world.intern_block("minecraft:oak_planks");
    let slide_rail = world.intern_block("minecraft:oak_fence");
    let slide_canopy = world.intern_block("minecraft:yellow_wool");
    let slide_canopy_b = world.intern_block("minecraft:red_wool");

    for lu in &osm.landuses {
        let is_park = matches!(lu.kind.as_str(), "park" | "garden" | "village_green");
        let is_plaza = matches!(lu.kind.as_str(), "plaza" | "marketplace" | "pedestrian");
        let is_playground = lu.kind == "playground";
        let is_cemetery = lu.kind == "cemetery";
        if !is_park && !is_plaza && !is_playground && !is_cemetery {
            continue;
        }
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
        let x0 = (min_x.floor() as i32).max(1);
        let z0 = (min_z.floor() as i32).max(1);
        let x1 = (max_x.ceil() as i32).min(world.width as i32 - 2);
        let z1 = (max_z.ceil() as i32).min(world.length as i32 - 2);
        let cx = (x0 + x1) / 2;
        let cz = (z0 + z1) / 2;
        let span_x = (x1 - x0).max(1);
        let span_z = (z1 - z0).max(1);
        if span_x < 6 || span_z < 6 {
            continue;
        }

        if is_cemetery {
            // Neat rows of low stone headstones (strictly outside buildings & roads)
            for z in (z0 + 2..=z1 - 2).step_by(4) {
                for x in (x0 + 2..=x1 - 2).step_by(3) {
                    if is_bldg_cell(x, z) || !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                        continue;
                    }
                    let sy = world.get_surface_y(x, z);
                    if !is_road_ground(world, x, sy, z)
                        && world.get_block_id(x, sy + 1, z) == 0
                        && !world.block_name(world.get_block_id(x, sy, z)).contains("water")
                    {
                        world.set_block_id(x, sy + 1, z, headstone_id);
                    }
                }
            }
            continue;
        }

        if is_playground && point_in_polygon(cx as f64 + 0.5, cz as f64 + 0.5, &lu.polygon) {
            let sy = world.get_surface_y(cx, cz);
            let mut area_ok = true;
            for dz in -1i32..=2 {
                for dx in -1i32..=1 {
                    if !world.in_bounds_xz(cx + dx, cz + dz) || is_bldg_cell(cx + dx, cz + dz) {
                        area_ok = false;
                        break;
                    }
                    let csy = world.get_surface_y(cx + dx, cz + dz);
                    if (csy - sy).abs() > 1
                        || is_road_ground(world, cx + dx, csy, cz + dz)
                        || world.block_name(world.get_block_id(cx + dx, csy, cz + dz)).contains("water")
                        || world.get_block_id(cx + dx, csy + 1, cz + dz) != 0
                    {
                        area_ok = false;
                        break;
                    }
                }
            }
            if area_ok {
                // Cozy wooden play tower with striped awning
                for dz in -1i32..=1 {
                    for dx in -1i32..=1 {
                        world.set_block_id(cx + dx, sy + 2, cz + dz, slide_wood);
                        if dx.abs() == 1 && dz.abs() == 1 {
                            for fy in world.get_surface_y(cx + dx, cz + dz) + 1..=sy + 1 {
                                world.set_block_id(cx + dx, fy, cz + dz, slide_rail);
                            }
                            world.set_block_id(cx + dx, sy + 3, cz + dz, slide_rail);
                        }
                        world.set_block_id(
                            cx + dx,
                            sy + 4,
                            cz + dz,
                            if (dx + dz) % 2 == 0 { slide_canopy } else { slide_canopy_b },
                        );
                    }
                }
                world.set_block(cx, sy + 1, cz + 2, "minecraft:oak_stairs[facing=north,half=bottom]");
            }
            continue;
        }

        // Cross park pathways + benches + lanterns + flower beds + central fountain!
        // CRITICAL: never cut pathways through buildings, roads, or existing structures!
        if is_park {
            for x in x0..=x1 {
                if point_in_polygon(x as f64 + 0.5, cz as f64 + 0.5, &lu.polygon) {
                    for dz in -1i32..=1 {
                        let pz = cz + dz;
                        if !world.in_bounds_xz(x, pz) || is_bldg_cell(x, pz) {
                            continue;
                        }
                        let sy = world.get_surface_y(x, pz);
                        let g = world.block_name(world.get_block_id(x, sy, pz));
                        let up1 = world.get_block_id(x, sy + 1, pz);
                        let up1_nm = world.block_name(up1);
                        let clear_above = up1 == 0
                            || up1_nm.contains("grass")
                            || up1_nm.contains("fern")
                            || up1_nm.contains("poppy")
                            || up1_nm.contains("dandelion")
                            || up1_nm.contains("cornflower")
                            || up1_nm.contains("daisy");
                        if !g.contains("water")
                            && !is_road_ground(world, x, sy, pz)
                            && clear_above
                            && world.get_block_id(x, sy + 2, pz) == 0
                        {
                            world.set_block_id(x, sy, pz, if dz == 0 { path_stone } else { path_gravel });
                            world.set_block_id(x, sy + 1, pz, 0);
                        }
                    }
                }
            }
            for z in z0..=z1 {
                if point_in_polygon(cx as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                    for dx in -1i32..=1 {
                        let px = cx + dx;
                        if !world.in_bounds_xz(px, z) || is_bldg_cell(px, z) {
                            continue;
                        }
                        let sy = world.get_surface_y(px, z);
                        let g = world.block_name(world.get_block_id(px, sy, z));
                        let up1 = world.get_block_id(px, sy + 1, z);
                        let up1_nm = world.block_name(up1);
                        let clear_above = up1 == 0
                            || up1_nm.contains("grass")
                            || up1_nm.contains("fern")
                            || up1_nm.contains("poppy")
                            || up1_nm.contains("dandelion")
                            || up1_nm.contains("cornflower")
                            || up1_nm.contains("daisy");
                        if !g.contains("water")
                            && !is_road_ground(world, px, sy, z)
                            && clear_above
                            && world.get_block_id(px, sy + 2, z) == 0
                        {
                            world.set_block_id(px, sy, z, if dx == 0 { path_stone } else { path_gravel });
                            world.set_block_id(px, sy + 1, z, 0);
                        }
                    }
                }
            }
        }

        // Benches, trash bins, flower beds & warm park lanterns spaced cleanly along paths
        let bench_n = world.intern_block("minecraft:oak_stairs[facing=north,half=bottom]");
        let _ = bench_e;
        for x in (x0 + 3..=x1 - 3).step_by(9) {
            if is_bldg_cell(x, cz + 2)
                || is_bldg_cell(x + 1, cz + 2)
                || !point_in_polygon(x as f64 + 0.5, (cz + 2) as f64 + 0.5, &lu.polygon)
            {
                continue;
            }
            let sy = world.get_surface_y(x, cz + 2);
            let g = world.block_name(world.get_block_id(x, sy, cz + 2));
            if g.contains("water")
                || is_road_ground(world, x, sy, cz + 2)
                || world.get_block_id(x, sy + 1, cz + 2) != 0
            {
                continue;
            }
            if cfg.details.benches && (x / 9) % 2 == 0 {
                // Face bench NORTH toward the E-W park path at cz, only when both seats sit on level ground!
                world.set_block_id(x, sy + 1, cz + 2, bench_n);
                if world.get_surface_y(x + 1, cz + 2) == sy
                    && !is_road_ground(world, x + 1, sy, cz + 2)
                    && world.get_block_id(x + 1, sy + 1, cz + 2) == 0
                {
                    world.set_block_id(x + 1, sy + 1, cz + 2, bench_n);
                }
                if cfg.details.waste_baskets
                    && !is_bldg_cell(x + 2, cz + 2)
                    && world.get_surface_y(x + 2, cz + 2) == sy
                    && !is_road_ground(world, x + 2, sy, cz + 2)
                    && world.get_block_id(x + 2, sy + 1, cz + 2) == 0
                {
                    world.set_block_id(x + 2, sy + 1, cz + 2, trash_id);
                }
            } else if cfg.roads.streetlights {
                world.set_block(x, sy + 1, cz + 2, "minecraft:iron_bars");
                world.set_block(x, sy + 2, cz + 2, "minecraft:iron_bars");
                world.set_block(x, sy + 3, cz + 2, "minecraft:iron_bars");
                world.set_block(x, sy + 4, cz + 2, "minecraft:lantern");
            }
            if is_park && world.in_bounds_xz(x, cz - 2) && !is_bldg_cell(x, cz - 2) {
                let fsy = world.get_surface_y(x, cz - 2);
                if !is_road_ground(world, x, fsy, cz - 2)
                    && world.get_block_id(x, fsy + 1, cz - 2) == 0
                    && !world.block_name(world.get_block_id(x, fsy, cz - 2)).contains("water")
                {
                    world.set_block_id(x, fsy, cz - 2, flower_bed_moss);
                    let fid = flowers[(hash2d(x, cz, cfg.seed) as usize) % flowers.len()];
                    world.set_block_id(x, fsy + 1, cz - 2, fid);
                }
            }
        }

        // Central decorative fountain ONLY when the entire 5x5 plaza footprint is level, clear, and outside buildings/roads!
        if cfg.water.fountains && span_x >= 18 && span_z >= 18 && point_in_polygon(cx as f64 + 0.5, cz as f64 + 0.5, &lu.polygon) {
            let fsy = world.get_surface_y(cx, cz);
            let mut fountain_ok = true;
            for dz in -2i32..=2 {
                for dx in -2i32..=2 {
                    if !world.in_bounds_xz(cx + dx, cz + dz) || is_bldg_cell(cx + dx, cz + dz) {
                        fountain_ok = false;
                        break;
                    }
                    let csy = world.get_surface_y(cx + dx, cz + dz);
                    if csy != fsy
                        || is_road_ground(world, cx + dx, csy, cz + dz)
                        || world.block_name(world.get_block_id(cx + dx, csy, cz + dz)).contains("water")
                        || world.get_block_id(cx + dx, csy + 1, cz + dz) != 0
                    {
                        fountain_ok = false;
                        break;
                    }
                }
            }
            if fountain_ok {
                for dz in -2i32..=2 {
                    for dx in -2i32..=2 {
                        let is_rim = dx.abs() == 2 || dz.abs() == 2;
                        world.set_block(
                            cx + dx,
                            fsy + 1,
                            cz + dz,
                            if is_rim { "minecraft:smooth_quartz" } else { "minecraft:water" },
                        );
                    }
                }
                world.set_block(cx, fsy + 1, cz, "minecraft:smooth_quartz");
                world.set_block(cx, fsy + 2, cz, "minecraft:water");
            }
        }
    }

    // Point micro-details (strictly guarded against buildings, roads, slopes & water!)
    for node in &osm.nodes {
        let x = node.x.round() as i32;
        let z = node.z.round() as i32;
        if !world.in_bounds_xz(x, z) || is_bldg_cell(x, z) {
            continue;
        }
        let sy = world.get_surface_y(x, z);
        let g_nm = world.block_name(world.get_block_id(x, sy, z)).to_string();

        match node.kind.as_str() {
            "street_lamp" if cfg.roads.streetlights => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    if !is_bldg_cell(lx, lz) {
                        world.set_block(lx, ly + 1, lz, "minecraft:iron_bars");
                        world.set_block(lx, ly + 2, lz, "minecraft:iron_bars");
                        world.set_block(lx, ly + 3, lz, "minecraft:iron_bars");
                        world.set_block(lx, ly + 4, lz, "minecraft:lantern");
                    }
                }
            }
            "traffic_signals" if cfg.details.traffic_signals => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    if !is_bldg_cell(lx, lz) {
                        world.set_block(lx, ly + 1, lz, "minecraft:iron_bars");
                        world.set_block(lx, ly + 2, lz, "minecraft:iron_bars");
                        world.set_block(lx, ly + 3, lz, "minecraft:black_concrete");
                        world.set_block(lx, ly + 4, lz, "minecraft:ochre_froglight");
                    }
                }
            }
            "bench" if cfg.details.benches => {
                if !is_road_ground(world, x, sy, z)
                    && !g_nm.contains("water")
                    && world.get_block_id(x, sy + 1, z) == 0
                {
                    world.set_block(x, sy + 1, z, "minecraft:oak_stairs[facing=south,half=bottom]");
                    if world.in_bounds_xz(x + 1, z)
                        && !is_bldg_cell(x + 1, z)
                        && world.get_surface_y(x + 1, z) == sy
                        && !is_road_ground(world, x + 1, sy, z)
                        && world.get_block_id(x + 1, sy + 1, z) == 0
                    {
                        world.set_block(x + 1, sy + 1, z, "minecraft:oak_stairs[facing=south,half=bottom]");
                    }
                }
            }
            "waste_basket" if cfg.details.waste_baskets => {
                if !is_road_ground(world, x, sy, z)
                    && !g_nm.contains("water")
                    && world.get_block_id(x, sy + 1, z) == 0
                {
                    world.set_block(x, sy + 1, z, "minecraft:cauldron");
                }
            }
            "bollard" if cfg.details.bollards => {
                if !g_nm.contains("water") && world.get_block_id(x, sy + 1, z) == 0 {
                    world.set_block(x, sy + 1, z, "minecraft:polished_andesite_wall[east=none,north=none,south=none,up=true,waterlogged=false,west=none]");
                }
            }
            "power_pole" if cfg.details.power_poles => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    if !is_bldg_cell(lx, lz) {
                        for dy in 1..=7 {
                            world.set_block(lx, ly + dy, lz, "minecraft:iron_bars");
                        }
                        if world.get_block_id(lx - 1, ly + 6, lz) == 0 {
                            world.set_block(lx - 1, ly + 6, lz, "minecraft:iron_bars[east=true,north=false,south=false,waterlogged=false,west=false]");
                        }
                        if world.get_block_id(lx + 1, ly + 6, lz) == 0 {
                            world.set_block(lx + 1, ly + 6, lz, "minecraft:iron_bars[east=false,north=false,south=false,waterlogged=false,west=true]");
                        }
                        world.set_block(lx, ly + 6, lz, "minecraft:iron_bars[east=true,north=false,south=false,waterlogged=false,west=true]");
                    }
                }
            }
            "fountain" if cfg.water.fountains => {
                let mut ok = true;
                for dz in -2i32..=2 {
                    for dx in -2i32..=2 {
                        if !world.in_bounds_xz(x + dx, z + dz)
                            || is_bldg_cell(x + dx, z + dz)
                            || world.get_surface_y(x + dx, z + dz) != sy
                            || is_road_ground(world, x + dx, sy, z + dz)
                            || world.get_block_id(x + dx, sy + 1, z + dz) != 0
                        {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok && !g_nm.contains("water") {
                    for dz in -2i32..=2 {
                        for dx in -2i32..=2 {
                            let is_rim = dx.abs() == 2 || dz.abs() == 2;
                            world.set_block(
                                x + dx,
                                sy + 1,
                                z + dz,
                                if is_rim { "minecraft:smooth_quartz" } else { "minecraft:water" },
                            );
                        }
                    }
                    world.set_block(x, sy + 1, z, "minecraft:smooth_quartz");
                    world.set_block(x, sy + 2, z, "minecraft:water");
                }
            }
            "monument" if cfg.details.monuments => {
                let mut ok = true;
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        if !world.in_bounds_xz(x + dx, z + dz)
                            || is_bldg_cell(x + dx, z + dz)
                            || (world.get_surface_y(x + dx, z + dz) - sy).abs() > 1
                            || is_road_ground(world, x + dx, sy, z + dz)
                            || world.get_block_id(x + dx, sy + 1, z + dz) != 0
                        {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok && !g_nm.contains("water") {
                    for dz in -1..=1 {
                        for dx in -1..=1 {
                            for fy in world.get_surface_y(x + dx, z + dz) + 1..=sy + 1 {
                                world.set_block(x + dx, fy, z + dz, "minecraft:polished_andesite");
                            }
                        }
                    }
                    world.set_block(x, sy + 2, z, "minecraft:stone_bricks");
                    world.set_block(x, sy + 3, z, "minecraft:stone_bricks");
                    world.set_block(x, sy + 4, z, "minecraft:chiseled_stone_bricks");
                    world.set_block(x, sy + 5, z, "minecraft:lightning_rod");
                }
            }
            _ => {}
        }
    }
}
