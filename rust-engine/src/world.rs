use std::collections::HashMap;

pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;
#[allow(dead_code)]
pub const WORLD_HEIGHT: usize = 384;

#[derive(Debug, Clone)]
pub struct SignEntity {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub lines: [String; 4],
}

#[derive(Debug, Clone)]
pub struct ItemFrameEntity {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// Minecraft facing byte: 2=north(-z), 3=south(+z), 4=west(-x), 5=east(+x)
    pub facing: u8,
    pub kind: String,
    pub title: String,
    pub subtitle: String,
}

/// Compact block-state voxel buffer with string interning and per-column biomes & heightmap.
pub struct VoxelWorld {
    pub width: usize,
    pub length: usize,
    /// Block palette strings (index 0 is always "minecraft:air")
    pub palette: Vec<String>,
    palette_map: HashMap<String, u16>,
    /// Biome palette strings (index 0 is always "minecraft:plains")
    pub biome_palette: Vec<String>,
    biome_map: HashMap<String, u8>,
    /// Sparse columns: each (x, z) stores blocks from MIN_Y..=top_y or direct map for speed.
    /// For memory efficiency on large 4096x4096 maps, we store a sparse Vec<u16> per column
    /// covering [col_base..=col_top] plus explicit overrides above terrain.
    pub surface_y: Vec<i32>,
    pub biomes: Vec<u8>,
    /// Chunks keyed by (cx, cz), each holding 16x16x24 sections lazily allocated
    pub sections: HashMap<(i32, i32, i32), Box<[u16; 4096]>>,
    /// Placed sign block entities (real house numbers, shop names, street addresses)
    pub signs: HashMap<(i32, i32), Vec<SignEntity>>,
    /// Placed glow item frames holding custom 128x128 house plaques & shop logo maps
    pub item_frames: HashMap<(i32, i32), Vec<ItemFrameEntity>>,
    /// Optional exact cutout mask (width * length); when Some, writes outside are ignored
    pub clip_mask: Option<Vec<bool>>,
    /// Global block exclusions -> smart replacement base block ID
    pub excluded_map: HashMap<String, String>,
    pub placed_blocks: u64,
}

impl VoxelWorld {
    pub fn new(width: usize, length: usize) -> Self {
        let mut palette_map = HashMap::new();
        palette_map.insert("minecraft:air".to_string(), 0);
        let mut biome_map = HashMap::new();
        biome_map.insert("minecraft:plains".to_string(), 0);

        Self {
            width,
            length,
            palette: vec!["minecraft:air".to_string()],
            palette_map,
            biome_palette: vec!["minecraft:plains".to_string()],
            biome_map,
            surface_y: vec![64; width * length],
            biomes: vec![0; width * length],
            sections: HashMap::new(),
            signs: HashMap::new(),
            item_frames: HashMap::new(),
            clip_mask: None,
            excluded_map: HashMap::new(),
            placed_blocks: 0,
        }
    }

    #[allow(dead_code)]
    pub fn add_sign(&mut self, x: i32, y: i32, z: i32, lines: [String; 4]) -> bool {
        if !self.in_bounds(x, y, z) || !self.is_clipped_in(x, z) {
            return false;
        }
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        self.signs
            .entry((cx, cz))
            .or_default()
            .push(SignEntity { x, y, z, lines });
        true
    }

    pub fn add_item_frame(&mut self, frame: ItemFrameEntity) -> bool {
        if !self.in_bounds(frame.x, frame.y, frame.z) || !self.is_clipped_in(frame.x, frame.z) {
            return false;
        }
        let cx = frame.x.div_euclid(16);
        let cz = frame.z.div_euclid(16);
        self.item_frames
            .entry((cx, cz))
            .or_default()
            .push(frame);
        true
    }

    /// Smart fallback block when a user explicitly excludes a block ID in the Blocks tab.
    fn fallback_for_excluded(base: &str) -> &'static str {
        match base {
            // Nature / decorative flora -> simply skip (air)
            "minecraft:short_grass"
            | "minecraft:fern"
            | "minecraft:poppy"
            | "minecraft:dandelion"
            | "minecraft:cornflower"
            | "minecraft:oxeye_daisy"
            | "minecraft:seagrass"
            | "minecraft:lily_pad"
            | "minecraft:wheat"
            | "minecraft:lantern"
            | "minecraft:lightning_rod" => "minecraft:air",
            // Terrain & snow
            "minecraft:snow_block" | "minecraft:moss_block" | "minecraft:podzol" | "minecraft:coarse_dirt" => "minecraft:grass_block",
            "minecraft:mud" | "minecraft:farmland" => "minecraft:dirt",
            "minecraft:red_sand" => "minecraft:sand",
            "minecraft:clay" => "minecraft:gravel",
            "minecraft:andesite" | "minecraft:diorite" | "minecraft:granite" | "minecraft:tuff" | "minecraft:deepslate" => "minecraft:stone",
            "minecraft:polished_andesite" => "minecraft:smooth_stone",
            // Leaves -> oak_leaves (or air if oak_leaves also excluded)
            "minecraft:birch_leaves" | "minecraft:spruce_leaves" | "minecraft:dark_oak_leaves"
            | "minecraft:cherry_leaves" | "minecraft:acacia_leaves" | "minecraft:azalea_leaves" => "minecraft:oak_leaves",
            "minecraft:oak_leaves" => "minecraft:air",
            // Wood & logs
            "minecraft:cherry_log" | "minecraft:stripped_spruce_log" | "minecraft:spruce_log" | "minecraft:dark_oak_log" => "minecraft:oak_log",
            "minecraft:spruce_planks" | "minecraft:birch_planks" | "minecraft:dark_oak_planks" | "minecraft:acacia_planks" => "minecraft:oak_planks",
            // Copper & roofs
            "minecraft:oxidized_copper" | "minecraft:weathered_copper" | "minecraft:copper_block" => "minecraft:deepslate_tiles",
            "minecraft:deepslate_tiles" => "minecraft:gray_concrete",
            // Terracotta -> neutral wall/concrete
            "minecraft:pink_terracotta" | "minecraft:yellow_terracotta" | "minecraft:orange_terracotta"
            | "minecraft:light_blue_terracotta" | "minecraft:green_terracotta" | "minecraft:blue_terracotta" => "minecraft:white_terracotta",
            "minecraft:red_terracotta" | "minecraft:brown_terracotta" | "minecraft:terracotta" => "minecraft:bricks",
            "minecraft:cyan_terracotta" | "minecraft:gray_terracotta" => "minecraft:gray_concrete",
            "minecraft:white_terracotta" => "minecraft:light_gray_concrete",
            // Glass & lights
            "minecraft:light_gray_stained_glass" | "minecraft:gray_stained_glass" | "minecraft:black_stained_glass"
            | "minecraft:white_stained_glass" | "minecraft:cyan_stained_glass" | "minecraft:light_blue_stained_glass"
            | "minecraft:yellow_stained_glass" | "minecraft:brown_stained_glass" => "minecraft:glass",
            "minecraft:ochre_froglight" | "minecraft:sea_lantern" => "minecraft:glowstone",
            "minecraft:glowstone" => "minecraft:air",
            // Masonry & walls
            "minecraft:mud_bricks" | "minecraft:bricks" => "minecraft:stone_bricks",
            "minecraft:deepslate_bricks" | "minecraft:chiseled_stone_bricks" => "minecraft:stone_bricks",
            "minecraft:calcite" | "minecraft:smooth_quartz" | "minecraft:quartz_block" => "minecraft:white_concrete",
            "minecraft:sandstone" | "minecraft:cut_sandstone" | "minecraft:smooth_sandstone" => "minecraft:white_concrete",
            "minecraft:polished_blackstone" | "minecraft:black_concrete" => "minecraft:gray_concrete",
            "minecraft:blue_concrete" | "minecraft:lime_concrete" | "minecraft:yellow_concrete" => "minecraft:white_concrete",
            // Water / rails / misc
            "minecraft:water" => "minecraft:air",
            "minecraft:bedrock" => "minecraft:deepslate",
            "minecraft:grass_block" => "minecraft:dirt",
            "minecraft:dirt" => "minecraft:stone",
            "minecraft:sand" => "minecraft:gravel",
            "minecraft:gravel" => "minecraft:stone",
            "minecraft:rail" | "minecraft:iron_bars" | "minecraft:oak_fence" | "minecraft:spruce_fence"
            | "minecraft:dark_oak_fence" | "minecraft:stone_brick_wall" | "minecraft:polished_andesite_wall"
            | "minecraft:cauldron" | "minecraft:oak_stairs" => "minecraft:air",
            _ if base.ends_with("_slab") => "minecraft:air",
            _ if base.ends_with("_door") => "minecraft:air",
            _ => "minecraft:stone",
        }
    }

    pub fn set_excluded_blocks(&mut self, excluded: &[String]) {
        self.excluded_map.clear();
        if excluded.is_empty() {
            return;
        }
        let blocked: std::collections::HashSet<&str> = excluded.iter().map(|s| s.as_str()).collect();
        for b in excluded {
            // Walk fallback chain (up to 6 hops) until we reach an allowed block or air
            let mut cur = Self::fallback_for_excluded(b.as_str());
            for _ in 0..6 {
                if cur == "minecraft:air" || !blocked.contains(cur) {
                    break;
                }
                cur = Self::fallback_for_excluded(cur);
            }
            if cur != "minecraft:air" && blocked.contains(cur) {
                cur = "minecraft:air";
            }
            self.excluded_map.insert(b.clone(), cur.to_string());
        }
    }

    #[inline]
    pub fn is_clipped_in(&self, x: i32, z: i32) -> bool {
        if !self.in_bounds_xz(x, z) {
            return false;
        }
        match &self.clip_mask {
            Some(mask) => mask[z as usize * self.width + x as usize],
            None => true,
        }
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32, z: i32) -> bool {
        x >= 0
            && z >= 0
            && (x as usize) < self.width
            && (z as usize) < self.length
            && y >= MIN_Y
            && y <= MAX_Y
    }

    #[inline]
    pub fn in_bounds_xz(&self, x: i32, z: i32) -> bool {
        x >= 0 && z >= 0 && (x as usize) < self.width && (z as usize) < self.length
    }

    pub fn intern_block(&mut self, block: &str) -> u16 {
        let resolved_owned;
        let effective = if !self.excluded_map.is_empty() {
            let base = block.split('[').next().unwrap_or(block);
            if let Some(rep) = self.excluded_map.get(base) {
                if rep == "minecraft:air" {
                    return 0;
                }
                // Preserve compatible properties (e.g. persistent=true on leaves, facing/half on doors)
                if let Some(idx) = block.find('[') {
                    let props = &block[idx..];
                    if (base.ends_with("_leaves") && rep.ends_with("_leaves"))
                        || (base.ends_with("_door") && rep.ends_with("_door"))
                    {
                        resolved_owned = format!("{rep}{props}");
                        resolved_owned.as_str()
                    } else {
                        rep.as_str()
                    }
                } else {
                    rep.as_str()
                }
            } else {
                block
            }
        } else {
            block
        };
        if let Some(&id) = self.palette_map.get(effective) {
            return id;
        }
        let id = self.palette.len() as u16;
        self.palette.push(effective.to_string());
        self.palette_map.insert(effective.to_string(), id);
        id
    }

    pub fn intern_biome(&mut self, biome: &str) -> u8 {
        if let Some(&id) = self.biome_map.get(biome) {
            return id;
        }
        let id = self.biome_palette.len().min(255) as u8;
        if self.biome_palette.len() < 256 {
            self.biome_palette.push(biome.to_string());
            self.biome_map.insert(biome.to_string(), id);
        }
        id
    }

    #[inline]
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: &str) {
        if !self.in_bounds(x, y, z) {
            return;
        }
        let id = self.intern_block(block);
        self.set_block_id(x, y, z, id);
    }

    #[inline]
    pub fn set_block_id(&mut self, x: i32, y: i32, z: i32, id: u16) {
        if !self.in_bounds(x, y, z) || !self.is_clipped_in(x, z) {
            return;
        }
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let sy = y.div_euclid(16);
        let lx = x.rem_euclid(16) as usize;
        let ly = y.rem_euclid(16) as usize;
        let lz = z.rem_euclid(16) as usize;
        let idx = (ly << 8) | (lz << 4) | lx;

        let sec = self
            .sections
            .entry((cx, sy, cz))
            .or_insert_with(|| Box::new([0u16; 4096]));
        if sec[idx] == 0 && id != 0 {
            self.placed_blocks += 1;
        }
        sec[idx] = id;
    }

    #[inline]
    pub fn get_block_id(&self, x: i32, y: i32, z: i32) -> u16 {
        if !self.in_bounds(x, y, z) {
            return 0;
        }
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let sy = y.div_euclid(16);
        let lx = x.rem_euclid(16) as usize;
        let ly = y.rem_euclid(16) as usize;
        let lz = z.rem_euclid(16) as usize;
        let idx = (ly << 8) | (lz << 4) | lx;
        self.sections.get(&(cx, sy, cz)).map_or(0, |s| s[idx])
    }

    #[inline]
    pub fn get_surface_y(&self, x: i32, z: i32) -> i32 {
        if !self.in_bounds_xz(x, z) {
            return 64;
        }
        self.surface_y[z as usize * self.width + x as usize]
    }

    #[inline]
    pub fn set_surface_y(&mut self, x: i32, z: i32, y: i32) {
        if self.in_bounds_xz(x, z) {
            self.surface_y[z as usize * self.width + x as usize] = y.clamp(MIN_Y + 4, MAX_Y - 1);
        }
    }

    #[inline]
    pub fn set_biome(&mut self, x: i32, z: i32, biome: &str) {
        if self.in_bounds_xz(x, z) {
            let id = self.intern_biome(biome);
            self.biomes[z as usize * self.width + x as usize] = id;
        }
    }

    #[inline]
    pub fn get_biome_name(&self, x: i32, z: i32) -> &str {
        if !self.in_bounds_xz(x, z) {
            return "minecraft:plains";
        }
        let id = self.biomes[z as usize * self.width + x as usize] as usize;
        self.biome_palette
            .get(id)
            .map(|s| s.as_str())
            .unwrap_or("minecraft:plains")
    }

    pub fn block_name(&self, id: u16) -> &str {
        self.palette
            .get(id as usize)
            .map(|s| s.as_str())
            .unwrap_or("minecraft:air")
    }

    /// Find highest non-air block at (x, z)
    pub fn highest_solid_y(&self, x: i32, z: i32) -> (i32, u16) {
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let lx = x.rem_euclid(16) as usize;
        let lz = z.rem_euclid(16) as usize;
        for sy in (-4..20).rev() {
            if let Some(sec) = self.sections.get(&(cx, sy, cz)) {
                for ly in (0..16).rev() {
                    let id = sec[(ly << 8) | (lz << 4) | lx];
                    if id != 0 {
                        return (sy * 16 + ly as i32, id);
                    }
                }
            }
        }
        (MIN_Y, 0)
    }
}
