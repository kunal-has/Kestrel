use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::HwResult;

/// Canonical thermal modes mapped onto each laptop family's real backend labels:
/// - Gaming WMI (Legion / LOQ): `Quiet | Balanced | Performance | Custom`
/// - Consumer ITS / EnergyDrv (IdeaPad / Yoga / Slim / ThinkBook): `Battery Saving | Intelligent Cooling | Extreme Performance`
/// - ThinkPad / Universal Windows Power Overlay: `Best Power Efficiency | Balanced | Best Performance`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThermalMode {
    Quiet,
    Balanced,
    Performance,
    Custom,
}

impl ThermalMode {
    pub fn from_wmi_code(code: u32) -> Option<Self> {
        match code {
            1 => Some(Self::Quiet),
            2 => Some(Self::Balanced),
            3 => Some(Self::Performance),
            255 => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn to_wmi_code(self) -> u32 {
        match self {
            Self::Quiet => 1,
            Self::Balanced => 2,
            Self::Performance => 3,
            Self::Custom => 255,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Quiet => "Quiet",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
            Self::Custom => "Custom",
        }
    }

    pub fn accent_hex(self) -> &'static str {
        match self {
            Self::Quiet => "#3B82F6",
            Self::Balanced => "#E4E4E7",
            Self::Performance => "#EF4444",
            Self::Custom => "#F59E0B",
        }
    }

    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::Quiet => [0x3B, 0x82, 0xF6],
            Self::Balanced => [0xE4, 0xE4, 0xE7],
            Self::Performance => [0xEF, 0x44, 0x44],
            Self::Custom => [0xF5, 0x9E, 0x0B],
        }
    }
}

/// Universal Windows Power Overlay schemes (`powrprof.dll::PowerSetActiveOverlayScheme`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowsPowerMode {
    BestPowerEfficiency,
    Balanced,
    BestPerformance,
}

impl WindowsPowerMode {
    pub fn from_thermal(mode: ThermalMode) -> Self {
        match mode {
            ThermalMode::Quiet => Self::BestPowerEfficiency,
            ThermalMode::Balanced => Self::Balanced,
            ThermalMode::Performance | ThermalMode::Custom => Self::BestPerformance,
        }
    }

    pub fn to_thermal(self) -> ThermalMode {
        match self {
            Self::BestPowerEfficiency => ThermalMode::Quiet,
            Self::Balanced => ThermalMode::Balanced,
            Self::BestPerformance => ThermalMode::Performance,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BestPowerEfficiency => "Best Power Efficiency",
            Self::Balanced => "Balanced",
            Self::BestPerformance => "Best Performance",
        }
    }
}

/// Event emitted whenever `Fn + Q` (or software) changes the thermal mode.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalModeEvent {
    pub mode: ThermalMode,
    pub raw_code: u32,
    pub source: String,
    pub timestamp: DateTime<Utc>,
}

/// Raw event emitted by `ROOT\WMI::LENOVO_UTILITY_EVENT` or `LENOVO_GAMEZONE_KEY_EVENT`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UtilityKeyEvent {
    pub press_type_raw: u32,
    pub press_type_hex: String,
    pub matched_smart_key: bool,
    #[serde(default)]
    pub matched_fn_space: bool,
    #[serde(default)]
    pub detail: String,
    pub source: String,
    pub timestamp: DateTime<Utc>,
}

/// Configurable action triggered by the Lenovo `Fn + F9` Smart Key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SmartKeyAction {
    #[default]
    ToggleWindow,
    CycleThermalMode,
    Disabled,
}

impl SmartKeyAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::ToggleWindow => "Toggle App Window",
            Self::CycleThermalMode => "Cycle Thermal Mode",
            Self::Disabled => "Disabled",
        }
    }
}

#[async_trait]
pub trait ThermalProvider: Send + Sync {
    fn backend_name(&self) -> &'static str;
    fn is_supported(&self) -> bool;
    async fn get_mode(&self) -> HwResult<ThermalMode>;
    async fn set_mode(&self, mode: ThermalMode) -> HwResult<ThermalMode>;
}
