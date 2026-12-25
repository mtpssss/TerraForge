import { BoundingBox, BuildingColorScheme, BuildingPresetId, GenerationConfig } from '../types';

export type BuildingPresetCategory = 'all' | 'city' | 'village' | 'special';

export interface BuildingPresetMeta {
  id: BuildingPresetId;
  name: string;
  region: string;
  category: Exclude<BuildingPresetCategory, 'all'>;
  tag: string;
  description: string;
  parts: string[];
  swatches: string[]; // multi-color preview strip (walls + roof + accent)
}

export const BUILDING_COLOR_SCHEMES: {
  id: BuildingColorScheme;
  label: string;
  sub: string;
  swatches: string[];
}[] = [
  {
    id: 'preset_multi',
    label: 'Родные цвета стиля',
    sub: 'Аутентичная палитра страны/стиля',
    swatches: ['#d1b2a1', '#ba8523', '#8f3d2e', '#52a284'],
  },
  {
    id: 'warm_pastel',
    label: 'Тёплая пастель',
    sub: 'Крем, охра, розовый, терракота',
    swatches: ['#e8dfd1', '#d8b468', '#c68a82', '#a86246'],
  },
  {
    id: 'cool_nordic',
    label: 'Холодный север',
    sub: 'Белый, графит, серо-голубой, сланец',
    swatches: ['#e4e7ea', '#8b99a8', '#566474', '#34383e'],
  },
  {
    id: 'vibrant_europe',
    label: 'Яркий квартал',
    sub: 'Жёлтый, бирюза, синий, красный, белый',
    swatches: ['#d9b44a', '#5aa5a0', '#4f6ea8', '#b84a3c'],
  },
  {
    id: 'earth_natural',
    label: 'Природные тона',
    sub: 'Дерево, камень, кирпич, беж, мох',
    swatches: ['#8c6a4a', '#7c7b78', '#966153', '#5c6e3b'],
  },
  {
    id: 'monochrome',
    label: 'Обсидиан / Монохром',
    sub: 'Чёрный, антрацит, серый, белый',
    swatches: ['#15161a', '#3a3d45', '#8c9099', '#e6e8ec'],
  },
  {
    id: 'random_all',
    label: 'Полный микс',
    sub: 'Разные оттенки для каждого дома',
    swatches: ['#d96b52', '#52a284', '#5c7db8', '#d9be62'],
  },
];

export const BUILDING_PRESETS: BuildingPresetMeta[] = [
  {
    id: 'auto_osm',
    name: 'Авто (по стране, городу и типу)',
    region: 'Весь мир',
    category: 'special',
    tag: 'AUTO',
    description: 'Сам определяет страну по координатам карты (РФ/Европа/Япония/США/Восток) и выбирает заготовку города или села для каждого дома.',
    parts: ['Авто-регион', 'Комнаты 3бл', 'Лестницы', 'Мебель', 'Двери к дороге'],
    swatches: ['#848685', '#d1b2a1', '#966153', '#5a5f66', '#36383c'],
  },
  // Россия / СНГ
  {
    id: 'ru_city_classic',
    name: 'Россия — Исторический центр',
    region: 'Россия',
    category: 'city',
    tag: 'RU · CITY',
    description: 'Сталинки и особняки: охра, пудровый, крем, кирпич, рустованный цоколь, балконы, медные и сланцевые крыши.',
    parts: ['Руст', 'Пилястры', 'Пояски', 'Балконы', 'Медная крыша'],
    swatches: ['#d1b2a1', '#ba8523', '#a14e4e', '#e0d6aa', '#52a284'],
  },
  {
    id: 'ru_city_panel',
    name: 'Россия — Панельный район',
    region: 'Россия',
    category: 'city',
    tag: 'RU · PANEL',
    description: 'Разноцветные многоэтажки: белый, бледно-зелёный, розовый, жёлтый, серый бетон с балконами и плоскими крышами.',
    parts: ['Бетонный цоколь', 'Сетки окон', 'Балконы', 'Парапет', 'Вентблоки'],
    swatches: ['#d6dadc', '#9da1a4', '#d1b2a1', '#9c9e78', '#3e4248'],
  },
  {
    id: 'ru_village',
    name: 'Россия — Деревня / Избы',
    region: 'Россия',
    category: 'village',
    tag: 'RU · VILLAGE',
    description: 'Деревянные срубы из ели/дуба/тёмного дуба, булыжный цоколь, резные наличники, двускатные крыши и печные трубы.',
    parts: ['Сруб', 'Наличники', 'Козырёк', 'Фонари', 'Печная труба'],
    swatches: ['#725430', '#a2824e', '#422b14', '#8f3d2e', '#737373'],
  },
  // Европа
  {
    id: 'eu_city_haussmann',
    name: 'Европа — Париж / Прага / Вена',
    region: 'Европа',
    category: 'city',
    tag: 'EU · CITY',
    description: 'Светлый камень, крем, пудровый, кованые балконы, высокие окна, сланцевые и терракотовые мансарды.',
    parts: ['Каменный цоколь', 'Франц. балконы', 'Карниз', 'Мансарда', 'Трубы'],
    swatches: ['#dfe0dc', '#d8cba4', '#d1b2a1', '#5a5f66', '#363638'],
  },
  {
    id: 'eu_village_alpine',
    name: 'Европа — Альпийская деревня',
    region: 'Европа',
    category: 'village',
    tag: 'EU · ALPINE',
    description: 'Шале с каменным низом, тёплым деревом и фахверком наверху, широкими двускатными крышами и дымоходами.',
    parts: ['Каменный низ', 'Балки', 'Балконы', 'Фонари', 'Скат крыши'],
    swatches: ['#7a797a', '#725430', '#dfe0dc', '#422b14', '#8f3d2e'],
  },
  {
    id: 'eu_mediterranean',
    name: 'Средиземноморье — Италия / Греция',
    region: 'Юг Европы',
    category: 'village',
    tag: 'MEDIT',
    description: 'Белоснежные, солнечно-жёлтые, терракотовые и охристые домики с красной черепицей и тёплым светом.',
    parts: ['Штукатурка', 'Подоконники', 'Балконы', 'Черепица', 'Тёплый свет'],
    swatches: ['#eceef0', '#c89b3c', '#a15325', '#a14e4e', '#8f3d2e'],
  },
  // Япония / Азия
  {
    id: 'jp_city_modern',
    name: 'Япония — Токио / Мегаполис',
    region: 'Япония',
    category: 'city',
    tag: 'JP · CITY',
    description: 'Светло-серые, белые, графитовые и бирюзовые башни, узкие балконы, LED-карнизы, террасы и антенны.',
    parts: ['Чёрный низ', 'Панорама', 'LED-корона', 'Терраса', 'Мачта'],
    swatches: ['#d6dadc', '#8e9296', '#383b40', '#4d8a98', '#202226'],
  },
  {
    id: 'jp_village',
    name: 'Япония — Село / Мачия',
    region: 'Япония',
    category: 'village',
    tag: 'JP · VILLAGE',
    description: 'Тёмное дерево, светлые панели, сланцевые покатые крыши, фонари и строгие деревянные балконы.',
    parts: ['Тёмный брус', 'Сёдзи-окна', 'Фонари', 'Козырёк', 'Сланцевая крыша'],
    swatches: ['#422b14', '#dfe0dc', '#5c4028', '#d8cf84', '#2d2d30'],
  },
  // США / Америка
  {
    id: 'us_city_downtown',
    name: 'США — Даунтаун / Небоскрёбы',
    region: 'США',
    category: 'city',
    tag: 'US · CITY',
    description: 'Стеклянные башни, арт-деко терракота, тёмный кирпич, светящиеся короны и шпили.',
    parts: ['Гранитный лобби', 'Пилоны', 'Стекло', 'Корона', 'Шпиль'],
    swatches: ['#383b40', '#966153', '#4d8a98', '#d6dadc', '#1f2024'],
  },
  {
    id: 'us_suburb',
    name: 'США — Пригород / Коттеджи',
    region: 'США',
    category: 'village',
    tag: 'US · SUBURB',
    description: 'Пастельный сайдинг (белый, голубой, бежевый, шалфей, жёлтый), крыльцо с козырьком, двускатные крыши и трубы.',
    parts: ['Сайдинг', 'Крыльцо', 'Подоконники', 'Дымоход', 'Двускатка'],
    swatches: ['#e8eaed', '#716c89', '#d8cba4', '#768f68', '#363638'],
  },
  // Восток
  {
    id: 'me_desert_city',
    name: 'Восток — Песчаник / Купола',
    region: 'Восток',
    category: 'city',
    tag: 'ME · DESERT',
    description: 'Гладкий песчаник, охра, терракота, белый кальцит, бирюзовые акценты, парапеты и купольные крыши.',
    parts: ['Песчаная база', 'Узоры', 'Купола', 'Парапет', 'Тёплый свет'],
    swatches: ['#d8cb9b', '#e0d6aa', '#985e43', '#52a284', '#ba8523'],
  },
  // Универсальные стили
  {
    id: 'brick_loft',
    name: 'Кирпичный лофт',
    region: 'Индустриальный',
    category: 'special',
    tag: 'LOFT',
    description: 'Сланцевые колонны, разнородная кирпичная кладка, высокие тёмные окна, террасы на крыше и трубы.',
    parts: ['Сланцевый цоколь', 'Кладка', 'Кованые балконы', 'Терраса', 'Трубы'],
    swatches: ['#464648', '#966153', '#985e43', '#383a3f', '#363638'],
  },
  {
    id: 'cyber_obsidian',
    name: 'Обсидиановый брутализм',
    region: 'Футуризм',
    category: 'special',
    tag: 'OBSIDIAN',
    description: 'Монолитный чернит, сланцевая плитка, белые световые рёбра, кварцевая кромка и башенный маяк.',
    parts: ['Монолит', 'Чёрные пилоны', 'LED-полосы', 'Кварц', 'Маяк'],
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
  generation_mode: 'full',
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
    color_scheme: 'preset_multi',
    color_variation: true,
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
    excluded_blocks: [],
  },

  post_war: {
    enabled: false,
    destruction: 0.65,
    fires: true,
    craters: true,
    rubble: true,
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
  const width = Math.max(32, Math.min(4096, Math.round(metersW / s)));
  const length = Math.max(32, Math.min(4096, Math.round(metersH / s)));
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
