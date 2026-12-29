//! Post-War Mode (`Режим после войны`):
//! Transforms generated cities, villages, roads, and trees into atmospheric war-torn
//! ruins with shell-breached walls, collapsed roofs, scorch streaks, shattered windows,
//! active fires, rising campfire smoke plumes, artillery craters, rubble piles & charred trees.

use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

#[inline]
fn is_glass_block(name: &str) -> bool {
    name.contains("glass")
}

#[inline]
fn is_building_shell(name: &str) -> bool {
    let base = name.split('[').next().unwrap_or(name);
    if base == "minecraft:air" || base.contains("water") || base.contains("fire") || base.contains("campfire") {
        return false;
    }
    base.ends_with("_concrete")
        || base.ends_with("_terracotta")
        || base.ends_with("_planks")
        || base.ends_with("_bricks")
        || base.ends_with("_log")
        || base.ends_with("_wood")
        || base.ends_with("_tiles")
        || base.ends_with("_copper")
        || base.ends_with("_slab")
        || base.ends_with("_stairs")
        || base == "minecraft:bricks"
        || base == "minecraft:stone_bricks"
        || base == "minecraft:calcite"
        || base == "minecraft:sandstone"
        || base == "minecraft:smooth_sandstone"
        || base == "minecraft:cut_sandstone"
        || base == "minecraft:cobblestone"
        || base == "minecraft:polished_andesite"
        || base == "minecraft:smooth_stone"
        || base == "minecraft:smooth_quartz"
        || base == "minecraft:quartz_block"
        || base == "minecraft:white_wool"
        || base == "minecraft:red_wool"
        || base == "minecraft:lime_wool"
        || base == "minecraft:orange_wool"
        || base == "minecraft:blue_wool"
        || base == "minecraft:cyan_wool"
}

pub fn apply_post_war_mode(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.post_war.enabled {
        return;
    }

    let intensity = cfg.post_war.destruction.clamp(0.1, 1.0);
    let seed = cfg.seed.wrapping_add(0xDEAD_BEEF_1337);
    let air_id = 0u16;

    let scorch_blocks = [
        world.intern_block("minecraft:basalt"),
        world.intern_block("minecraft:deepslate"),
        world.intern_block("minecraft:gray_terracotta"),
        world.intern_block("minecraft:black_concrete"),
        world.intern_block("minecraft:polished_blackstone"),
    ];
    let rubble_blocks = [
        world.intern_block("minecraft:cobblestone"),
        world.intern_block("minecraft:mossy_cobblestone"),
        world.intern_block("minecraft:andesite"),
        world.intern_block("minecraft:gravel"),
        world.intern_block("minecraft:coarse_dirt"),
        world.intern_block("minecraft:stone_bricks"),
        world.intern_block("minecraft:bricks"),
        world.intern_block("minecraft:stone_brick_slab"),
    ];
    let ember_blocks = [
        world.intern_block("minecraft:magma_block"),
        world.intern_block("minecraft:coal_block"),
        world.intern_block("minecraft:spruce_planks"),
        world.intern_block("minecraft:oak_planks"),
    ];
    let crater_blocks = [
        world.intern_block("minecraft:coarse_dirt"),
        world.intern_block("minecraft:podzol"),
        world.intern_block("minecraft:gravel"),
        world.intern_block("minecraft:cobblestone"),
        world.intern_block("minecraft:basalt"),
    ];
    let fire_id = world.intern_block("minecraft:fire");
    let campfire_id = world.intern_block("minecraft:campfire[lit=true]");
    let charred_log_id = world.intern_block("minecraft:basalt");
    let dark_log_id = world.intern_block("minecraft:dark_oak_log");
    let w = world.width as i32;
    let l = world.length as i32;

    // 0. FULL BLACKOUT: extinguish ALL artificial lights across the entire world (streetlamps, room lights, shops, parks)!
    let dark_ceiling_id = world.intern_block("minecraft:deepslate");
    for z in 0..l {
        for x in 0..w {
            if !world.is_clipped_in(x, z) {
                continue;
            }
            let sy = world.get_surface_y(x, z);
            let (top_y, _) = world.highest_solid_y(x, z);
            let hi = top_y.max(sy + 8).min(318);
            for y in sy..=hi {
                let bid = world.get_block_id(x, y, z);
                if bid == 0 {
                    continue;
                }
                let raw = world.block_name(bid);
                let base = raw.split('[').next().unwrap_or(raw);
                match base {
                    "minecraft:lantern" | "minecraft:soul_lantern" | "minecraft:torch" | "minecraft:wall_torch" => {
                        world.set_block_id(x, y, z, air_id);
                    }
                    "minecraft:sea_lantern" | "minecraft:glowstone" | "minecraft:ochre_froglight"
                    | "minecraft:pearlescent_froglight" | "minecraft:verdant_froglight"
                    | "minecraft:redstone_lamp" | "minecraft:shroomlight" => {
                        world.set_block_id(x, y, z, dark_ceiling_id);
                    }
                    _ => {}
                }
            }
        }
    }

    // 1. Damage, breach, scorch, collapse & ignite buildings!
    for b in &osm.buildings {
        let bh = hash2d(b.id as i32, (b.id >> 16) as i32, seed);
        let roll = (bh % 100) as f64 / 100.0;
        // Not every building is flattened — realistic mix of heavily ruined, burning, and scarred shells!
        if roll > intensity * 0.95 + 0.05 {
            continue;
        }
        let severity = if roll < intensity * 0.38 {
            2 // heavily shelled / collapsed roof & upper floors
        } else {
            1 // scarred / shattered windows / partial breaches
        };

        let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
        let x0 = (min_x.floor() as i32 - 2).max(0);
        let z0 = (min_z.floor() as i32 - 2).max(0);
        let x1 = (max_x.ceil() as i32 + 2).min(w - 1);
        let z1 = (max_z.ceil() as i32 + 2).min(l - 1);
        if x1 < x0 || z1 < z0 {
            continue;
        }

        // Pick 1..3 blast epicenters inside the building's upper half
        let b_cx = ((min_x + max_x) * 0.5).round() as i32;
        let b_cz = ((min_z + max_z) * 0.5).round() as i32;
        let mut blasts: Vec<(i32, i32, i32, i32)> = Vec::new(); // (bx, by, bz, radius)
        let blast_cnt = if severity == 2 { 2 + (bh % 2) as usize } else { 1 };
        for bi in 0..blast_cnt {
            let h2 = hash2d(b_cx + bi as i32 * 13, b_cz - bi as i32 * 7, seed);
            let span_x = (max_x - min_x).max(2.0) as i32;
            let span_z = (max_z - min_z).max(2.0) as i32;
            let bx = (min_x as i32 + ((h2 % span_x.max(1) as u64) as i32)).clamp(0, w - 1);
            let bz = (min_z as i32 + (((h2 >> 10) % span_z.max(1) as u64) as i32)).clamp(0, l - 1);
            let (top_y, _) = world.highest_solid_y(bx, bz);
            let sy = world.get_surface_y(bx, bz);
            if top_y <= sy + 2 {
                continue;
            }
            let by = (sy + 2 + (((top_y - sy - 2).max(1) as u64 * (45 + (h2 % 45))) / 100) as i32)
                .clamp(sy + 2, top_y);
            let br = if severity == 2 {
                (2 + (h2 % 4) as i32).min(5)
            } else {
                2 + (h2 % 2) as i32
            };
            blasts.push((bx, by, bz, br));
        }

        // Carve ragged shell holes & scorched rims
        for &(bx, by, bz, br) in &blasts {
            let r2_max = (br * br) as f64;
            for dz in -br..=br {
                for dx in -br..=br {
                    let px = bx + dx;
                    let pz = bz + dz;
                    if !world.in_bounds_xz(px, pz) || !world.is_clipped_in(px, pz) {
                        continue;
                    }
                    let sy = world.get_surface_y(px, pz);
                    for dy in -br..=(br + 4) {
                        let py = by + dy;
                        if py <= sy + 1 || py > 316 {
                            continue;
                        }
                        let dist2 = (dx * dx + dy * dy + dz * dz) as f64;
                        let jh = hash2d(px, pz + py * 17, seed);
                        let noise = ((jh % 10) as f64 - 5.0) * 0.25;
                        let eff_r2 = r2_max + noise * 3.0;
                        let bid = world.get_block_id(px, py, pz);
                        if bid == 0 {
                            continue;
                        }
                        let bname = world.block_name(bid).to_string();
                        if !is_building_shell(&bname) && !is_glass_block(&bname) {
                            continue;
                        }
                        if dist2 <= eff_r2 * 0.58 {
                            // Hollow blast breach!
                            world.set_block_id(px, py, pz, air_id);
                        } else if dist2 <= eff_r2 * 1.15 && (jh % 10 < 7) {
                            // Scorched jagged rim around impact
                            let sc = scorch_blocks[(jh as usize) % scorch_blocks.len()];
                            world.set_block_id(px, py, pz, sc);
                        }
                    }
                }
            }
        }

        // Shatter windows & add upward soot/fire streaks on damaged buildings
        for z in (z0 + 1)..=(z1 - 1) {
            for x in (x0 + 1)..=(x1 - 1) {
                if !world.is_clipped_in(x, z) || !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &b.polygon) {
                    continue;
                }
                let sy = world.get_surface_y(x, z);
                let (top_y, _) = world.highest_solid_y(x, z);
                if top_y <= sy + 1 {
                    continue;
                }
                for y in (sy + 1)..=top_y {
                    let bid = world.get_block_id(x, y, z);
                    if bid == 0 {
                        continue;
                    }
                    let nm = world.block_name(bid).to_string();
                    let h = hash2d(x, z + y * 13, seed);
                    if is_glass_block(&nm) && (h % 100) < (intensity * 85.0) as u64 {
                        world.set_block_id(x, y, z, air_id);
                        // Soot streak rising above shattered window!
                        for sy_off in 1..=2 {
                            if y + sy_off <= top_y {
                                let up_id = world.get_block_id(x, y + sy_off, z);
                                if up_id != 0 && (h % 3 == 0) {
                                    let sc = scorch_blocks[(h as usize + sy_off as usize) % scorch_blocks.len()];
                                    world.set_block_id(x, y + sy_off, z, sc);
                                }
                            }
                        }
                    } else if severity == 2 && y >= top_y - 2 && (h % 100) < 28 && is_building_shell(&nm) {
                        let sc = scorch_blocks[(h as usize) % scorch_blocks.len()];
                        world.set_block_id(x, y, z, sc);
                    }
                }
            }
        }

        // Spill rubble piles & debris onto ground around ruined building perimeter!
        if cfg.post_war.rubble {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    if !world.is_clipped_in(x, z) {
                        continue;
                    }
                    let h = hash2d(x, z, seed.wrapping_add(5151));
                    let thresh = if severity == 2 { 34 } else { 18 };
                    if (h % 100) >= thresh {
                        continue;
                    }
                    let sy = world.get_surface_y(x, z);
                    let cur_up = world.get_block_id(x, sy + 1, z);
                    if cur_up != 0 {
                        continue;
                    }
                    let ground_nm = world.block_name(world.get_block_id(x, sy, z));
                    if ground_nm.contains("water") {
                        continue;
                    }
                    let rb = rubble_blocks[(h as usize) % rubble_blocks.len()];
                    world.set_block_id(x, sy + 1, z, rb);
                    if severity == 2 && h % 7 == 0 && world.get_block_id(x, sy + 2, z) == 0 {
                        world.set_block_id(x, sy + 2, z, rubble_blocks[((h >> 4) as usize) % rubble_blocks.len()]);
                    }
                }
            }
        }

        // Active fires & dramatic rising campfire smoke plumes inside ruined buildings!
        if cfg.post_war.fires {
            let fire_chance = if severity == 2 { 55 } else { 25 };
            if (bh % 100) < (intensity * fire_chance as f64) as u64 {
                for &(bx, _, bz, _) in &blasts {
                    if !world.in_bounds_xz(bx, bz) || !world.is_clipped_in(bx, bz) {
                        continue;
                    }
                    let (hy, top_bid) = world.highest_solid_y(bx, bz);
                    let sy = world.get_surface_y(bx, bz);
                    if hy >= sy && hy < 316 && top_bid != 0 {
                        let base_nm = world.block_name(top_bid);
                        if !base_nm.contains("water") {
                            let emb = ember_blocks[(hash2d(bx, bz, seed) as usize) % ember_blocks.len()];
                            world.set_block_id(bx, hy, bz, emb);
                            // Place smoking campfire right on the epicenter for real rising smoke plumes!
                            world.set_block_id(bx, hy + 1, bz, campfire_id);
                            // Ring a couple of lively orange flames around the campfire
                            for (fx, fz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                let px = bx + fx;
                                let pz = bz + fz;
                                if world.in_bounds_xz(px, pz) && hash2d(px, pz, seed) % 2 == 0 {
                                    let (py, pbid) = world.highest_solid_y(px, pz);
                                    if pbid != 0 && py >= sy && py < 316 && !world.block_name(pbid).contains("water") {
                                        world.set_block_id(px, py + 1, pz, fire_id);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Carve scattered artillery blast craters on roads, yards & open fields!
    if cfg.post_war.craters {
        let cell_step = (42.0 / (0.5 + intensity * 0.75)).round().clamp(24.0, 56.0) as i32;
        for cz in (8..(l - 8)).step_by(cell_step as usize) {
            for cx in (8..(w - 8)).step_by(cell_step as usize) {
                let h = hash2d(cx, cz, seed.wrapping_add(9001));
                if (h % 100) >= (intensity * 55.0) as u64 {
                    continue;
                }
                let jx = (cx + ((h % cell_step as u64) as i32) - cell_step / 2).clamp(6, w - 7);
                let jz = (cz + (((h >> 9) % cell_step as u64) as i32) - cell_step / 2).clamp(6, l - 7);
                if !world.is_clipped_in(jx, jz) {
                    continue;
                }
                let sy = world.get_surface_y(jx, jz);
                let (hy, _) = world.highest_solid_y(jx, jz);
                // Don't carve straight through a tall standing building center (handled above) or water
                if hy > sy + 3 || world.block_name(world.get_block_id(jx, sy, jz)).contains("water") {
                    continue;
                }
                let r = (2 + (h % 3) as i32).min(4);
                for dz in -(r + 1)..=(r + 1) {
                    for dx in -(r + 1)..=(r + 1) {
                        let px = jx + dx;
                        let pz = jz + dz;
                        if !world.in_bounds_xz(px, pz) || !world.is_clipped_in(px, pz) {
                            continue;
                        }
                        let dist = ((dx * dx + dz * dz) as f64).sqrt();
                        if dist > r as f64 + 1.0 {
                            continue;
                        }
                        let psy = world.get_surface_y(px, pz);
                        // Keep craters clear of water banks so rivers/lakes never flood into craters
                        let mut near_water = world.block_name(world.get_block_id(px, psy, pz)).contains("water");
                        if !near_water {
                            for (nx, nz) in [(px - 1, pz), (px + 1, pz), (px, pz - 1), (px, pz + 1)] {
                                if world.in_bounds_xz(nx, nz) {
                                    let nsy = world.get_surface_y(nx, nz);
                                    if world.block_name(world.get_block_id(nx, nsy, nz)).contains("water")
                                        || world.block_name(world.get_block_id(nx, psy, nz)).contains("water")
                                    {
                                        near_water = true;
                                        break;
                                    }
                                }
                            }
                        }
                        if near_water {
                            continue;
                        }
                        let ch = hash2d(px, pz, seed);
                        if dist <= r as f64 {
                            let depth = (((1.0 - dist / (r as f64 + 0.3)) * 2.6).round() as i32).max(1);
                            for y in (psy - depth + 1)..=(psy + 3) {
                                world.set_block_id(px, y, pz, air_id);
                            }
                            let cmat = crater_blocks[(ch as usize) % crater_blocks.len()];
                            world.set_block_id(px, psy - depth, pz, cmat);
                            world.set_surface_y(px, pz, psy - depth);
                            if cfg.post_war.fires && dx == 0 && dz == 0 && ch % 4 == 0 {
                                world.set_block_id(px, psy - depth + 1, pz, campfire_id);
                            }
                        } else if ch % 3 != 0 {
                            // Ejecta rim around crater lip
                            let rmat = crater_blocks[(ch as usize) % crater_blocks.len()];
                            world.set_block_id(px, psy, pz, rmat);
                        }
                    }
                }
            }
        }
    }

    // 3. Char & shatter trees across battle-scarred zones!
    if cfg.post_war.rubble {
        let leaf_strip_pct = (intensity * 78.0) as u64;
        for z in 0..l {
            for x in 0..w {
                if !world.is_clipped_in(x, z) {
                    continue;
                }
                let h = hash2d(x, z, seed.wrapping_add(777));
                if (h % 100) >= leaf_strip_pct {
                    continue;
                }
                let sy = world.get_surface_y(x, z);
                let top = (sy + 14).min(316);
                for y in (sy + 1)..=top {
                    let bid = world.get_block_id(x, y, z);
                    if bid == 0 {
                        continue;
                    }
                    let nm = world.block_name(bid);
                    if nm.contains("_leaves") {
                        world.set_block_id(x, y, z, air_id);
                    } else if nm.contains("_log") && !nm.contains("dark_oak") {
                        if y >= sy + 4 && h % 3 == 0 {
                            world.set_block_id(x, y, z, air_id);
                        } else if h % 2 == 0 {
                            world.set_block_id(x, y, z, charred_log_id);
                        } else {
                            world.set_block_id(x, y, z, dark_log_id);
                        }
                    }
                }
            }
        }
    }
}
