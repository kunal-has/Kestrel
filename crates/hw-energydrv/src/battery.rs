use async_trait::async_trait;
use hw_core::{BatteryProvider, ChargeMode, EnergyDrvStatus, HwError, HwResult};

use crate::ioctl::{
    EnergyDrvDevice, GBMD_BIT_CONSERVATION, GBMD_BIT_RAPID_CHARGE, GBMD_QUERY,
    HALS_BIT_ALWAYS_ON_USB, HALS_BIT_FN_LOCK, HALS_QUERY, IOCTL_BATTERY_CHARGE_MODE,
    IOCTL_SYSTEM_SETTINGS, SALS_FN_LOCK_OFF, SALS_FN_LOCK_ON, SALS_USB_CHARGING_OFF,
    SALS_USB_CHARGING_ON, SBMC_CONSERVATION_OFF, SBMC_CONSERVATION_ON, SBMC_RAPID_CHARGE_OFF,
    SBMC_RAPID_CHARGE_ON,
};

pub struct EnergyDrvBatteryProvider {
    status: EnergyDrvStatus,
}

impl EnergyDrvBatteryProvider {
    pub fn new(status: EnergyDrvStatus) -> Self {
        Self { status }
    }
}

#[async_trait]
impl BatteryProvider for EnergyDrvBatteryProvider {
    fn backend_name(&self) -> &'static str {
        "EnergyDrv (AcpiVpc.sys)"
    }

    fn supports_conservation(&self) -> bool {
        self.status.conservation_supported
    }

    fn supports_rapid_charge(&self) -> bool {
        self.status.rapid_charge_supported
    }

    fn supports_always_on_usb(&self) -> bool {
        self.status.always_on_usb_supported
    }

    fn supports_fn_lock(&self) -> bool {
        self.status.fn_lock_supported
    }

    async fn get_charge_mode(&self) -> HwResult<ChargeMode> {
        if !self.status.conservation_supported && !self.status.rapid_charge_supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv charge mode",
            });
        }

        tokio::task::spawn_blocking(|| {
            let dev = EnergyDrvDevice::open()?;
            let bits = dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, GBMD_QUERY)?;
            if bits & GBMD_BIT_CONSERVATION != 0 {
                Ok(ChargeMode::Conservation)
            } else if bits & GBMD_BIT_RAPID_CHARGE != 0 {
                Ok(ChargeMode::RapidCharge)
            } else {
                Ok(ChargeMode::Normal)
            }
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn set_charge_mode(&self, mode: ChargeMode) -> HwResult<ChargeMode> {
        if !self.status.conservation_supported && !self.status.rapid_charge_supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv charge mode",
            });
        }

        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            // Conservation Mode and Rapid Charge are mutually exclusive per firmware contract.
            match mode {
                ChargeMode::Normal => {
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_CONSERVATION_OFF)?;
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_RAPID_CHARGE_OFF)?;
                }
                ChargeMode::Conservation => {
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_RAPID_CHARGE_OFF)?;
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_CONSERVATION_ON)?;
                }
                ChargeMode::RapidCharge => {
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_CONSERVATION_OFF)?;
                    dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, SBMC_RAPID_CHARGE_ON)?;
                }
            }

            // Read-back verification.
            let bits = dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, GBMD_QUERY)?;
            let actual = if bits & GBMD_BIT_CONSERVATION != 0 {
                ChargeMode::Conservation
            } else if bits & GBMD_BIT_RAPID_CHARGE != 0 {
                ChargeMode::RapidCharge
            } else {
                ChargeMode::Normal
            };
            if actual != mode {
                return Err(HwError::VerificationFailed {
                    target: "BatteryChargeMode".to_string(),
                    expected: mode.label().to_string(),
                    actual: actual.label().to_string(),
                });
            }
            Ok(actual)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn get_always_on_usb(&self) -> HwResult<bool> {
        if !self.status.always_on_usb_supported {
            return Err(HwError::Unsupported {
                feature: "Always-On USB",
            });
        }
        tokio::task::spawn_blocking(|| {
            let dev = EnergyDrvDevice::open()?;
            let bits = dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, HALS_QUERY)?;
            Ok(bits & HALS_BIT_ALWAYS_ON_USB != 0)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn set_always_on_usb(&self, enabled: bool) -> HwResult<bool> {
        if !self.status.always_on_usb_supported {
            return Err(HwError::Unsupported {
                feature: "Always-On USB",
            });
        }
        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            let cmd = if enabled {
                SALS_USB_CHARGING_ON
            } else {
                SALS_USB_CHARGING_OFF
            };
            dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, cmd)?;
            let bits = dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, HALS_QUERY)?;
            Ok(bits & HALS_BIT_ALWAYS_ON_USB != 0)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn get_fn_lock(&self) -> HwResult<bool> {
        if !self.status.fn_lock_supported {
            return Err(HwError::Unsupported {
                feature: "Fn Lock",
            });
        }
        tokio::task::spawn_blocking(|| {
            let dev = EnergyDrvDevice::open()?;
            let bits = dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, HALS_QUERY)?;
            Ok(bits & HALS_BIT_FN_LOCK != 0)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn set_fn_lock(&self, enabled: bool) -> HwResult<bool> {
        if !self.status.fn_lock_supported {
            return Err(HwError::Unsupported {
                feature: "Fn Lock",
            });
        }
        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            let cmd = if enabled {
                SALS_FN_LOCK_ON
            } else {
                SALS_FN_LOCK_OFF
            };
            dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, cmd)?;
            let bits = dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, HALS_QUERY)?;
            Ok(bits & HALS_BIT_FN_LOCK != 0)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }
}
