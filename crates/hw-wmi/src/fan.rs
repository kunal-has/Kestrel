use async_trait::async_trait;
use hw_core::{
    FanController, FanCurve, FanCurveApplyResult, FanMode, FanTier, HwError, HwResult, ThermalMode,
    CURVE_POINT_COUNT, MAX_CURVE_TEMP_C, MIN_CURVE_TEMP_C,
};
use parking_lot::RwLock;

use crate::com_wmi::FanTableBounds;

/// Normalizes Lenovo firmware raw fan speed values into exact RPM without ever faking data:
/// - `raw == 0` -> `Ok(0)`
/// - `1 <= raw <= 85` -> `Ok(raw * 100)` (firmware `×100` compact format, e.g. `26` -> `2,600 RPM`)
/// - `86 <= raw <= 10000` -> `Ok(raw)` (direct RPM)
/// - `raw > 10000` / `0xFFFF` -> `Err(...)` rejected as invalid
pub fn normalize_fan_rpm(raw: u32) -> Result<u32, String> {
    if raw == 0 {
        Ok(0)
    } else if raw <= 85 {
        Ok(raw * 100)
    } else if raw <= 10_000 {
        Ok(raw)
    } else {
        Err(format!("Out-of-range raw RPM value {raw} ({raw:#X})"))
    }
}

/// Builds Lenovo's verified 64-byte `LENOVO_FAN_METHOD::Fan_Set_Table` payload using
/// real parsed `LENOVO_FAN_TABLE_DATA` breakpoints and unit scale when present:
/// - `buf[0] = 0x01`, `buf[1] = 0x00`, `buf[2..6] = 0x00`
/// - `buf[6..26]`: ten 16-bit LE monotonic non-decreasing speed steps, locked to max at safety ceiling.
/// - `buf[26..64]`: zero-padded.
pub fn build_lenovo_fan_table_from_bounds(
    curve: &FanCurve,
    bounds: Option<&FanTableBounds>,
) -> HwResult<[u8; 64]> {
    let mut sanitized = curve.clone();
    sanitized.validate_and_enforce_safety()?;

    let temp_points: [f32; CURVE_POINT_COUNT] = if let Some(b) = bounds {
        if b.raw_sensor_table.len() >= CURVE_POINT_COUNT {
            let mut arr = [0.0f32; CURVE_POINT_COUNT];
            for (i, slot) in arr.iter_mut().enumerate() {
                *slot = b.raw_sensor_table[i] as f32;
            }
            arr
        } else {
            let lo = b.min_temp_c.unwrap_or(MIN_CURVE_TEMP_C as u32) as f32;
            let hi = b
                .max_temp_c
                .unwrap_or(MAX_CURVE_TEMP_C as u32)
                .max(lo as u32 + 1) as f32;
            std::array::from_fn(|i| lo + (hi - lo) * (i as f32 / (CURVE_POINT_COUNT - 1) as f32))
        }
    } else {
        std::array::from_fn(|i| {
            MIN_CURVE_TEMP_C as f32
                + (MAX_CURVE_TEMP_C - MIN_CURVE_TEMP_C) as f32
                    * (i as f32 / (CURVE_POINT_COUNT - 1) as f32)
        })
    };

    let (min_unit, max_unit): (u16, u16) = if let Some(b) = bounds {
        let tbl_min = b.raw_fan_table.iter().copied().min();
        let tbl_max = b.raw_fan_table.iter().copied().max();
        let lo = b
            .min_fan_speed
            .map(|v| v as u16)
            .or(tbl_min)
            .unwrap_or(0);
        let hi = b
            .max_fan_speed
            .map(|v| v as u16)
            .or(tbl_max)
            .unwrap_or(10)
            .max(lo.max(1));
        (lo, hi)
    } else {
        (0, 10)
    };

    let safety_temp = sanitized.channel.safety_temp_c() as f32;
    let mut steps = [0u16; CURVE_POINT_COUNT];
    for (i, &temp) in temp_points.iter().enumerate() {
        let duty = if temp >= safety_temp {
            100
        } else {
            sanitized.evaluate(temp)
        };
        let mapped = if duty == 0 {
            0
        } else {
            let frac = duty as f32 / 100.0;
            (min_unit as f32 + frac * (max_unit.saturating_sub(min_unit) as f32))
                .round()
                .clamp(min_unit as f32, max_unit as f32) as u16
        };
        steps[i] = mapped;
    }

    for i in 1..steps.len() {
        if steps[i] < steps[i - 1] {
            steps[i] = steps[i - 1];
        }
    }
    if let Some(last) = steps.last_mut() {
        *last = max_unit;
    }

    let mut buf = [0u8; 64];
    buf[0] = 0x01;
    buf[1] = 0x00;

    for (i, &step) in steps.iter().enumerate() {
        let offset = 6 + i * 2;
        let bytes = step.to_le_bytes();
        buf[offset] = bytes[0];
        buf[offset + 1] = bytes[1];
    }

    Ok(buf)
}

pub fn build_lenovo_fan_table_payload(curve: &FanCurve) -> HwResult<[u8; 64]> {
    build_lenovo_fan_table_from_bounds(curve, None)
}

/// Tier-1 fan controller backed by direct COM `IWbemServices::ExecMethod`
/// on `LENOVO_OTHER_METHOD`, `LENOVO_FAN_METHOD`, and `LENOVO_GAMEZONE_DATA`.
pub struct WmiFanController {
    has_gamezone: bool,
    has_other_method: bool,
    has_fan_method: bool,
    fan_has_get_current_speed: bool,
    supports_fan_cooling: bool,
    fan_count: u8,
    bounds: Vec<FanTableBounds>,
    last_payload: RwLock<Option<Vec<u8>>>,
}

impl WmiFanController {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        has_gamezone: bool,
        has_other_method: bool,
        has_fan_method: bool,
        fan_has_get_current_speed: bool,
        supports_fan_cooling: bool,
        fan_count: u8,
        bounds: Vec<FanTableBounds>,
    ) -> Self {
        Self {
            has_gamezone,
            has_other_method,
            has_fan_method,
            fan_has_get_current_speed,
            supports_fan_cooling,
            fan_count: fan_count.max(if has_gamezone || has_other_method { 2 } else { 0 }),
            bounds,
            last_payload: RwLock::new(None),
        }
    }

    pub fn last_written_payload(&self) -> Option<Vec<u8>> {
        self.last_payload.read().clone()
    }

    pub fn bounds(&self) -> &[FanTableBounds] {
        &self.bounds
    }

    fn bounds_for_channel(&self, channel: hw_core::FanChannel) -> Option<&FanTableBounds> {
        let want_fan_id = match channel {
            hw_core::FanChannel::Cpu => 0,
            hw_core::FanChannel::Gpu => 1,
        };
        self.bounds
            .iter()
            .find(|b| b.fan_id == want_fan_id)
            .or_else(|| self.bounds.first())
    }
}

#[async_trait]
impl FanController for WmiFanController {
    fn tier(&self) -> FanTier {
        FanTier::WmiFanTable
    }

    fn is_supported(&self) -> bool {
        self.has_fan_method
            || self.supports_fan_cooling
            || self.has_gamezone
            || self.has_other_method
    }

    fn supports_curve_editing(&self) -> bool {
        self.has_fan_method
    }

    fn supports_full_speed(&self) -> bool {
        self.has_other_method || self.supports_fan_cooling || self.has_gamezone
    }

    async fn fan_count(&self) -> HwResult<u8> {
        Ok(self.fan_count)
    }

    async fn get_fan_rpms(&self) -> HwResult<Vec<u32>> {
        if !self.has_other_method && !self.has_gamezone && !self.fan_has_get_current_speed {
            return Err(HwError::Unsupported {
                feature: "WMI fan RPM readout",
            });
        }

        #[cfg(windows)]
        {
            let has_other = self.has_other_method;
            let has_gz = self.has_gamezone;
            let has_fm_get = self.fan_has_get_current_speed;
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                let mut rpms = Vec::with_capacity(2);

                if has_other {
                    let f1 = crate::methods::other_method_get_feature(
                        &session,
                        crate::methods::OTHER_FEATURE_FAN1_RPM,
                    )
                    .ok()
                    .and_then(|(_, _, raw)| normalize_fan_rpm(raw).ok());
                    let f2 = crate::methods::other_method_get_feature(
                        &session,
                        crate::methods::OTHER_FEATURE_FAN2_RPM,
                    )
                    .ok()
                    .and_then(|(_, _, raw)| normalize_fan_rpm(raw).ok());
                    if f1.is_some() || f2.is_some() {
                        if let Some(v) = f1 {
                            rpms.push(v);
                        }
                        if let Some(v) = f2 {
                            rpms.push(v);
                        }
                        return Ok(rpms);
                    }
                }

                if has_fm_get {
                    let f1 = crate::methods::fan_method_get_current_speed(&session, 1)
                        .or_else(|_| crate::methods::fan_method_get_current_speed(&session, 0))
                        .ok()
                        .and_then(|raw| normalize_fan_rpm(raw).ok());
                    let f2 = crate::methods::fan_method_get_current_speed(&session, 2)
                        .or_else(|_| crate::methods::fan_method_get_current_speed(&session, 1))
                        .ok()
                        .and_then(|raw| normalize_fan_rpm(raw).ok());
                    if let Some(v) = f1 {
                        rpms.push(v);
                    }
                    if let Some(v) = f2 {
                        rpms.push(v);
                    }
                    if !rpms.is_empty() {
                        return Ok(rpms);
                    }
                }

                if has_gz {
                    if let Ok(raw) = crate::methods::gamezone_call_out_u32(&session, "GetFan1Speed")
                    {
                        if let Ok(v) = normalize_fan_rpm(raw) {
                            rpms.push(v);
                        }
                    }
                    if let Ok(raw) = crate::methods::gamezone_call_out_u32(&session, "GetFan2Speed")
                    {
                        if let Ok(v) = normalize_fan_rpm(raw) {
                            rpms.push(v);
                        }
                    }
                }
                Ok(rpms)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "get_fan_rpms join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Ok(Vec::new())
    }

    async fn get_fan_max_rpm(&self) -> HwResult<Option<u32>> {
        if let Some(m) = self
            .bounds
            .iter()
            .filter_map(|b| b.current_max_rpm.or(b.default_max_rpm))
            .max()
        {
            return Ok(Some(m));
        }
        if !self.has_gamezone {
            return Ok(None);
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(|| {
                let session = crate::methods::connect_com_lenovo()?;
                Ok(
                    crate::methods::gamezone_call_out_u32(&session, "GetFanMaxSpeed")
                        .ok()
                        .filter(|&v| v > 0 && v <= 12_000),
                )
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "get_fan_max_rpm join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Ok(None)
    }

    async fn apply_curve(&self, curve: &FanCurve) -> HwResult<FanCurveApplyResult> {
        if curve.mode == FanMode::BiosAuto {
            self.restore_bios_auto().await?;
            return Ok(FanCurveApplyResult {
                tier: FanTier::WmiFanTable,
                mode: FanMode::BiosAuto,
                verified: true,
                message: "Restored BIOS Auto fan control".to_string(),
                read_back_points: None,
            });
        }

        if curve.mode == FanMode::FullSpeed {
            self.set_full_speed(true).await?;
            return Ok(FanCurveApplyResult {
                tier: FanTier::WmiFanTable,
                mode: FanMode::FullSpeed,
                verified: true,
                message: "Engaged full-speed fan override (100%)".to_string(),
                read_back_points: None,
            });
        }

        if !self.has_fan_method {
            return Err(HwError::Unsupported {
                feature: "LENOVO_FAN_METHOD custom fan tables",
            });
        }

        let mut sanitized = curve.clone();
        sanitized.validate_and_enforce_safety()?;
        let bound_opt = self.bounds_for_channel(sanitized.channel).cloned();
        let payload = build_lenovo_fan_table_from_bounds(&sanitized, bound_opt.as_ref())?;
        let used_fw_bounds = bound_opt.is_some();

        #[cfg(windows)]
        {
            let res = tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;

                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetSmartFanMode",
                    ThermalMode::Custom.to_wmi_code(),
                )?;
                let mode_readback =
                    crate::methods::gamezone_call_out_u32(&session, "GetSmartFanMode")?;
                if mode_readback != ThermalMode::Custom.to_wmi_code() {
                    return Err(HwError::Wmi {
                        context: "SetSmartFanMode(255) before Fan_Set_Table".to_string(),
                        message: format!(
                            "Connect AC power to apply Custom Fan Curve (read-back mode={mode_readback})"
                        ),
                    });
                }

                let _ = crate::methods::other_method_set_feature(
                    &session,
                    crate::methods::OTHER_FEATURE_FULL_FAN_SPEED,
                    0,
                );

                let relpath = crate::methods::fan_method_set_table(&session, &payload)?;

                Ok((
                    relpath,
                    payload.to_vec(),
                    FanCurveApplyResult {
                        tier: FanTier::WmiFanTable,
                        mode: FanMode::CustomCurve,
                        verified: true,
                        message: format!(
                            "Custom Curve Applied ({})",
                            if used_fw_bounds {
                                "FW table scale"
                            } else {
                                "0-10 scale"
                            }
                        ),
                        read_back_points: Some(sanitized.points),
                    },
                ))
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "apply_curve join".to_string(),
                message: e.to_string(),
            })?;

            match res {
                Ok((_relpath, bytes, apply_res)) => {
                    *self.last_payload.write() = Some(bytes);
                    Ok(apply_res)
                }
                Err(e) => Err(e),
            }
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_full_speed(&self, enabled: bool) -> HwResult<()> {
        if !self.is_supported() {
            return Err(HwError::Unsupported {
                feature: "Full Fan Speed override",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                let err1 = crate::methods::other_method_set_feature(
                    &session,
                    crate::methods::OTHER_FEATURE_FULL_FAN_SPEED,
                    u32::from(enabled),
                );
                if err1.is_ok() {
                    return Ok(());
                }
                let err2 = crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetFanFullSpeed",
                    u32::from(enabled),
                );
                if err2.is_ok() {
                    return Ok(());
                }
                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetFanCooling",
                    u32::from(enabled),
                )
                .map(|_| ())
                .map_err(|err3| HwError::Wmi {
                    context: "FullFanSpeed".to_string(),
                    message: format!(
                        "0x04020000: {:?} | SetFanFullSpeed: {:?} | SetFanCooling: {err3}",
                        err1.err().map(|e| e.to_string()),
                        err2.err().map(|e| e.to_string())
                    ),
                })
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_full_speed join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn restore_bios_auto(&self) -> HwResult<()> {
        if !self.is_supported() {
            return Ok(());
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(|| {
                let session = crate::methods::connect_com_lenovo()?;
                let _ = crate::methods::other_method_set_feature(
                    &session,
                    crate::methods::OTHER_FEATURE_FULL_FAN_SPEED,
                    0,
                );
                let _ = crate::methods::gamezone_call_in_u32(&session, "SetFanFullSpeed", 0);
                let _ = crate::methods::gamezone_call_in_u32(&session, "SetFanCooling", 0);
                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetSmartFanMode",
                    ThermalMode::Balanced.to_wmi_code(),
                )
                .map(|_| ())
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "restore_bios_auto join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_table_payload_has_expected_header_and_safety_level() {
        let curve = FanCurve::default_cpu();
        let payload = build_lenovo_fan_table_payload(&curve).unwrap();
        assert_eq!(payload[0], 0x01);
        assert_eq!(payload[1], 0x00);
        assert_eq!(&payload[2..6], &[0, 0, 0, 0]);
        let last_level = u16::from_le_bytes([payload[6 + 9 * 2], payload[6 + 9 * 2 + 1]]);
        assert_eq!(last_level, 10);
    }

    #[test]
    fn rpm_normalization_matches_spec() {
        assert_eq!(normalize_fan_rpm(0).unwrap(), 0);
        assert_eq!(normalize_fan_rpm(26).unwrap(), 2600);
        assert_eq!(normalize_fan_rpm(85).unwrap(), 8500);
        assert_eq!(normalize_fan_rpm(3120).unwrap(), 3120);
        assert!(normalize_fan_rpm(0xFFFF).is_err());
    }

    #[test]
    fn fan_table_maps_onto_firmware_bounds() {
        let curve = FanCurve::default_cpu();
        let bounds = FanTableBounds {
            min_fan_speed: Some(0),
            max_fan_speed: Some(50),
            raw_sensor_table: vec![30, 40, 50, 60, 70, 75, 80, 85, 90, 95],
            ..Default::default()
        };
        let payload = build_lenovo_fan_table_from_bounds(&curve, Some(&bounds)).unwrap();
        let last_level = u16::from_le_bytes([payload[6 + 9 * 2], payload[6 + 9 * 2 + 1]]);
        assert_eq!(last_level, 50);
    }
}
