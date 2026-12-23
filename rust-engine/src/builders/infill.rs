//! Smart infill for sparsely mapped villages & towns (like rural Crimea/Russia
//! where OSM has real streets, `landuse=residential`, and POIs, but almost zero
//! drawn building polygons!). Uses real address/POI nodes + ESRI satellite roof
//! colors & contrast along residential streets without touching well-mapped cities.

use crate::builders::{dist_point_to_segment, hash2d, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::{OsmBuilding, OsmData};

fn rotated_rect(cx: f64, cz: f64, ux: f64, uz: f64, half_len: f64, half_wid: f64) -> Vec<(f64, f64)> {
    let nx = -uz;
    let nz = ux;
    vec![
        (cx - ux * half_len - nx * half_wid, cz - uz * half_len - nz * half_wid),
        (cx + ux * half_len - nx * half_wid, cz + uz * half_len - nz * half_wid),
        (cx + ux * half_len + nx * half_wid, cz + uz * half_len + nz * half_wid),
        (cx - ux * half_len + nx * half_wid, cz - uz * half_len + nz * half_wid),
    ]
}

fn nearest_road_dir(osm: &OsmData, px: f64, pz: f64) -> (f64, f64, f64) {
    let mut best_d = f64::MAX;
    let mut best_u = (1.0, 0.0);
    for r in &osm.roads {
        for i in 0..r.points.len().saturating_sub(1) {
            let (ax, az) = r.points[i];
            let (bx, bz) = r.points[i + 1];
            let d = dist_point_to_segment(px, pz, ax, az, bx, bz);
            if d < best_d {
                let len = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt().max(1e-6);
                best_d = d;
                best_u = ((bx - ax) / len, (bz - az) / len);
            }
        }
    }
    (best_d, best_u.0, best_u.1)
}

fn sample_sat_patch(
    sat: &[[u8; 3]],
    w: usize,
    l: usize,
    cx: f64,
    cz: f64,
    half_r: i32,
) -> ([u8; 3], f64, f64) {
    let mut r_sum = 0.0f64;
    let mut g_sum = 0.0f64;
    let mut b_sum = 0.0f64;
    let mut l_sum = 0.0f64;
    let mut l_sq = 0.0f64;
    let mut max_lum = 0.0f64;
    let mut cnt = 0.0f64;
    let ix = cx.round() as i32;
    let iz = cz.round() as i32;
    for dz in -half_r..=half_r {
        for dx in -half_r..=half_r {
            let px = ix + dx;
            let pz = iz + dz;
            if px < 0 || pz < 0 || (px as usize) >= w || (pz as usize) >= l {
                continue;
            }
            let [r, g, b] = sat[pz as usize * w + px as usize];
            let lum = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
            r_sum += r as f64;
            g_sum += g as f64;
            b_sum += b as f64;
            l_sum += lum;
            l_sq += lum * lum;
            if lum > max_lum {
                max_lum = lum;
            }
            cnt += 1.0;
        }
    }
    if cnt <= 0.0 {
        return ([140, 130, 120], 0.0, 0.0);
    }
    let mean_l = l_sum / cnt;
    let std_l = (l_sq / cnt - mean_l * mean_l).max(0.0).sqrt();
    let avg = [
        (r_sum / cnt).round() as u8,
        (g_sum / cnt).round() as u8,
        (b_sum / cnt).round() as u8,
    ];
    (avg, std_l, max_lum)
}

fn osm_roof_color_from_rgb(rgb: [u8; 3]) -> &'static str {
    let [r, g, b] = rgb;
    let ri = r as i32;
    let gi = g as i32;
    let bi = b as i32;
    if ri > gi + 25 && ri > bi + 25 {
        "red"
    } else if bi > ri + 18 && bi > gi + 10 {
        "blue"
    } else if gi > ri + 15 && gi > bi + 15 {
        "green"
    } else if ri > 155 && gi > 130 && bi < 120 {
        "brown"
    } else if ri > 180 && gi > 180 && bi > 180 {
        "white"
    } else if ri < 72 && gi < 72 && bi < 72 {
        "dark_gray"
    } else {
        "gray"
    }
}

/// Synthesize realistic missing buildings from:
/// 1) Unmapped OSM `addr:housenumber` / `shop` / `amenity` nodes.
/// 2) Sparsely mapped `landuse=residential` streets guided by ESRI satellite imagery.
/// Returns number of synthesized buildings added.
pub fn synthesize_missing_buildings(
    osm: &mut OsmData,
    satellite: Option<&[[u8; 3]]>,
    clip_mask: Option<&[bool]>,
    width: usize,
    length: usize,
    cfg: &GenerationConfig,
) -> usize {
    if !cfg.buildings.enabled {
        return 0;
    }

    let scale = cfg.scale_meters_per_block.max(0.25);
    let mut added = 0usize;
    let mut next_id = 900_000_000u64;

    // Collect centers of existing buildings for fast clearance checks
    let mut occupied: Vec<(f64, f64, f64)> = osm
        .buildings
        .iter()
        .map(|b| {
            let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
            let cx = (min_x + max_x) * 0.5;
            let cz = (min_z + max_z) * 0.5;
            let r = ((max_x - min_x).powi(2) + (max_z - min_z).powi(2)).sqrt() * 0.5;
            (cx, cz, r.max(2.0))
        })
        .collect();

    let in_active_area = |x: f64, z: f64| -> bool {
        let ix = x.round() as i32;
        let iz = z.round() as i32;
        if ix < 4 || iz < 4 || (ix as usize) + 4 >= width || (iz as usize) + 4 >= length {
            return false;
        }
        if let Some(mask) = clip_mask {
            return mask[iz as usize * width + ix as usize];
        }
        true
    };

    let has_forbidden_landuse = |x: f64, z: f64| -> bool {
        for lu in &osm.landuses {
            if matches!(
                lu.kind.as_str(),
                "farmland" | "forest" | "wood" | "cemetery" | "park" | "wetland" | "meadow" | "pitch" | "water"
            ) && point_in_polygon(x, z, &lu.polygon)
            {
                return true;
            }
        }
        for wp in &osm.water_polys {
            if point_in_polygon(x, z, &wp.polygon) {
                return true;
            }
        }
        false
    };

    let in_residential_zone = |x: f64, z: f64| -> bool {
        for lu in &osm.landuses {
            if lu.kind == "residential" && point_in_polygon(x, z, &lu.polygon) {
                return true;
            }
        }
        false
    };

    let has_residential_poly = osm.landuses.iter().any(|l| l.kind == "residential");

    let clear_of_roads = |x: f64, z: f64, min_extra_m: f64| -> bool {
        for r in &osm.roads {
            let half_w = (r.width_m / scale * 0.5).clamp(1.0, 14.0);
            let req = half_w + min_extra_m / scale;
            for i in 0..r.points.len().saturating_sub(1) {
                let (ax, az) = r.points[i];
                let (bx, bz) = r.points[i + 1];
                if dist_point_to_segment(x, z, ax, az, bx, bz) < req {
                    return false;
                }
            }
        }
        for ww in &osm.waterways {
            let half_w = (ww.width_m / scale * 0.5).clamp(1.5, 12.0) + 4.0 / scale;
            for i in 0..ww.points.len().saturating_sub(1) {
                let (ax, az) = ww.points[i];
                let (bx, bz) = ww.points[i + 1];
                if dist_point_to_segment(x, z, ax, az, bx, bz) < half_w {
                    return false;
                }
            }
        }
        true
    };

    let clear_of_buildings = |occ: &[(f64, f64, f64)], x: f64, z: f64, rad_blocks: f64| -> bool {
        for &(ox, oz, orad) in occ {
            let d = ((x - ox).powi(2) + (z - oz).powi(2)).sqrt();
            if d < orad + rad_blocks {
                return false;
            }
        }
        true
    };

    // 1. Always materialize unmapped OSM `addr:housenumber` / `shop` / `amenity` nodes as real buildings!
    let poi_snapshot = osm.pois.clone();
    for poi in &poi_snapshot {
        if !in_active_area(poi.x, poi.z) {
            continue;
        }
        if poi.addr_housenumber.is_none()
            && !matches!(
                poi.category.as_deref(),
                Some(
                    "supermarket"
                        | "convenience"
                        | "shop"
                        | "bakery"
                        | "pharmacy"
                        | "cafe"
                        | "restaurant"
                        | "post_office"
                        | "bank"
                        | "school"
                        | "clinic"
                        | "hospital"
                )
            )
        {
            continue;
        }
        // Skip if already inside any existing building polygon
        let already_inside = osm
            .buildings
            .iter()
            .any(|b| point_in_polygon(poi.x, poi.z, &b.polygon));
        if already_inside {
            continue;
        }
        let (_, ux, uz) = nearest_road_dir(osm, poi.x, poi.z);
        let hl = 6.5 / scale;
        let hw = 5.0 / scale;
        let poly = rotated_rect(poi.x, poi.z, ux, uz, hl, hw);
        let is_shop = matches!(
            poi.category.as_deref(),
            Some("supermarket" | "convenience" | "shop" | "bakery" | "pharmacy" | "cafe" | "restaurant" | "post_office" | "bank")
        );
        let btype = if is_shop {
            "retail"
        } else if poi.category.as_deref() == Some("school") {
            "school"
        } else {
            "house"
        };
        let roof_col = satellite
            .map(|sat| {
                let (rgb, _, _) = sample_sat_patch(sat, width, length, poi.x, poi.z, (3.5 / scale).ceil() as i32);
                osm_roof_color_from_rgb(rgb).to_string()
            });
        osm.buildings.push(OsmBuilding {
            id: next_id,
            polygon: poly,
            holes: Vec::new(),
            is_part: false,
            height_m: 0.0,
            levels: if is_shop { 1 } else { 1 },
            flats: 0,
            roof_levels: 0,
            min_height_m: 0.0,
            min_level: 0,
            material: None,
            color: None,
            roof_shape: if is_shop { "flat".to_string() } else { "gabled".to_string() },
            has_explicit_roof_shape: false,
            roof_color: roof_col,
            roof_material: None,
            roof_height_m: 0.0,
            building_type: btype.to_string(),
            building_use: poi.category.clone(),
            name: poi.name.clone(),
            addr_housenumber: poi.addr_housenumber.clone(),
            addr_street: poi.addr_street.clone(),
        });
        occupied.push((poi.x, poi.z, hl.max(hw) + 1.5 / scale));
        next_id += 1;
        added += 1;
    }

    // 2. Sparsely mapped village infill along real residential/unclassified streets!
    // Check overall residential building density so well-mapped cities (Moscow, Sudzha, etc.) are NEVER modified.
    let res_roads_len_m: f64 = osm
        .roads
        .iter()
        .filter(|r| matches!(r.highway_type.as_str(), "residential" | "living_street" | "unclassified"))
        .map(|r| {
            let mut sum = 0.0;
            for i in 0..r.points.len().saturating_sub(1) {
                sum += ((r.points[i + 1].0 - r.points[i].0).powi(2)
                    + (r.points[i + 1].1 - r.points[i].1).powi(2))
                .sqrt()
                    * scale;
            }
            sum
        })
        .sum();

    if res_roads_len_m < 80.0 {
        return added;
    }

    // Only activate street infill if OSM has fewer than 1 mapped building per 45m of residential road!
    let existing_count = osm.buildings.len();
    let expected_min = (res_roads_len_m / 45.0).max(12.0);
    if (existing_count as f64) >= expected_min {
        return added;
    }

    // Collect candidate lots along residential streets (both sides, authentic village spacing)
    let roads_snap = osm.roads.clone();
    let max_infill = 420usize;
    let mut infill_added = 0usize;

    for (r_idx, road) in roads_snap.iter().enumerate() {
        if !matches!(
            road.highway_type.as_str(),
            "residential" | "living_street" | "unclassified" | "secondary"
        ) {
            continue;
        }
        // Only place houses along secondary roads if explicitly inside landuse=residential!
        let require_res_poly = road.highway_type == "secondary" || has_residential_poly;

        let half_w_m = road.width_m.max(4.5) * 0.5;
        let offset_m = half_w_m + 11.5;

        for seg in 0..road.points.len().saturating_sub(1) {
            if infill_added >= max_infill {
                break;
            }
            let (ax, az) = road.points[seg];
            let (bx, bz) = road.points[seg + 1];
            let seg_len_b = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt();
            let seg_len_m = seg_len_b * scale;
            if seg_len_m < 14.0 {
                continue;
            }
            let ux = (bx - ax) / seg_len_b;
            let uz = (bz - az) / seg_len_b;
            let nx = -uz;
            let nz = ux;

            let step_m = 21.0;
            let mut d_m = 10.0;
            while d_m < seg_len_m - 6.0 && infill_added < max_infill {
                let d_b = d_m / scale;
                for side in [-1.0f64, 1.0f64] {
                    let h = hash2d(
                        (r_idx * 131 + seg * 17) as i32,
                        (d_m.round() as i32) * 3 + if side > 0.0 { 1 } else { 2 },
                        cfg.seed,
                    );
                    let jitter_off = ((h % 9) as f64 - 4.0) * 0.7;
                    let off_b = (offset_m + jitter_off) / scale;
                    let cx = ax + ux * d_b + nx * off_b * side;
                    let cz = az + uz * d_b + nz * off_b * side;

                    if !in_active_area(cx, cz) || has_forbidden_landuse(cx, cz) {
                        continue;
                    }
                    if require_res_poly && !in_residential_zone(cx, cz) {
                        continue;
                    }
                    if !clear_of_roads(cx, cz, 5.5) {
                        continue;
                    }

                    // Varied private village house dimensions (9–14m × 7–10m)
                    let hl_m = 4.8 + ((h >> 8) % 24) as f64 * 0.1;
                    let hw_m = 3.6 + ((h >> 16) % 16) as f64 * 0.1;
                    let hl_b = hl_m / scale;
                    let hw_b = hw_m / scale;
                    let foot_rad = (hl_b.powi(2) + hw_b.powi(2)).sqrt() * 0.85;

                    if !clear_of_buildings(&occupied, cx, cz, foot_rad + 2.8 / scale) {
                        continue;
                    }

                    // Satellite check: skip uniform dark green trees / empty flat field patches
                    let mut roof_color: Option<String> = None;
                    if let Some(sat) = satellite {
                        let (rgb, std_l, max_l) = sample_sat_patch(
                            sat,
                            width,
                            length,
                            cx,
                            cz,
                            (4.5 / scale).ceil().max(2.0) as i32,
                        );
                        let is_uniform_empty = std_l < 11.0 && max_l < 135.0;
                        let is_pure_tree = rgb[1] > rgb[0].saturating_add(16) && rgb[1] > rgb[2].saturating_add(16) && max_l < 120.0;
                        if is_uniform_empty || is_pure_tree {
                            continue;
                        }
                        roof_color = Some(osm_roof_color_from_rgb(rgb).to_string());
                    }

                    let poly = rotated_rect(cx, cz, ux, uz, hl_b, hw_b);
                    let levels = if h % 7 == 0 { 2 } else { 1 };
                    let roof_shape = if h % 3 == 0 { "hipped" } else { "gabled" };

                    osm.buildings.push(OsmBuilding {
                        id: next_id,
                        polygon: poly,
                        holes: Vec::new(),
                        is_part: false,
                        height_m: 0.0,
                        levels,
                        flats: 0,
                        roof_levels: 0,
                        min_height_m: 0.0,
                        min_level: 0,
                        material: None,
                        color: None,
                        roof_shape: roof_shape.to_string(),
                        has_explicit_roof_shape: false,
                        roof_color,
                        roof_material: None,
                        roof_height_m: 0.0,
                        building_type: "house".to_string(),
                        building_use: None,
                        name: None,
                        addr_housenumber: None,
                        addr_street: None,
                    });
                    occupied.push((cx, cz, foot_rad));
                    next_id += 1;
                    added += 1;
                    infill_added += 1;
                }
                d_m += step_m;
            }
        }
    }

    added
}
