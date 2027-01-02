use crate::builders::{hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::palette::{roof_block_from_osm, wall_block_from_osm};
use crate::sources::osm::{OsmBuilding, OsmData};
use crate::world::VoxelWorld;

/// Modular architectural kit — defines every structural & decorative part
/// out of which buildings (small houses, apartments, skyscrapers, landmarks) are assembled.
#[derive(Clone, Copy)]
struct ArchitecturalKit {
    plinth: &'static str,
    pilaster: &'static str,
    wall: &'static str,
    wall_palette: &'static [&'static str], // Multiple harmonious wall shades per preset
    wall_accent: &'static str,
    belt_course: &'static str,
    cornice: &'static str,
    window: &'static str,
    window_tall: &'static str,
    roof: &'static str,
    roof_palette: &'static [&'static str], // Multiple harmonious roof shades per preset
    roof_trim: &'static str,
    balcony_slab: &'static str,
    balcony_rail: &'static str,
    awning: &'static str,
    sill_slab: &'static str,
    floor: &'static str,
    light: &'static str,
    door_wood: &'static str,
    #[allow(dead_code)]
    chimney: &'static str,
    has_balconies: bool,
    has_sills: bool,
    curtain_wall: bool,
    timber_frame: bool,
    default_roof: &'static str,
    accent_glow: bool,
}

fn color_scheme_palettes(scheme: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    match scheme {
        "warm_pastel" => Some((
            &[
                "minecraft:white_terracotta",
                "minecraft:smooth_sandstone",
                "minecraft:yellow_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:orange_terracotta",
            ],
            &[
                "minecraft:red_terracotta",
                "minecraft:terracotta",
                "minecraft:brown_terracotta",
                "minecraft:spruce_planks",
            ],
        )),
        "cool_nordic" => Some((
            &[
                "minecraft:calcite",
                "minecraft:white_concrete",
                "minecraft:light_gray_concrete",
                "minecraft:light_blue_terracotta",
                "minecraft:polished_andesite",
            ],
            &[
                "minecraft:deepslate_tiles",
                "minecraft:gray_concrete",
                "minecraft:blue_terracotta",
                "minecraft:stone_bricks",
            ],
        )),
        "vibrant_europe" => Some((
            &[
                "minecraft:yellow_terracotta",
                "minecraft:light_blue_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:white_concrete",
                "minecraft:green_terracotta",
                "minecraft:orange_terracotta",
            ],
            &[
                "minecraft:red_terracotta",
                "minecraft:oxidized_copper",
                "minecraft:blue_terracotta",
                "minecraft:deepslate_tiles",
            ],
        )),
        "earth_natural" => Some((
            &[
                "minecraft:oak_planks",
                "minecraft:spruce_planks",
                "minecraft:bricks",
                "minecraft:sandstone",
                "minecraft:mud_bricks",
                "minecraft:stone_bricks",
            ],
            &[
                "minecraft:dark_oak_planks",
                "minecraft:spruce_planks",
                "minecraft:terracotta",
                "minecraft:moss_block",
            ],
        )),
        "monochrome" => Some((
            &[
                "minecraft:white_concrete",
                "minecraft:light_gray_concrete",
                "minecraft:gray_concrete",
                "minecraft:deepslate_tiles",
                "minecraft:black_concrete",
            ],
            &[
                "minecraft:black_concrete",
                "minecraft:polished_blackstone",
                "minecraft:gray_concrete",
                "minecraft:light_gray_concrete",
            ],
        )),
        "random_all" => Some((
            &[
                "minecraft:white_concrete",
                "minecraft:white_terracotta",
                "minecraft:yellow_terracotta",
                "minecraft:orange_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:light_blue_terracotta",
                "minecraft:green_terracotta",
                "minecraft:bricks",
                "minecraft:smooth_sandstone",
                "minecraft:calcite",
                "minecraft:light_gray_concrete",
                "minecraft:terracotta",
            ],
            &[
                "minecraft:red_terracotta",
                "minecraft:deepslate_tiles",
                "minecraft:oxidized_copper",
                "minecraft:dark_oak_planks",
                "minecraft:spruce_planks",
                "minecraft:gray_concrete",
                "minecraft:blue_terracotta",
            ],
        )),
        _ => None,
    }
}

fn select_kit(
    preset: &str,
    b: &OsmBuilding,
    area_m2: f64,
    height_m: f64,
    mid_lat: f64,
    mid_lon: f64,
) -> ArchitecturalKit {
    let resolved = if preset == "auto_osm" || preset.is_empty() {
        let key = b.building_type.as_str();
        let mat = b.material.as_deref().unwrap_or("");
        let is_rural = matches!(
            key,
            "house" | "detached" | "semidetached_house" | "cabin" | "hut" | "bungalow" | "villa" | "farm" | "barn"
        ) || (key == "yes" && area_m2 < 145.0 && height_m < 9.5);
        let is_tall = height_m >= 24.0 || (area_m2 > 600.0 && matches!(key, "office" | "hotel" | "commercial"));

        // Determine regional architectural zone automatically from real-world coordinates!
        let region = if mid_lon >= 122.0 && mid_lon <= 148.0 && mid_lat >= 24.0 && mid_lat <= 46.0 {
            "jp"
        } else if mid_lon >= 28.0 && mid_lon <= 62.0 && mid_lat >= 12.0 && mid_lat <= 38.0 {
            "me"
        } else if mid_lon >= -170.0 && mid_lon <= -50.0 && mid_lat >= 18.0 && mid_lat <= 72.0 {
            "us"
        } else if mid_lon >= -10.0 && mid_lon <= 27.0 && mid_lat >= 34.0 && mid_lat <= 45.0 {
            "med"
        } else if mid_lon >= -12.0 && mid_lon <= 27.0 && mid_lat >= 45.0 && mid_lat <= 70.0 {
            "eu"
        } else if mid_lon >= 27.0 && mid_lon <= 175.0 && mid_lat >= 42.0 && mid_lat <= 72.0 {
            "ru"
        } else {
            "eu"
        };

        if mat == "glass" || is_tall {
            match region {
                "jp" => "jp_city_modern",
                "us" => "us_city_downtown",
                _ => "modern_glass",
            }
        } else if mat == "brick" || matches!(key, "industrial" | "warehouse" | "factory" | "hangar") {
            "brick_loft"
        } else if matches!(key, "church" | "cathedral" | "chapel" | "mosque") {
            if region == "me" || key == "mosque" {
                "me_desert_city"
            } else {
                "ru_city_classic"
            }
        } else if matches!(key, "civic" | "public" | "townhall" | "university" | "hospital") {
            match region {
                "ru" => "ru_city_classic",
                "me" => "me_desert_city",
                _ => "eu_city_haussmann",
            }
        } else if is_rural {
            match region {
                "ru" => "ru_village",
                "jp" => "jp_village",
                "us" => "us_suburb",
                "med" => "eu_mediterranean",
                "me" => "me_desert_city",
                _ => "eu_village_alpine",
            }
        } else {
            match region {
                "ru" => if area_m2 > 420.0 || height_m >= 16.0 { "ru_city_panel" } else { "ru_city_classic" },
                "jp" => "jp_city_modern",
                "us" => if area_m2 > 320.0 { "us_city_downtown" } else { "brick_loft" },
                "med" => "eu_mediterranean",
                "me" => "me_desert_city",
                _ => if b.id % 3 == 0 { "nordic_panel" } else { "eu_city_haussmann" },
            }
        }
    } else {
        preset
    };

    match resolved {
        "ru_city_classic" | "stalin_classic" => ArchitecturalKit {
            plinth: "minecraft:polished_andesite",
            pilaster: "minecraft:smooth_sandstone",
            wall: "minecraft:white_terracotta",
            wall_palette: &[
                "minecraft:white_terracotta",
                "minecraft:yellow_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:smooth_sandstone",
                "minecraft:orange_terracotta",
                "minecraft:calcite",
            ],
            wall_accent: "minecraft:calcite",
            belt_course: "minecraft:smooth_stone",
            cornice: "minecraft:chiseled_stone_bricks",
            window: "minecraft:gray_stained_glass",
            window_tall: "minecraft:light_gray_stained_glass",
            roof: "minecraft:oxidized_copper",
            roof_palette: &[
                "minecraft:oxidized_copper",
                "minecraft:weathered_copper",
                "minecraft:deepslate_tiles",
                "minecraft:red_terracotta",
            ],
            roof_trim: "minecraft:deepslate_tile_slab",
            balcony_slab: "minecraft:smooth_stone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:polished_andesite_slab",
            sill_slab: "minecraft:smooth_sandstone_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:ochre_froglight",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:stone_bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "hipped",
            accent_glow: false,
        },
        "ru_city_panel" => ArchitecturalKit {
            plinth: "minecraft:stone_bricks",
            pilaster: "minecraft:light_gray_concrete",
            wall: "minecraft:light_gray_concrete",
            wall_palette: &[
                "minecraft:light_gray_concrete",
                "minecraft:white_concrete",
                "minecraft:white_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:yellow_terracotta",
                "minecraft:green_terracotta",
                "minecraft:light_blue_terracotta",
            ],
            wall_accent: "minecraft:gray_concrete",
            belt_course: "minecraft:light_gray_concrete",
            cornice: "minecraft:polished_andesite",
            window: "minecraft:light_gray_stained_glass",
            window_tall: "minecraft:gray_stained_glass",
            roof: "minecraft:gray_concrete",
            roof_palette: &[
                "minecraft:gray_concrete",
                "minecraft:light_gray_concrete",
                "minecraft:deepslate_tiles",
            ],
            roof_trim: "minecraft:smooth_stone_slab",
            balcony_slab: "minecraft:smooth_stone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:smooth_stone_slab",
            sill_slab: "minecraft:smooth_stone_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:sea_lantern",
            door_wood: "minecraft:oak_door",
            chimney: "minecraft:stone_bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "flat",
            accent_glow: false,
        },
        "ru_village" => ArchitecturalKit {
            plinth: "minecraft:stone_bricks",
            pilaster: "minecraft:spruce_log",
            wall: "minecraft:oak_planks",
            wall_palette: &[
                "minecraft:oak_planks",
                "minecraft:spruce_planks",
                "minecraft:birch_planks",
                "minecraft:white_terracotta",
                "minecraft:calcite",
            ],
            wall_accent: "minecraft:spruce_planks",
            belt_course: "minecraft:oak_planks",
            cornice: "minecraft:dark_oak_planks",
            window: "minecraft:light_gray_stained_glass",
            window_tall: "minecraft:white_stained_glass",
            roof: "minecraft:red_terracotta",
            roof_palette: &[
                "minecraft:red_terracotta",
                "minecraft:dark_oak_planks",
                "minecraft:spruce_planks",
                "minecraft:deepslate_tiles",
                "minecraft:oxidized_copper",
            ],
            roof_trim: "minecraft:dark_oak_slab",
            balcony_slab: "minecraft:spruce_slab",
            balcony_rail: "minecraft:spruce_fence",
            awning: "minecraft:dark_oak_slab",
            sill_slab: "minecraft:spruce_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:spruce_door",
            chimney: "minecraft:bricks",
            has_balconies: false,
            has_sills: false,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "gabled",
            accent_glow: false,
        },
        "eu_city_haussmann" => ArchitecturalKit {
            plinth: "minecraft:polished_andesite",
            pilaster: "minecraft:calcite",
            wall: "minecraft:smooth_sandstone",
            wall_palette: &[
                "minecraft:smooth_sandstone",
                "minecraft:calcite",
                "minecraft:white_terracotta",
                "minecraft:sandstone",
                "minecraft:light_gray_concrete",
            ],
            wall_accent: "minecraft:white_concrete",
            belt_course: "minecraft:smooth_quartz",
            cornice: "minecraft:smooth_quartz",
            window: "minecraft:gray_stained_glass",
            window_tall: "minecraft:light_gray_stained_glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:red_terracotta",
                "minecraft:oxidized_copper",
                "minecraft:blue_terracotta",
            ],
            roof_trim: "minecraft:deepslate_tile_slab",
            balcony_slab: "minecraft:smooth_stone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:smooth_stone_slab",
            sill_slab: "minecraft:smooth_quartz_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:ochre_froglight",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:stone_bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "hipped",
            accent_glow: false,
        },
        "eu_village_alpine" | "medieval_timber" => ArchitecturalKit {
            plinth: "minecraft:cobblestone",
            pilaster: "minecraft:dark_oak_log",
            wall: "minecraft:white_terracotta",
            wall_palette: &[
                "minecraft:white_terracotta",
                "minecraft:calcite",
                "minecraft:spruce_planks",
                "minecraft:smooth_sandstone",
                "minecraft:oak_planks",
            ],
            wall_accent: "minecraft:spruce_planks",
            belt_course: "minecraft:dark_oak_planks",
            cornice: "minecraft:dark_oak_planks",
            window: "minecraft:glass",
            window_tall: "minecraft:yellow_stained_glass",
            roof: "minecraft:red_terracotta",
            roof_palette: &[
                "minecraft:red_terracotta",
                "minecraft:dark_oak_planks",
                "minecraft:spruce_planks",
                "minecraft:deepslate_tiles",
            ],
            roof_trim: "minecraft:dark_oak_slab",
            balcony_slab: "minecraft:dark_oak_slab",
            balcony_rail: "minecraft:dark_oak_fence",
            awning: "minecraft:dark_oak_slab",
            sill_slab: "minecraft:spruce_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:cobblestone",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: true,
            default_roof: "gabled",
            accent_glow: false,
        },
        "eu_mediterranean" => ArchitecturalKit {
            plinth: "minecraft:sandstone",
            pilaster: "minecraft:calcite",
            wall: "minecraft:calcite",
            wall_palette: &[
                "minecraft:calcite",
                "minecraft:white_concrete",
                "minecraft:yellow_terracotta",
                "minecraft:orange_terracotta",
                "minecraft:pink_terracotta",
                "minecraft:smooth_sandstone",
            ],
            wall_accent: "minecraft:light_blue_terracotta",
            belt_course: "minecraft:smooth_sandstone",
            cornice: "minecraft:white_concrete",
            window: "minecraft:light_blue_stained_glass",
            window_tall: "minecraft:cyan_stained_glass",
            roof: "minecraft:red_terracotta",
            roof_palette: &[
                "minecraft:red_terracotta",
                "minecraft:terracotta",
                "minecraft:orange_terracotta",
                "minecraft:blue_concrete",
            ],
            roof_trim: "minecraft:smooth_sandstone_slab",
            balcony_slab: "minecraft:smooth_sandstone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:orange_terracotta",
            sill_slab: "minecraft:smooth_sandstone_slab",
            floor: "minecraft:terracotta",
            light: "minecraft:lantern",
            door_wood: "minecraft:acacia_door",
            chimney: "minecraft:smooth_sandstone",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "hipped",
            accent_glow: false,
        },
        "jp_city_modern" => ArchitecturalKit {
            plinth: "minecraft:polished_blackstone",
            pilaster: "minecraft:gray_concrete",
            wall: "minecraft:white_concrete",
            wall_palette: &[
                "minecraft:white_concrete",
                "minecraft:light_gray_concrete",
                "minecraft:gray_concrete",
                "minecraft:calcite",
                "minecraft:cyan_terracotta",
            ],
            wall_accent: "minecraft:polished_andesite",
            belt_course: "minecraft:gray_concrete",
            cornice: "minecraft:smooth_quartz",
            window: "minecraft:cyan_stained_glass",
            window_tall: "minecraft:light_blue_stained_glass",
            roof: "minecraft:gray_concrete",
            roof_palette: &[
                "minecraft:gray_concrete",
                "minecraft:deepslate_tiles",
                "minecraft:light_gray_concrete",
            ],
            roof_trim: "minecraft:smooth_stone_slab",
            balcony_slab: "minecraft:smooth_stone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:smooth_stone_slab",
            sill_slab: "minecraft:smooth_stone_slab",
            floor: "minecraft:birch_planks",
            light: "minecraft:sea_lantern",
            door_wood: "minecraft:birch_door",
            chimney: "minecraft:gray_concrete",
            has_balconies: true,
            has_sills: false,
            curtain_wall: true,
            timber_frame: false,
            default_roof: "flat",
            accent_glow: true,
        },
        "jp_village" => ArchitecturalKit {
            plinth: "minecraft:stone_bricks",
            pilaster: "minecraft:dark_oak_log",
            wall: "minecraft:dark_oak_planks",
            wall_palette: &[
                "minecraft:dark_oak_planks",
                "minecraft:spruce_planks",
                "minecraft:white_terracotta",
                "minecraft:calcite",
            ],
            wall_accent: "minecraft:calcite",
            belt_course: "minecraft:dark_oak_planks",
            cornice: "minecraft:spruce_planks",
            window: "minecraft:white_stained_glass",
            window_tall: "minecraft:yellow_stained_glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:polished_blackstone",
                "minecraft:gray_concrete",
            ],
            roof_trim: "minecraft:deepslate_tile_slab",
            balcony_slab: "minecraft:dark_oak_slab",
            balcony_rail: "minecraft:dark_oak_fence",
            awning: "minecraft:deepslate_tile_slab",
            sill_slab: "minecraft:dark_oak_slab",
            floor: "minecraft:birch_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:deepslate_bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: true,
            default_roof: "gabled",
            accent_glow: false,
        },
        "us_city_downtown" | "modern_glass" => ArchitecturalKit {
            plinth: "minecraft:polished_blackstone",
            pilaster: "minecraft:gray_concrete",
            wall: "minecraft:white_concrete",
            wall_palette: &[
                "minecraft:white_concrete",
                "minecraft:light_gray_concrete",
                "minecraft:gray_concrete",
                "minecraft:bricks",
                "minecraft:smooth_sandstone",
            ],
            wall_accent: "minecraft:black_concrete",
            belt_course: "minecraft:gray_concrete",
            cornice: "minecraft:smooth_quartz",
            window: "minecraft:cyan_stained_glass",
            window_tall: "minecraft:light_blue_stained_glass",
            roof: "minecraft:gray_concrete",
            roof_palette: &[
                "minecraft:gray_concrete",
                "minecraft:black_concrete",
                "minecraft:deepslate_tiles",
            ],
            roof_trim: "minecraft:smooth_stone_slab",
            balcony_slab: "minecraft:smooth_quartz_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:smooth_stone_slab",
            sill_slab: "minecraft:smooth_stone_slab",
            floor: "minecraft:light_gray_concrete",
            light: "minecraft:sea_lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:gray_concrete",
            has_balconies: false,
            has_sills: false,
            curtain_wall: true,
            timber_frame: false,
            default_roof: "flat",
            accent_glow: true,
        },
        "us_suburb" => ArchitecturalKit {
            plinth: "minecraft:stone_bricks",
            pilaster: "minecraft:white_concrete",
            wall: "minecraft:white_concrete",
            wall_palette: &[
                "minecraft:white_concrete",
                "minecraft:light_blue_terracotta",
                "minecraft:smooth_sandstone",
                "minecraft:green_terracotta",
                "minecraft:yellow_terracotta",
                "minecraft:light_gray_concrete",
            ],
            wall_accent: "minecraft:white_concrete",
            belt_course: "minecraft:white_concrete",
            cornice: "minecraft:white_concrete",
            window: "minecraft:glass",
            window_tall: "minecraft:light_gray_stained_glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:gray_concrete",
                "minecraft:brown_terracotta",
                "minecraft:spruce_planks",
            ],
            roof_trim: "minecraft:smooth_stone_slab",
            balcony_slab: "minecraft:oak_slab",
            balcony_rail: "minecraft:oak_fence",
            awning: "minecraft:white_concrete",
            sill_slab: "minecraft:smooth_stone_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:bricks",
            has_balconies: false,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "gabled",
            accent_glow: false,
        },
        "me_desert_city" => ArchitecturalKit {
            plinth: "minecraft:sandstone",
            pilaster: "minecraft:smooth_sandstone",
            wall: "minecraft:smooth_sandstone",
            wall_palette: &[
                "minecraft:smooth_sandstone",
                "minecraft:sandstone",
                "minecraft:calcite",
                "minecraft:terracotta",
                "minecraft:yellow_terracotta",
                "minecraft:orange_terracotta",
            ],
            wall_accent: "minecraft:oxidized_copper",
            belt_course: "minecraft:cut_sandstone",
            cornice: "minecraft:smooth_sandstone",
            window: "minecraft:brown_stained_glass",
            window_tall: "minecraft:cyan_stained_glass",
            roof: "minecraft:sandstone",
            roof_palette: &[
                "minecraft:sandstone",
                "minecraft:terracotta",
                "minecraft:oxidized_copper",
                "minecraft:smooth_sandstone",
            ],
            roof_trim: "minecraft:smooth_sandstone_slab",
            balcony_slab: "minecraft:smooth_sandstone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:orange_terracotta",
            sill_slab: "minecraft:smooth_sandstone_slab",
            floor: "minecraft:sandstone",
            light: "minecraft:ochre_froglight",
            door_wood: "minecraft:acacia_door",
            chimney: "minecraft:smooth_sandstone",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "dome",
            accent_glow: false,
        },
        "brick_loft" => ArchitecturalKit {
            plinth: "minecraft:deepslate_bricks",
            pilaster: "minecraft:deepslate_bricks",
            wall: "minecraft:bricks",
            wall_palette: &[
                "minecraft:bricks",
                "minecraft:terracotta",
                "minecraft:red_terracotta",
                "minecraft:brown_terracotta",
                "minecraft:mud_bricks",
            ],
            wall_accent: "minecraft:terracotta",
            belt_course: "minecraft:stone_bricks",
            cornice: "minecraft:deepslate_tiles",
            window: "minecraft:gray_stained_glass",
            window_tall: "minecraft:black_stained_glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:gray_concrete",
                "minecraft:polished_blackstone",
            ],
            roof_trim: "minecraft:deepslate_tile_slab",
            balcony_slab: "minecraft:deepslate_brick_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:dark_oak_slab",
            sill_slab: "minecraft:stone_brick_slab",
            floor: "minecraft:spruce_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:spruce_door",
            chimney: "minecraft:bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "flat",
            accent_glow: false,
        },
        "nordic_panel" => ArchitecturalKit {
            plinth: "minecraft:stone_bricks",
            pilaster: "minecraft:spruce_planks",
            wall: "minecraft:calcite",
            wall_palette: &[
                "minecraft:calcite",
                "minecraft:light_gray_concrete",
                "minecraft:white_concrete",
                "minecraft:light_blue_terracotta",
                "minecraft:spruce_planks",
            ],
            wall_accent: "minecraft:light_gray_concrete",
            belt_course: "minecraft:spruce_planks",
            cornice: "minecraft:white_concrete",
            window: "minecraft:light_gray_stained_glass",
            window_tall: "minecraft:glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:gray_concrete",
                "minecraft:blue_terracotta",
            ],
            roof_trim: "minecraft:spruce_slab",
            balcony_slab: "minecraft:spruce_slab",
            balcony_rail: "minecraft:spruce_fence",
            awning: "minecraft:spruce_slab",
            sill_slab: "minecraft:spruce_slab",
            floor: "minecraft:birch_planks",
            light: "minecraft:lantern",
            door_wood: "minecraft:spruce_door",
            chimney: "minecraft:cobblestone",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "gabled",
            accent_glow: false,
        },
        "cyber_obsidian" => ArchitecturalKit {
            plinth: "minecraft:polished_blackstone",
            pilaster: "minecraft:black_concrete",
            wall: "minecraft:deepslate_tiles",
            wall_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:black_concrete",
                "minecraft:gray_concrete",
                "minecraft:polished_blackstone",
            ],
            wall_accent: "minecraft:gray_concrete",
            belt_course: "minecraft:black_concrete",
            cornice: "minecraft:smooth_quartz",
            window: "minecraft:gray_stained_glass",
            window_tall: "minecraft:white_stained_glass",
            roof: "minecraft:black_concrete",
            roof_palette: &[
                "minecraft:black_concrete",
                "minecraft:polished_blackstone",
                "minecraft:deepslate_tiles",
            ],
            roof_trim: "minecraft:polished_blackstone_slab",
            balcony_slab: "minecraft:polished_blackstone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:polished_blackstone_slab",
            sill_slab: "minecraft:polished_blackstone_slab",
            floor: "minecraft:polished_blackstone",
            light: "minecraft:sea_lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:black_concrete",
            has_balconies: false,
            has_sills: false,
            curtain_wall: true,
            timber_frame: false,
            default_roof: "flat",
            accent_glow: true,
        },
        _ => ArchitecturalKit {
            plinth: "minecraft:polished_andesite",
            pilaster: "minecraft:stone_bricks",
            wall: "minecraft:white_terracotta",
            wall_palette: &[
                "minecraft:white_terracotta",
                "minecraft:light_gray_concrete",
                "minecraft:smooth_sandstone",
                "minecraft:calcite",
            ],
            wall_accent: "minecraft:light_gray_concrete",
            belt_course: "minecraft:smooth_stone",
            cornice: "minecraft:smooth_stone",
            window: "minecraft:light_gray_stained_glass",
            window_tall: "minecraft:gray_stained_glass",
            roof: "minecraft:deepslate_tiles",
            roof_palette: &[
                "minecraft:deepslate_tiles",
                "minecraft:red_terracotta",
                "minecraft:gray_concrete",
            ],
            roof_trim: "minecraft:smooth_stone_slab",
            balcony_slab: "minecraft:smooth_stone_slab",
            balcony_rail: "minecraft:iron_bars",
            awning: "minecraft:smooth_stone_slab",
            sill_slab: "minecraft:smooth_stone_slab",
            floor: "minecraft:oak_planks",
            light: "minecraft:sea_lantern",
            door_wood: "minecraft:dark_oak_door",
            chimney: "minecraft:bricks",
            has_balconies: true,
            has_sills: true,
            curtain_wall: false,
            timber_frame: false,
            default_roof: "hipped",
            accent_glow: false,
        },
    }
}

/// Shoelace formula for polygon area in square blocks
fn polygon_area_blocks(poly: &[(f64, f64)]) -> f64 {
    let n = poly.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        let (x0, z0) = poly[i];
        let (x1, z1) = poly[(i + 1) % n];
        sum += x0 * z1 - x1 * z0;
    }
    (sum * 0.5).abs()
}

fn polygon_center(poly: &[(f64, f64)]) -> (f64, f64) {
    if poly.is_empty() {
        return (0.0, 0.0);
    }
    let (mut sx, mut sz) = (0.0, 0.0);
    for &(x, z) in poly {
        sx += x;
        sz += z;
    }
    (sx / poly.len() as f64, sz / poly.len() as f64)
}

/// Realistic floor-to-floor height in meters depending on building type/use
fn floor_height_for_type(btype: &str, buse: Option<&str>, default_mpl: f64) -> f64 {
    let key = if btype != "yes" { btype } else { buse.unwrap_or("yes") };
    match key {
        "garage" | "garages" | "shed" | "hut" | "cabin" | "kiosk" | "greenhouse" | "carport" => 2.9,
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" | "villa" => 3.0,
        "apartments" | "residential" | "dormitory" => default_mpl.clamp(2.9, 3.6),
        "office" | "hotel" | "hospital" | "university" | "college" => 3.9,
        "school" | "kindergarten" | "civic" | "public" | "townhall" => 3.8,
        "retail" | "supermarket" | "mall" | "commercial" => 4.6,
        "barn" | "farm_auxiliary" | "cowshed" | "stable" | "sty" => 4.8,
        "industrial" | "warehouse" | "hangar" | "factory" | "manufacture" => 6.2,
        "train_station" | "transportation" | "sports_hall" | "stadium" => 7.0,
        "church" | "cathedral" | "chapel" | "mosque" | "temple" | "synagogue" => 6.5,
        _ => default_mpl.clamp(2.8, 4.2),
    }
}

/// Infer realistic number of levels when OSM lacks explicit height & building:levels.
/// Combines addr:flats, POI category, Russian/English name cues, footprint area & aspect ratio!
fn infer_levels_from_type_and_area(
    b: &OsmBuilding,
    effective_btype: &str,
    matched_cat: Option<&str>,
    matched_name: Option<&str>,
    area_m2: f64,
    aspect: f64,
    default_levels: u32,
) -> f64 {
    // 1. Real apartment count (addr:flats / building:flats) is a super accurate height signal!
    if b.flats > 0 {
        let flats_per_floor = (area_m2 / 68.0).clamp(1.0, 12.0).round();
        let est = (b.flats as f64 / flats_per_floor).ceil().clamp(1.0, 28.0);
        return est;
    }

    let jitter = ((b.id.wrapping_mul(2654435761)) % 100) as f64 / 100.0;

    // 2. Check Russian/English building name hints when OSM omitted building:levels
    if let Some(name) = matched_name {
        let ln = name.to_lowercase();
        if ln.contains("гараж") || ln.contains("киоск") || ln.contains("сарай") || ln.contains("garage") {
            return 1.0;
        }
        if ln.contains("детский сад") || ln.contains("садик") || ln.contains("kindergarten") {
            return 2.0;
        }
        if ln.contains("школа") || ln.contains("гимназия") || ln.contains("лицей") || ln.contains("school") {
            return if area_m2 > 900.0 { 3.0 } else { 2.0 + if jitter > 0.5 { 1.0 } else { 0.0 } };
        }
        if ln.contains("больница") || ln.contains("поликлиника") || ln.contains("hospital") || ln.contains("clinic") {
            return if area_m2 > 800.0 { 4.0 + (jitter * 2.0).floor() } else { 2.0 + (jitter * 2.0).floor() };
        }
        if ln.contains("пятёрочка") || ln.contains("пятерочка") || ln.contains("магнит") || ln.contains("дикси")
            || ln.contains("перекрёсток") || ln.contains("перекресток") || ln.contains("аптека")
            || ln.contains("пекарня") || ln.contains("продукт") || ln.contains("магазин")
        {
            return if area_m2 > 900.0 { 2.0 } else { 1.0 };
        }
        if ln.contains("торговый центр") || ln.contains("тц ") || ln.starts_with("тц") || ln.contains("трц") || ln.contains("mall") {
            return if area_m2 > 1800.0 { 3.0 } else { 2.0 };
        }
        if ln.contains("церковь") || ln.contains("храм") || ln.contains("собор") || ln.contains("church") {
            return 2.8;
        }
        if ln.contains("общежити") || ln.contains("dormitory") {
            return 5.0 + if jitter > 0.65 { 4.0 } else { 0.0 };
        }
        if ln.contains("почта") || ln.contains("библиотека") || ln.contains("library") {
            return if area_m2 > 400.0 { 2.0 } else { 1.0 + if jitter > 0.6 { 1.0 } else { 0.0 } };
        }
    }

    let key = if effective_btype != "yes" {
        effective_btype
    } else {
        matched_cat.unwrap_or("yes")
    };

    match key {
        "garage" | "garages" | "shed" | "kiosk" | "hut" | "cabin" | "carport" | "outbuilding"
        | "greenhouse" | "roof" | "service" | "bunker" | "transformer" | "substation"
        | "transformer_tower" | "utility" => 1.0,
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" => {
            if area_m2 > 130.0 { 2.0 } else if area_m2 > 75.0 && jitter > 0.30 { 2.0 } else { 1.0 }
        }
        "villa" => 2.0 + if jitter > 0.55 { 1.0 } else { 0.0 },
        "retail" | "supermarket" | "convenience" | "grocery" | "bakery" | "pharmacy" | "butcher" => {
            if area_m2 > 1400.0 { 2.0 } else { 1.0 + if jitter > 0.78 { 1.0 } else { 0.0 } }
        }
        "cafe" | "restaurant" | "fast_food" | "bar" | "pub" => {
            if area_m2 > 450.0 { 2.0 } else { 1.0 }
        }
        "bank" | "post_office" => {
            if area_m2 > 500.0 { 2.0 + if jitter > 0.5 { 1.0 } else { 0.0 } } else { 1.0 }
        }
        "mall" => 2.0 + if area_m2 > 2200.0 { 2.0 } else if area_m2 > 900.0 { 1.0 } else { 0.0 },
        "industrial" | "warehouse" | "hangar" | "factory" | "manufacture" => {
            if area_m2 > 1800.0 { 2.0 } else { 1.0 }
        }
        "school" | "kindergarten" => 2.0 + if area_m2 > 600.0 { 1.0 } else { 0.0 },
        "civic" | "public" | "townhall" | "university" | "college" | "hospital" => {
            if area_m2 > 1200.0 { 4.0 + (jitter * 2.0).floor() } else { 2.0 + (jitter * 2.0).floor() }
        }
        "office" | "hotel" => {
            let base = if area_m2 > 900.0 { 6.0 } else if area_m2 > 450.0 { 4.0 } else { 2.0 };
            base + (jitter * 4.0).floor()
        }
        "commercial" => {
            if area_m2 > 800.0 { 3.0 + (jitter * 3.0).floor() } else { 2.0 + (jitter * 2.0).floor() }
        }
        "apartments" | "residential" | "dormitory" => {
            if area_m2 > 950.0 {
                if jitter > 0.5 { 12.0 } else { 9.0 }
            } else if area_m2 > 420.0 || (aspect >= 2.0 && area_m2 >= 260.0) {
                if jitter < 0.48 { 5.0 } else if jitter < 0.85 { 9.0 } else { 7.0 }
            } else if area_m2 > 200.0 {
                3.0 + (jitter * 3.0).floor()
            } else {
                2.0 + if jitter > 0.45 { 1.0 } else { 0.0 }
            }
        }
        "church" | "cathedral" => 2.8,
        "chapel" | "mosque" | "temple" | "synagogue" => 2.0,
        "tower" | "water_tower" => 6.0 + (jitter * 3.0).floor(),
        "silo" => 3.5,
        "train_station" | "sports_hall" | "stadium" | "grandstand" => 1.8,
        _ => {
            // Varied natural height inference for untagged building=yes (never all one flat height!)
            if area_m2 < 40.0 {
                1.0
            } else if area_m2 < 115.0 {
                if jitter < 0.68 { 1.0 } else { 2.0 }
            } else if area_m2 < 240.0 {
                1.0 + (jitter * 2.4).floor() // 1..=3 floors
            } else if area_m2 < 520.0 {
                if aspect >= 2.0 {
                    if jitter < 0.45 { 5.0 } else if jitter < 0.80 { 7.0 } else { 4.0 }
                } else {
                    2.0 + (jitter * 3.5).floor() // 2..=5 floors
                }
            } else {
                let d = (default_levels as f64).max(4.0);
                if aspect >= 2.0 {
                    if jitter < 0.45 { 5.0 } else if jitter < 0.82 { 9.0 } else { d }
                } else {
                    d + (jitter * 4.0).floor()
                }
            }
        }
    }
}

/// Infer authentic roof shape when OSM doesn't specify roof:shape
fn infer_roof_shape(b: &OsmBuilding, area_m2: f64, default_style: &str, kit_default: &str) -> String {
    if b.has_explicit_roof_shape {
        return b.roof_shape.clone();
    }
    if default_style != "auto" && !default_style.is_empty() {
        return default_style.to_string();
    }
    let h = b.id.wrapping_mul(2654435761) % 100;
    match b.building_type.as_str() {
        "house" | "detached" | "semidetached_house" | "bungalow" | "terrace" | "cabin" | "hut"
        | "shed" => if h < 70 { "gabled" } else { "hipped" }.to_string(),
        "villa" | "school" | "kindergarten" | "civic" | "public" | "townhall" => "hipped".to_string(),
        "church" | "cathedral" | "chapel" => "gabled".to_string(),
        "mosque" | "synagogue" => "dome".to_string(),
        "tower" | "water_tower" => "pyramidal".to_string(),
        "garage" | "garages" | "industrial" | "warehouse" | "hangar" => {
            if h < 75 { "gabled" } else { "flat" }.to_string()
        }
        "transformer" | "substation" | "transformer_tower" | "utility" | "service" => "flat".to_string(),
        "barn" | "farm_auxiliary" | "cowshed" | "stable" | "sty" => "gabled".to_string(),
        "office" | "commercial" | "mall" | "supermarket" => kit_default.to_string(),
        "apartments" | "residential" | "dormitory" => {
            if kit_default == "flat" && h >= 55 {
                "flat"
            } else if h < 48 {
                "hipped"
            } else if h < 78 {
                "gabled"
            } else {
                kit_default
            }
            .to_string()
        }
        _ => {
            if area_m2 < 240.0 {
                if h < 60 { "gabled" } else { "hipped" }.to_string()
            } else if area_m2 < 750.0 {
                if h < 45 {
                    "hipped"
                } else if h < 78 {
                    "gabled"
                } else {
                    kit_default
                }
                .to_string()
            } else if h < 35 {
                "hipped".to_string()
            } else {
                kit_default.to_string()
            }
        }
    }
}

#[inline]
fn set_if_air(world: &mut VoxelWorld, x: i32, y: i32, z: i32, bid: u16) {
    if world.in_bounds(x, y, z) && world.get_block_id(x, y, z) == 0 {
        world.set_block_id(x, y, z, bid);
    }
}

fn poi_category_ru(cat: &str) -> &'static str {
    match cat {
        "supermarket" => "Супермаркет",
        "convenience" | "grocery" | "bakery" | "butcher" | "shop" => "Магазин",
        "mall" | "department_store" => "ТЦ",
        "clothes" | "shoes" => "Одежда",
        "electronics" | "mobile_phone" => "Электроника",
        "cafe" | "coffee" => "Кафе",
        "restaurant" | "fast_food" => "Ресторан",
        "bar" | "pub" => "Бар",
        "pharmacy" => "Аптека",
        "bank" | "atm" => "Банк",
        "school" | "kindergarten" => "Школа",
        "university" | "college" => "Техникум/ВУЗ",
        "townhall" => "Администрация",
        "hospital" | "clinic" => "Больница",
        "hotel" | "hostel" | "guest_house" => "Отель",
        "museum" => "Музей",
        "theatre" => "Театр",
        "cinema" => "Кинотеатр",
        "library" => "Библиотека",
        "post_office" => "Почта",
        "police" => "Полиция",
        "fuel" => "АЗС",
        "office" => "Офис",
        _ => "",
    }
}

#[allow(dead_code)]
fn truncate_sign(s: &str, max_chars: usize) -> String {
    let mut chars = s.trim().chars();
    let out: String = chars.by_ref().take(max_chars).collect();
    out
}

fn format_street_full(s: &str) -> String {
    let t = s.trim();
    let lower = t.to_lowercase();
    let abbrev = [
        ("улица ", "ул. "),
        ("проспект ", "пр. "),
        ("переулок ", "пер. "),
        ("площадь ", "пл. "),
        ("бульвар ", "бул. "),
        ("набережная ", "наб. "),
        ("шоссе ", "ш. "),
        ("проезд ", "пр-д "),
        ("микрорайон ", "мкр. "),
    ];
    for (full, short) in abbrev {
        let pchars = full.chars().count();
        if lower.starts_with(full) {
            let rest: String = t.chars().skip(pchars).collect();
            return format!("{short}{rest}");
        }
        let suffix = format!(" {}", full.trim_end());
        let schars = suffix.chars().count();
        if lower.ends_with(&suffix) {
            let keep = t.chars().count().saturating_sub(schars);
            let stem: String = t.chars().take(keep).collect();
            return format!("{short}{stem}");
        }
    }
    t.to_string()
}

#[allow(dead_code)]
fn format_street_sign(s: &str) -> String {
    truncate_sign(&format_street_full(s), 15)
}

pub fn build_buildings(
    world: &mut VoxelWorld,
    osm: &OsmData,
    satellite: Option<&[[u8; 3]]>,
    cfg: &GenerationConfig,
) -> usize {
    if !cfg.buildings.enabled {
        return 0;
    }
    let is_full_mode = cfg.generation_mode != "standard";
    let mut signs_placed = 0usize;
    // Track placed doors (x, y_lower, z, dx, dz, fallback_wall_id) to guarantee ZERO doors face into walls
    // even when real OSM buildings or building:part volumes touch/overlap!
    let mut placed_doors: Vec<(i32, i32, i32, i32, i32, u16)> = Vec::new();

    let scale = cfg.scale_meters_per_block.max(0.25);
    let ac_id = world.intern_block("minecraft:polished_andesite");
    let lantern_id = world.intern_block("minecraft:lantern");
    let hanging_lantern_id = world.intern_block("minecraft:lantern[hanging=true,waterlogged=false]");
    let sea_lantern_id = world.intern_block("minecraft:sea_lantern");
    let chalkboard_id = world.intern_block("minecraft:green_concrete");
    let school_desk_top_id = world.intern_block("minecraft:spruce_planks");
    let school_corridor_tile_a = world.intern_block("minecraft:smooth_stone");
    let school_corridor_tile_b = world.intern_block("minecraft:light_gray_concrete");
    let terrace_deck_id = world.intern_block("minecraft:oak_planks");
    let terrace_rail_id = world.intern_block("minecraft:oak_fence");
    let air_id = 0u16;

    // Pass 1: Collect known heights from explicitly tagged buildings for spatial neighbor inference
    let known_heights: Vec<(f64, f64, f64)> = osm
        .buildings
        .iter()
        .filter_map(|b| {
            let fpl = floor_height_for_type(
                &b.building_type,
                b.building_use.as_deref(),
                cfg.buildings.meters_per_level,
            );
            let h = if b.height_m > 0.5 {
                b.height_m
            } else if b.levels > 0 {
                b.levels as f64 * fpl + b.roof_levels as f64 * 2.6
            } else {
                return None;
            };
            let (cx, cz) = polygon_center(&b.polygon);
            Some((cx, cz, h))
        })
        .collect();

    let neighbor_radius_sq = (85.0 / scale).powi(2);
    let custom_preset_forced = cfg.buildings.preset != "auto_osm" && !cfg.buildings.preset.is_empty();
    let mid_lat = (cfg.bbox.south + cfg.bbox.north) * 0.5;
    let mid_lon = (cfg.bbox.west + cfg.bbox.east) * 0.5;

    // Pre-collect road sample points & named streets for street-facing entrances and real fallback addresses!
    let mut road_pts: Vec<(f64, f64)> = Vec::new();
    let mut named_roads: Vec<(&str, &[(f64, f64)])> = Vec::new();
    for r in &osm.roads {
        for &(rx, rz) in &r.points {
            road_pts.push((rx, rz));
        }
        for i in 0..r.points.len().saturating_sub(1) {
            let (ax, az) = r.points[i];
            let (bx, bz) = r.points[i + 1];
            road_pts.push(((ax + bx) * 0.5, (az + bz) * 0.5));
        }
        if let Some(ref rname) = r.name {
            let trimmed = rname.trim();
            if !trimmed.is_empty() && r.points.len() >= 2 {
                named_roads.push((trimmed, &r.points));
            }
        }
    }

    // Track used house numbers per normalized street so synthesized numbers on unnumbered houses never collide!
    let mut used_nums_by_street: std::collections::HashMap<String, std::collections::HashSet<u32>> =
        std::collections::HashMap::new();
    let mut street_seq_counter: std::collections::HashMap<String, (u32, u32)> =
        std::collections::HashMap::new(); // (next_odd, next_even)
    for b_pre in &osm.buildings {
        if let (Some(ref st), Some(ref num)) = (&b_pre.addr_street, &b_pre.addr_housenumber) {
            if let Ok(n) = num.trim().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>() {
                used_nums_by_street
                    .entry(format_street_full(st).to_lowercase())
                    .or_default()
                    .insert(n);
            }
        }
    }
    for poi_pre in &osm.pois {
        if let (Some(ref st), Some(ref num)) = (&poi_pre.addr_street, &poi_pre.addr_housenumber) {
            if let Ok(n) = num.trim().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>() {
                used_nums_by_street
                    .entry(format_street_full(st).to_lowercase())
                    .or_default()
                    .insert(n);
            }
        }
    }

    // Functional interior furniture block IDs
    let table_id = world.intern_block("minecraft:oak_fence");
    let table_top_id = world.intern_block("minecraft:white_carpet");
    let carpet_id = world.intern_block("minecraft:light_gray_carpet");
    let lobby_mat_id = world.intern_block("minecraft:gray_carpet");
    let bookshelf_id = world.intern_block("minecraft:bookshelf");
    let crafting_id = world.intern_block("minecraft:crafting_table");
    let furnace_id = world.intern_block("minecraft:furnace");
    let barrel_id = world.intern_block("minecraft:barrel");
    let chest_id = world.intern_block("minecraft:chest");
    let cobweb_id = world.intern_block("minecraft:cobweb");
    let basement_stone_id = world.intern_block("minecraft:stone_bricks");
    let basement_cobble_id = world.intern_block("minecraft:cobblestone");
    let basement_cracked_id = world.intern_block("minecraft:cracked_stone_bricks");
    let basement_rail_id = world.intern_block("minecraft:stone_brick_wall");
    let elevator_frame_id = world.intern_block("minecraft:iron_block");
    let lobby_tile_alt_id = world.intern_block("minecraft:smooth_stone");
    let _stoop_slab_id = world.intern_block("minecraft:smooth_stone_slab");
    let planter_moss_id = world.intern_block("minecraft:moss_block");
    let planter_flower_id = world.intern_block("minecraft:poppy");

    // Pass 2: Assemble every building from modular architectural parts!
    for b in &osm.buildings {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(world.width as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(world.length as i32 - 1);
        if x1 < x0 || z1 < z0 {
            continue;
        }

        // Collect footprint minus inner courtyard holes
        let mut elevs: Vec<i32> = Vec::new();
        let mut low_y = i32::MAX;
        let mut footprint = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                let pz = z as f64 + 0.5;
                if point_in_polygon(px, pz, &b.polygon)
                    && !b.holes.iter().any(|h| point_in_polygon(px, pz, h))
                {
                    let sy = world.get_surface_y(x, z);
                    elevs.push(sy);
                    if sy < low_y { low_y = sy; }
                    footprint.push((x, z));
                }
            }
        }
        if footprint.is_empty() {
            continue;
        }
        // Reject tiny micro-buildings without real interior rooms (eliminates 3x3 / 4x4 blank boxes with dead-end porches!)
        let fp_w_pre = (x1 - x0 + 1) as usize;
        let fp_l_pre = (z1 - z0 + 1) as usize;
        let mut inside_pre = vec![false; fp_w_pre * fp_l_pre];
        for &(px, pz) in &footprint {
            inside_pre[(pz - z0) as usize * fp_w_pre + (px - x0) as usize] = true;
        }
        let mut interior_count = 0usize;
        for &(px, pz) in &footprint {
            if px > x0 && px < x1 && pz > z0 && pz < z1 {
                let lx_p = (px - x0) as usize;
                let lz_p = (pz - z0) as usize;
                if inside_pre[lz_p * fp_w_pre + (lx_p - 1)]
                    && inside_pre[lz_p * fp_w_pre + (lx_p + 1)]
                    && inside_pre[(lz_p - 1) * fp_w_pre + lx_p]
                    && inside_pre[(lz_p + 1) * fp_w_pre + lx_p]
                {
                    interior_count += 1;
                }
            }
        }
        let is_pre_church = matches!(b.building_type.as_str(), "church" | "cathedral" | "chapel");
        let is_pre_utility = matches!(
            b.building_type.as_str(),
            "shed" | "hut" | "kiosk" | "transformer" | "substation" | "transformer_tower" | "utility" | "service" | "roof" | "carport"
        );
        if !b.is_part && !is_pre_church {
            if fp_w_pre < 5 || fp_l_pre < 5 || footprint.len() < 20 || interior_count < 6 || (is_pre_utility && interior_count < 9) {
                continue;
            }
        } else if b.is_part && !is_pre_church && (footprint.len() < 9 || interior_count == 0) {
            continue;
        }
        elevs.sort_unstable();
        // Use 75th-percentile elevation so sloped hills NEVER bury the ground floor of 1-story houses
        // (solid foundations fill cleanly underneath on the downhill side!).
        let base_y = elevs[(elevs.len() * 3) / 4];

        let area_m2 = polygon_area_blocks(&b.polygon) * scale * scale;

        // Cross-check real OSM POI nodes sitting inside this building polygon (shops, cafes, schools, house numbers!)
        let mut matched_name = b.name.clone();
        let mut matched_cat = b.building_use.clone();
        let mut matched_num = b.addr_housenumber.clone();
        let mut matched_street = b.addr_street.clone();
        let mut is_poi_retail = false;
        for poi in &osm.pois {
            if poi.x < min_x || poi.x > max_x || poi.z < min_z || poi.z > max_z {
                continue;
            }
            if !point_in_polygon(poi.x, poi.z, &b.polygon) {
                continue;
            }
            if matched_name.is_none() && poi.name.is_some() {
                matched_name = poi.name.clone();
            }
            if matched_cat.is_none() && poi.category.is_some() {
                matched_cat = poi.category.clone();
            }
            if matched_num.is_none() && poi.addr_housenumber.is_some() {
                matched_num = poi.addr_housenumber.clone();
            }
            if matched_street.is_none() && poi.addr_street.is_some() {
                matched_street = poi.addr_street.clone();
            }
            if matches!(
                poi.category.as_deref(),
                Some("supermarket" | "convenience" | "mall" | "cafe" | "restaurant" | "pharmacy" | "bank" | "fast_food" | "clothes" | "bakery" | "electronics")
            ) {
                is_poi_retail = true;
            }
        }

        let effective_btype = if b.building_type == "yes" && is_poi_retail {
            "retail"
        } else {
            b.building_type.as_str()
        };

        // Resolve real nearest street name & sequential house number for EVERY house/building lacking OSM address tags
        let (bcx_addr, bcz_addr) = polygon_center(&b.polygon);
        if matched_num.is_none() || matched_street.is_none() {
            let near_r = (18.0 / scale).max(6.0);
            let mut best_poi_d = near_r;
            let mut best_poi: Option<&crate::sources::osm::OsmPoi> = None;
            for poi in &osm.pois {
                if poi.addr_housenumber.is_none() && poi.addr_street.is_none() {
                    continue;
                }
                let d = ((poi.x - bcx_addr).powi(2) + (poi.z - bcz_addr).powi(2)).sqrt();
                if d < best_poi_d {
                    best_poi_d = d;
                    best_poi = Some(poi);
                }
            }
            if let Some(poi) = best_poi {
                if matched_num.is_none() && poi.addr_housenumber.is_some() {
                    matched_num = poi.addr_housenumber.clone();
                }
                if matched_street.is_none() && poi.addr_street.is_some() {
                    matched_street = poi.addr_street.clone();
                }
            }
        }
        let mut road_side_odd = (b.id & 1) == 1;
        if matched_street.is_none() && !named_roads.is_empty() {
            let max_street_d = (140.0 / scale).max(32.0);
            let mut best_d = max_street_d;
            let mut best_name: Option<&str> = None;
            for &(rname, pts) in &named_roads {
                for seg in 0..pts.len().saturating_sub(1) {
                    let (ax, az) = pts[seg];
                    let (bx, bz) = pts[seg + 1];
                    let d = crate::builders::dist_point_to_segment(bcx_addr, bcz_addr, ax, az, bx, bz);
                    if d < best_d {
                        best_d = d;
                        best_name = Some(rname);
                        let cross = (bx - ax) * (bcz_addr - az) - (bz - az) * (bcx_addr - ax);
                        road_side_odd = cross >= 0.0;
                    }
                }
            }
            if let Some(rn) = best_name {
                matched_street = Some(rn.to_string());
            }
        }
        let skip_auto_num = matches!(
            effective_btype,
            "garage"
                | "garages"
                | "shed"
                | "silo"
                | "bunker"
                | "roof"
                | "carport"
                | "transformer"
                | "substation"
                | "transformer_tower"
                | "utility"
                | "service"
        ) || b.is_part;
        if matched_num.is_none() && !skip_auto_num {
            let key = matched_street
                .as_deref()
                .map(|s| format_street_full(s).to_lowercase())
                .unwrap_or_else(|| "__default__".to_string());
            let used = used_nums_by_street.entry(key.clone()).or_default();
            let ctr = street_seq_counter.entry(key).or_insert((1, 2));
            let picked = if road_side_odd {
                while used.contains(&ctr.0) {
                    ctr.0 += 2;
                }
                let v = ctr.0;
                ctr.0 += 2;
                v
            } else {
                while used.contains(&ctr.1) {
                    ctr.1 += 2;
                }
                let v = ctr.1;
                ctr.1 += 2;
                v
            };
            used.insert(picked);
            matched_num = Some(picked.to_string());
        }
        let floor_h_m = floor_height_for_type(
            effective_btype,
            matched_cat.as_deref(),
            cfg.buildings.meters_per_level,
        );

        // Smart multi-signal height resolution (computed BEFORE kit selection so auto_osm knows building scale!)
        let span_x_m = ((max_x - min_x) * scale).max(1.0);
        let span_z_m = ((max_z - min_z) * scale).max(1.0);
        let aspect = span_x_m.max(span_z_m) / span_x_m.min(span_z_m);

        let is_canopy_like = matches!(b.building_type.as_str(), "roof" | "carport" | "greenhouse" | "kiosk");
        let valid_osm_height = b.height_m >= if is_canopy_like { 2.0 } else { 2.6 }
            && (b.levels == 0 || b.height_m >= b.levels as f64 * 2.1);
        let height_m = if valid_osm_height {
            b.height_m
        } else if b.levels > 0 {
            b.levels as f64 * floor_h_m + b.roof_levels as f64 * 2.6
        } else {
            let type_est = infer_levels_from_type_and_area(
                b,
                effective_btype,
                matched_cat.as_deref(),
                matched_name.as_deref(),
                area_m2,
                aspect,
                cfg.buildings.default_levels,
            ) * floor_h_m;
            if b.building_type == "yes" && b.flats == 0 && !is_poi_retail && !known_heights.is_empty() {
                let (bcx, bcz) = polygon_center(&b.polygon);
                let mut w_sum = 0.0;
                let mut h_sum = 0.0;
                for &(kx, kz, kh) in &known_heights {
                    let d2 = (kx - bcx).powi(2) + (kz - bcz).powi(2);
                    if d2 <= neighbor_radius_sq {
                        let w = 1.0 / (d2 + 12.0);
                        w_sum += w;
                        h_sum += kh * w;
                    }
                }
                if w_sum > 0.0 {
                    // Balanced blend so individual building area/shape still drives realistic floor variety!
                    type_est * 0.60 + (h_sum / w_sum) * 0.40
                } else {
                    type_est
                }
            } else {
                type_est
            }
        };
        // In FULL mode, estimate extra height from real satellite shadow cast north/northwest of untagged buildings!
        let height_m = if is_full_mode && b.height_m <= 0.5 && b.levels == 0 && b.flats == 0 {
            if let Some(sat) = satellite {
                let mut max_shadow_px = 0i32;
                let w_s = world.width as i32;
                let l_s = world.length as i32;
                for (dx_dir, dz_dir) in [(0i32, -1i32), (-1, -1), (1, -1)] {
                    let sx_start = ((x0 + x1) / 2).clamp(0, w_s - 1);
                    let sz_start = z0.clamp(0, l_s - 1);
                    let mut run = 0i32;
                    for step in 1..=22i32 {
                        let px = sx_start + dx_dir * step;
                        let pz = sz_start + dz_dir * step;
                        if px < 0 || pz < 0 || px >= w_s || pz >= l_s {
                            break;
                        }
                        let [r, g, bl] = sat[pz as usize * world.width + px as usize];
                        let lum = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * bl as f64;
                        if lum < 76.0 {
                            run += 1;
                        } else {
                            break;
                        }
                    }
                    if run > max_shadow_px {
                        max_shadow_px = run;
                    }
                }
                let shadow_m = max_shadow_px as f64 * scale * 1.15;
                if shadow_m > height_m && shadow_m <= 60.0 && max_shadow_px >= 3 {
                    (height_m * 0.45 + shadow_m * 0.55).max(height_m)
                } else {
                    height_m
                }
            } else {
                height_m
            }
        } else {
            height_m
        };

        let kit = select_kit(&cfg.buildings.preset, b, area_m2, height_m, mid_lat, mid_lon);

        // Intern all modular block parts for this building's architectural kit
        let plinth_id = if cfg.palette.override_osm_materials && cfg.palette.plinth_block != "auto" {
            world.intern_block(&cfg.palette.plinth_block)
        } else {
            world.intern_block(kit.plinth)
        };
        let pilaster_id = world.intern_block(kit.pilaster);
        let belt_id = world.intern_block(kit.belt_course);
        let cornice_id = world.intern_block(kit.cornice);
        let wall_accent_id = world.intern_block(kit.wall_accent);
        let roof_trim_id = world.intern_block(kit.roof_trim);
        let balcony_slab_id = world.intern_block(kit.balcony_slab);
        let balcony_rail_id = world.intern_block(kit.balcony_rail);
        let awning_id = world.intern_block(kit.awning);
        let sill_slab_id = world.intern_block(kit.sill_slab);
        let floor_id = if cfg.palette.override_osm_materials && cfg.palette.floor_block != "auto" {
            world.intern_block(&cfg.palette.floor_block)
        } else {
            world.intern_block(kit.floor)
        };
        let light_id = world.intern_block(kit.light);

        // Multi-color recoloring & per-building shade variation!
        let scheme_override = color_scheme_palettes(&cfg.buildings.color_scheme);
        let wall_choices = scheme_override.map(|(wp, _)| wp).unwrap_or(kit.wall_palette);
        let roof_choices = scheme_override.map(|(_, rp)| rp).unwrap_or(kit.roof_palette);
        let wall_pick = if cfg.buildings.color_variation && !wall_choices.is_empty() {
            wall_choices[(hash2d(b.id as i32, (b.id >> 16) as i32, cfg.seed) as usize) % wall_choices.len()]
        } else {
            wall_choices.first().copied().unwrap_or(kit.wall)
        };
        let roof_pick = if cfg.buildings.color_variation && !roof_choices.is_empty() {
            roof_choices[(hash2d((b.id + 17) as i32, (b.id >> 8) as i32, cfg.seed) as usize) % roof_choices.len()]
        } else {
            roof_choices.first().copied().unwrap_or(kit.roof)
        };

        // Wall & Roof priority: 1) palette override, 2) explicit recolor scheme, 3) OSM tags (if enabled), 4) preset multi-color pick
        let wall_name: &str = if cfg.palette.override_osm_materials
            && cfg.palette.wall_block != "auto"
            && !cfg.palette.wall_block.is_empty()
        {
            cfg.palette.wall_block.as_str()
        } else if scheme_override.is_some() {
            wall_pick
        } else if custom_preset_forced && !cfg.buildings.use_osm_colors {
            wall_pick
        } else if b.material.is_some() || b.color.is_some() {
            wall_block_from_osm(
                if cfg.buildings.use_osm_materials { b.material.as_deref() } else { None },
                if cfg.buildings.use_osm_colors { b.color.as_deref() } else { None },
                b.id,
            )
        } else if cfg.palette.wall_block != "auto" && !cfg.palette.wall_block.is_empty() {
            cfg.palette.wall_block.as_str()
        } else {
            wall_pick
        };

        let roof_name: &str = if cfg.palette.override_osm_materials
            && cfg.palette.roof_block != "auto"
            && !cfg.palette.roof_block.is_empty()
        {
            cfg.palette.roof_block.as_str()
        } else if scheme_override.is_some() {
            roof_pick
        } else if custom_preset_forced && !cfg.buildings.use_osm_colors {
            roof_pick
        } else if b.roof_material.is_some() || b.roof_color.is_some() {
            roof_block_from_osm(
                if cfg.buildings.use_osm_materials { b.roof_material.as_deref() } else { None },
                if cfg.buildings.use_osm_colors { b.roof_color.as_deref() } else { None },
                b.id.wrapping_add(7),
            )
        } else if cfg.palette.roof_block != "auto" && !cfg.palette.roof_block.is_empty() {
            cfg.palette.roof_block.as_str()
        } else {
            roof_pick
        };

        let wall_id = world.intern_block(wall_name);
        let roof_id = world.intern_block(roof_name);

        let win_id = if cfg.palette.override_osm_materials && cfg.palette.window_block != "auto" {
            world.intern_block(&cfg.palette.window_block)
        } else {
            world.intern_block(kit.window)
        };
        let win_tall_id = if cfg.palette.override_osm_materials && cfg.palette.window_block != "auto" {
            win_id
        } else {
            world.intern_block(kit.window_tall)
        };

        // Guarantee comfortable 3-block clear ceiling height (1 floor block + 3 air blocks = level_h 4)
        let raw_level_h = (floor_h_m / scale).round().clamp(3.0, 7.0) as i32;
        let level_h = if cfg.buildings.interiors {
            raw_level_h.max(4)
        } else {
            raw_level_h
        };
        let min_wall_for_room = if cfg.buildings.interiors { 4.0 } else { 3.0 };
        // Gently preserve realistic vertical story height on 1:2..1:6 maps so 5-9 floor buildings
        // don't get crushed down to 2 floors!
        let bldg_vert_div = if scale > 1.25 {
            scale.powf(0.62)
        } else {
            scale
        };
        let raw_wall_h = ((height_m * cfg.buildings.height_multiplier) / bldg_vert_div)
            .round()
            .clamp(min_wall_for_room, 180.0) as i32;
        // Quantize wall_h to an exact multiple of level_h when interiors are enabled so ZERO buildings
        // ever get a 1-2 block hollow partial-attic cavity trapped between the top ceiling and the roof!
        let wall_h = if cfg.buildings.interiors {
            let n_fl = ((raw_wall_h as f64) / (level_h as f64)).round().clamp(1.0, 45.0) as i32;
            (n_fl * level_h).clamp(level_h, 180)
        } else {
            raw_wall_h
        };

        let min_h_effective = if b.min_height_m > 0.1 {
            b.min_height_m
        } else {
            b.min_level as f64 * floor_h_m
        };
        let min_y_off = ((min_h_effective / scale).round() as i32).max(0);
        let start_y = base_y + 1 + min_y_off;
        let top_y = (start_y + wall_h - 1).min(308);

        let resolved_roof = infer_roof_shape(b, area_m2, &cfg.palette.default_roof_style, kit.default_roof);
        let is_windowless = matches!(
            b.building_type.as_str(),
            "garage"
                | "garages"
                | "shed"
                | "silo"
                | "bunker"
                | "transformer"
                | "substation"
                | "transformer_tower"
                | "utility"
                | "service"
        );
        let is_transformer_box = matches!(
            b.building_type.as_str(),
            "transformer" | "substation" | "transformer_tower" | "utility" | "service"
        );
        // NEVER convert a residential house/apartment/school/hospital into a full ground-floor supermarket
        // just because a small shop/ATM/pharmacy POI pin sits inside its polygon!
        let is_residential_or_civic = matches!(
            b.building_type.as_str(),
            "house"
                | "detached"
                | "semidetached_house"
                | "bungalow"
                | "apartments"
                | "residential"
                | "dormitory"
                | "school"
                | "kindergarten"
                | "hospital"
                | "clinic"
                | "church"
                | "cathedral"
                | "chapel"
                | "garage"
                | "garages"
                | "shed"
                | "barn"
                | "warehouse"
                | "transformer"
                | "substation"
                | "transformer_tower"
                | "utility"
                | "service"
        );
        let is_retail = matches!(
            b.building_type.as_str(),
            "retail" | "commercial" | "mall" | "supermarket" | "shop" | "kiosk" | "store"
        ) || (!is_residential_or_civic && is_poi_retail && area_m2 < 460.0);
        let _ = is_transformer_box;
        let shop_cat = matched_cat.as_deref().unwrap_or(effective_btype);
        let is_cafe_like = matches!(shop_cat, "cafe" | "restaurant" | "fast_food" | "bakery" | "bar" | "pub" | "coffee");
        let is_pharmacy = shop_cat == "pharmacy";
        let is_bank = matches!(shop_cat, "bank" | "atm");

        // Branded striped storefront awning & shop interior block palette!
        let (shop_awn_a_name, shop_awn_b_name) = if is_pharmacy {
            ("minecraft:lime_wool", "minecraft:white_wool")
        } else if is_cafe_like {
            ("minecraft:orange_wool", "minecraft:white_wool")
        } else if is_bank {
            ("minecraft:blue_wool", "minecraft:white_wool")
        } else if matches!(shop_cat, "supermarket" | "convenience" | "grocery" | "mall" | "butcher") {
            ("minecraft:red_wool", "minecraft:white_wool")
        } else {
            ("minecraft:cyan_wool", "minecraft:white_wool")
        };
        let shop_awn_a_id = world.intern_block(shop_awn_a_name);
        let shop_awn_b_id = world.intern_block(shop_awn_b_name);
        let shop_tile_a_id = world.intern_block(if is_cafe_like {
            "minecraft:oak_planks"
        } else if is_bank {
            "minecraft:smooth_quartz"
        } else {
            "minecraft:white_concrete"
        });
        let shop_tile_b_id = world.intern_block(if is_pharmacy {
            "minecraft:lime_terracotta"
        } else if is_cafe_like {
            "minecraft:spruce_planks"
        } else if is_bank {
            "minecraft:polished_andesite"
        } else {
            "minecraft:light_gray_concrete"
        });
        let shop_counter_id = world.intern_block(if is_cafe_like {
            "minecraft:spruce_planks"
        } else {
            "minecraft:smooth_stone"
        });
        let shop_goods_ids = [
            world.intern_block("minecraft:bookshelf"),
            world.intern_block("minecraft:orange_terracotta"),
            world.intern_block("minecraft:lime_terracotta"),
            world.intern_block("minecraft:yellow_terracotta"),
            world.intern_block("minecraft:light_blue_terracotta"),
            world.intern_block("minecraft:barrel"),
        ];
        let is_tall_tower = wall_h >= 20;
        let modular = cfg.buildings.modular_facades;

        // Footprint lookup mask
        let fw = (x1 - x0 + 1) as usize;
        let fl = (z1 - z0 + 1) as usize;
        let mut inside = vec![false; fw * fl];
        for &(x, z) in &footprint {
            inside[(z - z0) as usize * fw + (x - x0) as usize] = true;
        }
        let is_in = |x: i32, z: i32| -> bool {
            if x < x0 || x > x1 || z < z0 || z > z1 {
                return false;
            }
            inside[(z - z0) as usize * fw + (x - x0) as usize]
        };
        let is_interior_col = |x: i32, z: i32| -> bool {
            is_in(x, z) && is_in(x - 1, z) && is_in(x + 1, z) && is_in(x, z - 1) && is_in(x, z + 1)
        };

        let cx = (x0 + x1) / 2;
        let cx_f = (x0 + x1) as f64 * 0.5;
        let cz_f = (z0 + z1) as f64 * 0.5;
        let half_span_x = ((x1 - x0) as f64 * 0.5).max(1.0);
        let half_span_z = ((z1 - z0) as f64 * 0.5).max(1.0);

        // Precompute Chamfer Distance Transform (medial-axis skeleton!) + PCA principal orientation
        // so L-shaped, U-shaped, T-shaped, courtyard & 45°-rotated buildings get TRUE symmetric
        // architectural hipped & angled gabled roofs with ZERO wall-to-roof gaps!
        let mut dt_grid = vec![0.0f32; fw * fl];
        for lz in 0..fl {
            for lx in 0..fw {
                let wx = x0 + lx as i32;
                let wz = z0 + lz as i32;
                let idx = lz * fw + lx;
                if !inside[idx] {
                    dt_grid[idx] = 0.0;
                } else {
                    let edge8 = !is_in(wx - 1, wz)
                        || !is_in(wx + 1, wz)
                        || !is_in(wx, wz - 1)
                        || !is_in(wx, wz + 1)
                        || !is_in(wx - 1, wz - 1)
                        || !is_in(wx + 1, wz - 1)
                        || !is_in(wx - 1, wz + 1)
                        || !is_in(wx + 1, wz + 1);
                    dt_grid[idx] = if edge8 { 0.0 } else { 1_000_000.0 };
                }
            }
        }
        for lz in 0..fl {
            for lx in 0..fw {
                let idx = lz * fw + lx;
                let mut best = dt_grid[idx];
                if best == 0.0 {
                    continue;
                }
                if lx > 0 {
                    best = best.min(dt_grid[idx - 1] + 1.0);
                }
                if lz > 0 {
                    best = best.min(dt_grid[idx - fw] + 1.0);
                    if lx > 0 {
                        best = best.min(dt_grid[idx - fw - 1] + 1.4142);
                    }
                    if lx + 1 < fw {
                        best = best.min(dt_grid[idx - fw + 1] + 1.4142);
                    }
                }
                dt_grid[idx] = best;
            }
        }
        let mut max_dt = 1.0f32;
        for lz in (0..fl).rev() {
            for lx in (0..fw).rev() {
                let idx = lz * fw + lx;
                let mut best = dt_grid[idx];
                if best > 0.0 {
                    if lx + 1 < fw {
                        best = best.min(dt_grid[idx + 1] + 1.0);
                    }
                    if lz + 1 < fl {
                        best = best.min(dt_grid[idx + fw] + 1.0);
                        if lx + 1 < fw {
                            best = best.min(dt_grid[idx + fw + 1] + 1.4142);
                        }
                        if lx > 0 {
                            best = best.min(dt_grid[idx + fw - 1] + 1.4142);
                        }
                    }
                    dt_grid[idx] = best;
                    if best > max_dt {
                        max_dt = best;
                    }
                }
            }
        }

        let fp_n = footprint.len().max(1) as f64;
        let pca_cx = footprint.iter().map(|&(px, _)| px as f64).sum::<f64>() / fp_n;
        let pca_cz = footprint.iter().map(|&(_, pz)| pz as f64).sum::<f64>() / fp_n;
        let mut cov_xx = 0.0f64;
        let mut cov_zz = 0.0f64;
        let mut cov_xz = 0.0f64;
        for &(px, pz) in &footprint {
            let dxp = px as f64 - pca_cx;
            let dzp = pz as f64 - pca_cz;
            cov_xx += dxp * dxp;
            cov_zz += dzp * dzp;
            cov_xz += dxp * dzp;
        }
        let pca_theta = 0.5 * (2.0 * cov_xz).atan2(cov_xx - cov_zz);
        let pca_ux = pca_theta.cos();
        let pca_uz = pca_theta.sin();
        let pca_nx = -pca_uz;
        let pca_nz = pca_ux;
        let mut pca_hu = 1.0f64;
        let mut pca_hv = 1.0f64;
        for &(px, pz) in &footprint {
            let dxp = px as f64 - pca_cx;
            let dzp = pz as f64 - pca_cz;
            pca_hu = pca_hu.max((dxp * pca_ux + dzp * pca_uz).abs());
            pca_hv = pca_hv.max((dxp * pca_nx + dzp * pca_nz).abs());
        }
        let obb_solidity = fp_n / ((2.0 * pca_hu + 1.0) * (2.0 * pca_hv + 1.0)).max(1.0);
        let is_compact_rect_roof = obb_solidity >= 0.68 && b.holes.is_empty();

        let is_straight_wall = |px: i32, pz: i32, dnx: i32, dnz: i32| -> bool {
            let tx = -dnz;
            let tz = dnx;
            is_in(px, pz)
                && !is_in(px + dnx, pz + dnz)
                && is_in(px - dnx, pz - dnz)
                && is_in(px + tx, pz + tz)
                && is_in(px - tx, pz - tz)
        };

        // Multi-tier street-facing entrance door placement!
        // Tier 1: strict clean straight wall flanked by straight walls (best visual quality).
        // Tier 2: relaxed fallback for rotated/angled/L-shaped/small houses (never leaves buildings doorless!).
        // Tier 3: last-resort exterior edge facing nearest road with clear interior neighbor.
        let is_passable_flora = |w: &VoxelWorld, px: i32, py: i32, pz: i32| -> bool {
            if !w.in_bounds(px, py, pz) {
                return false;
            }
            let id = w.get_block_id(px, py, pz);
            if id == 0 {
                return true;
            }
            let raw = w.block_name(id);
            let nm = raw.split('[').next().unwrap_or(raw);
            nm == "minecraft:short_grass"
                || nm == "minecraft:grass"
                || nm == "minecraft:tall_grass"
                || nm == "minecraft:fern"
                || nm == "minecraft:large_fern"
                || nm == "minecraft:poppy"
                || nm == "minecraft:dandelion"
                || nm == "minecraft:cornflower"
                || nm == "minecraft:oxeye_daisy"
                || nm == "minecraft:azure_bluet"
                || nm == "minecraft:allium"
                || nm == "minecraft:snow"
                || nm.ends_with("_leaves")
        };

        // Collect real OSM entrance / подъезд nodes belonging to this building!
        let ent_pad = (5.0 / scale).max(2.5);
        let real_entrances: Vec<&crate::sources::osm::OsmEntrance> = osm
            .entrances
            .iter()
            .filter(|e| {
                e.x >= min_x - ent_pad
                    && e.x <= max_x + ent_pad
                    && e.z >= min_z - ent_pad
                    && e.z <= max_z + ent_pad
            })
            .collect();

        let mut door_pos: Option<(i32, i32)> = None;
        let mut extra_door_positions: Vec<(i32, i32)> = Vec::new();
        if cfg.buildings.doors && footprint.len() >= 5 {
            let mut best_tier1 = f64::MAX;
            let mut tier1_pos: Option<(i32, i32)> = None;
            let mut best_tier2 = f64::MAX;
            let mut tier2_pos: Option<(i32, i32)> = None;
            let mut best_tier3 = f64::MAX;
            let mut tier3_pos: Option<(i32, i32)> = None;

            for &(x, z) in &footprint {
                let ow = !is_in(x - 1, z);
                let oe = !is_in(x + 1, z);
                let on = !is_in(x, z - 1);
                let os = !is_in(x, z + 1);
                let edge_cnt = ow as u8 + oe as u8 + on as u8 + os as u8;
                if edge_cnt == 0 {
                    continue;
                }
                let (dnx, dnz) = if os {
                    (0, 1)
                } else if on {
                    (0, -1)
                } else if oe {
                    (1, 0)
                } else {
                    (-1, 0)
                };
                let ox = x + dnx;
                let oz = z + dnz;
                if !world.in_bounds_xz(ox, oz) {
                    continue;
                }
                let out_sy = world.get_surface_y(ox, oz);
                let out_ground = world.block_name(world.get_block_id(ox, out_sy, oz));
                if out_ground.contains("water") {
                    continue;
                }
                let ix = x - dnx;
                let iz = z - dnz;
                if !is_in(ix, iz) {
                    continue;
                }

                let out_clear = is_passable_flora(world, ox, start_y + 1, oz)
                    && is_passable_flora(world, ox, start_y + 2, oz);

                let dist_score = if !real_entrances.is_empty() {
                    // Strongly snap the main entrance door & подъезд to the REAL OSM entrance node!
                    let min_ent_d = real_entrances
                        .iter()
                        .map(|e| ((e.x - x as f64 - 0.5).powi(2) + (e.z - z as f64 - 0.5).powi(2)).sqrt())
                        .fold(f64::MAX, f64::min);
                    min_ent_d * 2.5 - 5000.0
                } else if !road_pts.is_empty() {
                    let mut min_d2 = f64::MAX;
                    for &(rx, rz) in &road_pts {
                        let d2 = (rx - ox as f64).powi(2) + (rz - oz as f64).powi(2);
                        if d2 < min_d2 {
                            min_d2 = d2;
                        }
                    }
                    min_d2.sqrt()
                } else {
                    (((x - cx) as f64).powi(2) + ((z - z1) as f64).powi(2)).sqrt()
                };

                let mut interior_depth = 0i32;
                for kd in 1..=7 {
                    if is_in(x - dnx * kd, z - dnz * kd) {
                        interior_depth += 1;
                    } else {
                        break;
                    }
                }
                let depth_bonus = if !is_retail && wall_h >= level_h * 2 && interior_depth < 5 {
                    (5 - interior_depth) as f64 * 14.0
                } else {
                    0.0
                };
                let height_diff = (out_sy - base_y).abs() as f64 * 4.5;
                let o2x = ox + dnx;
                let o2z = oz + dnz;
                let tight_wall_penalty = if world.in_bounds_xz(o2x, o2z)
                    && !is_passable_flora(world, o2x, start_y + 1, o2z)
                {
                    40.0
                } else {
                    0.0
                };
                let base_score = dist_score + height_diff + tight_wall_penalty + depth_bonus;

                // Tier 3: any exterior wall cell with interior behind & non-water outside (last resort for tiny/diagonal houses)
                if out_clear && base_score < best_tier3 {
                    best_tier3 = base_score;
                    tier3_pos = Some((x, z));
                }

                if edge_cnt != 1 || !out_clear {
                    continue;
                }
                let tx = -dnz;
                let tz = dnx;
                let has_both_flanks = is_in(x + tx, z + tz) && is_in(x - tx, z - tz);
                let left_straight = has_both_flanks && is_straight_wall(x + tx, z + tz, dnx, dnz);
                let right_straight = has_both_flanks && is_straight_wall(x - tx, z - tz, dnx, dnz);

                // Tier 2: clean straight edge cell (even on rotated/small buildings with stepped flanks!)
                let t2_penalty = match (left_straight, right_straight) {
                    (true, true) => 0.0,
                    (true, false) | (false, true) => 60.0,
                    (false, false) => 120.0,
                };
                if base_score + t2_penalty < best_tier2 {
                    best_tier2 = base_score + t2_penalty;
                    tier2_pos = Some((x, z));
                }

                // Tier 1: ideal strict door on long straight wall flanked on both sides
                if footprint.len() >= 12
                    && has_both_flanks
                    && (left_straight && right_straight || footprint.len() < 24)
                    && (is_interior_col(ix, iz) || footprint.len() < 20)
                {
                    let flank_penalty = match (left_straight, right_straight) {
                        (true, true) => 0.0,
                        (true, false) | (false, true) => 120.0,
                        (false, false) => 300.0,
                    };
                    if base_score + flank_penalty < best_tier1 {
                        best_tier1 = base_score + flank_penalty;
                        tier1_pos = Some((x, z));
                    }
                }
            }

            door_pos = tier1_pos.or(tier2_pos).or(tier3_pos);

            // For multi-подъезд buildings with multiple real OSM entrance nodes, place ALL real doors!
            if real_entrances.len() >= 2 {
                for ent in real_entrances.iter().take(6) {
                    let mut best_ex: Option<(i32, i32)> = None;
                    let mut best_ed = 6.0f64;
                    for &(x, z) in &footprint {
                        let ow = !is_in(x - 1, z);
                        let oe = !is_in(x + 1, z);
                        let on = !is_in(x, z - 1);
                        let os = !is_in(x, z + 1);
                        if (ow as u8 + oe as u8 + on as u8 + os as u8) != 1 {
                            continue;
                        }
                        if Some((x, z)) == door_pos
                            || door_pos.map_or(false, |(pdx, pdz)| (pdx - x).abs() + (pdz - z).abs() < 8)
                            || extra_door_positions
                                .iter()
                                .any(|&(px, pz)| (px - x).abs() + (pz - z).abs() < 6)
                        {
                            continue;
                        }
                        let d = ((ent.x - x as f64 - 0.5).powi(2) + (ent.z - z as f64 - 0.5).powi(2)).sqrt();
                        if d < best_ed {
                            best_ed = d;
                            best_ex = Some((x, z));
                        }
                    }
                    if let Some(pos) = best_ex {
                        extra_door_positions.push(pos);
                    }
                }
            }
        }

        // Grand double-wide entrance on large buildings (area >= 260 m²)
        let is_grand_entrance = area_m2 >= 260.0;
        let second_door_pos: Option<(i32, i32)> = if is_grand_entrance {
            door_pos.and_then(|(dx, dz)| {
                let ow = !is_in(dx - 1, dz);
                let oe = !is_in(dx + 1, dz);
                let on = !is_in(dx, dz - 1);
                let os = !is_in(dx, dz + 1);
                let (cand_x, cand_z) = if on || os { (dx + 1, dz) } else { (dx, dz + 1) };
                let (dnx, dnz) = if os { (0, 1) } else if on { (0, -1) } else if oe { (1, 0) } else { (-1, 0) };
                let tx = -dnz;
                let tz = dnx;
                let cox = cand_x + dnx;
                let coz = cand_z + dnz;
                let cix = cand_x - dnx;
                let ciz = cand_z - dnz;
                let cand_same_face = is_straight_wall(cand_x, cand_z, dnx, dnz);
                let cand_is_corner = (!is_in(cand_x - 1, cand_z) || !is_in(cand_x + 1, cand_z))
                    && (!is_in(cand_x, cand_z - 1) || !is_in(cand_x, cand_z + 1));
                let primary_is_corner = (ow || oe) && (on || os);
                if cand_same_face
                    && !cand_is_corner
                    && !primary_is_corner
                    && is_straight_wall(cand_x + tx, cand_z + tz, dnx, dnz)
                    && is_straight_wall(dx - tx, dz - tz, dnx, dnz)
                    && is_in(cix, ciz)
                    && world.in_bounds_xz(cox, coz)
                    && is_passable_flora(world, cox, start_y + 1, coz)
                    && is_passable_flora(world, cox, start_y + 2, coz)
                    && !(ow && oe)
                {
                    Some((cand_x, cand_z))
                } else {
                    None
                }
            })
        } else {
            None
        };

        let name_lower = matched_name.as_deref().unwrap_or("").to_lowercase();
        let is_school = matches!(
            effective_btype,
            "school" | "kindergarten" | "college" | "university"
        ) || matches!(
            matched_cat.as_deref(),
            Some("school" | "kindergarten" | "college" | "university")
        ) || name_lower.contains("школ")
            || name_lower.contains("гимназ")
            || name_lower.contains("лице")
            || name_lower.contains("колледж")
            || name_lower.contains("техникум");
        let is_church = matches!(
            b.building_type.as_str(),
            "church" | "cathedral" | "chapel"
        ) || matched_cat.as_deref() == Some("place_of_worship")
            || name_lower.contains("церков")
            || name_lower.contains("храм")
            || name_lower.contains("собор")
            || name_lower.contains("часовн")
            || name_lower.contains("church")
            || name_lower.contains("cathedral");

        // Precompute door-anchored ПОДЪЕЗД coordinate frame so the exterior entrance ALWAYS opens straight into the подъезд!
        // Tuple: (pdx, pdz, ix, iz, tx, tz, pod_depth, pod_half, stair_start_d, stair_facing, has_elevator)
        let podjezd_frame: Option<(i32, i32, i32, i32, i32, i32, i32, i32, i32, &'static str, bool)> =
            if !is_retail && !is_church && !is_windowless && wall_h >= level_h * 2 && fw >= 7 && fl >= 7 {
                door_pos.and_then(|(dx, dz)| {
                    let (dnx, dnz) = if !is_in(dx, dz + 1) {
                        (0, 1)
                    } else if !is_in(dx, dz - 1) {
                        (0, -1)
                    } else if !is_in(dx + 1, dz) {
                        (1, 0)
                    } else {
                        (-1, 0)
                    };
                    let ix = -dnx;
                    let iz = -dnz;
                    let tx = -dnz;
                    let tz = dnx;
                    // Measure clear straight interior depth behind entrance door
                    let mut avail_depth = 0i32;
                    for kd in 1..=(level_h + 6) {
                        if is_in(dx + ix * kd, dz + iz * kd) && is_interior_col(dx + ix * kd, dz + iz * kd) {
                            avail_depth = kd;
                        } else {
                            break;
                        }
                    }
                    // Full `level_h` rising steps (e.g. 4 steps for level_h=4) + 1 top landing cell = ZERO jumping at top!
                    // Verify EVERY cell of `[-ph..=ph] x [1..=pd]` is strictly `is_interior_col` so diagonal exterior walls
                    // NEVER clip the top stair landing or slice half an elevator cab off!
                    let stair_steps = level_h.max(3);
                    let mut chosen: Option<(i32, i32, i32)> = None; // (pod_depth, pod_half, stair_start_d)
                    'search_pod: for ph in [2i32, 1i32] {
                        for s_start in [2i32, 1i32] {
                            let pd = s_start + stair_steps;
                            if pd > avail_depth {
                                continue;
                            }
                            let mut all_ok = true;
                            for dd in 1..=pd {
                                for ll in -ph..=ph {
                                    let cx_p = dx + ix * dd + tx * ll;
                                    let cz_p = dz + iz * dd + tz * ll;
                                    if !is_interior_col(cx_p, cz_p) {
                                        all_ok = false;
                                        break;
                                    }
                                }
                                if !all_ok {
                                    break;
                                }
                            }
                            if all_ok {
                                chosen = Some((pd, ph, s_start));
                                break 'search_pod;
                            }
                        }
                    }
                    let (pod_depth, pod_half, stair_start_d) = chosen?;
                    let stair_facing = match (ix, iz) {
                        (0, -1) => "north",
                        (0, 1) => "south",
                        (-1, 0) => "west",
                        _ => "east",
                    };
                    let floors_cnt = (wall_h / level_h).max(1);
                    let has_elevator = floors_cnt >= 4 && pod_half >= 2 && pod_depth >= 5;
                    Some((dx, dz, ix, iz, tx, tz, pod_depth, pod_half, stair_start_d, stair_facing, has_elevator))
                })
            } else {
                None
            };
        let pod_stair_id = podjezd_frame
            .map(|(_, _, _, _, _, _, _, _, _, sf, _)| world.intern_block(&format!("minecraft:stone_brick_stairs[facing={sf},half=bottom]")))
            .unwrap_or_else(|| world.intern_block("minecraft:stone_brick_stairs[facing=south,half=bottom]"));
        let fallback_stair_z_id = world.intern_block("minecraft:oak_stairs[facing=south,half=bottom]");
        let fallback_stair_x_id = world.intern_block("minecraft:oak_stairs[facing=east,half=bottom]");
        let _ = light_id;

        // Compute rooftop exit availability BEFORE the column loop so EVERY multi-story building (>= 3 floors)
        // gets roof access — either continuing straight up the stairs (`rooftop_exit_spec`) OR via a dedicated wooden ladder!
        let est_floors_built = (wall_h / level_h.max(1)).max(1);
        let rooftop_exit_spec: Option<(i32, i32, i32, i32, &'static str)> = if is_full_mode
            && cfg.buildings.interiors
            && est_floors_built >= 3
            && resolved_roof == "flat"
            && !is_church
            && !is_windowless
        {
            podjezd_frame.and_then(|(pdx, pdz, ix, iz, tx, tz, pod_depth, pod_half, stair_start_d, _, _)| {
                let stair_lat = if pod_half >= 2 { -2 } else { -1 };
                let head_d = (stair_start_d + level_h.max(3)).min(pod_depth);
                let hx = pdx + ix * head_d + tx * stair_lat;
                let hz = pdz + iz * head_d + tz * stair_lat;
                if !is_in(hx, hz) || (top_y + 1) + 4 > 316 {
                    return None;
                }
                // Try opening the bulkhead door toward the inner roof first, then forward, then outer side
                let candidates: [(i32, i32, &'static str); 3] = [
                    (
                        tx,
                        tz,
                        match (tx, tz) {
                            (1, 0) => "east",
                            (-1, 0) => "west",
                            (0, 1) => "south",
                            _ => "north",
                        },
                    ),
                    (
                        ix,
                        iz,
                        match (ix, iz) {
                            (1, 0) => "east",
                            (-1, 0) => "west",
                            (0, 1) => "south",
                            _ => "north",
                        },
                    ),
                    (
                        -tx,
                        -tz,
                        match (-tx, -tz) {
                            (1, 0) => "east",
                            (-1, 0) => "west",
                            (0, 1) => "south",
                            _ => "north",
                        },
                    ),
                ];
                for (cdx, cdz, cfacing) in candidates {
                    let dx_r = hx + cdx;
                    let dz_r = hz + cdz;
                    if is_in(dx_r, dz_r) && is_in(dx_r + cdx, dz_r + cdz) {
                        return Some((dx_r, dz_r, cdx, cdz, cfacing));
                    }
                }
                for (cdx, cdz, cfacing) in candidates {
                    let dx_r = hx + cdx;
                    let dz_r = hz + cdz;
                    if is_in(dx_r, dz_r) {
                        return Some((dx_r, dz_r, cdx, cdz, cfacing));
                    }
                }
                None
            })
        } else {
            None
        };
        let has_rooftop_exit = rooftop_exit_spec.is_some();

        // Precompute exact cell(s) directly behind exterior doors (never side-flanks!) so partitions never punch holes beside doors!
        let mut ext_door_inner_cells: Vec<(i32, i32)> = Vec::new();
        for dpos in [door_pos, second_door_pos]
            .into_iter()
            .flatten()
            .chain(extra_door_positions.iter().copied())
        {
            let (dx, dz) = dpos;
            let (dnx, dnz) = if !is_in(dx, dz + 1) {
                (0, 1)
            } else if !is_in(dx, dz - 1) {
                (0, -1)
            } else if !is_in(dx + 1, dz) {
                (1, 0)
            } else {
                (-1, 0)
            };
            ext_door_inner_cells.push((dx - dnx, dz - dnz));
        }

        // Assemble each column from modular facade/roof/interior/detail pieces
        for &(x, z) in &footprint {
            let out_w = !is_in(x - 1, z);
            let out_e = !is_in(x + 1, z);
            let out_n = !is_in(x, z - 1);
            let out_s = !is_in(x, z + 1);
            let is_edge = out_w || out_e || out_n || out_s;
            let is_corner = (out_w || out_e) && (out_n || out_s);
            let is_ns_wall = out_n || out_s;

            // Outward normal for projecting balconies, sills, awnings & door facing
            let (nx, nz, facing) = if out_s {
                (0, 1, "south")
            } else if out_n {
                (0, -1, "north")
            } else if out_e {
                (1, 0, "east")
            } else {
                (-1, 0, "west")
            };

            // 1. Solid foundation ALWAYS down to terrain (eliminates dark black air shadows under walls!)
            if cfg.buildings.foundations {
                let sy = world.get_surface_y(x, z);
                let fill_from = sy.min(base_y);
                for y in fill_from..start_y {
                    world.set_block_id(x, y, z, plinth_id);
                }
            }

            if is_edge {
                let is_small_house = fw <= 7 || fl <= 7 || area_m2 < 72.0;
                let win_step = if kit.curtain_wall || is_small_house {
                    2
                } else {
                    cfg.buildings.window_spacing.max(2) as i32
                };
                let coord_along = if is_ns_wall { x - x0 } else { z - z0 };
                // Intermediate bay divider pilaster ONLY on larger facades (never zebra-stripe tiny wooden cottages!)
                let is_bay_rib = modular && !is_small_house && !is_corner && !is_windowless && (coord_along.rem_euclid(win_step * 2) == 0);
                let is_win_col = !is_corner && !is_bay_rib && (coord_along.rem_euclid(win_step) == 1);
                let is_door_col = !is_corner
                    && (door_pos == Some((x, z))
                        || second_door_pos == Some((x, z))
                        || extra_door_positions.contains(&(x, z)));
                // Enforce solid 1-block wall jambs immediately flanking EVERY exterior door (zero glass gaps touching door frame!)
                let is_door_jamb = !is_door_col
                    && [door_pos, second_door_pos]
                        .into_iter()
                        .flatten()
                        .chain(extra_door_positions.iter().copied())
                        .any(|(dx, dz)| (x - dx).abs() + (z - dz).abs() == 1);
                // Minecraft Java Edition double-door hinge orientation so handles ALWAYS meet in the middle!
                let door_hinge = if second_door_pos.is_some() && (door_pos == Some((x, z)) || second_door_pos == Some((x, z))) {
                    let is_second = second_door_pos == Some((x, z));
                    match (facing, is_second) {
                        ("north", false) | ("east", false) => "left",
                        ("north", true) | ("east", true) => "right",
                        ("south", false) | ("west", false) => "right",
                        _ => "left",
                    }
                } else {
                    "left"
                };

                for y in start_y..=top_y {
                    let rel_y = y - start_y;
                    let floor_idx = rel_y / level_h;
                    let in_floor_y = rel_y % level_h;
                    let is_floor_band = in_floor_y == 0;

                    // Entrance door (wooden, single or grand double-door!) aligned to interior floor level (rel_y == 1..=2) + canopy + lantern + stoop!
                    if is_door_col && (rel_y == 1 || rel_y == 2) {
                        let half = if rel_y == 1 { "lower" } else { "upper" };
                        let door_str = format!(
                            "{}[facing={facing},half={half},hinge={door_hinge}]",
                            kit.door_wood
                        );
                        world.set_block(x, y, z, &door_str);
                        if rel_y == 1 {
                            placed_doors.push((x, y, z, nx, nz, wall_id));
                            let inward_facing = match (nx, nz) {
                                (0, 1) => "north",
                                (0, -1) => "south",
                                (1, 0) => "west",
                                _ => "east",
                            };
                            let stoop_stair_id = world.intern_block(&format!(
                                "minecraft:stone_brick_stairs[facing={inward_facing},half=bottom]"
                            ));
                            let find_ground_y = |w: &VoxelWorld, gx: i32, gz: i32| -> i32 {
                                let base_sy = w.get_surface_y(gx, gz);
                                for yy in ((base_sy - 3).max(-60)..=(base_sy + 2).min(310)).rev() {
                                    let bid = w.get_block_id(gx, yy, gz);
                                    if bid == 0 || is_passable_flora(w, gx, yy, gz) {
                                        continue;
                                    }
                                    let raw_b = w.block_name(bid);
                                    let base_b = raw_b.split('[').next().unwrap_or(raw_b);
                                    if base_b.ends_with("_carpet")
                                        || base_b.ends_with("_door")
                                        || base_b.ends_with("_trapdoor")
                                        || base_b.ends_with("_sign")
                                        || base_b == "minecraft:rail"
                                    {
                                        continue;
                                    }
                                    return yy;
                                }
                                base_sy
                            };
                            let ox = x + nx;
                            let oz = z + nz;
                            let out_sy1 = find_ground_y(world, ox, oz);
                            let p2x = x + nx * 2;
                            let p2z = z + nz * 2;
                            let d2_clear = world.in_bounds_xz(p2x, p2z)
                                && !is_in(p2x, p2z)
                                && {
                                    let g2 = find_ground_y(world, p2x, p2z);
                                    let above_g2 = world.block_name(world.get_block_id(p2x, g2 + 1, p2z));
                                    !world.block_name(world.get_block_id(p2x, g2, p2z)).contains("water")
                                        && !above_g2.starts_with("minecraft:rail")
                                        && is_passable_flora(world, p2x, (g2 + 1).max(start_y), p2z)
                                        && is_passable_flora(world, p2x, (g2 + 2).max(start_y + 1), p2z)
                                };

                            if out_sy1 >= start_y {
                                // Street ground is already flush or higher than threshold: carve clean level entry!
                                world.set_block_id(ox, start_y, oz, plinth_id);
                                for cy_clear in (start_y + 1)..=(out_sy1.max(start_y) + 2) {
                                    world.set_block_id(ox, cy_clear, oz, air_id);
                                }
                            } else if !d2_clear {
                                // Tight 1-block alley: place the stair right at d=1 so player steps straight through the door without jumping!
                                for sy_fill in out_sy1..start_y {
                                    world.set_block_id(ox, sy_fill, oz, plinth_id);
                                }
                                world.set_block_id(ox, start_y, oz, stoop_stair_id);
                                world.set_block_id(ox, start_y + 1, oz, air_id);
                                world.set_block_id(ox, start_y + 2, oz, air_id);
                            } else {
                                // Build solid porch block at d=1 + full walkable stone-brick staircase down to ground (ZERO jump!)
                                for sy_fill in out_sy1..=start_y {
                                    world.set_block_id(ox, sy_fill, oz, plinth_id);
                                }
                                world.set_block_id(ox, start_y + 1, oz, air_id);
                                world.set_block_id(ox, start_y + 2, oz, air_id);
                                let mut step_y = start_y;
                                for s in 1..=6i32 {
                                    let sx_p = x + nx * (1 + s);
                                    let sz_p = z + nz * (1 + s);
                                    if !world.in_bounds_xz(sx_p, sz_p) || is_in(sx_p, sz_p) {
                                        break;
                                    }
                                    let g_y = find_ground_y(world, sx_p, sz_p);
                                    if world.block_name(world.get_block_id(sx_p, g_y, sz_p)).contains("water") {
                                        break;
                                    }
                                    if !is_passable_flora(world, sx_p, step_y + 1, sz_p) {
                                        break;
                                    }
                                    if g_y >= step_y {
                                        break;
                                    }
                                    for fy in g_y..step_y {
                                        world.set_block_id(sx_p, fy, sz_p, plinth_id);
                                    }
                                    world.set_block_id(sx_p, step_y, sz_p, stoop_stair_id);
                                    world.set_block_id(sx_p, step_y + 1, sz_p, air_id);
                                    world.set_block_id(sx_p, step_y + 2, sz_p, air_id);
                                    // Check if next cell's ground is already within auto-step of this stair's base (step_y - 1)
                                    let nx_p = x + nx * (2 + s);
                                    let nz_p = z + nz * (2 + s);
                                    if world.in_bounds_xz(nx_p, nz_p) {
                                        let g_next = find_ground_y(world, nx_p, nz_p);
                                        if g_next >= step_y - 1 {
                                            break;
                                        }
                                    }
                                    step_y -= 1;
                                }
                            }
                        }
                        if cfg.buildings.awnings_balconies && rel_y == 2 {
                            set_if_air(world, x + nx, start_y + 3, z + nz, awning_id);
                            set_if_air(world, x + nx - nz, start_y + 3, z + nz + nx, awning_id);
                            set_if_air(world, x + nx + nz, start_y + 3, z + nz - nx, awning_id);
                            if door_pos == Some((x, z)) {
                                set_if_air(world, x + nx - nz, start_y + 4, z + nz + nx, lantern_id);
                            } else {
                                set_if_air(world, x + nx + nz, start_y + 4, z + nz - nx, lantern_id);
                            }
                        }
                        continue;
                    }

                    // Solid door header lintel directly above door & solid flanking wall jambs (NO gaps or glass touching door edges!)
                    if !is_corner && ((is_door_col && rel_y == 3) || (is_door_jamb && rel_y >= 1 && rel_y <= 3)) {
                        world.set_block_id(x, y, z, if is_door_col { cornice_id } else { wall_id });
                        continue;
                    }

                    // 2. Structural Corner Pilasters
                    if modular && is_corner && wall_h >= 4 {
                        world.set_block_id(
                            x,
                            y,
                            z,
                            if rel_y == 0 {
                                plinth_id
                            } else if y == top_y {
                                cornice_id
                            } else {
                                pilaster_id
                            },
                        );
                        continue;
                    }

                    // 3. Ground-floor Rusticated Plinth / Storefront
                    if rel_y == 0 && wall_h >= 4 && !is_retail {
                        world.set_block_id(x, y, z, plinth_id);
                        continue;
                    }

                    // 4. Roofline Cornice & Glow Crown on Modern/Cyber towers
                    if modular && y == top_y && wall_h >= 6 {
                        if kit.accent_glow && is_tall_tower && is_win_col {
                            world.set_block_id(x, y, z, sea_lantern_id);
                        } else {
                            world.set_block_id(x, y, z, cornice_id);
                        }
                        continue;
                    }

                    // 5. Horizontal Belt Course / Timber Frame Beam between floors (skip clutter on tiny 1-story houses!)
                    if modular && !is_small_house && is_floor_band && rel_y > 0 {
                        world.set_block_id(
                            x,
                            y,
                            z,
                            if kit.timber_frame { pilaster_id } else { belt_id },
                        );
                        continue;
                    }

                    // 6. Vertical Bay Divider Rib / Accent Strip
                    if is_bay_rib && (kit.timber_frame || kit.curtain_wall || (wall_h >= 10 && coord_along.rem_euclid(win_step * 3) == 0)) {
                        world.set_block_id(
                            x,
                            y,
                            z,
                            if kit.timber_frame { pilaster_id } else { wall_accent_id },
                        );
                        continue;
                    }

                    // 7. Window Glazing Module (NO windows on the last/top floor so windows NEVER open onto empty roof space!)
                    let total_floors_bldg = (wall_h / level_h.max(1)).max(1);
                    let is_top_floor = total_floors_bldg >= 2 && floor_idx >= total_floors_bldg - 1;
                    let in_window_row = if level_h >= 4 {
                        in_floor_y >= 1 && in_floor_y <= (level_h - 2)
                    } else {
                        in_floor_y == 1
                    };
                    let ground_storefront = is_retail && floor_idx == 0 && !is_corner && !is_door_jamb && in_floor_y >= 1;
                    // Keep exterior wall directly behind an elevator shaft solid (no glass windows inside elevator shafts!)
                    let behind_elev_ext = podjezd_frame
                        .map(|(pdx, pdz, ix, iz, tx, tz, _, pod_half, _, _, has_elev)| {
                            if !has_elev {
                                return false;
                            }
                            let d_e = (x - pdx) * ix + (z - pdz) * iz;
                            let l_e = (x - pdx) * tx + (z - pdz) * tz;
                            l_e == pod_half + 1 && d_e >= 2 && d_e <= 5
                        })
                        .unwrap_or(false);
                    let use_glass = cfg.buildings.windows
                        && !is_windowless
                        && !behind_elev_ext
                        && !is_top_floor
                        && !(is_door_jamb && rel_y <= 3)
                        && rel_y >= 1
                        && rel_y < wall_h - 1
                        && ((is_win_col && in_window_row) || ground_storefront);

                    if use_glass {
                        world.set_block_id(
                            x,
                            y,
                            z,
                            if floor_idx == 0 || is_tall_tower { win_tall_id } else { win_id },
                        );
                        // Exterior projecting window sill ONLY above ground level (no goofy slabs sticking out at ground feet!)
                        if cfg.buildings.awnings_balconies
                            && kit.has_sills
                            && in_floor_y == 1
                            && !is_door_col
                            && (floor_idx > 0 || y - 1 > start_y + 1)
                        {
                            if floor_idx == 1 && kit.timber_frame && hash2d(x, z, b.id) % 3 == 0 {
                                set_if_air(world, x + nx, y - 1, z + nz, planter_moss_id);
                                set_if_air(world, x + nx, y, z + nz, planter_flower_id);
                            } else {
                                set_if_air(world, x + nx, y - 1, z + nz, sill_slab_id);
                            }
                        }
                    } else {
                        world.set_block_id(x, y, z, wall_id);
                    }
                }

                // Continuous branded striped storefront awning across the entire ground-floor shop facade (works on 1-story shops too!)
                if is_retail && cfg.buildings.awnings_balconies && !is_corner {
                    let awn_y = (start_y + level_h - 1).min(top_y);
                    let stripe = if coord_along.rem_euclid(2) == 0 {
                        shop_awn_a_id
                    } else {
                        shop_awn_b_id
                    };
                    set_if_air(world, x + nx, awn_y, z + nz, stripe);
                }

                // 8. Real Walkable Projecting Balconies on select upper-floor residential apartments (with door out!)
                if cfg.buildings.awnings_balconies
                    && kit.has_balconies
                    && !is_corner
                    && !is_windowless
                    && !is_retail
                    && !is_school
                    && !is_church
                    && !is_door_col
                    && wall_h >= level_h * 2
                    && (coord_along.rem_euclid(win_step * 3) == 1)
                    && (hash2d(x, z, b.id) % 3 != 0)
                {
                    let total_fl = (wall_h / level_h.max(1)).max(1);
                    let tx = -nz;
                    let tz = nx;
                    for fl_i in 1..total_fl {
                        let fl_y = start_y + fl_i * level_h;
                        if fl_y + 3 > top_y + 1 {
                            break;
                        }
                        // Only place balcony when outer space is clear and adjacent cells on this straight wall exist
                        let out_x = x + nx;
                        let out_z = z + nz;
                        if !world.in_bounds_xz(out_x, out_z) || is_in(out_x, out_z) {
                            continue;
                        }
                        let is_last_fl = total_fl >= 2 && fl_i >= total_fl - 1;
                        if is_last_fl {
                            continue;
                        }
                        // 3-block wide walkable balcony deck (centered on door at (x, z)) + perimeter fence railings
                        for side in -1i32..=1 {
                            let wx = x + tx * side;
                            let wz = z + tz * side;
                            let bx = wx + nx;
                            let bz = wz + nz;
                            if !world.in_bounds_xz(bx, bz) || is_in(bx, bz) {
                                continue;
                            }
                            set_if_air(world, bx, fl_y, bz, balcony_slab_id);
                            set_if_air(world, bx, fl_y + 1, bz, balcony_rail_id);
                            set_if_air(world, bx, fl_y + 2, bz, air_id);
                        }
                        // Carve a walkable balcony door right from the apartment onto the balcony deck!
                        if !is_door_jamb {
                            let bdoor_lo = format!("{}[facing={facing},half=lower,hinge=left]", kit.door_wood);
                            let bdoor_hi = format!("{}[facing={facing},half=upper,hinge=left]", kit.door_wood);
                            world.set_block(x, fl_y + 1, z, &bdoor_lo);
                            world.set_block(x, fl_y + 2, z, &bdoor_hi);
                            // Keep balcony landing directly outside the door unobstructed so player can step out
                            world.set_block_id(out_x, fl_y + 1, out_z, air_id);
                            world.set_block_id(out_x, fl_y + 2, out_z, air_id);
                            placed_doors.push((x, fl_y + 1, z, nx, nz, wall_id));
                        }
                    }
                }
            } else if cfg.buildings.interiors && is_full_mode {
                // Functional SCHOOL layout (wide corridor + realistic classrooms with framed chalkboards, teacher & student desks!)
                // OR OPEN-PLAN RETAIL SHOP (one unified hall with checkout counters & stocked aisles!)
                // OR DOOR-ANCHORED ПОДЪЕЗД + spacious multi-room apartments with guaranteed interior doorways!
                let rx = x - x0;
                let rz = z - z0;
                let room_span = if is_school { 8 } else { 8 };
                let is_apartment_bldg = !is_school && podjezd_frame.is_some();

                // Protect ONLY the cell(s) directly behind exterior door(s) so partitions never knock out side walls flanking doors!
                let near_ext_door = ext_door_inner_cells.contains(&(x, z));

                // Compute cell coordinates inside the door-anchored подъезд coordinate frame
                let mut is_podjezd_zone = false;
                let mut is_podjezd_wall = false;
                let mut is_pod_stair = false;
                let mut is_pod_stair_clear = false;
                let mut is_pod_stair_rail = false;
                let mut is_pod_mailbox = false;
                let mut is_pod_notice = false;
                let mut is_pod_elevator_wall = false;
                let mut is_pod_elevator_door = false;
                let mut is_pod_elevator_shaft = false;
                let mut is_pod_apt_door = false;
                let mut pod_door_facing: &'static str = "east";
                let mut pod_depth_cur = 0i32;
                let mut pod_lat_cur = 0i32;
                let mut pod_stair_step = 0i32;
                let mut is_party_wall = false;

                if let Some((pdx, pdz, ix, iz, tx, tz, pod_depth, pod_half, stair_start_d, sf, has_elev)) = podjezd_frame {
                    let depth = (x - pdx) * ix + (z - pdz) * iz;
                    let lat = (x - pdx) * tx + (z - pdz) * tz;
                    pod_depth_cur = depth;
                    pod_lat_cur = lat;
                    let has_back_wing = is_interior_col(pdx + ix * (pod_depth + 2), pdz + iz * (pod_depth + 2))
                        && is_interior_col(pdx + ix * (pod_depth + 3), pdz + iz * (pod_depth + 3));

                    if depth >= 1 && depth <= pod_depth && lat.abs() <= pod_half {
                        is_podjezd_zone = true;
                        // Full `level_h` rising steps (steps 0..level_h-2 in room air, final step level_h-1 flush in upper floor slab!)
                        let stair_lat = if pod_half >= 2 { -2 } else { -1 };
                        let stair_steps = level_h.max(3);
                        let stair_end_d = (stair_start_d + stair_steps).min(pod_depth);
                        if lat == stair_lat && depth >= stair_start_d && depth < stair_end_d {
                            is_pod_stair = true;
                            pod_stair_step = depth - stair_start_d;
                        } else if lat == stair_lat && (depth == stair_start_d - 1 || depth == stair_end_d) {
                            is_pod_stair_clear = true;
                        }
                        // Safety railing ONLY on wide 5-block lobbies, never blocking entrance, elevator, or apt doors!
                        if pod_half >= 2
                            && lat == stair_lat + 1
                            && depth >= stair_start_d + 1
                            && depth < stair_end_d - 1
                        {
                            is_pod_stair_rail = true;
                        }
                        // Complete 4-sided enclosed elevator cab + shaft on the right side of 5-wide lobbies!
                        // Cab interior: lat == pod_half, depth == 3..=4
                        // Enclosing front/side/back frame walls: (lat == pod_half - 1, depth == 2, 4, 5) & (lat == pod_half, depth == 2, 5)
                        // Doorway: (lat == pod_half - 1, depth == 3)
                        if has_elev && lat == pod_half && (depth == 3 || depth == 4) {
                            is_pod_elevator_shaft = true;
                        } else if has_elev && lat == pod_half - 1 && depth == 3 {
                            is_pod_elevator_door = true;
                            pod_door_facing = match (tx, tz) {
                                (1, 0) => "west",
                                (-1, 0) => "east",
                                (0, 1) => "north",
                                _ => "south",
                            };
                        } else if has_elev
                            && ((lat == pod_half && (depth == 2 || depth == 5))
                                || (lat == pod_half - 1 && (depth == 2 || depth == 4 || depth == 5)))
                        {
                            is_pod_elevator_wall = true;
                        }
                        // Ground-floor mailboxes & bulletin board neatly on the right wall at depth=1 (never blocking elevator!)
                        if lat == pod_half && depth == 1 && !near_ext_door {
                            is_pod_mailbox = true;
                        }
                        if !has_elev && lat == pod_half && depth == 2 && !near_ext_door {
                            is_pod_notice = true;
                        }
                        let _ = sf;
                    } else if (depth >= 1 && depth <= pod_depth && lat.abs() == pod_half + 1)
                        || (depth == pod_depth + 1 && lat.abs() <= pod_half + 1)
                    {
                        // Solid enclosing wall separating подъезд from apartments!
                        is_podjezd_wall = true;
                        // Apartment doors opening straight from подъезд landing into SEPARATE apartments (only if interior room exists beyond!)
                        let side_beyond_ok = if lat > 0 {
                            is_interior_col(x + tx, z + tz)
                        } else {
                            is_interior_col(x - tx, z - tz)
                        };
                        let side_apt_door = lat.abs() == pod_half + 1 && depth == 1 && is_interior_col(x, z) && side_beyond_ok;
                        let back_apt_door = has_back_wing && depth == pod_depth + 1 && lat == 0 && is_interior_col(x, z);
                        if side_apt_door {
                            is_pod_apt_door = true;
                            pod_door_facing = if (lat > 0 && tx != 0) || (lat < 0 && tx == 0) {
                                if tx != 0 { "east" } else { "south" }
                            } else {
                                if tx != 0 { "west" } else { "north" }
                            };
                        } else if back_apt_door {
                            is_pod_apt_door = true;
                            pod_door_facing = match (ix, iz) {
                                (0, -1) => "north",
                                (0, 1) => "south",
                                (-1, 0) => "west",
                                _ => "east",
                            };
                        }
                    } else {
                        // Solid, DOORLESS inter-apartment party walls (глухие межквартирные стены) extending all the way
                        // to exterior walls so Left Apartment, Right Apartment, and Back Apartment NEVER merge into one!
                        if depth <= 0 && lat == 0 {
                            is_party_wall = true;
                        } else if has_back_wing {
                            if depth == pod_depth + 1 && lat.abs() > pod_half + 1 {
                                is_party_wall = true;
                            }
                        } else if depth > pod_depth + 1 && lat == 0 {
                            is_party_wall = true;
                        }
                    }
                }

                // Fallback compact full-step staircase on non-podjezd multi-story houses (verified clear landing on rotated footprints!)
                let small_steps = level_h.max(3);
                let mut small_z_track: Option<(i32, i32)> = None; // (rx_col, rz_start)
                if !is_apartment_bldg && !is_retail && wall_h >= level_h * 2 && fw >= 5 && fl >= (2 + small_steps) as usize {
                    'sz_search: for cand_rx in 2..(fw as i32 - 2) {
                        for cand_rz in 1..=(fl as i32 - small_steps - 2) {
                            if (0..=small_steps).all(|k| {
                                let tx_c = x0 + cand_rx;
                                let tz_c = z0 + cand_rz + k;
                                is_interior_col(tx_c, tz_c) && !ext_door_inner_cells.contains(&(tx_c, tz_c))
                            }) {
                                small_z_track = Some((cand_rx, cand_rz));
                                break 'sz_search;
                            }
                        }
                    }
                }
                let mut small_x_track: Option<(i32, i32)> = None; // (rz_row, rx_start)
                if !is_apartment_bldg && !is_retail && small_z_track.is_none() && wall_h >= level_h * 2 && fl >= 5 && fw >= (2 + small_steps) as usize {
                    'sx_search: for cand_rz in 2..(fl as i32 - 2) {
                        for cand_rx in 1..=(fw as i32 - small_steps - 2) {
                            if (0..=small_steps).all(|k| {
                                let tx_c = x0 + cand_rx + k;
                                let tz_c = z0 + cand_rz;
                                is_interior_col(tx_c, tz_c) && !ext_door_inner_cells.contains(&(tx_c, tz_c))
                            }) {
                                small_x_track = Some((cand_rz, cand_rx));
                                break 'sx_search;
                            }
                        }
                    }
                }
                let is_stair_col = is_pod_stair
                    || small_z_track.map_or(false, |(crx, crz)| rx == crx && rz >= crz && rz < crz + small_steps)
                    || small_x_track.map_or(false, |(crz, crx)| rz == crz && rx >= crx && rx < crx + small_steps);
                let is_stair_clear = is_pod_stair_clear
                    || small_z_track.map_or(false, |(crx, crz)| rx == crx && (rz == crz - 1 || rz == crz + small_steps))
                    || small_x_track.map_or(false, |(crz, crx)| rz == crz && (rx == crx - 1 || rx == crx + small_steps));
                let stair_step = if is_pod_stair {
                    pod_stair_step
                } else if let Some((_, crz)) = small_z_track {
                    rz - crz
                } else if let Some((_, crx)) = small_x_track {
                    rx - crx
                } else {
                    0
                };
                let active_stair_id = if is_pod_stair {
                    pod_stair_id
                } else if small_x_track.is_some() {
                    fallback_stair_x_id
                } else {
                    fallback_stair_z_id
                };

                // Apartment/room partitions OUTSIDE the подъезд zone — keep rooms spacious (no slicing narrow wings into 3x2 boxes!)
                // Ground-floor shops stay ONE open-plan hall with zero partitions!
                let allow_room_partitions = !is_school && !(is_retail);
                let is_part_x = allow_room_partitions
                    && !is_podjezd_zone
                    && !is_podjezd_wall
                    && !is_party_wall
                    && fw >= 14
                    && rx >= 5
                    && rx <= (fw as i32 - 6)
                    && (rx % room_span == 0);
                let is_part_z = allow_room_partitions
                    && !is_podjezd_zone
                    && !is_podjezd_wall
                    && !is_party_wall
                    && fl >= 14
                    && rz >= 5
                    && rz <= (fl as i32 - 6)
                    && (rz % room_span == 0);

                // Every room partition inside the SAME apartment gets a reliable walkable doorway (NEVER sealed 3x2 closets!)
                // Only `is_party_wall` (separating distinct apartments off the подъезд) stays solid and doorless!
                let ew_sides_open = is_interior_col(x - 1, z) && is_interior_col(x + 1, z);
                let ns_sides_open = is_interior_col(x, z - 1) && is_interior_col(x, z + 1);
                let is_part_x_door = allow_room_partitions
                    && !is_party_wall
                    && is_part_x
                    && !is_part_z
                    && (rz % room_span == 3 || rz % room_span == 4)
                    && ew_sides_open;
                let is_part_z_door = allow_room_partitions
                    && !is_party_wall
                    && is_part_z
                    && !is_part_x
                    && (rx % room_span == 3 || rx % room_span == 4)
                    && ns_sides_open;
                let is_interior_doorway = (is_pod_apt_door || is_part_x_door || is_part_z_door) && !near_ext_door;
                let door_axis_facing = if is_pod_apt_door {
                    pod_door_facing
                } else if is_part_x_door {
                    "east"
                } else {
                    "south"
                };
                // Open-plan shops have NO interior walls on floor 0; only upper residential floors get walls!
                let is_partition = ((is_podjezd_wall || is_party_wall) && !is_interior_doorway)
                    || ((is_part_x || is_part_z) && !is_interior_doorway && !near_ext_door);

                // Keep doorway approaches clear of furniture, beds & shelves
                let rlx = rx.rem_euclid(room_span);
                let rlz = rz.rem_euclid(room_span);
                let near_int_door = ((rlx == 1 || rlx == room_span - 1) && rlz == 3)
                    || ((rlz == 1 || rlz == room_span - 1) && rlx == 3);
                let room_id = (rx / room_span) * 31 + (rz / room_span) * 17 + (b.id as i32);

                let total_floors_bldg_int = (wall_h / level_h.max(1)).max(1);
                let floor_builds_stair_up = |f_idx: i32| -> bool {
                    let next_base = (f_idx + 1) * level_h;
                    let next_floor_is_full_room =
                        (f_idx + 1) < total_floors_bldg_int && (next_base + level_h <= top_y - start_y + 1);
                    next_floor_is_full_room
                        || (has_rooftop_exit && is_pod_stair && f_idx == est_floors_built - 1)
                };
                for y in start_y..=top_y {
                    let rel_y = y - start_y;
                    let floor_idx = rel_y / level_h;
                    let in_floor_y = rel_y % level_h;
                    // Partial top/attic slice beneath the roof (fewer than `level_h` blocks tall):
                    // seal the ceiling slab at in_floor_y==0, ZERO rooms/walls/doors/furniture inside the roof!
                    let is_partial_attic = floor_idx >= total_floors_bldg_int
                        || (floor_idx * level_h + level_h > top_y - start_y + 1);

                    if rel_y == 0 || in_floor_y == 0 {
                        // Safe staircase opening ONLY when the floor below actually builds a flight up to this level!
                        // The final step (`stair_step == level_h - 1`) sits right IN the upper floor slab so the player walks
                        // onto the upper landing smoothly with ZERO jumping!
                        if is_stair_col && floor_idx > 0 && floor_builds_stair_up(floor_idx - 1) {
                            if stair_step == level_h.max(3) - 1 {
                                world.set_block_id(x, y, z, active_stair_id);
                            } else {
                                world.set_block_id(x, y, z, air_id);
                            }
                        } else if is_pod_elevator_shaft {
                            // Solid safe elevator cab floor at EVERY level (ZERO lethal death pits!)
                            world.set_block_id(x, y, z, lobby_tile_alt_id);
                        } else if is_pod_elevator_wall || is_pod_elevator_door {
                            world.set_block_id(x, y, z, elevator_frame_id);
                        } else if is_school && !is_partial_attic {
                            let along_x = fw >= fl;
                            let corr_mid = if along_x { fl as i32 / 2 } else { fw as i32 / 2 };
                            let perp = if along_x { rz } else { rx };
                            if (perp - corr_mid).abs() <= 1 {
                                world.set_block_id(
                                    x,
                                    y,
                                    z,
                                    if (x + z) % 2 == 0 { school_corridor_tile_a } else { school_corridor_tile_b },
                                );
                            } else {
                                world.set_block_id(x, y, z, floor_id);
                            }
                        } else if is_podjezd_zone || is_podjezd_wall {
                            // Classic checkered stone/smooth-stone подъезд landing tile!
                            let tile = if (x + z) % 2 == 0 { plinth_id } else { lobby_tile_alt_id };
                            world.set_block_id(x, y, z, tile);
                        } else if is_retail && floor_idx == 0 {
                            let tile = if (x + z) % 2 == 0 { shop_tile_a_id } else { shop_tile_b_id };
                            world.set_block_id(x, y, z, tile);
                        } else {
                            world.set_block_id(x, y, z, floor_id);
                        }
                    } else if is_pod_elevator_shaft {
                        if in_floor_y == level_h - 1 && cfg.buildings.interior_lighting && !cfg.post_war.enabled && pod_depth_cur == 3 {
                            world.set_block_id(x, y, z, hanging_lantern_id);
                        } else {
                            world.set_block_id(x, y, z, air_id);
                        }
                    } else if is_partial_attic && !(has_rooftop_exit && is_pod_stair) {
                        // Seal any clamped high-altitude top slice solidly (ZERO hollow attic cavities!)
                        world.set_block_id(x, y, z, wall_id);
                    } else if is_pod_elevator_wall {
                        world.set_block_id(x, y, z, elevator_frame_id);
                    } else if is_pod_elevator_door && (in_floor_y == 1 || in_floor_y == 2) {
                        if floor_idx * level_h + 2 <= top_y - start_y {
                            let half = if in_floor_y == 1 { "lower" } else { "upper" };
                            let edoor = format!("minecraft:dark_oak_door[facing={pod_door_facing},half={half},hinge=left]");
                            world.set_block(x, y, z, &edoor);
                            if in_floor_y == 1 {
                                let (edx, edz) = match pod_door_facing {
                                    "north" => (0, -1),
                                    "south" => (0, 1),
                                    "east" => (1, 0),
                                    _ => (-1, 0),
                                };
                                placed_doors.push((x, y, z, edx, edz, elevator_frame_id));
                            }
                        } else {
                            world.set_block_id(x, y, z, elevator_frame_id);
                        }
                    } else if is_pod_elevator_door && in_floor_y >= 3 {
                        world.set_block_id(x, y, z, elevator_frame_id);
                    } else if is_stair_col && floor_builds_stair_up(floor_idx) {
                        // Steps 0..level_h-2 rise inside room air; final step (level_h-1) sits in the upper floor slab!
                        if stair_step < level_h.max(3) - 1 && in_floor_y == stair_step + 1 {
                            world.set_block_id(x, y, z, active_stair_id);
                        } else if floor_idx == 0 && stair_step < level_h.max(3) - 1 && in_floor_y < stair_step + 1 {
                            world.set_block_id(x, y, z, plinth_id);
                        } else {
                            world.set_block_id(x, y, z, air_id);
                        }
                    } else if is_stair_col {
                        // Top landing floor stays unobstructed
                        world.set_block_id(x, y, z, air_id);
                    } else if is_interior_doorway && !is_stair_col && !is_stair_clear && (in_floor_y == 1 || in_floor_y == 2) {
                        // Room-to-room passages INSIDE apartments are clean open 2-block-wide archways;
                        // apartment entrance doors off the подъезд keep real wooden doors!
                        if is_pod_apt_door {
                            let floor_base_rel = floor_idx * level_h;
                            if floor_base_rel + 2 <= top_y - start_y {
                                let half = if in_floor_y == 1 { "lower" } else { "upper" };
                                let door_str = format!(
                                    "{}[facing={door_axis_facing},half={half},hinge=left]",
                                    kit.door_wood
                                );
                                world.set_block(x, y, z, &door_str);
                                if in_floor_y == 1 {
                                    let (ddx, ddz) = match door_axis_facing {
                                        "east" => (1, 0),
                                        "west" => (-1, 0),
                                        "north" => (0, -1),
                                        _ => (0, 1),
                                    };
                                    placed_doors.push((x, y, z, ddx, ddz, wall_accent_id));
                                }
                            } else {
                                world.set_block_id(x, y, z, wall_accent_id);
                            }
                        } else {
                            world.set_block_id(x, y, z, air_id);
                        }
                    } else if is_interior_doorway && !is_stair_col && !is_stair_clear && in_floor_y >= 3 {
                        world.set_block_id(x, y, z, wall_accent_id);
                    } else if is_partition && !is_stair_col && !is_stair_clear {
                        world.set_block_id(x, y, z, wall_accent_id);
                    } else if is_pod_stair_rail && floor_idx > 0 && in_floor_y == 1 && !near_ext_door {
                        world.set_block_id(x, y, z, balcony_rail_id);
                    } else if is_podjezd_zone && floor_idx == 0 && pod_depth_cur == 1 && pod_lat_cur == 0 && in_floor_y == 1 {
                        // Doormat right inside the подъезд entrance!
                        world.set_block_id(x, y, z, lobby_mat_id);
                    } else if is_pod_mailbox && floor_idx == 0 && in_floor_y == 1 {
                        // Ground-floor подъезд mailbox bank
                        world.set_block_id(x, y, z, barrel_id);
                    } else if is_pod_notice && floor_idx == 0 && in_floor_y == 2 {
                        // Notice/intercom panel
                        world.set_block_id(x, y, z, bookshelf_id);
                    } else if cfg.buildings.interior_lighting
                        && !cfg.post_war.enabled
                        && in_floor_y == level_h - 1
                        && !is_school
                        && ((is_podjezd_zone && pod_lat_cur == 0 && (pod_depth_cur == 1 || pod_depth_cur == 4))
                            || (!is_podjezd_zone && (rx + rz).rem_euclid(4) == 0 && rx.rem_euclid(2) == 0)
                            || (!is_podjezd_zone && x == pca_cx.round() as i32 && z == pca_cz.round() as i32))
                    {
                        // Staggered warm hanging ceiling lanterns + PCA-center lamp: Light Level 15 in EVERY room (even rotated cottages!)
                        world.set_block_id(x, y, z, hanging_lantern_id);
                    } else if is_podjezd_zone {
                        world.set_block_id(x, y, z, air_id);
                    } else if is_retail && floor_idx == 0 {
                        // ONE open-plan retail hall: checkout counters near the front + parallel stocked shelving aisles
                        // with generous 2-block walkable lanes!
                        let along_x = fw >= fl;
                        let par = if along_x { rx } else { rz };
                        let perp = if along_x { rz } else { rx };
                        let par_len = if along_x { fw as i32 } else { fl as i32 };
                        let perp_len = if along_x { fl as i32 } else { fw as i32 };
                        let keep_clear = near_ext_door || par <= 1 || par >= par_len - 2 || perp <= 1 || perp >= perp_len - 2;
                        if keep_clear {
                            world.set_block_id(x, y, z, air_id);
                        } else if is_cafe_like {
                            if in_floor_y == 1 && perp == 2 && par >= 2 && par <= par_len - 4 {
                                world.set_block_id(x, y, z, shop_counter_id);
                            } else if in_floor_y == 1 && par >= 3 && par % 3 == 1 && perp >= 4 && perp % 3 == 1 {
                                world.set_block_id(x, y, z, table_id);
                            } else if in_floor_y == 2 && par >= 3 && par % 3 == 1 && perp >= 4 && perp % 3 == 1 {
                                world.set_block_id(x, y, z, table_top_id);
                            } else {
                                world.set_block_id(x, y, z, air_id);
                            }
                        } else if is_bank {
                            if in_floor_y == 1 && perp == 2 && par >= 2 && par <= par_len - 3 {
                                world.set_block_id(x, y, z, shop_counter_id);
                            } else if in_floor_y == 2 && perp == 2 && par >= 2 && par <= par_len - 3 && par % 2 == 0 {
                                world.set_block_id(x, y, z, win_id);
                            } else {
                                world.set_block_id(x, y, z, air_id);
                            }
                        } else {
                            // Supermarket / convenience / pharmacy: crisp front checkout counters (кассы) + stocked shelves (полки)!
                            let is_checkout = perp == 2 && par >= 3 && par <= par_len - 4 && par % 4 != 0;
                            let is_shelf_row = perp >= 5
                                && perp <= perp_len - 3
                                && par >= 3
                                && par <= par_len - 3
                                && par % 3 == 0;
                            if in_floor_y == 1 && is_checkout {
                                world.set_block_id(x, y, z, shop_counter_id);
                            } else if in_floor_y == 2 && is_checkout && par % 4 == 2 {
                                let reg_id = world.intern_block("minecraft:iron_trapdoor");
                                world.set_block_id(x, y, z, reg_id);
                            } else if (in_floor_y == 1 || in_floor_y == 2) && is_shelf_row {
                                let gi = (hash2d(x, z + y, b.id) as usize) % shop_goods_ids.len();
                                world.set_block_id(x, y, z, shop_goods_ids[gi]);
                            } else {
                                world.set_block_id(x, y, z, air_id);
                            }
                        }
                    } else if is_school && !near_ext_door && !is_stair_col && !is_stair_clear {
                        // Realistic School: wide 3-block bright corridor + classrooms with framed chalkboards,
                        // teacher's desk facing students, tidy paired student desks with stairs chairs & bookshelves!
                        let along_x = fw >= fl;
                        let corr_mid = if along_x { fl as i32 / 2 } else { fw as i32 / 2 };
                        let perp = if along_x { rz } else { rx };
                        let par = if along_x { rx } else { rz };
                        let par_len = if along_x { fw as i32 } else { fl as i32 };
                        let in_corr = (perp - corr_mid).abs() <= 1;
                        let is_corr_wall = (perp - corr_mid).abs() == 2;
                        let is_class_div = !in_corr && (par % room_span == 0) && par >= 4 && par <= par_len - 4;
                        let cls_local_p = par.rem_euclid(room_span);
                        let cls_local_perp = ((perp - corr_mid).abs() - 3).max(0);
                        let is_class_door = is_corr_wall && !is_class_div && cls_local_p == 4;
                        let near_class_door = !in_corr && cls_local_perp == 0 && (cls_local_p == 3 || cls_local_p == 4 || cls_local_p == 5);

                        if is_class_door && (in_floor_y == 1 || in_floor_y == 2) && floor_idx * level_h + 2 <= top_y - start_y {
                            let half = if in_floor_y == 1 { "lower" } else { "upper" };
                            let df = if along_x {
                                if perp < corr_mid { "south" } else { "north" }
                            } else {
                                if perp < corr_mid { "east" } else { "west" }
                            };
                            world.set_block(x, y, z, &format!("minecraft:oak_door[facing={df},half={half},hinge=left]"));
                            if in_floor_y == 1 {
                                let (ddx, ddz) = match df {
                                    "east" => (1, 0),
                                    "west" => (-1, 0),
                                    "north" => (0, -1),
                                    _ => (0, 1),
                                };
                                placed_doors.push((x, y, z, ddx, ddz, wall_accent_id));
                            }
                        } else if is_corr_wall || is_class_div {
                            // Wide green framed chalkboard (классная доска) on the front wall of each classroom!
                            if is_class_div && !in_corr && cls_local_perp >= 1 && cls_local_perp <= 3 && (in_floor_y == 2) {
                                world.set_block_id(x, y, z, chalkboard_id);
                            } else {
                                world.set_block_id(x, y, z, wall_accent_id);
                            }
                        } else if in_corr {
                            if cfg.buildings.interior_lighting && !cfg.post_war.enabled && in_floor_y == level_h - 1 && par.rem_euclid(4) == 2 && perp == corr_mid {
                                world.set_block_id(x, y, z, hanging_lantern_id);
                            } else {
                                world.set_block_id(x, y, z, air_id);
                            }
                        } else if near_class_door {
                            world.set_block_id(x, y, z, air_id);
                        } else if in_floor_y == 1 && cls_local_p == 1 && cls_local_perp == 2 {
                            world.set_block_id(x, y, z, school_desk_top_id); // teacher's desk facing class
                        } else if in_floor_y == 1 && (cls_local_p == 3 || cls_local_p == 5) && (cls_local_perp == 1 || cls_local_perp == 3) {
                            // Student desk (spruce slab)
                            world.set_block(x, y, z, "minecraft:spruce_slab[type=top,waterlogged=false]");
                        } else if in_floor_y == 1 && (cls_local_p == 4 || cls_local_p == 6) && (cls_local_perp == 1 || cls_local_perp == 3) {
                            // Student chair (oak stairs facing forward toward the blackboard!)
                            let chair_facing = if along_x { "west" } else { "north" };
                            world.set_block(x, y, z, &format!("minecraft:oak_stairs[facing={chair_facing},half=bottom]"));
                        } else if in_floor_y == 1 && cls_local_p == room_span - 1 && cls_local_perp >= 1 && cls_local_perp <= 2 {
                            world.set_block_id(x, y, z, bookshelf_id);
                        } else if cfg.buildings.interior_lighting && !cfg.post_war.enabled && in_floor_y == level_h - 1 && cls_local_p == 4 && cls_local_perp == 2 {
                            world.set_block_id(x, y, z, hanging_lantern_id);
                        } else {
                            world.set_block_id(x, y, z, air_id);
                        }
                    } else if in_floor_y == 1 && !is_partition && !is_stair_col && !is_stair_clear && !is_interior_doorway && !near_ext_door && !near_int_door {
                        if rlx == 1 && rlz == 1 {
                            let furn = match (room_id + floor_idx).rem_euclid(4) {
                                0 => bookshelf_id,
                                1 => crafting_id,
                                2 => furnace_id,
                                _ => barrel_id,
                            };
                            world.set_block_id(x, y, z, furn);
                        } else if rlx == 2 && rlz == 2 {
                            // Proper table: oak fence post + white carpet top on in_floor_y == 2!
                            world.set_block_id(x, y, z, table_id);
                        } else if rlx == 2 && rlz == 3 && !is_retail {
                            world.set_block_id(x, y, z, carpet_id);
                        } else {
                            world.set_block_id(x, y, z, air_id);
                        }
                    } else if in_floor_y == 2 && rlx == 2 && rlz == 2 && !is_partition && !is_stair_col && !is_stair_clear && !is_interior_doorway && !near_ext_door && !near_int_door {
                        world.set_block_id(x, y, z, table_top_id);
                    } else {
                        world.set_block_id(x, y, z, air_id);
                    }
                }
            }

            // 9. Detailed Modular Roof Assembly (watertight wall-to-roof seal on ALL shapes & angles!)
            let roof_y = top_y + 1;
            let is_8_edge = is_edge
                || !is_in(x - 1, z - 1)
                || !is_in(x + 1, z - 1)
                || !is_in(x - 1, z + 1)
                || !is_in(x + 1, z + 1);
            if cfg.buildings.roof_shapes && footprint.len() >= 4 {
                let dx = (x as f64 - cx_f).abs() / half_span_x;
                let dz = (z as f64 - cz_f).abs() / half_span_z;
                let wing_half_span = (max_dt as i32 + 1).clamp(2, 11);
                let raw_rh = ((b.roof_height_m.max(4.4) / scale).round() as i32).clamp(2, 12);
                let rh = if fw <= 7 || fl <= 7 || area_m2 < 72.0 {
                    raw_rh.min(3).max(2)
                } else {
                    raw_rh.min(wing_half_span)
                };

                // Helper: compute exact height offset at any column using Distance-Transform Skeleton
                // (for hipped/pyramidal & L/U/T/courtyard wings) + PCA-rotated minor axis (for compact gabled houses)!
                let dt_at = |px: i32, pz: i32| -> f64 {
                    if !is_in(px, pz) {
                        return 0.0;
                    }
                    let idx = (pz - z0) as usize * fw + (px - x0) as usize;
                    ((dt_grid[idx] + 0.85) / (max_dt + 0.85)) as f64
                };
                let roof_extra_at = |px: i32, pz: i32| -> i32 {
                    if !is_in(px, pz) {
                        return 0;
                    }
                    match resolved_roof.as_str() {
                        "gabled" if is_compact_rect_roof => {
                            let dxp = px as f64 - pca_cx;
                            let dzp = pz as f64 - pca_cz;
                            let pv = (dxp * pca_nx + dzp * pca_nz).abs() / pca_hv.max(1.0);
                            ((1.0 - pv).clamp(0.0, 1.0) * rh as f64).round() as i32
                        }
                        "gabled" | "hipped" | "pyramidal" => {
                            (dt_at(px, pz).clamp(0.0, 1.0) * rh as f64).round() as i32
                        }
                        "dome" => {
                            let pdx = (px as f64 - cx_f).abs() / half_span_x;
                            let pdz = (pz as f64 - cz_f).abs() / half_span_z;
                            let r2 = pdx * pdx + pdz * pdz;
                            ((1.0 - r2).max(0.0).sqrt() * rh as f64).round() as i32
                        }
                        _ => 0,
                    }
                };

                match resolved_roof.as_str() {
                    "gabled" | "hipped" | "pyramidal" => {
                        let extra = roof_extra_at(x, z);
                        let top_ry = (roof_y + extra).min(314);
                        if is_8_edge && top_ry > roof_y {
                            // Seal every exterior/diagonal/angled wall column solidly right up to the roof deck!
                            for ry in roof_y..top_ry {
                                world.set_block_id(x, ry, z, wall_id);
                            }
                            world.set_block_id(x, top_ry, z, if extra >= rh - 1 { roof_trim_id } else { roof_id });
                        } else {
                            // Compute steepest drop to cardinal neighbors so NO horizontal slit can ever appear on steep slopes!
                            let min_nb_extra = [
                                roof_extra_at(x + 1, z),
                                roof_extra_at(x - 1, z),
                                roof_extra_at(x, z + 1),
                                roof_extra_at(x, z - 1),
                            ]
                            .into_iter()
                            .min()
                            .unwrap_or(extra);
                            let fill_bottom = (roof_y + min_nb_extra).max(roof_y).min(top_ry);
                            // Fill inner pitched-roof core solidly (ZERO hollow attic cavities where mobs spawn!)
                            if fill_bottom > roof_y {
                                for ry in roof_y..fill_bottom {
                                    world.set_block_id(x, ry, z, wall_id);
                                }
                            }
                            for ry in fill_bottom..=top_ry {
                                world.set_block_id(
                                    x,
                                    ry,
                                    z,
                                    if ry == top_ry && extra >= rh - 1 { roof_trim_id } else { roof_id },
                                );
                            }
                        }
                        // Crisp 1-block overhanging eaves along perimeter (placed safely into air!)
                        if is_edge && extra <= 1 && (resolved_roof != "gabled" || !is_corner) {
                            set_if_air(world, x + nx, roof_y, z + nz, roof_trim_id);
                        }
                    }
                    "dome" => {
                        let r2 = dx * dx + dz * dz;
                        let extra = ((1.0 - r2).max(0.0).sqrt() * rh as f64).round() as i32;
                        let top_ry = (roof_y + extra).min(314);
                        if is_8_edge && top_ry > roof_y {
                            // Seal dome skirt solidly down to top of walls!
                            for ry in roof_y..top_ry {
                                world.set_block_id(x, ry, z, wall_id);
                            }
                            world.set_block_id(x, top_ry, z, roof_id);
                        } else {
                            // Fill dome core solidly (ZERO hollow roof cavities!)
                            if top_ry > roof_y + 1 {
                                for ry in roof_y..(top_ry - 1) {
                                    world.set_block_id(x, ry, z, wall_id);
                                }
                            }
                            for ry in (top_ry - 1).max(roof_y)..=top_ry {
                                world.set_block_id(x, ry, z, roof_id);
                            }
                        }
                    }
                    _ => {
                        // Flat roof with parapet, corner caps, skylights, HVAC & optional rooftop terrace
                        world.set_block_id(x, roof_y, z, roof_id);
                        if cfg.buildings.roof_details {
                            if is_corner {
                                world.set_block_id(x, roof_y + 1, z, if kit.accent_glow && is_tall_tower { sea_lantern_id } else { cornice_id });
                            } else if is_edge {
                                world.set_block_id(x, roof_y + 1, z, roof_trim_id);
                            } else if fw > 16 && fl > 16 && (x - x0) >= 4 && (x1 - x) >= 4 && (z - z0) >= 4 && (z1 - z) >= 4 && !kit.curtain_wall && b.id % 3 == 0 {
                                // Cozy rooftop terrace on select wide residential/loft roofs
                                world.set_block_id(x, roof_y, z, terrace_deck_id);
                                if (x - x0) == 4 || (x1 - x) == 4 || (z - z0) == 4 || (z1 - z) == 4 {
                                    world.set_block_id(x, roof_y + 1, z, terrace_rail_id);
                                } else if (x - x0) % 6 == 0 && (z - z0) % 6 == 0 {
                                    world.set_block_id(x, roof_y + 1, z, lantern_id);
                                }
                            } else if (x - x0) % 9 >= 4 && (x - x0) % 9 <= 5 && (z - z0) % 9 >= 4 && (z - z0) % 9 <= 5 && fw > 12 && fl > 12 {
                                world.set_block_id(x, roof_y + 1, z, ac_id);
                            }
                        }
                    }
                }
            } else {
                world.set_block_id(x, roof_y, z, roof_id);
            }
        }

        // Detailed Church / Cathedral Towers, Golden Onion Domes, Bell-Tower (колокольня) & Gilded Crosses!
        // (Random chimney sticks & naked iron_bars poles on regular houses/towers removed cleanly!)
        if is_church {
            let drum_id = world.intern_block("minecraft:white_terracotta");
            let drum_trim_id = world.intern_block("minecraft:smooth_quartz");
            let dome_gold_id = world.intern_block("minecraft:gold_block");
            let dome_shade_id = world.intern_block("minecraft:yellow_terracotta");
            let arch_glass_id = world.intern_block("minecraft:light_blue_stained_glass");
            let bell_id = world.intern_block("minecraft:bell");
            let cross_v_id = world.intern_block("minecraft:end_rod[facing=up]");
            let cross_w_id = world.intern_block("minecraft:end_rod[facing=west]");
            let cross_e_id = world.intern_block("minecraft:end_rod[facing=east]");
            let church_roof_id = world.intern_block("minecraft:oxidized_copper");

            // Ground every column solidly down into the roof/nave so NOTHING ever floats!
            let ground_col = |w: &mut VoxelWorld, cx: i32, cz: i32, from_y: i32, mat_id: u16| {
                let min_stop = (base_y).max(-60);
                let mut yy = from_y;
                while yy >= min_stop {
                    if !w.in_bounds(cx, yy, cz) {
                        break;
                    }
                    if w.get_block_id(cx, yy, cz) != 0 {
                        break;
                    }
                    w.set_block_id(cx, yy, cz, mat_id);
                    yy -= 1;
                }
            };

            // Sample safe solid anchor across the whole tower/drum footprint (never one ridge pixel!)
            let footprint_anchor_y = |w: &VoxelWorld, bx: i32, bz: i32, r: i32| -> i32 {
                let mut max_y = top_y;
                let mut found = false;
                for dz in -r..=r {
                    for dx in -r..=r {
                        let px = bx + dx;
                        let pz = bz + dz;
                        if is_in(px, pz) {
                            let (hy, _) = w.highest_solid_y(px, pz);
                            if !found || hy > max_y {
                                max_y = hy;
                                found = true;
                            }
                        }
                    }
                }
                max_y.clamp(top_y, 300)
            };

            let build_cupola = |w: &mut VoxelWorld, bx: i32, bz: i32, r: i32, drum_h: i32| {
                let anchor_y = footprint_anchor_y(w, bx, bz, r);
                // 1. White masonry drum with grounded skirt down to sloped roof + lancet windows
                for dz in -r..=r {
                    for dx in -r..=r {
                        if r >= 2 && dx.abs() == r && dz.abs() == r {
                            continue;
                        }
                        let on_rim = dx.abs() == r || dz.abs() == r;
                        // Ground EVERY rim column solidly into the roof (zero floating gaps!)
                        if on_rim {
                            ground_col(w, bx + dx, bz + dz, anchor_y, drum_id);
                        } else {
                            ground_col(w, bx + dx, bz + dz, anchor_y, roof_id);
                        }
                        for dy in 1..=drum_h {
                            let yy = (anchor_y + dy).min(314);
                            if on_rim {
                                let is_win = dy >= 2 && dy < drum_h && (dx == 0 || dz == 0);
                                let is_corner_p = r >= 2 && (dx.abs() == r - 1 && dz.abs() == r - 1 || dx.abs() == r && dz.abs() == r);
                                w.set_block_id(
                                    bx + dx,
                                    yy,
                                    bz + dz,
                                    if is_win {
                                        arch_glass_id
                                    } else if dy == drum_h || is_corner_p {
                                        drum_trim_id
                                    } else {
                                        drum_id
                                    },
                                );
                            } else if dy == 1 {
                                w.set_block_id(bx + dx, yy, bz + dz, drum_id);
                            } else if dy == 2 && dx == 0 && dz == 0 {
                                w.set_block_id(bx + dx, yy, bz + dz, bell_id);
                            } else {
                                w.set_block_id(bx + dx, yy, bz + dz, air_id);
                            }
                        }
                    }
                }
                // 2. Stepped cornice collar beneath the graceful sculpted golden onion dome
                let dome_base = (anchor_y + drum_h + 1).min(315);
                let bulb_h = if r >= 2 { 6 } else { 4 };
                for dy in 0..bulb_h {
                    let yy = (dome_base + dy).min(316);
                    let (cur_r, mat): (i32, u16) = match (r, dy) {
                        (2, 0) => (2, drum_trim_id),
                        (2, 1) => (2, dome_gold_id),
                        (2, 2) => (2, dome_gold_id),
                        (2, 3) => (2, dome_shade_id),
                        (2, 4) => (1, dome_gold_id),
                        (2, _) => (0, dome_gold_id),
                        (_, 0) => (1, drum_trim_id),
                        (_, 1) => (1, dome_gold_id),
                        (_, 2) => (1, dome_shade_id),
                        _ => (0, dome_gold_id),
                    };
                    for dz in -cur_r..=cur_r {
                        for dx in -cur_r..=cur_r {
                            if cur_r >= 2 && dx.abs() == cur_r && dz.abs() == cur_r {
                                continue;
                            }
                            w.set_block_id(bx + dx, yy, bz + dz, mat);
                        }
                    }
                }
                // 3. Tall gleaming Orthodox cross (end_rod, slender & iconic!)
                let top_d = (dome_base + bulb_h).min(314);
                w.set_block_id(bx, top_d, bz, dome_gold_id);
                w.set_block_id(bx, (top_d + 1).min(315), bz, cross_v_id);
                w.set_block_id(bx, (top_d + 2).min(316), bz, cross_v_id);
                w.set_block_id(bx, (top_d + 3).min(317), bz, cross_v_id);
                w.set_block_id(bx, (top_d + 4).min(318), bz, cross_v_id);
                w.set_block_id(bx - 1, (top_d + 3).min(317), bz, cross_w_id);
                w.set_block_id(bx + 1, (top_d + 3).min(317), bz, cross_e_id);
            };

            let sx = cx_f.round() as i32;
            let sz = cz_f.round() as i32;
            let main_r = if fw >= 10 && fl >= 10 { 2 } else { 1 };
            let main_drum_h = if main_r >= 2 { 6 } else { 4 };
            build_cupola(world, sx, sz, main_r, main_drum_h);

            // 4 side cupolas strictly inside the footprint (classic Russian five-dome temple!)
            if area_m2 >= 190.0 && fw >= 13 && fl >= 13 {
                let off = 4;
                for (ox, oz) in [(-off, -off), (off, -off), (-off, off), (off, off)] {
                    let qx = sx + ox;
                    let qz = sz + oz;
                    if is_in(qx - 1, qz) && is_in(qx + 1, qz) && is_in(qx, qz - 1) && is_in(qx, qz + 1) {
                        build_cupola(world, qx, qz, 1, 3);
                    }
                }
            }

            // Solidly anchored Bell Tower (колокольня) placed strictly INSIDE the nave footprint!
            if fw >= 11 || fl >= 11 {
                let br: i32 = 2;
                let (btx, btz) = if fw >= fl {
                    ((x0 + br + 1).min(sx - 3), sz)
                } else {
                    (sx, (z0 + br + 1).min(sz - 3))
                };
                if ((btx - sx).abs() >= 3 || (btz - sz).abs() >= 3) && is_in(btx, btz) {
                    let bt_base = footprint_anchor_y(world, btx, btz, br);
                    let bt_h = if fw >= 14 || fl >= 14 { 10 } else { 7 };
                    // Solidly ground ALL bell-tower walls all the way into the roof/nave/ground!
                    for dz in -br..=br {
                        for dx in -br..=br {
                            let is_rim_bt = dx.abs() == br || dz.abs() == br;
                            ground_col(world, btx + dx, btz + dz, bt_base, if is_rim_bt { drum_id } else { plinth_id });
                        }
                    }
                    for dy in 1..=bt_h {
                        let yy = (bt_base + dy).min(312);
                        let is_belfry = dy >= bt_h - 3 && dy < bt_h;
                        let is_mid_win = dy >= 2 && dy <= bt_h - 5;
                        for dz in -br..=br {
                            for dx in -br..=br {
                                let is_corner_bt = dx.abs() == br && dz.abs() == br;
                                let is_rim_bt = dx.abs() == br || dz.abs() == br;
                                if is_rim_bt {
                                    if is_belfry && !is_corner_bt {
                                        world.set_block_id(btx + dx, yy, btz + dz, air_id);
                                    } else if is_mid_win && (dx == 0 || dz == 0) {
                                        world.set_block_id(btx + dx, yy, btz + dz, arch_glass_id);
                                    } else {
                                        world.set_block_id(
                                            btx + dx,
                                            yy,
                                            btz + dz,
                                            if dy == bt_h || dy == bt_h - 4 || is_corner_bt {
                                                drum_trim_id
                                            } else {
                                                drum_id
                                            },
                                        );
                                    }
                                } else if dy == bt_h - 4 {
                                    world.set_block_id(btx + dx, yy, btz + dz, drum_id);
                                } else if is_belfry && dy == bt_h - 2 && dx == 0 && dz == 0 {
                                    world.set_block_id(btx + dx, yy, btz + dz, bell_id);
                                } else {
                                    world.set_block_id(btx + dx, yy, btz + dz, air_id);
                                }
                            }
                        }
                    }
                    // Graceful steep copper tent spire + gleaming golden onion finial + tall glowing Orthodox cross!
                    let spire_base = (bt_base + bt_h + 1).min(312);
                    for sdy in 0..7 {
                        let yy = (spire_base + sdy).min(316);
                        let sr: i32 = match sdy {
                            0 | 1 => 2,
                            2 | 3 => 1,
                            _ => 0,
                        };
                        let smat = if sdy >= 5 { dome_gold_id } else if sdy == 0 { drum_trim_id } else { church_roof_id };
                        for dz in -sr..=sr {
                            for dx in -sr..=sr {
                                if sr >= 2 && dx.abs() == sr && dz.abs() == sr {
                                    continue;
                                }
                                world.set_block_id(btx + dx, yy, btz + dz, smat);
                            }
                        }
                    }
                    let ctop = (spire_base + 7).min(315);
                    world.set_block_id(btx, ctop, btz, cross_v_id);
                    world.set_block_id(btx, (ctop + 1).min(316), btz, cross_v_id);
                    world.set_block_id(btx, (ctop + 2).min(317), btz, cross_v_id);
                    world.set_block_id(btx, (ctop + 3).min(318), btz, cross_v_id);
                    world.set_block_id(btx - 1, (ctop + 2).min(317), btz, cross_w_id);
                    world.set_block_id(btx + 1, (ctop + 2).min(317), btz, cross_e_id);
                }
            }
        }

        // Roof access for ALL multi-story buildings (>= 3 floors):
        // Mode A: Continuing straight up the подъезд staircase into a rooftop exit bulkhead (`будка выхода на крышу`)
        // Mode B: Dedicated wooden ladder shaft (`minecraft:ladder`) + roof hatch trapdoor when Mode A doesn't apply!
        if let (Some((door_x, door_z, out_dx, out_dz, exit_facing)), Some((pdx, pdz, ix, iz, tx, tz, pod_depth, pod_half, stair_start_d, sf, _))) =
            (rooftop_exit_spec, podjezd_frame)
        {
            let stair_lat = if pod_half >= 2 { -2 } else { -1 };
            let roof_y = top_y + 1;
            let stair_steps = level_h.max(3);
            let head_d = (stair_start_d + stair_steps).min(pod_depth);
            let hx = pdx + ix * head_d + tx * stair_lat;
            let hz = pdz + iz * head_d + tz * stair_lat;

            if is_in(hx, hz) && is_in(door_x, door_z) && roof_y + 4 <= 316 {
                // Open stairwell hatch over steps 0..stair_steps-2, and place the final step (`head_d - 1`)
                // RIGHT AT `roof_y` so the player walks onto the bulkhead landing with ZERO jumping!
                for d_open in stair_start_d..head_d {
                    let ox = pdx + ix * d_open + tx * stair_lat;
                    let oz = pdz + iz * d_open + tz * stair_lat;
                    if is_in(ox, oz) {
                        if d_open == head_d - 1 {
                            world.set_block_id(ox, roof_y, oz, pod_stair_id);
                        } else {
                            world.set_block_id(ox, roof_y, oz, air_id);
                        }
                        for ry in (roof_y + 1)..=(roof_y + 3) {
                            world.set_block_id(ox, ry, oz, air_id);
                        }
                    }
                }

                // Build solid concrete/masonry roof-access bulkhead walls enclosing the stairwell opening
                let d_min = stair_start_d - 1;
                let d_max = head_d + 1;
                let l_min = stair_lat - 1;
                let l_max = stair_lat + 1;
                for dd in d_min..=d_max {
                    for ll in l_min..=l_max {
                        let bx = pdx + ix * dd + tx * ll;
                        let bz = pdz + iz * dd + tz * ll;
                        if !world.in_bounds_xz(bx, bz) {
                            continue;
                        }
                        let is_wall = dd == d_min || dd == d_max || ll == l_min || ll == l_max;
                        if is_wall {
                            if bx == door_x && bz == door_z {
                                let d_lo = format!("minecraft:dark_oak_door[facing={exit_facing},half=lower,hinge=left]");
                                let d_hi = format!("minecraft:dark_oak_door[facing={exit_facing},half=upper,hinge=left]");
                                world.set_block(bx, roof_y + 1, bz, &d_lo);
                                world.set_block(bx, roof_y + 2, bz, &d_hi);
                                world.set_block_id(bx, roof_y + 3, bz, wall_accent_id);
                                placed_doors.push((bx, roof_y + 1, bz, out_dx, out_dz, plinth_id));
                                let out_x = bx + out_dx;
                                let out_z = bz + out_dz;
                                if world.in_bounds_xz(out_x, out_z) {
                                    world.set_block_id(out_x, roof_y, out_z, plinth_id);
                                    world.set_block_id(out_x, roof_y + 1, out_z, air_id);
                                    world.set_block_id(out_x, roof_y + 2, out_z, air_id);
                                }
                            } else {
                                for ry in (roof_y + 1)..=(roof_y + 3) {
                                    world.set_block_id(bx, ry, bz, plinth_id);
                                }
                            }
                        } else if dd == head_d && ll == stair_lat {
                            world.set_block_id(bx, roof_y, bz, plinth_id);
                            world.set_block_id(bx, roof_y + 1, bz, air_id);
                            world.set_block_id(bx, roof_y + 2, bz, air_id);
                            if !cfg.post_war.enabled {
                                world.set_block_id(bx, roof_y + 3, bz, hanging_lantern_id);
                            }
                        }
                        world.set_block_id(bx, roof_y + 4, bz, roof_trim_id);
                    }
                }
                let _ = sf;
            }
        } else if is_full_mode
            && cfg.buildings.interiors
            && (est_floors_built >= 3 || min_y_off >= level_h)
            && !is_church
            && !is_windowless
        {
            // Mode B: Dedicated wooden ladder shaft (`minecraft:ladder`) + wooden trapdoor hatch onto the roof!
            let top_floor_base = start_y + (est_floors_built - 1) * level_h;
            let has_any_stairs = podjezd_frame.is_some()
                || (!is_retail && wall_h >= level_h * 2 && ((fw >= 5 && fl >= (2 + level_h.max(3)) as usize) || (fl >= 5 && fw >= (2 + level_h.max(3)) as usize)));
            let ladder_from_y = if min_y_off >= level_h {
                start_y
            } else if has_any_stairs {
                top_floor_base + 1
            } else {
                start_y + 1
            };

            // Anchor preference: right on the top-floor подъезд landing (if podjezd exists), else footprint center!
            let (pref_x, pref_z) = if let Some((pdx, pdz, ix, iz, tx, tz, pod_depth, _, _, _, _)) = podjezd_frame {
                (pdx + ix * pod_depth - tx, pdz + iz * pod_depth - tz)
            } else {
                (cx, (z0 + z1) / 2)
            };

            // Pick an accessible interior cell `(lx, lz)` strictly >= 2 blocks inside the roof perimeter
            // so the roof hatch NEVER slices through or floats above the parapet!
            let is_deep_interior = |px: i32, pz: i32| -> bool {
                for ox in -2i32..=2 {
                    for oz in -2i32..=2 {
                        if !is_in(px + ox, pz + oz) {
                            return false;
                        }
                    }
                }
                true
            };
            let mut best_ladder: Option<(i32, i32, i32, i32, &'static str, i32)> = None;
            for &(lx, lz) in &footprint {
                if !is_interior_col(lx, lz) || ext_door_inner_cells.contains(&(lx, lz)) {
                    continue;
                }
                let deep_ok = is_deep_interior(lx, lz);
                let cur_b = world.block_name(world.get_block_id(lx, top_floor_base + 1, lz));
                if cur_b.ends_with("_door") || cur_b.ends_with("_stairs") {
                    continue;
                }
                // Never place a ladder shaft on a staircase landing on ANY floor!
                let near_stair_landing = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().any(|&(sx, sz)| {
                    (ladder_from_y.saturating_sub(2)..=top_y + 1).any(|yy_s| {
                        world.block_name(world.get_block_id(lx + sx, yy_s, lz + sz)).ends_with("_stairs")
                    })
                });
                if near_stair_landing {
                    continue;
                }
                let is_pure_air = cur_b == "minecraft:air" || cur_b.ends_with("_carpet");
                let dirs: [(i32, i32, &'static str); 4] = [
                    (0, 1, "north"),
                    (0, -1, "south"),
                    (-1, 0, "east"),
                    (1, 0, "west"),
                ];
                for (wdx, wdz, lfacing) in dirs {
                    let wx = lx + wdx;
                    let wz = lz + wdz;
                    if !is_in(wx, wz) || ext_door_inner_cells.contains(&(wx, wz)) {
                        continue;
                    }
                    let wb1 = world.block_name(world.get_block_id(wx, top_floor_base + 1, wz));
                    if wb1.ends_with("_door") || wb1.ends_with("_stairs") {
                        continue;
                    }
                    let wb2 = world.block_name(world.get_block_id(wx, top_floor_base + 2, wz));
                    let is_existing_wall = wb1 != "minecraft:air"
                        && !wb1.contains("glass")
                        && !wb1.ends_with("_carpet")
                        && wb2 != "minecraft:air"
                        && !wb2.contains("glass")
                        && !wb2.ends_with("_door");
                    let dist_c = (lx - pref_x).abs() + (lz - pref_z).abs();
                    let score = dist_c
                        + if deep_ok { 0 } else { 500 }
                        + if is_pure_air { 0 } else { 40 }
                        + if is_existing_wall { 0 } else { 60 };
                    if best_ladder.map_or(true, |(_, _, _, _, _, bs)| score < bs) {
                        best_ladder = Some((lx, lz, wx, wz, lfacing, score));
                    }
                }
            }

            if let Some((lx, lz, wx, wz, lfacing, _)) = best_ladder {
                // Use the exact roof deck level (`top_y + 1` for flat roofs), NEVER parapet/rail/spire height above it!
                let roof_deck_y = if resolved_roof == "flat" {
                    (top_y + 1).min(315)
                } else {
                    let mut ry = (top_y + 1).min(315);
                    for yy in (top_y + 1)..=(top_y + 14).min(315) {
                        let bnm = world.block_name(world.get_block_id(lx, yy, lz));
                        if bnm != "minecraft:air"
                            && !bnm.ends_with("_fence")
                            && !bnm.ends_with("_wall")
                            && !bnm.ends_with("_slab")
                            && !bnm.contains("lantern")
                            && !bnm.contains("end_rod")
                        {
                            let solid_nbrs = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                                .iter()
                                .filter(|&&(dx, dz)| world.get_block_id(lx + dx, yy, lz + dz) != 0)
                                .count();
                            if solid_nbrs >= 2 {
                                ry = yy;
                            }
                        }
                    }
                    ry
                };
                let ladder_id = world.intern_block(&format!("minecraft:ladder[facing={lfacing},waterlogged=false]"));
                // Flush CLOSED wooden trapdoor right IN the roof deck slab (`half=bottom,open=false`)!
                let trap_id = world.intern_block(&format!(
                    "minecraft:spruce_trapdoor[facing={lfacing},half=bottom,open=false,powered=false,waterlogged=false]"
                ));
                // Stop BOTH ladder and backing pillar at `roof_deck_y - 1` so NOTHING pokes above the roof!
                for yy in ladder_from_y..roof_deck_y {
                    let back_id = world.get_block_id(wx, yy, wz);
                    let back_nm = world.block_name(back_id);
                    if back_id == 0
                        || back_nm.contains("glass")
                        || back_nm.ends_with("_door")
                        || back_nm.ends_with("_stairs")
                        || back_nm.ends_with("_carpet")
                        || back_nm.contains("lantern")
                    {
                        world.set_block_id(wx, yy, wz, wall_accent_id);
                    }
                    world.set_block_id(lx, yy, lz, ladder_id);
                }
                world.set_block_id(lx, roof_deck_y, lz, trap_id);
                // Ensure the trapdoor sits flush surrounded by solid roof deck on all 4 sides
                for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    if is_in(lx + dx, lz + dz) && world.get_block_id(lx + dx, roof_deck_y, lz + dz) == 0 {
                        world.set_block_id(lx + dx, roof_deck_y, lz + dz, roof_id);
                    }
                }
                // Clear headroom strictly above the flush roof hatch
                world.set_block_id(lx, roof_deck_y + 1, lz, air_id);
                world.set_block_id(lx, roof_deck_y + 2, lz, air_id);
            }
        }

        // Exterior-access Underground Basement (`подвал со входом снаружи / приямок`) on ~35% of eligible houses & apartments!
        let wants_basement = cfg.buildings.interiors
            && is_full_mode
            && !b.is_part
            && !is_retail
            && !is_church
            && !is_school
            && !is_windowless
            && interior_count >= 20
            && min_y_off == 0
            && base_y >= -52
            && (hash2d(b.id as i32, (b.id >> 16) as i32, cfg.seed.wrapping_add(777)) % 100 < 35);

        if wants_basement {
            let b_floor_y = start_y - 4;
            let b_ceil_y = start_y - 1;
            let is_blocked_surface = |nm: &str| -> bool {
                let base_nm = nm.split('[').next().unwrap_or(nm);
                base_nm.contains("water")
                    || base_nm.contains("lava")
                    || base_nm == "minecraft:rail"
                    || base_nm == "minecraft:gray_concrete"
                    || base_nm == "minecraft:gray_terracotta"
                    || base_nm == "minecraft:cyan_terracotta"
                    || base_nm == "minecraft:polished_blackstone"
                    || base_nm == "minecraft:white_concrete"
                    || base_nm == "minecraft:yellow_concrete"
            };

            let mut basement_entry: Option<(i32, i32, i32, i32, &'static str, i32)> = None;
            let mut best_be_score = i32::MAX;
            for &(bx, bz) in &footprint {
                let ow = !is_in(bx - 1, bz);
                let oe = !is_in(bx + 1, bz);
                let on = !is_in(bx, bz - 1);
                let os = !is_in(bx, bz + 1);
                if (ow as u8 + oe as u8 + on as u8 + os as u8) != 1 {
                    continue;
                }
                let (bnx, bnz, out_facing) = if os {
                    (0, 1, "south")
                } else if on {
                    (0, -1, "north")
                } else if oe {
                    (1, 0, "east")
                } else {
                    (-1, 0, "west")
                };
                if !is_interior_col(bx - bnx, bz - bnz) {
                    continue;
                }
                // Keep well clear of main entrance(s) so basement pit never overlaps the front porch!
                let too_close_to_door = [door_pos, second_door_pos]
                    .into_iter()
                    .flatten()
                    .chain(extra_door_positions.iter().copied())
                    .any(|(dx, dz)| (bx - dx).abs() + (bz - dz).abs() < 5);
                if too_close_to_door {
                    continue;
                }
                let tx = -bnz;
                let tz = bnx;
                if !is_in(bx + tx, bz + tz) || !is_in(bx - tx, bz - tz) {
                    continue;
                }
                let probe_x = bx + bnx * 2;
                let probe_z = bz + bnz * 2;
                if !world.in_bounds_xz(probe_x, probe_z) {
                    continue;
                }
                let raw_top_sy = world.get_surface_y(probe_x, probe_z).max(start_y - 1);
                let rise_needed = (raw_top_sy - b_floor_y).max(2);
                if rise_needed > 6 {
                    continue;
                }
                let total_d = 1 + rise_needed;
                let mut trench_ok = true;
                let mut max_trench_sy = raw_top_sy;
                for dd in 1..=(total_d + 1) {
                    for side in -1i32..=1 {
                        let px = bx + bnx * dd + tx * side;
                        let pz = bz + bnz * dd + tz * side;
                        if !world.in_bounds_xz(px, pz) || !world.is_clipped_in(px, pz) || is_in(px, pz) {
                            trench_ok = false;
                            break;
                        }
                        let psy = world.get_surface_y(px, pz);
                        if side == 0 && psy > max_trench_sy {
                            max_trench_sy = psy;
                        }
                        let pnm = world.block_name(world.get_block_id(px, psy, pz));
                        if is_blocked_surface(pnm) {
                            trench_ok = false;
                            break;
                        }
                        if !is_passable_flora(world, px, psy + 1, pz)
                            || !is_passable_flora(world, px, psy + 2, pz)
                        {
                            trench_ok = false;
                            break;
                        }
                        // Ensure no OTHER building footprint overlaps the basement stairwell trench!
                        let hits_other_bldg = osm.buildings.iter().any(|ob| {
                            if ob.id == b.id {
                                return false;
                            }
                            let (omin_x, omin_z, omax_x, omax_z) = polygon_bbox(&ob.polygon);
                            let pf_x = px as f64 + 0.5;
                            let pf_z = pz as f64 + 0.5;
                            pf_x >= omin_x - 1.0 && pf_x <= omax_x + 1.0 && pf_z >= omin_z - 1.0 && pf_z <= omax_z + 1.0
                                && point_in_polygon(pf_x, pf_z, &ob.polygon)
                        });
                        if hits_other_bldg {
                            trench_ok = false;
                            break;
                        }
                        for wy in (b_floor_y..=psy).rev() {
                            if world.block_name(world.get_block_id(px, wy, pz)).contains("water") {
                                trench_ok = false;
                                break;
                            }
                        }
                        if !trench_ok {
                            break;
                        }
                    }
                    if !trench_ok {
                        break;
                    }
                }
                if !trench_ok || max_trench_sy > raw_top_sy {
                    continue;
                }
                let d_main = door_pos
                    .map(|(dx, dz)| (bx - dx).abs() + (bz - dz).abs())
                    .unwrap_or(10);
                let score = (raw_top_sy - start_y).abs() * 10 - d_main.min(20);
                if score < best_be_score {
                    best_be_score = score;
                    basement_entry = Some((bx, bz, bnx, bnz, out_facing, rise_needed));
                }
            }

            if let Some((bx, bz, bnx, bnz, out_facing, rise_needed)) = basement_entry {
                let b_entry_in = (bx - bnx, bz - bnz);
                let tx = -bnz;
                let tz = bnx;

                // 1. Carve, line, and furnish the full underground basement room!
                for &(fx, fz) in &footprint {
                    let f_edge = !is_in(fx - 1, fz) || !is_in(fx + 1, fz) || !is_in(fx, fz - 1) || !is_in(fx, fz + 1);
                    let h = hash2d(fx, fz, b.id.wrapping_add(313));
                    let floor_mat = if h % 5 == 0 {
                        basement_cracked_id
                    } else if h % 3 == 0 {
                        basement_cobble_id
                    } else {
                        basement_stone_id
                    };
                    world.set_block_id(fx, b_floor_y - 1, fz, basement_cobble_id);
                    world.set_block_id(fx, b_floor_y, fz, floor_mat);
                    if f_edge {
                        for yy in (b_floor_y + 1)..=b_ceil_y {
                            let wh = hash2d(fx, fz + yy, b.id);
                            let w_mat = if wh % 4 == 0 {
                                basement_cracked_id
                            } else if wh % 3 == 0 {
                                basement_cobble_id
                            } else {
                                basement_stone_id
                            };
                            world.set_block_id(fx, yy, fz, w_mat);
                        }
                    } else {
                        let is_landing = (fx, fz) == b_entry_in;
                        for yy in (b_floor_y + 1)..=b_ceil_y {
                            if !is_landing && yy == b_ceil_y {
                                if !cfg.post_war.enabled && (fx - x0 + fz - z0).rem_euclid(5) == 0 && (fx - x0).rem_euclid(2) == 0 {
                                    world.set_block_id(fx, yy, fz, hanging_lantern_id);
                                } else if h % 19 == 0 {
                                    world.set_block_id(fx, yy, fz, cobweb_id);
                                } else {
                                    world.set_block_id(fx, yy, fz, air_id);
                                }
                            } else if !is_landing && yy == b_floor_y + 1 {
                                let near_b_wall = !is_interior_col(fx, fz);
                                if near_b_wall && h % 5 == 0 {
                                    let prop = match h % 4 {
                                        0 => barrel_id,
                                        1 => chest_id,
                                        2 => furnace_id,
                                        _ => crafting_id,
                                    };
                                    world.set_block_id(fx, yy, fz, prop);
                                } else if near_b_wall && h % 13 == 0 {
                                    world.set_block_id(fx, yy, fz, bookshelf_id);
                                } else {
                                    world.set_block_id(fx, yy, fz, air_id);
                                }
                            } else {
                                world.set_block_id(fx, yy, fz, air_id);
                            }
                        }
                    }
                }

                // 2. Mount solid wooden basement door opening onto the exterior stairwell landing
                let b_door_lo = format!("minecraft:spruce_door[facing={out_facing},half=lower,hinge=left]");
                let b_door_hi = format!("minecraft:spruce_door[facing={out_facing},half=upper,hinge=left]");
                world.set_block(bx, b_floor_y + 1, bz, &b_door_lo);
                world.set_block(bx, b_floor_y + 2, bz, &b_door_hi);
                world.set_block_id(bx, b_ceil_y, bz, basement_stone_id);
                placed_doors.push((bx, b_floor_y + 1, bz, bnx, bnz, basement_stone_id));

                // 3. Carve exterior stairwell pit (`приямок`) with descending stone-brick stairs & retaining walls!
                let stair_out_id = world.intern_block(&format!(
                    "minecraft:stone_brick_stairs[facing={out_facing},half=bottom]"
                ));
                let total_d = 1 + rise_needed;
                for dd in 1..=total_d {
                    let cx_p = bx + bnx * dd;
                    let cz_p = bz + bnz * dd;
                    let local_sy = world.get_surface_y(cx_p, cz_p);
                    let clear_top = local_sy.max(start_y) + 2;
                    let step_y = if dd == 1 {
                        b_floor_y
                    } else {
                        b_floor_y + (dd - 1)
                    };
                    world.set_block_id(cx_p, step_y - 1, cz_p, basement_cobble_id);
                    if dd == 1 {
                        world.set_block_id(cx_p, step_y, cz_p, basement_stone_id);
                    } else {
                        for fy in b_floor_y..step_y {
                            world.set_block_id(cx_p, fy, cz_p, basement_cobble_id);
                        }
                        world.set_block_id(cx_p, step_y, cz_p, stair_out_id);
                    }
                    for cy in (step_y + 1)..=clear_top {
                        world.set_block_id(cx_p, cy, cz_p, air_id);
                    }
                    for side in [-1i32, 1i32] {
                        let wx = cx_p + tx * side;
                        let wz = cz_p + tz * side;
                        let wsy = world.get_surface_y(wx, wz);
                        for wy in b_floor_y..=wsy {
                            let w_mat = if (wx + wz + wy) % 3 == 0 {
                                basement_cobble_id
                            } else {
                                basement_stone_id
                            };
                            world.set_block_id(wx, wy, wz, w_mat);
                        }
                        if dd == 1 && side == 1 && !cfg.post_war.enabled {
                            // Standing lantern marking the basement entrance clearly from the street!
                            world.set_block_id(wx, wsy + 1, wz, lantern_id);
                        } else if dd < total_d {
                            world.set_block_id(wx, wsy + 1, wz, basement_rail_id);
                        }
                    }
                }
                // Flat clear landing right at the top of the exterior basement stairs (flush with final stair top!)
                let top_x = bx + bnx * (total_d + 1);
                let top_z = bz + bnz * (total_d + 1);
                if world.in_bounds_xz(top_x, top_z) {
                    let top_g = world.get_surface_y(top_x, top_z);
                    let target_top = b_floor_y + rise_needed;
                    for fy in top_g.min(target_top)..=target_top {
                        world.set_block_id(top_x, fy, top_z, basement_stone_id);
                    }
                    world.set_block_id(top_x, target_top + 1, top_z, air_id);
                    world.set_block_id(top_x, target_top + 2, top_z, air_id);
                }
            }
        }

        // Place custom glowing item-frame address plaque + wall sign on EVERY house/building!
        // (If a tiny building had no door_pos, pick the best road-facing exterior wall cell for its plaque.)
        let anchor_pos: Option<(i32, i32)> = door_pos.or_else(|| {
            if skip_auto_num || footprint.len() < 4 {
                return None;
            }
            let mut best: Option<(i32, i32)> = None;
            let mut best_d = f64::MAX;
            for &(x, z) in &footprint {
                let ow = !is_in(x - 1, z);
                let oe = !is_in(x + 1, z);
                let on = !is_in(x, z - 1);
                let os = !is_in(x, z + 1);
                if (ow as u8 + oe as u8 + on as u8 + os as u8) != 1 {
                    continue;
                }
                let d = if !road_pts.is_empty() {
                    road_pts
                        .iter()
                        .map(|&(rx, rz)| (rx - x as f64).powi(2) + (rz - z as f64).powi(2))
                        .fold(f64::MAX, f64::min)
                } else {
                    (x - cx).pow(2) as f64 + (z - z1).pow(2) as f64
                };
                if d < best_d {
                    best_d = d;
                    best = Some((x, z));
                }
            }
            best
        });

        if let Some((dx, dz)) = anchor_pos {
            let has_info = matched_name.is_some() || matched_num.is_some() || matched_street.is_some();
            if has_info {
                let ow = !is_in(dx - 1, dz);
                let oe = !is_in(dx + 1, dz);
                let on = !is_in(dx, dz - 1);
                let os = !is_in(dx, dz + 1);
                let (snx, snz, sfacing) = if os {
                    (0, 1, "south")
                } else if on {
                    (0, -1, "north")
                } else if oe {
                    (1, 0, "east")
                } else if ow {
                    (-1, 0, "west")
                } else {
                    (0, 1, "south")
                };

                // 1) Mount the custom glowing item-frame plaque FIRST so signs never steal its prime spot!
                let frame_kind = if is_church {
                    "church"
                } else if is_pharmacy {
                    "pharmacy"
                } else if is_cafe_like {
                    "cafe"
                } else if is_bank {
                    "bank"
                } else if matches!(shop_cat, "supermarket" | "convenience" | "grocery" | "mall" | "butcher") {
                    "supermarket"
                } else if matches!(shop_cat, "school" | "kindergarten" | "university" | "college") {
                    "school"
                } else if matches!(shop_cat, "hospital" | "clinic") {
                    "hospital"
                } else if is_retail {
                    "shop"
                } else if matched_num.is_some() {
                    "house"
                } else {
                    "shop"
                };

                let (frame_title, frame_sub) = if frame_kind == "house" {
                    let num = matched_num.clone().unwrap_or_default();
                    let st = matched_street
                        .as_deref()
                        .map(format_street_full)
                        .unwrap_or_default();
                    (num, st)
                } else {
                    let t = matched_name
                        .clone()
                        .unwrap_or_else(|| poi_category_ru(shop_cat).to_string());
                    let s = if let Some(ref num) = matched_num {
                        if let Some(ref st) = matched_street {
                            format!("{}, д. {num}", format_street_full(st))
                        } else {
                            format!("д. {num}")
                        }
                    } else {
                        matched_cat
                            .as_deref()
                            .map(poi_category_ru)
                            .unwrap_or("")
                            .to_string()
                    };
                    (t, s)
                };

                if !frame_title.is_empty() || !frame_sub.is_empty() {
                    let mc_facing: u8 = match sfacing {
                        "north" => 2,
                        "south" => 3,
                        "west" => 4,
                        _ => 5,
                    };
                    let candidates = [
                        (1i32, start_y + 2),
                        (-1i32, start_y + 2),
                        (2i32, start_y + 2),
                        (-2i32, start_y + 2),
                        (1i32, start_y + 3),
                        (-1i32, start_y + 3),
                        (0i32, start_y + 3),
                        (0i32, start_y + 2),
                    ];
                    for (k, fy) in candidates {
                        let wx = dx + k * snz;
                        let wz = dz - k * snx;
                        let fx = wx + snx;
                        let fz = wz + snz;
                        if door_pos.is_some() && (Some((wx, wz)) == second_door_pos || (k == 0 && fy <= start_y + 2)) {
                            continue;
                        }
                        if !is_in(wx, wz) || !world.in_bounds(fx, fy, fz) {
                            continue;
                        }
                        let back_id = world.get_block_id(wx, fy, wz);
                        if back_id == 0 {
                            continue;
                        }
                        let back_nm = world.block_name(back_id);
                        if back_nm.contains("_door") {
                            continue;
                        }
                        if world.get_block_id(fx, fy, fz) == 0 {
                            if world.add_item_frame(crate::world::ItemFrameEntity {
                                x: fx,
                                y: fy,
                                z: fz,
                                facing: mc_facing,
                                kind: frame_kind.to_string(),
                                title: frame_title.clone(),
                                subtitle: frame_sub.clone(),
                            }) {
                                signs_placed += 1;
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    // Final door sanity pass: remove any door blocked on either side by a wall/glass/neighbor building
    // (including overlaps between adjacent OSM buildings and building:part volumes!).
    let is_door_clearance_ok = |w: &VoxelWorld, px: i32, py: i32, pz: i32| -> bool {
        if !w.in_bounds(px, py, pz) {
            return false;
        }
        let id = w.get_block_id(px, py, pz);
        if id == 0 {
            return true;
        }
        let raw = w.block_name(id);
        let nm = raw.split('[').next().unwrap_or(raw);
        nm.ends_with("_door")
            || nm.ends_with("_carpet")
            || nm.ends_with("_sign")
            || nm.ends_with("_stairs")
            || nm.ends_with("_slab")
            || nm.ends_with("_leaves")
            || nm == "minecraft:lantern"
            || nm == "minecraft:poppy"
            || nm == "minecraft:dandelion"
            || nm == "minecraft:cornflower"
            || nm == "minecraft:oxeye_daisy"
            || nm == "minecraft:azure_bluet"
            || nm == "minecraft:allium"
            || nm == "minecraft:short_grass"
            || nm == "minecraft:grass"
            || nm == "minecraft:tall_grass"
            || nm == "minecraft:fern"
            || nm == "minecraft:large_fern"
            || nm == "minecraft:snow"
    };
    for (x, y, z, dx, dz, fallback_wall_id) in placed_doors {
        if !world.in_bounds(x, y, z) {
            continue;
        }
        // Only inspect cells that still hold a door (strip block-state properties!)
        let cur = world.block_name(world.get_block_id(x, y, z));
        let cur_base = cur.split('[').next().unwrap_or(cur);
        if !cur_base.ends_with("_door") {
            continue;
        }
        let front_ok = is_door_clearance_ok(world, x + dx, y, z + dz)
            && is_door_clearance_ok(world, x + dx, y + 1, z + dz);
        let back_ok = is_door_clearance_ok(world, x - dx, y, z - dz)
            && is_door_clearance_ok(world, x - dx, y + 1, z - dz);
        // Only remove doors actually blocked by a solid wall front/back (keeps doors on angled/rotated houses!)
        if !(front_ok && back_ok) {
            world.set_block_id(x, y, z, fallback_wall_id);
            if world.in_bounds(x, y + 1, z) {
                let up = world.block_name(world.get_block_id(x, y + 1, z));
                let up_base = up.split('[').next().unwrap_or(up);
                if up_base.ends_with("_door") {
                    world.set_block_id(x, y + 1, z, fallback_wall_id);
                }
            }
            // Remove any orphaned stoop stairs/awnings directly outside a sealed door so no dead-end porch leads into a blank wall!
            for s_d in 1..=2i32 {
                let px = x + dx * s_d;
                let pz = z + dz * s_d;
                if world.in_bounds(px, y - 1, pz) {
                    let st_nm = world.block_name(world.get_block_id(px, y - 1, pz));
                    if st_nm.contains("stone_brick_stairs") {
                        world.set_block_id(px, y - 1, pz, 0);
                    }
                }
                if world.in_bounds(px, y + 2, pz) {
                    let awn_nm = world.block_name(world.get_block_id(px, y + 2, pz));
                    if awn_nm.ends_with("_slab") || awn_nm.ends_with("_wool") {
                        world.set_block_id(px, y + 2, pz, 0);
                    }
                }
            }
        } else {
            // Protect solid door jambs against neighbor-building glass overlaps!
            let tx = -dz;
            let tz = dx;
            for side in [-1i32, 1i32] {
                let jx = x + tx * side;
                let jz = z + tz * side;
                for jy in [y, y + 1] {
                    if world.in_bounds(jx, jy, jz) {
                        let jnm = world.block_name(world.get_block_id(jx, jy, jz));
                        if jnm.contains("glass") {
                            world.set_block_id(jx, jy, jz, fallback_wall_id);
                        }
                    }
                }
            }
        }
    }

    signs_placed
}
