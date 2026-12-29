//! Universal Lenovo `ROOT\WMI` hardware probing, GameZone COM `ExecMethod` thermal &
//! fan tables, Consumer ITS (`LENOVO_INTELLIGENT_OP_MODE`), ThinkPad BIOS settings
//! (`Lenovo_BiosSetting` / `Lenovo_SetBiosSetting` / `Lenovo_SaveBiosSettings`),
//! DXGI GPU topology, dynamic `nvml.dll` fallback, and async WMI event listeners.

pub mod battery;
pub mod com_wmi;
pub mod display;
pub mod events;
pub mod fan;
pub mod gpu_topology;
pub mod its;
pub mod lib_util;
pub mod lighting;
pub mod methods;
pub mod nvapi;
pub mod nvml;
pub mod probe;
pub mod telemetry;
pub mod thinkpad;
pub mod thermal;

pub use battery::WmiBatteryProvider;
pub use com_wmi::{ComWmiSession, FanTableBounds};
pub use display::{pack_gpu_mode, parse_dgpu_hwid, unpack_gpu_mode, validate_gpu_mode_request, WmiDisplayProvider};
pub use events::{
    is_fn_space_press, is_smart_key_press, spawn_fn_q_listener, spawn_utility_event_listener,
    FnQListenerHandle, UtilityListenerHandle, BUILTIN_FN_SPACE_CODES,
};
pub use fan::{
    build_lenovo_fan_table_from_bounds, build_lenovo_fan_table_payload, normalize_fan_rpm,
    WmiFanController,
};
pub use gpu_topology::probe_gpu_topology;
pub use its::WmiItsThermalProvider;
pub use lib_util::{
    read_acpi_thermal_zone_detailed, read_cpu_load_and_clock, read_perf_thermal_zone_detailed,
    spawn_brightness_watcher,
};
pub use lighting::WmiWhiteBacklightProvider;
pub use nvml::{
    apply_nvml_tuning, has_nvml, probe_nvml_tuning_caps, reset_nvml_tuning, sample_nvml_detailed,
    sample_nvml_gpu, NvmlStatus,
};
pub use probe::{probe_smbios, probe_wmi_capabilities, WmiProbeResult};
pub use telemetry::{TelemetryCapabilities, WmiTelemetrySource};
#[cfg(windows)]
pub use telemetry::sample_telemetry_sync;
pub use thinkpad::ThinkPadBiosProvider;
pub use thermal::WmiThermalProvider;
