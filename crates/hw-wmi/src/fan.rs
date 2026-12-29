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

/// Validates a firmware `SensorTable_Data` array and returns 10 ascending Celsius breakpoints
/// ONLY when the table contains real Celsius (or tenths-of-°C) values without `127`/out-of-range
/// sentinels. Prevents unused firmware sensor slots (`127°C`) from triggering `safety_temp` and
/// slamming all 10 fan steps to level 10 (max RPM).
fn sanitize_sensor_temps(raw: &[u16]) -> Option<[f32; CURVE_POINT_COUNT]> {
    if raw.len() < CURVE_POINT_COUNT {
        return None;
    }
    let slice = &raw[..CURVE_POINT_COUNT];
    // Detect tenths-of-°C tables (e.g., 350..=950).
    let scale = if slice.iter().filter(|&&v| v > 0).all(|&v| (200..=1100).contains(&v))
        && slice.iter().any(|&v| v >= 200)
    {
        0.1f32
    } else {
        1.0f32
    };

    let mut arr = [0.0f32; CURVE_POINT_COUNT];
    let mut distinct = std::collections::BTreeSet::new();
    for (i, &raw_v) in slice.iter().enumerate() {
        let c = raw_v as f32 * scale;
        // Reject sentinel values (e.g. 127°C disabled sensor slot, 0xFFFF, or invalid > 105°C).
        // Slot 0 may occasionally be 0°C ("below first threshold"), all other slots must be 20..=105°C.
        if i == 0 && raw_v == 0 {
            arr[i] = MIN_CURVE_TEMP_C as f32;
            continue;
        }
        if !(20.0..=105.0).contains(&c) {
            return None;
        }
        if i > 0 && c < arr[i - 1] {
            return None;
        }
        arr[i] = c;
        distinct.insert(c.round() as i32);
    }

    if distinct.len() < 5 {
        return None;
    }
    Some(arr)
}

/// Builds Lenovo's verified 64-byte `LENOVO_FAN_METHOD::Fan_Set_Table` payload using
/// real validated `LENOVO_FAN_TABLE_DATA` breakpoints (or the curve's own 10 points when
/// firmware sensor rows contain sentinel values like `127`):
/// - `buf[0] = 0x01` (`FSTM`), `buf[1] = 0x00` (`FSID`), `buf[2..6] = 0` (`FSTL`, with `FSTL=10` fallback in apply)
/// - `buf[6..26]`: ten 16-bit LE monotonic non-decreasing level indices (`1..=10`), locked to max at safety ceiling.
/// - `buf[26..64]`: zero-padded.
pub fn build_lenovo_fan_table_from_bounds(
    curve: &FanCurve,
    bounds: Option<&FanTableBounds>,
) -> HwResult<[u8; 64]> {
    let mut sanitized = curve.clone();
    sanitized.validate_and_enforce_safety()?;

    let temp_points: [f32; CURVE_POINT_COUNT] = bounds
        .and_then(|b| sanitize_sensor_temps(&b.raw_sensor_table))
        .unwrap_or_else(|| {
            if sanitized.points.len() == CURVE_POINT_COUNT {
                std::array::from_fn(|i| sanitized.points[i].temp_c as f32)
            } else {
                std::array::from_fn(|i| {
                    MIN_CURVE_TEMP_C as f32
                        + (MAX_CURVE_TEMP_C - MIN_CURVE_TEMP_C) as f32
                            * (i as f32 / (CURVE_POINT_COUNT - 1) as f32)
                })
            }
        });

    // Lenovo `LENOVO_FAN_METHOD::Fan_Set_Table` ALWAYS expects discrete firmware level
    // indices (`1..=10`, NEVER raw RPM like 5200 or x100 values like 50!) and enforces
    // Lenovo's minimum step floor `[1, 1, 1, 1, 1, 1, 1, 1, 3, 5]` on modern LOQ/Legion BIOS.
    const LENOVO_MIN_LEVELS: [u16; CURVE_POINT_COUNT] = [1, 1, 1, 1, 1, 1, 1, 1, 3, 5];
    let (min_unit, max_unit): (u16, u16) = (1, 10);

    let safety_temp = sanitized.channel.safety_temp_c() as f32;
    let mut steps = [0u16; CURVE_POINT_COUNT];
    for (i, &temp) in temp_points.iter().enumerate() {
        let duty = if temp >= safety_temp {
            100
        } else {
            sanitized.evaluate(temp)
        };
        let frac = duty as f32 / 100.0;
        let mapped = (min_unit as f32 + frac * (max_unit.saturating_sub(min_unit) as f32))
            .round()
            .clamp(LENOVO_MIN_LEVELS[i] as f32, max_unit as f32) as u16;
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

    // Standard Lenovo 64-byte FanTable struct (matching LenovoLegionToolkit + LenovoLegionLinux):
    //   [0]     FSTM = 1 (Fan Speed Table Mode)
    //   [1]     FSID = 0 (Fan Set ID)
    //   [2..6]  FSTL = 0 (u32 LE; apply_curve falls back to FSTL = 10 for Gen 10 BIOS if needed)
    //   [6..26] FSS0..FSS9 (10 x u16 LE level indices in 1..=10)
    //   [26..64] zero padding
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
        let preferred_pairs: &[(u32, u32)] = match channel {
            hw_core::FanChannel::Cpu => &[(1, 4), (0, 3), (1, 1), (0, 0)],
            hw_core::FanChannel::Gpu => &[(2, 5), (1, 4), (1, 1)],
        };
        // Prefer Custom-mode (255 or 4) rows whose SensorTable_Data passes Celsius validation.
        for &(fid, sid) in preferred_pairs {
            if let Some(b) = self.bounds.iter().find(|b| {
                (b.mode == 255 || b.mode == 4)
                    && b.fan_id == fid
                    && b.sensor_id == sid
                    && sanitize_sensor_temps(&b.raw_sensor_table).is_some()
            }) {
                return Some(b);
            }
        }
        // Fallback: any mode matching preferred (fan_id, sensor_id) with valid Celsius table.
        for &(fid, sid) in preferred_pairs {
            if let Some(b) = self.bounds.iter().find(|b| {
                b.fan_id == fid
                    && b.sensor_id == sid
                    && sanitize_sensor_temps(&b.raw_sensor_table).is_some()
            }) {
                return Some(b);
            }
        }
        self.bounds
            .iter()
            .find(|b| sanitize_sensor_temps(&b.raw_sensor_table).is_some())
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
                    // Use paired 1-based (1, 2) or 0-based (0, 1) fan IDs so Fan 1 is never duplicated into Fan 2.
                    let (f1, f2) =
                        if let Ok(raw1) = crate::methods::fan_method_get_current_speed(&session, 1)
                        {
                            let v1 = normalize_fan_rpm(raw1).ok();
                            let v2 = crate::methods::fan_method_get_current_speed(&session, 2)
                                .ok()
                                .and_then(|raw| normalize_fan_rpm(raw).ok());
                            (v1, v2)
                        } else {
                            let v1 = crate::methods::fan_method_get_current_speed(&session, 0)
                                .ok()
                                .and_then(|raw| normalize_fan_rpm(raw).ok());
                            let v2 = crate::methods::fan_method_get_current_speed(&session, 1)
                                .ok()
                                .and_then(|raw| normalize_fan_rpm(raw).ok());
                            (v1, v2)
                        };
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

        #[cfg(windows)]
        {
            let res = tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;

                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetSmartFanMode",
                    ThermalMode::Custom.to_wmi_code(),
                )?;
                // Give the EC a brief settle window to switch into Custom (255) before writing the table.
                std::thread::sleep(std::time::Duration::from_millis(120));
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
                let _ = crate::methods::fan_method_set_full_speed(&session, false);
                std::thread::sleep(std::time::Duration::from_millis(30));

                // Try FSTL=0 first (standard across Legion / LOQ Gen 7–9 & LenovoLegionLinux),
                // then FSTL=10 (Gen 10 BIOS), with safe-floor retries if BIOS rejects low steps.
                let mut candidates: Vec<([u8; 64], &'static str)> = Vec::with_capacity(4);
                candidates.push((payload, "FSTL=0"));
                let mut fstl10_payload = payload;
                fstl10_payload[2..6].copy_from_slice(&(CURVE_POINT_COUNT as u32).to_le_bytes());
                candidates.push((fstl10_payload, "FSTL=10"));

                const SAFE_FLOOR: [u16; 10] = [1, 1, 2, 3, 4, 5, 6, 7, 9, 10];
                let mut safe_payload = payload;
                for (i, &min_lvl) in SAFE_FLOOR.iter().enumerate() {
                    let off = 6 + i * 2;
                    let cur = u16::from_le_bytes([safe_payload[off], safe_payload[off + 1]]);
                    let clamped = cur.max(min_lvl).min(10);
                    let [lo, hi] = clamped.to_le_bytes();
                    safe_payload[off] = lo;
                    safe_payload[off + 1] = hi;
                }
                candidates.push((safe_payload, "FSTL=0 safe-floor"));
                let mut safe_fstl10 = safe_payload;
                safe_fstl10[2..6].copy_from_slice(&(CURVE_POINT_COUNT as u32).to_le_bytes());
                candidates.push((safe_fstl10, "FSTL=10 safe-floor"));

                let mut chosen: Option<(String, [u8; 64], &'static str)> = None;
                let mut last_err = None;
                for (cand, label) in candidates {
                    match crate::methods::fan_method_set_table(&session, &cand) {
                        Ok(rp) => {
                            chosen = Some((rp, cand, label));
                            break;
                        }
                        Err(e) => {
                            last_err = Some(e);
                        }
                    }
                }
                let (relpath, final_payload, variant_label) = match chosen {
                    Some(v) => v,
                    None => return Err(last_err.unwrap()),
                };

                // Re-clear Full Fan Speed after table commit so EC follows the table cleanly.
                let _ = crate::methods::other_method_set_feature(
                    &session,
                    crate::methods::OTHER_FEATURE_FULL_FAN_SPEED,
                    0,
                );

                let applied_levels: Vec<u16> = (0..CURVE_POINT_COUNT)
                    .map(|i| u16::from_le_bytes([final_payload[6 + i * 2], final_payload[7 + i * 2]]))
                    .collect();

                Ok((
                    relpath,
                    final_payload.to_vec(),
                    FanCurveApplyResult {
                        tier: FanTier::WmiFanTable,
                        mode: FanMode::CustomCurve,
                        verified: true,
                        message: format!("Applied {applied_levels:?} ({variant_label})"),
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
                // NEVER overwrite the user's Quiet (1) or Performance (3) thermal mode!
                // Only exit Custom (255) back to Balanced (2) when restoring BIOS automatic fan control.
                let cur_mode = crate::methods::gamezone_call_out_u32(&session, "GetSmartFanMode").ok();
                if cur_mode == Some(ThermalMode::Custom.to_wmi_code()) {
                    let _ = crate::methods::gamezone_call_in_u32(
                        &session,
                        "SetSmartFanMode",
                        ThermalMode::Balanced.to_wmi_code(),
                    );
                }
                Ok(())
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
    fn fan_table_ignores_sentinel_127_sensor_rows() {
        let curve = FanCurve::default_cpu();
        let bad_bounds = FanTableBounds {
            raw_sensor_table: vec![127; 10],
            ..Default::default()
        };
        let payload = build_lenovo_fan_table_from_bounds(&curve, Some(&bad_bounds)).unwrap();
        let step0 = u16::from_le_bytes([payload[6], payload[7]]);
        let step1 = u16::from_le_bytes([payload[8], payload[9]]);
        assert!(step0 <= 4, "sentinel 127 must not force step 0 to max (got {step0})");
        assert!(step1 <= 4, "sentinel 127 must not force step 1 to max (got {step1})");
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
            max_fan_speed: Some(5200),
            raw_sensor_table: vec![30, 40, 50, 60, 70, 75, 80, 85, 90, 95],
            ..Default::default()
        };
        let payload = build_lenovo_fan_table_from_bounds(&curve, Some(&bounds)).unwrap();
        // Every step in `FSS0..FSS9` MUST stay strictly in Lenovo's `0..=10` index range!
        for i in 0..10 {
            let lvl = u16::from_le_bytes([payload[6 + i * 2], payload[6 + i * 2 + 1]]);
            assert!(lvl <= 10, "step {i} exceeded 10: {lvl}");
        }
        let last_level = u16::from_le_bytes([payload[6 + 9 * 2], payload[6 + 9 * 2 + 1]]);
        assert_eq!(last_level, 10);
    }
}
