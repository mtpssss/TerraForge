//! Real satellite-imagery roof contour & oriented-footprint detector for sparsely
//! mapped villages & towns (like Chapaevka where OSM has real streets & residential
//! zones, but almost zero drawn building polygons).
//! Instead of stamping random boxes along streets, this segments actual roof blobs
//! directly from the ESRI satellite RGB image, extracts each building's real position,
//! PCA rotation angle, dimensions, and dominant roof color!

use crate::builders::{dist_point_to_segment, point_in_polygon, polygon_bbox};
use crate::config::GenerationConfig;
use crate::sources::osm::{OsmBuilding, OsmData};
use std::collections::VecDeque;

fn rotated_rect_bounds(
    cx: f64,
    cz: f64,
    ux: f64,
    uz: f64,
    min_u: f64,
    max_u: f64,
    min_v: f64,
    max_v: f64,
) -> Vec<(f64, f64)> {
    let nx = -uz;
    let nz = ux;
    vec![
        (cx + ux * min_u + nx * min_v, cz + uz * min_u + nz * min_v),
        (cx + ux * max_u + nx * min_v, cz + uz * max_u + nz * min_v),
        (cx + ux * max_u + nx * max_v, cz + uz * max_u + nz * max_v),
        (cx + ux * min_u + nx * max_v, cz + uz * min_u + nz * max_v),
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

fn osm_roof_color_from_rgb(rgb: [u8; 3]) -> &'static str {
    let [r, g, b] = rgb;
    let ri = r as i32;
    let gi = g as i32;
    let bi = b as i32;
    if ri > gi + 22 && ri > bi + 20 {
        "red"
    } else if bi > ri + 16 && bi > gi + 8 {
        "blue"
    } else if gi > ri + 16 && gi > bi + 12 {
        "green"
    } else if ri > 140 && gi > 118 && bi < 112 {
        "brown"
    } else if ri > 188 && gi > 188 && bi > 188 {
        "white"
    } else if ri < 88 && gi < 88 && bi < 88 {
        "dark_gray"
    } else {
        "gray"
    }
}

/// Classify a satellite RGB pixel as a likely real roof (slate/metal/red/blue/green/terracotta/white).
#[inline]
fn is_roof_pixel(rgb: [u8; 3], local_bg_lum: f64) -> bool {
    let [r, g, b] = rgb;
    let rf = r as f64;
    let gf = g as f64;
    let bf = b as f64;
    let lum = 0.299 * rf + 0.587 * gf + 0.114 * bf;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let sat = if max_c > 1.0 { (max_c - min_c) / max_c } else { 0.0 };
    let greenness = gf - rf.max(bf);

    // Reject deep dark shadows & dull dark vegetation
    if lum < 68.0 {
        return false;
    }
    // 1. Red / terracotta / burgundy metal or tile roofs (unmistakable vs grass/soil)
    if rf >= 102.0 && (rf - gf) >= 18.0 && (rf - bf) >= 16.0 {
        return true;
    }
    // 2. Blue / cyan metal roofs
    if bf >= 92.0 && (bf - rf) >= 16.0 && bf >= gf - 4.0 {
        return true;
    }
    // 3. Saturated painted green roofs (clearly brighter & bluer than dull tree canopies!)
    if gf >= 100.0 && bf >= 74.0 && (gf - rf) >= 18.0 && sat >= 0.24 && lum >= local_bg_lum + 14.0 {
        return true;
    }
    // 4. Bright galvanized / white / corrugated slate roofs standing out clearly above local background
    if greenness < 9.0 && sat < 0.24 && lum >= 142.0 && lum >= local_bg_lum + 22.0 {
        return true;
    }
    // 5. Crisp gray/slate/metal roof contrasting against grassy/earthy yard (common across RU/CIS towns!)
    if greenness < 7.0 && sat < 0.22 && lum >= 88.0 && lum <= 194.0 && (lum - local_bg_lum) >= 18.0 {
        return true;
    }
    // 6. Warm brown/rust tile roof contrasting against surroundings
    if rf >= 112.0 && rf >= gf + 8.0 && gf >= bf + 6.0 && (lum - local_bg_lum) >= 18.0 && lum >= 104.0 {
        return true;
    }
    false
}

/// Detect real buildings directly from ESRI satellite roof blobs + unmapped OSM address/POI nodes.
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

    // 1. Always materialize unmapped OSM `addr:housenumber` / `shop` / `amenity` nodes!
    let poi_snapshot = osm.pois.clone();
    for poi in &poi_snapshot {
        let ix = poi.x.round() as i32;
        let iz = poi.z.round() as i32;
        if ix < 4 || iz < 4 || (ix as usize) + 4 >= width || (iz as usize) + 4 >= length {
            continue;
        }
        if let Some(mask) = clip_mask {
            if !mask[iz as usize * width + ix as usize] {
                continue;
            }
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
        if osm.buildings.iter().any(|b| point_in_polygon(poi.x, poi.z, &b.polygon)) {
            continue;
        }
        let (_, ux, uz) = nearest_road_dir(osm, poi.x, poi.z);
        let hl = (6.0 / scale).max(4.0);
        let hw = (5.0 / scale).max(3.5);
        let poly = rotated_rect_bounds(poi.x, poi.z, ux, uz, -hl, hl, -hw, hw);
        let is_shop = matches!(
            poi.category.as_deref(),
            Some("supermarket" | "convenience" | "shop" | "bakery" | "pharmacy" | "cafe" | "restaurant" | "post_office" | "bank")
        );
        let roof_color = satellite.map(|sat| {
            let rgb = sat[iz as usize * width + ix as usize];
            osm_roof_color_from_rgb(rgb).to_string()
        });
        osm.buildings.push(OsmBuilding {
            id: next_id,
            polygon: poly,
            holes: Vec::new(),
            is_part: false,
            height_m: 0.0,
            levels: 1,
            flats: 0,
            roof_levels: 0,
            min_height_m: 0.0,
            min_level: 0,
            material: None,
            color: None,
            roof_shape: if is_shop { "flat".to_string() } else { "gabled".to_string() },
            has_explicit_roof_shape: false,
            roof_color,
            roof_material: None,
            roof_height_m: 0.0,
            building_type: if is_shop {
                "retail"
            } else if poi.category.as_deref() == Some("school") {
                "school"
            } else {
                "house"
            }
            .to_string(),
            building_use: poi.category.clone(),
            name: poi.name.clone(),
            addr_housenumber: poi.addr_housenumber.clone(),
            addr_street: poi.addr_street.clone(),
        });
        next_id += 1;
        added += 1;
    }

    // 2. Satellite roof-contour detection (ONLY runs when OSM is sparsely mapped & satellite is available!)
    let sat = match satellite {
        Some(s) if s.len() == width * length => s,
        _ => return added,
    };

    let active_roads_len_m: f64 = osm
        .roads
        .iter()
        .filter(|r| {
            matches!(
                r.highway_type.as_str(),
                "residential" | "living_street" | "unclassified" | "service" | "track" | "tertiary" | "secondary"
            )
        })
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
    if active_roads_len_m < 40.0
        && !osm.landuses.iter().any(|l| {
            matches!(
                l.kind.as_str(),
                "residential" | "commercial" | "retail" | "industrial" | "farmyard"
            )
        })
    {
        return added;
    }

    // Build exclusion mask (existing buildings, roads + verge, waterways, water, non-residential zones)
    let mut blocked = vec![false; width * length];

    // Active search zone = UNION of residential/commercial/retail/industrial/farmyard/construction polygons
    // AND corridors along residential/unclassified/service/track/secondary/primary roads!
    // (Previously industrial/farmyard zones & long barns outside residential polygons were completely skipped!)
    let mut allowed = vec![false; width * length];
    for lu in &osm.landuses {
        if !matches!(
            lu.kind.as_str(),
            "residential" | "commercial" | "retail" | "village_green" | "industrial" | "farmyard" | "construction" | "allotments"
        ) {
            continue;
        }
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
        let x0 = (min_x.floor() as i32).max(2);
        let z0 = (min_z.floor() as i32).max(2);
        let x1 = (max_x.ceil() as i32).min(width as i32 - 3);
        let z1 = (max_z.ceil() as i32).min(length as i32 - 3);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                if point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                    allowed[z * width + x] = true;
                }
            }
        }
    }
    let search_r = (58.0 / scale).ceil() as i32;
    for r in &osm.roads {
        if !matches!(
            r.highway_type.as_str(),
            "residential" | "living_street" | "unclassified" | "tertiary" | "secondary" | "primary" | "service" | "track"
        ) {
            continue;
        }
        for i in 0..r.points.len().saturating_sub(1) {
            let (ax, az) = r.points[i];
            let (bx, bz) = r.points[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - search_r).max(2);
            let x1 = (ax.max(bx).ceil() as i32 + search_r).min(width as i32 - 3);
            let z0 = (az.min(bz).floor() as i32 - search_r).max(2);
            let z1 = (az.max(bz).ceil() as i32 + search_r).min(length as i32 - 3);
            if x1 < x0 || z1 < z0 { continue; }
            let sr_f = search_r as f64;
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= sr_f {
                        allowed[z * width + x] = true;
                    }
                }
            }
        }
    }

    // Block forbidden landuses, parking lots (+4m buffer!), airports/aerodromes, military airbases, railways & water polygons
    for lu in &osm.landuses {
        if !matches!(
            lu.kind.as_str(),
            "farmland"
                | "forest"
                | "wood"
                | "cemetery"
                | "park"
                | "wetland"
                | "meadow"
                | "pitch"
                | "water"
                | "parking"
                | "parking_space"
                | "bus_station"
                | "fuel"
                | "car_wash"
                | "marketplace"
                | "plaza"
                | "pedestrian"
                | "military"
                | "railway"
        ) {
            continue;
        }
        let is_lot = matches!(
            lu.kind.as_str(),
            "parking" | "parking_space" | "bus_station" | "fuel" | "car_wash" | "marketplace" | "plaza"
        );
        let pad = if is_lot { (4.0 / scale).ceil() as i32 } else { 0 };
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&lu.polygon);
        let x0 = (min_x.floor() as i32 - pad).max(0);
        let z0 = (min_z.floor() as i32 - pad).max(0);
        let x1 = (max_x.ceil() as i32 + pad).min(width as i32 - 1);
        let z1 = (max_z.ceil() as i32 + pad).min(length as i32 - 1);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                if is_lot || point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &lu.polygon) {
                    blocked[z * width + x] = true;
                }
            }
        }
    }
    // Block parking-lot & electrical-substation POINT nodes (+28m radius for parking lots, +16m for substations)!
    let p_rad = (28.0 / scale).ceil() as i32;
    let p_rad_f = 28.0 / scale;
    for &(px, pz) in &osm.parking_nodes {
        let x0 = (px.floor() as i32 - p_rad).max(0);
        let x1 = (px.ceil() as i32 + p_rad).min(width as i32 - 1);
        let z0 = (pz.floor() as i32 - p_rad).max(0);
        let z1 = (pz.ceil() as i32 + p_rad).min(length as i32 - 1);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                let d = ((x as f64 + 0.5 - px).powi(2) + (z as f64 + 0.5 - pz).powi(2)).sqrt();
                if d <= p_rad_f {
                    blocked[z * width + x] = true;
                }
            }
        }
    }
    // Block service=parking_aisle lanes (+18m buffer — catches supermarket & city parking lots even without polygons!)
    let aisle_hw = 18.0 / scale;
    let aisle_pad = aisle_hw.ceil() as i32;
    for pts in &osm.parking_lines {
        for i in 0..pts.len().saturating_sub(1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - aisle_pad).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + aisle_pad).min(width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - aisle_pad).max(0);
            let z1 = (az.max(bz).ceil() as i32 + aisle_pad).min(length as i32 - 1);
            if x1 < x0 || z1 < z0 { continue; }
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= aisle_hw {
                        blocked[z * width + x] = true;
                    }
                }
            }
        }
    }
    // Block entire airport aerodromes, aprons, helipads, runways & taxiways (+ generous safety buffers)
    // so parked airplanes & concrete runways NEVER turn into fake buildings!
    for ap in &osm.aeroway_polys {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(ap);
        let pad = (12.0 / scale).ceil() as i32;
        let x0 = (min_x.floor() as i32 - pad).max(0);
        let z0 = (min_z.floor() as i32 - pad).max(0);
        let x1 = (max_x.ceil() as i32 + pad).min(width as i32 - 1);
        let z1 = (max_z.ceil() as i32 + pad).min(length as i32 - 1);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                if point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, ap) {
                    blocked[z * width + x] = true;
                }
            }
        }
    }
    for (pts, aw_width_m) in &osm.aeroway_lines {
        let half_w = (*aw_width_m / scale * 0.5) + (24.0 / scale);
        let pad = half_w.ceil() as i32;
        for i in 0..pts.len().saturating_sub(1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - pad).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + pad).min(width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - pad).max(0);
            let z1 = (az.max(bz).ceil() as i32 + pad).min(length as i32 - 1);
            if x1 < x0 || z1 < z0 { continue; }
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= half_w {
                        blocked[z * width + x] = true;
                    }
                }
            }
        }
    }
    // Block railway tracks (+ 8m buffer so freight trains never become long buildings)
    for rw in &osm.railways {
        let half_w = 8.0 / scale;
        let pad = half_w.ceil() as i32;
        for i in 0..rw.points.len().saturating_sub(1) {
            let (ax, az) = rw.points[i];
            let (bx, bz) = rw.points[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - pad).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + pad).min(width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - pad).max(0);
            let z1 = (az.max(bz).ceil() as i32 + pad).min(length as i32 - 1);
            if x1 < x0 || z1 < z0 { continue; }
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= half_w {
                        blocked[z * width + x] = true;
                    }
                }
            }
        }
    }
    for wp in &osm.water_polys {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&wp.polygon);
        let x0 = (min_x.floor() as i32).max(0);
        let z0 = (min_z.floor() as i32).max(0);
        let x1 = (max_x.ceil() as i32).min(width as i32 - 1);
        let z1 = (max_z.ceil() as i32).min(length as i32 - 1);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                if point_in_polygon(x as f64 + 0.5, z as f64 + 0.5, &wp.polygon) {
                    blocked[z * width + x] = true;
                }
            }
        }
    }

    // Block existing OSM buildings (+ 2m buffer)
    let b_buf = (2.0 / scale).ceil() as i32;
    for b in &osm.buildings {
        let (min_x, min_z, max_x, max_z) = polygon_bbox(&b.polygon);
        let x0 = (min_x.floor() as i32 - b_buf).max(0);
        let z0 = (min_z.floor() as i32 - b_buf).max(0);
        let x1 = (max_x.ceil() as i32 + b_buf).min(width as i32 - 1);
        let z1 = (max_z.ceil() as i32 + b_buf).min(length as i32 - 1);
        if x1 < x0 || z1 < z0 { continue; }
        for z in (z0 as usize)..=(z1 as usize) {
            for x in (x0 as usize)..=(x1 as usize) {
                blocked[z * width + x] = true;
            }
        }
    }

    // Block ALL roads & waterways (+ generous verge clearance so NO building spawns on a street or intersection island!)
    for r in &osm.roads {
        let extra_m = match r.highway_type.as_str() {
            "motorway" | "motorway_link" | "trunk" | "trunk_link" | "primary" | "primary_link" => 8.5,
            "secondary" | "secondary_link" | "tertiary" | "tertiary_link" => 6.8,
            _ => 5.2,
        };
        let half_w = (r.width_m / scale * 0.5).clamp(1.2, 16.0) + (extra_m / scale);
        let pad = half_w.ceil() as i32;
        for i in 0..r.points.len().saturating_sub(1) {
            let (ax, az) = r.points[i];
            let (bx, bz) = r.points[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - pad).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + pad).min(width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - pad).max(0);
            let z1 = (az.max(bz).ceil() as i32 + pad).min(length as i32 - 1);
            if x1 < x0 || z1 < z0 { continue; }
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= half_w {
                        blocked[z * width + x] = true;
                    }
                }
            }
        }
    }
    for ww in &osm.waterways {
        let half_w = (ww.width_m / scale * 0.5).clamp(1.5, 12.0) + (3.5 / scale);
        let pad = half_w.ceil() as i32;
        for i in 0..ww.points.len().saturating_sub(1) {
            let (ax, az) = ww.points[i];
            let (bx, bz) = ww.points[i + 1];
            let x0 = (ax.min(bx).floor() as i32 - pad).max(0);
            let x1 = (ax.max(bx).ceil() as i32 + pad).min(width as i32 - 1);
            let z0 = (az.min(bz).floor() as i32 - pad).max(0);
            let z1 = (az.max(bz).ceil() as i32 + pad).min(length as i32 - 1);
            if x1 < x0 || z1 < z0 { continue; }
            for z in (z0 as usize)..=(z1 as usize) {
                for x in (x0 as usize)..=(x1 as usize) {
                    if dist_point_to_segment(x as f64 + 0.5, z as f64 + 0.5, ax, az, bx, bz) <= half_w {
                        blocked[z * width + x] = true;
                    }
                }
            }
        }
    }

    // Build integral luminance image for O(1) wide local background calculation (~24m window)
    let mut lum_grid = vec![0.0f64; width * length];
    let mut integral = vec![0.0f64; (width + 1) * (length + 1)];
    for z in 0..length {
        let mut row_sum = 0.0;
        for x in 0..width {
            let [r, g, b] = sat[z * width + x];
            let lum = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
            lum_grid[z * width + x] = lum;
            row_sum += lum;
            integral[(z + 1) * (width + 1) + (x + 1)] = integral[z * (width + 1) + (x + 1)] + row_sum;
        }
    }

    let bg_r = (26.0 / scale).round().clamp(8.0, 28.0) as i32;
    let mut raw_mask = vec![false; width * length];
    for z in 2..(length.saturating_sub(2)) {
        for x in 2..(width.saturating_sub(2)) {
            let idx = z * width + x;
            if !allowed[idx] || blocked[idx] {
                continue;
            }
            if let Some(cm) = clip_mask {
                if !cm[idx] {
                    continue;
                }
            }
            let x0 = (x as i32 - bg_r).max(0) as usize;
            let z0 = (z as i32 - bg_r).max(0) as usize;
            let x1 = (x as i32 + bg_r).min(width as i32 - 1) as usize;
            let z1 = (z as i32 + bg_r).min(length as i32 - 1) as usize;
            let area = ((x1 - x0 + 1) * (z1 - z0 + 1)) as f64;
            let sum = integral[(z1 + 1) * (width + 1) + (x1 + 1)]
                - integral[z0 * (width + 1) + (x1 + 1)]
                - integral[(z1 + 1) * (width + 1) + x0]
                + integral[z0 * (width + 1) + x0];
            let local_bg = sum / area;
            if is_roof_pixel(sat[idx], local_bg) {
                raw_mask[idx] = true;
            }
        }
    }

    // Morphological 3x3 majority smoothing (removes 1px speckles & bridges chimney gaps on real roofs)
    let mut clean_mask = vec![false; width * length];
    for z in 1..(length.saturating_sub(1)) {
        for x in 1..(width.saturating_sub(1)) {
            let idx = z * width + x;
            if blocked[idx] || !allowed[idx] {
                continue;
            }
            let mut cnt = 0u8;
            for dz in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = (x as i32 + dx) as usize;
                    let nz = (z as i32 + dz) as usize;
                    if raw_mask[nz * width + nx] {
                        cnt += 1;
                    }
                }
            }
            clean_mask[idx] = if raw_mask[idx] { cnt >= 4 } else { cnt >= 6 };
        }
    }

    // 4-connected flood-fill to extract REAL roof blobs & fit PCA-oriented footprints!
    let mut visited = vec![false; width * length];
    let px_area_m2 = scale * scale;
    let min_area_m2 = 38.0;
    let max_area_m2 = 6000.0;
    let min_px = (min_area_m2 / px_area_m2).ceil().max(4.0) as usize;
    let max_px = (max_area_m2 / px_area_m2).floor().max(25.0) as usize;
    let max_detected = 3500usize;
    let mut det_count = 0usize;

    let mut q: VecDeque<(usize, usize)> = VecDeque::new();
    for z in 2..(length.saturating_sub(2)) {
        for x in 2..(width.saturating_sub(2)) {
            if det_count >= max_detected {
                break;
            }
            let start = z * width + x;
            if !clean_mask[start] || visited[start] {
                continue;
            }
            visited[start] = true;
            q.clear();
            q.push_back((x, z));
            let mut pts: Vec<(usize, usize)> = Vec::new();
            let mut r_sum = 0u64;
            let mut g_sum = 0u64;
            let mut b_sum = 0u64;
            let mut min_bx = x;
            let mut max_bx = x;
            let mut min_bz = z;
            let mut max_bz = z;

            while let Some((px, pz)) = q.pop_front() {
                let rgb = sat[pz * width + px];
                r_sum += rgb[0] as u64;
                g_sum += rgb[1] as u64;
                b_sum += rgb[2] as u64;
                if px < min_bx { min_bx = px; }
                if px > max_bx { max_bx = px; }
                if pz < min_bz { min_bz = pz; }
                if pz > max_bz { max_bz = pz; }
                pts.push((px, pz));

                for (nx, nz) in [(px - 1, pz), (px + 1, pz), (px, pz - 1), (px, pz + 1)] {
                    if nx >= 1 && nz >= 1 && nx + 1 < width && nz + 1 < length {
                        let ni = nz * width + nx;
                        if clean_mask[ni] && !visited[ni] {
                            visited[ni] = true;
                            q.push_back((nx, nz));
                        }
                    }
                }
            }

            let n = pts.len();
            if n < min_px || n > max_px {
                continue;
            }

            // Compute PCA centroid & principal orientation directly from the real satellite roof pixels!
            let mut cx = 0.0f64;
            let mut cz = 0.0f64;
            for &(px, pz) in &pts {
                cx += px as f64 + 0.5;
                cz += pz as f64 + 0.5;
            }
            cx /= n as f64;
            cz /= n as f64;

            let mut cxx = 0.0f64;
            let mut czz = 0.0f64;
            let mut cxz = 0.0f64;
            for &(px, pz) in &pts {
                let dx = (px as f64 + 0.5) - cx;
                let dz = (pz as f64 + 0.5) - cz;
                cxx += dx * dx;
                czz += dz * dz;
                cxz += dx * dz;
            }
            // Principal axis angle: 0.5 * atan2(2*cxz, cxx - czz)
            let theta = 0.5 * (2.0 * cxz).atan2(cxx - czz);
            let ux = theta.cos();
            let uz = theta.sin();
            let nx = -uz;
            let nz = ux;

            let mut min_u = f64::MAX;
            let mut max_u = f64::MIN;
            let mut min_v = f64::MAX;
            let mut max_v = f64::MIN;
            for &(px, pz) in &pts {
                let dx = (px as f64 + 0.5) - cx;
                let dz = (pz as f64 + 0.5) - cz;
                let u = dx * ux + dz * uz;
                let v = dx * nx + dz * nz;
                if u < min_u { min_u = u; }
                if u > max_u { max_u = u; }
                if v < min_v { min_v = v; }
                if v > max_v { max_v = v; }
            }

            let obb_len = (max_u - min_u + 1.0).max(2.0);
            let obb_wid = (max_v - min_v + 1.0).max(2.0);
            let obb_area = obb_len * obb_wid;
            let solidity = (n as f64) / obb_area.max(1.0);
            let aspect = obb_len.max(obb_wid) / obb_len.min(obb_wid).max(0.5);

            // Reject skinny road/runway fragments & irregular yard/tree noise,
            // while ALLOWING solid rectangular barns, cowsheds, hangars & warehouses (aspect up to 12:1)!
            let min_sol = if aspect > 4.2 { 0.56 } else if aspect > 3.2 { 0.42 } else { 0.34 };
            if solidity < min_sol || aspect > 12.0 {
                continue;
            }
            // Reject tiny car/kiosk/road-island fragments & micro-boxes without real interior rooms!
            if obb_wid * scale < 5.6 || obb_len * scale < 6.4 || obb_wid < 5.5 || obb_len < 6.0 {
                continue;
            }

            let avg_rgb = [
                (r_sum / n as u64) as u8,
                (g_sum / n as u64) as u8,
                (b_sum / n as u64) as u8,
            ];
            let [ar, ag, ab] = avg_rgb;
            let avg_lum = 0.299 * ar as f64 + 0.587 * ag as f64 + 0.114 * ab as f64;
            let max_ac = ar.max(ag).max(ab) as f64;
            let min_ac = ar.min(ag).min(ab) as f64;
            let avg_sat = if max_ac > 1.0 { (max_ac - min_ac) / max_ac } else { 0.0 };
            // Reject glare-white uncolored tarmac/concrete/airplane silhouettes on large footprints
            // Reject glare-white uncolored tarmac/concrete/airplane silhouettes on large footprints,
            // AND reject flat low-saturation gray parking lots (large square/rectangular asphalt pads)!
            let area_est = n as f64 * px_area_m2;
            if area_est >= 220.0 && avg_lum >= 184.0 && avg_sat < 0.08 {
                continue;
            }
            if area_est >= 320.0 && aspect < 2.3 && avg_lum >= 122.0 && avg_lum <= 172.0 && avg_sat < 0.11 {
                continue;
            }
            let roof_color = osm_roof_color_from_rgb(avg_rgb).to_string();
            let area_m2 = n as f64 * px_area_m2;

            // Slightly tighten oriented box so MC footprint matches visual roof tightly
            let pad = 0.35;
            let poly = rotated_rect_bounds(cx, cz, ux, uz, min_u + pad, max_u - pad, min_v + pad, max_v - pad);

            // CRITICAL: reject candidate if centroid, ANY corner, or ANY edge midpoint enters a blocked road/parking/airport zone!
            let mut hits_blocked = false;
            let checks = [
                (cx, cz),
                poly[0],
                poly[1],
                poly[2],
                poly[3],
                ((poly[0].0 + poly[1].0) * 0.5, (poly[0].1 + poly[1].1) * 0.5),
                ((poly[1].0 + poly[2].0) * 0.5, (poly[1].1 + poly[2].1) * 0.5),
                ((poly[2].0 + poly[3].0) * 0.5, (poly[2].1 + poly[3].1) * 0.5),
                ((poly[3].0 + poly[0].0) * 0.5, (poly[3].1 + poly[0].1) * 0.5),
            ];
            for (qx, qz) in checks {
                let ix = qx.floor() as i32;
                let iz = qz.floor() as i32;
                if ix < 0 || iz < 0 || ix >= width as i32 || iz >= length as i32 {
                    hits_blocked = true;
                    break;
                }
                if blocked[iz as usize * width + ix as usize] {
                    hits_blocked = true;
                    break;
                }
            }
            if hits_blocked {
                continue;
            }
            let is_long_hall = area_m2 >= 260.0 && (aspect >= 2.2 || area_m2 >= 750.0);
            let levels = if area_m2 >= 750.0 || is_long_hall {
                2
            } else if area_m2 > 260.0 {
                2
            } else {
                1
            };
            let roof_shape = if is_long_hall {
                "gabled"
            } else if aspect < 1.35 && area_m2 > 120.0 {
                "hipped"
            } else {
                "gabled"
            };
            let btype = if area_m2 < 46.0 {
                continue;
            } else if is_long_hall {
                if matches!(roof_color.as_str(), "red" | "brown") {
                    "barn"
                } else {
                    "warehouse"
                }
            } else {
                "house"
            };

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
                has_explicit_roof_shape: is_long_hall,
                roof_color: Some(roof_color),
                roof_material: None,
                roof_height_m: if is_long_hall { 5.2 } else { 0.0 },
                building_type: btype.to_string(),
                building_use: None,
                name: None,
                addr_housenumber: None,
                addr_street: None,
            });
            next_id += 1;
            added += 1;
            det_count += 1;
        }
    }

    added
}
