use async_trait::async_trait;
use hw_core::{
    FanController, FanCurve, FanCurveApplyResult, FanTier, HwError, HwResult,
};

/// Safe read-only fan controller used on fanless/locked ultrabooks without WMI fan tables,
/// `EnergyDrv`, or verified PawnIO EC profiles.
pub struct ReadOnlyFanController;

#[async_trait]
impl FanController for ReadOnlyFanController {
    fn tier(&self) -> FanTier {
        FanTier::Unavailable
    }

    fn is_supported(&self) -> bool {
        false
    }

    fn supports_curve_editing(&self) -> bool {
        false
    }

    fn supports_full_speed(&self) -> bool {
        false
    }

    async fn fan_count(&self) -> HwResult<u8> {
        Ok(0)
    }

    async fn get_fan_rpms(&self) -> HwResult<Vec<u32>> {
        Ok(Vec::new())
    }

    async fn get_fan_max_rpm(&self) -> HwResult<Option<u32>> {
        Ok(None)
    }

    async fn apply_curve(&self, _curve: &FanCurve) -> HwResult<FanCurveApplyResult> {
        Err(HwError::Unsupported {
            feature: "manual fan control (install PawnIO for EC override on non-WMI models)",
        })
    }

    async fn set_full_speed(&self, _enabled: bool) -> HwResult<()> {
        Err(HwError::Unsupported {
            feature: "full-speed fan override",
        })
    }

    async fn restore_bios_auto(&self) -> HwResult<()> {
        Ok(())
    }
}
