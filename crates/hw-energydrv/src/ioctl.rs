//! Safe RAII `HANDLE` wrapper around `CreateFileW("\\.\EnergyDrv")` and `DeviceIoControl`.

use hw_core::{EnergyDrvStatus, HwError, HwResult};

pub const ENERGYDRV_PATH: &str = r"\\.\EnergyDrv";

/// GBMD / SBMC battery charging modes (Conservation Mode / Rapid Charge).
pub const IOCTL_BATTERY_CHARGE_MODE: u32 = 0x8310_20F8;
/// HALS / SALS system hardware toggles (Fn Lock, Always-On USB).
pub const IOCTL_SYSTEM_SETTINGS: u32 = 0x8310_20E8;
/// Ancillary platform state query/write (keyboard white backlight on supported models).
pub const IOCTL_PLATFORM_BACKLIGHT: u32 = 0x8310_20F4;
/// Ancillary thermal/fan control fallback on IdeaPad/Yoga firmware.
pub const IOCTL_THERMAL_FALLBACK: u32 = 0x8310_20C0;

/// Selectors for `IOCTL_BATTERY_CHARGE_MODE` (`0x831020F8`).
pub const GBMD_QUERY: u32 = 0xFF;
pub const SBMC_CONSERVATION_ON: u32 = 0x03;
pub const SBMC_CONSERVATION_OFF: u32 = 0x05;
pub const SBMC_RAPID_CHARGE_ON: u32 = 0x07;
pub const SBMC_RAPID_CHARGE_OFF: u32 = 0x08;

/// Bit positions returned by `IOCTL_BATTERY_CHARGE_MODE` query (`0xFF`).
pub const GBMD_BIT_RAPID_CHARGE: u32 = 1 << 17;
pub const GBMD_BIT_CONSERVATION: u32 = 1 << 5;

/// Selectors / bit masks for `IOCTL_SYSTEM_SETTINGS` (`0x831020E8`).
pub const HALS_QUERY: u32 = 0xFF;
pub const HALS_BIT_ALWAYS_ON_USB: u32 = 1 << 7;
pub const HALS_BIT_FN_LOCK: u32 = 1 << 10;
pub const SALS_USB_CHARGING_ON: u32 = 0x0A;
pub const SALS_USB_CHARGING_OFF: u32 = 0x0B;
pub const SALS_FN_LOCK_ON: u32 = 0x0E;
pub const SALS_FN_LOCK_OFF: u32 = 0x0F;

/// Safe RAII handle wrapper to `\\.\EnergyDrv`. Closes automatically on drop.
#[cfg(windows)]
pub struct EnergyDrvDevice {
    handle: windows::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl EnergyDrvDevice {
    pub fn open() -> HwResult<Self> {
        use std::iter::once;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
            OPEN_EXISTING,
        };

        let path_w: Vec<u16> = ENERGYDRV_PATH.encode_utf16().chain(once(0)).collect();

        // SAFETY: `path_w` is null-terminated and lives for the duration of `CreateFileW`.
        let handle = unsafe {
            CreateFileW(
                PCWSTR(path_w.as_ptr()),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        }
        .map_err(|e| {
            let code = e.code().0 as u32;
            if code == 0x8007_0005 {
                HwError::AccessDenied {
                    operation: format!("open {ENERGYDRV_PATH}"),
                }
            } else {
                HwError::BackendUnavailable {
                    backend: "EnergyDrv",
                    reason: format!("{ENERGYDRV_PATH} unavailable ({e})"),
                }
            }
        })?;

        if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
            return Err(HwError::BackendUnavailable {
                backend: "EnergyDrv",
                reason: format!("CreateFileW returned invalid handle for {ENERGYDRV_PATH}"),
            });
        }

        Ok(Self { handle })
    }

    /// Sends a synchronous `u32 -> u32` IOCTL command safely.
    pub fn ioctl_u32(&self, code: u32, input: u32) -> HwResult<u32> {
        use windows::Win32::System::IO::DeviceIoControl;

        let mut in_buf = input;
        let mut out_buf: u32 = 0;
        let mut bytes_returned: u32 = 0;

        // SAFETY: Both input and output buffers are stack-allocated `u32` values with exact byte sizes.
        unsafe {
            DeviceIoControl(
                self.handle,
                code,
                Some((&mut in_buf as *mut u32).cast()),
                std::mem::size_of::<u32>() as u32,
                Some((&mut out_buf as *mut u32).cast()),
                std::mem::size_of::<u32>() as u32,
                Some(&mut bytes_returned),
                None,
            )
        }
        .map_err(|e| HwError::Ioctl {
            device: ENERGYDRV_PATH,
            code,
            win32_error: e.code().0 as u32,
            message: e.to_string(),
        })?;

        Ok(out_buf)
    }
}

#[cfg(windows)]
impl Drop for EnergyDrvDevice {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: `self.handle` is exclusively owned by this `EnergyDrvDevice`.
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub struct EnergyDrvDevice;

#[cfg(not(windows))]
impl EnergyDrvDevice {
    pub fn open() -> HwResult<Self> {
        Err(HwError::BackendUnavailable {
            backend: "EnergyDrv",
            reason: "EnergyDrv is only available on Windows".to_string(),
        })
    }

    pub fn ioctl_u32(&self, code: u32, _input: u32) -> HwResult<u32> {
        Err(HwError::Ioctl {
            device: ENERGYDRV_PATH,
            code,
            win32_error: 50,
            message: "unsupported platform".to_string(),
        })
    }
}

/// Probes `\\.\EnergyDrv` using strictly read-only query selectors.
pub fn probe_energydrv() -> EnergyDrvStatus {
    let mut status = EnergyDrvStatus::default();
    let dev = match EnergyDrvDevice::open() {
        Ok(d) => d,
        Err(e) => {
            status.error = Some(e.to_string());
            return status;
        }
    };

    status.reachable = true;

    if dev.ioctl_u32(IOCTL_BATTERY_CHARGE_MODE, GBMD_QUERY).is_ok() {
        status.conservation_supported = true;
        status.rapid_charge_supported = true;
    }

    if dev.ioctl_u32(IOCTL_SYSTEM_SETTINGS, HALS_QUERY).is_ok() {
        status.always_on_usb_supported = true;
        status.fn_lock_supported = true;
    }

    if dev.ioctl_u32(IOCTL_PLATFORM_BACKLIGHT, 0xFF).is_ok() {
        status.white_backlight_supported = true;
    }

    if dev.ioctl_u32(IOCTL_THERMAL_FALLBACK, 0xFF).is_ok() {
        status.fan_fallback_supported = true;
    }

    status
}
