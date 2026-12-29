//! Universal 3-tier closed-loop fan engine with 2.5s moving-average smoothing,
//! configurable hysteresis (2–8°C), ramp smoothing, read-back verification,
//! persistence, and un-overridable thermal safety override (`>= 92°C CPU` / `>= 84°C GPU`).

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use hw_core::{
    FanChannel, FanController, FanCurve, FanCurveApplyResult, FanMode, FanTier, HwResult,
    MovingAverageFilter, SafetyPolicy, TelemetrySource, CPU_SAFETY_TEMP_C, GPU_SAFETY_TEMP_C,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

const LOOP_INTERVAL_MS: u64 = 500;
const SAFETY_RELEASE_MARGIN_C: f32 = 4.0;
const MAX_RAMP_DOWN_STEP_PCT: u8 = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanEngineConfig {
    pub is_custom_curve_active: bool,
    pub mode: FanMode,
    pub cpu_curve: FanCurve,
    pub gpu_curve: FanCurve,
    pub ramp_smoothing_enabled: bool,
}

impl Default for FanEngineConfig {
    fn default() -> Self {
        Self {
            is_custom_curve_active: false,
            mode: FanMode::BiosAuto,
            cpu_curve: FanCurve::default_cpu(),
            gpu_curve: FanCurve::default_gpu(),
            ramp_smoothing_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanEngineStatus {
    pub tier: FanTier,
    pub mode: FanMode,
    pub curve_editable: bool,
    pub full_speed_supported: bool,
    pub cpu_curve: FanCurve,
    pub gpu_curve: FanCurve,
    pub cpu_raw_temp_c: Option<f32>,
    pub gpu_raw_temp_c: Option<f32>,
    pub cpu_smoothed_temp_c: Option<f32>,
    pub gpu_smoothed_temp_c: Option<f32>,
    pub cpu_target_duty_pct: u8,
    pub gpu_target_duty_pct: u8,
    pub safety_override_active: bool,
    pub safety_reason: Option<String>,
    pub ramp_smoothing_enabled: bool,
    pub last_apply_result: Option<FanCurveApplyResult>,
    pub last_tick_at: Option<DateTime<Utc>>,
}

struct HysteresisChannel {
    filter: MovingAverageFilter,
    last_active_temp_c: Option<f32>,
    last_duty_pct: u8,
}

impl HysteresisChannel {
    fn new(window_ms: u32) -> Self {
        Self {
            filter: MovingAverageFilter::new(window_ms),
            last_active_temp_c: None,
            last_duty_pct: 0,
        }
    }

    fn reset(&mut self, window_ms: u32) {
        self.filter = MovingAverageFilter::new(window_ms);
        self.last_active_temp_c = None;
    }

    fn update(
        &mut self,
        now_ms: u64,
        raw_temp_c: Option<f32>,
        curve: &FanCurve,
        ramp_smoothing: bool,
    ) -> (Option<f32>, u8) {
        let Some(raw) = raw_temp_c else {
            return (None, self.last_duty_pct);
        };
        let smoothed = self.filter.push(now_ms, raw);
        let candidate_duty = curve.evaluate(smoothed);
        let hysteresis = curve.hysteresis_c.clamp(2, 8) as f32;

        let next_duty = match self.last_active_temp_c {
            None => {
                self.last_active_temp_c = Some(smoothed);
                candidate_duty
            }
            Some(ref_temp) => {
                if candidate_duty >= self.last_duty_pct {
                    if smoothed >= ref_temp {
                        self.last_active_temp_c = Some(smoothed);
                    }
                    candidate_duty
                } else if smoothed <= ref_temp - hysteresis {
                    self.last_active_temp_c = Some(smoothed);
                    if ramp_smoothing {
                        self.last_duty_pct
                            .saturating_sub(MAX_RAMP_DOWN_STEP_PCT)
                            .max(candidate_duty)
                    } else {
                        candidate_duty
                    }
                } else {
                    self.last_duty_pct
                }
            }
        };

        self.last_duty_pct = next_duty;
        (Some(smoothed), next_duty)
    }
}

struct EngineInner {
    config: FanEngineConfig,
    status: FanEngineStatus,
    cpu_ch: HysteresisChannel,
    gpu_ch: HysteresisChannel,
    last_applied_duty_sig: Option<(FanMode, u8, u8)>,
}

pub struct FanEngine {
    fan: Arc<dyn FanController>,
    telemetry: Arc<dyn TelemetrySource>,
    safety_policy: SafetyPolicy,
    inner: Arc<RwLock<EngineInner>>,
    stop_flag: Arc<AtomicBool>,
    resume_reset_flag: Arc<AtomicBool>,
}

impl FanEngine {
    pub fn new(fan: Arc<dyn FanController>, telemetry: Arc<dyn TelemetrySource>) -> Self {
        let mut config = load_fan_config();
        let _ = config.cpu_curve.validate_and_enforce_safety();
        let _ = config.gpu_curve.validate_and_enforce_safety();

        let status = FanEngineStatus {
            tier: fan.tier(),
            mode: config.mode,
            curve_editable: fan.supports_curve_editing(),
            full_speed_supported: fan.supports_full_speed(),
            cpu_curve: config.cpu_curve.clone(),
            gpu_curve: config.gpu_curve.clone(),
            cpu_raw_temp_c: None,
            gpu_raw_temp_c: None,
            cpu_smoothed_temp_c: None,
            gpu_smoothed_temp_c: None,
            cpu_target_duty_pct: 0,
            gpu_target_duty_pct: 0,
            safety_override_active: false,
            safety_reason: None,
            ramp_smoothing_enabled: config.ramp_smoothing_enabled,
            last_apply_result: None,
            last_tick_at: None,
        };

        let cpu_ch = HysteresisChannel::new(config.cpu_curve.smoothing_window_ms);
        let gpu_ch = HysteresisChannel::new(config.gpu_curve.smoothing_window_ms);

        Self {
            fan,
            telemetry,
            safety_policy: SafetyPolicy::default().clamped(),
            inner: Arc::new(RwLock::new(EngineInner {
                config,
                status,
                cpu_ch,
                gpu_ch,
                last_applied_duty_sig: None,
            })),
            stop_flag: Arc::new(AtomicBool::new(false)),
            resume_reset_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn controller(&self) -> Arc<dyn FanController> {
        Arc::clone(&self.fan)
    }

    pub fn status(&self) -> FanEngineStatus {
        self.inner.read().status.clone()
    }

    pub fn notify_system_resume(&self) {
        self.resume_reset_flag.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }

    /// Persists user curve draft atomically to `%APPDATA%\Kestrel\fan_curves.json`
    /// WITHOUT touching WMI hardware or resetting active mode/telemetry state.
    pub fn save_draft_curve(&self, mut curve: FanCurve) -> HwResult<FanEngineStatus> {
        curve.validate_and_enforce_safety()?;
        let mut inner = self.inner.write();
        match curve.channel {
            FanChannel::Cpu => {
                inner.config.cpu_curve = curve.clone();
                inner.status.cpu_curve = curve;
            }
            FanChannel::Gpu => {
                inner.config.gpu_curve = curve.clone();
                inner.status.gpu_curve = curve;
            }
        }
        let _ = save_fan_config(&inner.config);
        Ok(inner.status.clone())
    }

    /// Re-applies the saved 64-byte table ONCE if `is_custom_curve_active == true`
    /// (called on resume from sleep or when switching back into Custom Mode `255`).
    pub async fn reapply_custom_curve_if_active(&self) -> HwResult<()> {
        let curve = {
            let inner = self.inner.read();
            if !inner.config.is_custom_curve_active || inner.config.mode != FanMode::CustomCurve {
                return Ok(());
            }
            let mut c = inner.config.cpu_curve.clone();
            c.mode = FanMode::CustomCurve;
            c
        };
        if self.fan.tier() == FanTier::WmiFanTable && self.fan.supports_curve_editing() {
            let res = self.fan.apply_curve(&curve).await?;
            self.inner.write().status.last_apply_result = Some(res);
        }
        Ok(())
    }

    pub async fn apply_curve(&self, mut curve: FanCurve) -> HwResult<FanEngineStatus> {
        curve.validate_and_enforce_safety()?;
        let result = self.fan.apply_curve(&curve).await?;

        let status = {
            let mut inner = self.inner.write();
            match curve.channel {
                FanChannel::Cpu => {
                    inner.config.cpu_curve = curve.clone();
                    inner.status.cpu_curve = curve.clone();
                    inner.cpu_ch.reset(curve.smoothing_window_ms);
                }
                FanChannel::Gpu => {
                    inner.config.gpu_curve = curve.clone();
                    inner.status.gpu_curve = curve.clone();
                    inner.gpu_ch.reset(curve.smoothing_window_ms);
                }
            }
            inner.config.mode = curve.mode;
            inner.config.is_custom_curve_active = curve.mode == FanMode::CustomCurve;
            inner.status.mode = curve.mode;
            inner.status.last_apply_result = Some(result);
            inner.last_applied_duty_sig = None;
            let _ = save_fan_config(&inner.config);
            inner.status.clone()
        };

        Ok(status)
    }

    pub async fn set_mode(&self, mode: FanMode) -> HwResult<FanEngineStatus> {
        match mode {
            FanMode::BiosAuto => self.restore_bios_auto().await,
            FanMode::FullSpeed => {
                self.fan.set_full_speed(true).await?;
                let mut inner = self.inner.write();
                inner.config.mode = FanMode::FullSpeed;
                inner.config.is_custom_curve_active = false;
                inner.status.mode = FanMode::FullSpeed;
                inner.status.last_apply_result = Some(FanCurveApplyResult {
                    tier: self.fan.tier(),
                    mode: FanMode::FullSpeed,
                    verified: true,
                    message: "Engaged full-speed fan override (100%)".to_string(),
                    read_back_points: None,
                });
                let _ = save_fan_config(&inner.config);
                Ok(inner.status.clone())
            }
            FanMode::CustomCurve => {
                let cpu_curve = {
                    let mut curve = self.inner.read().config.cpu_curve.clone();
                    curve.mode = FanMode::CustomCurve;
                    curve
                };
                self.apply_curve(cpu_curve).await
            }
        }
    }

    pub async fn restore_bios_auto(&self) -> HwResult<FanEngineStatus> {
        self.fan.restore_bios_auto().await?;
        let mut inner = self.inner.write();
        inner.config.mode = FanMode::BiosAuto;
        inner.config.is_custom_curve_active = false;
        inner.status.mode = FanMode::BiosAuto;
        inner.status.safety_override_active = false;
        inner.status.safety_reason = None;
        inner.last_applied_duty_sig = None;
        inner.status.last_apply_result = Some(FanCurveApplyResult {
            tier: self.fan.tier(),
            mode: FanMode::BiosAuto,
            verified: true,
            message: "Restored BIOS Auto fan control".to_string(),
            read_back_points: None,
        });
        let _ = save_fan_config(&inner.config);
        Ok(inner.status.clone())
    }

    pub fn set_ramp_smoothing(&self, enabled: bool) -> FanEngineStatus {
        let mut inner = self.inner.write();
        inner.config.ramp_smoothing_enabled = enabled;
        inner.status.ramp_smoothing_enabled = enabled;
        let _ = save_fan_config(&inner.config);
        inner.status.clone()
    }

    /// Keeps `FanEngine` state synchronized when the user switches thermal mode away from Custom
    /// (via UI, tray, power rules, or `Fn + Q`) without issuing extra WMI calls.
    pub fn sync_external_thermal_mode(
        &self,
        thermal_mode: hw_core::ThermalMode,
    ) -> Option<FanEngineStatus> {
        if thermal_mode == hw_core::ThermalMode::Custom {
            return None;
        }
        let mut inner = self.inner.write();
        if inner.config.mode == FanMode::BiosAuto && !inner.config.is_custom_curve_active {
            return None;
        }
        inner.config.mode = FanMode::BiosAuto;
        inner.config.is_custom_curve_active = false;
        inner.status.mode = FanMode::BiosAuto;
        inner.status.safety_override_active = false;
        inner.status.safety_reason = None;
        inner.last_applied_duty_sig = None;
        let _ = save_fan_config(&inner.config);
        Some(inner.status.clone())
    }

    /// Evaluates one telemetry sample against the active fan curve, hysteresis, and safety policy.
    /// Callers with an existing telemetry loop can feed snapshots directly instead of spawning a
    /// duplicate WMI polling task.
    pub async fn process_sample(
        &self,
        snap: &hw_core::TelemetrySnapshot,
        now_ms: u64,
    ) -> FanEngineStatus {
        if self.resume_reset_flag.swap(false, Ordering::SeqCst) {
            let mut inner = self.inner.write();
            let cpu_w = inner.config.cpu_curve.smoothing_window_ms;
            let gpu_w = inner.config.gpu_curve.smoothing_window_ms;
            inner.cpu_ch.reset(cpu_w);
            inner.gpu_ch.reset(gpu_w);
            inner.last_applied_duty_sig = None;
            info!("Cleared fan smoothing buffers after system resume");
        }

        let (safety_trip_edge, should_release, mode, cpu_duty, status_snapshot, apply_ec_step) = {
            let mut inner = self.inner.write();
            let ramp = inner.config.ramp_smoothing_enabled;
            let cpu_curve = inner.config.cpu_curve.clone();
            let gpu_curve = inner.config.gpu_curve.clone();

            let (cpu_sm, cpu_target) =
                inner.cpu_ch.update(now_ms, snap.cpu_temp_c, &cpu_curve, ramp);
            let (gpu_sm, gpu_target) =
                inner.gpu_ch.update(now_ms, snap.gpu_temp_c, &gpu_curve, ramp);

            // Only engage software safety override when the user actively overrode BIOS
            // with a Custom Curve. In BiosAuto/FullSpeed, firmware already regulates fans.
            let custom_active = inner.config.mode == FanMode::CustomCurve;
            let raw_trip = custom_active
                && self
                    .safety_policy
                    .should_force_max(snap.cpu_temp_c, snap.gpu_temp_c);
            let sm_trip = custom_active && self.safety_policy.should_force_max(cpu_sm, gpu_sm);
            let trip = raw_trip || sm_trip;

            let cool_cpu = snap
                .cpu_temp_c
                .is_none_or(|t| t <= CPU_SAFETY_TEMP_C as f32 - SAFETY_RELEASE_MARGIN_C);
            let cool_gpu = snap
                .gpu_temp_c
                .is_none_or(|t| t <= GPU_SAFETY_TEMP_C as f32 - SAFETY_RELEASE_MARGIN_C);
            let was_override = inner.status.safety_override_active;
            let trip_edge = trip && !was_override;
            let release = was_override && (!custom_active || (!trip && cool_cpu && cool_gpu));

            if trip_edge {
                inner.status.safety_override_active = true;
                inner.status.safety_reason = Some(format!(
                    "Thermal safety ceiling breached (CPU {:?}°C / GPU {:?}°C)",
                    snap.cpu_temp_c.map(|v| v.round() as i32),
                    snap.gpu_temp_c.map(|v| v.round() as i32)
                ));
            } else if release {
                inner.status.safety_override_active = false;
                inner.status.safety_reason = None;
                inner.last_applied_duty_sig = None;
            }

            inner.status.cpu_raw_temp_c = snap.cpu_temp_c;
            inner.status.gpu_raw_temp_c = snap.gpu_temp_c;
            inner.status.cpu_smoothed_temp_c = cpu_sm;
            inner.status.gpu_smoothed_temp_c = gpu_sm;
            inner.status.cpu_target_duty_pct = if inner.status.safety_override_active {
                100
            } else {
                cpu_target
            };
            inner.status.gpu_target_duty_pct = if inner.status.safety_override_active {
                100
            } else {
                gpu_target
            };
            inner.status.last_tick_at = Some(Utc::now());

            let sig = (
                inner.config.mode,
                inner.status.cpu_target_duty_pct,
                inner.status.gpu_target_duty_pct,
            );
            let needs_ec_step = inner.config.mode == FanMode::CustomCurve
                && !inner.status.safety_override_active
                && self.fan.tier() == FanTier::PawnIoEc
                && inner.last_applied_duty_sig != Some(sig);

            if needs_ec_step {
                inner.last_applied_duty_sig = Some(sig);
            }

            (
                trip_edge,
                release,
                inner.config.mode,
                inner
                    .status
                    .cpu_target_duty_pct
                    .max(inner.status.gpu_target_duty_pct),
                inner.status.clone(),
                needs_ec_step,
            )
        };

        if safety_trip_edge && self.fan.is_supported() {
            warn!("Thermal safety ceiling reached — forcing 100% fan or BIOS Auto");
            if self.fan.set_full_speed(true).await.is_err() {
                let _ = self.fan.restore_bios_auto().await;
            }
        } else if should_release && self.fan.is_supported() {
            info!("Temperatures cooled below safety margin; releasing full-speed override");
            if mode == FanMode::BiosAuto {
                let _ = self.fan.restore_bios_auto().await;
            } else if self.fan.tier() == FanTier::PawnIoEc {
                let _ = self.fan.set_manual_duty_pct(cpu_duty).await;
            } else {
                let _ = self.fan.set_full_speed(false).await;
            }
        } else if apply_ec_step {
            let _ = self.fan.set_manual_duty_pct(cpu_duty).await;
        }

        status_snapshot
    }

    pub fn spawn_loop<F>(self: &Arc<Self>, rt: &tokio::runtime::Handle, on_status: F)
    where
        F: Fn(FanEngineStatus) + Send + Sync + 'static,
    {
        let engine = Arc::clone(self);
        let start = Instant::now();

        rt.spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(LOOP_INTERVAL_MS));
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            while !engine.stop_flag.load(Ordering::Relaxed) {
                ticker.tick().await;
                let Ok(snap) = engine.telemetry.sample().await else {
                    continue;
                };
                let status_snapshot = engine
                    .process_sample(&snap, start.elapsed().as_millis() as u64)
                    .await;
                on_status(status_snapshot);
            }
        });
    }
}

fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("fan_curves.json"))
}

fn legacy_config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("fan-config.json"))
}

fn load_fan_config() -> FanEngineConfig {
    let path = config_path();
    let raw = path
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .or_else(|| legacy_config_path().and_then(|p| fs::read_to_string(p).ok()));
    raw.and_then(|s| serde_json::from_str::<FanEngineConfig>(&s).ok())
        .unwrap_or_default()
}

fn save_fan_config(config: &FanEngineConfig) -> Result<(), String> {
    let Some(path) = config_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hysteresis_prevents_downward_hunting_until_deadband_cleared() {
        let mut ch = HysteresisChannel::new(500);
        let mut curve = FanCurve::default_cpu();
        curve.hysteresis_c = 4;

        let (_, d1) = ch.update(1000, Some(74.0), &curve, false);
        assert_eq!(d1, 68);
        let (_, d2) = ch.update(2000, Some(72.0), &curve, false);
        assert_eq!(d2, 68);
        let (_, d3) = ch.update(3000, Some(69.0), &curve, false);
        assert!(d3 < 68);
    }
}
