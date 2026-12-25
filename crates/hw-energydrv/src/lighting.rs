use async_trait::async_trait;
use hw_core::{
    HwError, HwResult, KeyboardLightProvider, KeyboardLightTier, LightingState, WhiteBacklightLevel,
};

use crate::ioctl::{EnergyDrvDevice, IOCTL_PLATFORM_BACKLIGHT};

/// Tier-3 white keyboard backlight provider via `\\.\EnergyDrv`.
pub struct EnergyDrvBacklightProvider {
    supported: bool,
}

impl EnergyDrvBacklightProvider {
    pub fn new(supported: bool) -> Self {
        Self { supported }
    }
}

#[async_trait]
impl KeyboardLightProvider for EnergyDrvBacklightProvider {
    fn tier(&self) -> KeyboardLightTier {
        if self.supported {
            KeyboardLightTier::WhiteBacklight
        } else {
            KeyboardLightTier::Unavailable
        }
    }

    fn controller_badge(&self) -> String {
        if self.supported {
            "White Backlight \u{2022} EnergyDrv".to_string()
        } else {
            "No Backlight Controller".to_string()
        }
    }

    fn is_supported(&self) -> bool {
        self.supported
    }

    async fn get_state(&self) -> HwResult<LightingState> {
        let mut state = LightingState {
            tier: self.tier(),
            controller_badge: self.controller_badge(),
            ..Default::default()
        };
        if !self.supported {
            return Ok(state);
        }

        let raw = tokio::task::spawn_blocking(|| {
            let dev = EnergyDrvDevice::open()?;
            dev.ioctl_u32(IOCTL_PLATFORM_BACKLIGHT, 0xFF)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })??;

        let level = match raw & 0x03 {
            0 => WhiteBacklightLevel::Off,
            1 => WhiteBacklightLevel::Low,
            2 => WhiteBacklightLevel::High,
            _ => WhiteBacklightLevel::Auto,
        };
        state.white_level = level;
        state.brightness = (level as u8).min(2) * 50;
        Ok(state)
    }

    async fn apply_state(&self, state: &LightingState) -> HwResult<()> {
        self.set_white_level(state.white_level).await
    }

    async fn set_white_level(&self, level: WhiteBacklightLevel) -> HwResult<()> {
        if !self.supported {
            return Err(HwError::Unsupported {
                feature: "EnergyDrv white backlight",
            });
        }
        let raw = level as u32;
        tokio::task::spawn_blocking(move || {
            let dev = EnergyDrvDevice::open()?;
            dev.ioctl_u32(IOCTL_PLATFORM_BACKLIGHT, raw)?;
            Ok(())
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })?
    }
}
