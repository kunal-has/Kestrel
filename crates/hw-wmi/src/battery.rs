//! Tier-2 WMI battery charge mode provider (`LENOVO_GAMEZONE_DATA::GetPowerChargeMode` /
//! `SetPowerChargeMode`) used automatically on Lenovo Legion / LOQ / IdeaPad Gaming laptops
//! when `\\.\EnergyDrv` (`AcpiVpc.sys`) is not installed or unreachable.

use async_trait::async_trait;
use hw_core::{BatteryProvider, ChargeMode, HwError, HwResult};

pub struct WmiBatteryProvider {
    supported: bool,
}

impl WmiBatteryProvider {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl BatteryProvider for WmiBatteryProvider {
    fn backend_name(&self) -> &'static str {
        "WMI GameZone (GetPowerChargeMode)"
    }

    fn supports_conservation(&self) -> bool {
        self.supported
    }

    fn supports_rapid_charge(&self) -> bool {
        self.supported
    }

    fn supports_always_on_usb(&self) -> bool {
        false
    }

    fn supports_fn_lock(&self) -> bool {
        false
    }

    async fn get_charge_mode(&self) -> HwResult<ChargeMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "WMI battery charge mode",
            });
        }
        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(|| {
                let session = crate::methods::connect_com_lenovo()?;
                let raw = crate::methods::gamezone_call_out_u32(&session, "GetPowerChargeMode")?;
                Ok(match raw {
                    1 => ChargeMode::Conservation,
                    2 => ChargeMode::RapidCharge,
                    _ => ChargeMode::Normal,
                })
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "WMI get_charge_mode join".to_string(),
                message: e.to_string(),
            })?
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_charge_mode(&self, mode: ChargeMode) -> HwResult<ChargeMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "WMI battery charge mode",
            });
        }
        #[cfg(windows)]
        {
            let target_code = match mode {
                ChargeMode::Normal => 0u32,
                ChargeMode::Conservation => 1u32,
                ChargeMode::RapidCharge => 2u32,
            };
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetPowerChargeMode",
                    target_code,
                )?;
                let raw = crate::methods::gamezone_call_out_u32(&session, "GetPowerChargeMode")?;
                let actual = match raw {
                    1 => ChargeMode::Conservation,
                    2 => ChargeMode::RapidCharge,
                    _ => ChargeMode::Normal,
                };
                if actual != mode {
                    return Err(HwError::VerificationFailed {
                        target: "PowerChargeMode".to_string(),
                        expected: mode.label().to_string(),
                        actual: actual.label().to_string(),
                    });
                }
                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "WMI set_charge_mode join".to_string(),
                message: e.to_string(),
            })?
        }
        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn get_always_on_usb(&self) -> HwResult<bool> {
        Err(HwError::Unsupported {
            feature: "Always-On USB via GameZone WMI",
        })
    }

    async fn set_always_on_usb(&self, _enabled: bool) -> HwResult<bool> {
        Err(HwError::Unsupported {
            feature: "Always-On USB via GameZone WMI",
        })
    }

    async fn get_fn_lock(&self) -> HwResult<bool> {
        Err(HwError::Unsupported {
            feature: "Fn Lock via GameZone WMI",
        })
    }

    async fn set_fn_lock(&self, _enabled: bool) -> HwResult<bool> {
        Err(HwError::Unsupported {
            feature: "Fn Lock via GameZone WMI",
        })
    }
}
