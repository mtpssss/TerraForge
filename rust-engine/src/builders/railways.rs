use crate::config::GenerationConfig;
use crate::sources::osm::OsmData;
use crate::world::VoxelWorld;
use std::collections::{HashMap, HashSet};

/// Trace a 4-connected orthogonal cell path for Minecraft rails (diagonal jumps break rail connectivity!).
fn trace_orthogonal_path(pts: &[(f64, f64)]) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::new();
    for i in 0..pts.len().saturating_sub(1) {
        let (x0, z0) = pts[i];
        let (x1, z1) = pts[i + 1];
        let dx = x1 - x0;
        let dz = z1 - z0;
        let steps = (dx.abs().max(dz.abs()) * 2.0).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let x = (x0 + dx * t).round() as i32;
            let z = (z0 + dz * t).round() as i32;
            if let Some(&(px, pz)) = out.last() {
                if px == x && pz == z {
                    continue;
                }
                // Insert intermediate orthogonal corner step if both X and Z moved
                let mut cx = px;
                let mut cz = pz;
                while cx != x || cz != z {
                    if (x - cx).abs() >= (z - cz).abs() && cx != x {
                        cx += (x - cx).signum();
                    } else if cz != z {
                        cz += (z - cz).signum();
                    }
                    if out.last() != Some(&(cx, cz)) {
                        out.push((cx, cz));
                    }
                }
            } else {
                out.push((x, z));
            }
        }
    }
    // Remove immediate hairpins (A -> B -> A) that confuse corner rail orientation
    let mut clean: Vec<(i32, i32)> = Vec::with_capacity(out.len());
    for pt in out {
        if clean.len() >= 2 && clean[clean.len() - 2] == pt {
            clean.pop();
        } else {
            clean.push(pt);
        }
    }
    clean
}

#[inline]
fn is_paved_road_block(name: &str) -> bool {
    matches!(
        name,
        "minecraft:gray_concrete"
            | "minecraft:gray_terracotta"
            | "minecraft:cyan_terracotta"
            | "minecraft:polished_blackstone"
            | "minecraft:white_concrete"
            | "minecraft:yellow_concrete"
            | "minecraft:light_gray_concrete"
    )
}

pub fn build_railways(world: &mut VoxelWorld, osm: &OsmData, cfg: &GenerationConfig) {
    if !cfg.roads.enabled || !cfg.roads.railways {
        return;
    }

    let gravel_id = world.intern_block("minecraft:gravel");
    let andesite_id = world.intern_block("minecraft:polished_andesite");
    let stone_bricks_id = world.intern_block("minecraft:stone_bricks");
    let guardrail_id = world.intern_block("minecraft:stone_brick_wall");
    let pole_id = world.intern_block("minecraft:iron_bars");
    let sleeper_id = world.intern_block("minecraft:spruce_planks");
    let air_id = 0u16;

    // Map of (x, z) -> rail_y for global connected rail-state resolution
    let mut rail_heights: HashMap<(i32, i32), i32> = HashMap::new();
    let mut ordered_tracks: Vec<Vec<(i32, i32, i32)>> = Vec::new();
    let mut parapet_cells: HashSet<(i32, i32, i32)> = HashSet::new();

    // Pre-collect all active surface railway track cells so parapets & poles NEVER block diagonal or parallel tracks
    let mut all_track_xz: HashSet<(i32, i32)> = HashSet::new();
    for rw in &osm.railways {
        if rw.is_tunnel {
            continue;
        }
        for (tx, tz) in trace_orthogonal_path(&rw.points) {
            all_track_xz.insert((tx, tz));
        }
    }

    for rw in &osm.railways {
        // Never draw underground subways or railway tunnels across surface streets, buildings, or parks!
        if rw.is_tunnel {
            continue;
        }
        let path = trace_orthogonal_path(&rw.points);
        if path.len() < 2 {
            continue;
        }
        let is_tram = rw.rail_type == "tram";

        // 1. Sample raw ground/water elevation along the 4-connected path
        let n = path.len();
        let mut raw_bed_y = vec![64i32; n];
        let mut over_water = vec![false; n];
        for (i, &(x, z)) in path.iter().enumerate() {
            if !world.in_bounds_xz(x, z) {
                raw_bed_y[i] = if i > 0 { raw_bed_y[i - 1] } else { 64 };
                continue;
            }
            let sy = world.get_surface_y(x, z);
            let nm = world.block_name(world.get_block_id(x, sy, z));
            if nm.contains("water") {
                over_water[i] = true;
                raw_bed_y[i] = sy + 2; // Clear bridge deck +2 above water surface!
            } else if rw.is_bridge {
                raw_bed_y[i] = sy;
            } else {
                raw_bed_y[i] = sy;
            }
        }

        // Smooth elevation profile (4 passes) so tracks glide smoothly over terrain bumps
        let mut smooth_f: Vec<f64> = raw_bed_y.iter().map(|&v| v as f64).collect();
        for _ in 0..4 {
            let prev = smooth_f.clone();
            for i in 1..n.saturating_sub(1) {
                // Keep bridge water clearance intact while smoothing approaches
                let smoothed = (prev[i - 1] + prev[i] * 2.0 + prev[i + 1]) * 0.25;
                smooth_f[i] = if over_water[i] {
                    smoothed.max(raw_bed_y[i] as f64)
                } else {
                    smoothed
                };
            }
        }

        // Clamp slope strictly to at most ±1 Y per orthogonal step so Minecraft ascending rails ALWAYS connect!
        let mut bed_y: Vec<i32> = smooth_f.iter().map(|&v| v.round() as i32).collect();
        for i in 1..n {
            if bed_y[i] > bed_y[i - 1] + 1 {
                bed_y[i] = bed_y[i - 1] + 1;
            } else if bed_y[i] < bed_y[i - 1] - 1 {
                bed_y[i] = bed_y[i - 1] - 1;
            }
        }
        for i in (0..n.saturating_sub(1)).rev() {
            if bed_y[i] > bed_y[i + 1] + 1 {
                bed_y[i] = bed_y[i + 1] + 1;
            } else if bed_y[i] < bed_y[i + 1] - 1 {
                bed_y[i] = bed_y[i + 1] - 1;
            }
        }

        // 2. Build embankment / railway bridge / level crossing & lay rail bed
        let mut track_xyz: Vec<(i32, i32, i32)> = Vec::with_capacity(n);
        for (idx, &(x, z)) in path.iter().enumerate() {
            if !world.in_bounds_xz(x, z) || !world.is_clipped_in(x, z) {
                continue;
            }
            let by = bed_y[idx].clamp(-58, 312);
            let local_sy = world.get_surface_y(x, z);
            let local_top_nm = world.block_name(world.get_block_id(x, local_sy, z)).to_string();
            let is_bridge_span = over_water[idx] || (by > local_sy && (rw.is_bridge || (idx > 0 && over_water[idx - 1]) || (idx + 1 < n && over_water[idx + 1])));
            let is_road_crossing = !is_bridge_span && is_paved_road_block(&local_top_nm) && (by - local_sy).abs() <= 1;
            let eff_by = if is_road_crossing { local_sy } else { by };

            // Determine smoothed tangent direction (±4 steps) so diagonal bridges never flip 90° on 1-block raster steps
            let (prev_x, prev_z) = path[idx.saturating_sub(4)];
            let (next_x, next_z) = path[(idx + 4).min(n - 1)];
            let along_x = (next_x - prev_x).abs() >= (next_z - prev_z).abs();

            // Clear headroom tunnel/corridor above rail (4 blocks) without chopping buildings far sideways
            for cy in (eff_by + 1)..=(eff_by + 4) {
                world.set_block_id(x, cy, z, air_id);
            }

            if is_road_crossing {
                // Clean level crossing: keep paved asphalt road intact underneath rail!
            } else if is_tram {
                // Urban tramway: sleek flush stone bed without wide rural gravel mounds
                for fy in local_sy.min(eff_by)..=eff_by {
                    world.set_block_id(x, fy, z, andesite_id);
                }
            } else if is_bridge_span {
                // Proper masonry railway bridge deck + side parapets + piers every 9 blocks into riverbed!
                let perp_offsets = if along_x { [(0, -1), (0, 0), (0, 1)] } else { [(-1, 0), (0, 0), (1, 0)] };
                for &(ox, oz) in &perp_offsets {
                    let bx = x + ox;
                    let bz = z + oz;
                    if !world.in_bounds_xz(bx, bz) {
                        continue;
                    }
                    world.set_block_id(bx, eff_by - 1, bz, stone_bricks_id);
                    if ox == 0 && oz == 0 {
                        world.set_block_id(bx, eff_by, bz, if idx % 2 == 0 { sleeper_id } else { gravel_id });
                    } else {
                        world.set_block_id(bx, eff_by, bz, stone_bricks_id);
                        if !all_track_xz.contains(&(bx, bz)) {
                            world.set_block_id(bx, eff_by + 1, bz, guardrail_id);
                            parapet_cells.insert((bx, eff_by + 1, bz));
                            for cy in (eff_by + 2)..=(eff_by + 4) {
                                world.set_block_id(bx, cy, bz, air_id);
                            }
                        }
                        if idx % 9 == 0 {
                            let mut py = eff_by - 2;
                            let min_py = (eff_by - 28).max(-60);
                            while py >= min_py {
                                let ex = world.block_name(world.get_block_id(bx, py, bz));
                                if ex != "minecraft:air" && !ex.contains("water") {
                                    break;
                                }
                                world.set_block_id(bx, py, bz, stone_bricks_id);
                                py -= 1;
                            }
                        }
                    }
                }
            } else {
                // Standard ballasted railway embankment (never overwrites adjacent paved roads!)
                let perp_offsets = if along_x { [(0, -1), (0, 0), (0, 1)] } else { [(-1, 0), (0, 0), (1, 0)] };
                for &(ox, oz) in &perp_offsets {
                    let bx = x + ox;
                    let bz = z + oz;
                    if !world.in_bounds_xz(bx, bz) {
                        continue;
                    }
                    let bsy = world.get_surface_y(bx, bz);
                    let bnm = world.block_name(world.get_block_id(bx, bsy, bz));
                    if (ox != 0 || oz != 0) && (is_paved_road_block(bnm) || bnm.contains("water")) {
                        continue;
                    }
                    for fy in bsy.min(eff_by)..eff_by {
                        world.set_block_id(bx, fy, bz, gravel_id);
                    }
                    let top_b = if ox == 0 && oz == 0 && idx % 2 == 0 {
                        sleeper_id
                    } else {
                        gravel_id
                    };
                    world.set_block_id(bx, eff_by, bz, top_b);
                    if ox != 0 || oz != 0 {
                        world.set_block_id(bx, eff_by + 1, bz, air_id);
                    }
                }

                // Overhead catenary poles on non-bridge, non-crossing stretches
                if cfg.roads.catenary_poles && !is_tram && idx % 16 == 4 {
                    let (px, pz) = if along_x { (x, z + 2) } else { (x + 2, z) };
                    if world.in_bounds_xz(px, pz) && !all_track_xz.contains(&(px, pz)) {
                        let py = world.get_surface_y(px, pz);
                        let pnm = world.block_name(world.get_block_id(px, py, pz));
                        if !is_paved_road_block(pnm) && !pnm.contains("water") && world.get_block_id(px, py + 1, pz) == 0 {
                            for h in 1..=5 {
                                world.set_block_id(px, py + h, pz, pole_id);
                            }
                        }
                    }
                }
            }

            let ry = eff_by + 1;
            rail_heights.insert((x, z), ry);
            track_xyz.push((x, ry, z));
        }

        if track_xyz.len() >= 2 {
            ordered_tracks.push(track_xyz);
        }
    }

    // 3. Place EVERY rail with exact Minecraft `shape=...` (straight, 90° curve, or ascending slope!)
    for track in &ordered_tracks {
        let len = track.len();
        for i in 0..len {
            let (x, y, z) = track[i];
            if !world.in_bounds(x, y, z) || !world.is_clipped_in(x, z) {
                continue;
            }
            // Prefer exact sequence neighbors along this track, falling back to global rail_heights at junctions
            let prev = if i > 0 { Some(track[i - 1]) } else { None };
            let next = if i + 1 < len { Some(track[i + 1]) } else { None };

            let has_dir = |dx: i32, dz: i32| -> Option<i32> {
                for nb in [prev, next].into_iter().flatten() {
                    if nb.0 == x + dx && nb.2 == z + dz && (nb.1 - y).abs() <= 1 {
                        return Some(nb.1 - y);
                    }
                }
                if let Some(&ny) = rail_heights.get(&(x + dx, z + dz)) {
                    if (ny - y).abs() <= 1 {
                        return Some(ny - y);
                    }
                }
                None
            };

            let n = has_dir(0, -1);
            let s = has_dir(0, 1);
            let w = has_dir(-1, 0);
            let e = has_dir(1, 0);

            // Ascending slopes take priority when a neighbor rail is at y + 1
            // (Note: Minecraft forbids curved ascending rails, so straight ascending wins!)
            let shape = if n == Some(1) && (s.is_some() || (e.is_none() && w.is_none())) {
                "ascending_north"
            } else if s == Some(1) && (n.is_some() || (e.is_none() && w.is_none())) {
                "ascending_south"
            } else if e == Some(1) && (w.is_some() || (n.is_none() && s.is_none())) {
                "ascending_east"
            } else if w == Some(1) && (e.is_some() || (n.is_none() && s.is_none())) {
                "ascending_west"
            } else if s.is_some() && e.is_some() && n.is_none() && w.is_none() {
                "south_east"
            } else if s.is_some() && w.is_some() && n.is_none() && e.is_none() {
                "south_west"
            } else if n.is_some() && w.is_some() && s.is_none() && e.is_none() {
                "north_west"
            } else if n.is_some() && e.is_some() && s.is_none() && w.is_none() {
                "north_east"
            } else if (e.is_some() || w.is_some()) && n.is_none() && s.is_none() {
                "east_west"
            } else if n.is_some() && s.is_some() {
                "north_south"
            } else if e.is_some() && w.is_some() {
                "east_west"
            } else if e.is_some() || w.is_some() {
                "east_west"
            } else {
                "north_south"
            };

            let state = format!("minecraft:rail[shape={shape},waterlogged=false]");
            world.set_block(x, y, z, &state);
        }
    }

    // 4. Connect railway bridge parapets cleanly
    for &(rx, ry, rz) in &parapet_cells {
        let is_conn = |px: i32, pz: i32| -> bool {
            parapet_cells.contains(&(px, ry, pz))
                || (world.in_bounds(px, ry, pz)
                    && world.block_name(world.get_block_id(px, ry, pz)).contains("_wall"))
        };
        let e = is_conn(rx + 1, rz);
        let w = is_conn(rx - 1, rz);
        let n = is_conn(rx, rz - 1);
        let s = is_conn(rx, rz + 1);
        let up = !((n && s && !e && !w) || (e && w && !n && !s));
        let state = format!(
            "minecraft:stone_brick_wall[east={},north={},south={},up={up},waterlogged=false,west={}]",
            if e { "low" } else { "none" },
            if n { "low" } else { "none" },
            if s { "low" } else { "none" },
            if w { "low" } else { "none" },
        );
        world.set_block(rx, ry, rz, &state);
    }
}
