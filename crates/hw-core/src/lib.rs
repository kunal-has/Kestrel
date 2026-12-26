//! Core domain types, universal `DeviceCapabilities`, Lenovo family classification,
//! hardware traits, safety invariants, and zero-console process helpers.

pub mod battery;
pub mod capabilities;
pub mod display;
pub mod error;
pub mod fan;
pub mod lighting;
pub mod process;
pub mod telemetry;
pub mod thermal;
pub mod tuning;

pub use battery::{
    BatteryProvider, BatteryTelemetry, ChargeMode, ThinkPadChargeThresholds,
};
pub use capabilities::{
    BackendStatus, DeviceCapabilities, DiagnosticTestResult, DisplayCapabilities, EcTierStatus,
    EnergyDrvStatus, FanTableInspectorRow, FeatureNotice, GpuAdapterInfo, GpuTopology,
    HardwareCapabilities, HidControllerInfo, LenovoFamily, ProbeLogEntry, ProbeReport, SmbiosInfo,
    ThermalControlTier, WmiClassStatus, WmiMethodInfo,
};
pub use display::{DisplayConfig, DisplayHardwareProvider, GpuWorkingMode, ServiceStatus, ScheduledTaskStatus};
pub use error::{HwError, HwResult};
pub use fan::{
    FanChannel, FanController, FanCurve, FanCurveApplyResult, FanCurvePoint, FanMode, FanTier,
    MovingAverageFilter, SafetyPolicy, CPU_SAFETY_TEMP_C, CURVE_POINT_COUNT, DEFAULT_HYSTERESIS_C,
    GPU_SAFETY_TEMP_C, MAX_CURVE_TEMP_C, MIN_CURVE_TEMP_C,
};
pub use lighting::{
    builtin_presets, AudioDeviceInfo, BatteryLightAction, CaptureArea, ColorTheme, EffectKind,
    EffectParams, EngineSettings, EventOverlaySettings, HidPaceMode, KeyGroup,
    KeyboardLightProvider, KeyboardLightTier, LedCalibration, LightingAutomations, LightingEffect,
    LightingLiveFrame, LightingProfile, LightingState, LightingStore, MusicMode, NativeMode,
    ReactiveStyle, RgbColor, SmartTriggerSettings, SystemEventOverlayKind, ThermalSource,
    WaveDirection, WhiteBacklightLevel, WhiteEffectKind, WhiteEffectSettings,
};
pub use process::{silent_command, silent_system_command, system32_dir};
pub use telemetry::{RawSensorProbe, TelemetrySnapshot, TelemetrySource};
pub use thermal::{
    SmartKeyAction, ThermalMode, ThermalModeEvent, ThermalProvider, UtilityKeyEvent,
    WindowsPowerMode,
};
pub use tuning::{GpuTuningCaps, GpuTuningPreset, GpuTuningProfile};
