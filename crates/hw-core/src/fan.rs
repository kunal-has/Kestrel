use std::collections::VecDeque;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::{HwError, HwResult};

/// Un-overridable hardware safety thresholds required across all fan tiers.
pub const CPU_SAFETY_TEMP_C: u8 = 92;
pub const GPU_SAFETY_TEMP_C: u8 = 84;
pub const DEFAULT_HYSTERESIS_C: u8 = 4;
pub const MIN_CURVE_TEMP_C: u8 = 30;
pub const MAX_CURVE_TEMP_C: u8 = 100;
pub const CURVE_POINT_COUNT: usize = 10;

/// Active tier selected by the universal 3-tier fan waterfall:
/// `WMI Fan Tables` -> `EnergyDrv` -> `PawnIO EC`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FanTier {
    WmiFanTable,
    EnergyDrv,
    PawnIoEc,
    #[default]
    Unavailable,
}

impl FanTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::WmiFanTable => "WMI Fan Tables",
            Self::EnergyDrv => "EnergyDrv",
            Self::PawnIoEc => "PawnIO EC",
            Self::Unavailable => "BIOS Auto (Read-Only)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FanMode {
    #[default]
    BiosAuto,
    CustomCurve,
    FullSpeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanCurvePoint {
    pub temp_c: u8,
    pub duty_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyPolicy {
    pub cpu_force_max_c: u8,
    pub gpu_force_max_c: u8,
    pub hysteresis_c: u8,
    pub smoothing_window_ms: u32,
}

impl Default for SafetyPolicy {
    fn default() -> Self {
        Self {
            cpu_force_max_c: CPU_SAFETY_TEMP_C,
            gpu_force_max_c: GPU_SAFETY_TEMP_C,
            hysteresis_c: DEFAULT_HYSTERESIS_C,
            smoothing_window_ms: 2500,
        }
    }
}

impl SafetyPolicy {
    /// Clamps policy values so callers can never weaken safety thresholds.
    pub fn clamped(mut self) -> Self {
        self.cpu_force_max_c = self.cpu_force_max_c.min(CPU_SAFETY_TEMP_C).max(60);
        self.gpu_force_max_c = self.gpu_force_max_c.min(GPU_SAFETY_TEMP_C).max(60);
        self.hysteresis_c = self.hysteresis_c.clamp(2, 8);
        self.smoothing_window_ms = self.smoothing_window_ms.clamp(500, 10_000);
        self
    }

    pub fn should_force_max(&self, cpu_temp_c: Option<f32>, gpu_temp_c: Option<f32>) -> bool {
        let cpu_trip = cpu_temp_c.is_some_and(|t| t >= self.cpu_force_max_c as f32);
        let gpu_trip = gpu_temp_c.is_some_and(|t| t >= self.gpu_force_max_c as f32);
        cpu_trip || gpu_trip
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FanChannel {
    Cpu,
    Gpu,
}

impl FanChannel {
    pub fn safety_temp_c(self) -> u8 {
        match self {
            Self::Cpu => CPU_SAFETY_TEMP_C,
            Self::Gpu => GPU_SAFETY_TEMP_C,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanCurve {
    pub channel: FanChannel,
    pub mode: FanMode,
    pub points: Vec<FanCurvePoint>,
    pub hysteresis_c: u8,
    pub smoothing_window_ms: u32,
}

impl FanCurve {
    pub fn default_cpu() -> Self {
        Self {
            channel: FanChannel::Cpu,
            mode: FanMode::BiosAuto,
            points: vec![
                FanCurvePoint { temp_c: 35, duty_pct: 20 },
                FanCurvePoint { temp_c: 45, duty_pct: 28 },
                FanCurvePoint { temp_c: 55, duty_pct: 38 },
                FanCurvePoint { temp_c: 62, duty_pct: 48 },
                FanCurvePoint { temp_c: 68, duty_pct: 58 },
                FanCurvePoint { temp_c: 74, duty_pct: 68 },
                FanCurvePoint { temp_c: 80, duty_pct: 78 },
                FanCurvePoint { temp_c: 85, duty_pct: 88 },
                FanCurvePoint { temp_c: 90, duty_pct: 95 },
                FanCurvePoint { temp_c: 92, duty_pct: 100 },
            ],
            hysteresis_c: DEFAULT_HYSTERESIS_C,
            smoothing_window_ms: 2500,
        }
    }

    pub fn default_gpu() -> Self {
        Self {
            channel: FanChannel::Gpu,
            mode: FanMode::BiosAuto,
            points: vec![
                FanCurvePoint { temp_c: 35, duty_pct: 18 },
                FanCurvePoint { temp_c: 45, duty_pct: 26 },
                FanCurvePoint { temp_c: 52, duty_pct: 36 },
                FanCurvePoint { temp_c: 58, duty_pct: 48 },
                FanCurvePoint { temp_c: 64, duty_pct: 58 },
                FanCurvePoint { temp_c: 69, duty_pct: 68 },
                FanCurvePoint { temp_c: 74, duty_pct: 78 },
                FanCurvePoint { temp_c: 78, duty_pct: 88 },
                FanCurvePoint { temp_c: 81, duty_pct: 95 },
                FanCurvePoint { temp_c: 84, duty_pct: 100 },
            ],
            hysteresis_c: DEFAULT_HYSTERESIS_C,
            smoothing_window_ms: 2500,
        }
    }

    pub fn validate_and_enforce_safety(&mut self) -> HwResult<()> {
        if self.points.is_empty() {
            return Err(HwError::InvalidArgument(
                "fan curve must contain at least one point".to_string(),
            ));
        }

        let safety_temp = self.channel.safety_temp_c();
        for p in &mut self.points {
            p.temp_c = p.temp_c.clamp(MIN_CURVE_TEMP_C, MAX_CURVE_TEMP_C);
            p.duty_pct = p.duty_pct.clamp(0, 100);
            if p.temp_c >= safety_temp {
                p.duty_pct = 100;
            }
        }

        self.points.sort_by_key(|p| p.temp_c);

        let mut max_duty = 0u8;
        for p in &mut self.points {
            if p.duty_pct < max_duty {
                p.duty_pct = max_duty;
            }
            max_duty = p.duty_pct;
        }

        self.hysteresis_c = self.hysteresis_c.clamp(2, 8);
        self.smoothing_window_ms = self.smoothing_window_ms.clamp(500, 10_000);
        Ok(())
    }

    pub fn evaluate(&self, temp_c: f32) -> u8 {
        if temp_c >= self.channel.safety_temp_c() as f32 {
            return 100;
        }
        if self.points.is_empty() {
            return 100;
        }
        if temp_c <= self.points[0].temp_c as f32 {
            return self.points[0].duty_pct;
        }
        for pair in self.points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if temp_c <= b.temp_c as f32 {
                let span = (b.temp_c - a.temp_c).max(1) as f32;
                let ratio = (temp_c - a.temp_c as f32) / span;
                let duty = a.duty_pct as f32 + (b.duty_pct as f32 - a.duty_pct as f32) * ratio;
                return duty.round().clamp(0.0, 100.0) as u8;
            }
        }
        self.points.last().map(|p| p.duty_pct).unwrap_or(100)
    }

    pub fn to_ten_point_levels(&self) -> [u8; CURVE_POINT_COUNT] {
        let mut levels = [0u8; CURVE_POINT_COUNT];
        for (i, slot) in levels.iter_mut().enumerate() {
            let temp = MIN_CURVE_TEMP_C as f32
                + (MAX_CURVE_TEMP_C - MIN_CURVE_TEMP_C) as f32
                    * (i as f32 / (CURVE_POINT_COUNT - 1) as f32);
            let duty = self.evaluate(temp);
            *slot = if duty == 0 {
                0
            } else {
                ((duty as f32 / 10.0).ceil() as u8).clamp(1, 10)
            };
        }
        levels
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanCurveApplyResult {
    pub tier: FanTier,
    pub mode: FanMode,
    pub verified: bool,
    pub message: String,
    pub read_back_points: Option<Vec<FanCurvePoint>>,
}

#[derive(Debug, Clone)]
pub struct MovingAverageFilter {
    window_ms: u32,
    samples: VecDeque<(u64, f32)>,
}

impl MovingAverageFilter {
    pub fn new(window_ms: u32) -> Self {
        Self {
            window_ms: window_ms.max(500),
            samples: VecDeque::with_capacity(16),
        }
    }

    pub fn push(&mut self, timestamp_ms: u64, value: f32) -> f32 {
        self.samples.push_back((timestamp_ms, value));
        let cutoff = timestamp_ms.saturating_sub(self.window_ms as u64);
        while self.samples.front().is_some_and(|(ts, _)| *ts < cutoff) {
            self.samples.pop_front();
        }
        let sum: f32 = self.samples.iter().map(|(_, v)| *v).sum();
        sum / (self.samples.len().max(1) as f32)
    }

    pub fn reset(&mut self) {
        self.samples.clear();
    }
}

#[async_trait]
pub trait FanController: Send + Sync {
    fn tier(&self) -> FanTier;
    fn is_supported(&self) -> bool;
    fn supports_curve_editing(&self) -> bool;
    fn supports_full_speed(&self) -> bool {
        self.is_supported()
    }
    async fn fan_count(&self) -> HwResult<u8>;
    async fn get_fan_rpms(&self) -> HwResult<Vec<u32>>;
    async fn get_fan_max_rpm(&self) -> HwResult<Option<u32>>;
    async fn apply_curve(&self, curve: &FanCurve) -> HwResult<FanCurveApplyResult>;
    async fn set_manual_duty_pct(&self, _duty_pct: u8) -> HwResult<()> {
        Err(HwError::Unsupported {
            feature: "direct manual fan duty",
        })
    }
    async fn set_full_speed(&self, enabled: bool) -> HwResult<()>;
    async fn restore_bios_auto(&self) -> HwResult<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_zone_cannot_be_dragged_below_100() {
        let mut curve = FanCurve::default_cpu();
        curve.points.push(FanCurvePoint { temp_c: 94, duty_pct: 40 });
        curve.validate_and_enforce_safety().unwrap();
        let forced = curve.points.iter().find(|p| p.temp_c == 94).unwrap();
        assert_eq!(forced.duty_pct, 100);
        assert_eq!(curve.evaluate(92.0), 100);
    }

    #[test]
    fn gpu_safety_threshold_is_84c() {
        let policy = SafetyPolicy::default().clamped();
        assert!(!policy.should_force_max(Some(80.0), Some(83.9)));
        assert!(policy.should_force_max(Some(70.0), Some(84.0)));
        assert!(policy.should_force_max(Some(92.0), Some(50.0)));
    }
}
