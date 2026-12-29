use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::HwResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChargeMode {
    #[default]
    Normal,
    Conservation,
    RapidCharge,
}

impl ChargeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Conservation => "Conservation (75-80%)",
            Self::RapidCharge => "Rapid Charge",
        }
    }
}

/// ThinkPad battery charge threshold range (`Start %` .. `Stop %`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThinkPadChargeThresholds {
    pub start_pct: u8,
    pub stop_pct: u8,
}

impl Default for ThinkPadChargeThresholds {
    fn default() -> Self {
        Self {
            start_pct: 40,
            stop_pct: 80,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryTelemetry {
    pub present: bool,
    pub charge_pct: Option<u8>,
    pub ac_connected: bool,
    pub charging: bool,
    /// Positive when charging, negative when discharging, in Watts.
    pub charge_rate_watts: Option<f32>,
    pub design_capacity_mwh: Option<u32>,
    pub full_charge_capacity_mwh: Option<u32>,
    pub health_pct: Option<f32>,
    pub wear_level_pct: Option<f32>,
    pub cycle_count: Option<u32>,
    pub cell_temp_c: Option<f32>,
    pub voltage_mv: Option<u32>,
    pub estimated_minutes_remaining: Option<u32>,
    pub manufacturer: Option<String>,
    pub device_name: Option<String>,
    pub charge_mode: ChargeMode,
    pub thinkpad_thresholds: Option<ThinkPadChargeThresholds>,
    pub always_on_usb: Option<bool>,
    pub fn_lock: Option<bool>,
    pub flip_to_boot: Option<bool>,
}

#[async_trait]
pub trait BatteryProvider: Send + Sync {
    fn backend_name(&self) -> &'static str;
    fn supports_conservation(&self) -> bool;
    fn supports_rapid_charge(&self) -> bool;
    fn supports_thinkpad_thresholds(&self) -> bool {
        false
    }
    fn supports_always_on_usb(&self) -> bool;
    fn supports_fn_lock(&self) -> bool;
    fn supports_flip_to_boot(&self) -> bool {
        false
    }
    async fn get_charge_mode(&self) -> HwResult<ChargeMode>;
    async fn set_charge_mode(&self, mode: ChargeMode) -> HwResult<ChargeMode>;
    async fn get_always_on_usb(&self) -> HwResult<bool>;
    async fn set_always_on_usb(&self, enabled: bool) -> HwResult<bool>;
    async fn get_fn_lock(&self) -> HwResult<bool>;
    async fn set_fn_lock(&self, enabled: bool) -> HwResult<bool>;
    async fn get_flip_to_boot(&self) -> HwResult<bool> {
        Err(crate::error::HwError::Unsupported {
            feature: "Flip to Boot",
        })
    }
    async fn set_flip_to_boot(&self, _enabled: bool) -> HwResult<bool> {
        Err(crate::error::HwError::Unsupported {
            feature: "Flip to Boot",
        })
    }
    async fn get_thinkpad_thresholds(&self) -> HwResult<ThinkPadChargeThresholds> {
        Err(crate::error::HwError::Unsupported {
            feature: "ThinkPad battery thresholds",
        })
    }
    async fn set_thinkpad_thresholds(
        &self,
        _thresholds: ThinkPadChargeThresholds,
    ) -> HwResult<ThinkPadChargeThresholds> {
        Err(crate::error::HwError::Unsupported {
            feature: "ThinkPad battery thresholds",
        })
    }
}
