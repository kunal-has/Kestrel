//! Tier-2 consumer Lenovo ITS thermal mode provider via `\\.\EnergyDrv`.
//! Maps `Battery Saving` (`Quiet`) / `Intelligent Cooling` (`Balanced`) / `Extreme Performance` (`Performance`).

use async_trait::async_trait;
use hw_core::{HwError, HwResult, ThermalMode, ThermalProvider};

use crate::ioctl::{EnergyDrvDevice, IOCTL_THERMAL_FALLBACK};

pub struct EnergyDrvThermalProvider {
    supported: bool,
}

impl EnergyDrvThermalProvider {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl ThermalProvider for EnergyDrvThermalProvider {
    fn backend_name(&self) -> &'static str {
        "EnergyDrv ITS (\\.\u{200b}\\EnergyDrv)"
    }

    fn is_supported(&self) -> bool {
        self.supported
    }

    async fn get_mode(&self) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv ITS thermal mode",
            });
        }
        tokio::task::spawn_blocking(|| {
            let dev = EnergyDrvDevice::open()?;
            let raw = dev.ioctl_u32(IOCTL_THERMAL_FALLBACK, 0xFF)?;
            Ok(match raw & 0x03 {
                2 => ThermalMode::Quiet,
                1 => ThermalMode::Performance,
                _ => ThermalMode::Balanced,
            })
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn set_mode(&self, mode: ThermalMode) -> HwResult<ThermalMode> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv ITS thermal mode",
            });
        }
        let code = match mode {
            ThermalMode::Quiet => 2u32,
            ThermalMode::Balanced => 0u32,
            ThermalMode::Performance | ThermalMode::Custom => 1u32,
        };
        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            dev.ioctl_u32(IOCTL_THERMAL_FALLBACK, code)?;
            Ok(match code {
                2 => ThermalMode::Quiet,
                1 => ThermalMode::Performance,
                _ => ThermalMode::Balanced,
            })
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }
}
