use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

fn place_tree(world: &mut VoxelWorld, x: i32, z: i32, species: usize, custom_shapes: bool, seed: u64) {
    if !world.in_bounds_xz(x, z) {
        return;
    }
    let sy = world.get_surface_y(x, z);
    // Avoid placing trees inside buildings, roads, rails, or water
    let top_name = world.block_name(world.get_block_id(x, sy, z)).to_string();
    let blocked = ["water", "concrete", "stone_bricks", "bricks", "terracotta", "planks", "cobblestone", "gravel", "smooth_stone", "andesite", "blackstone", "glass", "rail", "farmland"];
    if blocked.iter().any(|k| top_name.contains(k)) {
        return;
    }
    if world.get_block_id(x, sy + 1, z) != 0 || world.get_block_id(x, sy + 2, z) != 0 {
        return;
    }

    // ALWAYS use [persistent=true] on leaves so trees never decay in Minecraft!
    let (log, leaves, base_h) = match species % 6 {
        0 => ("minecraft:oak_log", "minecraft:oak_leaves[persistent=true]", 5),
        1 => ("minecraft:birch_log", "minecraft:birch_leaves[persistent=true]", 6),
        2 => ("minecraft:spruce_log", "minecraft:spruce_leaves[persistent=true]", 8),
        3 => ("minecraft:dark_oak_log", "minecraft:dark_oak_leaves[persistent=true]", 6),
        4 => ("minecraft:cherry_log", "minecraft:cherry_leaves[persistent=true]", 5),
        _ => ("minecraft:acacia_log", "minecraft:acacia_leaves[persistent=true]", 5),
    };

    let h = hash2d(x, z, seed);
    let trunk_h = if custom_shapes { base_h + (h % 3) as i32 } else { base_h };
    let log_id = world.intern_block(log);
    let leaf_id = world.intern_block(leaves);

    for dy in 1..=trunk_h {
        world.set_block_id(x, sy + dy, z, log_id);
    }

    if species % 6 == 2 {
        // Conifer spruce cone canopy
        for dy in 2..=(trunk_h + 2) {
            let r: i32 = if dy <= 3 { 2 } else if dy <= trunk_h { 1 } else { 0 };
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs() + dz.abs() <= r + (if r == 2 { 0 } else { 1 }) {
                        if world.get_block_id(x + dx, sy + dy, z + dz) == 0 {
                            world.set_block_id(x + dx, sy + dy, z + dz, leaf_id);
                        }
                    }
                }
            }
        }
    } else {
        // Rounded natural broadleaf canopy
        let cy = sy + trunk_h;
        for dy in -1..=2 {
            let r = if dy == 2 { 1 } else { 2 };
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx == 0 && dz == 0 && dy < 1 {
                        continue;
                    }
                    if dx * dx + dz * dz <= r * r + 1 {
                        if world.get_block_id(x + dx, cy + dy, z + dz) == 0 {
                            world.set_block_id(x + dx, cy + dy, z + dz, leaf_id);
                        }
                    }
                }
            }
        }
    }
}

pub fn build_vegetation(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.vegetation.enabled {
        return;
    }

    // 1. Exact OSM tree nodes
    if cfg.vegetation.osm_trees {
        for node in &osm.nodes {
            if node.kind == "tree" {
                let x = node.x.round() as i32;
                let z = node.z.round() as i32;
                let species = match node.leaf_type.as_deref() {
                    Some("needleleaved") => 2,
                    Some("broadleaved") => (hash2d(x, z, cfg.seed) % 2) as usize,
                    _ => {
                        if cfg.vegetation.varied_species {
                            (hash2d(x, z, cfg.seed) % 6) as usize
                        } else {
                            0
                        }
                    }
                };
                place_tree(world, x, z, species, cfg.vegetation.custom_tree_shapes, cfg.seed);
            }
        }
    }

    // 2. Forest & park procedural tree scatter + grass/flowers
    if cfg.vegetation.forest_scatter {
        let density_thresh = ((cfg.vegetation.tree_density.clamp(0.0, 1.0)) * 45.0) as u64;
        for lu in &osm.landuses {
            let is_forest = matches!(lu.kind.as_str(), "forest" | "wood" | "scrub");
            let is_park = matches!(lu.kind.as_str(), "park" | "garden" | "meadow" | "cemetery");
            if !is_forest && !is_park {
                continue;
            }
            let step = if is_forest { 5 } else { 9 };
            let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
            let x0 = (min_x.floor() as i32).max(0);
            let z0 = (min_z.floor() as i32).max(0);
            let x1 = (max_x.ceil() as i32).min(world.width as i32 - 1);
            let z1 = (max_z.ceil() as i32).min(world.length as i32 - 1);

            let grass_id = world.intern_block("minecraft:short_grass");
            let fern_id = world.intern_block("minecraft:fern");
            let poppy_id = world.intern_block("minecraft:poppy");
            let dandelion_id = world.intern_block("minecraft:dandelion");
            let cornflower_id = world.intern_block("minecraft:cornflower");
            let daisy_id = world.intern_block("minecraft:oxeye_daisy");

            for z in z0..=z1 {
                for x in x0..=x1 {
                    if !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                        continue;
                    }
                    let h = hash2d(x, z, cfg.seed);
                    if x % step == 0 && z % step == 0 && (h % 100) < (if is_forest { density_thresh + 30 } else { density_thresh }) {
                        let sp = if cfg.vegetation.varied_species {
                            if is_forest { (h % 4) as usize } else { (h % 6) as usize }
                        } else {
                            0
                        };
                        let jx = x + ((h >> 8) % 3) as i32 - 1;
                        let jz = z + ((h >> 12) % 3) as i32 - 1;
                        place_tree(world, jx, jz, sp, cfg.vegetation.custom_tree_shapes, cfg.seed);
                    } else if cfg.vegetation.grass_and_flowers {
                        let sy = world.get_surface_y(x, z);
                        let ground = world.block_name(world.get_block_id(x, sy, z));
                        if world.get_block_id(x, sy + 1, z) == 0 && (ground == "minecraft:grass_block" || ground == "minecraft:moss_block") {
                            if is_forest && h % 11 == 0 {
                                world.set_block_id(x, sy + 1, z, fern_id);
                            } else if h % 7 == 0 {
                                world.set_block_id(x, sy + 1, z, grass_id);
                            } else if h % 43 == 0 {
                                world.set_block_id(x, sy + 1, z, poppy_id);
                            } else if h % 59 == 0 {
                                world.set_block_id(x, sy + 1, z, dandelion_id);
                            } else if h % 83 == 0 {
                                world.set_block_id(x, sy + 1, z, cornflower_id);
                            } else if h % 101 == 0 {
                                world.set_block_id(x, sy + 1, z, daisy_id);
                            }
                        }
                    }
                }
            }
        }
    }
}
