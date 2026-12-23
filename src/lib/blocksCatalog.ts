export type BlockCategory =
  | 'all'
  | 'terrain'
  | 'walls'
  | 'terracotta'
  | 'roofs'
  | 'wood'
  | 'glass_light'
  | 'nature'
  | 'decor';

export interface BlockEntry {
  id: string;
  label: string;
  category: Exclude<BlockCategory, 'all'>;
  color: string;
  fallback: string;
}

export const BLOCK_CATEGORIES: { id: BlockCategory; label: string }[] = [
  { id: 'all', label: 'Все' },
  { id: 'terrain', label: 'Рельеф и породы' },
  { id: 'walls', label: 'Стены и бетон' },
  { id: 'terracotta', label: 'Терракота' },
  { id: 'roofs', label: 'Крыши и медь' },
  { id: 'wood', label: 'Дерево' },
  { id: 'glass_light', label: 'Стекло и свет' },
  { id: 'nature', label: 'Природа и вода' },
  { id: 'decor', label: 'Дороги и декор' },
];

export const ALL_WORLD_BLOCKS: BlockEntry[] = [
  // Рельеф и породы
  { id: 'minecraft:grass_block', label: 'Блок травы', category: 'terrain', color: '#6d9943', fallback: 'dirt' },
  { id: 'minecraft:moss_block', label: 'Блок мха', category: 'terrain', color: '#596d2d', fallback: 'grass_block' },
  { id: 'minecraft:podzol', label: 'Подзол', category: 'terrain', color: '#704b29', fallback: 'grass_block' },
  { id: 'minecraft:coarse_dirt', label: 'Каменистая земля', category: 'terrain', color: '#77553b', fallback: 'grass_block' },
  { id: 'minecraft:dirt', label: 'Земля', category: 'terrain', color: '#866043', fallback: 'stone' },
  { id: 'minecraft:mud', label: 'Грязь', category: 'terrain', color: '#3c393d', fallback: 'dirt' },
  { id: 'minecraft:packed_mud', label: 'Плотная грязь', category: 'terrain', color: '#8e6a4f', fallback: 'stone' },
  { id: 'minecraft:sand', label: 'Песок', category: 'terrain', color: '#dbcfa3', fallback: 'gravel' },
  { id: 'minecraft:red_sand', label: 'Красный песок', category: 'terrain', color: '#be6621', fallback: 'sand' },
  { id: 'minecraft:gravel', label: 'Гравий', category: 'terrain', color: '#837f7e', fallback: 'stone' },
  { id: 'minecraft:clay', label: 'Глина', category: 'terrain', color: '#a0a6b3', fallback: 'gravel' },
  { id: 'minecraft:stone', label: 'Камень', category: 'terrain', color: '#7d7d7d', fallback: 'stone' },
  { id: 'minecraft:andesite', label: 'Андезит', category: 'terrain', color: '#888889', fallback: 'stone' },
  { id: 'minecraft:polished_andesite', label: 'Полированный андезит', category: 'terrain', color: '#848685', fallback: 'smooth_stone' },
  { id: 'minecraft:diorite', label: 'Диорит', category: 'terrain', color: '#bcbcbc', fallback: 'stone' },
  { id: 'minecraft:granite', label: 'Гранит', category: 'terrain', color: '#9a6d56', fallback: 'stone' },
  { id: 'minecraft:tuff', label: 'Туф', category: 'terrain', color: '#6c6d66', fallback: 'stone' },
  { id: 'minecraft:calcite', label: 'Кальцит', category: 'terrain', color: '#dfe0dc', fallback: 'white_concrete' },
  { id: 'minecraft:deepslate', label: 'Глубинный сланец', category: 'terrain', color: '#505054', fallback: 'stone' },
  { id: 'minecraft:snow_block', label: 'Блок снега', category: 'terrain', color: '#f4f7fa', fallback: 'grass_block' },
  { id: 'minecraft:farmland', label: 'Пашня', category: 'terrain', color: '#704e30', fallback: 'dirt' },
  { id: 'minecraft:bedrock', label: 'Бедрок', category: 'terrain', color: '#454545', fallback: 'deepslate' },

  // Стены и бетон
  { id: 'minecraft:white_concrete', label: 'Белый бетон', category: 'walls', color: '#cfd5d6', fallback: 'stone' },
  { id: 'minecraft:light_gray_concrete', label: 'Светло-серый бетон', category: 'walls', color: '#8d8d86', fallback: 'stone' },
  { id: 'minecraft:gray_concrete', label: 'Серый бетон', category: 'walls', color: '#36393d', fallback: 'stone' },
  { id: 'minecraft:black_concrete', label: 'Чёрный бетон', category: 'walls', color: '#14151a', fallback: 'gray_concrete' },
  { id: 'minecraft:blue_concrete', label: 'Синий бетон', category: 'walls', color: '#2c2e8f', fallback: 'white_concrete' },
  { id: 'minecraft:lime_concrete', label: 'Лаймовый бетон', category: 'walls', color: '#5ea918', fallback: 'white_concrete' },
  { id: 'minecraft:yellow_concrete', label: 'Жёлтый бетон', category: 'walls', color: '#dcb22e', fallback: 'white_concrete' },
  { id: 'minecraft:smooth_quartz', label: 'Гладкий кварц', category: 'walls', color: '#ebe5de', fallback: 'white_concrete' },
  { id: 'minecraft:quartz_block', label: 'Кварцевый блок', category: 'walls', color: '#ece6df', fallback: 'white_concrete' },
  { id: 'minecraft:bricks', label: 'Кирпичи', category: 'walls', color: '#966153', fallback: 'stone_bricks' },
  { id: 'minecraft:stone_bricks', label: 'Каменные кирпичи', category: 'walls', color: '#7a797a', fallback: 'stone' },
  { id: 'minecraft:chiseled_stone_bricks', label: 'Резной кам. кирпич', category: 'walls', color: '#777677', fallback: 'stone_bricks' },
  { id: 'minecraft:deepslate_bricks', label: 'Сланцевый кирпич', category: 'walls', color: '#464648', fallback: 'stone_bricks' },
  { id: 'minecraft:mud_bricks', label: 'Саманный кирпич', category: 'walls', color: '#89674f', fallback: 'stone_bricks' },
  { id: 'minecraft:cobblestone', label: 'Булыжник', category: 'walls', color: '#737373', fallback: 'stone' },
  { id: 'minecraft:sandstone', label: 'Песчаник', category: 'walls', color: '#d8cb9b', fallback: 'white_concrete' },
  { id: 'minecraft:cut_sandstone', label: 'Резной песчаник', category: 'walls', color: '#dad0a6', fallback: 'white_concrete' },
  { id: 'minecraft:smooth_sandstone', label: 'Гладкий песчаник', category: 'walls', color: '#e0d6aa', fallback: 'white_concrete' },
  { id: 'minecraft:polished_blackstone', label: 'Полированный чернит', category: 'walls', color: '#353038', fallback: 'gray_concrete' },
  { id: 'minecraft:smooth_stone', label: 'Гладкий камень', category: 'walls', color: '#a0a0a0', fallback: 'stone' },

  // Терракота
  { id: 'minecraft:terracotta', label: 'Терракота', category: 'terracotta', color: '#985e43', fallback: 'bricks' },
  { id: 'minecraft:white_terracotta', label: 'Белая терракота', category: 'terracotta', color: '#d1b2a1', fallback: 'light_gray_concrete' },
  { id: 'minecraft:yellow_terracotta', label: 'Жёлтая терракота', category: 'terracotta', color: '#ba8523', fallback: 'white_terracotta' },
  { id: 'minecraft:orange_terracotta', label: 'Оранжевая терракота', category: 'terracotta', color: '#a15325', fallback: 'white_terracotta' },
  { id: 'minecraft:red_terracotta', label: 'Красная терракота', category: 'terracotta', color: '#8f3d2e', fallback: 'bricks' },
  { id: 'minecraft:pink_terracotta', label: 'Розовая терракота', category: 'terracotta', color: '#a14e4e', fallback: 'white_terracotta' },
  { id: 'minecraft:brown_terracotta', label: 'Коричневая терракота', category: 'terracotta', color: '#4d3323', fallback: 'bricks' },
  { id: 'minecraft:green_terracotta', label: 'Зелёная терракота', category: 'terracotta', color: '#4c532a', fallback: 'white_terracotta' },
  { id: 'minecraft:cyan_terracotta', label: 'Бирюзовая терракота', category: 'terracotta', color: '#565b5b', fallback: 'gray_concrete' },
  { id: 'minecraft:blue_terracotta', label: 'Синяя терракота', category: 'terracotta', color: '#4a3b5b', fallback: 'white_terracotta' },
  { id: 'minecraft:light_blue_terracotta', label: 'Голубая терракота', category: 'terracotta', color: '#716c89', fallback: 'white_terracotta' },
  { id: 'minecraft:gray_terracotta', label: 'Серая терракота', category: 'terracotta', color: '#392a23', fallback: 'gray_concrete' },

  // Крыши и медь
  { id: 'minecraft:deepslate_tiles', label: 'Сланцевая плитка', category: 'roofs', color: '#363638', fallback: 'gray_concrete' },
  { id: 'minecraft:copper_block', label: 'Медный блок', category: 'roofs', color: '#c06b4f', fallback: 'deepslate_tiles' },
  { id: 'minecraft:weathered_copper', label: 'Состаренная медь', category: 'roofs', color: '#6c996e', fallback: 'deepslate_tiles' },
  { id: 'minecraft:oxidized_copper', label: 'Окисленная медь', category: 'roofs', color: '#52a284', fallback: 'deepslate_tiles' },

  // Дерево и доски
  { id: 'minecraft:oak_planks', label: 'Дубовые доски', category: 'wood', color: '#a2824e', fallback: 'stone' },
  { id: 'minecraft:spruce_planks', label: 'Еловые доски', category: 'wood', color: '#725430', fallback: 'oak_planks' },
  { id: 'minecraft:birch_planks', label: 'Берёзовые доски', category: 'wood', color: '#c0af79', fallback: 'oak_planks' },
  { id: 'minecraft:dark_oak_planks', label: 'Доски тёмного дуба', category: 'wood', color: '#422b14', fallback: 'oak_planks' },
  { id: 'minecraft:acacia_planks', label: 'Доски акации', category: 'wood', color: '#a85a32', fallback: 'oak_planks' },
  { id: 'minecraft:oak_log', label: 'Дубовое бревно', category: 'wood', color: '#6d5532', fallback: 'stone' },
  { id: 'minecraft:spruce_log', label: 'Еловое бревно', category: 'wood', color: '#3b2511', fallback: 'oak_log' },
  { id: 'minecraft:dark_oak_log', label: 'Бревно тёмного дуба', category: 'wood', color: '#3c2e1a', fallback: 'oak_log' },
  { id: 'minecraft:stripped_spruce_log', label: 'Обтёсанная ель', category: 'wood', color: '#735934', fallback: 'oak_log' },
  { id: 'minecraft:cherry_log', label: 'Бревно вишни', category: 'wood', color: '#39212c', fallback: 'oak_log' },

  // Стекло и свет
  { id: 'minecraft:glass', label: 'Обычное стекло', category: 'glass_light', color: '#a9d0df', fallback: 'stone' },
  { id: 'minecraft:light_gray_stained_glass', label: 'Светло-серое стекло', category: 'glass_light', color: '#999999', fallback: 'glass' },
  { id: 'minecraft:gray_stained_glass', label: 'Серое стекло', category: 'glass_light', color: '#4c4c4c', fallback: 'glass' },
  { id: 'minecraft:black_stained_glass', label: 'Чёрное стекло', category: 'glass_light', color: '#191919', fallback: 'glass' },
  { id: 'minecraft:white_stained_glass', label: 'Белое стекло', category: 'glass_light', color: '#e6eaed', fallback: 'glass' },
  { id: 'minecraft:cyan_stained_glass', label: 'Бирюзовое стекло', category: 'glass_light', color: '#4c7f99', fallback: 'glass' },
  { id: 'minecraft:light_blue_stained_glass', label: 'Голубое стекло', category: 'glass_light', color: '#6699d8', fallback: 'glass' },
  { id: 'minecraft:yellow_stained_glass', label: 'Жёлтое стекло', category: 'glass_light', color: '#e5e533', fallback: 'glass' },
  { id: 'minecraft:brown_stained_glass', label: 'Коричневое стекло', category: 'glass_light', color: '#664c33', fallback: 'glass' },
  { id: 'minecraft:sea_lantern', label: 'Морской фонарь', category: 'glass_light', color: '#accbcc', fallback: 'glowstone' },
  { id: 'minecraft:lantern', label: 'Фонарь', category: 'glass_light', color: '#e8a84a', fallback: 'air' },
  { id: 'minecraft:ochre_froglight', label: 'Охровая лягушкосвет', category: 'glass_light', color: '#f6e092', fallback: 'glowstone' },
  { id: 'minecraft:glowstone', label: 'Светокамень', category: 'glass_light', color: '#ab8350', fallback: 'air' },

  // Природа и вода
  { id: 'minecraft:water', label: 'Вода', category: 'nature', color: '#3468b2', fallback: 'air' },
  { id: 'minecraft:seagrass', label: 'Морская трава', category: 'nature', color: '#306c58', fallback: 'air' },
  { id: 'minecraft:lily_pad', label: 'Кувшинка', category: 'nature', color: '#26723a', fallback: 'air' },
  { id: 'minecraft:wheat', label: 'Пшеница', category: 'nature', color: '#c6b248', fallback: 'air' },
  { id: 'minecraft:oak_leaves', label: 'Листва дуба', category: 'nature', color: '#3a6c2a', fallback: 'air' },
  { id: 'minecraft:birch_leaves', label: 'Листва берёзы', category: 'nature', color: '#668a44', fallback: 'oak_leaves' },
  { id: 'minecraft:spruce_leaves', label: 'Хвоя ели', category: 'nature', color: '#304e34', fallback: 'oak_leaves' },
  { id: 'minecraft:dark_oak_leaves', label: 'Листва тёмного дуба', category: 'nature', color: '#2f5a21', fallback: 'oak_leaves' },
  { id: 'minecraft:cherry_leaves', label: 'Листва вишни', category: 'nature', color: '#e2a4c0', fallback: 'oak_leaves' },
  { id: 'minecraft:acacia_leaves', label: 'Листва акации', category: 'nature', color: '#5e7630', fallback: 'oak_leaves' },
  { id: 'minecraft:azalea_leaves', label: 'Листва азалии', category: 'nature', color: '#5a782f', fallback: 'oak_leaves' },
  { id: 'minecraft:short_grass', label: 'Трава', category: 'nature', color: '#608e3a', fallback: 'air' },
  { id: 'minecraft:fern', label: 'Папоротник', category: 'nature', color: '#4f7a2f', fallback: 'air' },
  { id: 'minecraft:poppy', label: 'Мак', category: 'nature', color: '#ba302e', fallback: 'air' },
  { id: 'minecraft:dandelion', label: 'Одуванчик', category: 'nature', color: '#e2ca36', fallback: 'air' },
  { id: 'minecraft:cornflower', label: 'Василёк', category: 'nature', color: '#4668ba', fallback: 'air' },
  { id: 'minecraft:oxeye_daisy', label: 'Ромашка', category: 'nature', color: '#e6e8ec', fallback: 'air' },

  // Дороги и декор
  { id: 'minecraft:rail', label: 'Рельсы', category: 'decor', color: '#7c7e82', fallback: 'air' },
  { id: 'minecraft:iron_bars', label: 'Железные прутья', category: 'decor', color: '#84868a', fallback: 'air' },
  { id: 'minecraft:oak_fence', label: 'Дубовый забор', category: 'decor', color: '#927446', fallback: 'air' },
  { id: 'minecraft:spruce_fence', label: 'Еловый забор', category: 'decor', color: '#725430', fallback: 'air' },
  { id: 'minecraft:dark_oak_fence', label: 'Забор тёмного дуба', category: 'decor', color: '#422b14', fallback: 'air' },
  { id: 'minecraft:stone_brick_wall', label: 'Ограда кам. кирпич', category: 'decor', color: '#7a797a', fallback: 'air' },
  { id: 'minecraft:polished_andesite_wall', label: 'Боллард (андезит)', category: 'decor', color: '#848685', fallback: 'air' },
  { id: 'minecraft:oak_stairs', label: 'Скамейки (ступеньки)', category: 'decor', color: '#a2824e', fallback: 'air' },
  { id: 'minecraft:cauldron', label: 'Урны (котёл)', category: 'decor', color: '#3b3c40', fallback: 'air' },
  { id: 'minecraft:lightning_rod', label: 'Шпиль (громоотвод)', category: 'decor', color: '#b86f50', fallback: 'air' },
  { id: 'minecraft:dark_oak_door', label: 'Дверь тёмного дуба', category: 'decor', color: '#422b14', fallback: 'air' },
  { id: 'minecraft:spruce_door', label: 'Еловая дверь', category: 'decor', color: '#725430', fallback: 'air' },
  { id: 'minecraft:iron_door', label: 'Железная дверь', category: 'decor', color: '#cfd2d4', fallback: 'air' },
  { id: 'minecraft:acacia_door', label: 'Дверь акации', category: 'decor', color: '#a85a32', fallback: 'air' },
  { id: 'minecraft:smooth_stone_slab', label: 'Плита гладкого камня', category: 'decor', color: '#9a9a9a', fallback: 'air' },
  { id: 'minecraft:smooth_sandstone_slab', label: 'Плита песчаника', category: 'decor', color: '#e0d6aa', fallback: 'air' },
  { id: 'minecraft:smooth_quartz_slab', label: 'Плита кварца', category: 'decor', color: '#ebe5de', fallback: 'air' },
  { id: 'minecraft:polished_andesite_slab', label: 'Плита андезита', category: 'decor', color: '#848685', fallback: 'air' },
  { id: 'minecraft:polished_blackstone_slab', label: 'Плита чернита', category: 'decor', color: '#353038', fallback: 'air' },
  { id: 'minecraft:deepslate_tile_slab', label: 'Плита сланц. плитки', category: 'decor', color: '#363638', fallback: 'air' },
  { id: 'minecraft:deepslate_brick_slab', label: 'Плита сланц. кирпича', category: 'decor', color: '#464648', fallback: 'air' },
  { id: 'minecraft:stone_brick_slab', label: 'Плита кам. кирпича', category: 'decor', color: '#7a797a', fallback: 'air' },
  { id: 'minecraft:spruce_slab', label: 'Еловая плита', category: 'decor', color: '#725430', fallback: 'air' },
  { id: 'minecraft:dark_oak_slab', label: 'Плита тёмного дуба', category: 'decor', color: '#422b14', fallback: 'air' },
  { id: 'minecraft:oak_slab', label: 'Дубовая плита', category: 'decor', color: '#a2824e', fallback: 'air' },
];
