use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::battery::BatteryTelemetry;
use crate::error::HwResult;
use crate::thermal::ThermalMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawSensorProbe {
    pub probe_name: String,
    pub raw_value: String,
    pub normalized_value: String,
    pub status_ok: bool,
    pub status_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub timestamp: DateTime<Utc>,
    pub cpu_temp_c: Option<f32>,
    pub cpu_load_pct: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub gpu_sleeping: bool,
    pub cpu_freq_mhz: Option<u32>,
    pub gpu_power_watts: Option<f32>,
    #[serde(default)]
    pub gpu_core_clock_mhz: Option<u32>,
    #[serde(default)]
    pub gpu_mem_clock_mhz: Option<u32>,
    #[serde(default)]
    pub gpu_util_pct: Option<u8>,
    #[serde(default)]
    pub gpu_vram_used_mb: Option<u64>,
    #[serde(default)]
    pub gpu_vram_total_mb: Option<u64>,
    pub fan_rpms: Vec<u32>,
    pub fan_max_rpm: Option<u32>,
    pub thermal_mode: ThermalMode,
    pub battery: BatteryTelemetry,
    pub safety_override_active: bool,
    pub temp_source: Option<String>,
    pub gpu_source: Option<String>,
    pub fan1_source: Option<String>,
    pub fan2_source: Option<String>,
    #[serde(default)]
    pub raw_probes: Vec<RawSensorProbe>,
}

#[async_trait]
pub trait TelemetrySource: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn sample(&self) -> HwResult<TelemetrySnapshot>;
}
