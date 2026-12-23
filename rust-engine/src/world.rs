use std::collections::HashMap;

pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 319;
#[allow(dead_code)]
pub const WORLD_HEIGHT: usize = 384;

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
    /// For memory efficiency on large 2048x2048 maps, we store a sparse Vec<u16> per column
    /// covering [col_base..=col_top] plus explicit overrides above terrain.
    pub surface_y: Vec<i32>,
    pub biomes: Vec<u8>,
    /// Chunks keyed by (cx, cz), each holding 16x16x24 sections lazily allocated
    pub sections: HashMap<(i32, i32, i32), Box<[u16; 4096]>>,
    /// Optional exact cutout mask (width * length); when Some, writes outside are ignored
    pub clip_mask: Option<Vec<bool>>,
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
            clip_mask: None,
            placed_blocks: 0,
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
        if let Some(&id) = self.palette_map.get(block) {
            return id;
        }
        let id = self.palette.len() as u16;
        self.palette.push(block.to_string());
        self.palette_map.insert(block.to_string(), id);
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
