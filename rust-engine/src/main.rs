mod anvil;
mod builders;
mod config;
mod geo;
mod map_art;
mod nbt;
mod palette;
mod preview;
mod sources;
mod world;

use config::GenerationConfig;
use geo::GeoTransform;
use reqwest::blocking::Client;
use serde::Serialize;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use world::VoxelWorld;

#[derive(Serialize)]
struct ProgressEvent<'a> {
    #[serde(rename = "type")]
    event_type: &'a str,
    stage: &'a str,
    percent: f32,
    message: &'a str,
}

#[derive(Serialize)]
struct LandmarkInfo {
    name: String,
    kind: String,
    x: i32,
    y: i32,
    z: i32,
}

#[derive(Serialize)]
struct DoneEvent<'a> {
    #[serde(rename = "type")]
    event_type: &'a str,
    world_dir: String,
    preview_path: String,
    width: usize,
    length: usize,
    blocks: u64,
    chunks: usize,
    buildings: usize,
    roads: usize,
    railways: usize,
    water_bodies: usize,
    trees_nodes: usize,
    signs_placed: usize,
    pois_loaded: usize,
    spawn: [i32; 3],
    elevation_range: [i32; 2],
    landmarks: Vec<LandmarkInfo>,
    elapsed_ms: u128,
    used_offline_fallback: bool,
    warnings: Vec<String>,
}

fn emit_progress(stage: &str, percent: f32, message: &str) {
    let ev = ProgressEvent {
        event_type: "progress",
        stage,
        percent,
        message,
    };
    if let Ok(line) = serde_json::to_string(&ev) {
        let mut out = io::stdout();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

fn emit_error(msg: &str) {
    let payload = serde_json::json!({
        "type": "error",
        "message": msg,
    });
    println!("{payload}");
    let _ = io::stdout().flush();
}

fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().to_string();
    if trimmed.is_empty() {
        "TerraForge_World".to_string()
    } else {
        trimmed
    }
}

fn run(config_path: &Path) -> Result<(), String> {
    let start = Instant::now();
    emit_progress("init", 2.0, "Loading configuration...");

    let raw = fs::read_to_string(config_path)
        .map_err(|e| format!("Failed to read config {config_path:?}: {e}"))?;
    let cfg: GenerationConfig =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid config JSON: {e}"))?;

    let geo = GeoTransform::new(cfg.bbox.clone(), cfg.scale_meters_per_block);
    let (mw, mh) = geo.meters_size();
    emit_progress(
        "init",
        5.0,
        &format!(
            "Projected area: {}×{} blocks ({:.0}×{:.0} m, scale 1:{:.2})",
            geo.width, geo.length, mw, mh, geo.scale_meters_per_block
        ),
    );

    let out_base = PathBuf::from(&cfg.output_dir);
    let folder_name = sanitize_folder_name(&cfg.world_name);
    let world_dir = out_base.join(&folder_name);
    fs::create_dir_all(&world_dir)
        .map_err(|e| format!("Failed to create output directory {world_dir:?}: {e}"))?;

    let cache_dir = if cfg.sources.cache_tiles {
        let cd = out_base.join(".terraforge_cache");
        fs::create_dir_all(&cd).ok();
        Some(cd)
    } else {
        None
    };

    let client = Client::builder()
        .timeout(Duration::from_secs(cfg.sources.request_timeout_secs.clamp(5, 90)))
        .connect_timeout(Duration::from_secs(8))
        .tcp_nodelay(true)
        .pool_max_idle_per_host(4)
        .user_agent("TerraForge-Obsidian/1.9.3 (Minecraft Real World Generator)")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut warnings: Vec<String> = Vec::new();
    let mut used_fallback = cfg.offline_mode;

    // 1. Fetch Elevation / DEM
    let mut elev_grid: Option<Vec<f64>> = None;
    let mut osm_data = None;
    let mut sat_grid: Option<Vec<[u8; 3]>> = None;

    if !cfg.offline_mode {
        if cfg.sources.use_terrarium_dem && cfg.elevation.enabled {
            emit_progress("dem", 12.0, "Downloading AWS Terrarium DEM elevation tiles...");
            match sources::elevation::fetch_elevation_grid(
                &client,
                &geo,
                cfg.sources.dem_zoom,
                cache_dir.as_deref(),
            ) {
                Ok((g, src_name)) => {
                    let emin = g.iter().cloned().fold(f64::INFINITY, f64::min);
                    let emax = g.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                    let span = (emax - emin).max(0.0);
                    emit_progress(
                        "dem",
                        24.0,
                        &format!(
                            "{src_name} decoded ({emin:.0}–{emax:.0} m, relief span {span:.0} m)."
                        ),
                    );
                    elev_grid = Some(g);
                }
                Err(e) => {
                    warnings.push(format!("Рельеф (AWS Terrarium DEM) не загрузился — использована плоская основа: {e}"));
                }
            }
        }

        // 2. Fetch Satellite RGB tiles
        if cfg.sources.use_satellite_color {
            emit_progress("satellite", 30.0, "Downloading ESRI World Imagery satellite tiles...");
            match sources::satellite::fetch_satellite_grid(
                &client,
                &geo,
                cfg.sources.satellite_zoom,
                cache_dir.as_deref(),
            ) {
                Ok(g) => {
                    sat_grid = Some(g);
                    emit_progress("satellite", 38.0, "Satellite RGB palette sampled.");
                }
                Err(e) => {
                    warnings.push(format!("Спутниковые тайлы пропущены: {e}"));
                }
            }
        }

        // 3. Fetch OpenStreetMap vector data
        if cfg.sources.use_overpass_osm {
            emit_progress("osm", 44.0, "Querying OpenStreetMap Overpass API (6 mirrors)...");
            match sources::osm::fetch_osm_data(&client, &cfg.bbox, &geo, cache_dir.as_deref()) {
                Ok(d) => {
                    if d.buildings.is_empty() {
                        warnings.push(
                            "В OpenStreetMap не найдено контуров зданий для выбранной области — проверьте масштаб или выберите участок точнее.".to_string(),
                        );
                    }
                    emit_progress(
                        "osm",
                        56.0,
                        &format!(
                            "Loaded {} buildings, {} roads, {} waterways, {} landuse polygons, {} point features, {} POIs.",
                            d.buildings.len(),
                            d.roads.len(),
                            d.waterways.len() + d.water_polys.len(),
                            d.landuses.len(),
                            d.nodes.len(),
                            d.pois.len()
                        ),
                    );
                    osm_data = Some(d);
                }
                Err(e) => {
                    warnings.push(format!(
                        "OpenStreetMap (Overpass API) не ответил — здания, дороги и вода не загружены (повторите генерацию): {e}"
                    ));
                }
            }
        }
    }

    let (final_elev, mut final_osm) = match (elev_grid, osm_data) {
        (Some(ev), Some(od)) => (ev, od),
        (ev_opt, od_opt) => {
            if cfg.offline_mode || (ev_opt.is_none() && od_opt.is_none()) {
                used_fallback = true;
                emit_progress("fallback", 58.0, "Generating high-detail procedural city & terrain...");
                let (fe, fo) = sources::procedural::generate_procedural_scene(geo.width, geo.length, cfg.seed);
                (ev_opt.unwrap_or(fe), od_opt.unwrap_or(fo))
            } else {
                (
                    ev_opt.unwrap_or_else(|| vec![0.0; geo.width * geo.length]),
                    od_opt.unwrap_or_default(),
                )
            }
        }
    };

    // Build Minecraft VoxelWorld
    let mut world = VoxelWorld::new(geo.width, geo.length);

    // Apply user's block exclusion filter (smartly remaps excluded blocks globally!)
    if !cfg.palette.excluded_blocks.is_empty() {
        world.set_excluded_blocks(&cfg.palette.excluded_blocks);
        emit_progress(
            "init",
            59.0,
            &format!(
                "Block filter active: {} block(s) excluded.",
                cfg.palette.excluded_blocks.len()
            ),
        );
    }

    // Optional exact cutout polygon mask (district / circle / freehand lasso)
    if let Some(ref poly_latlon) = cfg.clip_polygon {
        if poly_latlon.len() >= 3 {
            let poly_xz: Vec<(f64, f64)> = poly_latlon
                .iter()
                .map(|&[lat, lon]| geo.latlon_to_xz(lat, lon))
                .collect();
            let mut mask = vec![false; geo.width * geo.length];
            let mut kept = 0usize;
            for z in 0..geo.length {
                for x in 0..geo.width {
                    let inside = builders::point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &poly_xz);
                    if inside {
                        mask[z * geo.width + x] = true;
                        kept += 1;
                    }
                }
            }
            if kept > 0 {
                emit_progress(
                    "init",
                    60.0,
                    &format!("Applied exact shape cutout mask ({kept} active columns)."),
                );
                world.clip_mask = Some(mask);
            }
        }
    }

    emit_progress("terrain", 62.0, "Sculpting terrain, geological strata, slopes & landuse...");
    builders::terrain::build_terrain(&mut world, &final_elev, sat_grid.as_deref(), &final_osm, &cfg);

    emit_progress("water", 69.0, "Carving rivers, lakes, submerged beds & natural banks...");
    builders::water::build_water(&mut world, &final_osm, &cfg);

    emit_progress("roads", 74.0, "Constructing roads, sidewalks, markings, bridges & streetlights...");
    builders::roads::build_roads(&mut world, &final_osm, &cfg);
    builders::railways::build_railways(&mut world, &final_osm, &cfg);

    let infilled = builders::infill::synthesize_missing_buildings(
        &mut final_osm,
        sat_grid.as_deref(),
        world.clip_mask.as_deref(),
        world.width,
        world.length,
        &cfg,
    );
    if infilled > 0 {
        emit_progress(
            "buildings",
            78.0,
            &format!("Detected & restored {infilled} unmapped village/address buildings from satellite & OSM streets."),
        );
    }

    emit_progress(
        "buildings",
        80.0,
        if cfg.generation_mode == "full" {
            "Extruding buildings (FULL mode: open-data floors, podjezd, classrooms, stairs & plaques)..."
        } else {
            "Extruding buildings (STANDARD fast mode)..."
        },
    );
    let signs_placed = builders::buildings::build_buildings(&mut world, &final_osm, sat_grid.as_deref(), &cfg);

    emit_progress("vegetation", 86.0, "Planting OSM trees, custom canopies, forests & flora...");
    builders::vegetation::build_vegetation(&mut world, &final_osm, sat_grid.as_deref(), &cfg);

    emit_progress("details", 89.0, "Placing street furniture, parks, yard fences & micro-details...");
    builders::details::build_details(&mut world, &final_osm, &cfg);

    if !final_osm.border_lines.is_empty() || !final_osm.border_posts.is_empty() {
        emit_progress("border", 91.0, "Building state border fortifications & KPP checkpoint...");
        builders::border::build_state_border(&mut world, &final_osm, cfg.scale_meters_per_block.max(0.25));
    }

    if cfg.post_war.enabled {
        emit_progress("post_war", 91.5, "Applying Post-War ruins, fires, smoke plumes & craters...");
        builders::post_war::apply_post_war_mode(&mut world, &final_osm, &cfg);
    }

    // Final structural & diorama-edge integrity pass (seals cutout water rims & removes any orphaned half-doors / floating attachments)
    sanitize_world_integrity(&mut world);

    // Render shaded top-down preview + world icon.png
    let preview_path = world_dir.join("terraforge_preview.png");
    let icon_path = if cfg.export.write_icon {
        Some(world_dir.join("icon.png"))
    } else {
        None
    };
    emit_progress("preview", 92.0, "Rendering shaded top-down Minecraft preview...");
    preview::render_preview(
        &world,
        &preview_path,
        icon_path.as_deref(),
        cfg.export.preview_resolution.clamp(256, 1536),
    )?;

    let mut total_chunks = 0usize;
    let mut spawn_coords = anvil::find_optimal_spawn(&world);
    if !cfg.export.generate_preview_only {
        emit_progress("anvil", 95.0, "Encoding Minecraft Anvil (.mca) region files & level.dat...");
        let (ch, sp) = anvil::export_anvil_world(&world, &cfg, &world_dir)?;
        total_chunks = ch;
        spawn_coords = sp;
    }

    // Collect world surface Y range & up to 14 real named landmarks for one-click /tp in the UI!
    let mut min_sy = i32::MAX;
    let mut max_sy = i32::MIN;
    for z in 0..world.length {
        for x in 0..world.width {
            if world.is_clipped_in(x as i32, z as i32) {
                let sy = world.get_surface_y(x as i32, z as i32);
                if sy < min_sy { min_sy = sy; }
                if sy > max_sy { max_sy = sy; }
            }
        }
    }
    if min_sy > max_sy {
        min_sy = cfg.elevation.base_height;
        max_sy = cfg.elevation.base_height;
    }

    let mut landmarks: Vec<LandmarkInfo> = Vec::new();
    let mut seen_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    // 1. Named iconic buildings (churches, schools, hospitals, townhalls, stations, named landmarks)
    for b in &final_osm.buildings {
        if landmarks.len() >= 10 {
            break;
        }
        let Some(ref nm) = b.name else { continue };
        let clean = nm.trim();
        if clean.len() < 2 || seen_names.contains(&clean.to_lowercase()) {
            continue;
        }
        let (bmin_x, bmin_z, bmax_x, bmax_z) = builders::polygon_bbox(&b.polygon);
        let bx = ((bmin_x + bmax_x) * 0.5).round() as i32;
        let bz = ((bmin_z + bmax_z) * 0.5).round() as i32;
        if !world.is_clipped_in(bx, bz) {
            continue;
        }
        // Teleport right outside the building footprint on safe open street/ground level!
        let [tx, ty, tz] = anvil::find_safe_spot_near(
            &world,
            ((bmin_x.floor() as i32) - 2).clamp(1, world.width as i32 - 2),
            bz,
            28,
        );
        seen_names.insert(clean.to_lowercase());
        landmarks.push(LandmarkInfo {
            name: clean.to_string(),
            kind: b.building_use.clone().unwrap_or_else(|| b.building_type.clone()),
            x: tx,
            y: ty,
            z: tz,
        });
    }
    // 2. Named POIs (shops, cafes, pharmacies, museums, stations)
    for poi in &final_osm.pois {
        if landmarks.len() >= 14 {
            break;
        }
        let Some(ref nm) = poi.name else { continue };
        let clean = nm.trim();
        if clean.len() < 2 || seen_names.contains(&clean.to_lowercase()) {
            continue;
        }
        let px = poi.x.round() as i32;
        let pz = poi.z.round() as i32;
        if !world.is_clipped_in(px, pz) {
            continue;
        }
        let [tx, ty, tz] = anvil::find_safe_spot_near(&world, px, pz, 24);
        seen_names.insert(clean.to_lowercase());
        landmarks.push(LandmarkInfo {
            name: clean.to_string(),
            kind: poi.category.clone().unwrap_or_else(|| "poi".to_string()),
            x: tx,
            y: ty,
            z: tz,
        });
    }

    let trees_nodes = final_osm.nodes.iter().filter(|n| n.kind == "tree").count();
    let done = DoneEvent {
        event_type: "done",
        world_dir: world_dir.to_string_lossy().to_string(),
        preview_path: preview_path.to_string_lossy().to_string(),
        width: world.width,
        length: world.length,
        blocks: world.placed_blocks,
        chunks: total_chunks,
        buildings: final_osm.buildings.len(),
        roads: final_osm.roads.len(),
        railways: final_osm.railways.len(),
        water_bodies: final_osm.water_polys.len() + final_osm.waterways.len(),
        trees_nodes,
        signs_placed,
        pois_loaded: final_osm.pois.len(),
        spawn: spawn_coords,
        elevation_range: [min_sy, max_sy],
        landmarks,
        elapsed_ms: start.elapsed().as_millis(),
        used_offline_fallback: used_fallback,
        warnings,
    };
    let line = serde_json::to_string(&done).map_err(|e| e.to_string())?;
    println!("{line}");
    let _ = io::stdout().flush();
    Ok(())
}

fn sanitize_world_integrity(world: &mut VoxelWorld) {
    let w = world.width as i32;
    let l = world.length as i32;
    let air_id = 0u16;
    let water_id = world.intern_block("minecraft:water");
    let seagrass_id = world.intern_block("minecraft:seagrass");
    let stone_id = world.intern_block("minecraft:stone");
    let stone_bricks_id = world.intern_block("minecraft:stone_bricks");

    // 1. Seal water blocks right along cutout/map borders so rivers & lakes never spill into void/adjacent chunks
    for z in 0..l {
        for x in 0..w {
            if !world.is_clipped_in(x, z) {
                continue;
            }
            let is_border = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
                .iter()
                .any(|&(nx, nz)| !world.in_bounds_xz(nx, nz) || !world.is_clipped_in(nx, nz));
            if !is_border {
                continue;
            }
            let sy = world.get_surface_y(x, z);
            for y in (sy - 12).max(-63)..=(sy + 4).min(318) {
                if world.get_block_id(x, y, z) == water_id || world.get_block_id(x, y, z) == seagrass_id {
                    world.set_block_id(x, y, z, stone_id);
                }
            }
        }
    }

    // 2. Seal any dry-bank water leaks, fix glass door jambs, normalize double-door hinges, and clear floating attachments
    let mut to_clear: Vec<(i32, i32, i32)> = Vec::new();
    let mut bank_seals: Vec<(i32, i32, i32, u16)> = Vec::new();
    let mut jamb_fixes: Vec<(i32, i32, i32, u16)> = Vec::new();
    let mut door_hinge_updates: Vec<(i32, i32, i32, String)> = Vec::new();

    let extract_prop = |raw: &str, key: &str| -> Option<String> {
        let b = raw.find('[')?;
        let props = raw[b + 1..].trim_end_matches(']');
        for p in props.split(',') {
            let (k, v) = p.split_once('=')?;
            if k.trim() == key {
                return Some(v.trim().to_string());
            }
        }
        None
    };

    let coords: Vec<(i32, i32, i32)> = world.sections.keys().copied().collect();
    for (cx, sy_sec, cz) in coords {
        for ly in 0..16i32 {
            let y = sy_sec * 16 + ly;
            if y <= -63 || y >= 318 {
                continue;
            }
            for lz in 0..16i32 {
                let z = cz * 16 + lz;
                if z < 0 || z >= l {
                    continue;
                }
                for lx in 0..16i32 {
                    let x = cx * 16 + lx;
                    if x < 0 || x >= w || !world.is_clipped_in(x, z) {
                        continue;
                    }
                    let bid = world.get_block_id(x, y, z);
                    if bid == 0 {
                        continue;
                    }
                    let raw = world.block_name(bid).to_string();
                    let base = raw.split('[').next().unwrap_or(&raw);

                    if bid == water_id || bid == seagrass_id {
                        // Ensure every horizontal neighbor is either solid/water at y, OR a valid downstream water channel at y-1!
                        for (nx, nz) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                            if !world.in_bounds_xz(nx, nz) || !world.is_clipped_in(nx, nz) {
                                continue;
                            }
                            let nb_id = world.get_block_id(nx, y, nz);
                            let nb_raw = world.block_name(nb_id);
                            let nb_base = nb_raw.split('[').next().unwrap_or(nb_raw);
                            let nb_is_open = nb_id == 0
                                || matches!(
                                    nb_base,
                                    "minecraft:short_grass"
                                        | "minecraft:grass"
                                        | "minecraft:fern"
                                        | "minecraft:poppy"
                                        | "minecraft:dandelion"
                                        | "minecraft:cornflower"
                                        | "minecraft:oxeye_daisy"
                                );
                            if nb_is_open {
                                let bel_id = world.get_block_id(nx, y - 1, nz);
                                if bel_id != water_id && bel_id != seagrass_id {
                                    let bel_nm = world.block_name(bel_id);
                                    let seal_mat = if bel_id != 0
                                        && !bel_nm.contains("air")
                                        && !bel_nm.contains("_door")
                                        && !bel_nm.contains("glass")
                                        && !bel_nm.contains("_leaves")
                                        && !bel_nm.contains("grass")
                                    {
                                        bel_id
                                    } else {
                                        world.intern_block("minecraft:grass_block")
                                    };
                                    bank_seals.push((nx, y, nz, seal_mat));
                                }
                            }
                        }
                    } else if base.ends_with("_door") {
                        if raw.contains("half=lower") {
                            let below = world.get_block_id(x, y - 1, z);
                            let below_nm = world.block_name(below);
                            let above_nm = world.block_name(world.get_block_id(x, y + 1, z)).to_string();
                            if below == 0
                                || below_nm.contains("water")
                                || !above_nm.contains("_door")
                                || !above_nm.contains("half=upper")
                            {
                                to_clear.push((x, y, z));
                                if above_nm.contains("_door") {
                                    to_clear.push((x, y + 1, z));
                                }
                                continue;
                            }

                            let facing = extract_prop(&raw, "facing").unwrap_or_else(|| "north".to_string());
                            let (fdx, fdz) = match facing.as_str() {
                                "north" => (0, -1),
                                "south" => (0, 1),
                                "east" => (1, 0),
                                _ => (-1, 0),
                            };
                            // Trim any overhanging tree leaves right in front of (1..2 blocks) / behind doorways!
                            for sgn in [-1i32, 1i32, 2i32] {
                                for dy_l in 0..=2 {
                                    let lid = world.get_block_id(x + fdx * sgn, y + dy_l, z + fdz * sgn);
                                    if world.block_name(lid).contains("_leaves") {
                                        to_clear.push((x + fdx * sgn, y + dy_l, z + fdz * sgn));
                                    }
                                }
                            }
                            let lat_dirs = if facing == "north" || facing == "south" {
                                [(-1, 0), (1, 0)]
                            } else {
                                [(0, -1), (0, 1)]
                            };
                            // Pick solid wall replacement from block directly above upper door (y+2) if solid, else stone_bricks
                            let lintel_id = world.get_block_id(x, y + 2, z);
                            let lintel_nm = world.block_name(lintel_id);
                            let jamb_wall_id = if lintel_id != 0
                                && !lintel_nm.contains("glass")
                                && !lintel_nm.contains("_door")
                                && !lintel_nm.contains("air")
                            {
                                lintel_id
                            } else {
                                stone_bricks_id
                            };
                            for (ldx, ldz) in lat_dirs {
                                for jy in [y, y + 1] {
                                    let jid = world.get_block_id(x + ldx, jy, z + ldz);
                                    if world.block_name(jid).contains("glass") {
                                        jamb_fixes.push((x + ldx, jy, z + ldz, jamb_wall_id));
                                    }
                                }
                            }

                            // Normalize double-door hinges & split any accidental 3+ consecutive door runs with a solid mullion pillar
                            let (step_x, step_z) = if facing == "north" || facing == "south" {
                                (1, 0)
                            } else {
                                (0, 1)
                            };
                            let is_same_door = |dx_k: i32, dz_k: i32| -> bool {
                                let r = world.block_name(world.get_block_id(x + dx_k, y, z + dz_k));
                                r.starts_with(base)
                                    && r.contains("half=lower")
                                    && extract_prop(r, "facing").as_deref() == Some(facing.as_str())
                            };
                            if !is_same_door(-step_x, -step_z) && is_same_door(step_x, step_z) {
                                let mut run_len = 2i32;
                                while is_same_door(step_x * run_len, step_z * run_len) {
                                    run_len += 1;
                                }
                                let (h_first, h_second) = match facing.as_str() {
                                    "north" | "east" => ("left", "right"),
                                    _ => ("right", "left"),
                                };
                                let mut k = 0i32;
                                while k < run_len {
                                    if k % 3 == 2 {
                                        // Separate consecutive pairs with a solid wall mullion
                                        jamb_fixes.push((x + step_x * k, y, z + step_z * k, jamb_wall_id));
                                        jamb_fixes.push((x + step_x * k, y + 1, z + step_z * k, jamb_wall_id));
                                        k += 1;
                                    } else if k + 1 < run_len {
                                        door_hinge_updates.push((
                                            x + step_x * k,
                                            y,
                                            z + step_z * k,
                                            format!("{base}[facing={facing},half=lower,hinge={h_first}]"),
                                        ));
                                        door_hinge_updates.push((
                                            x + step_x * k,
                                            y + 1,
                                            z + step_z * k,
                                            format!("{base}[facing={facing},half=upper,hinge={h_first}]"),
                                        ));
                                        door_hinge_updates.push((
                                            x + step_x * (k + 1),
                                            y,
                                            z + step_z * (k + 1),
                                            format!("{base}[facing={facing},half=lower,hinge={h_second}]"),
                                        ));
                                        door_hinge_updates.push((
                                            x + step_x * (k + 1),
                                            y + 1,
                                            z + step_z * (k + 1),
                                            format!("{base}[facing={facing},half=upper,hinge={h_second}]"),
                                        ));
                                        k += 2;
                                    } else {
                                        k += 1;
                                    }
                                }
                            }
                        } else if raw.contains("half=upper") {
                            let below_nm = world.block_name(world.get_block_id(x, y - 1, z));
                            if !below_nm.contains("_door") || !below_nm.contains("half=lower") {
                                to_clear.push((x, y, z));
                            }
                        }
                    } else if (base == "minecraft:stone_brick_stairs"
                        || base == "minecraft:smooth_quartz_stairs"
                        || base == "minecraft:oak_stairs")
                        && !raw.contains("half=top")
                    {
                        // Confirm there is another room/flight or roof above (interior stair, not outdoor bench)
                        let mut has_upper_structure = false;
                        for udy in 3..=10 {
                            let uid = world.get_block_id(x, y + udy, z);
                            if uid != 0 && !world.block_name(uid).contains("_leaves") {
                                has_upper_structure = true;
                                break;
                            }
                        }
                        if has_upper_structure {
                            // 1. Protect 2-block headroom above stair against adjacent building:part window-sill/wall overlaps!
                            for dy_chk in 1..=2 {
                                let ab_id = world.get_block_id(x, y + dy_chk, z);
                                if ab_id != 0 {
                                    let ab_nm = world.block_name(ab_id);
                                    let ab_base = ab_nm.split('[').next().unwrap_or(ab_nm);
                                    if ab_base.ends_with("_slab")
                                        || ab_base.ends_with("_concrete")
                                        || ab_base.ends_with("_terracotta")
                                        || ab_base.ends_with("_bricks")
                                        || ab_base.ends_with("_tiles")
                                        || ab_base.ends_with("_log")
                                        || ab_base.ends_with("_wall")
                                        || ab_base.ends_with("_planks")
                                        || ab_base.ends_with("_leaves")
                                        || ab_base == "minecraft:bricks"
                                        || ab_base == "minecraft:stone_bricks"
                                        || ab_base == "minecraft:polished_andesite"
                                        || ab_base == "minecraft:polished_blackstone"
                                        || ab_base.contains("glass")
                                    {
                                        to_clear.push((x, y + dy_chk, z));
                                    }
                                }
                            }
                            // 2. If this is the top stair of a rising flight (stair behind at y-1, no stair ahead at y+1),
                            // guarantee the top landing cell 1 step forward wasn't bricked over by an overlapping building:part!
                            if let Some(sfacing) = extract_prop(&raw, "facing") {
                                let (sfx, sfz) = match sfacing.as_str() {
                                    "north" => (0, -1),
                                    "south" => (0, 1),
                                    "east" => (1, 0),
                                    _ => (-1, 0),
                                };
                                let prev_nm = world.block_name(world.get_block_id(x - sfx, y - 1, z - sfz));
                                let next_up_nm = world.block_name(world.get_block_id(x + sfx, y + 1, z + sfz));
                                if prev_nm.contains("_stairs") && !next_up_nm.contains("_stairs") {
                                    // Check that (x+sfx, z+sfz) is also inside a building (has structure above y+3..y+10)
                                    let fwd_inside = (3..=10).any(|udy| {
                                        let uid = world.get_block_id(x + sfx, y + udy, z + sfz);
                                        uid != 0 && !world.block_name(uid).contains("_leaves")
                                    });
                                    if fwd_inside {
                                        if world.get_block_id(x + sfx, y, z + sfz) == 0 {
                                            bank_seals.push((x + sfx, y, z + sfz, stone_bricks_id));
                                        }
                                        for ldy in 1..=2 {
                                            let lid = world.get_block_id(x + sfx, y + ldy, z + sfz);
                                            let lnm = world.block_name(lid);
                                            if lid != 0 && !lnm.ends_with("_door") && !lnm.contains("ladder") {
                                                to_clear.push((x + sfx, y + ldy, z + sfz));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if base == "minecraft:rail" {
                        let below = world.get_block_id(x, y - 1, z);
                        let below_nm = world.block_name(below);
                        if below == 0 || below_nm.contains("water") || below_nm.contains("air") {
                            to_clear.push((x, y, z));
                        }
                    } else if base == "minecraft:lantern" && raw.contains("hanging=true") {
                        if world.get_block_id(x, y + 1, z) == 0 {
                            to_clear.push((x, y, z));
                        }
                    } else if base == "minecraft:ladder" {
                        let (bx, bz) = if raw.contains("facing=north") {
                            (x, z + 1)
                        } else if raw.contains("facing=south") {
                            (x, z - 1)
                        } else if raw.contains("facing=east") {
                            (x - 1, z)
                        } else {
                            (x + 1, z)
                        };
                        let back_id = world.get_block_id(bx, y, bz);
                        let back_nm = world.block_name(back_id);
                        if back_id == 0
                            || back_nm.contains("water")
                            || back_nm.contains("_door")
                            || back_nm.contains("glass")
                        {
                            to_clear.push((x, y, z));
                        }
                    } else if base.ends_with("_wall_sign") {
                        let (bx, bz) = if raw.contains("facing=north") {
                            (x, z + 1)
                        } else if raw.contains("facing=south") {
                            (x, z - 1)
                        } else if raw.contains("facing=east") {
                            (x - 1, z)
                        } else {
                            (x + 1, z)
                        };
                        let back_id = world.get_block_id(bx, y, bz);
                        let back_nm = world.block_name(back_id);
                        if back_id == 0
                            || back_nm.contains("water")
                            || back_nm.contains("_door")
                            || back_nm.contains("_sign")
                        {
                            to_clear.push((x, y, z));
                        }
                    } else if matches!(
                        base,
                        "minecraft:short_grass"
                            | "minecraft:fern"
                            | "minecraft:poppy"
                            | "minecraft:dandelion"
                            | "minecraft:cornflower"
                            | "minecraft:oxeye_daisy"
                            | "minecraft:wheat"
                            | "minecraft:carrots"
                            | "minecraft:potatoes"
                            | "minecraft:beetroots"
                            | "minecraft:fire"
                            | "minecraft:campfire"
                            | "minecraft:lily_pad"
                    ) {
                        if world.get_block_id(x, y - 1, z) == 0 {
                            to_clear.push((x, y, z));
                        }
                    }
                }
            }
        }
    }
    for (x, y, z, mat) in bank_seals {
        world.set_block_id(x, y, z, mat);
        if y > world.get_surface_y(x, z) {
            world.set_surface_y(x, z, y);
        }
    }
    for (x, y, z, mat) in jamb_fixes {
        world.set_block_id(x, y, z, mat);
    }
    for (x, y, z, state) in door_hinge_updates {
        world.set_block(x, y, z, &state);
    }
    for (x, y, z) in to_clear {
        world.set_block_id(x, y, z, air_id);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        emit_error("Usage: geo-core <config.json>");
        std::process::exit(1);
    }
    if args[1] == "--version" {
        println!("geo-core 1.9.3");
        return;
    }
    let config_path = Path::new(&args[1]);
    if let Err(e) = run(config_path) {
        emit_error(&e);
        std::process::exit(1);
    }
}
