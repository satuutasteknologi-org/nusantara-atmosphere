use h3o::{CellIndex, LatLng, Resolution};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawTelemetry {
    pub lat: f64,
    pub lon: f64,
    pub timestamp: i64,
    pub temp_2m: f32,
    pub wind_u: f32,
    pub wind_v: f32,
    pub pressure: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct H3TelemetryNode {
    pub h3_index: String,
    pub timestamp: i64,
    pub temp_2m: f32,
    pub wind_u: f32,
    pub wind_v: f32,
    pub pressure: f32,
}

impl H3TelemetryNode {
    /// Convert Raw Lat/Lon to H3 Hexagon Node at Resolution 9 (~0.1 km^2) or 8 (~0.7 km^2)
    /// This acts as our Spatial Indexing SSOT
    pub fn from_raw(raw: &RawTelemetry, res: Resolution) -> Result<Self, h3o::error::InvalidLatLng> {
        let latlng = LatLng::new(raw.lat, raw.lon)?;
        let cell = latlng.to_cell(res);

        Ok(Self {
            h3_index: cell.to_string(),
            timestamp: raw.timestamp,
            temp_2m: raw.temp_2m,
            wind_u: raw.wind_u,
            wind_v: raw.wind_v,
            pressure: raw.pressure,
        })
    }
}
