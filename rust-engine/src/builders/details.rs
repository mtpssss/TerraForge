use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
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
    // Avoid connecting to air/flora/water/carpets/torches
    if name.contains("water")
        || name.contains("grass") && !name.contains("grass_block")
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
    {
        return false;
    }
    true
}

#[inline]
fn is_fence_or_wall_at(world: &VoxelWorld, x: i32, y: i32, z: i32, want_wall: bool) -> bool {
    if !world.in_bounds(x, y, z) {
        return false;
    }
    let name = world.block_name(world.get_block_id(x, y, z));
    if want_wall {
        name.contains("_wall")
    } else {
        name.contains("_fence") && !name.contains("fence_gate")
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
                    // Add orthogonal elbow post so fences never skip diagonally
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

pub fn build_details(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.details.enabled {
        return;
    }

    // Barriers: fences, walls, hedges (4-connected + exact MC connection states!)
    let fence_id = world.intern_block("minecraft:oak_fence");
    let wall_id = world.intern_block("minecraft:stone_brick_wall");
    let hedge_id = world.intern_block("minecraft:azalea_leaves[persistent=true]");

    let mut placed_fences: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut placed_walls: HashSet<(i32, i32, i32)> = HashSet::new();

    for bar in &osm.barriers {
        let (bid, is_fence, is_wall) = match bar.kind.as_str() {
            "fence" => {
                if !cfg.details.fences_walls { continue; }
                (fence_id, true, false)
            }
            "wall" | "retaining_wall" => {
                if !cfg.details.fences_walls { continue; }
                (wall_id, false, true)
            }
            "hedge" => {
                if !cfg.vegetation.hedges { continue; }
                (hedge_id, false, false)
            }
            _ => continue,
        };
        let mut prev_pos: Option<(i32, i32, i32)> = None;
        rasterize_polyline_4(&bar.points, |x, z| {
            if !world.in_bounds_xz(x, z) {
                return;
            }
            let sy = world.get_surface_y(x, z);
            let y = sy + 1;
            world.set_block_id(x, y, z, bid);
            if is_fence {
                placed_fences.insert((x, y, z));
            } else if is_wall {
                placed_walls.insert((x, y, z));
            } else if bar.kind == "hedge" {
                world.set_block_id(x, sy + 2, z, bid);
            }
            // Step continuously across 1-block slopes so fences don't break vertically
            if is_fence || is_wall {
                if let Some((_px, py, _pz)) = prev_pos {
                    if (y - py).abs() == 1 {
                        let lo_y = y.min(py);
                        let hi_y = y.max(py);
                        world.set_block_id(x, hi_y, z, bid);
                        world.set_block_id(x, lo_y, z, bid);
                        if is_fence {
                            placed_fences.insert((x, lo_y, z));
                            placed_fences.insert((x, hi_y, z));
                        } else {
                            placed_walls.insert((x, lo_y, z));
                            placed_walls.insert((x, hi_y, z));
                        }
                    }
                }
            }
            prev_pos = Some((x, y, z));
        });
    }

    // Post-pass: compute exact Minecraft connection states so fences & walls render fully joined on load!
    for &(x, y, z) in &placed_fences {
        let east = is_fence_or_wall_at(world, x + 1, y, z, false)
            || is_connectable_solid(world, x + 1, y, z);
        let west = is_fence_or_wall_at(world, x - 1, y, z, false)
            || is_connectable_solid(world, x - 1, y, z);
        let north = is_fence_or_wall_at(world, x, y, z - 1, false)
            || is_connectable_solid(world, x, y, z - 1);
        let south = is_fence_or_wall_at(world, x, y, z + 1, false)
            || is_connectable_solid(world, x, y, z + 1);
        let state = format!(
            "minecraft:oak_fence[east={east},north={north},south={south},waterlogged=false,west={west}]"
        );
        world.set_block(x, y, z, &state);
    }

    for &(x, y, z) in &placed_walls {
        let east = is_fence_or_wall_at(world, x + 1, y, z, true)
            || is_connectable_solid(world, x + 1, y, z);
        let west = is_fence_or_wall_at(world, x - 1, y, z, true)
            || is_connectable_solid(world, x - 1, y, z);
        let north = is_fence_or_wall_at(world, x, y, z - 1, true)
            || is_connectable_solid(world, x, y, z - 1);
        let south = is_fence_or_wall_at(world, x, y, z + 1, true)
            || is_connectable_solid(world, x, y, z + 1);
        let straight_ns = north && south && !east && !west;
        let straight_ew = east && west && !north && !south;
        let up = !(straight_ns || straight_ew);
        let e_s = if east { "low" } else { "none" };
        let w_s = if west { "low" } else { "none" };
        let n_s = if north { "low" } else { "none" };
        let s_s = if south { "low" } else { "none" };
        let state = format!(
            "minecraft:stone_brick_wall[east={e_s},north={n_s},south={s_s},up={up},waterlogged=false,west={w_s}]"
        );
        world.set_block(x, y, z, &state);
    }

    // Helper: detect road asphalt / lane markings so poles & lamps never spawn in the middle of a road
    let is_road_ground = |w: &VoxelWorld, px: i32, py: i32, pz: i32| -> bool {
        let nm = w.block_name(w.get_block_id(px, py, pz));
        matches!(
            nm,
            "minecraft:gray_concrete"
                | "minecraft:cyan_terracotta"
                | "minecraft:polished_blackstone"
                | "minecraft:white_concrete"
                | "minecraft:yellow_concrete"
        )
    };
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

    // Point micro-details
    for node in &osm.nodes {
        let x = node.x.round() as i32;
        let z = node.z.round() as i32;
        if !world.in_bounds_xz(x, z) {
            continue;
        }
        let sy = world.get_surface_y(x, z);

        match node.kind.as_str() {
            "street_lamp" if cfg.roads.streetlights => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    world.set_block(lx, ly + 1, lz, "minecraft:iron_bars");
                    world.set_block(lx, ly + 2, lz, "minecraft:iron_bars");
                    world.set_block(lx, ly + 3, lz, "minecraft:iron_bars");
                    world.set_block(lx, ly + 4, lz, "minecraft:lantern");
                }
            }
            "traffic_signals" if cfg.details.traffic_signals => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    world.set_block(lx, ly + 1, lz, "minecraft:iron_bars");
                    world.set_block(lx, ly + 2, lz, "minecraft:iron_bars");
                    world.set_block(lx, ly + 3, lz, "minecraft:black_concrete");
                    world.set_block(lx, ly + 4, lz, "minecraft:ochre_froglight");
                }
            }
            "bench" if cfg.details.benches => {
                world.set_block(x, sy + 1, z, "minecraft:oak_stairs");
                world.set_block(x + 1, sy + 1, z, "minecraft:oak_stairs");
            }
            "waste_basket" if cfg.details.waste_baskets => {
                world.set_block(x, sy + 1, z, "minecraft:cauldron");
            }
            "bollard" if cfg.details.bollards => {
                world.set_block(x, sy + 1, z, "minecraft:polished_andesite_wall");
            }
            "power_pole" if cfg.details.power_poles => {
                if let Some((lx, ly, lz)) = find_verge_spot(world, x, z) {
                    for dy in 1..=7 {
                        world.set_block(lx, ly + dy, lz, "minecraft:iron_bars");
                    }
                    world.set_block(lx - 1, ly + 6, lz, "minecraft:iron_bars");
                    world.set_block(lx + 1, ly + 6, lz, "minecraft:iron_bars");
                }
            }
            "fountain" if cfg.water.fountains => {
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
            "monument" if cfg.details.monuments => {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        world.set_block(x + dx, sy + 1, z + dz, "minecraft:polished_andesite");
                    }
                }
                world.set_block(x, sy + 2, z, "minecraft:stone_bricks");
                world.set_block(x, sy + 3, z, "minecraft:stone_bricks");
                world.set_block(x, sy + 4, z, "minecraft:chiseled_stone_bricks");
                world.set_block(x, sy + 5, z, "minecraft:lightning_rod");
            }
            _ => {}
        }
    }
}
