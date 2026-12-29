//! Safe GPU tuning / overclocking domain types (NVML-backed, zero link-time dependency).

use serde::{Deserialize, Serialize};

/// Hardware-reported tuning limits and capabilities for the active discrete GPU.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuTuningCaps {
    pub gpu_name: String,
    pub nvml_present: bool,
    pub nvapi_present: bool,
    pub gpu_sleeping: bool,
    pub power_limit_supported: bool,
    pub min_power_limit_w: Option<f32>,
    pub default_power_limit_w: Option<f32>,
    pub max_power_limit_w: Option<f32>,
    pub current_power_limit_w: Option<f32>,
    pub temp_limit_supported: bool,
    pub min_temp_limit_c: Option<u32>,
    pub default_temp_limit_c: Option<u32>,
    pub max_temp_limit_c: Option<u32>,
    pub current_temp_limit_c: Option<u32>,
    pub core_offset_supported: bool,
    pub core_offset_min_mhz: i32,
    pub core_offset_max_mhz: i32,
    pub current_core_offset_mhz: i32,
    pub mem_offset_supported: bool,
    pub mem_offset_min_mhz: i32,
    pub mem_offset_max_mhz: i32,
    pub current_mem_offset_mhz: i32,
    pub clock_lock_supported: bool,
    pub locked_min_mhz: Option<u32>,
    pub locked_max_mhz: Option<u32>,
    pub thermal_limit_c: Option<u32>,
    pub driver_note: Option<String>,
}

/// User-configurable GPU tuning profile (persisted safely in `%APPDATA%\Kestrel\tuning.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GpuTuningProfile {
    #[serde(default)]
    pub core_offset_mhz: i32,
    #[serde(default)]
    pub mem_offset_mhz: i32,
    #[serde(default)]
    pub power_limit_w: Option<f32>,
    #[serde(default)]
    pub temp_limit_c: Option<u32>,
    #[serde(default)]
    pub lock_max_clock_mhz: Option<u32>,
    #[serde(default)]
    pub apply_on_launch: bool,
}

impl GpuTuningProfile {
    /// Clamps every tuning parameter to safe laptop bounds (defense against malformed JSON or extreme OC).
    pub fn sanitized(mut self, caps: Option<&GpuTuningCaps>) -> Self {
        let (c_min, c_max) = caps
            .filter(|c| c.core_offset_supported)
            .map(|c| (c.core_offset_min_mhz.max(-400), c.core_offset_max_mhz.min(400)))
            .unwrap_or((-300, 250));
        let (m_min, m_max) = caps
            .filter(|c| c.mem_offset_supported)
            .map(|c| (c.mem_offset_min_mhz.max(-600), c.mem_offset_max_mhz.min(1200)))
            .unwrap_or((-500, 1000));

        self.core_offset_mhz = self.core_offset_mhz.clamp(c_min.min(0), c_max.max(0));
        self.mem_offset_mhz = self.mem_offset_mhz.clamp(m_min.min(0), m_max.max(0));

        if let Some(pw) = self.power_limit_w {
            if !pw.is_finite() {
                self.power_limit_w = None;
            } else if let (Some(lo), Some(hi)) = (
                caps.and_then(|c| c.min_power_limit_w),
                caps.and_then(|c| c.max_power_limit_w),
            ) {
                self.power_limit_w = Some(pw.clamp(lo, hi));
            } else {
                self.power_limit_w = Some(pw.clamp(25.0, 250.0));
            }
        }

        if let Some(tc) = self.temp_limit_c {
            if let (Some(lo), Some(hi)) = (
                caps.and_then(|c| c.min_temp_limit_c),
                caps.and_then(|c| c.max_temp_limit_c),
            ) {
                self.temp_limit_c = Some(tc.clamp(lo, hi));
            } else {
                self.temp_limit_c = Some(tc.clamp(60, 92));
            }
        }

        if let Some(clk) = self.lock_max_clock_mhz {
            self.lock_max_clock_mhz = Some(clk.clamp(600, 3200));
        }
        self
    }

    pub fn stock() -> Self {
        Self::default()
    }
}

/// 1-click tuning preset buttons inside the Tuning view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuTuningPreset {
    QuietCap,
    Stock,
    BalancedOc,
    TurboOc,
}

impl GpuTuningPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::QuietCap => "Quiet Cap",
            Self::Stock => "Stock",
            Self::BalancedOc => "Mild OC",
            Self::TurboOc => "Turbo OC",
        }
    }

    pub const ALL: &'static [Self] = &[Self::QuietCap, Self::Stock, Self::BalancedOc, Self::TurboOc];

    pub fn build(self, caps: &GpuTuningCaps) -> GpuTuningProfile {
        let mut p = GpuTuningProfile::default();
        match self {
            Self::QuietCap => {
                p.core_offset_mhz = 0;
                p.mem_offset_mhz = 0;
                if let (Some(lo), Some(def)) = (caps.min_power_limit_w, caps.default_power_limit_w) {
                    p.power_limit_w = Some((def * 0.78).max(lo).round());
                }
                if caps.temp_limit_supported {
                    if let (Some(lo), Some(def)) = (caps.min_temp_limit_c, caps.default_temp_limit_c) {
                        p.temp_limit_c = Some(78u32.clamp(lo, def));
                    }
                }
                if caps.clock_lock_supported {
                    p.lock_max_clock_mhz = Some(1650);
                }
            }
            Self::Stock => {
                p.power_limit_w = caps.default_power_limit_w.or(caps.current_power_limit_w);
                if caps.temp_limit_supported {
                    p.temp_limit_c = caps.default_temp_limit_c.or(caps.current_temp_limit_c);
                }
            }
            Self::BalancedOc => {
                if caps.core_offset_supported && caps.core_offset_max_mhz > 0 {
                    let scaled = ((caps.core_offset_max_mhz as f32 * 0.25) / 5.0).round() as i32 * 5;
                    p.core_offset_mhz = scaled.clamp(60, 100).min(caps.core_offset_max_mhz);
                }
                if caps.mem_offset_supported && caps.mem_offset_max_mhz > 0 {
                    let scaled = ((caps.mem_offset_max_mhz as f32 * 0.30) / 25.0).round() as i32 * 25;
                    p.mem_offset_mhz = scaled.clamp(200, 350).min(caps.mem_offset_max_mhz);
                }
                if caps.power_limit_supported {
                    if let (Some(def), Some(hi)) = (caps.default_power_limit_w, caps.max_power_limit_w) {
                        p.power_limit_w = Some(((def + hi) * 0.5).round());
                    } else {
                        p.power_limit_w = caps.max_power_limit_w.or(caps.default_power_limit_w);
                    }
                } else {
                    p.power_limit_w = caps.default_power_limit_w.or(caps.current_power_limit_w);
                }
                if caps.temp_limit_supported {
                    p.temp_limit_c = caps.default_temp_limit_c.or(caps.max_temp_limit_c);
                }
            }
            Self::TurboOc => {
                if caps.core_offset_supported && caps.core_offset_max_mhz > 0 {
                    let scaled = ((caps.core_offset_max_mhz as f32 * 0.40) / 5.0).round() as i32 * 5;
                    p.core_offset_mhz = scaled.clamp(115, 165).min(caps.core_offset_max_mhz);
                }
                if caps.mem_offset_supported && caps.mem_offset_max_mhz > 0 {
                    let scaled = ((caps.mem_offset_max_mhz as f32 * 0.50) / 25.0).round() as i32 * 25;
                    p.mem_offset_mhz = scaled.clamp(400, 650).min(caps.mem_offset_max_mhz);
                }
                if let Some(hi) = caps.max_power_limit_w {
                    p.power_limit_w = Some(hi);
                } else {
                    p.power_limit_w = caps.default_power_limit_w.or(caps.current_power_limit_w);
                }
                if caps.temp_limit_supported {
                    p.temp_limit_c = caps.max_temp_limit_c.or(caps.default_temp_limit_c);
                }
            }
        }
        p.sanitized(Some(caps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuning_profile_sanitizes_extreme_and_nan_values() {
        let caps = GpuTuningCaps {
            power_limit_supported: true,
            min_power_limit_w: Some(45.0),
            default_power_limit_w: Some(95.0),
            max_power_limit_w: Some(115.0),
            core_offset_supported: true,
            core_offset_min_mhz: -250,
            core_offset_max_mhz: 200,
            mem_offset_supported: true,
            mem_offset_min_mhz: -400,
            mem_offset_max_mhz: 800,
            ..Default::default()
        };
        let wild = GpuTuningProfile {
            core_offset_mhz: 9999,
            mem_offset_mhz: -9999,
            power_limit_w: Some(500.0),
            temp_limit_c: Some(150),
            lock_max_clock_mhz: Some(9999),
            apply_on_launch: false,
        }
        .sanitized(Some(&caps));
        assert_eq!(wild.core_offset_mhz, 200);
        assert_eq!(wild.mem_offset_mhz, -400);
        assert_eq!(wild.power_limit_w, Some(115.0));
        assert_eq!(wild.temp_limit_c, Some(92));
        assert_eq!(wild.lock_max_clock_mhz, Some(3200));

        let nan = GpuTuningProfile {
            power_limit_w: Some(f32::NAN),
            ..Default::default()
        }
        .sanitized(Some(&caps));
        assert_eq!(nan.power_limit_w, None);
    }
}
