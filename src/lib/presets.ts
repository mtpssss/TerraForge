import { BoundingBox, BuildingPresetId, GenerationConfig } from '../types';

export interface BuildingPresetMeta {
  id: BuildingPresetId;
  name: string;
  tag: string;
  description: string;
  parts: string[];
  swatches: [string, string, string, string, string]; // plinth, pilaster, wall, window, roof
}

export const BUILDING_PRESETS: BuildingPresetMeta[] = [
  {
    id: 'auto_osm',
    name: 'Адаптивный (по OSM)',
    tag: 'AUTO',
    description: 'Сам подбирает архитектурный набор под каждое здание: офисы — стекло, склады — лофт, дома — классика/сканди.',
    parts: ['Цоколь', 'Пилястры', 'Балконы', 'Карнизы', 'Смесь крыш'],
    swatches: ['#848685', '#7a797a', '#d1b2a1', '#9a9fa5', '#36383c'],
  },
  {
    id: 'modern_glass',
    name: 'Бизнес-центр / Небоскрёб',
    tag: 'MODERN',
    description: 'Тёмный гранит внизу, панорамное бирюзовое остекление, белые рёбра, светящийся карниз и шпиль с маяком.',
    parts: ['Чёрный цоколь', 'Стеклянные модули', 'Козырёк', 'LED-корона', 'Антенна'],
    swatches: ['#2b262d', '#404246', '#d6dadc', '#4d8a98', '#383b40'],
  },
  {
    id: 'stalin_classic',
    name: 'Классика / Сталинка',
    tag: 'CLASSIC',
    description: 'Тёплый фасад, рустованный цоколь, песчаные пилястры, пояски этажей, балконы, медная крыша и дымоходы.',
    parts: ['Руст', 'Пилястры', 'Пояски', 'Балконы', 'Медная крыша'],
    swatches: ['#848685', '#e0d6aa', '#d1b2a1', '#5a5f66', '#52a284'],
  },
  {
    id: 'brick_loft',
    name: 'Кирпичный лофт',
    tag: 'LOFT',
    description: 'Сланцевые колонны, тёплая кирпичная кладка, высокие тёмные окна, террасы на крыше и кирпичные трубы.',
    parts: ['Сланцевый цоколь', 'Кладка', 'Кованые балконы', 'Терраса', 'Трубы'],
    swatches: ['#464648', '#464648', '#966153', '#383a3f', '#363638'],
  },
  {
    id: 'nordic_panel',
    name: 'Скандинавский квартал',
    tag: 'NORDIC',
    description: 'Светлый кальцит, тёплые еловые пилястры и балконы, подоконники и строгие двускатные крыши.',
    parts: ['Каменная база', 'Еловые вставки', 'Подоконники', 'Балконы', 'Скаты'],
    swatches: ['#7a797a', '#725430', '#dfe0dc', '#a4aab0', '#363638'],
  },
  {
    id: 'medieval_timber',
    name: 'Фахверк / Средневековье',
    tag: 'TIMBER',
    description: 'Булыжный первый этаж, балки тёмного дуба по фасаду, светлая штукатурка, черепица, фонари и дымоход.',
    parts: ['Булыжная база', 'Балки', 'Козырёк', 'Фонари', 'Черепица'],
    swatches: ['#737373', '#422b14', '#d1b2a1', '#d8cf84', '#8f3d2e'],
  },
  {
    id: 'cyber_obsidian',
    name: 'Обсидиановый брутализм',
    tag: 'OBSIDIAN',
    description: 'Монолитный чернит, сланцевая плитка, белые световые рёбра, кварцевая кромка и башенный маяк.',
    parts: ['Монолит', 'Чёрные пилоны', 'Светящиеся полосы', 'Кварц', 'Маяк'],
    swatches: ['#1d1c22', '#14151a', '#36363a', '#e8edf2', '#18191e'],
  },
];

export const DEFAULT_CONFIG: GenerationConfig = {
  world_name: 'Moscow Center',
  output_dir: '',
  bbox: {
    south: 55.7495,
    west: 37.6115,
    north: 55.7565,
    east: 37.6245,
  },
  mc_version: '1.21.4',
  scale_meters_per_block: 1.5,
  offline_mode: false,
  seed: 2026042,

  elevation: {
    enabled: true,
    vertical_exaggeration: 1.25,
    base_height: 64,
    sea_level: 62,
    smoothing_passes: 1,
    deep_strata: true,
    carve_caves_hint: true,
    snow_line_meters: 2400,
    cliff_rock_slope: 0.75,
    max_height_y: 310,
  },

  buildings: {
    enabled: true,
    preset: 'auto_osm',
    height_multiplier: 1.0,
    default_levels: 4,
    meters_per_level: 3.4,
    use_osm_colors: true,
    use_osm_materials: true,
    roof_shapes: true,
    windows: true,
    window_spacing: 3,
    doors: true,
    interiors: true,
    interior_lighting: true,
    roof_details: true,
    foundations: true,
    awnings_balconies: true,
    modular_facades: true,
  },

  roads: {
    enabled: true,
    markings: true,
    crosswalks: true,
    sidewalks: true,
    curbs: true,
    streetlights: true,
    streetlight_spacing: 14,
    bridges: true,
    tunnels: true,
    railways: true,
    catenary_poles: true,
    highway_width_scale: 1.0,
    asphalt_weathering: true,
  },

  water: {
    enabled: true,
    river_depth: 4,
    lake_depth: 5,
    natural_banks: true,
    fountains: true,
    coastal_beaches: true,
    aquatic_detail: true,
  },

  vegetation: {
    enabled: true,
    osm_trees: true,
    forest_scatter: true,
    tree_density: 0.65,
    varied_species: true,
    custom_tree_shapes: true,
    hedges: true,
    grass_and_flowers: true,
    crop_farmland: true,
    biome_matching: true,
  },

  details: {
    enabled: true,
    benches: true,
    fences_walls: true,
    bollards: true,
    parking_lots: true,
    sports_pitches: true,
    monuments: true,
    power_poles: true,
    waste_baskets: true,
    traffic_signals: true,
  },

  sources: {
    use_terrarium_dem: true,
    use_overpass_osm: true,
    use_satellite_color: true,
    dem_zoom: 14,
    satellite_zoom: 17,
    satellite_blend: 0.85,
    cache_tiles: true,
    request_timeout_secs: 45,
  },

  export: {
    game_mode: 'creative',
    surrounding_world: 'flat',
    daylight_cycle: true,
    generate_preview_only: false,
    preview_resolution: 1024,
    write_icon: true,
    keep_raw_cache: true,
  },

  palette: {
    override_osm_materials: false,
    wall_block: 'auto',
    roof_block: 'auto',
    window_block: 'minecraft:light_gray_stained_glass',
    road_block: 'minecraft:gray_concrete',
    sidewalk_block: 'minecraft:smooth_stone',
    ground_block: 'auto',
    plinth_block: 'minecraft:polished_andesite',
    floor_block: 'minecraft:oak_planks',
    default_roof_style: 'auto',
  },
};

export interface LandmarkPreset {
  id: string;
  name: string;
  region: string;
  description: string;
  bbox: BoundingBox;
  scale: number;
  tag: string;
  overrides?: Partial<Pick<GenerationConfig, 'elevation' | 'buildings' | 'vegetation' | 'water'>>;
}

export const LANDMARK_PRESETS: LandmarkPreset[] = [
  {
    id: 'moscow-kremlin',
    name: 'Москва — Кремль и Красная площадь',
    region: 'Россия',
    description: 'Плотная историческая застройка, набережная Москвы-реки, сады и памятники.',
    bbox: { south: 55.7495, west: 37.6115, north: 55.7565, east: 37.6245 },
    scale: 1.5,
    tag: 'CITY',
  },
  {
    id: 'spb-hermitage',
    name: 'Санкт-Петербург — Дворцовая',
    region: 'Россия',
    description: 'Классические кварталы, широкие проспекты, мосты и Нева с набережными.',
    bbox: { south: 59.9365, west: 30.3085, north: 59.9445, east: 30.3245 },
    scale: 1.8,
    tag: 'HISTORIC',
  },
  {
    id: 'manhattan-midtown',
    name: 'Нью-Йорк — Манхэттен / Мидтаун',
    region: 'США',
    description: 'Небоскрёбы, сетка авеню, дорожная разметка, фонари и крыши с парапетами.',
    bbox: { south: 40.7465, west: -73.9915, north: 40.7560, east: -73.9785 },
    scale: 2.0,
    tag: 'SKYSCRAPER',
  },
  {
    id: 'paris-eiffel',
    name: 'Париж — Марсово поле',
    region: 'Франция',
    description: 'Османовские кварталы, Сена, регулярные парки, деревья и мосты.',
    bbox: { south: 48.8545, west: 2.2885, north: 48.8625, east: 2.3015 },
    scale: 1.5,
    tag: 'LANDMARK',
  },
  {
    id: 'tokyo-shibuya',
    name: 'Токио — Сибуя',
    region: 'Япония',
    description: 'Сверхплотная застройка, ж/д пути, перекрёстки и многоэтажные фасады.',
    bbox: { south: 35.6565, west: 139.6965, north: 35.6625, east: 139.7055 },
    scale: 1.5,
    tag: 'METRO',
  },
  {
    id: 'swiss-alps',
    name: 'Швейцарские Альпы — Церматт',
    region: 'Швейцария',
    description: 'Выразительный горный рельеф, скалистые склоны, снег на вершинах и хвойные леса.',
    bbox: { south: 46.0155, west: 7.7385, north: 46.0285, east: 7.7595 },
    scale: 2.5,
    tag: 'MOUNTAIN',
    overrides: {
      elevation: {
        ...DEFAULT_CONFIG.elevation,
        vertical_exaggeration: 1.8,
        snow_line_meters: 2100,
        cliff_rock_slope: 0.55,
      },
    },
  },
];

export function estimateAreaBlocks(bbox: BoundingBox, scaleMetersPerBlock: number) {
  const midLat = (bbox.south + bbox.north) * 0.5;
  const cosLat = Math.max(0.1, Math.cos((midLat * Math.PI) / 180));
  const metersW = Math.abs(bbox.east - bbox.west) * (Math.PI / 180) * 6378137 * cosLat;
  const metersH = Math.abs(bbox.north - bbox.south) * (Math.PI / 180) * 6378137;
  const s = Math.max(0.25, Math.min(25, scaleMetersPerBlock));
  const width = Math.max(32, Math.min(2048, Math.round(metersW / s)));
  const length = Math.max(32, Math.min(2048, Math.round(metersH / s)));
  const chunks = Math.ceil(width / 16) * Math.ceil(length / 16);
  return {
    metersW: Math.round(metersW),
    metersH: Math.round(metersH),
    width,
    length,
    chunks,
    areaKm2: (metersW * metersH) / 1_000_000,
  };
}
