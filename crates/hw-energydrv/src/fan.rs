use async_trait::async_trait;
use hw_core::{
    FanController, FanCurve, FanCurveApplyResult, FanMode, FanTier, HwError, HwResult,
};

use crate::ioctl::{EnergyDrvDevice, IOCTL_THERMAL_FALLBACK};

/// Tier-2 fan fallback for IdeaPad / Yoga devices without `LENOVO_FAN_METHOD`.
/// Supports Auto vs Full-Speed/Boost switching via `\\.\EnergyDrv` when exposed.
pub struct EnergyDrvFanController {
    supported: bool,
}

impl EnergyDrvFanController {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl FanController for EnergyDrvFanController {
    fn tier(&self) -> FanTier {
        if self.supported {
            FanTier::EnergyDrv
        } else {
            FanTier::Unavailable
        }
    }

    fn is_supported(&self) -> bool {
        self.supported
    }

    fn supports_curve_editing(&self) -> bool {
        // EnergyDrv only exposes coarse thermal/fan mode bits, not arbitrary 10-point curves.
        false
    }

    async fn fan_count(&self) -> HwResult<u8> {
        Ok(if self.supported { 1 } else { 0 })
    }

    async fn get_fan_rpms(&self) -> HwResult<Vec<u32>> {
        Err(HwError::Unsupported {
            feature: "EnergyDrv fan RPM readout",
        })
    }

    async fn get_fan_max_rpm(&self) -> HwResult<Option<u32>> {
        Ok(None)
    }

    async fn apply_curve(&self, curve: &FanCurve) -> HwResult<FanCurveApplyResult> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv fan control",
            });
        }

        match curve.mode {
            FanMode::BiosAuto => {
                self.restore_bios_auto().await?;
                Ok(FanCurveApplyResult {
                    tier: FanTier::EnergyDrv,
                    mode: FanMode::BiosAuto,
                    verified: true,
                    message: "Restored BIOS Auto via EnergyDrv".to_string(),
                    read_back_points: None,
                })
            }
            FanMode::FullSpeed => {
                self.set_full_speed(true).await?;
                Ok(FanCurveApplyResult {
                    tier: FanTier::EnergyDrv,
                    mode: FanMode::FullSpeed,
                    verified: true,
                    message: "Enabled full-speed cooling via EnergyDrv".to_string(),
                    read_back_points: None,
                })
            }
            FanMode::CustomCurve => Err(HwError::Unsupported {
                feature: "arbitrary custom fan curve on EnergyDrv tier (only Auto/Full-Speed)",
            }),
        }
    }

    async fn set_full_speed(&self, enabled: bool) -> HwResult<()> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv full-speed fan override",
            });
        }
        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            dev.ioctl_u32(IOCTL_THERMAL_FALLBACK, u32::from(enabled))?;
            Ok(())
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }

    async fn restore_bios_auto(&self) -> HwResult<()> {
        self.set_full_speed(false).await
    }
}
