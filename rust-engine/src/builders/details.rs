use crate::builders::rasterize_polyline;
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

pub fn build_details(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.details.enabled {
        return;
    }

    // Barriers: fences, walls, hedges (persistent leaves prevent decay!)
    let fence_id = world.intern_block("minecraft:oak_fence");
    let wall_id = world.intern_block("minecraft:stone_brick_wall");
    let hedge_id = world.intern_block("minecraft:azalea_leaves[persistent=true]");

    for bar in &osm.barriers {
        let bid = match bar.kind.as_str() {
            "fence" => {
                if !cfg.details.fences_walls { continue; }
                fence_id
            }
            "wall" | "retaining_wall" => {
                if !cfg.details.fences_walls { continue; }
                wall_id
            }
            "hedge" => {
                if !cfg.vegetation.hedges { continue; }
                hedge_id
            }
            _ => continue,
        };
        rasterize_polyline(&bar.points, |x, z, _, _, _| {
            if !world.in_bounds_xz(x, z) {
                return;
            }
            let sy = world.get_surface_y(x, z);
            world.set_block_id(x, sy + 1, z, bid);
            if bar.kind == "hedge" {
                world.set_block_id(x, sy + 2, z, bid);
            }
        });
    }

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
                world.set_block(x, sy + 1, z, "minecraft:iron_bars");
                world.set_block(x, sy + 2, z, "minecraft:iron_bars");
                world.set_block(x, sy + 3, z, "minecraft:iron_bars");
                world.set_block(x, sy + 4, z, "minecraft:lantern");
            }
            "traffic_signals" if cfg.details.traffic_signals => {
                world.set_block(x, sy + 1, z, "minecraft:iron_bars");
                world.set_block(x, sy + 2, z, "minecraft:iron_bars");
                world.set_block(x, sy + 3, z, "minecraft:black_concrete");
                world.set_block(x, sy + 4, z, "minecraft:ochre_froglight");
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
                for dy in 1..=7 {
                    world.set_block(x, sy + dy, z, "minecraft:iron_bars");
                }
                world.set_block(x - 1, sy + 6, z, "minecraft:iron_bars");
                world.set_block(x + 1, sy + 6, z, "minecraft:iron_bars");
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
