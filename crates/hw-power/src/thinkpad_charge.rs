//! ThinkPad Battery Charge Thresholds (`Start % .. Stop %`) backed by Lenovo Power Manager
//! (`\\.\IBMPmDrv` & `HKLM\SOFTWARE\Lenovo\PWRMGRV` / `WOW6432Node\Lenovo\PWRMGRV`).
//! Strictly activates ONLY when ThinkPad Power Manager keys or `\\.\IBMPmDrv` are genuinely present.

use hw_core::{HwError, HwResult, ThinkPadChargeThresholds};

/// Clamps ThinkPad charge thresholds safely (`20..=95%` start, `start+5..=100%` stop).
pub fn sanitize_thresholds(t: ThinkPadChargeThresholds) -> ThinkPadChargeThresholds {
    let start = t.start_pct.clamp(20, 95);
    let stop = t.stop_pct.clamp(start.saturating_add(5).min(100), 100);
    ThinkPadChargeThresholds {
        start_pct: start,
        stop_pct: stop,
    }
}

#[cfg(windows)]
const PWRMGRV_CANDIDATE_KEYS: &[&str] = &[
    r"SOFTWARE\WOW6432Node\Lenovo\PWRMGRV\Data",
    r"SOFTWARE\Lenovo\PWRMGRV\Data",
    r"SOFTWARE\WOW6432Node\Lenovo\PWRMGRV\ConfKeys\Data",
    r"SOFTWARE\Lenovo\PWRMGRV\ConfKeys\Data",
];

#[cfg(windows)]
fn is_ibmpmdrv_present() -> bool {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let path_w: Vec<u16> = r"\\.\IBMPmDrv".encode_utf16().chain(once(0)).collect();
    let handle = unsafe {
        CreateFileW(
            PCWSTR(path_w.as_ptr()),
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    };
    match handle {
        Ok(h) if h != INVALID_HANDLE_VALUE && !h.is_invalid() => {
            unsafe {
                let _ = CloseHandle(h);
            }
            true
        }
        _ => false,
    }
}

#[cfg(windows)]
fn read_reg_dword(subkey: &str, value_name: &str) -> Option<u32> {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD};

    let sub_w: Vec<u16> = subkey.encode_utf16().chain(once(0)).collect();
    let val_w: Vec<u16> = value_name.encode_utf16().chain(once(0)).collect();
    let mut out: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            PCWSTR(val_w.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut out as *mut u32).cast()),
            Some(&mut size),
        )
    };
    if status.is_ok() {
        Some(out)
    } else {
        None
    }
}

#[cfg(windows)]
fn key_exists_hklm(subkey: &str) -> bool {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    let sub_w: Vec<u16> = subkey.encode_utf16().chain(once(0)).collect();
    let mut hkey = HKEY::default();
    let rc = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
    };
    if rc.is_ok() {
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        true
    } else {
        false
    }
}

#[cfg(windows)]
fn write_reg_dword(subkey: &str, value_name: &str, val: u32) -> HwResult<()> {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_WRITE,
        REG_DWORD, REG_OPTION_NON_VOLATILE,
    };

    let sub_w: Vec<u16> = subkey.encode_utf16().chain(once(0)).collect();
    let val_w: Vec<u16> = value_name.encode_utf16().chain(once(0)).collect();
    let mut hkey = HKEY::default();
    let open_rc = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sub_w.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if open_rc.is_err() {
        return Err(HwError::AccessDenied {
            operation: format!("open HKLM\\{subkey}"),
        });
    }
    let bytes = val.to_le_bytes();
    let set_rc = unsafe {
        RegSetValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            REG_DWORD,
            Some(&bytes),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if set_rc.is_err() {
        return Err(HwError::AccessDenied {
            operation: format!("write HKLM\\{subkey}\\{value_name}"),
        });
    }
    Ok(())
}

/// Probes whether ThinkPad Power Manager (`IBMPmDrv` / `PWRMGRV`) charge thresholds are available,
/// returning the current `(Start %, Stop %)` if supported.
#[cfg(windows)]
pub fn probe_thinkpad_charge_thresholds() -> Option<ThinkPadChargeThresholds> {
    let mut found_key: Option<&str> = None;
    for &k in PWRMGRV_CANDIDATE_KEYS {
        if key_exists_hklm(k) {
            found_key = Some(k);
            break;
        }
    }
    if found_key.is_none() && !is_ibmpmdrv_present() {
        return None;
    }

    let start = found_key
        .and_then(|k| read_reg_dword(k, "ChargeStartPercentage"))
        .map(|v| v.min(95) as u8)
        .unwrap_or(40);
    let stop = found_key
        .and_then(|k| read_reg_dword(k, "ChargeStopPercentage"))
        .map(|v| v.min(100) as u8)
        .unwrap_or(80);
    Some(sanitize_thresholds(ThinkPadChargeThresholds {
        start_pct: start,
        stop_pct: stop,
    }))
}

#[cfg(not(windows))]
pub fn probe_thinkpad_charge_thresholds() -> Option<ThinkPadChargeThresholds> {
    None
}

/// Writes ThinkPad charge thresholds to Lenovo Power Manager (`PWRMGRV`).
#[cfg(windows)]
pub fn set_thinkpad_charge_thresholds(
    thresholds: ThinkPadChargeThresholds,
) -> HwResult<ThinkPadChargeThresholds> {
    let clean = sanitize_thresholds(thresholds);
    let target_key = PWRMGRV_CANDIDATE_KEYS
        .iter()
        .copied()
        .find(|&k| key_exists_hklm(k))
        .or_else(|| {
            if is_ibmpmdrv_present() {
                Some(PWRMGRV_CANDIDATE_KEYS[0])
            } else {
                None
            }
        })
        .ok_or(HwError::Unsupported {
            feature: "ThinkPad PWRMGRV / IBMPmDrv charge thresholds",
        })?;

    let enable_ctrl: u32 = if clean.stop_pct < 100 || clean.start_pct < 95 {
        1
    } else {
        0
    };
    write_reg_dword(target_key, "ChargeStartControl", enable_ctrl)?;
    write_reg_dword(target_key, "ChargeStartPercentage", clean.start_pct as u32)?;
    write_reg_dword(target_key, "ChargeStopControl", enable_ctrl)?;
    write_reg_dword(target_key, "ChargeStopPercentage", clean.stop_pct as u32)?;
    Ok(clean)
}

#[cfg(not(windows))]
pub fn set_thinkpad_charge_thresholds(
    _thresholds: ThinkPadChargeThresholds,
) -> HwResult<ThinkPadChargeThresholds> {
    Err(HwError::BackendUnavailable {
        backend: "ThinkPad PWRMGRV",
        reason: "Windows only".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_enforces_safe_start_stop_bounds() {
        let a = sanitize_thresholds(ThinkPadChargeThresholds {
            start_pct: 5,
            stop_pct: 10,
        });
        assert_eq!(a.start_pct, 20);
        assert_eq!(a.stop_pct, 25);

        let b = sanitize_thresholds(ThinkPadChargeThresholds {
            start_pct: 80,
            stop_pct: 75,
        });
        assert_eq!(b.start_pct, 80);
        assert_eq!(b.stop_pct, 85);

        let c = sanitize_thresholds(ThinkPadChargeThresholds {
            start_pct: 95,
            stop_pct: 100,
        });
        assert_eq!(c.start_pct, 95);
        assert_eq!(c.stop_pct, 100);
    }
}
