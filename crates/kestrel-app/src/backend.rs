//! Universal hardware backend coordinator running on a dedicated Tokio runtime thread.
//! Probes EVERY subsystem independently at startup (never falls back to simulated data
//! when any real backend responds), wires GameZone / ITS / ThinkPad WMI, EnergyDrv,
//! PawnIO EC, Win32 Battery, Windows Power Overlay, and the single-actor HID lighting engine.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use hw_core::{
    BatteryLightAction, BatteryProvider, ChargeMode, DeviceCapabilities, DiagnosticTestResult,
    DisplayConfig, DisplayHardwareProvider, EngineSettings, FanController, FanCurve, FanMode,
    FanTier, GpuTuningCaps, GpuTuningProfile, GpuWorkingMode, HardwareCapabilities,
    KeyboardLightProvider, KeyboardLightTier, LightingLiveFrame, LightingProfile, LightingStore,
    ProbeLogEntry, ProbeReport, RgbColor, ScheduledTaskStatus, ServiceStatus, SmartKeyAction,
    SystemEventOverlayKind, TelemetrySnapshot, TelemetrySource, ThermalControlTier, ThermalMode,
    ThermalModeEvent, ThermalProvider, ThinkPadChargeThresholds, UtilityKeyEvent,
    WhiteBacklightLevel, WhiteEffectSettings, WindowsPowerMode,
};
use hw_ec::{load_profiles_from_dir, match_profile, probe_pawnio, PawnIoEcFanController};
use hw_energydrv::{
    probe_energydrv, EnergyDrvBacklightProvider, EnergyDrvBatteryProvider, EnergyDrvFanController,
    EnergyDrvThermalProvider,
};
use hw_fan::{FanEngine, FanEngineStatus, ReadOnlyFanController};
use hw_keyboard::{
    load_lighting_store, probe_lenovo_hid_controllers, save_lighting_store, spawn_volume_watcher,
    LightingActorHandle, TelemetryInputs, UniversalKeyboardLightController, WhiteFxHandle,
    WhiteFxLiveFrame,
};
use hw_power::{
    is_power_overlay_supported, load_power_rules, load_smart_key_action,
    probe_thinkpad_charge_thresholds, query_win32_battery, save_power_rules, save_smart_key_action,
    set_thinkpad_charge_thresholds, set_windows_power_mode, PowerRules,
    WindowsPowerOverlayProvider,
};
use hw_wmi::{
    apply_nvml_tuning, build_lenovo_fan_table_from_bounds, is_fn_space_press,
    probe_gpu_topology, probe_nvml_tuning_caps, probe_smbios, probe_wmi_capabilities,
    reset_nvml_tuning, sample_telemetry_sync, spawn_brightness_watcher, spawn_fn_q_listener,
    spawn_utility_event_listener, ComWmiSession, FnQListenerHandle, TelemetryCapabilities,
    ThinkPadBiosProvider, UtilityListenerHandle, WmiBatteryProvider, WmiDisplayProvider,
    WmiFanController, WmiItsThermalProvider, WmiTelemetrySource, WmiThermalProvider,
    WmiWhiteBacklightProvider,
};
use parking_lot::RwLock;
use tokio::sync::broadcast;

use crate::system::{
    get_windows_dynamic_lighting, install_panic_safety_hook, is_ac_power_connected,
    is_autostart_enabled, is_process_elevated, list_lenovo_scheduled_tasks,
    notify_ac_state_change, query_display_capabilities, restore_bios_auto_blocking,
    set_autostart_enabled, set_display_refresh_rate, set_scheduled_task_enabled,
    set_windows_dynamic_lighting, spawn_ctrl_c_safety_listener, spawn_power_shutdown_listener,
    ServiceManager,
};
use crate::updater::{
    check_latest_release, download_and_install, load_updater_config, save_updater_config,
    ReleaseInfo, UpdateStatus, UpdaterConfig,
};

#[derive(Debug, Clone)]
pub enum BackendCmd {
    SetThermalMode(ThermalMode),
    ApplyFanCurve(FanCurve),
    SaveFanCurveDraft(FanCurve),
    SetFanMode(FanMode),
    SetFanRampSmoothing(bool),
    SetChargeMode(ChargeMode),
    SetThinkPadThresholds(ThinkPadChargeThresholds),
    SetAlwaysOnUsb(bool),
    SetFlipToBoot(bool),
    SetFnLock(bool),
    SetFnCtrlSwap(bool),
    SetRefreshRate(u32),
    SetGpuMode(GpuWorkingMode),
    SetOverdrive(bool),
    SetGsync(bool),
    SetWinKeyLock(bool),
    SetTouchpadLock(bool),
    SetSmartKeyAction(SmartKeyAction),
    SavePowerRules(PowerRules),
    SetAutostart(bool),
    SetDynamicLighting(bool),
    SetServicePaused { name: String, pause: bool },
    SetScheduledTaskEnabled { path: String, enabled: bool },
    RefreshSystemLists,
    // Lighting
    SetWhiteBacklight(WhiteBacklightLevel),
    SetWhiteFxSettings(WhiteEffectSettings),
    SelectLightingProfile(String),
    SaveLightingProfile(LightingProfile),
    SetLightingSettings(EngineSettings),
    SetUserPresets(Vec<LightingProfile>),
    SetFavoriteColors(Vec<RgbColor>),
    CycleLightingSlot,
    StartLearnFnSpace,
    TriggerLightingOverlayTest(SystemEventOverlayKind),
    // GPU Tuning / OC
    RefreshGpuTuning,
    ApplyGpuTuning(GpuTuningProfile),
    ResetGpuTuning,
    // Diagnostics & Updates
    RefreshProbe,
    TestThermalMode,
    TestFanTable,
    TestFullSpeedPulse,
    TestKeyboardHid,
    CheckForUpdates,
    InstallUpdate(ReleaseInfo),
    SaveUpdaterConfig(UpdaterConfig),
    RestoreFansAndQuit(Option<Sender<()>>),
}

#[derive(Debug, Clone)]
pub struct ReadyPayload {
    pub report: ProbeReport,
    pub display: DisplayConfig,
    pub fan_status: FanEngineStatus,
    pub lighting_store: LightingStore,
    pub white_level: WhiteBacklightLevel,
    pub power_rules: PowerRules,
    pub smart_key_action: SmartKeyAction,
    pub autostart: bool,
    pub dynamic_lighting: bool,
    pub services: Vec<ServiceStatus>,
    pub tasks: Vec<ScheduledTaskStatus>,
    pub fn_ctrl_swap: Option<bool>,
    pub thinkpad_always_on_usb: Option<bool>,
    pub thinkpad_fn_lock: Option<bool>,
    pub thinkpad_flip_to_boot: Option<bool>,
    pub thinkpad_thresholds: Option<ThinkPadChargeThresholds>,
}

#[derive(Debug, Clone)]
pub enum BackendEvent {
    Ready(Box<ReadyPayload>),
    ThinkPadFlagsUpdated {
        always_on_usb: Option<bool>,
        fn_lock: Option<bool>,
        fn_ctrl_swap: Option<bool>,
        flip_to_boot: Option<bool>,
        thresholds: Option<ThinkPadChargeThresholds>,
    },
    Telemetry(TelemetrySnapshot),
    FanStatus(FanEngineStatus),
    ThermalModeChanged(ThermalMode),
    FnQEvent(ThermalModeEvent),
    UtilityEvent(UtilityKeyEvent),
    ToggleWindowRequested,
    LightingStoreUpdated(LightingStore),
    LightingFrame(LightingLiveFrame),
    WhiteFxFrameUpdated(WhiteFxLiveFrame),
    GpuTuningUpdated {
        caps: GpuTuningCaps,
        profile: GpuTuningProfile,
    },
    GpuTuningResult {
        message: String,
        ok: bool,
    },
    LearnFnSpaceDeadline(Option<std::time::Instant>),
    WhiteLevelUpdated(WhiteBacklightLevel),
    DisplayUpdated(DisplayConfig),
    ServicesUpdated(Vec<ServiceStatus>),
    TasksUpdated(Vec<ScheduledTaskStatus>),
    AutostartUpdated(bool),
    DynamicLightingUpdated(bool),
    DiagnosticResult(DiagnosticTestResult),
    ProbeRefreshed(Box<ProbeReport>),
    FanPayloadUpdated(Vec<u8>),
    UpdateStatusChanged(UpdateStatus),
    UpdaterConfigUpdated(UpdaterConfig),
    Error(String),
    Info(String),
}

pub struct BackendClient {
    cmd_tx: Sender<BackendCmd>,
    evt_rx: Receiver<BackendEvent>,
    ui_visible: Arc<AtomicBool>,
    pub report: ProbeReport,
    pub display: DisplayConfig,
    pub telemetry: Option<TelemetrySnapshot>,
    pub fan_status: FanEngineStatus,
    pub lighting_store: LightingStore,
    pub lighting_frame: Option<LightingLiveFrame>,
    pub white_fx_frame: WhiteFxLiveFrame,
    pub gpu_tuning_caps: GpuTuningCaps,
    pub gpu_tuning_profile: GpuTuningProfile,
    pub gpu_tuning_result: Option<(String, bool)>,
    pub gpu_core_clock_hist: VecDeque<f32>,
    pub gpu_mem_clock_hist: VecDeque<f32>,
    pub gpu_power_hist: VecDeque<f32>,
    pub learn_fn_space_until: Option<std::time::Instant>,
    pub white_level: WhiteBacklightLevel,
    pub power_rules: PowerRules,
    pub smart_key_action: SmartKeyAction,
    pub autostart: bool,
    pub dynamic_lighting: bool,
    pub services: Vec<ServiceStatus>,
    pub tasks: Vec<ScheduledTaskStatus>,
    pub fn_ctrl_swap: Option<bool>,
    pub thinkpad_always_on_usb: Option<bool>,
    pub thinkpad_fn_lock: Option<bool>,
    pub thinkpad_flip_to_boot: Option<bool>,
    pub thinkpad_thresholds: Option<ThinkPadChargeThresholds>,
    pub diag_results: Vec<DiagnosticTestResult>,
    pub event_logs: VecDeque<ProbeLogEntry>,
    pub cpu_temp_hist: VecDeque<f32>,
    pub bat_watt_hist: VecDeque<f32>,
    pub active_thermal_mode: ThermalMode,
    pub updater_config: UpdaterConfig,
    pub update_status: UpdateStatus,
    pub banner_error: Option<String>,
    pub banner_info: Option<String>,
    pub ready: bool,
}

impl BackendClient {
    pub fn start(repaint_ctx: eframe::egui::Context, initially_visible: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let ui_visible = Arc::new(AtomicBool::new(initially_visible));
        let vis_bg = Arc::clone(&ui_visible);

        let _ = std::thread::Builder::new()
            .name("kestrel-backend".to_string())
            .spawn(move || run_backend_thread(cmd_rx, evt_tx, repaint_ctx, vis_bg));

        Self {
            cmd_tx,
            evt_rx,
            ui_visible,
            report: ProbeReport::default(),
            display: DisplayConfig::default(),
            telemetry: None,
            fan_status: FanEngineStatus {
                tier: FanTier::Unavailable,
                mode: FanMode::BiosAuto,
                curve_editable: false,
                full_speed_supported: false,
                cpu_curve: FanCurve::default_cpu(),
                gpu_curve: FanCurve::default_gpu(),
                cpu_raw_temp_c: None,
                gpu_raw_temp_c: None,
                cpu_smoothed_temp_c: None,
                gpu_smoothed_temp_c: None,
                cpu_target_duty_pct: 0,
                gpu_target_duty_pct: 0,
                safety_override_active: false,
                safety_reason: None,
                ramp_smoothing_enabled: true,
                last_apply_result: None,
                last_tick_at: None,
            },
            lighting_store: load_lighting_store(),
            lighting_frame: None,
            white_fx_frame: WhiteFxLiveFrame::default(),
            gpu_tuning_caps: GpuTuningCaps::default(),
            gpu_tuning_profile: crate::tuning_store::load_tuning_profile(),
            gpu_tuning_result: None,
            gpu_core_clock_hist: VecDeque::with_capacity(64),
            gpu_mem_clock_hist: VecDeque::with_capacity(64),
            gpu_power_hist: VecDeque::with_capacity(64),
            learn_fn_space_until: None,
            white_level: WhiteBacklightLevel::Off,
            power_rules: load_power_rules(),
            smart_key_action: load_smart_key_action(),
            autostart: false,
            dynamic_lighting: false,
            services: Vec::new(),
            tasks: Vec::new(),
            fn_ctrl_swap: None,
            thinkpad_always_on_usb: None,
            thinkpad_fn_lock: None,
            thinkpad_flip_to_boot: None,
            thinkpad_thresholds: None,
            diag_results: Vec::new(),
            event_logs: VecDeque::with_capacity(200),
            cpu_temp_hist: VecDeque::with_capacity(64),
            bat_watt_hist: VecDeque::with_capacity(64),
            active_thermal_mode: ThermalMode::Balanced,
            updater_config: load_updater_config(),
            update_status: UpdateStatus::Idle,
            banner_error: None,
            banner_info: None,
            ready: false,
        }
    }

    pub fn set_ui_visible(&self, visible: bool) {
        self.ui_visible.store(visible, Ordering::Relaxed);
    }

    pub fn send(&self, cmd: BackendCmd) {
        let _ = self.cmd_tx.send(cmd);
    }

    /// Requests fan restoration and backend shutdown, waiting up to 800 ms for completion.
    pub fn shutdown_and_wait(&self) {
        let (tx, rx) = mpsc::channel();
        let _ = self.cmd_tx.send(BackendCmd::RestoreFansAndQuit(Some(tx)));
        let _ = rx.recv_timeout(Duration::from_millis(800));
    }

    pub fn drain_events(&mut self) -> bool {
        let mut toggle_window = false;
        while let Ok(ev) = self.evt_rx.try_recv() {
            match ev {
                BackendEvent::Ready(payload) => {
                    let ReadyPayload {
                        report,
                        display,
                        fan_status,
                        lighting_store,
                        white_level,
                        power_rules,
                        smart_key_action,
                        autostart,
                        dynamic_lighting,
                        services,
                        tasks,
                        fn_ctrl_swap,
                        thinkpad_always_on_usb,
                        thinkpad_fn_lock,
                        thinkpad_flip_to_boot,
                        thinkpad_thresholds,
                    } = *payload;
                    for l in &report.probe_logs {
                        push_bounded(&mut self.event_logs, l.clone(), 200);
                    }
                    self.report = report;
                    self.display = display;
                    self.fan_status = fan_status;
                    self.lighting_store = lighting_store;
                    self.white_level = white_level;
                    self.power_rules = power_rules;
                    self.smart_key_action = smart_key_action;
                    self.autostart = autostart;
                    self.dynamic_lighting = dynamic_lighting;
                    self.services = services;
                    self.tasks = tasks;
                    self.fn_ctrl_swap = fn_ctrl_swap;
                    self.thinkpad_always_on_usb = thinkpad_always_on_usb;
                    self.thinkpad_fn_lock = thinkpad_fn_lock;
                    self.thinkpad_flip_to_boot = thinkpad_flip_to_boot;
                    self.thinkpad_thresholds = thinkpad_thresholds;
                    self.ready = true;
                }
                BackendEvent::ThinkPadFlagsUpdated {
                    always_on_usb,
                    fn_lock,
                    fn_ctrl_swap,
                    flip_to_boot,
                    thresholds,
                } => {
                    if always_on_usb.is_some() {
                        self.thinkpad_always_on_usb = always_on_usb;
                    }
                    if fn_lock.is_some() {
                        self.thinkpad_fn_lock = fn_lock;
                    }
                    if fn_ctrl_swap.is_some() {
                        self.fn_ctrl_swap = fn_ctrl_swap;
                    }
                    if flip_to_boot.is_some() {
                        self.thinkpad_flip_to_boot = flip_to_boot;
                    }
                    if thresholds.is_some() {
                        self.thinkpad_thresholds = thresholds;
                    }
                }
                BackendEvent::Telemetry(snap) => {
                    self.active_thermal_mode = snap.thermal_mode;
                    if let Some(t) = snap.cpu_temp_c {
                        push_bounded(&mut self.cpu_temp_hist, t, 60);
                    }
                    if let Some(w) = snap.battery.charge_rate_watts {
                        push_bounded(&mut self.bat_watt_hist, w, 60);
                    }
                    if let Some(c) = snap.gpu_core_clock_mhz {
                        push_bounded(&mut self.gpu_core_clock_hist, c as f32, 60);
                    }
                    if let Some(m) = snap.gpu_mem_clock_mhz {
                        push_bounded(&mut self.gpu_mem_clock_hist, m as f32, 60);
                    }
                    if let Some(pw) = snap.gpu_power_watts {
                        push_bounded(&mut self.gpu_power_hist, pw, 60);
                    }
                    self.telemetry = Some(snap);
                }
                BackendEvent::FanStatus(fs) => self.fan_status = fs,
                BackendEvent::ThermalModeChanged(m) => {
                    self.active_thermal_mode = m;
                    if let Some(ref mut t) = self.telemetry {
                        t.thermal_mode = m;
                    }
                }
                BackendEvent::FnQEvent(e) => {
                    self.active_thermal_mode = e.mode;
                    push_bounded(
                        &mut self.event_logs,
                        ProbeLogEntry {
                            timestamp: e.timestamp,
                            subsystem: "fn+q".to_string(),
                            level: "info".to_string(),
                            message: format!("{} -> {} (raw={})", e.source, e.mode.label(), e.raw_code),
                        },
                        200,
                    );
                }
                BackendEvent::UtilityEvent(e) => {
                    push_bounded(
                        &mut self.event_logs,
                        ProbeLogEntry {
                            timestamp: e.timestamp,
                            subsystem: e.source.clone(),
                            level: "info".to_string(),
                            message: format!(
                                "{} (fn_space={}, smart_key={}) {}",
                                e.press_type_hex, e.matched_fn_space, e.matched_smart_key, e.detail
                            ),
                        },
                        200,
                    );
                }
                BackendEvent::ToggleWindowRequested => toggle_window = true,
                BackendEvent::LightingStoreUpdated(s) => self.lighting_store = s,
                BackendEvent::LightingFrame(f) => self.lighting_frame = Some(f),
                BackendEvent::WhiteFxFrameUpdated(wf) => {
                    self.white_level = wf.active_level;
                    self.white_fx_frame = wf;
                }
                BackendEvent::GpuTuningUpdated { caps, profile } => {
                    self.gpu_tuning_caps = caps;
                    self.gpu_tuning_profile = profile;
                }
                BackendEvent::GpuTuningResult { message, ok } => {
                    self.gpu_tuning_result = Some((message, ok));
                }
                BackendEvent::LearnFnSpaceDeadline(d) => self.learn_fn_space_until = d,
                BackendEvent::WhiteLevelUpdated(lvl) => self.white_level = lvl,
                BackendEvent::DisplayUpdated(d) => self.display = d,
                BackendEvent::ServicesUpdated(s) => self.services = s,
                BackendEvent::TasksUpdated(t) => self.tasks = t,
                BackendEvent::AutostartUpdated(v) => self.autostart = v,
                BackendEvent::DynamicLightingUpdated(v) => self.dynamic_lighting = v,
                BackendEvent::DiagnosticResult(res) => {
                    self.diag_results.insert(0, res);
                    self.diag_results.truncate(12);
                }
                BackendEvent::ProbeRefreshed(rep) => {
                    for l in &rep.probe_logs {
                        push_bounded(&mut self.event_logs, l.clone(), 200);
                    }
                    self.report = *rep;
                }
                BackendEvent::FanPayloadUpdated(bytes) => {
                    self.report.last_fan_table_payload = Some(bytes);
                }
                BackendEvent::UpdateStatusChanged(st) => {
                    self.update_status = st;
                }
                BackendEvent::UpdaterConfigUpdated(cfg) => {
                    self.updater_config = cfg;
                }
                BackendEvent::Error(msg) => {
                    self.banner_error = Some(msg.clone());
                    push_bounded(
                        &mut self.event_logs,
                        ProbeLogEntry {
                            timestamp: Utc::now(),
                            subsystem: "error".to_string(),
                            level: "error".to_string(),
                            message: msg,
                        },
                        200,
                    );
                }
                BackendEvent::Info(msg) => {
                    self.banner_info = Some(msg);
                }
            }
        }
        toggle_window
    }
}

fn push_bounded<T>(q: &mut VecDeque<T>, item: T, max_len: usize) {
    q.push_back(item);
    while q.len() > max_len {
        q.pop_front();
    }
}

fn emit(tx: &Sender<BackendEvent>, ctx: &eframe::egui::Context, ev: BackendEvent) {
    let _ = tx.send(ev);
    ctx.request_repaint();
}

/// Applies the optional Fn + Q -> lighting slot mapping and triggers the thermal-mode pulse.
fn sync_lighting_for_thermal_mode(
    store: &RwLock<LightingStore>,
    mode: ThermalMode,
    actor: &LightingActorHandle,
    tx: &Sender<BackendEvent>,
    ctx: &eframe::egui::Context,
) {
    let synced = {
        let mut st = store.write();
        if st.settings.automations.sync_fn_q {
            let mapped = match mode {
                ThermalMode::Quiet => st.settings.automations.fn_q_quiet,
                ThermalMode::Balanced => st.settings.automations.fn_q_balanced,
                ThermalMode::Performance => st.settings.automations.fn_q_performance,
                ThermalMode::Custom => None,
            };
            mapped.map(|slot_num| {
                let target_id = if slot_num == 0 {
                    "off".to_string()
                } else {
                    format!("slot-{}", slot_num.clamp(1, 4))
                };
                let active = st.set_active(&target_id);
                let _ = save_lighting_store(&st);
                (st.clone(), active)
            })
        } else {
            None
        }
    };
    if let Some((copy, active)) = synced {
        actor.set_profile(active);
        emit(tx, ctx, BackendEvent::LightingStoreUpdated(copy));
    }

    let [r, g, b] = mode.accent_rgb();
    actor.ec_settle_and_pulse(SystemEventOverlayKind::FnQMode, Some(RgbColor::new(r, g, b)));
}

/// Advances the quick lighting slot ring once per 320ms debounce window across WMI & HID listeners.
/// Returns the new slot's display name if the slot was advanced.
fn cycle_lighting_slot_debounced(
    debounce: &parking_lot::Mutex<Option<std::time::Instant>>,
    store: &RwLock<LightingStore>,
    actor: &LightingActorHandle,
    tx: &Sender<BackendEvent>,
    ctx: &eframe::egui::Context,
) -> Option<String> {
    {
        let mut guard = debounce.lock();
        if guard.is_some_and(|t| t.elapsed() < Duration::from_millis(320)) {
            return None;
        }
        *guard = Some(std::time::Instant::now());
    }
    let (copy, next_p) = {
        let mut st = store.write();
        let next_p = st.cycle_quick_slot();
        let _ = save_lighting_store(&st);
        (st.clone(), next_p)
    };
    let slot_name = next_p.name.clone();
    actor.set_profile_from_fn_space(next_p);
    emit(tx, ctx, BackendEvent::LightingStoreUpdated(copy));
    Some(slot_name)
}

/// Resolves the EC profiles directory strictly relative to the running executable.
/// Never falls back to the process's current working directory (`.\profiles`) so an
/// unprivileged attacker cannot inject untrusted EC profiles or PawnIO modules via CWD.
fn find_profiles_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let p1 = dir.join("profiles");
    if p1.is_dir() {
        return Some(p1);
    }
    let p2 = dir.join("_up_").join("profiles");
    if p2.is_dir() {
        return Some(p2);
    }
    None
}

struct ProbedSystem {
    report: ProbeReport,
    thermal: Arc<dyn ThermalProvider>,
    fan: Arc<dyn FanController>,
    wmi_fan: Option<Arc<WmiFanController>>,
    telemetry_caps: TelemetryCapabilities,
    battery: Option<Arc<dyn BatteryProvider>>,
    thinkpad_bios: Option<ThinkPadBiosProvider>,
    display: Arc<dyn DisplayHardwareProvider>,
    telemetry: Arc<dyn TelemetrySource>,
    white_backlight: Option<Arc<dyn KeyboardLightProvider>>,
    lighting_actor: LightingActorHandle,
    _fn_q: Option<FnQListenerHandle>,
    _utility: Option<UtilityListenerHandle>,
}

#[derive(Default)]
struct ThinkPadInitFlags {
    fn_ctrl_swap: Option<bool>,
    always_on_usb: Option<bool>,
    fn_lock: Option<bool>,
    flip_to_boot: Option<bool>,
    thresholds: Option<ThinkPadChargeThresholds>,
}

/// Composite white backlight provider that tries the primary backend (EnergyDrv KBLC `0x83102144`)
/// and seamlessly falls back to WMI (`LENOVO_GAMEZONE_DATA::SetKeyboardLight` / `LENOVO_LIGHTING_METHOD`)
/// if the primary driver rejects a write at runtime.
struct FallbackWhiteBacklightProvider {
    providers: Vec<Arc<dyn KeyboardLightProvider>>,
    preferred: std::sync::atomic::AtomicUsize,
}

impl FallbackWhiteBacklightProvider {
    fn new(providers: Vec<Arc<dyn KeyboardLightProvider>>) -> Self {
        Self {
            providers,
            preferred: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

#[async_trait::async_trait]
impl KeyboardLightProvider for FallbackWhiteBacklightProvider {
    fn tier(&self) -> KeyboardLightTier {
        if self.providers.iter().any(|p| p.is_supported()) {
            KeyboardLightTier::WhiteBacklight
        } else {
            KeyboardLightTier::Unavailable
        }
    }

    fn controller_badge(&self) -> String {
        let idx = self
            .preferred
            .load(Ordering::Relaxed)
            .min(self.providers.len().saturating_sub(1));
        self.providers
            .get(idx)
            .map(|p| p.controller_badge())
            .unwrap_or_else(|| "No Backlight Controller".to_string())
    }

    fn is_supported(&self) -> bool {
        self.providers.iter().any(|p| p.is_supported())
    }

    async fn get_state(&self) -> hw_core::HwResult<hw_core::LightingState> {
        let start = self
            .preferred
            .load(Ordering::Relaxed)
            .min(self.providers.len().saturating_sub(1));
        let mut last_err = None;
        for offset in 0..self.providers.len() {
            let idx = (start + offset) % self.providers.len();
            match self.providers[idx].get_state().await {
                Ok(st) => {
                    self.preferred.store(idx, Ordering::Relaxed);
                    return Ok(st);
                }
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or(hw_core::HwError::Unsupported {
            feature: "white keyboard backlight",
        }))
    }

    async fn apply_state(&self, state: &hw_core::LightingState) -> hw_core::HwResult<()> {
        self.set_white_level(state.white_level).await
    }

    async fn set_white_level(&self, level: WhiteBacklightLevel) -> hw_core::HwResult<()> {
        let start = self
            .preferred
            .load(Ordering::Relaxed)
            .min(self.providers.len().saturating_sub(1));
        let mut last_err = None;
        for offset in 0..self.providers.len() {
            let idx = (start + offset) % self.providers.len();
            match self.providers[idx].set_white_level(level).await {
                Ok(()) => {
                    self.preferred.store(idx, Ordering::Relaxed);
                    return Ok(());
                }
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or(hw_core::HwError::Unsupported {
            feature: "white keyboard backlight",
        }))
    }
}

async fn probe_all() -> (ProbedSystem, LightingStore, WhiteBacklightLevel, ThinkPadInitFlags) {
    let mut logs = Vec::new();
    let log = |logs: &mut Vec<ProbeLogEntry>, sub: &str, lvl: &str, msg: String| {
        logs.push(ProbeLogEntry {
            timestamp: Utc::now(),
            subsystem: sub.to_string(),
            level: lvl.to_string(),
            message: msg,
        });
    };

    let elevated = is_process_elevated();
    log(&mut logs, "os", "info", format!("Process elevated: {elevated}"));

    let smbios = probe_smbios().await.unwrap_or_default();
    log(
        &mut logs,
        "smbios",
        "info",
        format!(
            "{} | {} | MTM={} | Family={} | BIOS={}",
            smbios.manufacturer,
            smbios.model,
            smbios.mtm,
            smbios.family.label(),
            smbios.bios_version
        ),
    );

    let gpu_topology = tokio::task::spawn_blocking(probe_gpu_topology)
        .await
        .unwrap_or_default();
    log(
        &mut logs,
        "dxgi",
        "info",
        format!(
            "GPUs: {} adapter(s), dGPU={} ({:?}), NVML={}",
            gpu_topology.adapters.len(),
            gpu_topology.has_discrete_gpu,
            gpu_topology.discrete_gpu_name,
            gpu_topology.has_nvidia_nvml
        ),
    );

    let display_modes = tokio::task::spawn_blocking(query_display_capabilities)
        .await
        .unwrap_or_default();
    log(
        &mut logs,
        "display",
        "info",
        format!(
            "Internal panel {}x{} current={:?}Hz available={:?}",
            display_modes.width, display_modes.height, display_modes.current_hz, display_modes.available_hz
        ),
    );

    let wmi_probe = probe_wmi_capabilities().await.unwrap_or_default();
    let energydrv_status = tokio::task::spawn_blocking(probe_energydrv)
        .await
        .unwrap_or_default();

    let profiles_dir = find_profiles_dir();
    let ec_profiles = profiles_dir
        .as_deref()
        .and_then(|d| load_profiles_from_dir(d).ok())
        .unwrap_or_default();
    let matched_ec = match_profile(&ec_profiles, &smbios);
    let ec_status = tokio::task::spawn_blocking({
        let m = matched_ec.clone();
        move || probe_pawnio(m.as_ref())
    })
    .await
    .unwrap_or_default();

    let hid_controllers = tokio::task::spawn_blocking(probe_lenovo_hid_controllers)
        .await
        .ok()
        .and_then(|r| r.ok())
        .unwrap_or_default();
    log(
        &mut logs,
        "hid",
        if hid_controllers.is_empty() { "info" } else { "ok" },
        format!("Detected {} usable HID lighting interface(s)", hid_controllers.len()),
    );

    let win32_bat = tokio::task::spawn_blocking(query_win32_battery)
        .await
        .unwrap_or_default();
    let power_overlay_ok = is_power_overlay_supported();

    // Independent Thermal Provider waterfall:
    // 1. GameZone WMI -> 2. Consumer ITS WMI -> 3. EnergyDrv ITS -> 4. Windows Power Overlay
    let (thermal, thermal_tier): (Arc<dyn ThermalProvider>, ThermalControlTier) =
        if wmi_probe.has_gamezone && wmi_probe.supports_smart_fan {
            (
                Arc::new(WmiThermalProvider::new(true)),
                ThermalControlTier::GameZoneWmi,
            )
        } else if wmi_probe.has_its_op_mode {
            (
                Arc::new(WmiItsThermalProvider::new(true)),
                ThermalControlTier::IntelligentOpMode,
            )
        } else if energydrv_status.reachable && energydrv_status.fan_fallback_supported {
            (
                Arc::new(EnergyDrvThermalProvider::new(true)),
                ThermalControlTier::EnergyDrvIts,
            )
        } else {
            (
                Arc::new(WindowsPowerOverlayProvider),
                ThermalControlTier::WindowsPowerOverlay,
            )
        };
    log(
        &mut logs,
        "thermal",
        "ok",
        format!("Bound thermal backend: {} ({})", thermal.backend_name(), thermal_tier.label()),
    );

    // Universal 3-Tier Fan Waterfall: WMI Fan Tables -> EnergyDrv -> PawnIO EC -> ReadOnly
    let mut wmi_fan_ref: Option<Arc<WmiFanController>> = None;
    let fan: Arc<dyn FanController> = if wmi_probe.has_fan_method
        || wmi_probe.supports_fan_cooling
        || wmi_probe.has_other_method
        || wmi_probe.has_gamezone
    {
        let wf = Arc::new(WmiFanController::new(
            wmi_probe.has_gamezone,
            wmi_probe.has_other_method,
            wmi_probe.has_fan_method,
            wmi_probe.fan_has_get_current_speed,
            wmi_probe.supports_fan_cooling,
            wmi_probe.fan_count,
            wmi_probe.fan_table_bounds.clone(),
        ));
        wmi_fan_ref = Some(Arc::clone(&wf));
        wf
    } else if energydrv_status.reachable
        && energydrv_status.fan_fallback_supported
        && thermal_tier != ThermalControlTier::EnergyDrvIts
    {
        Arc::new(EnergyDrvFanController::new(true))
    } else if ec_status.pawnio_present && ec_status.write_enabled {
        if let Some(pdir) = profiles_dir {
            Arc::new(PawnIoEcFanController::new(
                ec_status.clone(),
                matched_ec,
                pdir,
            ))
        } else {
            Arc::new(ReadOnlyFanController)
        }
    } else {
        Arc::new(ReadOnlyFanController)
    };
    log(&mut logs, "fan", "info", format!("Bound fan tier: {}", fan.tier().label()));

    // Battery provider waterfall: EnergyDrv (IdeaPad/Yoga/ThinkBook/Legion/LOQ) -> WMI GameZone -> None
    let battery: Option<Arc<dyn BatteryProvider>> = if energydrv_status.reachable {
        Some(Arc::new(EnergyDrvBatteryProvider::new(energydrv_status.clone())))
    } else if wmi_probe.supports_wmi_charge_mode {
        log(
            &mut logs,
            "battery",
            "ok",
            "EnergyDrv unreachable — bound WMI GameZone charge mode fallback".to_string(),
        );
        Some(Arc::new(WmiBatteryProvider::new(true)))
    } else {
        None
    };

    let thinkpad_bios = if wmi_probe.has_thinkpad_bios {
        Some(ThinkPadBiosProvider::new(true))
    } else {
        None
    };
    let mut tp_flags = ThinkPadInitFlags::default();
    if let Some(ref tp) = thinkpad_bios {
        match tp.read_all() {
            Ok(st) => {
                log(
                    &mut logs,
                    "thinkpad",
                    "ok",
                    format!("Read {} Lenovo_BiosSetting entries", st.settings_map.len()),
                );
                tp_flags.fn_ctrl_swap = st.fn_ctrl_swap;
                tp_flags.always_on_usb = st.always_on_usb;
                tp_flags.fn_lock = st.fn_lock;
                tp_flags.flip_to_boot = st.flip_to_boot;
            }
            Err(e) => {
                log(&mut logs, "thinkpad", "warn", format!("ThinkPad BIOS read: {e}"));
            }
        }
    }
    tp_flags.thresholds = tokio::task::spawn_blocking(probe_thinkpad_charge_thresholds)
        .await
        .ok()
        .flatten();
    if let Some(th) = tp_flags.thresholds {
        log(
            &mut logs,
            "thinkpad",
            "ok",
            format!(
                "Detected ThinkPad PWRMGRV / IBMPmDrv charge thresholds ({}% - {}%)",
                th.start_pct, th.stop_pct
            ),
        );
    }

    // Display hardware provider.
    // Do NOT gate on `gpu_topology.has_discrete_gpu`: when booted in iGPU-Only mode,
    // the dGPU is powered down and absent from DXGI, so gating on DXGI would lock the
    // user out of switching back to Hybrid or dGPU mode.
    log(
        &mut logs,
        "wmi",
        "info",
        format!(
            "GameZone GPU flags: IsSupportGSync={} | IsSupportIGPUMode={}",
            wmi_probe.supports_gsync, wmi_probe.supports_igpu_mode
        ),
    );
    let display: Arc<dyn DisplayHardwareProvider> = Arc::new(WmiDisplayProvider::new(
        wmi_probe.has_gamezone,
        wmi_probe.supports_igpu_mode,
        wmi_probe.supports_overdrive,
        wmi_probe.supports_gsync,
        wmi_probe.has_refresh_rate_data,
    ));

    // Telemetry source (OTHER_METHOD -> GameZone -> ACPI ThermalZone -> zero-wake NVML)
    let telemetry_caps = TelemetryCapabilities {
        has_gamezone: wmi_probe.has_gamezone,
        has_other_method: wmi_probe.has_other_method,
        fan_has_get_current_speed: wmi_probe.fan_has_get_current_speed,
        has_acpi_thermal_zone: wmi_probe.has_acpi_thermal_zone,
        has_discrete_gpu: gpu_topology.has_discrete_gpu,
        fan_count: wmi_probe.fan_count,
    };
    let telemetry: Arc<dyn TelemetrySource> = Arc::new(WmiTelemetrySource::new(telemetry_caps));

    // Lighting tier detection (HID Spectrum -> 4-Zone HID -> LampArray -> EnergyDrv KBLC / WMI White -> None)
    let mut white_providers: Vec<Arc<dyn KeyboardLightProvider>> = Vec::new();
    if energydrv_status.white_backlight_supported {
        white_providers.push(Arc::new(EnergyDrvBacklightProvider::new(true)));
    }
    if wmi_probe.supports_keyboard_light || wmi_probe.has_lighting_method {
        white_providers.push(Arc::new(WmiWhiteBacklightProvider::new(
            wmi_probe.supports_keyboard_light,
            wmi_probe.has_lighting_method,
        )));
    }
    let white_fallback: Option<Arc<dyn KeyboardLightProvider>> = match white_providers.len() {
        0 => None,
        1 => white_providers.pop(),
        _ => Some(Arc::new(FallbackWhiteBacklightProvider::new(white_providers))),
    };
    if let Some(ref wf) = white_fallback {
        log(
            &mut logs,
            "lighting",
            "ok",
            format!("Bound white backlight fallback: {}", wf.controller_badge()),
        );
    }

    let kb_controller = UniversalKeyboardLightController::new(&hid_controllers, white_fallback.clone());
    let bound_hid = kb_controller.active_hid();
    let lighting_tier = kb_controller.tier();
    let white_level = if let Some(ref fb) = white_fallback {
        fb.get_state().await.map(|s| s.white_level).unwrap_or_default()
    } else {
        WhiteBacklightLevel::Off
    };

    let lighting_store = load_lighting_store();
    let lighting_actor = LightingActorHandle::spawn(
        lighting_store.active_profile(),
        lighting_store.settings.clone(),
        bound_hid,
    );

    let mut backend_status = hw_core::BackendStatus {
        wmi_gamezone_active: wmi_probe.has_gamezone,
        wmi_thinkpad_active: wmi_probe.has_thinkpad_bios,
        wmi_its_active: wmi_probe.has_its_op_mode,
        energydrv_active: energydrv_status.reachable,
        hid_active: !hid_controllers.is_empty(),
        pawnio_active: ec_status.pawnio_present,
        win32_battery_active: win32_bat.present,
        power_overlay_active: power_overlay_ok,
        is_elevated: elevated,
        active_thermal_tier: thermal_tier,
        active_fan_tier: fan.tier(),
        active_lighting_tier: lighting_tier,
        status_summary: String::new(),
    };
    backend_status.status_summary = backend_status.build_summary(smbios.family);

    let features = HardwareCapabilities {
        thermal_control_tier: thermal_tier,
        thermal_mode_control: thermal.is_supported(),
        thermal_mode_events: wmi_probe.has_smart_fan_event,
        utility_events: wmi_probe.has_utility_event,
        fan_control_tier: fan.tier(),
        fan_curve_editable: fan.supports_curve_editing(),
        fan_rpm_readable: wmi_probe.has_other_method
            || wmi_probe.has_gamezone
            || wmi_probe.fan_has_get_current_speed
            || (ec_status.pawnio_present && ec_status.matched_profile_id.is_some()),
        fan_full_speed_supported: fan.supports_full_speed(),
        fan_count: wmi_probe.fan_count,
        lighting_tier,
        lighting_zone_count: lighting_tier.zone_count(),
        conservation_mode: energydrv_status.conservation_supported || wmi_probe.supports_wmi_charge_mode,
        rapid_charge: energydrv_status.rapid_charge_supported || wmi_probe.supports_wmi_charge_mode,
        thinkpad_charge_thresholds: tp_flags.thresholds.is_some(),
        always_on_usb: energydrv_status.always_on_usb_supported || tp_flags.always_on_usb.is_some(),
        flip_to_boot: tp_flags.flip_to_boot.is_some(),
        fn_lock: energydrv_status.fn_lock_supported || tp_flags.fn_lock.is_some(),
        fn_ctrl_swap: tp_flags.fn_ctrl_swap.is_some(),
        win_key_lock: wmi_probe.supports_win_key_lock,
        touchpad_lock: wmi_probe.supports_tp_lock,
        gpu_mode_switch: wmi_probe.supports_igpu_mode || wmi_probe.supports_gsync,
        igpu_mode_switch: wmi_probe.supports_igpu_mode,
        overdrive: wmi_probe.supports_overdrive,
        gsync_switch: wmi_probe.supports_gsync,
        refresh_rate_control: display_modes.available_hz.len() > 1,
        has_discrete_gpu: gpu_topology.has_discrete_gpu,
        gpu_nvml_available: gpu_topology.has_nvidia_nvml,
        gpu_tuning_supported: gpu_topology.has_nvidia_nvml && gpu_topology.has_discrete_gpu,
        win32_battery_present: win32_bat.present,
        unsupported_reasons: Vec::new(),
    };

    let device = DeviceCapabilities {
        smbios,
        wmi_gamezone: wmi_probe.has_gamezone,
        wmi_thinkpad: wmi_probe.has_thinkpad_bios,
        wmi_its: wmi_probe.has_its_op_mode,
        energy_drv: energydrv_status.reachable,
        pawnio_ec: ec_status.pawnio_present,
        lighting_tier,
        display_modes,
        gpu_topology,
        backend_status,
        features,
    };

    let fan_table_rows: Vec<_> = wmi_probe
        .fan_table_bounds
        .iter()
        .map(|b| b.to_inspector_row(None))
        .collect();
    let report = ProbeReport {
        device,
        wmi_classes: wmi_probe.classes,
        wmi_methods: wmi_probe.wmi_methods,
        fan_table_rows,
        last_fan_table_payload: None,
        energydrv: energydrv_status,
        hid_controllers,
        ec_status,
        probe_logs: logs,
        probed_at: Some(Utc::now()),
    };

    let probed = ProbedSystem {
        report,
        thermal,
        fan,
        wmi_fan: wmi_fan_ref,
        telemetry_caps,
        battery,
        thinkpad_bios,
        display,
        telemetry,
        white_backlight: white_fallback,
        lighting_actor,
        _fn_q: None,
        _utility: None,
    };
    (probed, lighting_store, white_level, tp_flags)
}

fn run_backend_thread(
    cmd_rx: Receiver<BackendCmd>,
    evt_tx: Sender<BackendEvent>,
    ctx: eframe::egui::Context,
    ui_visible: Arc<AtomicBool>,
) {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .max_blocking_threads(8)
        .thread_stack_size(512 * 1024)
        .enable_all()
        .build()
        .expect("Failed to start Tokio runtime");

    let rt_handle = rt.handle().clone();

    let (mut sys, initial_store, white_level, tp_flags) = rt.block_on(probe_all());

    let store_state = Arc::new(RwLock::new(initial_store.clone()));
    let white_fx_handle: Option<WhiteFxHandle> = if sys.report.device.lighting_tier
        == KeyboardLightTier::WhiteBacklight
    {
        sys.white_backlight.clone().map(|prov| {
            WhiteFxHandle::spawn(
                prov,
                initial_store.settings.white_fx.clone(),
                initial_store.settings.audio_device_id.clone(),
                rt_handle.clone(),
            )
        })
    } else {
        None
    };
    let level_flag = Arc::new(AtomicBool::new(initial_store.settings.events.level_preview));
    let smart_key = Arc::new(RwLock::new(load_smart_key_action()));
    let power_rules = Arc::new(RwLock::new(load_power_rules()));
    let services = Arc::new(ServiceManager::new());
    let fan_engine = Arc::new(FanEngine::new(Arc::clone(&sys.fan), Arc::clone(&sys.telemetry)));

    install_panic_safety_hook(Arc::clone(&sys.fan));
    spawn_ctrl_c_safety_listener(&rt_handle, Arc::clone(&sys.fan));

    // Volume & display brightness watchers for the brief 900ms horizontal RGB level bar overlay.
    if sys.report.device.lighting_tier.is_rgb() {
        let actor_vol = sys.lighting_actor.clone();
        spawn_volume_watcher(Arc::clone(&level_flag), move |v| {
            actor_vol.trigger_overlay(SystemEventOverlayKind::LevelPreview, None, v, false);
        });
        let actor_bri = sys.lighting_actor.clone();
        spawn_brightness_watcher(Arc::clone(&level_flag), move |pct| {
            actor_bri.trigger_overlay(
                SystemEventOverlayKind::LevelPreview,
                None,
                (pct as f32) / 100.0,
                false,
            );
        });
    }

    // Power/sleep/shutdown safety + AC wave overlay listener + Battery lighting automation.
    let fan_engine_res = Arc::clone(&fan_engine);
    let fan_engine_pwr = Arc::clone(&fan_engine);
    let rt_res = rt_handle.clone();
    let actor_res = sys.lighting_actor.clone();
    let actor_pwr = sys.lighting_actor.clone();
    let store_pwr = Arc::clone(&store_state);
    let rules_pwr = Arc::clone(&power_rules);
    let thermal_pwr = Arc::clone(&sys.thermal);
    let display_state_shared: Arc<RwLock<DisplayConfig>> =
        Arc::new(RwLock::new(DisplayConfig::default()));
    let display_pwr = Arc::clone(&display_state_shared);
    let tx_pwr = evt_tx.clone();
    let ctx_pwr = ctx.clone();

    spawn_power_shutdown_listener(
        Arc::clone(&sys.fan),
        Arc::new(move || {
            fan_engine_res.notify_system_resume();
            let fe = Arc::clone(&fan_engine_res);
            rt_res.spawn(async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let _ = fe.reapply_custom_curve_if_active().await;
            });
            actor_res.ec_settle_and_pulse(SystemEventOverlayKind::AcPlugIn, None);
        }),
        Arc::new(move |on_ac| {
            // Optional Battery lighting slot automation.
            let changed_lighting = {
                let mut st = store_pwr.write();
                let action = st.settings.automations.on_battery;
                if action != BatteryLightAction::Disabled {
                    if !on_ac {
                        if st.pre_battery_active_id.is_none() {
                            st.pre_battery_active_id = Some(st.active_id.clone());
                        }
                        let target_id = match action {
                            BatteryLightAction::LightsOff => "off",
                            BatteryLightAction::Slot1 => "slot-1",
                            BatteryLightAction::Slot2 => "slot-2",
                            BatteryLightAction::Slot3 => "slot-3",
                            BatteryLightAction::Slot4 => "slot-4",
                            BatteryLightAction::HardwareNative => {
                                if !st.profiles.iter().any(|p| p.id == "battery-native") {
                                    let zones = st.active_profile().zones;
                                    st.profiles.push(LightingProfile::battery_native(zones));
                                }
                                "battery-native"
                            }
                            BatteryLightAction::Disabled => "",
                        };
                        if !target_id.is_empty() {
                            let active = st.set_active(target_id);
                            let _ = save_lighting_store(&st);
                            Some((st.clone(), active))
                        } else {
                            None
                        }
                    } else if let Some(prev_id) = st.pre_battery_active_id.take() {
                        let active = st.set_active(&prev_id);
                        let _ = save_lighting_store(&st);
                        Some((st.clone(), active))
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some((copy, active)) = changed_lighting {
                actor_pwr.set_profile(active);
                emit(&tx_pwr, &ctx_pwr, BackendEvent::LightingStoreUpdated(copy));
            }

            let kind = if on_ac {
                SystemEventOverlayKind::AcPlugIn
            } else {
                SystemEventOverlayKind::AcUnplug
            };
            actor_pwr.ec_settle_and_pulse(kind, None);
            let rules = rules_pwr.read().clone();
            if rules.enabled {
                let target = if on_ac { &rules.on_ac } else { &rules.on_battery };
                let th = Arc::clone(&thermal_pwr);
                let fe = Arc::clone(&fan_engine_pwr);
                let disp = Arc::clone(&display_pwr);
                let mode = target.thermal_mode;
                let target_hz = target.refresh_rate_hz;
                let tx2 = tx_pwr.clone();
                let ctx2 = ctx_pwr.clone();
                std::thread::spawn(move || {
                    if let Ok(rt2) = tokio::runtime::Builder::new_current_thread()
                        .enable_time()
                        .build()
                    {
                        if let Ok(m) = rt2.block_on(th.set_mode(mode)) {
                            let _ = set_windows_power_mode(WindowsPowerMode::from_thermal(m));
                            emit(&tx2, &ctx2, BackendEvent::ThermalModeChanged(m));
                            if m == ThermalMode::Custom {
                                let _ = rt2.block_on(fe.reapply_custom_curve_if_active());
                            } else if let Some(fs) = fe.sync_external_thermal_mode(m) {
                                emit(&tx2, &ctx2, BackendEvent::FanStatus(fs));
                            }
                        }
                    }
                    if let Some(hz) = target_hz {
                        if let Ok(actual_hz) = set_display_refresh_rate(hz) {
                            let updated = {
                                let mut d = disp.write();
                                d.current_refresh_hz = Some(actual_hz);
                                d.clone()
                            };
                            emit(&tx2, &ctx2, BackendEvent::DisplayUpdated(updated));
                        }
                    }
                });
            }
        }),
    );

    // WMI Fn + Q event listener.
    if sys.report.device.features.thermal_mode_events {
        let (fnq_tx, mut fnq_rx) = broadcast::channel::<ThermalModeEvent>(32);
        sys._fn_q = Some(spawn_fn_q_listener(fnq_tx));
        let actor_fnq = sys.lighting_actor.clone();
        let store_fnq = Arc::clone(&store_state);
        let fan_fnq = Arc::clone(&fan_engine);
        let tx_fnq = evt_tx.clone();
        let ctx_fnq = ctx.clone();
        rt_handle.spawn(async move {
            while let Ok(ev) = fnq_rx.recv().await {
                let _ = set_windows_power_mode(WindowsPowerMode::from_thermal(ev.mode));
                if let Some(fs) = fan_fnq.sync_external_thermal_mode(ev.mode) {
                    emit(&tx_fnq, &ctx_fnq, BackendEvent::FanStatus(fs));
                }
                sync_lighting_for_thermal_mode(&store_fnq, ev.mode, &actor_fnq, &tx_fnq, &ctx_fnq);
                emit(&tx_fnq, &ctx_fnq, BackendEvent::FnQEvent(ev));
            }
        });
    }

    // Shared debounce clock across WMI (`LENOVO_UTILITY_EVENT` / `LENOVO_LIGHTING_EVENT` /
    // `LENOVO_GAMEZONE_KEY_EVENT`) AND direct ITE `0x048D` HID `Fn + Space` hardware detection
    // so pressing `Fn + Space` ALWAYS cycles Kestrel's slots cleanly exactly once!
    let last_fn_space_at: Arc<parking_lot::Mutex<Option<std::time::Instant>>> =
        Arc::new(parking_lot::Mutex::new(None));

    // Direct ITE `0x048D` HID hardware `Fn + Space` listener (catches laptops where EC/ITE
    // switches its built-in hardware profile without emitting a WMI event).
    {
        let mut hw_fn_rx = sys.lighting_actor.subscribe_hw_fn_space();
        let store_hw = Arc::clone(&store_state);
        let actor_hw = sys.lighting_actor.clone();
        let debounce_hw = Arc::clone(&last_fn_space_at);
        let tx_hw = evt_tx.clone();
        let ctx_hw = ctx.clone();
        rt_handle.spawn(async move {
            while let Ok(reason) = hw_fn_rx.recv().await {
                if let Some(slot_name) = cycle_lighting_slot_debounced(
                    &debounce_hw,
                    &store_hw,
                    &actor_hw,
                    &tx_hw,
                    &ctx_hw,
                ) {
                    emit(
                        &tx_hw,
                        &ctx_hw,
                        BackendEvent::UtilityEvent(UtilityKeyEvent {
                            press_type_raw: 0x1000,
                            press_type_hex: "HID".to_string(),
                            matched_smart_key: false,
                            matched_fn_space: true,
                            detail: format!("{reason} -> switched to {slot_name}"),
                            source: "HID_FN_SPACE".to_string(),
                            timestamp: Utc::now(),
                        }),
                    );
                }
            }
        });
    }

    // WMI Utility / Lighting Key listener (`Fn + Space` lighting ring, `Fn + F9` Smart Key, & Learn mode).
    let learn_deadline: Arc<RwLock<Option<std::time::Instant>>> = Arc::new(RwLock::new(None));
    if sys.report.device.features.utility_events
        || sys.report.device.wmi_gamezone
        || sys.report.device.smbios.is_lenovo
    {
        let (ut_tx, mut ut_rx) = broadcast::channel::<UtilityKeyEvent>(32);
        sys._utility = Some(spawn_utility_event_listener(ut_tx));
        let sk = Arc::clone(&smart_key);
        let thermal_sk = Arc::clone(&sys.thermal);
        let store_ut = Arc::clone(&store_state);
        let learn_ut = Arc::clone(&learn_deadline);
        let actor_ut = sys.lighting_actor.clone();
        let debounce_ut = Arc::clone(&last_fn_space_at);
        let tx_ut = evt_tx.clone();
        let ctx_ut = ctx.clone();
        rt_handle.spawn(async move {
            while let Ok(mut ev) = ut_rx.recv().await {
                // 1-Click "Learn Fn + Space" capture mode (5s window).
                let learning_active = {
                    let guard = learn_ut.read();
                    guard.is_some_and(|d| std::time::Instant::now() <= d)
                };
                if learning_active && (ev.press_type_raw != 0 || ev.matched_fn_space) {
                    *learn_ut.write() = None;
                    let copy = {
                        let mut st = store_ut.write();
                        if ev.press_type_raw != 0
                            && !st.custom_fn_space_codes.contains(&ev.press_type_raw)
                        {
                            st.custom_fn_space_codes.push(ev.press_type_raw);
                        }
                        let _ = save_lighting_store(&st);
                        st.clone()
                    };
                    ev.matched_fn_space = true;
                    emit(&tx_ut, &ctx_ut, BackendEvent::LearnFnSpaceDeadline(None));
                    emit(&tx_ut, &ctx_ut, BackendEvent::LightingStoreUpdated(copy));
                    emit(
                        &tx_ut,
                        &ctx_ut,
                        BackendEvent::Info(format!(
                            "Learned Fn + Space ({}) code: {} ({})",
                            ev.source, ev.press_type_hex, ev.press_type_raw
                        )),
                    );
                    emit(&tx_ut, &ctx_ut, BackendEvent::UtilityEvent(ev));
                    continue;
                }

                let is_fn_space = ev.matched_fn_space || {
                    let st = store_ut.read();
                    is_fn_space_press(ev.press_type_raw, &st.custom_fn_space_codes)
                };
                ev.matched_fn_space = is_fn_space;

                if is_fn_space {
                    let _ = cycle_lighting_slot_debounced(
                        &debounce_ut,
                        &store_ut,
                        &actor_ut,
                        &tx_ut,
                        &ctx_ut,
                    );
                } else if ev.matched_smart_key {
                    let action = *sk.read();
                    match action {
                        SmartKeyAction::ToggleWindow => {
                            emit(&tx_ut, &ctx_ut, BackendEvent::ToggleWindowRequested);
                        }
                        SmartKeyAction::CycleThermalMode => {
                            if let Ok(cur) = thermal_sk.get_mode().await {
                                let next = match cur {
                                    ThermalMode::Quiet => ThermalMode::Balanced,
                                    ThermalMode::Balanced => ThermalMode::Performance,
                                    _ => ThermalMode::Quiet,
                                };
                                if let Ok(m) = thermal_sk.set_mode(next).await {
                                    emit(&tx_ut, &ctx_ut, BackendEvent::ThermalModeChanged(m));
                                }
                            }
                        }
                        SmartKeyAction::Disabled => {}
                    }
                }
                emit(&tx_ut, &ctx_ut, BackendEvent::UtilityEvent(ev));
            }
        });
    }

    // Forward live lighting frames cleanly at up to 60 Hz ONLY when window is visible
    // and the lighting actor actually emitted a changed frame (0% hidden UI CPU).
    let mut frame_rx = sys.lighting_actor.subscribe_frames();
    let tx_lf = evt_tx.clone();
    let ctx_lf = ctx.clone();
    let vis_lf = Arc::clone(&ui_visible);
    rt_handle.spawn(async move {
        let mut last_send = std::time::Instant::now();
        while frame_rx.changed().await.is_ok() {
            if !vis_lf.load(Ordering::Relaxed) {
                continue;
            }
            if last_send.elapsed() >= Duration::from_millis(16) {
                last_send = std::time::Instant::now();
                let frame = frame_rx.borrow().clone();
                let _ = tx_lf.send(BackendEvent::LightingFrame(frame));
                ctx_lf.request_repaint();
            }
        }
    });

    // Forward single-lit white FX live frames (audio bars, beat LED, device list, errors, current step) to UI.
    if let Some(ref wf) = white_fx_handle {
        let wf_poll = wf.clone();
        let tx_wf = evt_tx.clone();
        let ctx_wf = ctx.clone();
        let vis_wf = Arc::clone(&ui_visible);
        let mut last_sent_lvl = WhiteBacklightLevel::Off;
        let mut last_sent_beat = -1.0f32;
        let mut last_sent_dev = String::new();
        let mut last_sent_dev_count = usize::MAX;
        let mut last_sent_err: Option<String> = None;
        rt_handle.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(65)).await;
                if !vis_wf.load(Ordering::Relaxed) {
                    continue;
                }
                let f = wf_poll.latest_frame();
                let changed = f.active_level != last_sent_lvl
                    || (f.audio_beat - last_sent_beat).abs() > 0.03
                    || f.audio_bands.iter().any(|&b| b > 0.02)
                    || f.audio_device_name != last_sent_dev
                    || f.audio_devices.len() != last_sent_dev_count
                    || f.last_error != last_sent_err;
                if changed {
                    last_sent_lvl = f.active_level;
                    last_sent_beat = f.audio_beat;
                    last_sent_dev = f.audio_device_name.clone();
                    last_sent_dev_count = f.audio_devices.len();
                    last_sent_err = f.last_error.clone();
                    let _ = tx_wf.send(BackendEvent::WhiteFxFrameUpdated(f));
                    ctx_wf.request_repaint();
                }
            }
        });
    }

    // Initial zero-wake GPU tuning probe + optional saved profile load.
    let gpu_tuning_profile_shared = Arc::new(RwLock::new(crate::tuning_store::load_tuning_profile()));
    {
        let caps = tokio::task::block_in_place(probe_nvml_tuning_caps);
        let prof = gpu_tuning_profile_shared.read().clone().sanitized(Some(&caps));
        if prof.apply_on_launch && !caps.gpu_sleeping && caps.nvml_present {
            let _ = apply_nvml_tuning(&prof);
        }
        emit(
            &evt_tx,
            &ctx,
            BackendEvent::GpuTuningUpdated { caps, profile: prof },
        );
    }

    // Initial display/service/task snapshots.
    let mut init_display = rt.block_on(sys.display.get_display_config()).unwrap_or_default();
    init_display.current_refresh_hz = sys.report.device.display_modes.current_hz;
    init_display.available_refresh_rates_hz = sys.report.device.display_modes.available_hz.clone();
    init_display.fn_lock_supported = sys.report.device.features.fn_lock;
    init_display.fn_ctrl_swap_supported = sys.report.device.features.fn_ctrl_swap;
    init_display.fn_ctrl_swap_enabled = tp_flags.fn_ctrl_swap;
    if init_display.gpu_mode_supported {
        sys.report.probe_logs.push(ProbeLogEntry {
            timestamp: Utc::now(),
            subsystem: "gpu".to_string(),
            level: "info".to_string(),
            message: format!(
                "Initial GPU working mode: {} (GSync/MUX={:?}, iGPU_supported={})",
                init_display.gpu_mode.label(),
                init_display.gsync_enabled,
                init_display.igpu_mode_supported
            ),
        });
    }

    let init_services = services.list_services();
    let init_tasks = list_lenovo_scheduled_tasks();
    let init_autostart = is_autostart_enabled();
    let init_dyn = get_windows_dynamic_lighting();
    *display_state_shared.write() = init_display.clone();

    // If Power Source Automation is enabled, apply the matching AC/Battery rule once on startup.
    {
        let startup_rules = power_rules.read().clone();
        if startup_rules.enabled {
            if let Some(on_ac) = is_ac_power_connected() {
                let target = if on_ac {
                    &startup_rules.on_ac
                } else {
                    &startup_rules.on_battery
                };
                if let Ok(m) = rt.block_on(sys.thermal.set_mode(target.thermal_mode)) {
                    let _ = set_windows_power_mode(WindowsPowerMode::from_thermal(m));
                    emit(&evt_tx, &ctx, BackendEvent::ThermalModeChanged(m));
                    if m == ThermalMode::Custom {
                        let _ = rt.block_on(fan_engine.reapply_custom_curve_if_active());
                    } else if let Some(fs) = fan_engine.sync_external_thermal_mode(m) {
                        emit(&evt_tx, &ctx, BackendEvent::FanStatus(fs));
                    }
                }
                if let Some(hz) = target.refresh_rate_hz {
                    if let Ok(actual_hz) = set_display_refresh_rate(hz) {
                        init_display.current_refresh_hz = Some(actual_hz);
                        *display_state_shared.write() = init_display.clone();
                    }
                }
            }
        }
    }

    emit(
        &evt_tx,
        &ctx,
        BackendEvent::Ready(Box::new(ReadyPayload {
            report: sys.report.clone(),
            display: init_display.clone(),
            fan_status: fan_engine.status(),
            lighting_store: initial_store,
            white_level,
            power_rules: power_rules.read().clone(),
            smart_key_action: *smart_key.read(),
            autostart: init_autostart,
            dynamic_lighting: init_dyn,
            services: init_services,
            tasks: init_tasks,
            fn_ctrl_swap: tp_flags.fn_ctrl_swap,
            thinkpad_always_on_usb: tp_flags.always_on_usb,
            thinkpad_fn_lock: tp_flags.fn_lock,
            thinkpad_flip_to_boot: tp_flags.flip_to_boot,
            thinkpad_thresholds: tp_flags.thresholds,
        })),
    );

    // Dedicated single-source COM telemetry thread (feeds UI, lighting actor, and FanEngine
    // without spawning a second 500ms WMI polling loop).
    let tel_caps = sys.telemetry_caps;
    let bat_prov = sys.battery.clone();
    let th_tel = Arc::clone(&sys.thermal);
    let actor_tel = sys.lighting_actor.clone();
    let wf_tel = white_fx_handle.clone();
    let store_tel = Arc::clone(&store_state);
    let fan_tel = Arc::clone(&fan_engine);
    let vis_tel = Arc::clone(&ui_visible);
    let bat_flags_dirty = Arc::new(AtomicBool::new(true));
    let bat_flags_dirty_tel = Arc::clone(&bat_flags_dirty);
    let has_wmi_fnq_events = sys.report.device.features.thermal_mode_events;
    let tx_tel = evt_tx.clone();
    let ctx_tel = ctx.clone();
    let rt_tel = rt_handle.clone();
    let _ = std::thread::Builder::new()
        .name("kestrel-telemetry".to_string())
        .spawn(move || {
            let com_session = ComWmiSession::connect(r"ROOT\WMI").ok();
            let started_at = std::time::Instant::now();
            let mut last_polled_mode: Option<ThermalMode> = None;
            let mut cached_charge_mode = ChargeMode::Normal;
            let mut cached_usb: Option<bool> = None;
            let mut cached_fn_lock: Option<bool> = None;
            let mut tick_count: u64 = 0;

            loop {
                let tick_start = std::time::Instant::now();
                let mut snap = sample_telemetry_sync(tel_caps, com_session.as_ref()).unwrap_or_else(
                    |_| TelemetrySnapshot {
                        timestamp: Utc::now(),
                        cpu_temp_c: None,
                        cpu_load_pct: None,
                        gpu_temp_c: None,
                        gpu_sleeping: false,
                        cpu_freq_mhz: None,
                        gpu_power_watts: None,
                        gpu_core_clock_mhz: None,
                        gpu_mem_clock_mhz: None,
                        gpu_util_pct: None,
                        gpu_vram_used_mb: None,
                        gpu_vram_total_mb: None,
                        fan_rpms: Vec::new(),
                        fan_max_rpm: None,
                        thermal_mode: ThermalMode::Balanced,
                        battery: Default::default(),
                        safety_override_active: false,
                        temp_source: None,
                        gpu_source: None,
                        fan1_source: None,
                        fan2_source: None,
                        raw_probes: Vec::new(),
                    },
                );
                let win_bat = query_win32_battery();
                snap.battery.present = win_bat.present;
                snap.battery.charge_pct = win_bat.charge_pct;
                snap.battery.ac_connected = win_bat.ac_connected;
                snap.battery.charging = win_bat.charging;
                snap.battery.charge_rate_watts = win_bat.charge_rate_watts;
                snap.battery.design_capacity_mwh = win_bat.design_capacity_mwh;
                snap.battery.full_charge_capacity_mwh = win_bat.full_charge_capacity_mwh;
                snap.battery.health_pct = win_bat.health_pct;
                snap.battery.wear_level_pct = win_bat.wear_level_pct;
                snap.battery.cycle_count = win_bat.cycle_count;
                snap.battery.cell_temp_c = win_bat.cell_temp_c;
                snap.battery.voltage_mv = win_bat.voltage_mv;
                snap.battery.estimated_minutes_remaining = win_bat.estimated_minutes_remaining;
                snap.battery.manufacturer = win_bat.manufacturer;
                snap.battery.device_name = win_bat.device_name;

                // Poll slow-changing battery flags every 5 ticks or right after a user toggle.
                let poll_bat_flags =
                    bat_flags_dirty_tel.swap(false, Ordering::Relaxed) || tick_count % 5 == 0;
                if poll_bat_flags {
                    if let Some(ref bp) = bat_prov {
                        if let Ok(cm) = rt_tel.block_on(bp.get_charge_mode()) {
                            cached_charge_mode = cm;
                        }
                        cached_usb = rt_tel.block_on(bp.get_always_on_usb()).ok();
                        cached_fn_lock = rt_tel.block_on(bp.get_fn_lock()).ok();
                    }
                }
                snap.battery.charge_mode = cached_charge_mode;
                snap.battery.always_on_usb = cached_usb;
                snap.battery.fn_lock = cached_fn_lock;

                if let Ok(m) = rt_tel.block_on(th_tel.get_mode()) {
                    snap.thermal_mode = m;
                    if !has_wmi_fnq_events {
                        if let Some(prev) = last_polled_mode {
                            if prev != m {
                                sync_lighting_for_thermal_mode(
                                    &store_tel,
                                    m,
                                    &actor_tel,
                                    &tx_tel,
                                    &ctx_tel,
                                );
                            }
                        }
                    }
                    last_polled_mode = Some(m);
                } else if let Some(prev) = last_polled_mode {
                    snap.thermal_mode = prev;
                }

                notify_ac_state_change(snap.battery.ac_connected);
                let cpu_c = snap.cpu_temp_c.unwrap_or(45.0);
                let max_c = snap.gpu_temp_c.map_or(cpu_c, |g| cpu_c.max(g));
                actor_tel.update_telemetry(TelemetryInputs {
                    cpu_temp_c: cpu_c,
                    gpu_temp_c: snap.gpu_temp_c.unwrap_or(cpu_c),
                    battery_pct: snap.battery.charge_pct.unwrap_or(80),
                    ac_connected: snap.battery.ac_connected,
                });
                if let Some(ref wf) = wf_tel {
                    wf.update_temp(max_c);
                }

                let fan_status = rt_tel.block_on(
                    fan_tel.process_sample(&snap, started_at.elapsed().as_millis() as u64),
                );
                let ui_is_visible = vis_tel.load(Ordering::Relaxed);
                let _ = tx_tel.send(BackendEvent::FanStatus(fan_status.clone()));
                let _ = tx_tel.send(BackendEvent::Telemetry(snap));
                if ui_is_visible {
                    ctx_tel.request_repaint();
                }

                tick_count = tick_count.wrapping_add(1);
                let fast_fan_loop = fan_status.mode == FanMode::CustomCurve
                    && fan_status.tier == FanTier::PawnIoEc;
                let interval = if ui_is_visible || fast_fan_loop {
                    Duration::from_secs(1)
                } else {
                    Duration::from_secs(3)
                };
                let spent = tick_start.elapsed();
                if spent < interval {
                    std::thread::sleep(interval - spent);
                }
            }
        });

    let updater_cfg = Arc::new(RwLock::new(load_updater_config()));
    if updater_cfg.read().auto_check {
        let tx_up = evt_tx.clone();
        let ctx_up = ctx.clone();
        std::thread::Builder::new()
            .name("kestrel-updater-init".to_string())
            .spawn(move || {
                std::thread::sleep(Duration::from_secs(4));
                if let Ok(status) = check_latest_release() {
                    emit(&tx_up, &ctx_up, BackendEvent::UpdateStatusChanged(status));
                }
            })
            .ok();
    }

    // Main command loop with debounced lighting-profile disk persistence (0 disk I/O stutter while scrubbing sliders).
    let mut pending_lighting_save: Option<std::time::Instant> = None;
    loop {
        let cmd = if let Some(due) = pending_lighting_save {
            let now = std::time::Instant::now();
            if now >= due {
                pending_lighting_save = None;
                let st = store_state.read();
                let _ = save_lighting_store(&st);
                continue;
            }
            match cmd_rx.recv_timeout(due.saturating_duration_since(now)) {
                Ok(c) => c,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    pending_lighting_save = None;
                    let st = store_state.read();
                    let _ = save_lighting_store(&st);
                    continue;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match cmd_rx.recv() {
                Ok(c) => c,
                Err(_) => break,
            }
        };
        match cmd {
            BackendCmd::SetThermalMode(mode) => {
                match rt.block_on(sys.thermal.set_mode(mode)) {
                    Ok(actual) => {
                        let _ = set_windows_power_mode(WindowsPowerMode::from_thermal(actual));
                        emit(&evt_tx, &ctx, BackendEvent::ThermalModeChanged(actual));
                        if actual == ThermalMode::Custom {
                            let _ = rt.block_on(fan_engine.reapply_custom_curve_if_active());
                            if let Some(ref wf) = sys.wmi_fan {
                                if let Some(bytes) = wf.last_written_payload() {
                                    emit(&evt_tx, &ctx, BackendEvent::FanPayloadUpdated(bytes));
                                }
                            }
                        } else if let Some(fs) = fan_engine.sync_external_thermal_mode(actual) {
                            emit(&evt_tx, &ctx, BackendEvent::FanStatus(fs));
                        }
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::ApplyFanCurve(curve) => {
                match rt.block_on(fan_engine.apply_curve(curve)) {
                    Ok(st) => {
                        if let Some(ref wf) = sys.wmi_fan {
                            if let Some(bytes) = wf.last_written_payload() {
                                emit(&evt_tx, &ctx, BackendEvent::FanPayloadUpdated(bytes));
                            }
                        }
                        if st.mode == FanMode::CustomCurve {
                            emit(&evt_tx, &ctx, BackendEvent::ThermalModeChanged(ThermalMode::Custom));
                        }
                        emit(&evt_tx, &ctx, BackendEvent::Info("Custom fan curve applied & saved".to_string()));
                        emit(&evt_tx, &ctx, BackendEvent::FanStatus(st));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SaveFanCurveDraft(curve) => {
                if let Ok(st) = fan_engine.save_draft_curve(curve) {
                    emit(&evt_tx, &ctx, BackendEvent::FanStatus(st));
                }
            }
            BackendCmd::SetFanMode(mode) => {
                match rt.block_on(fan_engine.set_mode(mode)) {
                    Ok(st) => emit(&evt_tx, &ctx, BackendEvent::FanStatus(st)),
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetFanRampSmoothing(on) => {
                let st = fan_engine.set_ramp_smoothing(on);
                emit(&evt_tx, &ctx, BackendEvent::FanStatus(st));
            }
            BackendCmd::SetChargeMode(mode) => {
                if let Some(ref bp) = sys.battery {
                    match rt.block_on(bp.set_charge_mode(mode)) {
                        Ok(m) => {
                            bat_flags_dirty.store(true, Ordering::Relaxed);
                            emit(&evt_tx, &ctx, BackendEvent::Info(format!("Charge mode set: {}", m.label())));
                        }
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                } else {
                    emit(&evt_tx, &ctx, BackendEvent::Error("No compatible charge mode driver reachable (EnergyDrv / WMI)".to_string()));
                }
            }
            BackendCmd::SetThinkPadThresholds(thresholds) => {
                match set_thinkpad_charge_thresholds(thresholds) {
                    Ok(actual) => {
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::ThinkPadFlagsUpdated {
                                always_on_usb: None,
                                fn_lock: None,
                                fn_ctrl_swap: None,
                                flip_to_boot: None,
                                thresholds: Some(actual),
                            },
                        );
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::Info(format!(
                                "ThinkPad charge thresholds saved ({}% start / {}% stop)",
                                actual.start_pct, actual.stop_pct
                            )),
                        );
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetAlwaysOnUsb(on) => {
                if let Some(ref bp) = sys.battery {
                    if bp.supports_always_on_usb() {
                        match rt.block_on(bp.set_always_on_usb(on)) {
                            Ok(_) => {
                                bat_flags_dirty.store(true, Ordering::Relaxed);
                                emit(&evt_tx, &ctx, BackendEvent::Info(format!("Always-On USB: {}", if on { "On" } else { "Off" })));
                            }
                            Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                        }
                        continue;
                    }
                }
                if let Some(ref tp) = sys.thinkpad_bios {
                    match tp.set_always_on_usb(on) {
                        Ok(val) => {
                            emit(
                                &evt_tx,
                                &ctx,
                                BackendEvent::ThinkPadFlagsUpdated {
                                    always_on_usb: Some(val),
                                    fn_lock: None,
                                    fn_ctrl_swap: None,
                                    flip_to_boot: None,
                                    thresholds: None,
                                },
                            );
                            emit(&evt_tx, &ctx, BackendEvent::Info("ThinkPad Always-On USB BIOS setting saved".to_string()));
                        }
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                }
            }
            BackendCmd::SetFlipToBoot(on) => {
                if let Some(ref tp) = sys.thinkpad_bios {
                    match tp.set_flip_to_boot(on) {
                        Ok(val) => {
                            emit(
                                &evt_tx,
                                &ctx,
                                BackendEvent::ThinkPadFlagsUpdated {
                                    always_on_usb: None,
                                    fn_lock: None,
                                    fn_ctrl_swap: None,
                                    flip_to_boot: Some(val),
                                    thresholds: None,
                                },
                            );
                            emit(&evt_tx, &ctx, BackendEvent::Info(format!("Flip to Boot saved: {}", if val { "On" } else { "Off" })));
                        }
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                }
            }
            BackendCmd::SetFnLock(on) => {
                if let Some(ref bp) = sys.battery {
                    if bp.supports_fn_lock() {
                        match rt.block_on(bp.set_fn_lock(on)) {
                            Ok(_) => {
                                bat_flags_dirty.store(true, Ordering::Relaxed);
                                emit(&evt_tx, &ctx, BackendEvent::Info(format!("Fn Lock: {}", if on { "On" } else { "Off" })));
                            }
                            Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                        }
                        continue;
                    }
                }
                if let Some(ref tp) = sys.thinkpad_bios {
                    match tp.set_fn_lock(on) {
                        Ok(val) => {
                            emit(
                                &evt_tx,
                                &ctx,
                                BackendEvent::ThinkPadFlagsUpdated {
                                    always_on_usb: None,
                                    fn_lock: Some(val),
                                    fn_ctrl_swap: None,
                                    flip_to_boot: None,
                                    thresholds: None,
                                },
                            );
                            emit(&evt_tx, &ctx, BackendEvent::Info("ThinkPad Fn Lock BIOS setting saved".to_string()));
                        }
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                }
            }
            BackendCmd::SetFnCtrlSwap(on) => {
                if let Some(ref tp) = sys.thinkpad_bios {
                    match tp.set_fn_ctrl_swap(on) {
                        Ok(val) => {
                            emit(
                                &evt_tx,
                                &ctx,
                                BackendEvent::ThinkPadFlagsUpdated {
                                    always_on_usb: None,
                                    fn_lock: None,
                                    fn_ctrl_swap: Some(val),
                                    flip_to_boot: None,
                                    thresholds: None,
                                },
                            );
                            emit(&evt_tx, &ctx, BackendEvent::Info("ThinkPad Fn/Ctrl Swap saved (reboot to apply)".to_string()));
                        }
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                }
            }
            BackendCmd::SetRefreshRate(hz) => {
                match set_display_refresh_rate(hz) {
                    Ok(actual) => {
                        init_display.current_refresh_hz = Some(actual);
                        *display_state_shared.write() = init_display.clone();
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                        emit(&evt_tx, &ctx, BackendEvent::Info(format!("Refresh rate switched to {actual} Hz")));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::SetGpuMode(mode) => {
                let prev_mode = init_display.gpu_mode;
                let prev_gsync = init_display.gsync_enabled;
                match rt.block_on(sys.display.set_gpu_mode(mode)) {
                    Ok(actual) => {
                        if let Ok(fresh) = rt.block_on(sys.display.get_display_config()) {
                            init_display.gpu_mode = actual;
                            init_display.gsync_enabled = fresh.gsync_enabled;
                            init_display.overdrive_enabled = fresh.overdrive_enabled;
                            init_display.win_key_locked = fresh.win_key_locked;
                            init_display.touchpad_locked = fresh.touchpad_locked;
                        } else {
                            init_display.gpu_mode = actual;
                            if init_display.gsync_supported {
                                init_display.gsync_enabled =
                                    Some(actual == GpuWorkingMode::DgpuOnly);
                            }
                        }
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                        let mux_changed = (prev_mode == GpuWorkingMode::DgpuOnly)
                            != (mode == GpuWorkingMode::DgpuOnly)
                            || prev_gsync != init_display.gsync_enabled;
                        let msg = if actual != mode {
                            format!(
                                "GPU mode write sent ({}), firmware reports {} — restart Windows or close apps using dGPU",
                                mode.label(),
                                actual.label()
                            )
                        } else if mux_changed || mode == GpuWorkingMode::DgpuOnly {
                            format!(
                                "GPU mode set to {} — restart Windows to apply MUX switch",
                                actual.label()
                            )
                        } else {
                            format!("GPU mode set to {}", actual.label())
                        };
                        emit(&evt_tx, &ctx, BackendEvent::Info(msg));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetOverdrive(on) => {
                match rt.block_on(sys.display.set_overdrive(on)) {
                    Ok(actual) => {
                        init_display.overdrive_enabled = Some(actual);
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetGsync(on) => {
                match rt.block_on(sys.display.set_gsync(on)) {
                    Ok(actual) => {
                        if let Ok(fresh) = rt.block_on(sys.display.get_display_config()) {
                            init_display.gpu_mode = fresh.gpu_mode;
                            init_display.gsync_enabled = Some(actual);
                        } else {
                            init_display.gsync_enabled = Some(actual);
                            init_display.gpu_mode = if actual {
                                GpuWorkingMode::DgpuOnly
                            } else {
                                GpuWorkingMode::Hybrid
                            };
                        }
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::Info(format!(
                                "Direct dGPU MUX {} ({}) — restart Windows to apply",
                                if actual { "enabled" } else { "disabled" },
                                init_display.gpu_mode.label()
                            )),
                        );
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetWinKeyLock(on) => {
                match rt.block_on(sys.display.set_win_key_lock(on)) {
                    Ok(actual) => {
                        init_display.win_key_locked = Some(actual);
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetTouchpadLock(on) => {
                match rt.block_on(sys.display.set_touchpad_lock(on)) {
                    Ok(actual) => {
                        init_display.touchpad_locked = Some(actual);
                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                }
            }
            BackendCmd::SetSmartKeyAction(action) => {
                *smart_key.write() = action;
                let _ = save_smart_key_action(action);
            }
            BackendCmd::SavePowerRules(rules) => {
                match save_power_rules(&rules) {
                    Ok(()) => {
                        *power_rules.write() = rules.clone();
                        // Immediately apply the rule matching the current AC/Battery state when enabled!
                        if rules.enabled {
                            if let Some(on_ac) = is_ac_power_connected() {
                                let target = if on_ac { &rules.on_ac } else { &rules.on_battery };
                                match rt.block_on(sys.thermal.set_mode(target.thermal_mode)) {
                                    Ok(m) => {
                                        let _ = set_windows_power_mode(WindowsPowerMode::from_thermal(m));
                                        emit(&evt_tx, &ctx, BackendEvent::ThermalModeChanged(m));
                                        if m == ThermalMode::Custom {
                                            let _ = rt.block_on(fan_engine.reapply_custom_curve_if_active());
                                        } else if let Some(fs) = fan_engine.sync_external_thermal_mode(m) {
                                            emit(&evt_tx, &ctx, BackendEvent::FanStatus(fs));
                                        }
                                    }
                                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                                }
                                if let Some(hz) = target.refresh_rate_hz {
                                    if let Ok(actual_hz) = set_display_refresh_rate(hz) {
                                        init_display.current_refresh_hz = Some(actual_hz);
                                        *display_state_shared.write() = init_display.clone();
                                        emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::SetAutostart(on) => {
                match set_autostart_enabled(on) {
                    Ok(actual) => {
                        emit(&evt_tx, &ctx, BackendEvent::AutostartUpdated(actual));
                        emit(&evt_tx, &ctx, BackendEvent::Info(if actual {
                            "Startup task 'KestrelAutostart' enabled (Admin, --minimized)".to_string()
                        } else {
                            "Startup task removed".to_string()
                        }));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::SetDynamicLighting(on) => {
                match set_windows_dynamic_lighting(on) {
                    Ok(actual) => emit(&evt_tx, &ctx, BackendEvent::DynamicLightingUpdated(actual)),
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::SetServicePaused { name, pause } => {
                match services.set_service_paused(&name, pause) {
                    Ok(_) => emit(&evt_tx, &ctx, BackendEvent::ServicesUpdated(services.list_services())),
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::SetScheduledTaskEnabled { path, enabled } => {
                match set_scheduled_task_enabled(&path, enabled) {
                    Ok(()) => emit(&evt_tx, &ctx, BackendEvent::TasksUpdated(list_lenovo_scheduled_tasks())),
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::RefreshSystemLists => {
                emit(&evt_tx, &ctx, BackendEvent::ServicesUpdated(services.list_services()));
                emit(&evt_tx, &ctx, BackendEvent::TasksUpdated(list_lenovo_scheduled_tasks()));
                emit(&evt_tx, &ctx, BackendEvent::DynamicLightingUpdated(get_windows_dynamic_lighting()));
                emit(&evt_tx, &ctx, BackendEvent::AutostartUpdated(is_autostart_enabled()));
            }
            BackendCmd::SetWhiteBacklight(level) => {
                if let Some(ref wf) = white_fx_handle {
                    let mut cfg = store_state.write().settings.white_fx.clone();
                    cfg.base_level = level;
                    cfg.effect = hw_core::WhiteEffectKind::Static;
                    {
                        let mut st = store_state.write();
                        st.settings.white_fx = cfg.clone();
                        let _ = save_lighting_store(&st);
                    }
                    wf.set_config(cfg);
                    emit(&evt_tx, &ctx, BackendEvent::WhiteLevelUpdated(level));
                } else if let Some(ref fb) = sys.white_backlight {
                    match rt.block_on(fb.set_white_level(level)) {
                        Ok(()) => emit(&evt_tx, &ctx, BackendEvent::WhiteLevelUpdated(level)),
                        Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e.to_string())),
                    }
                }
            }
            BackendCmd::SetWhiteFxSettings(cfg) => {
                let copy = {
                    let mut st = store_state.write();
                    st.settings.white_fx = cfg.clone();
                    st.clone()
                };
                if let Some(ref wf) = white_fx_handle {
                    wf.set_config(cfg);
                }
                pending_lighting_save =
                    Some(std::time::Instant::now() + Duration::from_millis(350));
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::SelectLightingProfile(id) => {
                let (copy, active) = {
                    let mut st = store_state.write();
                    let p = st.set_active(&id);
                    let _ = save_lighting_store(&st);
                    (st.clone(), p)
                };
                sys.lighting_actor.set_profile(active);
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::SaveLightingProfile(profile) => {
                let active = {
                    let mut st = store_state.write();
                    st.update_slot(profile)
                };
                sys.lighting_actor.set_profile(active);
                pending_lighting_save =
                    Some(std::time::Instant::now() + Duration::from_millis(350));
            }
            BackendCmd::SetLightingSettings(settings) => {
                level_flag.store(settings.events.level_preview, Ordering::Relaxed);
                let copy = {
                    let mut st = store_state.write();
                    st.settings = settings.clone();
                    let _ = save_lighting_store(&st);
                    st.clone()
                };
                if let Some(ref wf) = white_fx_handle {
                    wf.set_audio_device(settings.audio_device_id.clone());
                }
                sys.lighting_actor.set_settings(settings);
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::SetUserPresets(presets) => {
                let copy = {
                    let mut st = store_state.write();
                    st.user_presets = presets;
                    let _ = save_lighting_store(&st);
                    st.clone()
                };
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::SetFavoriteColors(colors) => {
                let copy = {
                    let mut st = store_state.write();
                    st.favorite_colors = colors;
                    let _ = save_lighting_store(&st);
                    st.clone()
                };
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::CycleLightingSlot => {
                let (copy, next_p) = {
                    let mut st = store_state.write();
                    let next_p = st.cycle_quick_slot();
                    let _ = save_lighting_store(&st);
                    (st.clone(), next_p)
                };
                sys.lighting_actor.set_profile(next_p);
                emit(&evt_tx, &ctx, BackendEvent::LightingStoreUpdated(copy));
            }
            BackendCmd::StartLearnFnSpace => {
                let dl = std::time::Instant::now() + Duration::from_secs(5);
                *learn_deadline.write() = Some(dl);
                emit(&evt_tx, &ctx, BackendEvent::LearnFnSpaceDeadline(Some(dl)));
                let learn_clr = Arc::clone(&learn_deadline);
                let tx_clr = evt_tx.clone();
                let ctx_clr = ctx.clone();
                rt_handle.spawn(async move {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    let still_same = learn_clr.read().is_some_and(|d| d == dl);
                    if still_same {
                        *learn_clr.write() = None;
                        emit(&tx_clr, &ctx_clr, BackendEvent::LearnFnSpaceDeadline(None));
                    }
                });
            }
            BackendCmd::TriggerLightingOverlayTest(kind) => {
                let accent = match kind {
                    SystemEventOverlayKind::FnQMode => Some(RgbColor::new(0x3B, 0x82, 0xF6)),
                    _ => None,
                };
                sys.lighting_actor.trigger_overlay(kind, accent, 0.72, true);
            }
            BackendCmd::RefreshGpuTuning => {
                let caps = probe_nvml_tuning_caps();
                let prof = gpu_tuning_profile_shared.read().clone().sanitized(Some(&caps));
                emit(
                    &evt_tx,
                    &ctx,
                    BackendEvent::GpuTuningUpdated { caps, profile: prof },
                );
            }
            BackendCmd::ApplyGpuTuning(profile) => {
                let caps = probe_nvml_tuning_caps();
                let safe = profile.sanitized(Some(&caps));
                match apply_nvml_tuning(&safe) {
                    Ok(msg) => {
                        *gpu_tuning_profile_shared.write() = safe.clone();
                        let _ = crate::tuning_store::save_tuning_profile(&safe);
                        let refreshed = probe_nvml_tuning_caps();
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::GpuTuningUpdated {
                                caps: refreshed,
                                profile: safe,
                            },
                        );
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::GpuTuningResult {
                                message: msg.clone(),
                                ok: true,
                            },
                        );
                        emit(&evt_tx, &ctx, BackendEvent::Info(msg));
                    }
                    Err(e) => {
                        emit(
                            &evt_tx,
                            &ctx,
                            BackendEvent::GpuTuningResult {
                                message: e.clone(),
                                ok: false,
                            },
                        );
                        emit(&evt_tx, &ctx, BackendEvent::Error(e));
                    }
                }
            }
            BackendCmd::ResetGpuTuning => match reset_nvml_tuning() {
                Ok(msg) => {
                    let stock = GpuTuningProfile::stock();
                    *gpu_tuning_profile_shared.write() = stock.clone();
                    let _ = crate::tuning_store::save_tuning_profile(&stock);
                    let refreshed = probe_nvml_tuning_caps();
                    emit(
                        &evt_tx,
                        &ctx,
                        BackendEvent::GpuTuningUpdated {
                            caps: refreshed,
                            profile: stock,
                        },
                    );
                    emit(
                        &evt_tx,
                        &ctx,
                        BackendEvent::GpuTuningResult {
                            message: msg.clone(),
                            ok: true,
                        },
                    );
                    emit(&evt_tx, &ctx, BackendEvent::Info(msg));
                }
                Err(e) => {
                    emit(
                        &evt_tx,
                        &ctx,
                        BackendEvent::GpuTuningResult {
                            message: e.clone(),
                            ok: false,
                        },
                    );
                    emit(&evt_tx, &ctx, BackendEvent::Error(e));
                }
            },
            BackendCmd::RefreshProbe => {
                let (fresh, _, _, _) = rt.block_on(probe_all());
                if let Ok(d) = rt.block_on(fresh.display.get_display_config()) {
                    init_display.gpu_mode = d.gpu_mode;
                    init_display.gpu_mode_supported = d.gpu_mode_supported;
                    init_display.igpu_mode_supported = d.igpu_mode_supported;
                    init_display.gsync_enabled = d.gsync_enabled;
                    init_display.gsync_supported = d.gsync_supported;
                    init_display.overdrive_enabled = d.overdrive_enabled;
                    init_display.win_key_locked = d.win_key_locked;
                    init_display.touchpad_locked = d.touchpad_locked;
                    *display_state_shared.write() = init_display.clone();
                    emit(&evt_tx, &ctx, BackendEvent::DisplayUpdated(init_display.clone()));
                }
                let mut rep = fresh.report;
                // Shut down the temporary lighting actor spawned during probe_all() so no thread/HID handle leaks.
                fresh.lighting_actor.shutdown();
                if let Some(ref wf) = sys.wmi_fan {
                    rep.last_fan_table_payload = wf.last_written_payload();
                }
                emit(&evt_tx, &ctx, BackendEvent::ProbeRefreshed(Box::new(rep)));
                emit(&evt_tx, &ctx, BackendEvent::Info("Hardware probe refreshed".to_string()));
            }
            BackendCmd::TestThermalMode => {
                let res = run_thermal_self_test();
                emit(&evt_tx, &ctx, BackendEvent::DiagnosticResult(res));
            }
            BackendCmd::TestFanTable => {
                let curve = fan_engine.status().cpu_curve;
                let bound = sys.wmi_fan.as_ref().and_then(|w| w.bounds().first().cloned());
                let res = run_fan_self_test(curve, bound.as_ref());
                if let Some(ref wf) = sys.wmi_fan {
                    if let Some(bytes) = wf.last_written_payload() {
                        emit(&evt_tx, &ctx, BackendEvent::FanPayloadUpdated(bytes));
                    }
                }
                emit(&evt_tx, &ctx, BackendEvent::DiagnosticResult(res));
            }
            BackendCmd::TestFullSpeedPulse => {
                let fan = Arc::clone(&sys.fan);
                let tx_diag = evt_tx.clone();
                let ctx_diag = ctx.clone();
                let _ = std::thread::Builder::new()
                    .name("kestrel-diag-fullspeed".to_string())
                    .spawn(move || {
                        let res = run_full_speed_pulse_test(fan);
                        emit(&tx_diag, &ctx_diag, BackendEvent::DiagnosticResult(res));
                    });
            }
            BackendCmd::TestKeyboardHid => {
                let res = rt.block_on(sys.lighting_actor.run_cobalt_diagnostic());
                emit(&evt_tx, &ctx, BackendEvent::DiagnosticResult(res));
            }
            BackendCmd::SaveUpdaterConfig(cfg) => {
                match save_updater_config(&cfg) {
                    Ok(()) => {
                        *updater_cfg.write() = cfg.clone();
                        emit(&evt_tx, &ctx, BackendEvent::UpdaterConfigUpdated(cfg));
                    }
                    Err(e) => emit(&evt_tx, &ctx, BackendEvent::Error(e)),
                }
            }
            BackendCmd::CheckForUpdates => {
                emit(&evt_tx, &ctx, BackendEvent::UpdateStatusChanged(UpdateStatus::Checking));
                let tx_up = evt_tx.clone();
                let ctx_up = ctx.clone();
                let _ = std::thread::Builder::new()
                    .name("kestrel-updater-check".to_string())
                    .spawn(move || {
                        let next = match check_latest_release() {
                            Ok(st) => st,
                            Err(e) => UpdateStatus::Error(e),
                        };
                        emit(&tx_up, &ctx_up, BackendEvent::UpdateStatusChanged(next));
                    });
            }
            BackendCmd::InstallUpdate(rel) => {
                emit(
                    &evt_tx,
                    &ctx,
                    BackendEvent::UpdateStatusChanged(UpdateStatus::Downloading),
                );
                let tx_up = evt_tx.clone();
                let ctx_up = ctx.clone();
                let _ = std::thread::Builder::new()
                    .name("kestrel-updater-dl".to_string())
                    .spawn(move || match download_and_install(&rel) {
                        Ok(message) => {
                            emit(
                                &tx_up,
                                &ctx_up,
                                BackendEvent::UpdateStatusChanged(UpdateStatus::ReadyToRestart {
                                    message,
                                }),
                            );
                        }
                        Err(e) => {
                            emit(
                                &tx_up,
                                &ctx_up,
                                BackendEvent::UpdateStatusChanged(UpdateStatus::Error(e)),
                            );
                        }
                    });
            }
            BackendCmd::RestoreFansAndQuit(ack) => {
                if pending_lighting_save.take().is_some() {
                    let st = store_state.read();
                    let _ = save_lighting_store(&st);
                }
                fan_engine.stop();
                if let Some(ref wf) = white_fx_handle {
                    wf.shutdown();
                }
                sys.lighting_actor.shutdown();
                restore_bios_auto_blocking(&sys.fan);
                if let Some(done_tx) = ack {
                    let _ = done_tx.send(());
                }
                return;
            }
        }
    }

    fan_engine.stop();
    if let Some(ref wf) = white_fx_handle {
        wf.shutdown();
    }
    sys.lighting_actor.shutdown();
    restore_bios_auto_blocking(&sys.fan);
}

fn run_thermal_self_test() -> DiagnosticTestResult {
    let mut lines = Vec::new();
    let session = match ComWmiSession::connect(r"ROOT\WMI") {
        Ok(s) => s,
        Err(e) => {
            lines.push(format!("ConnectServer(ROOT\\WMI) FAILED: {e}"));
            return DiagnosticTestResult {
                test_name: "Thermal Mode (Read + Cycle)".to_string(),
                ok: false,
                summary: e.to_string(),
                lines,
                timestamp: Utc::now(),
            };
        }
    };
    let (relpath, before) = match session.exec_out_u32("LENOVO_GAMEZONE_DATA", "GetSmartFanMode", "Data") {
        Ok(v) => v,
        Err(e) => {
            lines.push(format!("GetSmartFanMode FAILED: {e}"));
            return DiagnosticTestResult {
                test_name: "Thermal Mode (Read + Cycle)".to_string(),
                ok: false,
                summary: format!("GetSmartFanMode failed: {e}"),
                lines,
                timestamp: Utc::now(),
            };
        }
    };
    lines.push(format!("__RELPATH: {relpath}"));
    lines.push(format!("GetSmartFanMode (before): {before}"));
    let target = if before == 1 { 2 } else { 1 };
    if let Err(e) = session.exec_in_u32("LENOVO_GAMEZONE_DATA", "SetSmartFanMode", "Data", target) {
        lines.push(format!("SetSmartFanMode({target}) FAILED: {e}"));
        return DiagnosticTestResult {
            test_name: "Thermal Mode (Read + Cycle)".to_string(),
            ok: false,
            summary: format!("SetSmartFanMode failed: {e}"),
            lines,
            timestamp: Utc::now(),
        };
    }
    let after = session
        .exec_out_u32("LENOVO_GAMEZONE_DATA", "GetSmartFanMode", "Data")
        .map(|(_, v)| v)
        .unwrap_or(0);
    lines.push(format!("GetSmartFanMode (read-back): {after}"));
    let _ = session.exec_in_u32("LENOVO_GAMEZONE_DATA", "SetSmartFanMode", "Data", before);
    let ok = after == target;
    DiagnosticTestResult {
        test_name: "Thermal Mode (Read + Cycle)".to_string(),
        ok,
        summary: if ok {
            format!("Ok — verified {before} -> {target} -> restored {before}")
        } else {
            format!("Read-back mismatch: expected {target}, got {after}")
        },
        lines,
        timestamp: Utc::now(),
    }
}

fn run_fan_self_test(
    curve: FanCurve,
    bound: Option<&hw_wmi::FanTableBounds>,
) -> DiagnosticTestResult {
    let mut lines = Vec::new();
    let session = match ComWmiSession::connect(r"ROOT\WMI") {
        Ok(s) => s,
        Err(e) => {
            lines.push(format!("ConnectServer FAILED: {e}"));
            return DiagnosticTestResult {
                test_name: "Fan Table Read/Write".to_string(),
                ok: false,
                summary: e.to_string(),
                lines,
                timestamp: Utc::now(),
            };
        }
    };
    match session.query_fan_table_bounds() {
        Ok(bounds) => {
            lines.push(format!("LENOVO_FAN_TABLE_DATA rows: {}", bounds.len()));
            for b in bounds.iter().take(4) {
                lines.push(format!(
                    "  Fan={} Sensor={} Mode={} Temp=[{:?}..{:?}] Speed=[{:?}..{:?}] MaxRPM={:?}",
                    b.fan_id, b.sensor_id, b.mode, b.min_temp_c, b.max_temp_c, b.min_fan_speed, b.max_fan_speed, b.current_max_rpm.or(b.default_max_rpm)
                ));
            }
        }
        Err(e) => lines.push(format!("LENOVO_FAN_TABLE_DATA warning: {e}")),
    }
    let f1 = hw_wmi::methods::other_method_get_feature(&session, hw_wmi::methods::OTHER_FEATURE_FAN1_RPM)
        .ok()
        .map(|(_, p, v)| format!("{v} ({p})"))
        .or_else(|| session.exec_out_u32("LENOVO_GAMEZONE_DATA", "GetFan1Speed", "Data").ok().map(|(_, v)| v.to_string()))
        .unwrap_or_else(|| "ERR".to_string());
    let f2 = hw_wmi::methods::other_method_get_feature(&session, hw_wmi::methods::OTHER_FEATURE_FAN2_RPM)
        .ok()
        .map(|(_, p, v)| format!("{v} ({p})"))
        .or_else(|| session.exec_out_u32("LENOVO_GAMEZONE_DATA", "GetFan2Speed", "Data").ok().map(|(_, v)| v.to_string()))
        .unwrap_or_else(|| "ERR".to_string());
    lines.push(format!("Raw RPM probes: Fan1={f1} | Fan2={f2}"));
    let payload = match build_lenovo_fan_table_from_bounds(&curve, bound) {
        Ok(p) => p,
        Err(e) => {
            return DiagnosticTestResult {
                test_name: "Fan Table Read/Write".to_string(),
                ok: false,
                summary: e.to_string(),
                lines,
                timestamp: Utc::now(),
            };
        }
    };
    lines.push(format!("64B Fan_Set_Table payload[0..26]: {:02X?}", &payload[..26]));
    match session.exec_in_bytes("LENOVO_FAN_METHOD", "Fan_Set_Table", "FanTable", &payload) {
        Ok(relpath) => {
            lines.push(format!("Fan_Set_Table on {relpath}: HRESULT 0x00000000"));
            DiagnosticTestResult {
                test_name: "Fan Table Read/Write".to_string(),
                ok: true,
                summary: format!("Ok — Fan1={f1}, Fan2={f2}, Fan_Set_Table accepted"),
                lines,
                timestamp: Utc::now(),
            }
        }
        Err(e) => {
            lines.push(format!("Fan_Set_Table FAILED: {e}"));
            DiagnosticTestResult {
                test_name: "Fan Table Read/Write".to_string(),
                ok: false,
                summary: format!("Fan_Set_Table failed: {e}"),
                lines,
                timestamp: Utc::now(),
            }
        }
    }
}

fn run_full_speed_pulse_test(fan: Arc<dyn FanController>) -> DiagnosticTestResult {
    let mut lines = Vec::new();
    let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_time().build() else {
        return DiagnosticTestResult {
            test_name: "Full Speed (3s Pulse)".to_string(),
            ok: false,
            summary: "Failed to build async runtime".to_string(),
            lines,
            timestamp: Utc::now(),
        };
    };
    match rt.block_on(fan.set_full_speed(true)) {
        Ok(()) => {
            lines.push("Engaged Full Fan Speed = 1".to_string());
            std::thread::sleep(Duration::from_secs(3));
            let off_res = rt.block_on(fan.set_full_speed(false));
            lines.push(format!("Restored Full Fan Speed = 0 ({off_res:?})"));
            DiagnosticTestResult {
                test_name: "Full Speed (3s Pulse)".to_string(),
                ok: off_res.is_ok(),
                summary: "Pulsed 100% fan speed for 3s and restored".to_string(),
                lines,
                timestamp: Utc::now(),
            }
        }
        Err(e) => {
            lines.push(format!("set_full_speed(true) FAILED: {e}"));
            DiagnosticTestResult {
                test_name: "Full Speed (3s Pulse)".to_string(),
                ok: false,
                summary: format!("Full Speed rejected: {e}"),
                lines,
                timestamp: Utc::now(),
            }
        }
    }
}
