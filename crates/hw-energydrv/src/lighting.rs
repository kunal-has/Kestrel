use std::sync::atomic::{AtomicU8, Ordering};

use async_trait::async_trait;
use hw_core::{
    HwError, HwResult, KeyboardLightProvider, KeyboardLightTier, LightingState, WhiteBacklightLevel,
};

use crate::ioctl::{
    EnergyDrvDevice, IOCTL_ENERGY_KEYBOARD, KBLC_CAPABILITY, KBLC_GET_2LEVEL, KBLC_GET_3LEVEL,
    KBLC_SET_2LEVEL_BASE, KBLC_SET_3LEVEL_BASE,
};

/// KBLC protocol family on `IOCTL_ENERGY_KEYBOARD (0x83102144)`:
/// - `0` = not yet detected
/// - `2` = 2-level (`0x22` get / `0x23` set: `0x00023` Off, `0x10023` Low, `0x20023` High)
/// - `3` = 3-level+Auto (`0x32` get / `0x33` set: `0x00033` Off, `0x10033` Low, `0x20033` High, `0x30033` Auto)
const KBLC_UNKNOWN: u8 = 0;
const KBLC_MODE_2LEVEL: u8 = 2;
const KBLC_MODE_3LEVEL: u8 = 3;

pub(crate) fn kblc_set_command(mode: u8, level: WhiteBacklightLevel) -> u32 {
    let (base, step) = if mode == KBLC_MODE_2LEVEL {
        let s = match level {
            WhiteBacklightLevel::Off => 0u32,
            WhiteBacklightLevel::Low | WhiteBacklightLevel::Auto => 1u32,
            WhiteBacklightLevel::High => 2u32,
        };
        (KBLC_SET_2LEVEL_BASE, s)
    } else {
        let s = match level {
            WhiteBacklightLevel::Off => 0u32,
            WhiteBacklightLevel::Low => 1u32,
            WhiteBacklightLevel::High => 2u32,
            WhiteBacklightLevel::Auto => 3u32,
        };
        (KBLC_SET_3LEVEL_BASE, s)
    };
    (step << 16) | base
}

pub(crate) fn decode_kblc_level(raw: u32) -> WhiteBacklightLevel {
    // Lenovo KBLC returns status bit 0 = valid, level in bits [2:1] (e.g. (level << 1) | 1).
    let step = if (raw & 0x01) != 0 {
        (raw >> 1) & 0x03
    } else {
        raw & 0x03
    };
    match step {
        0 => WhiteBacklightLevel::Off,
        1 => WhiteBacklightLevel::Low,
        2 => WhiteBacklightLevel::High,
        _ => WhiteBacklightLevel::Auto,
    }
}

fn detect_kblc_mode(dev: &EnergyDrvDevice) -> u8 {
    if let Ok(cap) = dev.ioctl_u32(IOCTL_ENERGY_KEYBOARD, KBLC_CAPABILITY) {
        if cap != 0 && cap != u32::MAX {
            // Bit 2 (0x04) or type >= 2 indicates 3-level+Auto (`0x32`/`0x33`) support.
            if (cap & 0x04) != 0
                && dev
                    .ioctl_u32(IOCTL_ENERGY_KEYBOARD, KBLC_GET_3LEVEL)
                    .is_ok_and(|v| v != u32::MAX)
            {
                return KBLC_MODE_3LEVEL;
            }
            if dev
                .ioctl_u32(IOCTL_ENERGY_KEYBOARD, KBLC_GET_2LEVEL)
                .is_ok_and(|v| v != u32::MAX)
            {
                return KBLC_MODE_2LEVEL;
            }
        }
    }
    if dev
        .ioctl_u32(IOCTL_ENERGY_KEYBOARD, KBLC_GET_3LEVEL)
        .is_ok_and(|v| v != u32::MAX)
    {
        return KBLC_MODE_3LEVEL;
    }
    KBLC_MODE_2LEVEL
}

/// Tier-3 white keyboard backlight provider via `\\.\EnergyDrv` (`0x83102144` KBLC).
pub struct EnergyDrvBacklightProvider {
    supported: bool,
    kblc_mode: AtomicU8,
}

impl EnergyDrvBacklightProvider {
    pub fn new(supported: bool) -> Self {
        Self {
            supported,
            kblc_mode: AtomicU8::new(KBLC_UNKNOWN),
        }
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
            "White Backlight \u{2022} EnergyDrv KBLC".to_string()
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

        let cached_mode = self.kblc_mode.load(Ordering::Relaxed);
        let (detected_mode, raw) = tokio::task::spawn_blocking(move || -> HwResult<(u8, u32)> {
            let dev = EnergyDrvDevice::open()?;
            let mode = if cached_mode != KBLC_UNKNOWN {
                cached_mode
            } else {
                detect_kblc_mode(&dev)
            };
            let query = if mode == KBLC_MODE_2LEVEL {
                KBLC_GET_2LEVEL
            } else {
                KBLC_GET_3LEVEL
            };
            let val = dev.ioctl_u32(IOCTL_ENERGY_KEYBOARD, query)?;
            Ok((mode, val))
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })??;

        self.kblc_mode.store(detected_mode, Ordering::Relaxed);
        let level = decode_kblc_level(raw);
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
        let cached_mode = self.kblc_mode.load(Ordering::Relaxed);
        let used_mode = tokio::task::spawn_blocking(move || -> HwResult<u8> {
            let dev = EnergyDrvDevice::open()?;
            let mode = if cached_mode != KBLC_UNKNOWN {
                cached_mode
            } else {
                detect_kblc_mode(&dev)
            };
            let cmd = kblc_set_command(mode, level);
            match dev.ioctl_u32(IOCTL_ENERGY_KEYBOARD, cmd) {
                Ok(_) => Ok(mode),
                Err(first_err) => {
                    // Try alternate KBLC opcode family (`0x23` <-> `0x33`) before failing.
                    let alt_mode = if mode == KBLC_MODE_2LEVEL {
                        KBLC_MODE_3LEVEL
                    } else {
                        KBLC_MODE_2LEVEL
                    };
                    let alt_cmd = kblc_set_command(alt_mode, level);
                    dev.ioctl_u32(IOCTL_ENERGY_KEYBOARD, alt_cmd)
                        .map(|_| alt_mode)
                        .map_err(|_| first_err)
                }
            }
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: e.to_string(),
        })??;

        self.kblc_mode.store(used_mode, Ordering::Relaxed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kblc_command_encoding_matches_lenovo_energydrv_spec() {
        assert_eq!(kblc_set_command(KBLC_MODE_3LEVEL, WhiteBacklightLevel::Off), 0x00033);
        assert_eq!(kblc_set_command(KBLC_MODE_3LEVEL, WhiteBacklightLevel::Low), 0x10033);
        assert_eq!(kblc_set_command(KBLC_MODE_3LEVEL, WhiteBacklightLevel::High), 0x20033);
        assert_eq!(kblc_set_command(KBLC_MODE_3LEVEL, WhiteBacklightLevel::Auto), 0x30033);
        assert_eq!(kblc_set_command(KBLC_MODE_2LEVEL, WhiteBacklightLevel::Off), 0x00023);
        assert_eq!(kblc_set_command(KBLC_MODE_2LEVEL, WhiteBacklightLevel::Low), 0x10023);
        assert_eq!(kblc_set_command(KBLC_MODE_2LEVEL, WhiteBacklightLevel::High), 0x20023);
    }

    #[test]
    fn kblc_level_decoding_handles_status_bit() {
        assert_eq!(decode_kblc_level(0x01), WhiteBacklightLevel::Off);
        assert_eq!(decode_kblc_level(0x03), WhiteBacklightLevel::Low);
        assert_eq!(decode_kblc_level(0x05), WhiteBacklightLevel::High);
        assert_eq!(decode_kblc_level(0x07), WhiteBacklightLevel::Auto);
    }
}
