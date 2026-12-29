use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::fan::FanTier;
use crate::lighting::KeyboardLightTier;
use crate::thermal::ThermalMode;

/// Runtime Lenovo chassis family classified purely from SMBIOS strings for UX labeling
/// (never used to hardcode hardware capabilities — capabilities come strictly from probing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LenovoFamily {
    Legion,
    Loq,
    IdeaPad,
    Yoga,
    ThinkBook,
    ThinkPad,
    #[default]
    OtherLenovo,
    NonLenovo,
}

impl LenovoFamily {
    pub fn classify(manufacturer: &str, model: &str, system_family: &str, product_version: &str) -> Self {
        let mfg = manufacturer.to_ascii_uppercase();
        let combined = format!("{model} {system_family} {product_version}").to_ascii_uppercase();
        let is_lenovo_hint = mfg.contains("LENOVO")
            || combined.contains("LENOVO")
            || combined.contains("THINK")
            || combined.contains("LEGION")
            || combined.contains("IDEAPAD")
            || combined.contains("LOQ")
            || combined.contains("YOGA");
        if !is_lenovo_hint {
            return Self::NonLenovo;
        }
        if combined.contains("LEGION") {
            Self::Legion
        } else if combined.contains("LOQ") {
            Self::Loq
        } else if combined.contains("THINKPAD") {
            Self::ThinkPad
        } else if combined.contains("THINKBOOK") {
            Self::ThinkBook
        } else if combined.contains("YOGA") {
            Self::Yoga
        } else if combined.contains("IDEAPAD")
            || combined.contains("FLEX")
            || combined.contains("SLIM")
            || combined.contains("V14")
            || combined.contains("V15")
            || combined.contains("V16")
            || combined.contains("V17")
            || combined.contains("XIAOXIN")
        {
            Self::IdeaPad
        } else {
            Self::OtherLenovo
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Legion => "Legion",
            Self::Loq => "LOQ",
            Self::IdeaPad => "IdeaPad",
            Self::Yoga => "Yoga",
            Self::ThinkBook => "ThinkBook",
            Self::ThinkPad => "ThinkPad",
            Self::OtherLenovo => "Lenovo",
            Self::NonLenovo => "PC",
        }
    }
}

/// Active thermal control tier determined dynamically via runtime probing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThermalControlTier {
    /// Tier 1: `LENOVO_GAMEZONE_DATA` Smart Fan (Legion / LOQ / IdeaPad Gaming).
    GameZoneWmi,
    /// Tier 2a: `LENOVO_INTELLIGENT_OP_MODE` WMI (IdeaPad / Yoga / Slim / ThinkBook).
    IntelligentOpMode,
    /// Tier 2b: `\\.\EnergyDrv` thermal fallback.
    EnergyDrvIts,
    /// Tier 3: Universal Windows Power Overlay (`powrprof.dll`).
    #[default]
    WindowsPowerOverlay,
}

impl ThermalControlTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::GameZoneWmi => "GameZone WMI",
            Self::IntelligentOpMode => "ITS WMI",
            Self::EnergyDrvIts => "EnergyDrv ITS",
            Self::WindowsPowerOverlay => "Windows Power",
        }
    }

    /// Supported thermal modes + family-accurate UI labels.
    pub fn mode_options(self) -> Vec<(ThermalMode, &'static str)> {
        match self {
            Self::GameZoneWmi => vec![
                (ThermalMode::Quiet, "Quiet"),
                (ThermalMode::Balanced, "Balanced"),
                (ThermalMode::Performance, "Performance"),
                (ThermalMode::Custom, "Custom"),
            ],
            Self::IntelligentOpMode | Self::EnergyDrvIts => vec![
                (ThermalMode::Quiet, "Battery Saving"),
                (ThermalMode::Balanced, "Intelligent Cooling"),
                (ThermalMode::Performance, "Extreme Performance"),
            ],
            Self::WindowsPowerOverlay => vec![
                (ThermalMode::Quiet, "Best Efficiency"),
                (ThermalMode::Balanced, "Balanced"),
                (ThermalMode::Performance, "Best Performance"),
            ],
        }
    }

    pub fn mode_label(self, mode: ThermalMode) -> &'static str {
        self.mode_options()
            .into_iter()
            .find(|(m, _)| *m == mode)
            .map(|(_, l)| l)
            .unwrap_or(mode.label())
    }
}

/// Runtime SMBIOS metadata read from `ROOT\CIMV2`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SmbiosInfo {
    pub manufacturer: String,
    pub model: String,
    pub mtm: String,
    pub system_family: String,
    pub product_version: String,
    pub bios_version: String,
    pub bios_release_date: Option<String>,
    pub is_lenovo: bool,
    pub family: LenovoFamily,
}

/// DXGI adapter metadata enumerated at startup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuAdapterInfo {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub dedicated_vram_mb: u64,
    pub is_discrete: bool,
}

/// Detected GPU topology (never hardcoded).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuTopology {
    pub adapters: Vec<GpuAdapterInfo>,
    pub has_discrete_gpu: bool,
    pub discrete_gpu_name: Option<String>,
    pub integrated_gpu_name: Option<String>,
    pub has_nvidia_nvml: bool,
}

/// Real internal display refresh rates enumerated via `EnumDisplaySettingsW`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayCapabilities {
    pub current_hz: Option<u32>,
    pub available_hz: Vec<u32>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WmiClassStatus {
    pub namespace: String,
    pub class_name: String,
    pub present: bool,
    pub method_count: usize,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyDrvStatus {
    pub device_path: String,
    pub reachable: bool,
    pub conservation_supported: bool,
    pub rapid_charge_supported: bool,
    pub always_on_usb_supported: bool,
    pub fn_lock_supported: bool,
    pub white_backlight_supported: bool,
    pub fan_fallback_supported: bool,
    pub error: Option<String>,
}

impl Default for EnergyDrvStatus {
    fn default() -> Self {
        Self {
            device_path: r"\\.\EnergyDrv".to_string(),
            reachable: false,
            conservation_supported: false,
            rapid_charge_supported: false,
            always_on_usb_supported: false,
            fn_lock_supported: false,
            white_backlight_supported: false,
            fan_fallback_supported: false,
            error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HidControllerInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    pub path: String,
    pub product_string: Option<String>,
    pub detected_tier: KeyboardLightTier,
    pub feature_report_len: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EcTierStatus {
    pub pawnio_present: bool,
    pub driver_path: String,
    pub driver_version: Option<String>,
    pub matched_profile_id: Option<String>,
    pub profile_verified: bool,
    pub write_enabled: bool,
    pub thinkpad_0x2f_mode: bool,
    pub notes: Option<String>,
}

/// Active backend badges displayed in the titlebar status pill.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackendStatus {
    pub wmi_gamezone_active: bool,
    pub wmi_thinkpad_active: bool,
    pub wmi_its_active: bool,
    pub energydrv_active: bool,
    pub hid_active: bool,
    pub pawnio_active: bool,
    pub win32_battery_active: bool,
    pub power_overlay_active: bool,
    pub is_elevated: bool,
    pub active_thermal_tier: ThermalControlTier,
    pub active_fan_tier: FanTier,
    pub active_lighting_tier: KeyboardLightTier,
    pub status_summary: String,
}

impl BackendStatus {
    /// Builds concise titlebar capability badge, e.g.:
    /// `LOQ • WMI • 4-Zone HID`, `ThinkPad • WMI • Battery`, or `IdeaPad • EnergyDrv`.
    pub fn build_summary(&self, family: LenovoFamily) -> String {
        let mut parts = vec![family.label().to_string()];
        if self.wmi_gamezone_active || self.wmi_thinkpad_active || self.wmi_its_active {
            parts.push("WMI".to_string());
        }
        if self.energydrv_active {
            parts.push("EnergyDrv".to_string());
        }
        if self.pawnio_active {
            parts.push("PawnIO".to_string());
        }
        match self.active_lighting_tier {
            KeyboardLightTier::PerKeySpectrum => parts.push("Spectrum HID".to_string()),
            KeyboardLightTier::FourZoneRgb => parts.push("4-Zone HID".to_string()),
            KeyboardLightTier::LampArray24 => parts.push("LampArray".to_string()),
            KeyboardLightTier::WhiteBacklight => parts.push("White KB".to_string()),
            KeyboardLightTier::Unavailable => {
                if self.win32_battery_active && parts.len() <= 2 {
                    parts.push("Battery".to_string());
                }
            }
        }
        if !self.is_elevated {
            format!("{} (No Admin)", parts.join(" \u{2022} "))
        } else {
            parts.join(" \u{2022} ")
        }
    }
}

/// Complete capability matrix computed at runtime via probing (zero model hardcoding).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HardwareCapabilities {
    pub thermal_control_tier: ThermalControlTier,
    pub thermal_mode_control: bool,
    pub thermal_mode_events: bool,
    pub utility_events: bool,
    pub fan_control_tier: FanTier,
    pub fan_curve_editable: bool,
    pub fan_rpm_readable: bool,
    pub fan_full_speed_supported: bool,
    pub fan_count: u8,
    pub lighting_tier: KeyboardLightTier,
    pub lighting_zone_count: u8,
    pub conservation_mode: bool,
    pub rapid_charge: bool,
    pub thinkpad_charge_thresholds: bool,
    pub always_on_usb: bool,
    pub flip_to_boot: bool,
    pub fn_lock: bool,
    pub fn_ctrl_swap: bool,
    pub win_key_lock: bool,
    pub touchpad_lock: bool,
    pub gpu_mode_switch: bool,
    pub igpu_mode_switch: bool,
    pub overdrive: bool,
    pub gsync_switch: bool,
    pub refresh_rate_control: bool,
    pub has_discrete_gpu: bool,
    #[serde(default)]
    pub gpu_nvml_available: bool,
    #[serde(default)]
    pub gpu_tuning_supported: bool,
    pub win32_battery_present: bool,
    pub unsupported_reasons: Vec<FeatureNotice>,
}

/// Central universal hardware probe struct populated once at startup.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceCapabilities {
    pub smbios: SmbiosInfo,
    pub wmi_gamezone: bool,
    pub wmi_thinkpad: bool,
    pub wmi_its: bool,
    pub energy_drv: bool,
    pub pawnio_ec: bool,
    pub lighting_tier: KeyboardLightTier,
    pub display_modes: DisplayCapabilities,
    pub gpu_topology: GpuTopology,
    pub backend_status: BackendStatus,
    pub features: HardwareCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureNotice {
    pub feature: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeLogEntry {
    pub timestamp: DateTime<Utc>,
    pub subsystem: String,
    pub level: String,
    pub message: String,
}

/// Structured results returned by Diagnostics Live Hardware Self-Tests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticTestResult {
    pub test_name: String,
    pub ok: bool,
    pub summary: String,
    pub lines: Vec<String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WmiMethodInfo {
    pub class_name: String,
    pub method_name: String,
    pub in_params: Vec<String>,
    pub out_params: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FanTableInspectorRow {
    pub fan_id: u32,
    pub sensor_id: u32,
    pub mode: u32,
    pub min_temp_c: Option<u32>,
    pub max_temp_c: Option<u32>,
    pub min_fan_speed: Option<u32>,
    pub max_fan_speed: Option<u32>,
    pub max_rpm: Option<u32>,
    pub fan_steps: Vec<u16>,
    pub temp_steps: Vec<u16>,
}

/// Full diagnostic snapshot returned to the Diagnostics view.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProbeReport {
    pub device: DeviceCapabilities,
    pub wmi_classes: Vec<WmiClassStatus>,
    #[serde(default)]
    pub wmi_methods: Vec<WmiMethodInfo>,
    #[serde(default)]
    pub fan_table_rows: Vec<FanTableInspectorRow>,
    #[serde(default)]
    pub last_fan_table_payload: Option<Vec<u8>>,
    pub energydrv: EnergyDrvStatus,
    pub hid_controllers: Vec<HidControllerInfo>,
    pub ec_status: EcTierStatus,
    pub probe_logs: Vec<ProbeLogEntry>,
    pub probed_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_lenovo_laptop_families_accurately() {
        assert_eq!(
            LenovoFamily::classify("LENOVO", "82WM", "Legion Pro 5 16ARX8", "Legion Pro 5"),
            LenovoFamily::Legion
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "83E1", "Legion Go 8APU1", "Legion Go"),
            LenovoFamily::Legion
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "83DV", "LOQ 15IRX9", "LOQ 15IRX9"),
            LenovoFamily::Loq
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "21KC", "ThinkPad X1 Carbon Gen 12", "ThinkPad X1"),
            LenovoFamily::ThinkPad
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "21LE", "ThinkBook 14 G6 IRL", "ThinkBook 14"),
            LenovoFamily::ThinkBook
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "83B1", "Yoga Pro 7 14IRH8", "Yoga Slim 7"),
            LenovoFamily::Yoga
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "82SB", "IdeaPad Gaming 3 15ARH7", "IdeaPad"),
            LenovoFamily::IdeaPad
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "82XX", "Flex 5 14ABR8", "IdeaPad Flex 5"),
            LenovoFamily::IdeaPad
        );
        assert_eq!(
            LenovoFamily::classify("LENOVO", "82TT", "Lenovo V15 G3 IAP", "V15"),
            LenovoFamily::IdeaPad
        );
        assert_eq!(
            LenovoFamily::classify("Dell Inc.", "XPS 15", "XPS", "XPS 15 9530"),
            LenovoFamily::NonLenovo
        );
    }
}
