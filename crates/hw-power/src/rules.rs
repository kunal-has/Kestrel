//! Optional AC / Battery automation rules persisted in `%APPDATA%\Kestrel\power-rules.json`.
//! ALL rules default to OFF so nothing overrides user preferences silently.

use std::fs;
use std::path::PathBuf;

use hw_core::{SmartKeyAction, ThermalMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerProfileRule {
    pub thermal_mode: ThermalMode,
    pub refresh_rate_hz: Option<u32>,
    pub keyboard_backlight_off: bool,
    pub overdrive_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerRules {
    pub enabled: bool,
    pub on_ac: PowerProfileRule,
    pub on_battery: PowerProfileRule,
}

impl Default for PowerRules {
    fn default() -> Self {
        Self {
            enabled: false,
            on_ac: PowerProfileRule {
                thermal_mode: ThermalMode::Balanced,
                refresh_rate_hz: None,
                keyboard_backlight_off: false,
                overdrive_enabled: None,
            },
            on_battery: PowerProfileRule {
                thermal_mode: ThermalMode::Quiet,
                refresh_rate_hz: None,
                keyboard_backlight_off: false,
                overdrive_enabled: None,
            },
        }
    }
}

fn rules_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("power-rules.json"))
}

pub fn load_power_rules() -> PowerRules {
    let Some(path) = rules_path() else {
        return PowerRules::default();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_power_rules(rules: &PowerRules) -> Result<(), String> {
    let Some(path) = rules_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(rules).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

fn smart_key_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Kestrel").join("smart-key.json"))
}

pub fn load_smart_key_action() -> SmartKeyAction {
    let Some(path) = smart_key_path() else {
        return SmartKeyAction::ToggleWindow;
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_smart_key_action(action: SmartKeyAction) -> Result<(), String> {
    let Some(path) = smart_key_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&action).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}
