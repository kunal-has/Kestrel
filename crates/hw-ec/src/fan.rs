use std::path::PathBuf;

use async_trait::async_trait;
use hw_core::{
    EcTierStatus, FanController, FanCurve, FanCurveApplyResult, FanMode, FanTier, HwError,
    HwResult,
};

use crate::pawnio::PawnIoDevice;
use crate::profile::{EcFanProtocol, EcProfile};

/// ThinkPad EC `0x2F` standard control values.
pub const THINKPAD_EC_FAN_REG: u8 = 0x2F;
pub const THINKPAD_FAN_AUTO: u8 = 0x80;
pub const THINKPAD_FAN_DISENGAGED: u8 = 0x40;

/// Tier-3 direct EC fan controller backed strictly by PawnIO and a verified JSON profile.
/// If `profile` is missing, unverified, or `write_enabled == false`, all writes fail closed.
pub struct PawnIoEcFanController {
    status: EcTierStatus,
    profile: Option<EcProfile>,
    module_dir: PathBuf,
}

impl PawnIoEcFanController {
    pub fn new(status: EcTierStatus, profile: Option<EcProfile>, module_dir: PathBuf) -> Self {
        Self {
            status,
            profile,
            module_dir,
        }
    }

    fn open_with_module(&self, profile: &EcProfile) -> HwResult<PawnIoDevice> {
        let dev = PawnIoDevice::open()?;
        let module_path = self.module_dir.join(&profile.ec_module);
        let bytecode = std::fs::read(&module_path).map_err(|e| {
            HwError::BackendUnavailable {
                backend: "PawnIO",
                reason: format!("EC module '{}' missing ({e})", module_path.display()),
            }
        })?;
        dev.load_binary_module(&bytecode)?;
        Ok(dev)
    }

    fn scale_duty(profile: &EcProfile, duty_pct: u8) -> u8 {
        if profile.protocol == EcFanProtocol::ThinkPad0x2F {
            // Map 0..=100% into ThinkPad discrete levels 0..=7 (safety >=92°C triggers Disengaged 0x40 separately).
            let level = ((duty_pct.min(100) as f32 / 100.0) * 7.0).round() as u8;
            return if profile.safety.allow_zero_rpm {
                level.min(7)
            } else {
                level.clamp(1, 7)
            };
        }
        let clamped_pct = if profile.safety.allow_zero_rpm {
            duty_pct.min(100)
        } else {
            duty_pct.clamp(15, 100)
        };
        let span = profile
            .registers
            .duty_max
            .saturating_sub(profile.registers.duty_min) as f32;
        (profile.registers.duty_min as f32 + span * (clamped_pct as f32 / 100.0))
            .round()
            .clamp(
                profile.registers.duty_min as f32,
                profile.registers.duty_max as f32,
            ) as u8
    }
}

#[async_trait]
impl FanController for PawnIoEcFanController {
    fn tier(&self) -> FanTier {
        if self.status.pawnio_present && self.profile.is_some() {
            FanTier::PawnIoEc
        } else {
            FanTier::Unavailable
        }
    }

    fn is_supported(&self) -> bool {
        self.status.pawnio_present
            && self
                .profile
                .as_ref()
                .is_some_and(|p| p.verified && p.safety.write_enabled)
    }

    fn supports_curve_editing(&self) -> bool {
        self.is_supported()
            && self.profile.as_ref().is_some_and(|p| {
                p.protocol == EcFanProtocol::ThinkPad0x2F || p.registers.fan1_duty_write.is_some()
            })
    }

    async fn fan_count(&self) -> HwResult<u8> {
        let Some(p) = &self.profile else {
            return Ok(0);
        };
        Ok(if p.registers.fan2_rpm_low.is_some() {
            2
        } else {
            1
        })
    }

    async fn get_fan_rpms(&self) -> HwResult<Vec<u32>> {
        let profile = self.profile.clone().ok_or(HwError::Unsupported {
            feature: "PawnIO EC RPM readout (no profile)",
        })?;
        let module_dir = self.module_dir.clone();

        tokio::task::spawn_blocking(move || {
            let helper = PawnIoEcFanController::new(EcTierStatus::default(), Some(profile.clone()), module_dir);
            let dev = helper.open_with_module(&profile)?;
            let lo1 = dev.read_ec_byte(profile.registers.fan1_rpm_low)?;
            let hi1 = dev.read_ec_byte(profile.registers.fan1_rpm_high)?;
            let mut rpms = vec![profile.decode_rpm(lo1, hi1)];
            if let (Some(lo2_r), Some(hi2_r)) =
                (profile.registers.fan2_rpm_low, profile.registers.fan2_rpm_high)
            {
                let lo2 = dev.read_ec_byte(lo2_r)?;
                let hi2 = dev.read_ec_byte(hi2_r)?;
                rpms.push(profile.decode_rpm(lo2, hi2));
            }
            Ok(rpms)
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: e.to_string(),
        })?
    }

    async fn get_fan_max_rpm(&self) -> HwResult<Option<u32>> {
        Ok(None)
    }

    async fn apply_curve(&self, curve: &FanCurve) -> HwResult<FanCurveApplyResult> {
        if curve.mode == FanMode::BiosAuto {
            self.restore_bios_auto().await?;
            return Ok(FanCurveApplyResult {
                tier: FanTier::PawnIoEc,
                mode: FanMode::BiosAuto,
                verified: true,
                message: "Restored EC automatic fan regulation".to_string(),
                read_back_points: None,
            });
        }

        let profile = self.profile.clone().ok_or(HwError::Unsupported {
            feature: "PawnIO EC profile",
        })?;
        if !profile.verified || !profile.safety.write_enabled {
            return Err(HwError::SafetyViolation(
                "EC profile is unverified or read-only; writes are blocked".to_string(),
            ));
        }

        let duty_reg = if profile.protocol == EcFanProtocol::ThinkPad0x2F {
            THINKPAD_EC_FAN_REG
        } else {
            profile.registers.fan1_duty_write.ok_or(HwError::Unsupported {
                feature: "PawnIO EC duty write register",
            })?
        };

        let mut sanitized = curve.clone();
        sanitized.validate_and_enforce_safety()?;

        let module_dir = self.module_dir.clone();
        // Start at a moderate midpoint duty; FanEngine's closed loop tracks live temps continuously.
        let target_duty_pct = if sanitized.mode == FanMode::FullSpeed {
            100
        } else {
            sanitized.evaluate(55.0)
        };
        let raw_duty = Self::scale_duty(&profile, target_duty_pct);

        tokio::task::spawn_blocking(move || {
            let helper = PawnIoEcFanController::new(EcTierStatus::default(), Some(profile.clone()), module_dir);
            let dev = helper.open_with_module(&profile)?;
            if profile.protocol == EcFanProtocol::ThinkPad0x2F {
                let target_val = if sanitized.mode == FanMode::FullSpeed {
                    THINKPAD_FAN_DISENGAGED
                } else {
                    raw_duty.min(7)
                };
                dev.write_ec_byte(THINKPAD_EC_FAN_REG, target_val)?;
                let read_back = dev.read_ec_byte(THINKPAD_EC_FAN_REG)?;
                if read_back != target_val {
                    return Err(HwError::VerificationFailed {
                        target: "ThinkPad EC[0x2F]".to_string(),
                        expected: format!("{target_val:#04X}"),
                        actual: format!("{read_back:#04X}"),
                    });
                }
                return Ok(FanCurveApplyResult {
                    tier: FanTier::PawnIoEc,
                    mode: sanitized.mode,
                    verified: true,
                    message: format!("ThinkPad EC[0x2F] set to {target_val:#04X} and verified"),
                    read_back_points: Some(sanitized.points),
                });
            }
            if let Some(mode_reg) = profile.registers.fan_mode_select {
                dev.write_ec_byte(mode_reg, profile.registers.fan_mode_manual_value)?;
            }
            dev.write_ec_byte(duty_reg, raw_duty)?;
            let read_back = dev.read_ec_byte(duty_reg)?;
            if read_back != raw_duty {
                return Err(HwError::VerificationFailed {
                    target: format!("EC[{duty_reg:#04X}]"),
                    expected: raw_duty.to_string(),
                    actual: read_back.to_string(),
                });
            }
            Ok(FanCurveApplyResult {
                tier: FanTier::PawnIoEc,
                mode: sanitized.mode,
                verified: true,
                message: format!("EC register {duty_reg:#04X} set to {raw_duty} and verified"),
                read_back_points: Some(sanitized.points),
            })
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: e.to_string(),
        })?
    }

    async fn set_manual_duty_pct(&self, duty_pct: u8) -> HwResult<()> {
        let profile = self.profile.clone().ok_or(HwError::Unsupported {
            feature: "PawnIO EC profile",
        })?;
        if !profile.verified || !profile.safety.write_enabled {
            return Err(HwError::SafetyViolation(
                "EC profile is unverified or read-only; writes are blocked".to_string(),
            ));
        }
        let val = Self::scale_duty(&profile, duty_pct);
        let reg = if profile.protocol == EcFanProtocol::ThinkPad0x2F {
            THINKPAD_EC_FAN_REG
        } else {
            profile.registers.fan1_duty_write.ok_or(HwError::Unsupported {
                feature: "EC duty register",
            })?
        };
        let module_dir = self.module_dir.clone();
        tokio::task::spawn_blocking(move || {
            let helper = PawnIoEcFanController::new(EcTierStatus::default(), Some(profile.clone()), module_dir);
            let dev = helper.open_with_module(&profile)?;
            if profile.protocol != EcFanProtocol::ThinkPad0x2F {
                if let Some(mode_reg) = profile.registers.fan_mode_select {
                    dev.write_ec_byte(mode_reg, profile.registers.fan_mode_manual_value)?;
                }
            }
            dev.write_ec_byte(reg, val)?;
            if profile.protocol != EcFanProtocol::ThinkPad0x2F {
                if let Some(reg2) = profile.registers.fan2_duty_write {
                    let _ = dev.write_ec_byte(reg2, val);
                }
            }
            Ok(())
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: e.to_string(),
        })?
    }

    async fn set_full_speed(&self, enabled: bool) -> HwResult<()> {
        if !enabled {
            return self.restore_bios_auto().await;
        }
        let mut full = FanCurve::default_cpu();
        full.mode = FanMode::FullSpeed;
        self.apply_curve(&full).await.map(|_| ())
    }

    async fn restore_bios_auto(&self) -> HwResult<()> {
        let Some(profile) = self.profile.clone() else {
            return Ok(());
        };
        if !profile.verified || !profile.safety.write_enabled {
            return Ok(());
        }
        let module_dir = self.module_dir.clone();
        if profile.protocol == EcFanProtocol::ThinkPad0x2F {
            return tokio::task::spawn_blocking(move || {
                let helper =
                    PawnIoEcFanController::new(EcTierStatus::default(), Some(profile.clone()), module_dir);
                let dev = helper.open_with_module(&profile)?;
                dev.write_ec_byte(THINKPAD_EC_FAN_REG, THINKPAD_FAN_AUTO)
            })
            .await
            .map_err(|e| HwError::BackendUnavailable {
                backend: "PawnIO",
                reason: e.to_string(),
            })?;
        }
        let Some(mode_reg) = profile.registers.fan_mode_select else {
            return Ok(());
        };

        tokio::task::spawn_blocking(move || {
            let helper = PawnIoEcFanController::new(EcTierStatus::default(), Some(profile.clone()), module_dir);
            let dev = helper.open_with_module(&profile)?;
            dev.write_ec_byte(mode_reg, profile.registers.fan_mode_auto_value)?;
            Ok(())
        })
        .await
        .map_err(|e| HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: e.to_string(),
        })?
    }
}
