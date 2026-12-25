use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    pub south: f64,
    pub west: f64,
    pub north: f64,
    pub east: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    pub world_name: String,
    pub output_dir: String,
    pub bbox: BoundingBox,
    #[serde(default)]
    pub clip_polygon: Option<Vec<[f64; 2]>>, // optional [[lat, lon], ...] exact cutout shape
    pub mc_version: String,        // "1.18.2" .. "1.21.5"
    pub scale_meters_per_block: f64, // e.g., 1.0 = 1:1 true scale, 2.0 = 1:2, 0.5 = 2x detail
    #[serde(default = "default_gen_mode")]
    pub generation_mode: String,   // "standard" (fast) | "full" (complete interiors, stairs, open-data floor estimation)
    pub offline_mode: bool,
    pub seed: u64,

    // Terrain & Elevation
    pub elevation: ElevationSettings,
    // Buildings & Architecture
    pub buildings: BuildingSettings,
    // Roads & Transport
    pub roads: RoadSettings,
    // Water & Hydrology
    pub water: WaterSettings,
    // Vegetation & Biomes
    pub vegetation: VegetationSettings,
    // Micro-details & Furniture
    pub details: DetailSettings,
    // Data Sources
    pub sources: SourceSettings,
    // World / Export
    pub export: ExportSettings,
    // Customizable block palette
    #[serde(default)]
    pub palette: BlockPaletteSettings,
    // Post-war destruction / ruins mode
    #[serde(default)]
    pub post_war: PostWarSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostWarSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_destruction")]
    pub destruction: f64, // 0.1 .. 1.0
    #[serde(default = "default_true")]
    pub fires: bool,
    #[serde(default = "default_true")]
    pub craters: bool,
    #[serde(default = "default_true")]
    pub rubble: bool,
}

fn default_destruction() -> f64 {
    0.65
}

impl Default for PostWarSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            destruction: default_destruction(),
            fires: true,
            craters: true,
            rubble: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockPaletteSettings {
    #[serde(default)]
    pub override_osm_materials: bool, // false = fallback when OSM lacks tags, true = force chosen blocks
    #[serde(default = "default_auto")]
    pub wall_block: String,
    #[serde(default = "default_auto")]
    pub roof_block: String,
    #[serde(default = "default_window_block")]
    pub window_block: String,
    #[serde(default = "default_road_block")]
    pub road_block: String,
    #[serde(default = "default_sidewalk_block")]
    pub sidewalk_block: String,
    #[serde(default = "default_auto")]
    pub ground_block: String,
    #[serde(default = "default_plinth_block")]
    pub plinth_block: String,
    #[serde(default = "default_floor_block")]
    pub floor_block: String,
    #[serde(default = "default_roof_style")]
    pub default_roof_style: String, // "auto", "gabled", "hipped", "flat", "dome"
    #[serde(default)]
    pub excluded_blocks: Vec<String>, // blocks excluded by user (smartly remapped to fallbacks)
}

fn default_gen_mode() -> String { "full".to_string() }
fn default_auto() -> String { "auto".to_string() }
fn default_window_block() -> String { "minecraft:light_gray_stained_glass".to_string() }
fn default_road_block() -> String { "minecraft:gray_concrete".to_string() }
fn default_sidewalk_block() -> String { "minecraft:smooth_stone".to_string() }
fn default_plinth_block() -> String { "minecraft:polished_andesite".to_string() }
fn default_floor_block() -> String { "minecraft:oak_planks".to_string() }
fn default_roof_style() -> String { "auto".to_string() }

impl Default for BlockPaletteSettings {
    fn default() -> Self {
        Self {
            override_osm_materials: false,
            wall_block: default_auto(),
            roof_block: default_auto(),
            window_block: default_window_block(),
            road_block: default_road_block(),
            sidewalk_block: default_sidewalk_block(),
            ground_block: default_auto(),
            plinth_block: default_plinth_block(),
            floor_block: default_floor_block(),
            default_roof_style: default_roof_style(),
            excluded_blocks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElevationSettings {
    pub enabled: bool,
    pub vertical_exaggeration: f64, // 0.5 .. 4.0
    pub base_height: i32,           // Y level for min elevation (e.g., 64)
    pub sea_level: i32,             // e.g., 62
    pub smoothing_passes: u32,      // 0 .. 5
    pub deep_strata: bool,          // bedrock -> deepslate -> tuff -> stone -> dirt
    pub carve_caves_hint: bool,     // ore veins / stone variation underground
    pub snow_line_meters: f64,      // automatic snow above altitude
    pub cliff_rock_slope: f64,      // slope threshold where grass becomes stone/andesite
    pub max_height_y: i32,          // clamp max Y (up to 319)
}

fn default_building_preset() -> String {
    "auto_osm".to_string()
}

fn default_true() -> bool {
    true
}

fn default_color_scheme() -> String {
    "preset_multi".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingSettings {
    pub enabled: bool,
    #[serde(default = "default_building_preset")]
    pub preset: String,
    #[serde(default = "default_color_scheme")]
    pub color_scheme: String, // "preset_multi", "warm_pastel", "cool_nordic", "vibrant_europe", "earth_natural", "monochrome", "random_all"
    #[serde(default = "default_true")]
    pub color_variation: bool, // vary wall & roof colors across buildings
    pub height_multiplier: f64,
    pub default_levels: u32,
    pub meters_per_level: f64,
    pub use_osm_colors: bool,
    pub use_osm_materials: bool,
    pub roof_shapes: bool,          // flat, gabled, hipped, pyramidal, dome
    pub windows: bool,
    pub window_spacing: u32,
    pub doors: bool,
    pub interiors: bool,            // floors + ceilings + lighting inside
    pub interior_lighting: bool,
    pub roof_details: bool,         // AC units, parapets, skylights, railings
    pub foundations: bool,          // extend walls down to terrain on slopes
    pub awnings_balconies: bool,    // balconies, canopies, lanterns, shutters
    #[serde(default = "default_true")]
    pub modular_facades: bool,      // assemble from pilasters, sills, belt courses, chimneys, crowns
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadSettings {
    pub enabled: bool,
    pub markings: bool,             // center dashed lines & solid edge lines
    pub crosswalks: bool,
    pub sidewalks: bool,
    pub curbs: bool,
    pub streetlights: bool,
    pub streetlight_spacing: u32,
    pub bridges: bool,
    pub tunnels: bool,
    pub railways: bool,
    pub catenary_poles: bool,
    pub highway_width_scale: f64,   // 0.7 .. 1.8
    pub asphalt_weathering: bool,   // mix gray_concrete / cyan_terracotta / blackstone
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterSettings {
    pub enabled: bool,
    pub river_depth: i32,
    pub lake_depth: i32,
    pub natural_banks: bool,        // sand/gravel/clay/mud banks
    pub fountains: bool,
    pub coastal_beaches: bool,
    pub aquatic_detail: bool,       // seagrass / kelp / lily pads
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VegetationSettings {
    pub enabled: bool,
    pub osm_trees: bool,
    pub forest_scatter: bool,
    pub tree_density: f64,          // 0.0 .. 1.0
    pub varied_species: bool,       // oak, birch, spruce, dark_oak, cherry, acacia, jungle
    pub custom_tree_shapes: bool,   // multi-size realistic canopies
    pub hedges: bool,
    pub grass_and_flowers: bool,
    pub crop_farmland: bool,        // wheat/carrots/potatoes/hay in farmland
    pub biome_matching: bool,       // set MC biome per column
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailSettings {
    pub enabled: bool,
    pub benches: bool,
    pub fences_walls: bool,
    pub bollards: bool,
    pub parking_lots: bool,         // painted parking stalls
    pub sports_pitches: bool,       // grass + white line markings
    pub monuments: bool,
    pub power_poles: bool,
    pub waste_baskets: bool,
    pub traffic_signals: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSettings {
    pub use_terrarium_dem: bool,
    pub use_overpass_osm: bool,
    pub use_satellite_color: bool,  // ESRI World Imagery RGB block matching
    pub dem_zoom: u32,              // 10 .. 15
    pub satellite_zoom: u32,        // 14 .. 18
    pub satellite_blend: f64,       // 0.0 .. 1.0
    pub cache_tiles: bool,
    pub request_timeout_secs: u64,
}

fn default_surrounding_world() -> String {
    "flat".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSettings {
    pub game_mode: String,          // "creative", "survival", "spectator"
    #[serde(default = "default_surrounding_world")]
    pub surrounding_world: String,  // "flat", "void", "ocean", "normal", "desert", "snow"
    pub daylight_cycle: bool,
    pub generate_preview_only: bool,
    pub preview_resolution: u32,
    pub write_icon: bool,
    pub keep_raw_cache: bool,
}

impl GenerationConfig {
    pub fn data_version(&self) -> i32 {
        match self.mc_version.as_str() {
            "1.18.2" => 2975,
            "1.19.2" => 3120,
            "1.19.4" => 3337,
            "1.20.1" => 3465,
            "1.20.4" => 3700,
            "1.20.6" => 3839,
            "1.21" => 3953,
            "1.21.1" => 3955,
            "1.21.3" => 4082,
            "1.21.4" => 4189,
            "1.21.5" => 4325,
            _ => 4189,
        }
    }
}
