use std::ffi::CString;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use hw_core::{
    DiagnosticTestResult, HidControllerInfo, HwError, HwResult, KeyboardLightProvider,
    KeyboardLightTier, LightingState, RgbColor, WhiteBacklightLevel,
};
use hidapi::HidApi;
use parking_lot::Mutex;

use crate::hid_probe::{list_all_048d_interfaces, probe_lenovo_hid_controllers};
use crate::protocol::{
    build_four_zone_report, build_four_zone_static_rgb, build_lamparray_control_report,
    build_lamparray_multi_update_reports, build_lamparray_range_update_report,
    build_spectrum_brightness_report, build_spectrum_effect_report, FOUR_ZONE_REPORT_LEN,
};

/// Universal 3-tier keyboard lighting controller:
/// 1. Per-Key Spectrum HID (`VID: 0x048D`, 960B `0x07` feature report)
/// 2. 24-Zone LampArray HID (`0x0059/0x0001`)
/// 3. 4-Zone HID (`VID: 0x048D`, `usage_page: 0xFF89`, `usage: 0x00CC`, 33B `0xCC 0x16` report)
/// 4. White backlight fallback (EnergyDrv / WMI).
pub struct UniversalKeyboardLightController {
    hid_controller: Mutex<Option<HidControllerInfo>>,
    white_fallback: Option<Arc<dyn KeyboardLightProvider>>,
    cached_state: Mutex<LightingState>,
    last_four_zone_frame: Mutex<Option<[u8; FOUR_ZONE_REPORT_LEN]>>,
}

impl UniversalKeyboardLightController {
    pub fn new(
        hid_controllers: &[HidControllerInfo],
        white_fallback: Option<Arc<dyn KeyboardLightProvider>>,
    ) -> Self {
        let selected = pick_preferred(hid_controllers);

        let (tier, badge) = if let Some(ref c) = selected {
            (
                c.detected_tier,
                format!(
                    "{} \u{2022} {:04X}:{:04X}",
                    c.detected_tier.label(),
                    c.vendor_id,
                    c.product_id
                ),
            )
        } else if let Some(ref fb) = white_fallback {
            (fb.tier(), fb.controller_badge())
        } else {
            (
                KeyboardLightTier::Unavailable,
                "No Backlight Controller".to_string(),
            )
        };

        let cached_state = LightingState {
            tier,
            controller_badge: badge,
            ..Default::default()
        };

        Self {
            hid_controller: Mutex::new(selected),
            white_fallback,
            cached_state: Mutex::new(cached_state),
            last_four_zone_frame: Mutex::new(None),
        }
    }

    pub fn active_hid(&self) -> Option<HidControllerInfo> {
        self.hid_controller.lock().clone()
    }

    /// Sends raw bytes via `api.open_path(path)` with one automatic re-enumeration retry
    /// to survive sleep/wake or stale Windows HID handles.
    fn send_feature_with_reconnect(&self, info: &HidControllerInfo, packet: &[u8]) -> HwResult<()> {
        match send_by_path(&info.path, packet) {
            Ok(()) => Ok(()),
            Err(first_err) => {
                // Re-enumerate once in case handle became stale after sleep/wake.
                let fresh = probe_lenovo_hid_controllers()?;
                if let Some(rebound) = pick_preferred(&fresh) {
                    *self.hid_controller.lock() = Some(rebound.clone());
                    send_by_path(&rebound.path, packet).map_err(|retry_err| {
                        HwError::Hid(format!(
                            "Initial write failed ({first_err}); retry on {} failed ({retry_err})",
                            rebound.path
                        ))
                    })
                } else {
                    Err(first_err)
                }
            }
        }
    }

    /// Legacy stub replaced by `LightingActorHandle` (single persistent HID owner).
    pub fn stream_software_frame(
        &self,
        _zones: [RgbColor; 4],
        _per_key: &[RgbColor],
        _brightness_pct: u8,
    ) -> HwResult<bool> {
        Ok(false)
    }

    /// Diagnostics self-test #3: enumerates every `0x048D` interface, highlights the bound
    /// collection, sends a single 33-byte Cobalt `0xCC 0x16` report, and returns raw result.
    pub async fn run_cobalt_diagnostic_test(&self) -> DiagnosticTestResult {
        let bound = self.active_hid();
        let all_interfaces = list_all_048d_interfaces().unwrap_or_default();

        let mut lines = Vec::new();
        lines.push(format!("Detected {} VID:048D / LampArray interface(s):", all_interfaces.len()));
        for iface in &all_interfaces {
            let marker = if bound.as_ref().is_some_and(|b| b.path == iface.path) {
                "[BOUND]"
            } else {
                "       "
            };
            lines.push(format!(
                "{marker} PID:{:04X} UP:{:04X} U:{:04X} IF:{} Tier:{:?} Path:{}",
                iface.product_id,
                iface.usage_page,
                iface.usage,
                iface.interface_number,
                iface.detected_tier,
                iface.path
            ));
        }

        let Some(target) = bound else {
            return DiagnosticTestResult {
                test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
                ok: false,
                summary: "No bound VID:048D UP:FF89 U:00CC / Spectrum HID interface found".to_string(),
                lines,
                timestamp: Utc::now(),
            };
        };

        let cobalt = RgbColor::new(0x3B, 0x82, 0xF6);
        let pkt = build_four_zone_static_rgb([cobalt; 4], 100);
        lines.push(format!(
            "Sending {}B feature report: {:02X?}",
            pkt.len(),
            &pkt[..20]
        ));

        let send_res = send_by_path(&target.path, &pkt);
        match send_res {
            Ok(()) => {
                *self.last_four_zone_frame.lock() = Some(pkt);
                lines.push("HidD_SetFeature (send_feature_report): Ok".to_string());
                DiagnosticTestResult {
                    test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
                    ok: true,
                    summary: format!(
                        "Ok — sent 33B Cobalt frame to PID:{:04X} UP:{:04X} U:{:04X}",
                        target.product_id, target.usage_page, target.usage
                    ),
                    lines,
                    timestamp: Utc::now(),
                }
            }
            Err(e) => {
                lines.push(format!("ERROR: {e}"));
                DiagnosticTestResult {
                    test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
                    ok: false,
                    summary: format!("HID write failed: {e}"),
                    lines,
                    timestamp: Utc::now(),
                }
            }
        }
    }
}

fn pick_preferred(controllers: &[HidControllerInfo]) -> Option<HidControllerInfo> {
    controllers
        .iter()
        .find(|c| c.detected_tier == KeyboardLightTier::PerKeySpectrum)
        .or_else(|| {
            controllers
                .iter()
                .find(|c| c.detected_tier == KeyboardLightTier::FourZoneRgb)
        })
        .or_else(|| {
            controllers
                .iter()
                .find(|c| c.detected_tier == KeyboardLightTier::LampArray24)
        })
        .cloned()
}

fn send_by_path(path: &str, packet: &[u8]) -> HwResult<()> {
    let api = HidApi::new().map_err(|e| HwError::Hid(format!("hidapi init failed: {e}")))?;
    let c_path =
        CString::new(path.as_bytes()).map_err(|e| HwError::Hid(format!("invalid HID path: {e}")))?;
    let device = api
        .open_path(&c_path)
        .map_err(|e| HwError::Hid(format!("open_path failed: {e}")))?;
    device
        .send_feature_report(packet)
        .map_err(|e| HwError::Hid(format!("send_feature_report failed: {e}")))?;
    Ok(())
}

#[async_trait]
impl KeyboardLightProvider for UniversalKeyboardLightController {
    fn tier(&self) -> KeyboardLightTier {
        self.cached_state.lock().tier
    }

    fn controller_badge(&self) -> String {
        self.cached_state.lock().controller_badge.clone()
    }

    fn is_supported(&self) -> bool {
        self.active_hid().is_some()
            || self
                .white_fallback
                .as_ref()
                .is_some_and(|fb| fb.is_supported())
    }

    async fn get_state(&self) -> HwResult<LightingState> {
        if self.active_hid().is_none() {
            if let Some(ref fb) = self.white_fallback {
                let mut state = fb.get_state().await?;
                state.sync_with_thermal_mode = self.cached_state.lock().sync_with_thermal_mode;
                *self.cached_state.lock() = state.clone();
                return Ok(state);
            }
        }
        Ok(self.cached_state.lock().clone())
    }

    async fn apply_state(&self, state: &LightingState) -> HwResult<()> {
        let Some(info) = self.active_hid() else {
            if let Some(ref fb) = self.white_fallback {
                fb.apply_state(state).await?;
                *self.cached_state.lock() = state.clone();
                return Ok(());
            }
            return Err(HwError::Unsupported {
                feature: "keyboard lighting",
            });
        };

        let desired = state.clone();
        let pkt_result = match info.detected_tier {
            KeyboardLightTier::FourZoneRgb => {
                let pkt = build_four_zone_report(&desired);
                self.send_feature_with_reconnect(&info, &pkt)?;
                *self.last_four_zone_frame.lock() = Some(pkt);
                Ok(())
            }
            KeyboardLightTier::PerKeySpectrum => {
                let br = build_spectrum_brightness_report(desired.brightness);
                self.send_feature_with_reconnect(&info, &br)?;
                let ef = build_spectrum_effect_report(
                    desired.effect,
                    desired.speed,
                    desired.zones[0],
                );
                self.send_feature_with_reconnect(&info, &ef)
            }
            KeyboardLightTier::LampArray24 => {
                if desired.effect == hw_core::LightingEffect::Off || desired.brightness == 0 {
                    let off = build_lamparray_range_update_report(0, 23, RgbColor::BLACK, 0x00);
                    self.send_feature_with_reconnect(&info, &off)
                } else {
                    let ctrl = build_lamparray_control_report(false);
                    let _ = self.send_feature_with_reconnect(&info, &ctrl);
                    let mut cols = Vec::with_capacity(24);
                    for i in 0..24 {
                        cols.push(desired.zones[(i * 4 / 24).min(3)].scaled(desired.brightness));
                    }
                    for pkt in build_lamparray_multi_update_reports(&cols) {
                        self.send_feature_with_reconnect(&info, &pkt)?;
                    }
                    Ok(())
                }
            }
            _ => Err(HwError::Unsupported {
                feature: "HID RGB lighting",
            }),
        };

        pkt_result?;

        let mut cached = self.cached_state.lock();
        let badge = cached.controller_badge.clone();
        let tier = cached.tier;
        *cached = state.clone();
        cached.tier = tier;
        cached.controller_badge = badge;
        Ok(())
    }

    async fn set_white_level(&self, level: WhiteBacklightLevel) -> HwResult<()> {
        if let Some(ref fb) = self.white_fallback {
            fb.set_white_level(level).await?;
            let mut cached = self.cached_state.lock();
            cached.white_level = level;
            cached.brightness = (level as u8) * 50;
            return Ok(());
        }

        let mut next = self.cached_state.lock().clone();
        next.white_level = level;
        next.brightness = match level {
            WhiteBacklightLevel::Off => 0,
            WhiteBacklightLevel::Low => 40,
            WhiteBacklightLevel::High => 100,
            WhiteBacklightLevel::Auto => 65,
        };
        self.apply_state(&next).await
    }
}
