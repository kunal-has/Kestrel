//! Universal Win32 Battery Engine (SetupAPI + `IOCTL_BATTERY_*`),
//! Windows Power Overlay (`powrprof.dll::PowerSetActiveOverlayScheme`),
//! and optional AC/Battery automation rules.

pub mod battery_win32;
pub mod power_overlay;
pub mod rules;
pub mod thinkpad_charge;

pub use battery_win32::{is_ac_connected, query_win32_battery};
pub use power_overlay::{
    get_active_windows_power_mode, is_power_overlay_supported, set_windows_power_mode,
    WindowsPowerOverlayProvider,
};
pub use rules::{
    load_power_rules, load_smart_key_action, save_power_rules, save_smart_key_action,
    PowerProfileRule, PowerRules,
};
pub use thinkpad_charge::{
    probe_thinkpad_charge_thresholds, sanitize_thresholds, set_thinkpad_charge_thresholds,
};
