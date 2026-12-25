use async_trait::async_trait;
use hw_core::{DisplayConfig, DisplayHardwareProvider, GpuWorkingMode, HwError, HwResult};

/// Unpacks a user-facing `GpuWorkingMode` into Lenovo `LENOVO_GAMEZONE_DATA` WMI values:
/// `(gsync_enabled [0 = Hybrid/Optimus, 1 = Direct dGPU MUX], igpu_mode [0 = Default, 1 = iGPU Only, 2 = Auto])`.
/// Matches Lenovo Legion Toolkit `HybridModeFeature.Unpack`.
pub fn unpack_gpu_mode(mode: GpuWorkingMode) -> (bool, u32) {
    match mode {
        GpuWorkingMode::Hybrid => (false, 0),
        GpuWorkingMode::IgpuOnly => (false, 1),
        GpuWorkingMode::Auto => (false, 2),
        GpuWorkingMode::DgpuOnly => (true, 0),
    }
}

/// Packs raw Lenovo `LENOVO_GAMEZONE_DATA` WMI values into `GpuWorkingMode`.
/// Matches Lenovo Legion Toolkit `HybridModeFeature.Pack`:
/// - `gsync_enabled == true` (`GetGSyncStatus != 0`) ALWAYS indicates `DgpuOnly`.
/// - Otherwise `igpu_mode`: `1 => IgpuOnly`, `2 => Auto`, `_ => Hybrid`.
pub fn pack_gpu_mode(gsync_enabled: bool, igpu_mode: u32) -> GpuWorkingMode {
    if gsync_enabled {
        return GpuWorkingMode::DgpuOnly;
    }
    match igpu_mode {
        1 => GpuWorkingMode::IgpuOnly,
        2 => GpuWorkingMode::Auto,
        _ => GpuWorkingMode::Hybrid,
    }
}

/// Validates whether the requested `GpuWorkingMode` is supported by firmware capabilities.
pub fn validate_gpu_mode_request(
    mode: GpuWorkingMode,
    supports_gsync: bool,
    supports_igpu: bool,
) -> HwResult<()> {
    match mode {
        GpuWorkingMode::DgpuOnly if supports_gsync => Ok(()),
        GpuWorkingMode::Hybrid if supports_gsync || supports_igpu => Ok(()),
        GpuWorkingMode::IgpuOnly | GpuWorkingMode::Auto if supports_igpu => Ok(()),
        _ => Err(HwError::Unsupported {
            feature: "requested GPU working mode",
        }),
    }
}

/// Extracts uppercase 4-hex `(VEN, DEV)` IDs from Lenovo `GetDGPUHWId` strings
/// (handles both `PCIVEN_10DE&DEV_25EC` and `PCI\VEN_10DE&DEV_25EC&SUBSYS_...`).
pub fn parse_dgpu_hwid(raw: &str) -> Option<(String, String)> {
    let up = raw.to_ascii_uppercase();
    let ven = extract_hex4_after(&up, "VEN_")?;
    let dev = extract_hex4_after(&up, "DEV_")?;
    Some((ven, dev))
}

fn extract_hex4_after(haystack: &str, prefix: &str) -> Option<String> {
    let start = haystack.find(prefix)? + prefix.len();
    let rest = haystack.get(start..start + 4)?;
    if rest.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(rest.to_string())
    } else {
        None
    }
}

#[cfg(windows)]
fn is_dgpu_device_present(ven: &str, dev: &str) -> bool {
    use windows::core::GUID;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Status, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
        SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW, CM_DEVNODE_STATUS_FLAGS, CM_PROB,
        CR_SUCCESS, DIGCF_PRESENT, DN_HAS_PROBLEM, SP_DEVINFO_DATA,
    };

    // GUID_DEVCLASS_DISPLAY = {4d36e968-e325-11ce-bfc1-08002be10318}
    const GUID_DISPLAY: GUID = GUID::from_u128(0x4d36e968_e325_11ce_bfc1_08002be10318);
    let ven_tag = format!("VEN_{}", ven.to_ascii_uppercase());
    let dev_tag = format!("DEV_{}", dev.to_ascii_uppercase());

    unsafe {
        let Ok(hdev) = SetupDiGetClassDevsW(Some(&GUID_DISPLAY), None, None, DIGCF_PRESENT) else {
            return false;
        };
        let mut idx = 0u32;
        let mut present = false;
        loop {
            let mut info = SP_DEVINFO_DATA {
                cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInfo(hdev, idx, &mut info).is_err() {
                break;
            }
            idx += 1;

            let mut id_buf = [0u16; 256];
            let mut req_len = 0u32;
            if SetupDiGetDeviceInstanceIdW(hdev, &info, Some(&mut id_buf), Some(&mut req_len))
                .is_err()
            {
                continue;
            }
            let nul = id_buf.iter().position(|&c| c == 0).unwrap_or(id_buf.len());
            let inst_id = String::from_utf16_lossy(&id_buf[..nul]).to_ascii_uppercase();
            if !inst_id.contains(&ven_tag) || !inst_id.contains(&dev_tag) {
                continue;
            }

            let mut status = CM_DEVNODE_STATUS_FLAGS(0);
            let mut problem = CM_PROB(0);
            if CM_Get_DevNode_Status(&mut status, &mut problem, info.DevInst, 0) == CR_SUCCESS
                && (status & DN_HAS_PROBLEM).0 == 0
            {
                present = true;
                break;
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(hdev);
        present
    }
}

#[cfg(windows)]
fn notify_dgpu_status_once(session: &crate::com_wmi::ComWmiSession) -> Option<bool> {
    let raw_hwid = crate::methods::gamezone_get_dgpu_hwid(session).ok()?;
    let (ven, dev) = parse_dgpu_hwid(&raw_hwid)?;
    let available = is_dgpu_device_present(&ven, &dev);
    let _ = crate::methods::gamezone_notify_dgpu_status(session, available);
    Some(available)
}

pub struct WmiDisplayProvider {
    has_gamezone: bool,
    supports_igpu_mode: bool,
    supports_overdrive: bool,
    supports_gsync: bool,
    has_refresh_rate_data: bool,
}

impl WmiDisplayProvider {
    pub fn new(
        has_gamezone: bool,
        supports_igpu_mode: bool,
        supports_overdrive: bool,
        supports_gsync: bool,
        has_refresh_rate_data: bool,
    ) -> Self {
        Self {
            has_gamezone,
            supports_igpu_mode,
            supports_overdrive,
            supports_gsync,
            has_refresh_rate_data,
        }
    }
}

#[async_trait]
impl DisplayHardwareProvider for WmiDisplayProvider {
    async fn get_display_config(&self) -> HwResult<DisplayConfig> {
        #[cfg(windows)]
        {
            let has_gamezone = self.has_gamezone;
            let supports_igpu = self.supports_igpu_mode;
            let supports_od = self.supports_overdrive;
            let supports_gsync = self.supports_gsync;
            let has_hz = self.has_refresh_rate_data;

            tokio::task::spawn_blocking(move || {
                use std::collections::HashMap;
                use wmi::{Variant, WMIConnection};

                use crate::probe::{variant_to_u32, WMI_NAMESPACE_LENOVO};

                let mut cfg = DisplayConfig {
                    gpu_mode_supported: supports_igpu || supports_gsync,
                    igpu_mode_supported: supports_igpu,
                    overdrive_supported: supports_od,
                    gsync_supported: supports_gsync,
                    win_key_lock_supported: has_gamezone,
                    touchpad_lock_supported: has_gamezone,
                    ..Default::default()
                };

                if has_gamezone {
                    if let Ok(session) = crate::methods::connect_com_lenovo() {
                        let igpu_raw = if supports_igpu {
                            crate::methods::gamezone_call_out_u32(&session, "GetIGPUModeStatus")
                                .ok()
                        } else {
                            None
                        };
                        let gsync_raw = if supports_gsync {
                            crate::methods::gamezone_call_out_u32(&session, "GetGSyncStatus").ok()
                        } else {
                            None
                        };

                        if let Some(v) = gsync_raw {
                            cfg.gsync_enabled = Some(v != 0);
                        }
                        if supports_igpu || supports_gsync {
                            cfg.gpu_mode = pack_gpu_mode(
                                gsync_raw.unwrap_or(0) != 0,
                                igpu_raw.unwrap_or(0),
                            );
                        }

                        if supports_od {
                            if let Ok(v) =
                                crate::methods::gamezone_call_out_u32(&session, "GetODStatus")
                            {
                                cfg.overdrive_enabled = Some(v != 0);
                            }
                        }
                        if let Ok(v) =
                            crate::methods::gamezone_call_out_u32(&session, "GetWinKeyStatus")
                        {
                            cfg.win_key_locked = Some(v != 0);
                        }
                        if let Ok(v) =
                            crate::methods::gamezone_call_out_u32(&session, "GetTPStatus")
                        {
                            cfg.touchpad_locked = Some(v != 0);
                        }
                    }

                    if has_hz {
                        if let Ok(con) = WMIConnection::with_namespace_path(WMI_NAMESPACE_LENOVO) {
                            let rows: Vec<HashMap<String, Variant>> = con
                                .raw_query(
                                    "SELECT MinimumRefreshRate, MaximumRefreshRate, DefaultRefreshRate \
                                     FROM LENOVO_INTERNAL_PANEL_REFRESH_RATE_DATA",
                                )
                                .unwrap_or_default();
                            if let Some(row) = rows.into_iter().next() {
                                let min_hz = variant_to_u32(row.get("MinimumRefreshRate"));
                                let max_hz = variant_to_u32(row.get("MaximumRefreshRate"));
                                let def_hz = variant_to_u32(row.get("DefaultRefreshRate"));
                                let mut rates = Vec::new();
                                if let Some(lo) = min_hz {
                                    rates.push(lo);
                                }
                                if let Some(hi) = max_hz {
                                    if !rates.contains(&hi) {
                                        rates.push(hi);
                                    }
                                }
                                cfg.available_refresh_rates_hz = rates;
                                cfg.current_refresh_hz = def_hz.or(max_hz);
                            }
                        }
                    }
                }

                Ok(cfg)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "get_display_config join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Ok(DisplayConfig::default())
    }

    async fn set_gpu_mode(&self, mode: GpuWorkingMode) -> HwResult<GpuWorkingMode> {
        validate_gpu_mode_request(mode, self.supports_gsync, self.supports_igpu_mode)?;

        #[cfg(windows)]
        {
            let supports_igpu = self.supports_igpu_mode;
            let supports_gsync = self.supports_gsync;
            let (target_gsync, target_igpu) = unpack_gpu_mode(mode);

            let (actual, should_notify_dgpu, eject_watch) =
                tokio::task::spawn_blocking(move || -> HwResult<(GpuWorkingMode, bool, bool)> {
                    let session = crate::methods::connect_com_lenovo()?;

                    let cur_gsync = if supports_gsync {
                        crate::methods::gamezone_call_out_u32(&session, "GetGSyncStatus")
                            .ok()
                            .map(|v| v != 0)
                    } else {
                        None
                    };
                    let cur_igpu = if supports_igpu {
                        crate::methods::gamezone_call_out_u32(&session, "GetIGPUModeStatus").ok()
                    } else {
                        None
                    };

                    // 1. Toggle G-Sync / direct dGPU MUX if needed (0 = Hybrid, 1 = dGPU Only).
                    let mut gsync_changed = false;
                    if supports_gsync && cur_gsync != Some(target_gsync) {
                        crate::methods::gamezone_call_in_u32(
                            &session,
                            "SetGSyncStatus",
                            u32::from(target_gsync),
                        )?;
                        gsync_changed = true;
                    }

                    // 2. Toggle iGPU working mode if needed (0 = Default, 1 = iGPU Only, 2 = Auto).
                    let mut igpu_changed = false;
                    if supports_igpu && cur_igpu != Some(target_igpu) {
                        match crate::methods::gamezone_set_igpu_mode(&session, target_igpu) {
                            Ok(_) => {
                                igpu_changed = true;
                            }
                            Err(e) => {
                                // Matches Lenovo Legion Toolkit: when GSync (MUX) was already
                                // toggled and awaits reboot, some BIOSes reject immediate iGPU
                                // mode changes until the system restarts.
                                if !gsync_changed {
                                    return Err(e);
                                }
                            }
                        }
                    }

                    // 3. Read back actual firmware state so the UI never lies about a rejected write.
                    let after_gsync = if supports_gsync {
                        crate::methods::gamezone_call_out_u32(&session, "GetGSyncStatus")
                            .map(|v| v != 0)
                            .unwrap_or(target_gsync)
                    } else {
                        false
                    };
                    let after_igpu = if supports_igpu {
                        crate::methods::gamezone_call_out_u32(&session, "GetIGPUModeStatus")
                            .unwrap_or(target_igpu)
                    } else {
                        0
                    };
                    let actual = pack_gpu_mode(after_gsync, after_igpu);

                    let notify_wake =
                        supports_igpu && igpu_changed && !gsync_changed && (target_igpu == 0 || target_igpu == 2);
                    let eject_watch =
                        supports_igpu && igpu_changed && !gsync_changed && target_igpu == 1;

                    Ok((actual, notify_wake, eject_watch))
                })
                .await
                .map_err(|e| HwError::Wmi {
                    context: "set_gpu_mode join".to_string(),
                    message: e.to_string(),
                })??;

            // Background dGPU PnP status notification matching Lenovo Legion Toolkit
            // (`NotifyLaterIfNeededAsync` when re-enabling dGPU, `EnsureDGPUEjectedIfNeededAsync`
            // when switching to iGPU Only).
            if should_notify_dgpu {
                tokio::spawn(async {
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    let _ = tokio::task::spawn_blocking(|| {
                        if let Ok(session) = crate::methods::connect_com_lenovo() {
                            let _ = notify_dgpu_status_once(&session);
                        }
                    })
                    .await;
                });
            } else if eject_watch {
                tokio::spawn(async {
                    for _ in 0..5 {
                        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                        let keep_going = tokio::task::spawn_blocking(|| {
                            let Ok(session) = crate::methods::connect_com_lenovo() else {
                                return false;
                            };
                            let still_igpu = crate::methods::gamezone_call_out_u32(
                                &session,
                                "GetIGPUModeStatus",
                            )
                            .ok()
                                == Some(1);
                            if !still_igpu {
                                return false;
                            }
                            matches!(notify_dgpu_status_once(&session), Some(true))
                        })
                        .await
                        .unwrap_or(false);
                        if !keep_going {
                            break;
                        }
                    }
                });
            }

            Ok(actual)
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_overdrive(&self, enabled: bool) -> HwResult<bool> {
        if !self.supports_overdrive {
            return Err(HwError::Unsupported {
                feature: "Display Overdrive",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                crate::methods::gamezone_call_in_u32(&session, "SetODStatus", u32::from(enabled))?;
                let actual =
                    crate::methods::gamezone_call_out_u32(&session, "GetODStatus")? != 0;
                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_overdrive join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_gsync(&self, enabled: bool) -> HwResult<bool> {
        if !self.supports_gsync {
            return Err(HwError::Unsupported {
                feature: "G-Sync / MUX switch",
            });
        }

        #[cfg(windows)]
        {
            let supports_igpu = self.supports_igpu_mode;
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetGSyncStatus",
                    u32::from(enabled),
                )?;
                if enabled && supports_igpu {
                    let cur_igpu =
                        crate::methods::gamezone_call_out_u32(&session, "GetIGPUModeStatus").ok();
                    if cur_igpu != Some(0) {
                        let _ = crate::methods::gamezone_set_igpu_mode(&session, 0);
                    }
                }
                let actual =
                    crate::methods::gamezone_call_out_u32(&session, "GetGSyncStatus")? != 0;
                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_gsync join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_win_key_lock(&self, locked: bool) -> HwResult<bool> {
        if !self.has_gamezone {
            return Err(HwError::Unsupported {
                feature: "Win Key Lock",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                crate::methods::gamezone_call_in_u32(
                    &session,
                    "SetWinKeyStatus",
                    u32::from(locked),
                )?;
                let actual =
                    crate::methods::gamezone_call_out_u32(&session, "GetWinKeyStatus")? != 0;
                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_win_key_lock join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }

    async fn set_touchpad_lock(&self, locked: bool) -> HwResult<bool> {
        if !self.has_gamezone {
            return Err(HwError::Unsupported {
                feature: "Touchpad Lock",
            });
        }

        #[cfg(windows)]
        {
            tokio::task::spawn_blocking(move || {
                let session = crate::methods::connect_com_lenovo()?;
                crate::methods::gamezone_call_in_u32(&session, "SetTPStatus", u32::from(locked))?;
                let actual =
                    crate::methods::gamezone_call_out_u32(&session, "GetTPStatus")? != 0;
                Ok(actual)
            })
            .await
            .map_err(|e| HwError::Wmi {
                context: "set_touchpad_lock join".to_string(),
                message: e.to_string(),
            })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_mode_unpack_matches_lenovo_gamezone_protocol() {
        // GSyncStatus: 0 = Hybrid/Optimus, 1 = Direct dGPU MUX
        // IGPUModeStatus: 0 = Default, 1 = iGPU Only, 2 = Auto
        assert_eq!(unpack_gpu_mode(GpuWorkingMode::Hybrid), (false, 0));
        assert_eq!(unpack_gpu_mode(GpuWorkingMode::IgpuOnly), (false, 1));
        assert_eq!(unpack_gpu_mode(GpuWorkingMode::Auto), (false, 2));
        assert_eq!(unpack_gpu_mode(GpuWorkingMode::DgpuOnly), (true, 0));
    }

    #[test]
    fn gpu_mode_pack_matches_lenovo_gamezone_protocol() {
        assert_eq!(pack_gpu_mode(false, 0), GpuWorkingMode::Hybrid);
        assert_eq!(pack_gpu_mode(false, 1), GpuWorkingMode::IgpuOnly);
        assert_eq!(pack_gpu_mode(false, 2), GpuWorkingMode::Auto);
        // GSync == 1 ALWAYS means dGPU Only regardless of IGPU status.
        assert_eq!(pack_gpu_mode(true, 0), GpuWorkingMode::DgpuOnly);
        assert_eq!(pack_gpu_mode(true, 1), GpuWorkingMode::DgpuOnly);
        assert_eq!(pack_gpu_mode(true, 2), GpuWorkingMode::DgpuOnly);
    }

    #[test]
    fn gpu_mode_roundtrip_all_variants() {
        for mode in [
            GpuWorkingMode::Hybrid,
            GpuWorkingMode::DgpuOnly,
            GpuWorkingMode::IgpuOnly,
            GpuWorkingMode::Auto,
        ] {
            let (gsync, igpu) = unpack_gpu_mode(mode);
            assert_eq!(pack_gpu_mode(gsync, igpu), mode);
        }
    }

    #[test]
    fn validate_gpu_mode_respects_capabilities() {
        assert!(validate_gpu_mode_request(GpuWorkingMode::DgpuOnly, true, false).is_ok());
        assert!(validate_gpu_mode_request(GpuWorkingMode::DgpuOnly, false, true).is_err());
        assert!(validate_gpu_mode_request(GpuWorkingMode::IgpuOnly, true, false).is_err());
        assert!(validate_gpu_mode_request(GpuWorkingMode::IgpuOnly, false, true).is_ok());
        assert!(validate_gpu_mode_request(GpuWorkingMode::Auto, false, true).is_ok());
        assert!(validate_gpu_mode_request(GpuWorkingMode::Hybrid, true, false).is_ok());
        assert!(validate_gpu_mode_request(GpuWorkingMode::Hybrid, false, true).is_ok());
        assert!(validate_gpu_mode_request(GpuWorkingMode::Hybrid, false, false).is_err());
    }

    #[test]
    fn parse_dgpu_hwid_handles_lenovo_formats() {
        assert_eq!(
            parse_dgpu_hwid("PCIVEN_10DE&DEV_25EC"),
            Some(("10DE".to_string(), "25EC".to_string()))
        );
        assert_eq!(
            parse_dgpu_hwid(r"PCI\VEN_10de&DEV_25ec&SUBSYS_3D0617AA&REV_A1"),
            Some(("10DE".to_string(), "25EC".to_string()))
        );
        assert_eq!(parse_dgpu_hwid(""), None);
    }
}
