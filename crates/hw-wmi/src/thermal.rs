use async_trait::async_trait;
use hw_core::{HwError, HwResult, ThermalMode, ThermalProvider};

pub struct WmiThermalProvider {
    supported: bool,
}

impl WmiThermalProvider {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl ThermalProvider for WmiThermalProvider {
    fn backend_name(&self) -> &'static str {
        "WMI COM (LENOVO_GAMEZONE_DATA)"
    }

    fn is_supported(&self) -> bool {
        self.supported
    }

    async fn get_mode(&self) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "WMI Smart Fan Mode",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(|| {
                let session = crate::methods::connect_com_lenovo()?;
                let raw = crate::methods::gamezone_call_out_u32(&session, "GetSmartFanMode")?;
                ThermalMode::from_wmi_code(raw).ok_or_else(|| HwError::Wmi {
                    context: "GetSmartFanMode".to_string(),
                    message: format!("unknown smart fan mode code {raw}"),
                })
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "get_mode join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_mode(&self, mode: ThermalMode) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "WMI Smart Fan Mode",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                let before_raw =
                    crate::methods::gamezone_call_out_u32(&session, "GetSmartFanMode").ok();
                let target_code = mode.to_wmi_code();
                // Skip redundant WMI writes when the EC is already in the target mode so the
                // firmware does not reload its fan table and briefly dip fan RPM.
                if before_raw == Some(target_code) {
                    return Ok(mode);
                }
                crate::methods::gamezone_call_in_u32(&session, "SetSmartFanMode", target_code)?;

                // Mandatory read-back verification after thermal mode write.
                let read_back_code =
                    crate::methods::gamezone_call_out_u32(&session, "GetSmartFanMode")?;
                let actual = ThermalMode::from_wmi_code(read_back_code).ok_or_else(|| {
                    HwError::VerificationFailed {
                        target: "SmartFanMode".to_string(),
                        expected: format!("{} ({target_code})", mode.label()),
                        actual: read_back_code.to_string(),
                    }
                })?;

                if actual != mode {
                    if matches!(mode, ThermalMode::Performance | ThermalMode::Custom) {
                        return Err(HwError::Wmi {
                            context: format!("SetSmartFanMode({target_code})"),
                            message: format!(
                                "Firmware rejected mode switch — connect AC adapter for Performance/Custom mode (previous={before_raw:?}, read-back={} [{read_back_code}])",
                                actual.label()
                            ),
                        });
                    }
                    return Err(HwError::VerificationFailed {
                        target: "SmartFanMode".to_string(),
                        expected: mode.label().to_string(),
                        actual: actual.label().to_string(),
                    });
                }

                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_mode join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
}
