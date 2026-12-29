use crate::config::BoundingBox;
use crate::geo::GeoTransform;
use reqwest::blocking::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct OsmBuilding {
    pub id: u64,
    pub polygon: Vec<(f64, f64)>, // (x, z) in block coords
    pub holes: Vec<Vec<(f64, f64)>>, // courtyard inner rings
    pub is_part: bool,
    pub height_m: f64,
    pub levels: u32,
    pub flats: u32,
    pub roof_levels: u32,
    pub min_height_m: f64,
    pub min_level: u32,
    pub material: Option<String>,
    pub color: Option<String>,
    pub roof_shape: String,
    pub has_explicit_roof_shape: bool,
    pub roof_color: Option<String>,
    pub roof_material: Option<String>,
    pub roof_height_m: f64,
    pub building_type: String,
    pub building_use: Option<String>,
    pub name: Option<String>,
    pub addr_housenumber: Option<String>,
    pub addr_street: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OsmRoad {
    pub points: Vec<(f64, f64)>,
    pub highway_type: String,
    pub width_m: f64,
    pub is_bridge: bool,
    pub is_tunnel: bool,
    pub surface: Option<String>,
    pub tracktype: Option<String>,
    pub name: Option<String>,
    pub lanes: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct OsmRailway {
    pub points: Vec<(f64, f64)>,
    pub rail_type: String,
    pub is_bridge: bool,
    pub is_tunnel: bool,
}

#[derive(Debug, Clone)]
pub struct OsmWaterPoly {
    pub polygon: Vec<(f64, f64)>,
    pub water_type: String,
}

#[derive(Debug, Clone)]
pub struct OsmWaterway {
    pub points: Vec<(f64, f64)>,
    pub width_m: f64,
    #[allow(dead_code)]
    pub waterway_type: String,
}

#[derive(Debug, Clone)]
pub struct OsmLanduse {
    pub polygon: Vec<(f64, f64)>,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct OsmBarrier {
    pub points: Vec<(f64, f64)>,
    pub kind: String,
    pub height_m: f64,
    pub fence_type: Option<String>,
    pub access: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OsmNodeFeature {
    pub x: f64,
    pub z: f64,
    pub kind: String,
    pub leaf_type: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OsmPoi {
    pub x: f64,
    pub z: f64,
    pub name: Option<String>,
    pub category: Option<String>, // shop / amenity / tourism / office
    pub addr_housenumber: Option<String>,
    pub addr_street: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OsmEntrance {
    pub x: f64,
    pub z: f64,
    #[allow(dead_code)]
    pub ref_num: Option<String>,
    #[allow(dead_code)]
    pub kind: String,
}

#[derive(Debug, Default, Clone)]
pub struct OsmData {
    pub buildings: Vec<OsmBuilding>,
    pub roads: Vec<OsmRoad>,
    pub railways: Vec<OsmRailway>,
    pub water_polys: Vec<OsmWaterPoly>,
    pub waterways: Vec<OsmWaterway>,
    pub landuses: Vec<OsmLanduse>,
    pub barriers: Vec<OsmBarrier>,
    pub border_lines: Vec<Vec<(f64, f64)>>,
    pub border_posts: Vec<(f64, f64)>,
    pub aeroway_polys: Vec<Vec<(f64, f64)>>,
    pub aeroway_lines: Vec<(Vec<(f64, f64)>, f64)>, // (points, width_m)
    pub parking_nodes: Vec<(f64, f64)>,
    pub parking_lines: Vec<Vec<(f64, f64)>>, // service=parking_aisle
    pub entrances: Vec<OsmEntrance>,
    pub nodes: Vec<OsmNodeFeature>,
    pub pois: Vec<OsmPoi>,
}

fn parse_number(s: &str) -> Option<f64> {
    let normalized = s.trim().replace(',', ".");
    let cleaned: String = normalized
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    cleaned.parse::<f64>().ok()
}

/// Parse OSM addr:flats / building:flats like "36", "1-72", "1-36;37-72"
fn parse_flats_count(s: &str) -> u32 {
    let mut max_flat = 0u32;
    let mut sum_flat = 0u32;
    let mut is_range = false;
    for part in s.split([';', ',']) {
        let p = part.trim();
        if let Some((a, b)) = p.split_once('-').or_else(|| p.split_once('–')) {
            if let (Some(na), Some(nb)) = (parse_number(a), parse_number(b)) {
                let lo = na.max(0.0) as u32;
                let hi = nb.max(0.0) as u32;
                if hi >= lo {
                    is_range = true;
                    max_flat = max_flat.max(hi);
                }
            }
        } else if let Some(n) = parse_number(p) {
            sum_flat = sum_flat.saturating_add(n.max(0.0) as u32);
        }
    }
    let val = if is_range { max_flat } else { sum_flat };
    val.min(2000)
}

/// Parse OSM height tags with units: "18 m", "45 ft", "32'6\"", "14,5"
fn parse_height_meters(s: &str) -> Option<f64> {
    let lower = s.trim().to_lowercase().replace(',', ".");
    if let Some((ft_part, rest)) = lower.split_once('\'') {
        let feet = ft_part.trim().parse::<f64>().ok()?;
        let inches = rest
            .trim()
            .trim_end_matches('"')
            .parse::<f64>()
            .unwrap_or(0.0);
        return Some((feet * 0.3048) + (inches * 0.0254));
    }
    let val = parse_number(&lower)?;
    if lower.contains("ft") || lower.contains("feet") {
        Some(val * 0.3048)
    } else if lower.contains("cm") {
        Some(val * 0.01)
    } else {
        Some(val)
    }
}

fn road_width_default(hw: &str) -> f64 {
    match hw {
        "motorway" => 14.0,
        "trunk" => 11.5,
        "primary" => 9.5,
        "secondary" => 8.0,
        "tertiary" => 6.8,
        "residential" | "living_street" | "unclassified" => 5.5,
        "service" => 4.0,
        "pedestrian" => 5.0,
        "cycleway" => 2.5,
        "footway" | "path" | "steps" => 2.0,
        "track" => 3.2,
        _ => 4.5,
    }
}

const OVERPASS_ENDPOINTS: &[&str] = &[
    "https://z.overpass-api.de/api/interpreter",
    "https://overpass.openstreetmap.fr/api/interpreter",
    "https://overpass-api.de/api/interpreter",
    "https://lz4.overpass-api.de/api/interpreter",
    "https://overpass.private.coffee/api/interpreter",
    "https://overpass.kumi.systems/api/interpreter",
];

fn build_full_query(s: f64, w: f64, n: f64, e: f64) -> String {
    format!(
        "[out:json][timeout:25];\
        (\
          way[\"building\"]({s},{w},{n},{e});\
          way[\"building:part\"]({s},{w},{n},{e});\
          relation[\"building\"]({s},{w},{n},{e});\
          way[\"highway\"]({s},{w},{n},{e});\
          way[\"railway\"]({s},{w},{n},{e});\
          way[\"aeroway\"~\"runway|taxiway|apron|helipad|aerodrome\"]({s},{w},{n},{e});\
          way[\"natural\"=\"water\"]({s},{w},{n},{e});\
          way[\"waterway\"]({s},{w},{n},{e});\
          way[\"landuse\"]({s},{w},{n},{e});\
          way[\"leisure\"]({s},{w},{n},{e});\
          way[\"natural\"~\"wood|scrub|grassland|sand|beach|bare_rock|wetland|tree_row\"]({s},{w},{n},{e});\
          way[\"parking\"]({s},{w},{n},{e});\
          way[\"amenity\"~\"parking|parking_space|bus_station|fuel|car_wash|fountain|marketplace\"]({s},{w},{n},{e});\
          way[\"barrier\"~\"fence|wall|hedge|retaining_wall|city_wall|border_control\"]({s},{w},{n},{e});\
          way[\"boundary\"=\"administrative\"][\"admin_level\"=\"2\"]({s},{w},{n},{e});\
          node[\"entrance\"]({s},{w},{n},{e});\
          node[\"amenity\"=\"parking\"]({s},{w},{n},{e});\
          node[\"power\"~\"substation|transformer\"]({s},{w},{n},{e});\
          node[\"natural\"=\"tree\"]({s},{w},{n},{e});\
          node[\"highway\"~\"street_lamp|traffic_signals\"]({s},{w},{n},{e});\
          node[\"amenity\"~\"bench|fountain|waste_basket\"]({s},{w},{n},{e});\
          node[\"historic\"~\"monument|memorial\"]({s},{w},{n},{e});\
          node[\"power\"~\"tower|pole\"]({s},{w},{n},{e});\
          node[\"barrier\"~\"bollard|border_control\"]({s},{w},{n},{e});\
          node[\"office\"=\"customs\"]({s},{w},{n},{e});\
          node[\"shop\"]({s},{w},{n},{e});\
          node[\"amenity\"~\"cafe|restaurant|pharmacy|bank|school|hospital|cinema|theatre|fuel|post_office|police|library|marketplace|bar|pub|fast_food\"]({s},{w},{n},{e});\
          node[\"tourism\"~\"museum|hotel|attraction|viewpoint\"]({s},{w},{n},{e});\
          node[\"addr:housenumber\"]({s},{w},{n},{e});\
        );\
        out body; >; out skel qt;"
    )
}

fn build_core_query(s: f64, w: f64, n: f64, e: f64) -> String {
    format!(
        "[out:json][timeout:25];\
        (\
          way[\"building\"]({s},{w},{n},{e});\
          way[\"building:part\"]({s},{w},{n},{e});\
          relation[\"building\"]({s},{w},{n},{e});\
          way[\"highway\"]({s},{w},{n},{e});\
          way[\"railway\"]({s},{w},{n},{e});\
          way[\"aeroway\"~\"runway|taxiway|apron|helipad|aerodrome\"]({s},{w},{n},{e});\
          way[\"amenity\"~\"parking|parking_space|bus_station|fuel\"]({s},{w},{n},{e});\
          way[\"natural\"=\"water\"]({s},{w},{n},{e});\
          way[\"waterway\"]({s},{w},{n},{e});\
          node[\"entrance\"]({s},{w},{n},{e});\
          node[\"amenity\"=\"parking\"]({s},{w},{n},{e});\
          node[\"shop\"]({s},{w},{n},{e});\
          node[\"addr:housenumber\"]({s},{w},{n},{e});\
        );\
        out body; >; out skel qt;"
    )
}

fn is_valid_overpass_value(val: &Value) -> bool {
    if let Some(remark) = val.get("remark").and_then(|v| v.as_str()) {
        let lower = remark.to_lowercase();
        if lower.contains("runtime error")
            || lower.contains("timed out")
            || lower.contains("out of memory")
            || lower.contains("too many requests")
        {
            return false;
        }
    }
    val.get("elements").and_then(|v| v.as_array()).is_some()
}

fn format_reqwest_err(e: &reqwest::Error) -> String {
    use std::error::Error;
    let kind = if e.is_timeout() {
        "timeout"
    } else if e.is_connect() {
        "connect"
    } else if e.is_body() {
        "body"
    } else {
        "request"
    };
    if let Some(src) = e.source() {
        format!("{kind}: {src}")
    } else {
        format!("{kind}: {e}")
    }
}

fn short_host(url: &str) -> &str {
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .and_then(|s| s.split('/').next())
        .unwrap_or(url)
}

fn try_parse_overpass_resp(resp: reqwest::blocking::Response, host: &str) -> Result<Value, String> {
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("{host}: HTTP {status}"));
    }
    let text = resp
        .text()
        .map_err(|e| format!("{host}: read {}", format_reqwest_err(&e)))?;
    let val = serde_json::from_str::<Value>(&text)
        .map_err(|e| format!("{host}: invalid JSON ({e})"))?;
    if is_valid_overpass_value(&val) {
        Ok(val)
    } else {
        let rem = val
            .get("remark")
            .and_then(|v| v.as_str())
            .unwrap_or("missing elements");
        Err(format!("{host}: remark {rem}"))
    }
}

fn try_fetch_overpass(client: &Client, query: &str) -> Result<Value, String> {
    let mut errs: Vec<String> = Vec::new();
    let per_ep_timeout = std::time::Duration::from_secs(18);
    for (idx, ep) in OVERPASS_ENDPOINTS.iter().enumerate() {
        let host = short_host(ep);
        // 1. Primary POST form request
        let post_res = client
            .post(*ep)
            .timeout(per_ep_timeout)
            .form(&[("data", query)])
            .send();
        let mut need_get_fallback = false;
        match post_res {
            Ok(resp) => {
                let code = resp.status().as_u16();
                match try_parse_overpass_resp(resp, host) {
                    Ok(val) => return Ok(val),
                    Err(e) => {
                        errs.push(e);
                        if matches!(code, 405 | 415) {
                            need_get_fallback = true;
                        }
                    }
                }
            }
            Err(e) => {
                errs.push(format!("{host}: POST {}", format_reqwest_err(&e)));
                // Some ISPs/proxies reset POST to Overpass while allowing GET
                need_get_fallback = true;
            }
        }

        // 2. Fallback GET request if POST hit a transport/method error (and query is compact enough for URL)
        if need_get_fallback && query.len() < 3500 {
            if let Ok(resp) = client
                .get(*ep)
                .timeout(per_ep_timeout)
                .query(&[("data", query)])
                .send()
            {
                if let Ok(val) = try_parse_overpass_resp(resp, host) {
                    return Ok(val);
                }
            }
        }

        if idx + 1 < OVERPASS_ENDPOINTS.len() {
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
    Err(errs.join(" | "))
}

fn fetch_overpass_value(client: &Client, bbox: &BoundingBox) -> Result<Value, String> {
    let full_q = build_full_query(bbox.south, bbox.west, bbox.north, bbox.east);
    let full_err = match try_fetch_overpass(client, &full_q) {
        Ok(val) => return Ok(val),
        Err(e) => e,
    };

    let core_q = build_core_query(bbox.south, bbox.west, bbox.north, bbox.east);
    let core_err = match try_fetch_overpass(client, &core_q) {
        Ok(val) => return Ok(val),
        Err(e) => e,
    };

    // Adaptive 2-level spatial split fallback for HUGE maps (2x2, and if a quad still times out, 2x2 inside it!)
    let lat_span = (bbox.north - bbox.south).abs();
    let lon_span = (bbox.east - bbox.west).abs();
    if lat_span > 0.015 || lon_span > 0.025 {
        let mid_lat = (bbox.south + bbox.north) * 0.5;
        let mid_lon = (bbox.west + bbox.east) * 0.5;
        let mut stack: Vec<(f64, f64, f64, f64, u8)> = vec![
            (bbox.south, bbox.west, mid_lat, mid_lon, 1),
            (bbox.south, mid_lon, mid_lat, bbox.east, 1),
            (mid_lat, bbox.west, bbox.north, mid_lon, 1),
            (mid_lat, mid_lon, bbox.north, bbox.east, 1),
        ];
        let mut seen = std::collections::HashSet::<(String, u64)>::new();
        let mut merged = Vec::new();
        let mut got_any = false;
        let mut last_err = String::new();
        while let Some((qs, qw, qn, qe, depth)) = stack.pop() {
            let qq = build_core_query(qs, qw, qn, qe);
            match try_fetch_overpass(client, &qq) {
                Ok(v) => {
                    got_any = true;
                    if let Some(arr) = v.get("elements").and_then(|x| x.as_array()) {
                        for el in arr {
                            let t = el.get("type").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            let id = el.get("id").and_then(|x| x.as_u64()).unwrap_or(0);
                            if seen.insert((t, id)) {
                                merged.push(el.clone());
                            }
                        }
                    }
                }
                Err(e) => {
                    last_err = e;
                    if depth < 2 && ((qn - qs).abs() > 0.012 || (qe - qw).abs() > 0.018) {
                        let ml = (qs + qn) * 0.5;
                        let mn = (qw + qe) * 0.5;
                        stack.push((qs, qw, ml, mn, depth + 1));
                        stack.push((qs, mn, ml, qe, depth + 1));
                        stack.push((ml, qw, qn, mn, depth + 1));
                        stack.push((ml, mn, qn, qe, depth + 1));
                    }
                }
            }
        }
        if got_any {
            return Ok(serde_json::json!({ "elements": merged }));
        }
        return Err(format!("Adaptive split failed: {last_err}"));
    }

    Err(format!("full: [{full_err}]; core: [{core_err}]"))
}

pub fn fetch_osm_data(
    client: &Client,
    bbox: &BoundingBox,
    geo: &GeoTransform,
    cache_dir: Option<&Path>,
) -> Result<OsmData, String> {
    let cache_key = format!(
        "osm_{:.4}_{:.4}_{:.4}_{:.4}.json",
        bbox.south, bbox.west, bbox.north, bbox.east
    );
    let cache_path = cache_dir.map(|d| d.join(cache_key));

    let cached_val = cache_path.as_ref().and_then(|p| {
        if !p.exists() {
            return None;
        }
        let text = fs::read_to_string(p).ok()?;
        let val = serde_json::from_str::<Value>(&text).ok()?;
        let non_empty = val
            .get("elements")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        if is_valid_overpass_value(&val) && non_empty {
            Some(val)
        } else {
            let _ = fs::remove_file(p);
            None
        }
    });

    let val = match cached_val {
        Some(v) => v,
        None => {
            let v = fetch_overpass_value(client, bbox)?;
            let non_empty = v
                .get("elements")
                .and_then(|x| x.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false);
            if non_empty {
                if let Some(ref p) = cache_path {
                    if let Some(parent) = p.parent() {
                        fs::create_dir_all(parent).ok();
                    }
                    if let Ok(serialized) = serde_json::to_string(&v) {
                        fs::write(p, serialized).ok();
                    }
                }
            }
            v
        }
    };

    parse_overpass_value(&val, geo)
}

fn parse_overpass_value(val: &Value, geo: &GeoTransform) -> Result<OsmData, String> {
    let elements = val
        .get("elements")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Overpass response missing 'elements'".to_string())?;

    let mut node_coords: HashMap<u64, (f64, f64)> = HashMap::new();
    let mut data = OsmData::default();

    // First pass: index node coordinates & extract tagged point features
    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) != Some("node") {
            continue;
        }
        let id = match el.get("id").and_then(|v| v.as_u64()) {
            Some(i) => i,
            None => continue,
        };
        let lat = match el.get("lat").and_then(|v| v.as_f64()) {
            Some(v) => v,
            None => continue,
        };
        let lon = match el.get("lon").and_then(|v| v.as_f64()) {
            Some(v) => v,
            None => continue,
        };
        let (x, z) = geo.latlon_to_xz(lat, lon);
        node_coords.insert(id, (x, z));

        if let Some(tags) = el.get("tags").and_then(|v| v.as_object()) {
            let get = |k: &str| tags.get(k).and_then(|v| v.as_str());
            let kind = if get("natural") == Some("tree") {
                Some("tree")
            } else if get("highway") == Some("street_lamp") {
                Some("street_lamp")
            } else if get("highway") == Some("traffic_signals") {
                Some("traffic_signals")
            } else if get("amenity") == Some("bench") {
                Some("bench")
            } else if get("amenity") == Some("fountain") {
                Some("fountain")
            } else if get("amenity") == Some("waste_basket") {
                Some("waste_basket")
            } else if matches!(get("historic"), Some("monument") | Some("memorial")) {
                Some("monument")
            } else if matches!(get("power"), Some("tower") | Some("pole")) {
                Some("power_pole")
            } else if get("barrier") == Some("border_control") || get("office") == Some("customs") {
                data.border_posts.push((x, z));
                None
            } else if get("barrier") == Some("bollard") {
                Some("bollard")
            } else {
                None
            };
            if get("amenity") == Some("parking") || matches!(get("power"), Some("substation" | "transformer")) {
                data.parking_nodes.push((x, z));
            }
            if let Some(ent_kind) = get("entrance") {
                if !matches!(ent_kind, "garage" | "emergency" | "exit" | "shop") {
                    data.entrances.push(OsmEntrance {
                        x,
                        z,
                        ref_num: get("ref").or_else(|| get("addr:unit")).map(|s| s.to_string()),
                        kind: ent_kind.to_string(),
                    });
                }
            }
            if let Some(k) = kind {
                data.nodes.push(OsmNodeFeature {
                    x,
                    z,
                    kind: k.to_string(),
                    leaf_type: get("leaf_type").or_else(|| get("species")).map(|s| s.to_string()),
                });
            }

            // Collect real-world shops, cafes, schools, banks, house numbers & addresses for cross-checking buildings!
            let poi_name = get("name:ru").or_else(|| get("name")).or_else(|| get("brand")).map(|s| s.to_string());
            let poi_cat = get("shop")
                .or_else(|| get("amenity"))
                .or_else(|| get("tourism"))
                .or_else(|| get("office"))
                .map(|s| s.to_string());
            let poi_num = get("addr:housenumber").map(|s| s.to_string());
            let poi_street = get("addr:street").map(|s| s.to_string());
            if poi_name.is_some() || poi_cat.is_some() || poi_num.is_some() {
                if get("natural") != Some("tree") && get("highway") != Some("street_lamp") {
                    data.pois.push(OsmPoi {
                        x,
                        z,
                        name: poi_name,
                        category: poi_cat,
                        addr_housenumber: poi_num,
                        addr_street: poi_street,
                    });
                }
            }
        }
    }

    // Second pass: index way geometries & parse tagged ways
    let mut way_coords: HashMap<u64, Vec<(f64, f64)>> = HashMap::new();
    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) != Some("way") {
            continue;
        }
        let node_ids = match el.get("nodes").and_then(|v| v.as_array()) {
            Some(arr) => arr,
            None => continue,
        };
        let mut pts = Vec::with_capacity(node_ids.len());
        for nid_v in node_ids {
            if let Some(nid) = nid_v.as_u64() {
                if let Some(&xz) = node_coords.get(&nid) {
                    pts.push(xz);
                }
            }
        }
        if pts.len() < 2 {
            continue;
        }
        let wid = el.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        way_coords.insert(wid, pts.clone());

        let tags = match el.get("tags").and_then(|v| v.as_object()) {
            Some(t) => t,
            None => continue,
        };
        let get = |k: &str| tags.get(k).and_then(|v| v.as_str());

        if let Some(btype) = get("building").or_else(|| get("building:part")) {
            let is_part = get("building:part").is_some() && get("building").is_none();
            if get("parking").is_some() && pts.len() >= 3 {
            data.landuses.push(OsmLanduse {
                polygon: pts.clone(),
                kind: "parking".to_string(),
            });
            continue;
        }
        if pts.len() >= 3 {
                let levels = get("building:levels")
                    .and_then(parse_number)
                    .map(|v| v.round().clamp(1.0, 160.0) as u32)
                    .unwrap_or(0);
                let flats = get("addr:flats")
                    .or_else(|| get("building:flats"))
                    .map(parse_flats_count)
                    .unwrap_or(0);
                let roof_levels = get("roof:levels")
                    .and_then(parse_number)
                    .map(|v| v.round().clamp(0.0, 10.0) as u32)
                    .unwrap_or(0);
                let min_level = get("building:min_level")
                    .and_then(parse_number)
                    .map(|v| v.round().clamp(0.0, 80.0) as u32)
                    .unwrap_or(0);
                let height_m = get("height")
                    .and_then(parse_height_meters)
                    .unwrap_or(0.0);
                let min_height_m = get("min_height")
                    .and_then(parse_height_meters)
                    .unwrap_or(0.0);
                let roof_height_m = get("roof:height")
                    .and_then(parse_height_meters)
                    .unwrap_or(0.0);
                let explicit_roof = get("roof:shape");
                let is_power_box = matches!(get("power"), Some("substation" | "transformer"))
                    || matches!(get("utility"), Some("power" | "gas" | "heating" | "water"));
                let eff_btype = if is_power_box {
                    "transformer"
                } else {
                    btype
                };
                data.buildings.push(OsmBuilding {
                    id: wid,
                    polygon: pts,
                    holes: Vec::new(),
                    is_part,
                    height_m,
                    levels,
                    flats,
                    roof_levels,
                    min_height_m,
                    min_level,
                    material: get("building:material").map(|s| s.to_string()),
                    color: get("building:colour").map(|s| s.to_string()),
                    roof_shape: explicit_roof.unwrap_or("flat").to_string(),
                    has_explicit_roof_shape: explicit_roof.is_some(),
                    roof_color: get("roof:colour").map(|s| s.to_string()),
                    roof_material: get("roof:material").map(|s| s.to_string()),
                    roof_height_m,
                    building_type: eff_btype.to_string(),
                    building_use: get("building:use")
                        .or_else(|| get("amenity"))
                        .or_else(|| get("shop"))
                        .or_else(|| get("tourism"))
                        .map(|s| s.to_string()),
                    name: get("name:ru").or_else(|| get("name")).or_else(|| get("brand")).map(|s| s.to_string()),
                    addr_housenumber: get("addr:housenumber").map(|s| s.to_string()),
                    addr_street: get("addr:street").map(|s| s.to_string()),
                });
            }
            continue;
        }

        if let Some(hw) = get("highway") {
            if get("service") == Some("parking_aisle") {
                data.parking_lines.push(pts.clone());
            }
            let lanes = get("lanes").and_then(parse_number).map(|v| v.round().clamp(1.0, 8.0) as u32);
            let width_m = get("width")
                .and_then(parse_number)
                .unwrap_or_else(|| {
                    if let Some(l) = lanes {
                        (l as f64) * 3.2
                    } else {
                        road_width_default(hw)
                    }
                });
            data.roads.push(OsmRoad {
                points: pts,
                highway_type: hw.to_string(),
                width_m,
                is_bridge: matches!(get("bridge"), Some("yes") | Some("viaduct") | Some("true")),
                is_tunnel: matches!(get("tunnel"), Some("yes") | Some("building_passage") | Some("true")),
                surface: get("surface").map(|s| s.to_string()),
                tracktype: get("tracktype").map(|s| s.to_string()),
                name: get("name").or_else(|| get("ref")).map(|s| s.to_string()),
                lanes,
            });
            continue;
        }

        if let Some(rt) = get("railway") {
            if matches!(rt, "rail" | "tram" | "light_rail" | "narrow_gauge" | "subway") {
                let is_bridge = matches!(get("bridge"), Some("yes" | "viaduct" | "true"));
                let explicit_tunnel = matches!(get("tunnel"), Some("yes" | "true" | "subway"));
                let layer_neg = get("layer")
                    .and_then(parse_number)
                    .map(|v| v < 0.0)
                    .unwrap_or(false);
                // Subway lines default to underground unless explicitly elevated/bridge or surface-tagged
                let is_tunnel = explicit_tunnel
                    || (!is_bridge && layer_neg)
                    || (rt == "subway" && !is_bridge && get("Bridge").is_none() && get("embankment").is_none());
                data.railways.push(OsmRailway {
                    points: pts,
                    rail_type: rt.to_string(),
                    is_bridge,
                    is_tunnel,
                });
            }
            continue;
        }

        if let Some(aw) = get("aeroway") {
            let width_m = get("width").and_then(parse_number).unwrap_or(match aw {
                "runway" => 55.0,
                "taxiway" => 26.0,
                "helipad" => 24.0,
                _ => 22.0,
            });
            let is_closed = pts.len() >= 4
                && ((pts[0].0 - pts[pts.len() - 1].0).abs() < 1.5
                    && (pts[0].1 - pts[pts.len() - 1].1).abs() < 1.5);
            if matches!(aw, "aerodrome" | "apron" | "helipad") && pts.len() >= 3 && (is_closed || aw != "runway") {
                data.aeroway_polys.push(pts.clone());
            }
            if is_closed && aw == "runway" {
                data.aeroway_polys.push(pts.clone());
            }
            data.aeroway_lines.push((pts, width_m));
            continue;
        }

        if get("natural") == Some("water") || get("landuse") == Some("reservoir") || get("amenity") == Some("fountain") {
            if get("parking").is_some() && pts.len() >= 3 {
            data.landuses.push(OsmLanduse {
                polygon: pts.clone(),
                kind: "parking".to_string(),
            });
            continue;
        }
        if pts.len() >= 3 {
                let wt = get("water")
                    .or_else(|| get("amenity"))
                    .unwrap_or("lake")
                    .to_string();
                data.water_polys.push(OsmWaterPoly {
                    polygon: pts,
                    water_type: wt,
                });
            }
            continue;
        }

        if let Some(ww) = get("waterway") {
            let width_m = get("width").and_then(parse_number).unwrap_or(match ww {
                "river" => 12.0,
                "canal" => 8.0,
                "stream" => 3.5,
                "ditch" | "drain" => 2.0,
                _ => 5.0,
            });
            data.waterways.push(OsmWaterway {
                points: pts,
                width_m,
                waterway_type: ww.to_string(),
            });
            continue;
        }

        if get("boundary") == Some("administrative") && get("admin_level") == Some("2") {
            if pts.len() >= 2 {
                data.border_lines.push(pts);
            }
            continue;
        }

        if let Some(barrier) = get("barrier") {
            if barrier == "border_control" {
                let cx = pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64;
                let cz = pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64;
                data.border_posts.push((cx, cz));
                continue;
            }
            data.barriers.push(OsmBarrier {
                points: pts,
                kind: barrier.to_string(),
                height_m: get("height").and_then(parse_height_meters).unwrap_or(0.0),
                fence_type: get("fence_type").or_else(|| get("wall")).map(|s| s.to_string()),
                access: get("access").map(|s| s.to_string()),
            });
            continue;
        }

        if get("natural") == Some("tree_row") {
            data.barriers.push(OsmBarrier {
                points: pts,
                kind: "tree_row".to_string(),
                height_m: get("height").and_then(parse_height_meters).unwrap_or(0.0),
                fence_type: None,
                access: None,
            });
            continue;
        }

        if get("parking").is_some() && pts.len() >= 3 {
            data.landuses.push(OsmLanduse {
                polygon: pts.clone(),
                kind: "parking".to_string(),
            });
            continue;
        }
        if pts.len() >= 3 {
            let kind = get("landuse")
                .or_else(|| get("leisure"))
                .or_else(|| get("natural"))
                .or_else(|| get("amenity"));
            if let Some(k) = kind {
                data.landuses.push(OsmLanduse {
                    polygon: pts,
                    kind: k.to_string(),
                });
            }
        }
    }

    // Third pass: multipolygon building relations with stitched outer rings & inner courtyard holes!
    let stitch_rings = |segments: Vec<Vec<(f64, f64)>>| -> Vec<Vec<(f64, f64)>> {
        let mut remaining = segments;
        let mut rings = Vec::new();
        let eps_sq = 0.04; // ~0.2 block tolerance
        let dist_sq = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);

        while let Some(mut cur) = remaining.pop() {
            if cur.len() < 2 {
                continue;
            }
            let mut progressed = true;
            while progressed {
                progressed = false;
                if cur.len() >= 4 && dist_sq(*cur.first().unwrap(), *cur.last().unwrap()) <= eps_sq {
                    break;
                }
                let end = *cur.last().unwrap();
                if let Some((idx, rev)) = remaining.iter().enumerate().find_map(|(i, seg)| {
                    if seg.is_empty() {
                        return None;
                    }
                    if dist_sq(end, seg[0]) <= eps_sq {
                        Some((i, false))
                    } else if dist_sq(end, *seg.last().unwrap()) <= eps_sq {
                        Some((i, true))
                    } else {
                        None
                    }
                }) {
                    let mut seg = remaining.swap_remove(idx);
                    if rev {
                        seg.reverse();
                    }
                    cur.extend(seg.into_iter().skip(1));
                    progressed = true;
                }
            }
            if cur.len() >= 3 {
                rings.push(cur);
            }
        }
        rings
    };

    for el in elements {
        if el.get("type").and_then(|v| v.as_str()) != Some("relation") {
            continue;
        }
        let tags = match el.get("tags").and_then(|v| v.as_object()) {
            Some(t) => t,
            None => continue,
        };
        let get = |k: &str| tags.get(k).and_then(|v| v.as_str());
        // Collect international state borders (admin_level=2) as polylines
        if get("boundary") == Some("administrative") && get("admin_level") == Some("2") {
            if let Some(members) = el.get("members").and_then(|v| v.as_array()) {
                for m in members {
                    if m.get("type").and_then(|v| v.as_str()) != Some("way") {
                        continue;
                    }
                    if let Some(wid) = m.get("ref").and_then(|v| v.as_u64()) {
                        if let Some(pts) = way_coords.get(&wid) {
                            if pts.len() >= 2 {
                                data.border_lines.push(pts.clone());
                            }
                        }
                    }
                }
            }
            continue;
        }
        let btype = match get("building").or_else(|| get("building:part")) {
            Some(b) => b,
            None => continue,
        };
        let is_part = get("building:part").is_some() && get("building").is_none();
        let members = match el.get("members").and_then(|v| v.as_array()) {
            Some(m) => m,
            None => continue,
        };
        let rid = el.get("id").and_then(|v| v.as_u64()).unwrap_or(0);

        let mut outer_segs = Vec::new();
        let mut inner_segs = Vec::new();
        for m in members {
            if m.get("type").and_then(|v| v.as_str()) != Some("way") {
                continue;
            }
            let wid = match m.get("ref").and_then(|v| v.as_u64()) {
                Some(i) => i,
                None => continue,
            };
            let pts = match way_coords.get(&wid) {
                Some(p) if p.len() >= 2 => p.clone(),
                _ => continue,
            };
            match m.get("role").and_then(|v| v.as_str()) {
                Some("inner") => inner_segs.push(pts),
                Some("outer") | Some("") => outer_segs.push(pts),
                _ => {}
            }
        }

        let outer_rings = stitch_rings(outer_segs);
        let inner_rings = stitch_rings(inner_segs);
        let levels = get("building:levels")
            .and_then(parse_number)
            .map(|v| v.round().clamp(1.0, 160.0) as u32)
            .unwrap_or(0);
        let flats = get("addr:flats")
            .or_else(|| get("building:flats"))
            .map(parse_flats_count)
            .unwrap_or(0);
        let roof_levels = get("roof:levels")
            .and_then(parse_number)
            .map(|v| v.round().clamp(0.0, 10.0) as u32)
            .unwrap_or(0);
        let min_level = get("building:min_level")
            .and_then(parse_number)
            .map(|v| v.round().clamp(0.0, 80.0) as u32)
            .unwrap_or(0);
        let explicit_roof = get("roof:shape");

        for (oi, pts) in outer_rings.into_iter().enumerate() {
            data.buildings.push(OsmBuilding {
                id: rid.wrapping_add(oi as u64),
                polygon: pts,
                holes: if oi == 0 { inner_rings.clone() } else { Vec::new() },
                is_part,
                height_m: get("height").and_then(parse_height_meters).unwrap_or(0.0),
                levels,
                flats,
                roof_levels,
                min_height_m: get("min_height").and_then(parse_height_meters).unwrap_or(0.0),
                min_level,
                material: get("building:material").map(|s| s.to_string()),
                color: get("building:colour").map(|s| s.to_string()),
                roof_shape: explicit_roof.unwrap_or("flat").to_string(),
                has_explicit_roof_shape: explicit_roof.is_some(),
                roof_color: get("roof:colour").map(|s| s.to_string()),
                roof_material: get("roof:material").map(|s| s.to_string()),
                roof_height_m: get("roof:height").and_then(parse_height_meters).unwrap_or(0.0),
                building_type: btype.to_string(),
                building_use: get("building:use")
                    .or_else(|| get("amenity"))
                    .or_else(|| get("shop"))
                    .or_else(|| get("tourism"))
                    .map(|s| s.to_string()),
                name: get("name:ru").or_else(|| get("name")).or_else(|| get("brand")).map(|s| s.to_string()),
                addr_housenumber: get("addr:housenumber").map(|s| s.to_string()),
                addr_street: get("addr:street").map(|s| s.to_string()),
            });
        }
    }

    // Sort buildings: parent outlines FIRST, detailed building:part volumes layered cleanly on top
    data.buildings.sort_by_key(|b| if b.is_part { 1u8 } else { 0u8 });

    Ok(data)
}
