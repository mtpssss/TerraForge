use crate::config::BoundingBox;
use std::f64::consts::PI;

const EARTH_RADIUS: f64 = 6_378_137.0;

#[derive(Debug, Clone)]
pub struct GeoTransform {
    pub bbox: BoundingBox,
    pub scale_meters_per_block: f64,
    pub width: usize,
    pub length: usize,
    pub origin_lon: f64,
    pub origin_lat: f64,
    cos_lat: f64,
}

impl GeoTransform {
    pub fn new(bbox: BoundingBox, scale_meters_per_block: f64) -> Self {
        let mid_lat = (bbox.south + bbox.north) * 0.5;
        let cos_lat = (mid_lat * PI / 180.0).cos().max(0.1);
        let meters_w = (bbox.east - bbox.west).abs() * (PI / 180.0) * EARTH_RADIUS * cos_lat;
        let meters_h = (bbox.north - bbox.south).abs() * (PI / 180.0) * EARTH_RADIUS;

        let scale = scale_meters_per_block.clamp(0.25, 25.0);
        let width = (meters_w / scale).round().clamp(32.0, 4096.0) as usize;
        let length = (meters_h / scale).round().clamp(32.0, 4096.0) as usize;

        Self {
            origin_lon: bbox.west,
            origin_lat: bbox.north, // Z increases southward in Minecraft
            bbox,
            scale_meters_per_block: scale,
            width,
            length,
            cos_lat,
        }
    }

    /// Convert (lat, lon) to Minecraft local grid coordinates (x, z)
    pub fn latlon_to_xz(&self, lat: f64, lon: f64) -> (f64, f64) {
        let dx_m = (lon - self.origin_lon) * (PI / 180.0) * EARTH_RADIUS * self.cos_lat;
        let dz_m = (self.origin_lat - lat) * (PI / 180.0) * EARTH_RADIUS;
        (dx_m / self.scale_meters_per_block, dz_m / self.scale_meters_per_block)
    }

    /// Convert local grid coordinates (x, z) back to (lat, lon)
    pub fn xz_to_latlon(&self, x: f64, z: f64) -> (f64, f64) {
        let dx_m = x * self.scale_meters_per_block;
        let dz_m = z * self.scale_meters_per_block;
        let lon = self.origin_lon + dx_m / ((PI / 180.0) * EARTH_RADIUS * self.cos_lat);
        let lat = self.origin_lat - dz_m / ((PI / 180.0) * EARTH_RADIUS);
        (lat, lon)
    }

    pub fn meters_size(&self) -> (f64, f64) {
        (
            self.width as f64 * self.scale_meters_per_block,
            self.length as f64 * self.scale_meters_per_block,
        )
    }
}

/// Convert (lat, lon, zoom) to fractional Web Mercator tile coordinates (tx, ty)
pub fn latlon_to_tile_f64(lat: f64, lon: f64, zoom: u32) -> (f64, f64) {
    let n = (1u64 << zoom) as f64;
    let x = (lon + 180.0) / 360.0 * n;
    let lat_rad = lat.clamp(-85.0511, 85.0511) * PI / 180.0;
    let y = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / PI) * 0.5 * n;
    (x, y)
}
