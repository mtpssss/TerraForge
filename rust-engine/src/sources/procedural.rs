use crate::sources::osm::{
    OsmBuilding, OsmData, OsmLanduse, OsmNodeFeature, OsmRailway, OsmRoad, OsmWaterPoly, OsmWaterway,
};

/// Generates a rich procedural fallback city + river + hills + park when offline mode is enabled
/// or when external APIs cannot be reached.
pub fn generate_procedural_scene(width: usize, length: usize, seed: u64) -> (Vec<f64>, OsmData) {
    let wf = width as f64;
    let lf = length as f64;
    let mut elev = vec![0.0f64; width * length];

    let s = (seed % 10_000) as f64 * 0.013;
    for z in 0..length {
        for x in 0..width {
            let nx = x as f64 / wf;
            let nz = z as f64 / lf;
            let hill = ((nx * 4.2 + s).sin() * (nz * 3.8 - s * 0.7).cos() * 14.0)
                + ((nx * 9.1 - s * 1.1).cos() * (nz * 8.4 + s * 0.4).sin() * 5.0)
                + (1.0 - nz) * 10.0;
            elev[z * width + x] = (hill + 18.0).max(0.0);
        }
    }

    let mut osm = OsmData::default();

    // Winding river through the scene
    let mut river_pts = Vec::new();
    for i in 0..=20 {
        let t = i as f64 / 20.0;
        let rx = wf * (0.15 + t * 0.72) + (t * 6.2).sin() * (wf * 0.06);
        let rz = lf * (0.68 + (t * 3.1).cos() * 0.08);
        river_pts.push((rx, rz));
    }
    osm.waterways.push(OsmWaterway {
        points: river_pts,
        width_m: 14.0,
        waterway_type: "river".to_string(),
    });

    // Central park polygon
    osm.landuses.push(OsmLanduse {
        polygon: vec![
            (wf * 0.36, lf * 0.34),
            (wf * 0.64, lf * 0.34),
            (wf * 0.64, lf * 0.56),
            (wf * 0.36, lf * 0.56),
        ],
        kind: "park".to_string(),
    });

    // Pond inside park
    osm.water_polys.push(OsmWaterPoly {
        polygon: vec![
            (wf * 0.45, lf * 0.41),
            (wf * 0.55, lf * 0.41),
            (wf * 0.56, lf * 0.49),
            (wf * 0.44, lf * 0.49),
        ],
        water_type: "pond".to_string(),
    });

    // Forest hill in north
    osm.landuses.push(OsmLanduse {
        polygon: vec![
            (wf * 0.05, lf * 0.05),
            (wf * 0.42, lf * 0.05),
            (wf * 0.38, lf * 0.24),
            (wf * 0.05, lf * 0.24),
        ],
        kind: "forest".to_string(),
    });

    // Road grid
    osm.roads.push(OsmRoad {
        points: vec![(wf * 0.04, lf * 0.32), (wf * 0.96, lf * 0.32)],
        highway_type: "primary".to_string(),
        width_m: 9.0,
        is_bridge: false,
        is_tunnel: false,
        surface: Some("asphalt".to_string()),
        tracktype: None,
        name: Some("пр. Центральный".to_string()),
        lanes: Some(2),
    });
    osm.roads.push(OsmRoad {
        points: vec![(wf * 0.04, lf * 0.58), (wf * 0.96, lf * 0.58)],
        highway_type: "secondary".to_string(),
        width_m: 7.5,
        is_bridge: false,
        is_tunnel: false,
        surface: Some("asphalt".to_string()),
        tracktype: None,
        name: Some("ул. Садовая".to_string()),
        lanes: Some(2),
    });
    osm.roads.push(OsmRoad {
        points: vec![(wf * 0.34, lf * 0.08), (wf * 0.34, lf * 0.92)],
        highway_type: "secondary".to_string(),
        width_m: 7.5,
        is_bridge: true,
        is_tunnel: false,
        surface: Some("asphalt".to_string()),
        tracktype: None,
        name: Some("ул. Мостовая".to_string()),
        lanes: Some(2),
    });
    osm.roads.push(OsmRoad {
        points: vec![(wf * 0.66, lf * 0.08), (wf * 0.66, lf * 0.92)],
        highway_type: "residential".to_string(),
        width_m: 5.5,
        is_bridge: true,
        is_tunnel: false,
        surface: Some("gravel".to_string()),
        tracktype: None,
        name: Some("ул. Лесная".to_string()),
        lanes: Some(2),
    });

    // Detailed buildings around the central park
    let colors = ["#dce0e6", "#9e5e50", "#c8b99c", "#6c727a", "#b87a52", "#e8e4dc"];
    let roofs = ["flat", "gabled", "hipped", "pyramidal", "dome"];
    let mut bid = 1u64;
    for row in 0..3 {
        for col in 0..4 {
            let bx = wf * (0.12 + col as f64 * 0.21);
            let bz = lf * (0.14 + row as f64 * 0.29);
            if bx > wf * 0.33 && bx < wf * 0.65 && bz > lf * 0.30 && bz < lf * 0.57 {
                continue;
            }
            let bw = (10.0 + ((bid * 7 + seed) % 12) as f64).min(wf * 0.14);
            let bh = (9.0 + ((bid * 5 + seed) % 10) as f64).min(lf * 0.14);
            let levels = 2 + ((bid + seed) % 7) as u32;
            osm.buildings.push(OsmBuilding {
                id: bid,
                polygon: vec![
                    (bx, bz),
                    (bx + bw, bz),
                    (bx + bw, bz + bh),
                    (bx, bz + bh),
                ],
                holes: Vec::new(),
                is_part: false,
                height_m: 0.0,
                levels,
                flats: 0,
                roof_levels: 0,
                min_height_m: 0.0,
                min_level: 0,
                material: Some(if bid % 3 == 0 { "brick" } else { "concrete" }.to_string()),
                color: Some(colors[(bid as usize) % colors.len()].to_string()),
                roof_shape: roofs[(bid as usize) % roofs.len()].to_string(),
                has_explicit_roof_shape: true,
                roof_color: Some(if bid % 2 == 0 { "#8a3a2f" } else { "#3e4248" }.to_string()),
                roof_material: None,
                roof_height_m: 3.5,
                building_type: "yes".to_string(),
                building_use: None,
                name: Some(format!("Дом №{bid}")),
                addr_housenumber: Some(format!("{bid}")),
                addr_street: Some("ул. Центральная".to_string()),
            });
            bid += 1;
        }
    }

    // Streetlamps & monument in park
    osm.nodes.push(OsmNodeFeature {
        x: wf * 0.50,
        z: lf * 0.37,
        kind: "monument".to_string(),
        leaf_type: None,
    });
    for i in 0..8 {
        let px = wf * (0.12 + i as f64 * 0.105);
        osm.nodes.push(OsmNodeFeature {
            x: px,
            z: lf * 0.305,
            kind: "street_lamp".to_string(),
            leaf_type: None,
        });
    }

    // Scenic railway curving across the river on a masonry railway bridge
    osm.railways.push(OsmRailway {
        points: vec![
            (wf * 0.86, lf * 0.06),
            (wf * 0.86, lf * 0.45),
            (wf * 0.82, lf * 0.94),
        ],
        rail_type: "rail".to_string(),
        is_bridge: true,
        is_tunnel: false,
    });

    (elev, osm)
}
