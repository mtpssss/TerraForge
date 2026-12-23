/// Satellite RGB and OSM color/material matching to authentic Minecraft blocks.

pub struct BlockColorEntry {
    pub block: &'static str,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub const GROUND_PALETTE: &[BlockColorEntry] = &[
    BlockColorEntry { block: "minecraft:grass_block", r: 109, g: 153, b: 67 },
    BlockColorEntry { block: "minecraft:moss_block", r: 89, g: 109, b: 45 },
    BlockColorEntry { block: "minecraft:podzol", r: 112, g: 75, b: 41 },
    BlockColorEntry { block: "minecraft:coarse_dirt", r: 119, g: 85, b: 59 },
    BlockColorEntry { block: "minecraft:dirt", r: 134, g: 96, b: 67 },
    BlockColorEntry { block: "minecraft:mud", r: 60, g: 57, b: 61 },
    BlockColorEntry { block: "minecraft:sand", r: 219, g: 207, b: 163 },
    BlockColorEntry { block: "minecraft:red_sand", r: 190, g: 102, b: 33 },
    BlockColorEntry { block: "minecraft:gravel", r: 131, g: 127, b: 126 },
    BlockColorEntry { block: "minecraft:stone", r: 125, g: 125, b: 125 },
    BlockColorEntry { block: "minecraft:andesite", r: 136, g: 136, b: 137 },
    BlockColorEntry { block: "minecraft:cobblestone", r: 115, g: 115, b: 115 },
    BlockColorEntry { block: "minecraft:deepslate", r: 80, g: 80, b: 84 },
    BlockColorEntry { block: "minecraft:tuff", r: 108, g: 109, b: 102 },
    BlockColorEntry { block: "minecraft:calcite", r: 223, g: 224, b: 220 },
    BlockColorEntry { block: "minecraft:snow_block", r: 249, g: 254, b: 254 },
    BlockColorEntry { block: "minecraft:clay", r: 160, g: 166, b: 179 },
    BlockColorEntry { block: "minecraft:terracotta", r: 152, g: 94, b: 67 },
    BlockColorEntry { block: "minecraft:green_terracotta", r: 76, g: 83, b: 42 },
    BlockColorEntry { block: "minecraft:gray_terracotta", r: 57, g: 42, b: 35 },
    BlockColorEntry { block: "minecraft:light_gray_concrete", r: 125, g: 125, b: 115 },
    BlockColorEntry { block: "minecraft:gray_concrete", r: 54, g: 57, b: 61 },
    BlockColorEntry { block: "minecraft:white_concrete", r: 207, g: 213, b: 214 },
    BlockColorEntry { block: "minecraft:packed_mud", r: 142, g: 106, b: 79 },
];

pub const WALL_PALETTE: &[BlockColorEntry] = &[
    BlockColorEntry { block: "minecraft:white_concrete", r: 215, g: 218, b: 220 },
    BlockColorEntry { block: "minecraft:smooth_quartz", r: 235, g: 229, b: 222 },
    BlockColorEntry { block: "minecraft:light_gray_concrete", r: 148, g: 148, b: 142 },
    BlockColorEntry { block: "minecraft:gray_concrete", r: 62, g: 64, b: 68 },
    BlockColorEntry { block: "minecraft:black_concrete", r: 18, g: 19, b: 23 },
    BlockColorEntry { block: "minecraft:bricks", r: 150, g: 97, b: 83 },
    BlockColorEntry { block: "minecraft:terracotta", r: 152, g: 94, b: 67 },
    BlockColorEntry { block: "minecraft:white_terracotta", r: 209, g: 178, b: 161 },
    BlockColorEntry { block: "minecraft:yellow_terracotta", r: 186, g: 133, b: 35 },
    BlockColorEntry { block: "minecraft:orange_terracotta", r: 161, g: 83, b: 37 },
    BlockColorEntry { block: "minecraft:red_terracotta", r: 143, g: 61, b: 46 },
    BlockColorEntry { block: "minecraft:brown_terracotta", r: 77, g: 51, b: 35 },
    BlockColorEntry { block: "minecraft:blue_terracotta", r: 74, g: 59, b: 91 },
    BlockColorEntry { block: "minecraft:cyan_terracotta", r: 86, g: 91, b: 91 },
    BlockColorEntry { block: "minecraft:sandstone", r: 216, g: 203, b: 155 },
    BlockColorEntry { block: "minecraft:smooth_sandstone", r: 224, g: 214, b: 170 },
    BlockColorEntry { block: "minecraft:stone_bricks", r: 122, g: 121, b: 122 },
    BlockColorEntry { block: "minecraft:polished_andesite", r: 132, g: 134, b: 133 },
    BlockColorEntry { block: "minecraft:deepslate_bricks", r: 70, g: 70, b: 72 },
    BlockColorEntry { block: "minecraft:oak_planks", r: 162, g: 130, b: 78 },
    BlockColorEntry { block: "minecraft:spruce_planks", r: 114, g: 84, b: 48 },
    BlockColorEntry { block: "minecraft:dark_oak_planks", r: 66, g: 43, b: 20 },
    BlockColorEntry { block: "minecraft:mud_bricks", r: 137, g: 103, b: 79 },
    BlockColorEntry { block: "minecraft:blue_concrete", r: 44, g: 46, b: 143 },
    BlockColorEntry { block: "minecraft:light_blue_terracotta", r: 113, g: 108, b: 137 },
    BlockColorEntry { block: "minecraft:green_terracotta", r: 76, g: 83, b: 42 },
    BlockColorEntry { block: "minecraft:pink_terracotta", r: 161, g: 78, b: 78 },
    BlockColorEntry { block: "minecraft:calcite", r: 223, g: 224, b: 220 },
];

pub const ROOF_PALETTE: &[BlockColorEntry] = &[
    BlockColorEntry { block: "minecraft:gray_concrete", r: 54, g: 57, b: 61 },
    BlockColorEntry { block: "minecraft:light_gray_concrete", r: 125, g: 125, b: 115 },
    BlockColorEntry { block: "minecraft:deepslate_tiles", r: 54, g: 54, b: 56 },
    BlockColorEntry { block: "minecraft:polished_blackstone", r: 53, g: 48, b: 56 },
    BlockColorEntry { block: "minecraft:red_terracotta", r: 143, g: 61, b: 46 },
    BlockColorEntry { block: "minecraft:terracotta", r: 152, g: 94, b: 67 },
    BlockColorEntry { block: "minecraft:orange_terracotta", r: 161, g: 83, b: 37 },
    BlockColorEntry { block: "minecraft:oxidized_copper", r: 82, g: 162, b: 132 },
    BlockColorEntry { block: "minecraft:weathered_copper", r: 108, g: 153, b: 110 },
    BlockColorEntry { block: "minecraft:copper_block", r: 192, g: 107, b: 79 },
    BlockColorEntry { block: "minecraft:spruce_planks", r: 114, g: 84, b: 48 },
    BlockColorEntry { block: "minecraft:dark_oak_planks", r: 66, g: 43, b: 20 },
    BlockColorEntry { block: "minecraft:white_concrete", r: 207, g: 213, b: 214 },
    BlockColorEntry { block: "minecraft:stone_bricks", r: 122, g: 121, b: 122 },
    BlockColorEntry { block: "minecraft:blue_terracotta", r: 74, g: 59, b: 91 },
    BlockColorEntry { block: "minecraft:green_terracotta", r: 76, g: 83, b: 42 },
];

pub fn nearest_block(palette: &[BlockColorEntry], r: u8, g: u8, b: u8) -> &'static str {
    let mut best = palette[0].block;
    let mut best_dist = i64::MAX;
    for e in palette {
        let dr = r as i64 - e.r as i64;
        let dg = g as i64 - e.g as i64;
        let db = b as i64 - e.b as i64;
        // Weighted perceptual RGB distance
        let d = dr * dr * 3 + dg * dg * 4 + db * db * 2;
        if d < best_dist {
            best_dist = d;
            best = e.block;
        }
    }
    best
}

pub fn parse_color_name(s: &str) -> Option<(u8, u8, u8)> {
    let c = s.trim().to_lowercase();
    if let Some(hex) = c.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some((r, g, b));
        }
        if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some((r, g, b));
        }
    }
    match c.as_str() {
        "white" => Some((220, 222, 225)),
        "black" => Some((24, 24, 28)),
        "gray" | "grey" => Some((115, 115, 120)),
        "lightgray" | "lightgrey" | "silver" => Some((175, 175, 175)),
        "darkgray" | "darkgrey" => Some((64, 66, 70)),
        "red" => Some((165, 58, 48)),
        "maroon" | "darkred" => Some((115, 40, 36)),
        "orange" => Some((186, 102, 42)),
        "yellow" | "gold" => Some((204, 168, 72)),
        "beige" | "cream" | "ivory" | "tan" => Some((218, 204, 168)),
        "brown" => Some((112, 74, 48)),
        "green" => Some((76, 112, 62)),
        "olive" => Some((98, 106, 56)),
        "blue" => Some((60, 88, 148)),
        "navy" | "darkblue" => Some((46, 56, 98)),
        "lightblue" | "sky" | "cyan" => Some((118, 152, 168)),
        "teal" | "turquoise" => Some((78, 142, 122)),
        "pink" | "rose" => Some((186, 122, 122)),
        "purple" | "violet" => Some((112, 78, 122)),
        _ => None,
    }
}

pub fn wall_block_from_osm(material: Option<&str>, color: Option<&str>, seed: u64) -> &'static str {
    if let Some(m) = material {
        match m.to_lowercase().as_str() {
            "brick" | "bricks" => return "minecraft:bricks",
            "glass" => return "minecraft:light_blue_stained_glass",
            "stone" | "limestone" | "granite" => return "minecraft:stone_bricks",
            "sandstone" => return "minecraft:smooth_sandstone",
            "wood" | "timber" | "log" => return "minecraft:oak_planks",
            "concrete" | "cement" => {
                if let Some(rgb) = color.and_then(parse_color_name) {
                    return nearest_block(WALL_PALETTE, rgb.0, rgb.1, rgb.2);
                }
                return "minecraft:light_gray_concrete";
            }
            "plaster" | "stucco" | "render" => {
                if let Some(rgb) = color.and_then(parse_color_name) {
                    return nearest_block(WALL_PALETTE, rgb.0, rgb.1, rgb.2);
                }
                return "minecraft:white_terracotta";
            }
            "metal" | "steel" => return "minecraft:gray_concrete",
            _ => {}
        }
    }
    if let Some(rgb) = color.and_then(parse_color_name) {
        return nearest_block(WALL_PALETTE, rgb.0, rgb.1, rgb.2);
    }
    let defaults = [
        "minecraft:white_concrete",
        "minecraft:light_gray_concrete",
        "minecraft:white_terracotta",
        "minecraft:bricks",
        "minecraft:smooth_sandstone",
        "minecraft:stone_bricks",
        "minecraft:calcite",
        "minecraft:gray_concrete",
    ];
    defaults[(seed as usize) % defaults.len()]
}

pub fn roof_block_from_osm(material: Option<&str>, color: Option<&str>, seed: u64) -> &'static str {
    if let Some(m) = material {
        match m.to_lowercase().as_str() {
            "copper" => return "minecraft:oxidized_copper",
            "slate" => return "minecraft:deepslate_tiles",
            "tile" | "tiles" | "clay" | "terracotta" => {
                if let Some(rgb) = color.and_then(parse_color_name) {
                    return nearest_block(ROOF_PALETTE, rgb.0, rgb.1, rgb.2);
                }
                return "minecraft:red_terracotta";
            }
            "metal" | "tin" | "zinc" => return "minecraft:gray_concrete",
            "glass" => return "minecraft:light_blue_stained_glass",
            "gravel" | "tar_paper" | "bitumen" | "concrete" => return "minecraft:light_gray_concrete",
            "wood" | "shingle" => return "minecraft:spruce_planks",
            "grass" | "green" => return "minecraft:moss_block",
            _ => {}
        }
    }
    if let Some(rgb) = color.and_then(parse_color_name) {
        return nearest_block(ROOF_PALETTE, rgb.0, rgb.1, rgb.2);
    }
    let defaults = [
        "minecraft:deepslate_tiles",
        "minecraft:gray_concrete",
        "minecraft:red_terracotta",
        "minecraft:light_gray_concrete",
        "minecraft:stone_bricks",
    ];
    defaults[(seed as usize) % defaults.len()]
}

/// Preview RGB color for a Minecraft block ID (used by preview.png renderer)
pub fn block_preview_rgb(block: &str) -> [u8; 3] {
    let base = block.split('[').next().unwrap_or(block);
    match base {
        "minecraft:air" => [0, 0, 0],
        "minecraft:grass_block" => [109, 153, 67],
        "minecraft:moss_block" => [89, 109, 45],
        "minecraft:podzol" => [112, 75, 41],
        "minecraft:dirt" | "minecraft:coarse_dirt" => [134, 96, 67],
        "minecraft:farmland" => [112, 78, 48],
        "minecraft:wheat" | "minecraft:hay_block" => [198, 178, 72],
        "minecraft:mud" => [60, 57, 61],
        "minecraft:sand" | "minecraft:sandstone" | "minecraft:smooth_sandstone" => [219, 207, 163],
        "minecraft:red_sand" => [190, 102, 33],
        "minecraft:gravel" => [131, 127, 126],
        "minecraft:stone" | "minecraft:andesite" | "minecraft:cobblestone" | "minecraft:stone_bricks" => [128, 128, 130],
        "minecraft:polished_andesite" => [140, 142, 144],
        "minecraft:deepslate" | "minecraft:deepslate_bricks" | "minecraft:deepslate_tiles" => [68, 68, 72],
        "minecraft:polished_blackstone" => [48, 46, 52],
        "minecraft:tuff" => [108, 109, 102],
        "minecraft:snow_block" | "minecraft:snow" => [244, 247, 250],
        "minecraft:water" => [52, 104, 178],
        "minecraft:seagrass" | "minecraft:kelp" => [48, 108, 152],
        "minecraft:lily_pad" => [38, 114, 58],
        "minecraft:clay" => [160, 166, 179],
        "minecraft:white_concrete" | "minecraft:smooth_quartz" | "minecraft:calcite" => [220, 222, 224],
        "minecraft:light_gray_concrete" => [150, 152, 150],
        "minecraft:gray_concrete" => [62, 65, 70],
        "minecraft:black_concrete" => [24, 25, 30],
        "minecraft:yellow_concrete" => [220, 178, 46],
        "minecraft:cyan_terracotta" => [86, 91, 91],
        "minecraft:bricks" => [150, 97, 83],
        "minecraft:terracotta" => [152, 94, 67],
        "minecraft:white_terracotta" => [209, 178, 161],
        "minecraft:red_terracotta" => [143, 61, 46],
        "minecraft:orange_terracotta" => [161, 83, 37],
        "minecraft:yellow_terracotta" => [186, 133, 35],
        "minecraft:brown_terracotta" => [77, 51, 35],
        "minecraft:blue_terracotta" | "minecraft:blue_concrete" => [68, 82, 138],
        "minecraft:light_blue_terracotta" => [113, 108, 137],
        "minecraft:green_terracotta" => [76, 83, 42],
        "minecraft:gray_terracotta" => [57, 42, 35],
        "minecraft:pink_terracotta" => [161, 78, 78],
        "minecraft:oxidized_copper" => [82, 162, 132],
        "minecraft:weathered_copper" => [108, 153, 110],
        "minecraft:copper_block" => [192, 107, 79],
        "minecraft:oak_leaves" | "minecraft:dark_oak_leaves" | "minecraft:azalea_leaves" => [58, 108, 42],
        "minecraft:birch_leaves" => [102, 138, 68],
        "minecraft:spruce_leaves" => [48, 78, 52],
        "minecraft:cherry_leaves" => [226, 164, 192],
        "minecraft:jungle_leaves" => [52, 128, 38],
        "minecraft:acacia_leaves" => [94, 118, 48],
        "minecraft:oak_log" | "minecraft:spruce_log" | "minecraft:dark_oak_log" => [96, 72, 46],
        "minecraft:oak_planks" => [162, 130, 78],
        "minecraft:spruce_planks" => [114, 84, 48],
        "minecraft:dark_oak_planks" => [66, 43, 20],
        "minecraft:glass" | "minecraft:glass_pane" | "minecraft:light_blue_stained_glass" => [146, 186, 212],
        "minecraft:glowstone" | "minecraft:lantern" | "minecraft:sea_lantern" | "minecraft:ochre_froglight" => [246, 224, 146],
        "minecraft:iron_bars" | "minecraft:anvil" | "minecraft:rail" => [124, 126, 130],
        "minecraft:oak_fence" | "minecraft:oak_slab" | "minecraft:oak_stairs" => [146, 116, 70],
        "minecraft:stone_brick_wall" | "minecraft:smooth_stone_slab" => [148, 148, 150],
        "minecraft:poppy" | "minecraft:rose_bush" => [186, 48, 46],
        "minecraft:dandelion" => [226, 202, 54],
        "minecraft:short_grass" | "minecraft:tall_grass" | "minecraft:fern" => [96, 142, 58],
        _ => [130, 130, 135],
    }
}
