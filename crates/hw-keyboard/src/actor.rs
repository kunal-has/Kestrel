//! Single-Actor Persistent HID Transport (`kestrel-lighting-actor`).
//! - Permanently owns the `hidapi::HidApi` + `HidDevice` handle on ONE OS thread.
//! - Communicates exclusively via non-blocking `mpsc` + `watch` channels.
//! - Constant Static Mode Lock (`buf[2]=0x01, buf[4]=0x02`) eliminates ITE 8295 black-blinks;
//!   true blackout (`buf[2]=0x00, buf[4]=0x00`) is sent ONLY after fade-out reaches `0.0`.
//! - 60 Hz internal step (`dt <= 0.05s`) + adaptive USB commit pacing (`AutoPace` / 15–30 Hz)
//!   + rolling `commit_ms` latency + deduplication + `180ms` EC settle delay.
//! - Hardware Native Zero-CPU sleep mode when no cross-fade or event overlay is active.

use std::ffi::CString;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use hw_core::{
    DiagnosticTestResult, EngineSettings, HidControllerInfo, HidPaceMode, KeyboardLightTier,
    LightingEffect, LightingLiveFrame, LightingProfile, LightingState, RgbColor,
    SystemEventOverlayKind,
};
use hidapi::{HidApi, HidDevice};
use tokio::sync::{broadcast, oneshot, watch};

use crate::compositor::{CompositorStepOutput, LightingCompositor, TelemetryInputs};
use crate::hid_probe::{list_all_048d_interfaces, probe_lenovo_hid_controllers};
use crate::key_matrix::{SPECTRUM_KEY_SLOTS, WIREFRAME_KEY_COUNT};
use crate::protocol::{
    build_four_zone_report, build_four_zone_static_rgb, build_lamparray_control_report,
    build_lamparray_multi_update_reports, build_lamparray_range_update_report,
    build_spectrum_brightness_report, build_spectrum_custom_frame, build_spectrum_effect_report,
    FOUR_ZONE_REPORT_LEN, SPECTRUM_REPORT_LEN,
};

pub enum ActorMsg {
    SetProfile(LightingProfile),
    /// Applies a new slot triggered by physical `Fn + Space`, clearing HID caches immediately
    /// AND scheduling a follow-up hardware re-assert after `ec_settle_ms` so the EC's built-in
    /// `Fn + Space` handler can never overwrite Kestrel's selected slot.
    SetProfileFromFnSpace(LightingProfile),
    SetSettings(EngineSettings),
    UpdateTelemetry(TelemetryInputs),
    TriggerOverlay {
        kind: SystemEventOverlayKind,
        accent: Option<RgbColor>,
        level_01: f32,
        ignore_toggle: bool,
    },
    /// Waits `ec_settle_ms` (`180ms`) for the EC to settle before re-asserting & pulsing.
    EcSettleAndPulse {
        kind: SystemEventOverlayKind,
        accent: Option<RgbColor>,
    },
    RunCobaltDiagnostic(oneshot::Sender<DiagnosticTestResult>),
    Wake,
    Shutdown,
}

/// Non-blocking cloneable handle shared across UI, tray, and power hooks.
#[derive(Clone)]
pub struct LightingActorHandle {
    tx: Sender<ActorMsg>,
    frame_rx: watch::Receiver<LightingLiveFrame>,
    hw_fn_space_tx: broadcast::Sender<String>,
    bound_info: Option<HidControllerInfo>,
}

impl LightingActorHandle {
    pub fn spawn(
        initial_profile: LightingProfile,
        settings: EngineSettings,
        bound_info: Option<HidControllerInfo>,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<ActorMsg>();
        let (hw_fn_space_tx, _) = broadcast::channel::<String>(16);
        let initial_frame = LightingLiveFrame {
            zones: initial_profile.zones,
            strip_24: vec![initial_profile.zones[0]; 24],
            key_colors: vec![initial_profile.zones[0]; WIREFRAME_KEY_COUNT],
            commit_ms: 0.0,
            effective_hz: settings.pace_mode.target_hz(),
            active_overlay: None,
            idle_dimmed: false,
            audio_bands: [0.0; 4],
            audio_beat: 0.0,
            audio_device_name: String::new(),
            audio_devices: Vec::new(),
            screen_sync_sample: None,
        };
        let (frame_tx, frame_rx) = watch::channel(initial_frame);
        let thread_bound = bound_info.clone();
        let thread_fn_tx = hw_fn_space_tx.clone();
        let wake_tx = tx.clone();

        let _ = std::thread::Builder::new()
            .name("kestrel-lighting-actor".to_string())
            .spawn(move || {
                run_actor_loop(
                    rx,
                    wake_tx,
                    frame_tx,
                    thread_fn_tx,
                    initial_profile,
                    settings,
                    thread_bound,
                )
            });

        Self {
            tx,
            frame_rx,
            hw_fn_space_tx,
            bound_info,
        }
    }

    /// Subscribes to hardware-level `Fn + Space` detections emitted directly by the ITE `0x048D`
    /// HID controller (either via vendor lighting input reports or `0xCC` state divergence).
    pub fn subscribe_hw_fn_space(&self) -> broadcast::Receiver<String> {
        self.hw_fn_space_tx.subscribe()
    }

    pub fn bound_info(&self) -> Option<&HidControllerInfo> {
        self.bound_info.as_ref()
    }

    pub fn tier(&self) -> KeyboardLightTier {
        self.bound_info
            .as_ref()
            .map(|c| c.detected_tier)
            .unwrap_or(KeyboardLightTier::Unavailable)
    }

    pub fn controller_badge(&self) -> String {
        if let Some(ref c) = self.bound_info {
            format!(
                "{} \u{2022} {:04X}:{:04X}",
                c.detected_tier.label(),
                c.vendor_id,
                c.product_id
            )
        } else {
            "No Backlight Controller".to_string()
        }
    }

    pub fn set_profile(&self, profile: LightingProfile) {
        let _ = self.tx.send(ActorMsg::SetProfile(profile));
    }

    pub fn set_profile_from_fn_space(&self, profile: LightingProfile) {
        let _ = self.tx.send(ActorMsg::SetProfileFromFnSpace(profile));
    }

    pub fn set_settings(&self, settings: EngineSettings) {
        let _ = self.tx.send(ActorMsg::SetSettings(settings));
    }

    pub fn update_telemetry(&self, telemetry: TelemetryInputs) {
        let _ = self.tx.send(ActorMsg::UpdateTelemetry(telemetry));
    }

    pub fn trigger_overlay(
        &self,
        kind: SystemEventOverlayKind,
        accent: Option<RgbColor>,
        level_01: f32,
        ignore_toggle: bool,
    ) {
        let _ = self.tx.send(ActorMsg::TriggerOverlay {
            kind,
            accent,
            level_01,
            ignore_toggle,
        });
    }

    pub fn ec_settle_and_pulse(&self, kind: SystemEventOverlayKind, accent: Option<RgbColor>) {
        let _ = self.tx.send(ActorMsg::EcSettleAndPulse { kind, accent });
    }

    pub fn latest_frame(&self) -> LightingLiveFrame {
        self.frame_rx.borrow().clone()
    }

    pub fn subscribe_frames(&self) -> watch::Receiver<LightingLiveFrame> {
        self.frame_rx.clone()
    }

    pub async fn run_cobalt_diagnostic(&self) -> DiagnosticTestResult {
        let (reply_tx, reply_rx) = oneshot::channel();
        if self.tx.send(ActorMsg::RunCobaltDiagnostic(reply_tx)).is_err() {
            return DiagnosticTestResult {
                test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
                ok: false,
                summary: "Lighting actor channel closed".to_string(),
                lines: Vec::new(),
                timestamp: Utc::now(),
            };
        }
        reply_rx.await.unwrap_or_else(|_| DiagnosticTestResult {
            test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
            ok: false,
            summary: "Lighting actor dropped diagnostic response".to_string(),
            lines: Vec::new(),
            timestamp: Utc::now(),
        })
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(ActorMsg::Shutdown);
    }
}

struct PersistentHid {
    api: Option<HidApi>,
    device: Option<HidDevice>,
    info: Option<HidControllerInfo>,
    last_four_zone: Option<[u8; FOUR_ZONE_REPORT_LEN]>,
    last_spectrum: Option<Vec<u8>>,
    last_lamp_24: Option<Vec<RgbColor>>,
    spectrum_br_initialized: bool,
    lamparray_host_mode: bool,
    rolling_commit_ms: f32,
    /// `None` = untested, `Some(true)` = firmware supports `GetFeatureReport(0xCC)`, `Some(false)` = unsupported.
    four_zone_readback_supported: Option<bool>,
    /// Last confirmed hardware state slice `buf[2..17]` after Kestrel's own write.
    four_zone_hw_baseline: Option<[u8; 15]>,
    /// Ignore readback divergence until this instant (lets Kestrel's own writes & EC settle complete).
    hw_watch_ignore_until: Instant,
    /// Timestamp of the last actual USB commit to the 4-Zone controller.
    last_four_zone_write_at: Instant,
}

impl PersistentHid {
    fn new(initial: Option<HidControllerInfo>) -> Self {
        let api = HidApi::new().ok();
        let now = Instant::now();
        let mut s = Self {
            api,
            device: None,
            info: initial,
            last_four_zone: None,
            last_spectrum: None,
            last_lamp_24: None,
            spectrum_br_initialized: false,
            lamparray_host_mode: false,
            rolling_commit_ms: 2.5,
            four_zone_readback_supported: None,
            four_zone_hw_baseline: None,
            hw_watch_ignore_until: now + Duration::from_millis(900),
            last_four_zone_write_at: now,
        };
        let _ = s.ensure_open();
        s
    }

    fn reset_caches(&mut self) {
        self.last_four_zone = None;
        self.last_spectrum = None;
        self.last_lamp_24 = None;
        self.spectrum_br_initialized = false;
        self.lamparray_host_mode = false;
        self.four_zone_hw_baseline = None;
        self.hw_watch_ignore_until = Instant::now() + Duration::from_millis(750);
    }

    /// Checks whether the Lenovo ITE `0x048D` RGB controller reported a physical `Fn + Space`
    /// profile switch (via either a non-blocking lighting HID input report or a `GetFeatureReport(0xCC)`
    /// hardware state divergence away from what Kestrel last wrote).
    fn poll_hw_fn_space(&mut self) -> Option<String> {
        let dev = self.device.as_ref()?;

        // 1. Non-blocking vendor lighting HID input report check (0ms timeout, <0.05ms cost).
        let mut in_buf = [0u8; 64];
        if let Ok(n) = dev.read_timeout(&mut in_buf, 0) {
            if n > 0 && in_buf[..n].iter().any(|&b| b != 0) {
                self.four_zone_hw_baseline = None;
                self.hw_watch_ignore_until = Instant::now() + Duration::from_millis(750);
                return Some(format!(
                    "HID lighting input report ({n}B: {:02X?})",
                    &in_buf[..n.min(8)]
                ));
            }
        }

        // 2. 4-Zone ITE `0x048D` `GetFeatureReport(0xCC)` hardware state divergence check.
        if self.tier() != KeyboardLightTier::FourZoneRgb {
            return None;
        }
        if self.four_zone_readback_supported == Some(false) {
            return None;
        }
        if Instant::now() < self.hw_watch_ignore_until {
            return None;
        }

        let mut feat = [0u8; FOUR_ZONE_REPORT_LEN];
        feat[0] = 0xCC;
        match dev.get_feature_report(&mut feat) {
            Ok(n) if n >= 17 && feat[0] == 0xCC => {
                let mut cur = [0u8; 15];
                cur.copy_from_slice(&feat[2..17]);
                self.four_zone_readback_supported = Some(true);

                // First read after Kestrel settled establishes the exact hardware baseline.
                let Some(base) = self.four_zone_hw_baseline else {
                    self.four_zone_hw_baseline = Some(cur);
                    return None;
                };

                // If Kestrel is actively streaming frames (<500ms since last USB commit),
                // RGB bytes change every frame so only compare mode (`cur[0]`) and brightness (`cur[2]`).
                // When visually settled (Static / Off / HardwareNative), compare all 15 state bytes!
                let streaming = self.last_four_zone_write_at.elapsed() < Duration::from_millis(500);
                let diverged = if streaming {
                    cur[0] != base[0] || cur[2] != base[2]
                } else {
                    cur != base
                };

                if diverged {
                    self.four_zone_hw_baseline = None;
                    self.hw_watch_ignore_until = Instant::now() + Duration::from_millis(850);
                    return Some(format!(
                        "ITE 0xCC HW profile change (mode {:02X}->{:02X}, br {:02X}->{:02X})",
                        base[0], cur[0], base[2], cur[2]
                    ));
                }
            }
            Ok(_) => {
                self.four_zone_readback_supported = Some(false);
            }
            Err(_) => {
                if self.four_zone_readback_supported.is_none() {
                    self.four_zone_readback_supported = Some(false);
                }
            }
        }
        None
    }

    fn tier(&self) -> KeyboardLightTier {
        self.info
            .as_ref()
            .map(|i| i.detected_tier)
            .unwrap_or(KeyboardLightTier::Unavailable)
    }

    fn ensure_open(&mut self) -> Result<(), String> {
        if self.device.is_some() {
            return Ok(());
        }
        let Some(ref info) = self.info else {
            return Err("No compatible HID lighting controller bound".to_string());
        };
        if self.api.is_none() {
            self.api = HidApi::new().ok();
        }
        let Some(ref api) = self.api else {
            return Err("hidapi init failed".to_string());
        };
        let c_path = CString::new(info.path.as_bytes()).map_err(|e| e.to_string())?;
        let dev = api
            .open_path(&c_path)
            .map_err(|e| format!("open_path failed: {e}"))?;
        self.device = Some(dev);
        Ok(())
    }

    fn reopen_after_error(&mut self) -> Result<(), String> {
        self.device = None;
        self.reset_caches();
        if let Ok(fresh) = probe_lenovo_hid_controllers() {
            self.info = fresh
                .iter()
                .find(|c| c.detected_tier == KeyboardLightTier::PerKeySpectrum)
                .or_else(|| {
                    fresh
                        .iter()
                        .find(|c| c.detected_tier == KeyboardLightTier::FourZoneRgb)
                })
                .or_else(|| {
                    fresh
                        .iter()
                        .find(|c| c.detected_tier == KeyboardLightTier::LampArray24)
                })
                .cloned();
        }
        self.api = HidApi::new().ok();
        self.ensure_open()
    }

    fn commit_bytes(&mut self, pkt: &[u8]) -> Result<(), String> {
        self.ensure_open()?;
        let t0 = Instant::now();
        let res = match self.device.as_ref() {
            Some(dev) => dev
                .send_feature_report(pkt)
                .map_err(|e| format!("send_feature_report failed: {e}")),
            None => Err("HID device not open".to_string()),
        };

        if res.is_err() {
            // Re-enumerate strictly on genuine OS I/O error and retry once.
            self.reopen_after_error()?;
            let dev = self
                .device
                .as_ref()
                .ok_or_else(|| "HID device unavailable after reconnect".to_string())?;
            dev.send_feature_report(pkt)
                .map_err(|e| format!("send_feature_report retry failed: {e}"))?;
        }
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        self.rolling_commit_ms = self.rolling_commit_ms * 0.8 + ms * 0.2;
        Ok(())
    }

    /// Sends an arbitrary deduplicated 33-byte 4-Zone HID packet.
    fn write_four_zone_packet(&mut self, pkt: [u8; FOUR_ZONE_REPORT_LEN]) {
        if self.tier() != KeyboardLightTier::FourZoneRgb {
            return;
        }
        if self.last_four_zone.as_ref() == Some(&pkt) {
            return;
        }
        let mode_or_br_changed = self
            .last_four_zone
            .as_ref()
            .is_none_or(|prev| prev[2] != pkt[2] || prev[4] != pkt[4]);
        let was_idle = self.last_four_zone_write_at.elapsed() >= Duration::from_millis(200);
        if self.commit_bytes(&pkt).is_ok() {
            self.last_four_zone = Some(pkt);
            self.last_four_zone_write_at = Instant::now();
            if mode_or_br_changed || was_idle {
                self.four_zone_hw_baseline = None;
                self.hw_watch_ignore_until = Instant::now() + Duration::from_millis(550);
            }
        }
    }

    /// Streams a software compositor frame to whichever RGB HID tier is bound
    /// (`FourZoneRgb`, `PerKeySpectrum`, or `LampArray24`).
    fn write_software_frame(&mut self, out: &CompositorStepOutput) {
        match self.tier() {
            KeyboardLightTier::FourZoneRgb => {
                let pkt = build_four_zone_static_rgb(out.zones, 100);
                self.write_four_zone_packet(pkt);
            }
            KeyboardLightTier::PerKeySpectrum => {
                if !self.spectrum_br_initialized {
                    let br = build_spectrum_brightness_report(100);
                    if self.commit_bytes(&br).is_ok() {
                        self.spectrum_br_initialized = true;
                    }
                }
                let pkt = build_spectrum_custom_frame(&out.spectrum_leds, 100);
                if self.last_spectrum.as_deref() == Some(&pkt[..]) {
                    return;
                }
                if self.commit_bytes(&pkt).is_ok() {
                    self.last_spectrum = Some(pkt.to_vec());
                }
            }
            KeyboardLightTier::LampArray24 => {
                if !self.lamparray_host_mode {
                    let ctrl = build_lamparray_control_report(false);
                    if self.commit_bytes(&ctrl).is_ok() {
                        self.lamparray_host_mode = true;
                    }
                }
                if self.last_lamp_24.as_ref() == Some(&out.strip_24_led) {
                    return;
                }
                let pkts = build_lamparray_multi_update_reports(&out.strip_24_led);
                let mut ok = true;
                for pkt in &pkts {
                    if self.commit_bytes(pkt).is_err() {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    self.last_lamp_24 = Some(out.strip_24_led.clone());
                }
            }
            _ => {}
        }
    }

    /// Sends one hardware-native firmware packet so the software compositor can sleep at 0% CPU.
    fn write_native_mode(&mut self, state: &LightingState) {
        match self.tier() {
            KeyboardLightTier::FourZoneRgb => {
                let pkt = build_four_zone_report(state);
                self.write_four_zone_packet(pkt);
            }
            KeyboardLightTier::PerKeySpectrum => {
                let br = build_spectrum_brightness_report(state.brightness);
                let _ = self.commit_bytes(&br);
                let ef = build_spectrum_effect_report(state.effect, state.speed, state.zones[0]);
                let _ = self.commit_bytes(&ef);
                self.last_spectrum = None;
                self.spectrum_br_initialized = false;
            }
            KeyboardLightTier::LampArray24 => {
                let ctrl = build_lamparray_control_report(true);
                let _ = self.commit_bytes(&ctrl);
                self.lamparray_host_mode = false;
                self.last_lamp_24 = None;
            }
            _ => {}
        }
    }

    /// Sends true hardware blackout ONLY after smooth fade-out hits 0.
    fn write_blackout(&mut self) {
        match self.tier() {
            KeyboardLightTier::FourZoneRgb => {
                let off = LightingState {
                    effect: LightingEffect::Off,
                    brightness: 0,
                    ..Default::default()
                };
                let pkt = build_four_zone_report(&off);
                self.write_four_zone_packet(pkt);
            }
            KeyboardLightTier::PerKeySpectrum => {
                let br = build_spectrum_brightness_report(0);
                let _ = self.commit_bytes(&br);
                let ef = build_spectrum_effect_report(LightingEffect::Off, 1, RgbColor::BLACK);
                let _ = self.commit_bytes(&ef);
                self.last_spectrum = None;
                self.spectrum_br_initialized = false;
            }
            KeyboardLightTier::LampArray24 => {
                let off = build_lamparray_range_update_report(0, 23, RgbColor::BLACK, 0x00);
                let _ = self.commit_bytes(&off);
                self.last_lamp_24 = None;
            }
            _ => {}
        }
    }
}

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

/// Acquires Windows 1 ms timer resolution strictly while lighting animations are running,
/// releasing it immediately on idle/static/blackout so battery life stays untouched.
struct HiResTimer {
    active: bool,
}

impl HiResTimer {
    fn new() -> Self {
        Self { active: false }
    }

    fn set_active(&mut self, want: bool) {
        if self.active == want {
            return;
        }
        #[cfg(windows)]
        unsafe {
            if want {
                timeBeginPeriod(1);
            } else {
                timeEndPeriod(1);
            }
        }
        self.active = want;
    }
}

impl Drop for HiResTimer {
    fn drop(&mut self) {
        self.set_active(false);
    }
}

fn run_actor_loop(
    rx: Receiver<ActorMsg>,
    wake_tx: Sender<ActorMsg>,
    frame_tx: watch::Sender<LightingLiveFrame>,
    hw_fn_space_tx: broadcast::Sender<String>,
    initial_profile: LightingProfile,
    mut settings: EngineSettings,
    initial_info: Option<HidControllerInfo>,
) {
    let mut hid = PersistentHid::new(initial_info);
    let mut hi_res_timer = HiResTimer::new();
    let mut compositor = LightingCompositor::new(initial_profile, settings.clone());
    compositor.input.set_wake_callback(Arc::new(move || {
        let _ = wake_tx.send(ActorMsg::Wake);
    }));
    let mut telemetry = TelemetryInputs::default();

    let mut last_tick = Instant::now();
    let mut next_frame_at = Instant::now();
    let mut last_commit = Instant::now() - Duration::from_secs(1);
    let mut last_hw_poll = Instant::now();
    let mut last_frame_pub = Instant::now() - Duration::from_secs(1);
    let mut last_dev_list_refresh = Instant::now() - Duration::from_secs(5);
    let mut cached_audio_devices = compositor.audio_devices();
    let mut last_pub_zones: Option<[RgbColor; 4]> = None;
    let mut last_pub_strip: Vec<RgbColor> = Vec::new();
    let mut last_pub_audio_bands: [f32; 4] = [0.0; 4];
    let mut last_pub_overlay: Option<String> = None;
    let mut last_pub_idle = false;
    let mut last_pub_dev_name = String::new();
    let mut blackout_sent = false;
    let mut screen_black_since: Option<Instant> = None;
    let mut native_sent = false;
    let mut static_settled_committed = false;
    let mut pending_settle: Option<(Instant, SystemEventOverlayKind, Option<RgbColor>)> = None;
    let mut pending_reasserts: Vec<Instant> = Vec::new();

    const STEP_60HZ: Duration = Duration::from_micros(16_667);

    loop {
        let can_hw_watch = hid.tier() == KeyboardLightTier::FourZoneRgb
            && hid.four_zone_readback_supported != Some(false);
        let idle_dim_pending = compositor.needs_idle_dim_transition();
        let is_idle_sleep = pending_settle.is_none()
            && pending_reasserts.is_empty()
            && !idle_dim_pending
            && ((compositor.is_settled_blackout() && blackout_sent)
                || (compositor.is_native_settled() && native_sent)
                || (compositor.is_visually_settled(&telemetry) && static_settled_committed));

        hi_res_timer.set_active(!is_idle_sleep);

        let timeout = if is_idle_sleep {
            if compositor.is_settled_blackout() && !can_hw_watch && !settings.events.idle_dim_enabled {
                Duration::from_secs(30)
            } else if !can_hw_watch && settings.events.idle_dim_enabled {
                Duration::from_secs(1)
            } else {
                Duration::from_millis(140)
            }
        } else {
            next_frame_at.saturating_duration_since(Instant::now())
        };

        let first_msg = rx.recv_timeout(timeout);
        if matches!(first_msg, Ok(ActorMsg::Shutdown) | Err(RecvTimeoutError::Disconnected)) {
            return;
        }

        let mut msgs = Vec::new();
        if let Ok(m) = first_msg {
            msgs.push(m);
        }
        while let Ok(m) = rx.try_recv() {
            msgs.push(m);
        }

        let mut had_control_msg = false;
        for msg in msgs {
            match msg {
                ActorMsg::SetProfile(p) => {
                    blackout_sent = false;
                    native_sent = false;
                    static_settled_committed = false;
                    had_control_msg = true;
                    hid.four_zone_hw_baseline = None;
                    hid.hw_watch_ignore_until = Instant::now() + Duration::from_millis(750);
                    compositor.set_profile(p);
                }
                ActorMsg::SetProfileFromFnSpace(p) => {
                    hid.reset_caches();
                    blackout_sent = false;
                    native_sent = false;
                    static_settled_committed = false;
                    had_control_msg = true;
                    compositor.set_profile(p);
                    // Multi-pulse EC-override re-assertions at 100ms, 260ms, and 520ms so
                    // Lenovo's built-in EC/ITE `Fn + Space` profile is always overridden cleanly.
                    let now = Instant::now();
                    let base = settings.ec_settle_ms.clamp(100, 350) as u64;
                    pending_reasserts.clear();
                    pending_reasserts.push(now + Duration::from_millis(100));
                    pending_reasserts.push(now + Duration::from_millis(base.max(240)));
                    pending_reasserts.push(now + Duration::from_millis(520));
                    hid.hw_watch_ignore_until = now + Duration::from_millis(900);
                }
                ActorMsg::SetSettings(s) => {
                    settings = s.clone();
                    native_sent = false;
                    static_settled_committed = false;
                    had_control_msg = true;
                    compositor.set_settings(s);
                }
                ActorMsg::UpdateTelemetry(t) => {
                    telemetry = t;
                    static_settled_committed = false;
                }
                ActorMsg::TriggerOverlay {
                    kind,
                    accent,
                    level_01,
                    ignore_toggle,
                } => {
                    blackout_sent = false;
                    native_sent = false;
                    static_settled_committed = false;
                    had_control_msg = true;
                    compositor.trigger_overlay(kind, accent, level_01, ignore_toggle);
                }
                ActorMsg::EcSettleAndPulse { kind, accent } => {
                    had_control_msg = true;
                    let wait = Duration::from_millis(settings.ec_settle_ms.clamp(50, 500) as u64);
                    pending_settle = Some((Instant::now() + wait, kind, accent));
                }
                ActorMsg::Wake => {
                    static_settled_committed = false;
                    had_control_msg = true;
                }
                ActorMsg::RunCobaltDiagnostic(reply) => {
                    let all_ifaces = list_all_048d_interfaces().unwrap_or_default();
                    let mut lines = vec![format!(
                        "Detected {} VID:048D / LampArray interface(s):",
                        all_ifaces.len()
                    )];
                    let bound_path = hid.info.as_ref().map(|i| i.path.clone());
                    for iface in &all_ifaces {
                        let mark = if bound_path.as_deref() == Some(iface.path.as_str()) {
                            "[BOUND]"
                        } else {
                            "       "
                        };
                        lines.push(format!(
                            "{mark} PID:{:04X} UP:{:04X} U:{:04X} IF:{} Tier:{:?} Path:{}",
                            iface.product_id,
                            iface.usage_page,
                            iface.usage,
                            iface.interface_number,
                            iface.detected_tier,
                            iface.path
                        ));
                    }
                    let cobalt = RgbColor::new(0x3B, 0x82, 0xF6);
                    let (label_desc, res) = match hid.tier() {
                        KeyboardLightTier::PerKeySpectrum => {
                            let br = build_spectrum_brightness_report(100);
                            let _ = hid.commit_bytes(&br);
                            let pkt = build_spectrum_custom_frame(&[cobalt; SPECTRUM_KEY_SLOTS], 100);
                            lines.push(format!(
                                "Sending {}B Spectrum Cobalt packet[0..16]: {:02X?}",
                                SPECTRUM_REPORT_LEN,
                                &pkt[..16]
                            ));
                            let r = hid.commit_bytes(&pkt);
                            if r.is_ok() {
                                hid.last_spectrum = Some(pkt.to_vec());
                                hid.spectrum_br_initialized = true;
                            }
                            ("960B Spectrum Cobalt", r)
                        }
                        KeyboardLightTier::LampArray24 => {
                            let ctrl = build_lamparray_control_report(false);
                            let _ = hid.commit_bytes(&ctrl);
                            let pkt = build_lamparray_range_update_report(0, 23, cobalt, 0xFF);
                            lines.push(format!("Sending 10B LampArray Cobalt range packet: {pkt:02X?}"));
                            let r = hid.commit_bytes(&pkt);
                            if r.is_ok() {
                                hid.lamparray_host_mode = true;
                                hid.last_lamp_24 = Some(vec![cobalt; 24]);
                            }
                            ("10B LampArray Cobalt", r)
                        }
                        _ => {
                            let pkt = build_four_zone_static_rgb([cobalt; 4], 100);
                            lines.push(format!(
                                "Sending {}B Cobalt packet[0..20]: {:02X?}",
                                pkt.len(),
                                &pkt[..20]
                            ));
                            let r = hid.commit_bytes(&pkt);
                            if r.is_ok() {
                                hid.last_four_zone = Some(pkt);
                            }
                            ("33B Cobalt", r)
                        }
                    };
                    let diag = match res {
                        Ok(()) => {
                            lines.push(format!(
                                "Ok (rolling USB commit latency: {:.2}ms)",
                                hid.rolling_commit_ms
                            ));
                            DiagnosticTestResult {
                                test_name: "Keyboard HID Pulse (Cobalt)".to_string(),
                                ok: true,
                                summary: format!(
                                    "Ok — {label_desc} sent ({:.2}ms commit)",
                                    hid.rolling_commit_ms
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
                    };
                    let _ = reply.send(diag);
                }
                ActorMsg::Shutdown => return,
            }
        }

        if let Some((due, kind, accent)) = pending_settle.take() {
            if Instant::now() >= due {
                hid.reset_caches();
                blackout_sent = false;
                native_sent = false;
                static_settled_committed = false;
                compositor.trigger_overlay(kind, accent, 1.0, false);
            } else {
                pending_settle = Some((due, kind, accent));
            }
        }
        if !pending_reasserts.is_empty() {
            let now_r = Instant::now();
            let before = pending_reasserts.len();
            pending_reasserts.retain(|&due| due > now_r);
            if pending_reasserts.len() < before {
                hid.reset_caches();
                blackout_sent = false;
                native_sent = false;
                static_settled_committed = false;
            }
        }

        // Skip redundant canvas renders when visually static & already committed (~0% CPU idle).
        if !had_control_msg
            && pending_settle.is_none()
            && pending_reasserts.is_empty()
            && !compositor.needs_idle_dim_transition()
            && ((compositor.is_settled_blackout() && blackout_sent)
                || (compositor.is_native_settled() && native_sent)
                || (compositor.is_visually_settled(&telemetry) && static_settled_committed))
        {
            if last_hw_poll.elapsed() >= Duration::from_millis(140) {
                last_hw_poll = Instant::now();
                if let Some(reason) = hid.poll_hw_fn_space() {
                    let _ = hw_fn_space_tx.send(reason);
                }
            }
            next_frame_at = Instant::now() + STEP_60HZ;
            continue;
        }

        let now = Instant::now();
        // Drift-free 60.0 Hz phase-locked deadline cadence (reset cleanly if we woke from idle)
        if next_frame_at + STEP_60HZ * 2 < now {
            next_frame_at = now + STEP_60HZ;
        } else {
            next_frame_at += STEP_60HZ;
        }
        let dt = now.duration_since(last_tick).as_secs_f32().clamp(0.001, 0.05);
        last_tick = now;

        let need_spectrum = hid.tier() == KeyboardLightTier::PerKeySpectrum;
        let out = compositor.step(dt, &telemetry, need_spectrum);

        // True adaptive 60 Hz HID pacing:
        // Fast ITE controllers (<=6.5ms commit) stream at 60 Hz; slower USB bridges step down cleanly.
        // slower HID buses scale smoothly down so USB never stalls.
        let target_hz = settings.pace_mode.target_hz();
        let mut effective_hz = target_hz;
        if settings.pace_mode == HidPaceMode::AutoPace && hid.rolling_commit_ms > 6.5 {
            effective_hz = (1000.0 / (hid.rolling_commit_ms * 2.2))
                .round()
                .clamp(15.0, 60.0) as u32;
        }
        let commit_interval = Duration::from_micros(
            (1_000_000u64 / effective_hz.max(1) as u64).saturating_sub(1_200),
        );

        // 1. Hardware USB HID commit paced cleanly at `effective_hz` (up to true 60 Hz!)
        if had_control_msg || now.duration_since(last_commit) >= commit_interval {
            last_commit = now;
            if compositor.is_settled_blackout() {
                if !blackout_sent {
                    hid.write_blackout();
                    blackout_sent = true;
                }
                native_sent = false;
                static_settled_committed = true;
            } else if compositor.is_native_settled() {
                if !native_sent {
                    hid.write_native_mode(&compositor.native_state());
                    native_sent = true;
                }
                static_settled_committed = true;
            } else {
                native_sent = false;
                let frame_all_black = compositor.active_profile().effect == hw_core::EffectKind::ScreenSync
                    && !compositor.is_crossfading()
                    && !compositor.has_active_overlays()
                    && match hid.tier() {
                        KeyboardLightTier::PerKeySpectrum => {
                            !out.spectrum_leds.is_empty()
                                && out.spectrum_leds.iter().all(|c| *c == RgbColor::BLACK)
                        }
                        KeyboardLightTier::LampArray24 => {
                            !out.strip_24_led.is_empty()
                                && out.strip_24_led.iter().all(|c| *c == RgbColor::BLACK)
                        }
                        _ => out.zones == [RgbColor::BLACK; 4],
                    };
                if frame_all_black {
                    let since = *screen_black_since.get_or_insert(now);
                    if since.elapsed() >= Duration::from_millis(160) {
                        // True hardware blackout when Screen Sync holds pure black so LEDs turn completely off.
                        if !blackout_sent {
                            hid.write_blackout();
                            blackout_sent = true;
                        }
                    } else {
                        hid.write_software_frame(&out);
                    }
                } else {
                    screen_black_since = None;
                    blackout_sent = false;
                    hid.write_software_frame(&out);
                }
                static_settled_committed = compositor.is_visually_settled(&telemetry);
            }
        }

        // Poll ITE `0x048D` hardware state AFTER frame commit at 280ms intervals during 60 Hz streaming
        // so `Fn + Space` detection never hitches smooth LED motion.
        if last_hw_poll.elapsed() >= Duration::from_millis(280) {
            last_hw_poll = Instant::now();
            if let Some(reason) = hid.poll_hw_fn_space() {
                let _ = hw_fn_space_tx.send(reason);
            }
        }

        // Publish UI preview frames aligned to the same frame deadline.
        if last_dev_list_refresh.elapsed() >= Duration::from_secs(2) {
            last_dev_list_refresh = now;
            cached_audio_devices = compositor.audio_devices();
        }
        let audio = compositor.last_audio();
        let idle_dimmed = compositor.is_idle_dimmed();
        let dev_name = compositor.audio_device_name();
        let audio_changed = (0..4).any(|i| (audio.bands[i] - last_pub_audio_bands[i]).abs() > 0.008);
        let visual_changed = had_control_msg
            || last_pub_zones != Some(out.zones)
            || last_pub_strip != out.strip_24_preview
            || audio_changed
            || last_pub_overlay != out.active_overlay
            || last_pub_idle != idle_dimmed
            || last_pub_dev_name != dev_name;

        if visual_changed && (had_control_msg || now.duration_since(last_frame_pub) >= Duration::from_millis(14)) {
            last_frame_pub = now;
            last_pub_zones = Some(out.zones);
            last_pub_strip = out.strip_24_preview.clone();
            last_pub_audio_bands = audio.bands;
            last_pub_overlay = out.active_overlay.clone();
            last_pub_idle = idle_dimmed;
            last_pub_dev_name = dev_name.clone();

            let _ = frame_tx.send(LightingLiveFrame {
                zones: out.zones,
                strip_24: out.strip_24_preview,
                key_colors: out.key_colors_preview,
                commit_ms: hid.rolling_commit_ms,
                effective_hz,
                active_overlay: out.active_overlay,
                idle_dimmed,
                audio_bands: audio.bands,
                audio_beat: audio.beat,
                audio_device_name: dev_name,
                audio_devices: cached_audio_devices.clone(),
                screen_sync_sample: compositor.latest_screen_sample(),
            });
        }
    }
}
