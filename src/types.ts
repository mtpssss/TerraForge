export interface BoundingBox {
  south: number;
  west: number;
  north: number;
  east: number;
}

export type McVersion =
  | '1.18.2'
  | '1.19.2'
  | '1.19.4'
  | '1.20.1'
  | '1.20.4'
  | '1.20.6'
  | '1.21'
  | '1.21.1'
  | '1.21.3'
  | '1.21.4'
  | '1.21.5';

export type SelectionMode = 'rect' | 'circle' | 'polygon' | 'zone';

export type BuildingPresetId =
  | 'auto_osm'
  | 'ru_city_classic'
  | 'ru_city_panel'
  | 'ru_village'
  | 'eu_city_haussmann'
  | 'eu_village_alpine'
  | 'eu_mediterranean'
  | 'jp_city_modern'
  | 'jp_village'
  | 'us_city_downtown'
  | 'us_suburb'
  | 'me_desert_city'
  | 'modern_glass'
  | 'stalin_classic'
  | 'brick_loft'
  | 'nordic_panel'
  | 'medieval_timber'
  | 'cyber_obsidian';

export type BuildingColorScheme =
  | 'preset_multi'
  | 'warm_pastel'
  | 'cool_nordic'
  | 'vibrant_europe'
  | 'earth_natural'
  | 'monochrome'
  | 'random_all';

export interface BlockPaletteSettings {
  override_osm_materials: boolean;
  wall_block: string;
  roof_block: string;
  window_block: string;
  road_block: string;
  sidewalk_block: string;
  ground_block: string;
  plinth_block: string;
  floor_block: string;
  default_roof_style: 'auto' | 'gabled' | 'hipped' | 'flat' | 'dome';
  excluded_blocks: string[];
}

export interface GenerationConfig {
  world_name: string;
  output_dir: string;
  bbox: BoundingBox;
  clip_polygon?: [number, number][] | null;
  mc_version: McVersion;
  scale_meters_per_block: number;
  generation_mode: 'standard' | 'full';
  offline_mode: boolean;
  seed: number;

  elevation: {
    enabled: boolean;
    vertical_exaggeration: number;
    base_height: number;
    sea_level: number;
    smoothing_passes: number;
    deep_strata: boolean;
    carve_caves_hint: boolean;
    snow_line_meters: number;
    cliff_rock_slope: number;
    max_height_y: number;
  };

  buildings: {
    enabled: boolean;
    preset: BuildingPresetId;
    color_scheme: BuildingColorScheme;
    color_variation: boolean;
    height_multiplier: number;
    default_levels: number;
    meters_per_level: number;
    use_osm_colors: boolean;
    use_osm_materials: boolean;
    roof_shapes: boolean;
    windows: boolean;
    window_spacing: number;
    doors: boolean;
    interiors: boolean;
    interior_lighting: boolean;
    roof_details: boolean;
    foundations: boolean;
    awnings_balconies: boolean;
    modular_facades: boolean;
  };

  roads: {
    enabled: boolean;
    markings: boolean;
    crosswalks: boolean;
    sidewalks: boolean;
    curbs: boolean;
    streetlights: boolean;
    streetlight_spacing: number;
    bridges: boolean;
    tunnels: boolean;
    railways: boolean;
    catenary_poles: boolean;
    highway_width_scale: number;
    asphalt_weathering: boolean;
  };

  water: {
    enabled: boolean;
    river_depth: number;
    lake_depth: number;
    natural_banks: boolean;
    fountains: boolean;
    coastal_beaches: boolean;
    aquatic_detail: boolean;
  };

  vegetation: {
    enabled: boolean;
    osm_trees: boolean;
    forest_scatter: boolean;
    tree_density: number;
    varied_species: boolean;
    custom_tree_shapes: boolean;
    hedges: boolean;
    grass_and_flowers: boolean;
    crop_farmland: boolean;
    biome_matching: boolean;
  };

  details: {
    enabled: boolean;
    benches: boolean;
    fences_walls: boolean;
    bollards: boolean;
    parking_lots: boolean;
    sports_pitches: boolean;
    monuments: boolean;
    power_poles: boolean;
    waste_baskets: boolean;
    traffic_signals: boolean;
  };

  sources: {
    use_terrarium_dem: boolean;
    use_overpass_osm: boolean;
    use_satellite_color: boolean;
    dem_zoom: number;
    satellite_zoom: number;
    satellite_blend: number;
    cache_tiles: boolean;
    request_timeout_secs: number;
  };

  export: {
    game_mode: 'creative' | 'survival' | 'spectator';
    surrounding_world: 'flat' | 'void' | 'ocean' | 'normal' | 'desert' | 'snow';
    daylight_cycle: boolean;
    generate_preview_only: boolean;
    preview_resolution: number;
    write_icon: boolean;
    keep_raw_cache: boolean;
  };

  palette: BlockPaletteSettings;
  post_war: PostWarSettings;
}

export interface PostWarSettings {
  enabled: boolean;
  destruction: number;
  fires: boolean;
  craters: boolean;
  rubble: boolean;
}

export interface WorldLandmark {
  name: string;
  kind: string;
  x: number;
  y: number;
  z: number;
}

export interface GenerationResult {
  type: 'done';
  world_dir: string;
  preview_path: string;
  width: number;
  length: number;
  blocks: number;
  chunks: number;
  buildings: number;
  roads: number;
  railways: number;
  water_bodies: number;
  trees_nodes: number;
  signs_placed?: number;
  pois_loaded?: number;
  spawn?: [number, number, number];
  elevation_range?: [number, number];
  landmarks?: WorldLandmark[];
  world_name?: string;
  mc_version?: string;
  created_at?: number;
  elapsed_ms: number;
  used_offline_fallback: boolean;
  warnings: string[];
}

export interface EngineEvent {
  type: 'progress' | 'done' | 'error' | 'log';
  stage?: string;
  percent?: number;
  message?: string;
}

export type ThemeMode = 'system' | 'dark' | 'light';
export type NavTab = 'map' | 'settings' | 'blocks' | 'presets' | 'preview';
export type TileLayerId = 'osm' | '2gis' | 'google-hybrid' | 'google-road' | 'satellite' | 'dark' | 'topo';

export interface MapViewState {
  lat: number;
  lon: number;
  zoom: number;
}

export interface SavedLocation {
  id: string;
  name: string;
  note: string;
  tag: string;
  createdAt: number;
  bbox: BoundingBox;
  clipPolygon: [number, number][] | null;
  scale: number;
  preset: BuildingPresetId;
  colorScheme: BuildingColorScheme;
  mcVersion: McVersion;
}

export interface AppInfo {
  defaultOutputDir: string;
  rustBinaryPath: string;
  rustBinaryExists: boolean;
  platform: string;
  version: string;
}

export interface UpdaterEvent {
  status: 'idle' | 'checking' | 'available' | 'not-available' | 'downloading' | 'downloaded' | 'error';
  version?: string;
  percent?: number;
  message?: string;
}

declare global {
  interface Window {
    terraforge?: {
      minimize: () => void;
      maximize: () => void;
      close: () => void;
      getAppInfo: () => Promise<AppInfo>;
      pickFolder: (currentPath?: string) => Promise<string | null>;
      openPath: (targetPath: string) => Promise<boolean>;
      readImageDataUrl: (filePath: string) => Promise<string | null>;
      generateWorld: (config: GenerationConfig) => Promise<GenerationResult>;
      cancelGeneration: () => Promise<boolean>;
      onEngineEvent: (callback: (event: EngineEvent) => void) => () => void;
      checkForUpdates: () => Promise<{ ok: boolean; error?: string; dev?: boolean }>;
      downloadUpdate: () => Promise<{ ok: boolean; error?: string }>;
      installUpdate: () => void;
      onUpdaterEvent: (callback: (event: UpdaterEvent) => void) => () => void;
    };
  }
}
