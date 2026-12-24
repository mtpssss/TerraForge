use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

#[inline]
fn is_plantable_ground(name: &str) -> bool {
    matches!(
        name,
        "minecraft:grass_block" | "minecraft:moss_block" | "minecraft:podzol"
    )
}

#[inline]
fn is_blocked_for_tree(name: &str) -> bool {
    let blocked = [
        "water",
        "concrete",
        "stone_bricks",
        "bricks",
        "terracotta",
        "planks",
        "cobblestone",
        "gravel",
        "smooth_stone",
        "andesite",
        "blackstone",
        "glass",
        "rail",
        "farmland",
        "dirt_path",
        "packed_mud",
        "coarse_dirt",
        "sand",
        "snow",
        "mud",
        "slab",
        "stairs",
        "fence",
        "wall",
        "door",
    ];
    blocked.iter().any(|k| name.contains(k))
}

fn place_tree(world: &mut VoxelWorld, x: i32, z: i32, species: usize, custom_shapes: bool, seed: u64) {
    if !world.in_bounds_xz(x, z) || !world.is_clipped_in(x, z) {
        return;
    }
    let sy = world.get_surface_y(x, z);
    let top_name = world.block_name(world.get_block_id(x, sy, z)).to_string();
    if is_blocked_for_tree(&top_name) {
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
                    if dx.abs() + dz.abs() <= r + (if r == 2 { 0 } else { 1 })
                        && world.get_block_id(x + dx, sy + dy, z + dz) == 0
                    {
                        world.set_block_id(x + dx, sy + dy, z + dz, leaf_id);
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
                    if dx * dx + dz * dz <= r * r + 1
                        && world.get_block_id(x + dx, cy + dy, z + dz) == 0
                    {
                        world.set_block_id(x + dx, cy + dy, z + dz, leaf_id);
                    }
                }
            }
        }
    }
}

fn place_bush(world: &mut VoxelWorld, x: i32, z: i32, leaf_id: u16, seed: u64) {
    if !world.in_bounds_xz(x, z) || !world.is_clipped_in(x, z) {
        return;
    }
    let sy = world.get_surface_y(x, z);
    let ground = world.block_name(world.get_block_id(x, sy, z));
    if !is_plantable_ground(ground) || world.get_block_id(x, sy + 1, z) != 0 {
        return;
    }
    world.set_block_id(x, sy + 1, z, leaf_id);
    let h = hash2d(x, z, seed.wrapping_add(77));
    if h % 3 == 0 && world.get_block_id(x, sy + 2, z) == 0 {
        world.set_block_id(x, sy + 2, z, leaf_id);
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        if hash2d(x + dx, z + dz, seed) % 3 == 0 {
            let nsy = world.get_surface_y(x + dx, z + dz);
            if (nsy - sy).abs() <= 1 && world.get_block_id(x + dx, nsy + 1, z + dz) == 0 {
                let ng = world.block_name(world.get_block_id(x + dx, nsy, z + dz));
                if is_plantable_ground(ng) {
                    world.set_block_id(x + dx, nsy + 1, z + dz, leaf_id);
                }
            }
        }
    }
}

pub fn build_vegetation(
    world: &mut VoxelWorld,
    osm: &OsmData,
    satellite: Option<&[[u8; 3]]>,
    cfg: &GenerationConfig,
) {
    if !cfg.vegetation.enabled {
        return;
    }

    let grass_id = world.intern_block("minecraft:short_grass");
    let tall_grass_lo_id = world.intern_block("minecraft:tall_grass[half=lower]");
    let tall_grass_hi_id = world.intern_block("minecraft:tall_grass[half=upper]");
    let fern_id = world.intern_block("minecraft:fern");
    let large_fern_lo_id = world.intern_block("minecraft:large_fern[half=lower]");
    let large_fern_hi_id = world.intern_block("minecraft:large_fern[half=upper]");
    let flowers = [
        world.intern_block("minecraft:poppy"),
        world.intern_block("minecraft:dandelion"),
        world.intern_block("minecraft:cornflower"),
        world.intern_block("minecraft:oxeye_daisy"),
        world.intern_block("minecraft:azure_bluet"),
        world.intern_block("minecraft:allium"),
    ];
    let bush_oak_id = world.intern_block("minecraft:oak_leaves[persistent=true]");
    let bush_azalea_id = world.intern_block("minecraft:azalea_leaves[persistent=true]");
    let bush_spruce_id = world.intern_block("minecraft:spruce_leaves[persistent=true]");
    let cobble_id = world.intern_block("minecraft:cobblestone");
    let mossy_cobble_id = world.intern_block("minecraft:mossy_cobblestone");
    let andesite_id = world.intern_block("minecraft:andesite");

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

    // 2. Forest & park procedural tree scatter + rich undergrowth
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
            if x1 < x0 || z1 < z0 {
                continue;
            }

            for z in z0..=z1 {
                for x in x0..=x1 {
                    if !point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                        continue;
                    }
                    let h = hash2d(x, z, cfg.seed);
                    if x % step == 0
                        && z % step == 0
                        && (h % 100) < (if is_forest { density_thresh + 30 } else { density_thresh })
                    {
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
                        if world.get_block_id(x, sy + 1, z) == 0 && is_plantable_ground(ground) {
                            if is_forest && h % 29 == 0 {
                                place_bush(
                                    world,
                                    x,
                                    z,
                                    if h % 2 == 0 { bush_oak_id } else { bush_spruce_id },
                                    cfg.seed,
                                );
                            } else if is_forest && h % 13 == 0 && world.get_block_id(x, sy + 2, z) == 0 {
                                world.set_block_id(x, sy + 1, z, large_fern_lo_id);
                                world.set_block_id(x, sy + 2, z, large_fern_hi_id);
                            } else if is_forest && h % 6 == 0 {
                                world.set_block_id(x, sy + 1, z, fern_id);
                            } else if h % 4 == 0 {
                                world.set_block_id(x, sy + 1, z, grass_id);
                            } else if h % 23 == 0 && world.get_block_id(x, sy + 2, z) == 0 {
                                world.set_block_id(x, sy + 1, z, tall_grass_lo_id);
                                world.set_block_id(x, sy + 2, z, tall_grass_hi_id);
                            } else if h % 31 == 0 {
                                let fi = (hash2d(x / 6, z / 6, cfg.seed) as usize) % flowers.len();
                                world.set_block_id(x, sy + 1, z, flowers[fi]);
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Global plains, meadows, hills & satellite-canopy vegetation pass!
    // Brings life to open terrain outside OSM forest/park polygons (grass tufts, wildflowers,
    // shrubs, small boulders on slopes, and sparse trees on hills & dark-green satellite patches).
    let w = world.width as i32;
    let l = world.length as i32;
    let base_y = cfg.elevation.base_height;
    let density_scale = cfg.vegetation.tree_density.clamp(0.1, 1.0);

    for z in 0..l {
        for x in 0..w {
            if !world.is_clipped_in(x, z) {
                continue;
            }
            let sy = world.get_surface_y(x, z);
            if world.get_block_id(x, sy + 1, z) != 0 {
                continue;
            }
            let ground = world.block_name(world.get_block_id(x, sy, z));
            if !is_plantable_ground(ground) {
                continue;
            }

            let h = hash2d(x, z, cfg.seed.wrapping_add(1337));
            let patch_h = hash2d(x.div_euclid(10), z.div_euclid(10), cfg.seed.wrapping_add(4099));
            let patch_lush = (patch_h % 100) as i32; // 0..99 organic meadow density patch

            let rel_elev = sy - base_y;
            let n_sl = (world.get_surface_y(x + 1, z) - world.get_surface_y(x - 1, z)).abs()
                + (world.get_surface_y(x, z + 1) - world.get_surface_y(x, z - 1)).abs();

            // Check satellite canopy darkness (real tree clusters outside OSM forest polygons!)
            let is_sat_tree = satellite
                .map(|sat| {
                    let rgb = sat[z as usize * world.width + x as usize];
                    let [r, g, b] = rgb;
                    let lum = (r as i32 * 3 + g as i32 * 6 + b as i32) / 10;
                    g as i32 > r as i32 + 12 && g as i32 > b as i32 + 10 && lum >= 32 && lum <= 118
                })
                .unwrap_or(false);

            // Real satellite green canopy trees (cleanly spaced so they never crowd buildings/roads)
            if cfg.vegetation.forest_scatter && is_sat_tree && x % 7 == 0 && z % 7 == 0 {
                let thresh = (55.0 * density_scale) as u64;
                if (h % 100) < thresh {
                    let sp = if !cfg.vegetation.varied_species {
                        0
                    } else if rel_elev >= 22 {
                        if h % 3 == 0 { 0 } else { 2 }
                    } else {
                        (h % 4) as usize
                    };
                    let jx = x + ((h >> 6) % 3) as i32 - 1;
                    let jz = z + ((h >> 10) % 3) as i32 - 1;
                    place_tree(world, jx, jz, sp, cfg.vegetation.custom_tree_shapes, cfg.seed);
                    continue;
                }
            }

            // Sparse scenic trees on open rolling hills & meadow groves
            if cfg.vegetation.forest_scatter && x % 14 == 0 && z % 14 == 0 && patch_lush > 62 {
                let hill_chance = if rel_elev >= 10 { 26u64 } else { 14u64 };
                if (h % 100) < (hill_chance as f64 * density_scale) as u64 {
                    let sp = if !cfg.vegetation.varied_species {
                        0
                    } else if rel_elev >= 18 {
                        2 // spruce on higher hills
                    } else {
                        (h % 3) as usize // oak, birch, spruce
                    };
                    place_tree(world, x, z, sp, cfg.vegetation.custom_tree_shapes, cfg.seed);
                    continue;
                }
            }

            // Natural shrubs/bushes on hillsides and meadow patches
            if cfg.vegetation.hedges && patch_lush > 42 && h % 97 == 0 {
                let leaf_id = if rel_elev >= 16 {
                    bush_spruce_id
                } else if h % 3 == 0 {
                    bush_azalea_id
                } else {
                    bush_oak_id
                };
                place_bush(world, x, z, leaf_id, cfg.seed);
                continue;
            }

            // Small natural hillside rocks/boulders on steeper grassy slopes
            if n_sl >= 3 && h % 127 == 0 {
                let rock = match h % 3 {
                    0 => andesite_id,
                    1 => mossy_cobble_id,
                    _ => cobble_id,
                };
                world.set_block_id(x, sy + 1, z, rock);
                continue;
            }

            // Organic grass tufts, tall grass, ferns & clustered wildflower meadows across all plains & hills!
            if cfg.vegetation.grass_and_flowers {
                let grass_chance = if patch_lush > 60 {
                    30
                } else if patch_lush > 25 {
                    18
                } else {
                    9
                };
                let roll = (h % 100) as i32;
                if roll < grass_chance {
                    if rel_elev >= 14 && roll % 3 == 0 {
                        world.set_block_id(x, sy + 1, z, fern_id);
                    } else if roll % 7 == 0 && patch_lush > 52 && world.get_block_id(x, sy + 2, z) == 0 {
                        world.set_block_id(x, sy + 1, z, tall_grass_lo_id);
                        world.set_block_id(x, sy + 2, z, tall_grass_hi_id);
                    } else {
                        world.set_block_id(x, sy + 1, z, grass_id);
                    }
                } else if patch_lush > 68 && h % 37 == 0 {
                    let fi = (patch_h as usize) % flowers.len();
                    world.set_block_id(x, sy + 1, z, flowers[fi]);
                } else if h % 163 == 0 {
                    let fi = (h as usize) % flowers.len();
                    world.set_block_id(x, sy + 1, z, flowers[fi]);
                }
            }
        }
    }
}
