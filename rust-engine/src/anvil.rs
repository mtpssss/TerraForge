use crate::config::GenerationConfig;
use crate::map_art;
use crate::nbt::NbtTag;
use crate::world::VoxelWorld;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Parse "minecraft:oak_stairs[facing=north,half=bottom]" into (Name, Properties map),
/// remapping version-sensitive block IDs across MC 1.18.2 - 1.21.5.
fn parse_block_state(s: &str, data_version: i32) -> NbtTag {
    let base = s.split('[').next().unwrap_or(s);
    let props_part = s.find('[').map(|i| &s[i..]).unwrap_or("");
    let remapped_base = match base {
        "minecraft:short_grass" if data_version < 3700 => "minecraft:grass",
        "minecraft:cherry_leaves" if data_version < 3463 => "minecraft:azalea_leaves",
        "minecraft:cherry_log" if data_version < 3463 => "minecraft:birch_log",
        "minecraft:mud" if data_version < 3105 => "minecraft:dirt",
        "minecraft:packed_mud" if data_version < 3105 => "minecraft:coarse_dirt",
        "minecraft:mud_bricks" if data_version < 3105 => "minecraft:bricks",
        "minecraft:ochre_froglight" if data_version < 3105 => "minecraft:glowstone",
        _ => base,
    };
    let remapped_owned = format!("{remapped_base}{props_part}");
    let remapped = remapped_owned.as_str();
    let mut comp = NbtTag::compound();
    if let Some(bracket) = remapped.find('[') {
        let name = &remapped[..bracket];
        let props_str = remapped[bracket + 1..].trim_end_matches(']');
        comp.insert("Name".to_string(), NbtTag::String(name.to_string()));
        let mut props = NbtTag::compound();
        for pair in props_str.split(',') {
            if let Some((k, v)) = pair.split_once('=') {
                props.insert(k.trim().to_string(), NbtTag::String(v.trim().to_string()));
            }
        }
        if !props.is_empty() {
            comp.insert("Properties".to_string(), NbtTag::Compound(props));
        }
    } else {
        comp.insert("Name".to_string(), NbtTag::String(remapped.to_string()));
    }
    NbtTag::Compound(comp)
}

/// Pack indices into 64-bit longs (Minecraft 1.16+ non-spanning packing!)
fn pack_indices(indices: &[usize], bits_per_entry: usize) -> Vec<i64> {
    let entries_per_long = 64 / bits_per_entry;
    let num_longs = (indices.len() + entries_per_long - 1) / entries_per_long;
    let mask = (1u64 << bits_per_entry) - 1;
    let mut longs = vec![0i64; num_longs];
    for (i, &val) in indices.iter().enumerate() {
        let long_idx = i / entries_per_long;
        let bit_offset = (i % entries_per_long) * bits_per_entry;
        longs[long_idx] |= ((val as u64 & mask) << bit_offset) as i64;
    }
    longs
}

fn build_chunk_nbt(world: &VoxelWorld, cx: i32, cz: i32, data_version: i32) -> NbtTag {
    let mut root = NbtTag::compound();
    root.insert("DataVersion".to_string(), NbtTag::Int(data_version));
    root.insert("xPos".to_string(), NbtTag::Int(cx));
    root.insert("yPos".to_string(), NbtTag::Int(-4));
    root.insert("zPos".to_string(), NbtTag::Int(cz));
    root.insert("Status".to_string(), NbtTag::String("minecraft:full".to_string()));
    root.insert("LastUpdate".to_string(), NbtTag::Long(0));
    root.insert("InhabitedTime".to_string(), NbtTag::Long(0));
    root.insert("isLightOn".to_string(), NbtTag::Byte(0));

    let mut sections_list = Vec::with_capacity(24);
    for sy in -4..20 {
        let mut sec = NbtTag::compound();
        sec.insert("Y".to_string(), NbtTag::Byte(sy as i8));

        // Build block_states palette for this 16x16x16 section
        let mut local_palette: Vec<u16> = Vec::new();
        let mut local_map: HashMap<u16, usize> = HashMap::new();
        let mut indices = vec![0usize; 4096];

        if let Some(raw_sec) = world.sections.get(&(cx, sy, cz)) {
            for (i, &gid) in raw_sec.iter().enumerate() {
                let lid = if let Some(&existing) = local_map.get(&gid) {
                    existing
                } else {
                    let next = local_palette.len();
                    local_palette.push(gid);
                    local_map.insert(gid, next);
                    next
                };
                indices[i] = lid;
            }
        } else {
            local_palette.push(0);
        }

        let mut block_states = NbtTag::compound();
        let palette_tags: Vec<NbtTag> = local_palette
            .iter()
            .map(|&gid| parse_block_state(world.block_name(gid), data_version))
            .collect();
        block_states.insert("palette".to_string(), NbtTag::List(10, palette_tags));

        if local_palette.len() > 1 {
            let bits = (local_palette.len() as f64).log2().ceil() as usize;
            let bits = bits.max(4);
            block_states.insert("data".to_string(), NbtTag::LongArray(pack_indices(&indices, bits)));
        }
        sec.insert("block_states".to_string(), NbtTag::Compound(block_states));

        // Biomes 4x4x4 for this section
        let mut biome_palette: Vec<String> = Vec::new();
        let mut biome_map: HashMap<String, usize> = HashMap::new();
        let mut b_indices = vec![0usize; 64];
        for bz in 0..4 {
            for bx in 0..4 {
                let wx = cx * 16 + bx * 4 + 2;
                let wz = cz * 16 + bz * 4 + 2;
                let bname = world.get_biome_name(wx, wz).to_string();
                let lid = if let Some(&existing) = biome_map.get(&bname) {
                    existing
                } else {
                    let next = biome_palette.len();
                    biome_palette.push(bname.clone());
                    biome_map.insert(bname, next);
                    next
                };
                for by in 0..4usize {
                    b_indices[(by << 4) | ((bz as usize) << 2) | (bx as usize)] = lid;
                }
            }
        }
        let mut biomes_tag = NbtTag::compound();
        let b_tags: Vec<NbtTag> = biome_palette.into_iter().map(NbtTag::String).collect();
        biomes_tag.insert("palette".to_string(), NbtTag::List(8, b_tags));
        if b_indices.iter().any(|&v| v != 0) {
            let b_bits = (biome_map.len() as f64).log2().ceil() as usize;
            let b_bits = b_bits.max(1);
            biomes_tag.insert("data".to_string(), NbtTag::LongArray(pack_indices(&b_indices, b_bits)));
        }
        sec.insert("biomes".to_string(), NbtTag::Compound(biomes_tag));

        sections_list.push(NbtTag::Compound(sec));
    }
    root.insert("sections".to_string(), NbtTag::List(10, sections_list));

    // Heightmaps (9 bits per entry, 256 entries, 37 longs)
    let mut hm_vals = vec![0usize; 256];
    for lz in 0..16 {
        for lx in 0..16 {
            let wx = cx * 16 + lx;
            let wz = cz * 16 + lz;
            let (top_y, _) = world.highest_solid_y(wx, wz);
            hm_vals[(lz * 16 + lx) as usize] = (top_y + 65).clamp(0, 511) as usize;
        }
    }
    let packed_hm = pack_indices(&hm_vals, 9);
    let mut heightmaps = NbtTag::compound();
    heightmaps.insert("MOTION_BLOCKING".to_string(), NbtTag::LongArray(packed_hm.clone()));
    heightmaps.insert("WORLD_SURFACE".to_string(), NbtTag::LongArray(packed_hm));
    root.insert("Heightmaps".to_string(), NbtTag::Compound(heightmaps));

    // Encode real OSM shop/house-number/address signs into chunk block_entities
    let mut block_entities = Vec::new();
    if let Some(chunk_signs) = world.signs.get(&(cx, cz)) {
        for s in chunk_signs {
            let cur_nm = world.block_name(world.get_block_id(s.x, s.y, s.z));
            if !cur_nm.contains("_sign") {
                continue;
            }
            let mut be = NbtTag::compound();
            be.insert("id".to_string(), NbtTag::String("minecraft:sign".to_string()));
            be.insert("x".to_string(), NbtTag::Int(s.x));
            be.insert("y".to_string(), NbtTag::Int(s.y));
            be.insert("z".to_string(), NbtTag::Int(s.z));
            be.insert("keepPacked".to_string(), NbtTag::Byte(0));

            if data_version >= 4325 {
                // MC 1.21.5+ text components are plain literal strings or SNBT compounds (not JSON strings)
                let plain_lines: Vec<NbtTag> = s
                    .lines
                    .iter()
                    .map(|line| NbtTag::String(line.replace(['\r', '\n'], " ")))
                    .collect();
                let mut front = NbtTag::compound();
                front.insert("has_glowing_text".to_string(), NbtTag::Byte(0));
                front.insert("color".to_string(), NbtTag::String("black".to_string()));
                front.insert("messages".to_string(), NbtTag::List(8, plain_lines));
                let mut back = NbtTag::compound();
                back.insert("has_glowing_text".to_string(), NbtTag::Byte(0));
                back.insert("color".to_string(), NbtTag::String("black".to_string()));
                back.insert(
                    "messages".to_string(),
                    NbtTag::List(
                        8,
                        vec![
                            NbtTag::String(String::new()),
                            NbtTag::String(String::new()),
                            NbtTag::String(String::new()),
                            NbtTag::String(String::new()),
                        ],
                    ),
                );
                be.insert("is_waxed".to_string(), NbtTag::Byte(1));
                be.insert("front_text".to_string(), NbtTag::Compound(front));
                be.insert("back_text".to_string(), NbtTag::Compound(back));
            } else {
                let json_lines: Vec<NbtTag> = s
                    .lines
                    .iter()
                    .map(|line| {
                        let clean = line.replace(['\r', '\n'], " ");
                        let escaped = clean.replace('\\', "\\\\").replace('"', "\\\"");
                        NbtTag::String(format!("{{\"text\":\"{escaped}\"}}"))
                    })
                    .collect();

                if data_version >= 3463 {
                    // MC 1.20.x - 1.21.4 front_text / back_text schema (JSON strings)
                    let mut front = NbtTag::compound();
                    front.insert("has_glowing_text".to_string(), NbtTag::Byte(0));
                    front.insert("color".to_string(), NbtTag::String("black".to_string()));
                    front.insert("messages".to_string(), NbtTag::List(8, json_lines));
                    let mut back = NbtTag::compound();
                    back.insert("has_glowing_text".to_string(), NbtTag::Byte(0));
                    back.insert("color".to_string(), NbtTag::String("black".to_string()));
                    back.insert(
                        "messages".to_string(),
                        NbtTag::List(
                            8,
                            vec![
                                NbtTag::String("{\"text\":\"\"}".to_string()),
                                NbtTag::String("{\"text\":\"\"}".to_string()),
                                NbtTag::String("{\"text\":\"\"}".to_string()),
                                NbtTag::String("{\"text\":\"\"}".to_string()),
                            ],
                        ),
                    );
                    be.insert("is_waxed".to_string(), NbtTag::Byte(1));
                    be.insert("front_text".to_string(), NbtTag::Compound(front));
                    be.insert("back_text".to_string(), NbtTag::Compound(back));
                } else {
                    // MC 1.18.2 - 1.19.4 legacy sign schema
                    be.insert("Color".to_string(), NbtTag::String("black".to_string()));
                    be.insert("GlowingText".to_string(), NbtTag::Byte(0));
                    for (i, tag) in json_lines.into_iter().enumerate() {
                        be.insert(format!("Text{}", i + 1), tag);
                    }
                }
            }
            block_entities.push(NbtTag::Compound(be));
        }
    }

    root.insert("block_entities".to_string(), NbtTag::List(10, block_entities));
    root.insert("entities".to_string(), NbtTag::List(10, vec![]));
    root.insert("fluid_ticks".to_string(), NbtTag::List(10, vec![]));
    root.insert("block_ticks".to_string(), NbtTag::List(10, vec![]));
    NbtTag::Compound(root)
}

/// Find a safe, dry, open-air street or ground coordinate near `(tx, tz)` (strictly inside `clip_mask`,
/// never inside a building, over void, water, fire, tree canopies, fences, or high rooftops!).
pub fn find_safe_spot_near(world: &VoxelWorld, tx: i32, tz: i32, max_r: i32) -> [i32; 3] {
    let cx = tx.clamp(0, (world.width.saturating_sub(1)) as i32);
    let cz = tz.clamp(0, (world.length.saturating_sub(1)) as i32);

    let is_passable_headroom = |x: i32, y: i32, z: i32| -> bool {
        for dy in 0..=1 {
            let bid = world.get_block_id(x, y + dy, z);
            if bid == 0 {
                continue;
            }
            let raw = world.block_name(bid);
            let nm = raw.split('[').next().unwrap_or(raw);
            if !matches!(
                nm,
                "minecraft:short_grass"
                    | "minecraft:grass"
                    | "minecraft:fern"
                    | "minecraft:poppy"
                    | "minecraft:dandelion"
                    | "minecraft:cornflower"
                    | "minecraft:oxeye_daisy"
            ) {
                return false;
            }
        }
        true
    };

    let classify_spot = |x: i32, z: i32| -> Option<(u8, i32)> {
        if !world.in_bounds_xz(x, z) || !world.is_clipped_in(x, z) {
            return None;
        }
        let (top_y, top_id) = world.highest_solid_y(x, z);
        if top_id == 0 || top_y <= -60 || top_y >= 310 {
            return None;
        }
        let raw = world.block_name(top_id);
        let nm = raw.split('[').next().unwrap_or(raw);
        if nm.contains("water")
            || nm.contains("lava")
            || nm.contains("fire")
            || nm.contains("campfire")
            || nm.contains("_leaves")
            || nm.contains("_fence")
            || nm.contains("_wall")
            || nm.contains("iron_bars")
            || nm.contains("end_rod")
            || nm.contains("lightning_rod")
            || nm.contains("glass")
            || nm.contains("rail")
        {
            return None;
        }
        let sy = world.get_surface_y(x, z);
        // Reject rooftops/trees/interiors (> 2 blocks above ground surface)
        if top_y > sy + 2 {
            return None;
        }
        // Tier 1: paved street / sidewalk / plaza
        if matches!(
            nm,
            "minecraft:gray_concrete"
                | "minecraft:gray_terracotta"
                | "minecraft:cyan_terracotta"
                | "minecraft:polished_blackstone"
                | "minecraft:smooth_stone"
                | "minecraft:polished_andesite"
                | "minecraft:light_gray_concrete"
                | "minecraft:cobblestone"
                | "minecraft:stone_bricks"
        ) && is_passable_headroom(x, top_y + 1, z)
        {
            return Some((1, top_y + 1));
        }
        // Tier 2: natural open ground
        if matches!(
            nm,
            "minecraft:grass_block"
                | "minecraft:moss_block"
                | "minecraft:sand"
                | "minecraft:gravel"
                | "minecraft:dirt"
                | "minecraft:coarse_dirt"
                | "minecraft:dirt_path"
                | "minecraft:podzol"
                | "minecraft:stone"
                | "minecraft:andesite"
                | "minecraft:snow_block"
        ) && is_passable_headroom(x, top_y + 1, z)
        {
            return Some((2, top_y + 1));
        }
        // Tier 3: short grass/flowers standing on solid ground
        if matches!(
            nm,
            "minecraft:short_grass"
                | "minecraft:grass"
                | "minecraft:fern"
                | "minecraft:poppy"
                | "minecraft:dandelion"
                | "minecraft:cornflower"
                | "minecraft:oxeye_daisy"
        ) && is_passable_headroom(x, top_y, z)
        {
            return Some((2, top_y));
        }
        None
    };

    let mut fallback_ground: Option<(i32, [i32; 3])> = None;
    for r in 0..=max_r {
        let step = if r <= 32 { 1 } else if r <= 128 { 2 } else { 4 };
        let mut dz = -r;
        while dz <= r {
            let mut dx = -r;
            while dx <= r {
                if r == 0 || dx.abs() == r || dz.abs() == r {
                    let px = cx + dx;
                    let pz = cz + dz;
                    if let Some((tier, py)) = classify_spot(px, pz) {
                        if tier == 1 {
                            return [px, py, pz];
                        }
                        if fallback_ground.is_none() {
                            fallback_ground = Some((r, [px, py, pz]));
                        }
                        if let Some((first_r, fb)) = fallback_ground {
                            if r >= first_r + 18 {
                                return fb;
                            }
                        }
                    }
                }
                dx += step;
            }
            dz += step;
        }
    }
    if let Some((_, fb)) = fallback_ground {
        return fb;
    }
    let (sy, _) = world.highest_solid_y(cx, cz);
    [cx, (sy + 2).clamp(64, 315), cz]
}

/// Find a safe, dry, street-level player spawn near the map center.
pub fn find_optimal_spawn(world: &VoxelWorld) -> [i32; 3] {
    let cx = (world.width / 2) as i32;
    let cz = (world.length / 2) as i32;
    let max_r = (world.width.max(world.length) as i32).max(16);
    find_safe_spot_near(world, cx, cz, max_r)
}

pub fn export_anvil_world(
    world: &VoxelWorld,
    cfg: &GenerationConfig,
    world_dir: &Path,
) -> Result<(usize, [i32; 3]), String> {
    let region_dir = world_dir.join("region");
    fs::create_dir_all(&region_dir).map_err(|e| format!("Failed to create region dir: {e}"))?;

    let chunks_x = ((world.width as i32) + 15) / 16;
    let chunks_z = ((world.length as i32) + 15) / 16;

    // Group chunks into 32x32 regions
    let mut regions: BTreeMap<(i32, i32), Vec<(i32, i32)>> = BTreeMap::new();
    for cz in 0..chunks_z {
        for cx in 0..chunks_x {
            regions.entry((cx.div_euclid(32), cz.div_euclid(32))).or_default().push((cx, cz));
        }
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);

    let data_version = cfg.data_version();
    let mut total_chunks = 0usize;

    for ((rx, rz), chunk_list) in regions {
        let mut locations = vec![0u8; 4096];
        let mut timestamps = vec![0u8; 4096];
        let mut body: Vec<u8> = Vec::new();
        let mut current_sector: u32 = 2; // Sectors 0 and 1 are header

        for (cx, cz) in chunk_list {
            let chunk_nbt = build_chunk_nbt(world, cx, cz, data_version);
            let compressed = chunk_nbt
                .write_root_zlib("")
                .map_err(|e| format!("Zlib error on chunk ({cx},{cz}): {e}"))?;

            let payload_len = (compressed.len() + 1) as u32; // +1 for compression byte
            let total_len = payload_len + 4;
            let sector_count = (total_len + 4095) / 4096;

            let lx = cx.rem_euclid(32) as usize;
            let lz = cz.rem_euclid(32) as usize;
            let h_idx = (lx + lz * 32) * 4;

            locations[h_idx] = ((current_sector >> 16) & 0xFF) as u8;
            locations[h_idx + 1] = ((current_sector >> 8) & 0xFF) as u8;
            locations[h_idx + 2] = (current_sector & 0xFF) as u8;
            locations[h_idx + 3] = sector_count.min(255) as u8;

            let ts_bytes = now_secs.to_be_bytes();
            timestamps[h_idx..h_idx + 4].copy_from_slice(&ts_bytes);

            body.extend_from_slice(&payload_len.to_be_bytes());
            body.push(2); // Zlib
            body.extend_from_slice(&compressed);

            let pad = (sector_count * 4096) as usize - total_len as usize;
            if pad > 0 {
                body.resize(body.len() + pad, 0);
            }
            current_sector += sector_count;
            total_chunks += 1;
        }

        let mca_path = region_dir.join(format!("r.{rx}.{rz}.mca"));
        let mut f = File::create(&mca_path).map_err(|e| format!("Failed to write {mca_path:?}: {e}"))?;
        f.write_all(&locations).map_err(|e| e.to_string())?;
        f.write_all(&timestamps).map_err(|e| e.to_string())?;
        f.write_all(&body).map_err(|e| e.to_string())?;
    }

    // Export custom glow_item_frame address plaques & shop logo maps (entities/r.X.Z.mca + data/map_<id>.dat)
    if !world.item_frames.is_empty() {
        let data_dir = world_dir.join("data");
        let entities_dir = world_dir.join("entities");
        fs::create_dir_all(&data_dir).map_err(|e| format!("Failed to create data dir: {e}"))?;
        fs::create_dir_all(&entities_dir).map_err(|e| format!("Failed to create entities dir: {e}"))?;

        let mut map_cache: HashMap<(String, String, String), i32> = HashMap::new();
        let mut next_map_id: i32 = 0;
        let mut entity_regions: BTreeMap<(i32, i32), Vec<(i32, i32, Vec<NbtTag>)>> = BTreeMap::new();
        let mut uuid_counter: i32 = 1;

        for (&(cx, cz), frames) in &world.item_frames {
            let mut ents = Vec::new();
            for fr in frames {
                // Guarantee backing wall is solid & frame cell itself is air (never floating or buried!)
                let (nx, nz, yaw) = match fr.facing {
                    2 => (0i32, -1i32, 180.0f32), // north (-z)
                    3 => (0i32, 1i32, 0.0f32),    // south (+z)
                    4 => (-1i32, 0i32, 90.0f32),  // west (-x)
                    _ => (1i32, 0i32, -90.0f32),  // east (+x)
                };
                if !world.in_bounds(fr.x, fr.y, fr.z)
                    || world.get_block_id(fr.x, fr.y, fr.z) != 0
                    || !world.in_bounds(fr.x - nx, fr.y, fr.z - nz)
                    || world.get_block_id(fr.x - nx, fr.y, fr.z - nz) == 0
                {
                    continue;
                }

                let cache_key = (fr.kind.clone(), fr.title.clone(), fr.subtitle.clone());
                let map_id = if let Some(&id) = map_cache.get(&cache_key) {
                    id
                } else {
                    if next_map_id >= 16000 {
                        continue;
                    }
                    let id = next_map_id;
                    next_map_id += 1;
                    let colors = map_art::render_plaque_map(&fr.kind, &fr.title, &fr.subtitle);
                    let mut mdata = NbtTag::compound();
                    mdata.insert("scale".to_string(), NbtTag::Byte(0));
                    mdata.insert("dimension".to_string(), NbtTag::String("minecraft:overworld".to_string()));
                    mdata.insert("trackingPosition".to_string(), NbtTag::Byte(0));
                    mdata.insert("unlimitedTracking".to_string(), NbtTag::Byte(0));
                    mdata.insert("locked".to_string(), NbtTag::Byte(1));
                    mdata.insert("xCenter".to_string(), NbtTag::Int(0));
                    mdata.insert("zCenter".to_string(), NbtTag::Int(0));
                    mdata.insert("banners".to_string(), NbtTag::List(10, vec![]));
                    mdata.insert("frames".to_string(), NbtTag::List(10, vec![]));
                    mdata.insert("colors".to_string(), NbtTag::ByteArray(colors));

                    let mut mroot = NbtTag::compound();
                    mroot.insert("DataVersion".to_string(), NbtTag::Int(data_version));
                    mroot.insert("data".to_string(), NbtTag::Compound(mdata));
                    let gz = NbtTag::Compound(mroot)
                        .write_root_gzip("")
                        .map_err(|e| format!("Failed to encode map_{id}.dat: {e}"))?;
                    let mp = data_dir.join(format!("map_{id}.dat"));
                    fs::write(&mp, gz).map_err(|e| format!("Failed to write {mp:?}: {e}"))?;
                    map_cache.insert(cache_key, id);
                    id
                };

                let mut item = NbtTag::compound();
                item.insert("id".to_string(), NbtTag::String("minecraft:filled_map".to_string()));
                if data_version >= 3837 {
                    // MC 1.20.5+ Data Components schema
                    item.insert("count".to_string(), NbtTag::Int(1));
                    let mut comps = NbtTag::compound();
                    comps.insert("minecraft:map_id".to_string(), NbtTag::Int(map_id));
                    item.insert("components".to_string(), NbtTag::Compound(comps));
                } else {
                    // MC 1.18.2 - 1.20.4 legacy NBT schema
                    item.insert("Count".to_string(), NbtTag::Byte(1));
                    let mut tag = NbtTag::compound();
                    tag.insert("map".to_string(), NbtTag::Int(map_id));
                    item.insert("tag".to_string(), NbtTag::Compound(tag));
                }

                let mut ent = NbtTag::compound();
                ent.insert("id".to_string(), NbtTag::String("minecraft:glow_item_frame".to_string()));
                ent.insert("TileX".to_string(), NbtTag::Int(fr.x));
                ent.insert("TileY".to_string(), NbtTag::Int(fr.y));
                ent.insert("TileZ".to_string(), NbtTag::Int(fr.z));
                ent.insert("Facing".to_string(), NbtTag::Byte(fr.facing as i8));
                ent.insert("ItemRotation".to_string(), NbtTag::Byte(0));
                ent.insert("Fixed".to_string(), NbtTag::Byte(1));
                ent.insert("Invisible".to_string(), NbtTag::Byte(0));
                ent.insert("Invulnerable".to_string(), NbtTag::Byte(1));
                ent.insert(
                    "Pos".to_string(),
                    NbtTag::List(
                        6,
                        vec![
                            NbtTag::Double(fr.x as f64 + 0.5 - nx as f64 * 0.46875),
                            NbtTag::Double(fr.y as f64 + 0.5),
                            NbtTag::Double(fr.z as f64 + 0.5 - nz as f64 * 0.46875),
                        ],
                    ),
                );
                ent.insert(
                    "Rotation".to_string(),
                    NbtTag::List(5, vec![NbtTag::Float(yaw), NbtTag::Float(0.0)]),
                );
                let uid = uuid_counter;
                uuid_counter += 1;
                ent.insert(
                    "UUID".to_string(),
                    NbtTag::IntArray(vec![0x54464F52u32 as i32, fr.x, fr.z, uid]),
                );
                ent.insert("Item".to_string(), NbtTag::Compound(item));
                ents.push(NbtTag::Compound(ent));
            }
            if !ents.is_empty() {
                entity_regions
                    .entry((cx.div_euclid(32), cz.div_euclid(32)))
                    .or_default()
                    .push((cx, cz, ents));
            }
        }

        if next_map_id > 0 {
            let mut id_data = NbtTag::compound();
            id_data.insert("map".to_string(), NbtTag::Int(next_map_id - 1));
            let mut id_root = NbtTag::compound();
            id_root.insert("DataVersion".to_string(), NbtTag::Int(data_version));
            id_root.insert("data".to_string(), NbtTag::Compound(id_data));
            let gz = NbtTag::Compound(id_root)
                .write_root_gzip("")
                .map_err(|e| format!("Failed to encode idcounts.dat: {e}"))?;
            fs::write(data_dir.join("idcounts.dat"), gz)
                .map_err(|e| format!("Failed to write idcounts.dat: {e}"))?;
        }

        for ((rx, rz), chunk_ents) in entity_regions {
            let mut locations = vec![0u8; 4096];
            let mut timestamps = vec![0u8; 4096];
            let mut body: Vec<u8> = Vec::new();
            let mut current_sector: u32 = 2;

            for (cx, cz, ents) in chunk_ents {
                let mut eroot = NbtTag::compound();
                eroot.insert("DataVersion".to_string(), NbtTag::Int(data_version));
                eroot.insert("Position".to_string(), NbtTag::IntArray(vec![cx, cz]));
                eroot.insert("Entities".to_string(), NbtTag::List(10, ents));
                let compressed = NbtTag::Compound(eroot)
                    .write_root_zlib("")
                    .map_err(|e| format!("Zlib error on entity chunk ({cx},{cz}): {e}"))?;

                let payload_len = (compressed.len() + 1) as u32;
                let total_len = payload_len + 4;
                let sector_count = (total_len + 4095) / 4096;

                let lx = cx.rem_euclid(32) as usize;
                let lz = cz.rem_euclid(32) as usize;
                let h_idx = (lx + lz * 32) * 4;
                locations[h_idx] = ((current_sector >> 16) & 0xFF) as u8;
                locations[h_idx + 1] = ((current_sector >> 8) & 0xFF) as u8;
                locations[h_idx + 2] = (current_sector & 0xFF) as u8;
                locations[h_idx + 3] = sector_count.min(255) as u8;
                timestamps[h_idx..h_idx + 4].copy_from_slice(&now_secs.to_be_bytes());

                body.extend_from_slice(&payload_len.to_be_bytes());
                body.push(2);
                body.extend_from_slice(&compressed);
                let pad = (sector_count * 4096) as usize - total_len as usize;
                if pad > 0 {
                    body.resize(body.len() + pad, 0);
                }
                current_sector += sector_count;
            }

            let emca = entities_dir.join(format!("r.{rx}.{rz}.mca"));
            let mut f = File::create(&emca).map_err(|e| format!("Failed to write {emca:?}: {e}"))?;
            f.write_all(&locations).map_err(|e| e.to_string())?;
            f.write_all(&timestamps).map_err(|e| e.to_string())?;
            f.write_all(&body).map_err(|e| e.to_string())?;
        }
    }

    // Write level.dat with smart safe street/ground spawn
    let [spawn_x, spawn_y, spawn_z] = find_optimal_spawn(world);

    let game_type = match cfg.export.game_mode.as_str() {
        "survival" => 0,
        "adventure" => 2,
        "spectator" => 3,
        _ => 1, // creative
    };

    let mut version_tag = NbtTag::compound();
    version_tag.insert("Id".to_string(), NbtTag::Int(data_version));
    version_tag.insert("Name".to_string(), NbtTag::String(cfg.mc_version.clone()));
    version_tag.insert("Snapshot".to_string(), NbtTag::Byte(0));

    let mut gamerules = NbtTag::compound();
    gamerules.insert(
        "doDaylightCycle".to_string(),
        NbtTag::String(if cfg.export.daylight_cycle { "true" } else { "false" }.to_string()),
    );
    gamerules.insert("doMobSpawning".to_string(), NbtTag::String("false".to_string()));
    gamerules.insert("doWeatherCycle".to_string(), NbtTag::String("false".to_string()));

    // Complete Minecraft 1.18–1.21.5 WorldGenSettings.dimensions (empty map fails Safe Mode!)
    let make_layer = |block: &str, height: i32| -> NbtTag {
        let mut l = NbtTag::compound();
        l.insert("block".to_string(), NbtTag::String(block.to_string()));
        l.insert("height".to_string(), NbtTag::Int(height));
        NbtTag::Compound(l)
    };

    let overworld_gen = if cfg.export.surrounding_world == "normal" {
        let mut ov_biome_src = NbtTag::compound();
        ov_biome_src.insert("type".to_string(), NbtTag::String("minecraft:multi_noise".to_string()));
        ov_biome_src.insert("preset".to_string(), NbtTag::String("minecraft:overworld".to_string()));
        let mut ng = NbtTag::compound();
        ng.insert("type".to_string(), NbtTag::String("minecraft:noise".to_string()));
        ng.insert("settings".to_string(), NbtTag::String("minecraft:overworld".to_string()));
        ng.insert("biome_source".to_string(), NbtTag::Compound(ov_biome_src));
        ng
    } else {
        let (biome_id, layers_vec) = match cfg.export.surrounding_world.as_str() {
            "void" => (
                "minecraft:the_void",
                vec![make_layer("minecraft:air", 1)],
            ),
            "ocean" => (
                "minecraft:ocean",
                vec![
                    make_layer("minecraft:bedrock", 1),
                    make_layer("minecraft:deepslate", 63),
                    make_layer("minecraft:stone", 42),
                    make_layer("minecraft:gravel", 4),
                    make_layer("minecraft:water", 17),
                ],
            ),
            "desert" => (
                "minecraft:desert",
                vec![
                    make_layer("minecraft:bedrock", 1),
                    make_layer("minecraft:deepslate", 63),
                    make_layer("minecraft:stone", 56),
                    make_layer("minecraft:sandstone", 4),
                    make_layer("minecraft:sand", 4),
                ],
            ),
            "snow" => (
                "minecraft:snowy_plains",
                vec![
                    make_layer("minecraft:bedrock", 1),
                    make_layer("minecraft:deepslate", 63),
                    make_layer("minecraft:stone", 59),
                    make_layer("minecraft:dirt", 3),
                    make_layer("minecraft:snow_block", 2),
                ],
            ),
            _ => (
                "minecraft:plains",
                vec![
                    make_layer("minecraft:bedrock", 1),
                    make_layer("minecraft:deepslate", 63),
                    make_layer("minecraft:stone", 59),
                    make_layer("minecraft:dirt", 4),
                    make_layer("minecraft:grass_block", 1),
                ],
            ),
        };
        let mut flat_settings = NbtTag::compound();
        flat_settings.insert("biome".to_string(), NbtTag::String(biome_id.to_string()));
        flat_settings.insert("features".to_string(), NbtTag::Byte(0));
        flat_settings.insert("lakes".to_string(), NbtTag::Byte(0));
        flat_settings.insert("layers".to_string(), NbtTag::List(10, layers_vec));
        flat_settings.insert("structure_overrides".to_string(), NbtTag::List(8, vec![]));

        let mut fg = NbtTag::compound();
        fg.insert("type".to_string(), NbtTag::String("minecraft:flat".to_string()));
        fg.insert("settings".to_string(), NbtTag::Compound(flat_settings));
        fg
    };

    let mut overworld = NbtTag::compound();
    overworld.insert("type".to_string(), NbtTag::String("minecraft:overworld".to_string()));
    overworld.insert("generator".to_string(), NbtTag::Compound(overworld_gen));

    let mut nether_biome_src = NbtTag::compound();
    nether_biome_src.insert("type".to_string(), NbtTag::String("minecraft:multi_noise".to_string()));
    nether_biome_src.insert("preset".to_string(), NbtTag::String("minecraft:nether".to_string()));
    let mut nether_gen = NbtTag::compound();
    nether_gen.insert("type".to_string(), NbtTag::String("minecraft:noise".to_string()));
    nether_gen.insert("settings".to_string(), NbtTag::String("minecraft:nether".to_string()));
    nether_gen.insert("biome_source".to_string(), NbtTag::Compound(nether_biome_src));
    let mut nether = NbtTag::compound();
    nether.insert("type".to_string(), NbtTag::String("minecraft:the_nether".to_string()));
    nether.insert("generator".to_string(), NbtTag::Compound(nether_gen));

    let mut end_biome_src = NbtTag::compound();
    end_biome_src.insert("type".to_string(), NbtTag::String("minecraft:the_end".to_string()));
    let mut end_gen = NbtTag::compound();
    end_gen.insert("type".to_string(), NbtTag::String("minecraft:noise".to_string()));
    end_gen.insert("settings".to_string(), NbtTag::String("minecraft:end".to_string()));
    end_gen.insert("biome_source".to_string(), NbtTag::Compound(end_biome_src));
    let mut the_end = NbtTag::compound();
    the_end.insert("type".to_string(), NbtTag::String("minecraft:the_end".to_string()));
    the_end.insert("generator".to_string(), NbtTag::Compound(end_gen));

    let mut dimensions = NbtTag::compound();
    dimensions.insert("minecraft:overworld".to_string(), NbtTag::Compound(overworld));
    dimensions.insert("minecraft:the_nether".to_string(), NbtTag::Compound(nether));
    dimensions.insert("minecraft:the_end".to_string(), NbtTag::Compound(the_end));

    let mut world_gen = NbtTag::compound();
    world_gen.insert("bonus_chest".to_string(), NbtTag::Byte(0));
    world_gen.insert("seed".to_string(), NbtTag::Long(cfg.seed as i64));
    world_gen.insert("generate_features".to_string(), NbtTag::Byte(0));
    world_gen.insert("dimensions".to_string(), NbtTag::Compound(dimensions));

    let mut data_packs = NbtTag::compound();
    data_packs.insert(
        "Enabled".to_string(),
        NbtTag::List(8, vec![NbtTag::String("vanilla".to_string())]),
    );
    data_packs.insert("Disabled".to_string(), NbtTag::List(8, vec![]));

    let mut data = NbtTag::compound();
    data.insert("DataVersion".to_string(), NbtTag::Int(data_version));
    data.insert("version".to_string(), NbtTag::Int(19133));
    data.insert("Version".to_string(), NbtTag::Compound(version_tag));
    data.insert("LevelName".to_string(), NbtTag::String(cfg.world_name.clone()));
    data.insert("GameType".to_string(), NbtTag::Int(game_type));
    data.insert("allowCommands".to_string(), NbtTag::Byte(1));
    data.insert("initialized".to_string(), NbtTag::Byte(1));
    data.insert("Difficulty".to_string(), NbtTag::Byte(1));
    data.insert("SpawnX".to_string(), NbtTag::Int(spawn_x));
    data.insert("SpawnY".to_string(), NbtTag::Int(spawn_y));
    data.insert("SpawnZ".to_string(), NbtTag::Int(spawn_z));
    data.insert("SpawnAngle".to_string(), NbtTag::Float(0.0));
    data.insert("Time".to_string(), NbtTag::Long(6000));
    data.insert("DayTime".to_string(), NbtTag::Long(6000));
    data.insert("LastPlayed".to_string(), NbtTag::Long((now_secs as i64) * 1000));
    data.insert("DataPacks".to_string(), NbtTag::Compound(data_packs));
    data.insert("GameRules".to_string(), NbtTag::Compound(gamerules));
    data.insert("WorldGenSettings".to_string(), NbtTag::Compound(world_gen));

    let mut root = NbtTag::compound();
    root.insert("Data".to_string(), NbtTag::Compound(data));
    let level_dat = NbtTag::Compound(root)
        .write_root_gzip("")
        .map_err(|e| format!("Failed to compress level.dat: {e}"))?;

    fs::write(world_dir.join("level.dat"), level_dat).map_err(|e| e.to_string())?;
    fs::write(world_dir.join("session.lock"), [0xE2, 0x98, 0x83]).ok();

    Ok((total_chunks, [spawn_x, spawn_y, spawn_z]))
}
