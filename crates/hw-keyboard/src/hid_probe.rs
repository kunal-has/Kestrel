use hw_core::{HidControllerInfo, HwError, HwResult, KeyboardLightTier};
use hidapi::HidApi;

use crate::protocol::{FOUR_ZONE_REPORT_LEN, SPECTRUM_REPORT_LEN};

/// ITE Tech Inc. USB Vendor ID used by Lenovo Legion/LOQ keyboard controllers.
pub const ITE_VENDOR_ID: u16 = 0x048D;
/// Lenovo USB Vendor ID (used by some internal LampArray / ThinkPad / Legion controllers).
pub const LENOVO_VENDOR_ID: u16 = 0x17EF;
/// Vendor-specific HID usage page & usage for Lenovo 4-Zone RGB (`0xC9xx` / `0xC6xx` PIDs).
pub const USAGE_PAGE_FOUR_ZONE: u16 = 0xFF89;
pub const USAGE_FOUR_ZONE: u16 = 0x00CC;
/// Standard HID LampArray page/usage (24-zone chassis lighting controllers).
pub const USAGE_PAGE_LAMP_ARRAY: u16 = 0x0059;
pub const USAGE_LAMP_ARRAY: u16 = 0x0001;

/// Returns EVERY `VID: 0x048D` interface (plus any Lenovo/ITE LampArray) for Diagnostics display.
pub fn list_all_048d_interfaces() -> HwResult<Vec<HidControllerInfo>> {
    let api = HidApi::new().map_err(|e| HwError::Hid(format!("hidapi init failed: {e}")))?;
    let mut all = Vec::new();
    for info in api.device_list() {
        let vid = info.vendor_id();
        let is_ite = vid == ITE_VENDOR_ID;
        let is_lenovo_lamp = (vid == ITE_VENDOR_ID || vid == LENOVO_VENDOR_ID)
            && info.usage_page() == USAGE_PAGE_LAMP_ARRAY
            && info.usage() == USAGE_LAMP_ARRAY;
        if !is_ite && !is_lenovo_lamp {
            continue;
        }
        let (detected_tier, feature_report_len) = classify_device(info, &api);
        all.push(HidControllerInfo {
            vendor_id: info.vendor_id(),
            product_id: info.product_id(),
            usage_page: info.usage_page(),
            usage: info.usage(),
            interface_number: info.interface_number(),
            path: info.path().to_string_lossy().into_owned(),
            product_string: info.product_string().map(|s| s.to_string()),
            detected_tier,
            feature_report_len,
        });
    }
    Ok(all)
}

/// Scans USB HID devices and returns usable Lenovo lighting controller interfaces,
/// prioritizing exact `VID 0x048D`, `usage_page 0xFF89`, `usage 0x00CC` for 4-Zone RGB,
/// 960-byte `0x07` Spectrum interfaces, and `0x0059/0x0001` 24-Zone LampArray.
pub fn probe_lenovo_hid_controllers() -> HwResult<Vec<HidControllerInfo>> {
    let all = list_all_048d_interfaces()?;
    let usable: Vec<HidControllerInfo> = all
        .into_iter()
        .filter(|c| c.detected_tier != KeyboardLightTier::Unavailable)
        .collect();
    Ok(usable)
}

fn classify_device(
    info: &hidapi::DeviceInfo,
    api: &HidApi,
) -> (KeyboardLightTier, Option<usize>) {
    let vid = info.vendor_id();
    let usage_page = info.usage_page();
    let usage = info.usage();

    // Only treat Lenovo/ITE LampArray devices as internal laptop lighting —
    // never misclassify third-party RGB mice/headsets/keyboards as laptop RGB.
    if (vid == ITE_VENDOR_ID || vid == LENOVO_VENDOR_ID)
        && usage_page == USAGE_PAGE_LAMP_ARRAY
        && usage == USAGE_LAMP_ARRAY
    {
        return (KeyboardLightTier::LampArray24, Some(64));
    }

    if vid != ITE_VENDOR_ID {
        return (KeyboardLightTier::Unavailable, None);
    }

    // Exact verified match for Lenovo 4-Zone RGB (accepts any 0xC9xx / 0xC6xx PID).
    if usage_page == USAGE_PAGE_FOUR_ZONE && usage == USAGE_FOUR_ZONE {
        if api.open_path(info.path()).is_ok() {
            return (KeyboardLightTier::FourZoneRgb, Some(FOUR_ZONE_REPORT_LEN));
        }
        return (KeyboardLightTier::Unavailable, None);
    }

    // Probe any Lenovo ITE (`0x048D`) vendor-defined page for Per-Key Spectrum (960-byte 0x07 feature report)
    // without hardcoding specific PID prefixes so Gen 6 through Gen 11+ Lenovo laptops all work universally.
    if usage_page >= 0xFF00 {
        if let Ok(dev) = api.open_path(info.path()) {
            let mut buf = vec![0u8; SPECTRUM_REPORT_LEN];
            buf[0] = 0x07;
            if let Ok(n) = dev.get_feature_report(&mut buf) {
                if n >= SPECTRUM_REPORT_LEN / 2 {
                    return (KeyboardLightTier::PerKeySpectrum, Some(SPECTRUM_REPORT_LEN));
                }
            }
        }
        // Known vendor collection without 0x00CC or 960B Spectrum report stays Unavailable.
    }

    (KeyboardLightTier::Unavailable, None)
}

/// Checks `HKCU\Software\Microsoft\Lighting\AmbientLightingEnabled` to warn users
/// when Windows Dynamic Lighting may override custom HID RGB commands.
#[cfg(windows)]
pub fn check_windows_dynamic_lighting_conflict() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let mut value: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: Stack-allocated u32 output buffer with exact size.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Lighting"),
            w!("AmbientLightingEnabled"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    status.is_ok() && value != 0
}

#[cfg(not(windows))]
pub fn check_windows_dynamic_lighting_conflict() -> bool {
    false
}
