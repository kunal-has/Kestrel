//! ThinkPad WMI BIOS settings bridge (`Lenovo_BiosSetting`, `Lenovo_SetBiosSetting`,
//! `Lenovo_SaveBiosSettings` in `ROOT\WMI`). Dynamically records exact firmware key casing
//! across ThinkPad generations (T/X/X1/P/L/E/Z series) so writes never mismatch key names.

use std::collections::HashMap;
use std::sync::Arc;

use hw_core::{HwError, HwResult};
use parking_lot::RwLock;

#[derive(Debug, Clone, Default)]
pub struct ThinkPadBiosState {
    pub always_on_usb: Option<bool>,
    pub fn_ctrl_swap: Option<bool>,
    pub fn_lock: Option<bool>,
    pub flip_to_boot: Option<bool>,
    pub settings_map: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ThinkPadBiosProvider {
    available: bool,
    exact_keys: Arc<RwLock<HashMap<String, String>>>,
}

impl ThinkPadBiosProvider {
    pub fn new(available: bool) -> Self {
        Self {
            available,
            exact_keys: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn is_available(&self) -> bool {
        self.available
    }

    fn resolve_key(&self, candidates: &[&str], fallback: &str) -> String {
        let map = self.exact_keys.read();
        for &c in candidates {
            if let Some(exact) = map.get(c) {
                return exact.clone();
            }
        }
        fallback.to_string()
    }

    pub fn read_all(&self) -> HwResult<ThinkPadBiosState> {
        if !self.available {
            return Err(HwError::Unsupported {
                feature: "ThinkPad Lenovo_BiosSetting WMI",
            });
        }
        #[cfg(windows)]
        {
            use wmi::{Variant, WMIConnection};
            let con = WMIConnection::with_namespace_path(crate::probe::WMI_NAMESPACE_LENOVO)
                .map_err(|e| HwError::Wmi {
                    context: "connect ROOT\\WMI (ThinkPad)".to_string(),
                    message: e.to_string(),
                })?;
            let rows: Vec<HashMap<String, Variant>> = con
                .raw_query("SELECT CurrentSetting FROM Lenovo_BiosSetting")
                .map_err(|e| HwError::Wmi {
                    context: "query Lenovo_BiosSetting".to_string(),
                    message: e.to_string(),
                })?;

            let mut state = ThinkPadBiosState::default();
            let mut exact = self.exact_keys.write();
            exact.clear();
            for row in rows {
                if let Some(raw) = crate::probe::variant_to_string(row.get("CurrentSetting")) {
                    if let Some((k, v)) = raw.split_once(',') {
                        let key = k.trim().to_string();
                        let lower = key.to_ascii_lowercase();
                        let val = v.split(';').next().unwrap_or(v).trim().to_string();
                        exact.insert(lower.clone(), key);
                        state.settings_map.insert(lower, val);
                    }
                }
            }
            drop(exact);

            state.always_on_usb =
                parse_bool_setting(&state.settings_map, &["alwaysonusb", "chargeusb"]);
            state.fn_ctrl_swap =
                parse_bool_setting(&state.settings_map, &["fnctrlkeyswap", "swapfnandctrl"]);
            state.fn_lock = parse_bool_setting(&state.settings_map, &["fnstickykey", "fnlock"]);
            state.flip_to_boot = parse_bool_setting(&state.settings_map, &["fliptoboot"]);
            Ok(state)
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    pub fn set_bios_setting(&self, setting_name: &str, value: &str) -> HwResult<()> {
        if !self.available {
            return Err(HwError::Unsupported {
                feature: "ThinkPad Lenovo_SetBiosSetting",
            });
        }
        #[cfg(windows)]
        {
            let session = crate::methods::connect_com_lenovo()?;
            let spec = format!("{setting_name},{value};");
            let ret = session.exec_in_string(
                "Lenovo_SetBiosSetting",
                "SetBiosSetting",
                "parameter",
                &spec,
                "return",
            )?;
            if !ret.to_ascii_lowercase().contains("success") {
                return Err(HwError::Wmi {
                    context: format!("Lenovo_SetBiosSetting({spec})"),
                    message: format!("firmware returned '{ret}'"),
                });
            }
            let save_ret = session.exec_no_in_out_string(
                "Lenovo_SaveBiosSettings",
                "SaveBiosSettings",
                "return",
            )?;
            if !save_ret.to_ascii_lowercase().contains("success") {
                return Err(HwError::Wmi {
                    context: "Lenovo_SaveBiosSettings".to_string(),
                    message: format!("firmware returned '{save_ret}'"),
                });
            }
            Ok(())
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    pub fn set_always_on_usb(&self, enabled: bool) -> HwResult<bool> {
        let key = self.resolve_key(&["alwaysonusb", "chargeusb"], "AlwaysOnUSB");
        self.set_bios_setting(&key, if enabled { "Enable" } else { "Disable" })?;
        Ok(enabled)
    }

    pub fn set_fn_ctrl_swap(&self, enabled: bool) -> HwResult<bool> {
        let key = self.resolve_key(&["fnctrlkeyswap", "swapfnandctrl"], "FnCtrlKeySwap");
        self.set_bios_setting(&key, if enabled { "Enable" } else { "Disable" })?;
        Ok(enabled)
    }

    pub fn set_fn_lock(&self, enabled: bool) -> HwResult<bool> {
        let key = self.resolve_key(&["fnlock", "fnstickykey"], "FnStickyKey");
        self.set_bios_setting(&key, if enabled { "Enable" } else { "Disable" })?;
        Ok(enabled)
    }

    pub fn set_flip_to_boot(&self, enabled: bool) -> HwResult<bool> {
        let key = self.resolve_key(&["fliptoboot"], "FlipToBoot");
        self.set_bios_setting(&key, if enabled { "Enable" } else { "Disable" })?;
        Ok(enabled)
    }
}

#[cfg(windows)]
fn parse_bool_setting(map: &HashMap<String, String>, candidates: &[&str]) -> Option<bool> {
    for &c in candidates {
        if let Some(val) = map.get(c) {
            let up = val.to_ascii_uppercase();
            if up.starts_with("ENABL") || up == "ON" || up == "YES" {
                return Some(true);
            }
            if up.starts_with("DISABL") || up == "OFF" || up == "NO" {
                return Some(false);
            }
        }
    }
    None
}
