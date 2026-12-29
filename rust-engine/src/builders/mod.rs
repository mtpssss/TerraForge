pub mod border;
pub mod buildings;
pub mod details;
pub mod infill;
pub mod post_war;
pub mod railways;
pub mod roads;
pub mod terrain;
pub mod vegetation;
pub mod water;

/// Deterministic fast hash for procedural variation
#[inline]
pub fn hash2d(x: i32, z: i32, seed: u64) -> u64 {
    let mut h = (x as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (z as u64).wrapping_mul(0xBF58476D1CE4E5B9)
        ^ seed.wrapping_mul(0x94D049BB133111EB);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
    h ^ (h >> 31)
}

#[inline]
pub fn point_in_polygon(px: f64, pz: f64, poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, zi) = poly[i];
        let (xj, zj) = poly[j];
        let intersect = ((zi > pz) != (zj > pz))
            && (px < (xj - xi) * (pz - zi) / ((zj - zi).abs().max(1e-9) * (zj - zi).signum()) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[inline]
pub fn polygon_bbox(poly: &[(f64, f64)]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::MAX;
    let mut min_z = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_z = f64::MIN;
    for &(x, z) in poly {
        if x < min_x { min_x = x; }
        if z < min_z { min_z = z; }
        if x > max_x { max_x = x; }
        if z > max_z { max_z = z; }
    }
    (min_x, min_z, max_x, max_z)
}

#[inline]
pub fn dist_point_to_segment(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let dx = bx - ax;
    let dz = bz - az;
    let len_sq = dx * dx + dz * dz;
    if len_sq < 1e-8 {
        return ((px - ax).powi(2) + (pz - az).powi(2)).sqrt();
    }
    let t = (((px - ax) * dx + (pz - az) * dz) / len_sq).clamp(0.0, 1.0);
    let cx = ax + t * dx;
    let cz = az + t * dz;
    ((px - cx).powi(2) + (pz - cz).powi(2)).sqrt()
}

#[allow(dead_code)]
pub fn rasterize_polyline(
    pts: &[(f64, f64)],
    mut f: impl FnMut(i32, i32, usize, f64, f64),
) {
    for i in 0..pts.len().saturating_sub(1) {
        let (x0, z0) = pts[i];
        let (x1, z1) = pts[i + 1];
        let dx = x1 - x0;
        let dz = z1 - z0;
        let steps = dx.abs().max(dz.abs()).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let x = (x0 + dx * t).round() as i32;
            let z = (z0 + dz * t).round() as i32;
            f(x, z, i, dx, dz);
        }
    }
}
