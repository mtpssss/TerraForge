use crate::builders::rasterize_polyline;
use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;

pub fn build_railways(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.roads.enabled || !cfg.roads.railways {
        return;
    }

    let gravel_id = world.intern_block("minecraft:gravel");
    let rail_id = world.intern_block("minecraft:rail");
    let pole_id = world.intern_block("minecraft:iron_bars");
    let sleeper_id = world.intern_block("minecraft:spruce_planks");
    let mut counter = 0usize;

    for rw in &osm.railways {
        rasterize_polyline(&rw.points, |x, z, _, dx, dz| {
            if !world.in_bounds_xz(x, z) {
                return;
            }
            let sy = world.get_surface_y(x, z);
            // Clear headroom above track so rails are never buried inside hills
            for cy in (sy + 1)..=(sy + 4) {
                world.set_block_id(x, cy, z, 0);
            }
            // Ballast bed with solid foundation over shallow water
            for oz in -1..=1 {
                for ox in -1..=1 {
                    if world.in_bounds_xz(x + ox, z + oz) {
                        let existing = world.block_name(world.get_block_id(x + ox, sy, z + oz));
                        if existing.contains("water") {
                            world.set_block(x + ox, sy - 1, z + oz, "minecraft:stone_bricks");
                        }
                        world.set_block_id(x + ox, sy, z + oz, gravel_id);
                    }
                }
            }
            if counter % 2 == 0 {
                world.set_block_id(x, sy, z, sleeper_id);
            }
            world.set_block_id(x, sy + 1, z, rail_id);

            // Overhead catenary poles
            if cfg.roads.catenary_poles && counter % 14 == 0 {
                let (px, pz) = if dx.abs() >= dz.abs() { (x, z + 2) } else { (x + 2, z) };
                if world.in_bounds_xz(px, pz) {
                    let py = world.get_surface_y(px, pz);
                    for h in 1..=5 {
                        world.set_block_id(px, py + h, pz, pole_id);
                    }
                }
            }
            counter += 1;
        });
    }
}
