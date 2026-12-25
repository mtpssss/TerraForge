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
        .user_agent("TerraForge-Obsidian/1.8.1 (Minecraft Real World Generator)")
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
    if !cfg.export.generate_preview_only {
        emit_progress("anvil", 95.0, "Encoding Minecraft Anvil (.mca) region files & level.dat...");
        total_chunks = anvil::export_anvil_world(&world, &cfg, &world_dir)?;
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
        elapsed_ms: start.elapsed().as_millis(),
        used_offline_fallback: used_fallback,
        warnings,
    };
    let line = serde_json::to_string(&done).map_err(|e| e.to_string())?;
    println!("{line}");
    let _ = io::stdout().flush();
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        emit_error("Usage: geo-core <config.json>");
        std::process::exit(1);
    }
    if args[1] == "--version" {
        println!("geo-core 1.0.0");
        return;
    }
    let config_path = Path::new(&args[1]);
    if let Err(e) = run(config_path) {
        emit_error(&e);
        std::process::exit(1);
    }
}
