//! Safe Win32 wrapper for **PawnIO** (`\\.\PawnIO`) signed bytecode driver ONLY.
//! Strictly never loads `WinRing0`, `inpoutx64`, or any unsigned kernel driver.

use hw_core::{EcTierStatus, HwError, HwResult};

use crate::profile::EcProfile;

pub const PAWNIO_DEVICE_PATH: &str = r"\\.\PawnIO";

/// `CTL_CODE(device_type, function, method, access)` matching Win32 `<winioctl.h>`.
const fn ctl_code(device_type: u32, function: u32, method: u32, access: u32) -> u32 {
    (device_type << 16) | (access << 14) | (function << 2) | method
}

const PAWNIO_DEVICE_TYPE: u32 = 41394;
const METHOD_BUFFERED: u32 = 0;
const FILE_ANY_ACCESS: u32 = 0;

pub const IOCTL_PIO_GET_REFCOUNT: u32 =
    ctl_code(PAWNIO_DEVICE_TYPE, 0x801, METHOD_BUFFERED, FILE_ANY_ACCESS);
pub const IOCTL_PIO_LOAD_BINARY: u32 =
    ctl_code(PAWNIO_DEVICE_TYPE, 0x821, METHOD_BUFFERED, FILE_ANY_ACCESS);
pub const IOCTL_PIO_EXECUTE_FN: u32 =
    ctl_code(PAWNIO_DEVICE_TYPE, 0x841, METHOD_BUFFERED, FILE_ANY_ACCESS);
pub const IOCTL_PIO_VERSION: u32 =
    ctl_code(PAWNIO_DEVICE_TYPE, 0x861, METHOD_BUFFERED, FILE_ANY_ACCESS);

const FN_NAME_LEN: usize = 32;

#[cfg(windows)]
pub struct PawnIoDevice {
    handle: windows::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl PawnIoDevice {
    pub fn open() -> HwResult<Self> {
        use std::iter::once;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
            OPEN_EXISTING,
        };

        let path_w: Vec<u16> = PAWNIO_DEVICE_PATH.encode_utf16().chain(once(0)).collect();
        // SAFETY: `path_w` is null-terminated and valid during `CreateFileW`.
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
        .map_err(|e| HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: format!("{PAWNIO_DEVICE_PATH} not installed or inaccessible ({e})"),
        })?;

        if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
            return Err(HwError::BackendUnavailable {
                backend: "PawnIO",
                reason: "invalid handle returned for \\\\.\\PawnIO".to_string(),
            });
        }

        Ok(Self { handle })
    }

    pub fn version(&self) -> HwResult<u32> {
        let mut out = [0u8; 4];
        let returned = self.ioctl_raw(IOCTL_PIO_VERSION, &[], &mut out)?;
        if returned < 4 {
            return Err(HwError::BackendUnavailable {
                backend: "PawnIO",
                reason: "version IOCTL returned fewer than 4 bytes".to_string(),
            });
        }
        Ok(u32::from_le_bytes(out))
    }

    pub fn load_binary_module(&self, bytecode: &[u8]) -> HwResult<()> {
        if bytecode.is_empty() {
            return Err(HwError::InvalidArgument(
                "PawnIO module bytecode cannot be empty".to_string(),
            ));
        }
        self.ioctl_raw(IOCTL_PIO_LOAD_BINARY, bytecode, &mut [])?;
        Ok(())
    }

    /// Executes a named function exported by the loaded PawnIO bytecode module
    /// (e.g. `ioctl_read` / `ioctl_write` on `LpcACPIEC.bin`).
    pub fn execute_fn(&self, fn_name: &str, args: &[u64], out_cells: &mut [u64]) -> HwResult<()> {
        let name_bytes = fn_name.as_bytes();
        if name_bytes.len() >= FN_NAME_LEN {
            return Err(HwError::InvalidArgument(format!(
                "PawnIO function name '{fn_name}' exceeds {FN_NAME_LEN} bytes"
            )));
        }

        let mut in_buf = vec![0u8; FN_NAME_LEN + args.len() * 8];
        in_buf[..name_bytes.len()].copy_from_slice(name_bytes);
        for (i, arg) in args.iter().enumerate() {
            let offset = FN_NAME_LEN + i * 8;
            in_buf[offset..offset + 8].copy_from_slice(&arg.to_le_bytes());
        }

        let mut out_bytes = vec![0u8; out_cells.len() * 8];
        self.ioctl_raw(IOCTL_PIO_EXECUTE_FN, &in_buf, &mut out_bytes)?;
        for (i, cell) in out_cells.iter_mut().enumerate() {
            let mut tmp = [0u8; 8];
            tmp.copy_from_slice(&out_bytes[i * 8..i * 8 + 8]);
            *cell = u64::from_le_bytes(tmp);
        }
        Ok(())
    }

    pub fn read_ec_byte(&self, register: u8) -> HwResult<u8> {
        let mut out = [0u64; 1];
        self.execute_fn("ioctl_read", &[register as u64], &mut out)?;
        Ok((out[0] & 0xFF) as u8)
    }

    pub fn write_ec_byte(&self, register: u8, value: u8) -> HwResult<()> {
        let mut out = [0u64; 1];
        self.execute_fn("ioctl_write", &[register as u64, value as u64], &mut out)
    }

    fn ioctl_raw(&self, code: u32, input: &[u8], output: &mut [u8]) -> HwResult<u32> {
        use windows::Win32::System::IO::DeviceIoControl;

        let mut bytes_returned: u32 = 0;
        let in_ptr = if input.is_empty() {
            None
        } else {
            Some(input.as_ptr() as *const core::ffi::c_void)
        };
        let out_ptr = if output.is_empty() {
            None
        } else {
            Some(output.as_mut_ptr() as *mut core::ffi::c_void)
        };

        // SAFETY: Input/output slices are valid for the duration of the synchronous DeviceIoControl call.
        unsafe {
            DeviceIoControl(
                self.handle,
                code,
                in_ptr,
                input.len() as u32,
                out_ptr,
                output.len() as u32,
                Some(&mut bytes_returned),
                None,
            )
        }
        .map_err(|e| HwError::Ioctl {
            device: PAWNIO_DEVICE_PATH,
            code,
            win32_error: e.code().0 as u32,
            message: e.to_string(),
        })?;

        Ok(bytes_returned)
    }
}

#[cfg(windows)]
impl Drop for PawnIoDevice {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: Handle is exclusively owned by `PawnIoDevice`.
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(not(windows))]
pub struct PawnIoDevice;

#[cfg(not(windows))]
impl PawnIoDevice {
    pub fn open() -> HwResult<Self> {
        Err(HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: "PawnIO is only available on Windows".to_string(),
        })
    }

    pub fn version(&self) -> HwResult<u32> {
        Err(HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: "Windows only".to_string(),
        })
    }

    pub fn load_binary_module(&self, _bytecode: &[u8]) -> HwResult<()> {
        Err(HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: "Windows only".to_string(),
        })
    }

    pub fn read_ec_byte(&self, _register: u8) -> HwResult<u8> {
        Err(HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: "Windows only".to_string(),
        })
    }

    pub fn write_ec_byte(&self, _register: u8, _value: u8) -> HwResult<()> {
        Err(HwError::BackendUnavailable {
            backend: "PawnIO",
            reason: "Windows only".to_string(),
        })
    }
}

/// Probes `\\.\PawnIO` availability and combines it with any matched JSON EC profile.
pub fn probe_pawnio(matched_profile: Option<&EcProfile>) -> EcTierStatus {
    let mut status = EcTierStatus {
        pawnio_present: false,
        driver_path: PAWNIO_DEVICE_PATH.to_string(),
        matched_profile_id: matched_profile.map(|p| p.profile_id.clone()),
        profile_verified: matched_profile.is_some_and(|p| p.verified),
        write_enabled: matched_profile.is_some_and(|p| p.verified && p.safety.write_enabled),
        ..Default::default()
    };

    match PawnIoDevice::open() {
        Ok(dev) => {
            status.pawnio_present = true;
            if let Ok(ver) = dev.version() {
                status.driver_version = Some(format!(
                    "{}.{}.{}",
                    (ver >> 16) & 0xFF,
                    (ver >> 8) & 0xFF,
                    ver & 0xFF
                ));
            }
            status.thinkpad_0x2f_mode =
                matched_profile.is_some_and(|p| p.protocol == crate::profile::EcFanProtocol::ThinkPad0x2F);
            if matched_profile.is_none() {
                status.notes = Some(
                    "PawnIO driver present; no matching verified EC profile in /profiles/"
                        .to_string(),
                );
            }
        }
        Err(e) => {
            status.notes = Some(e.to_string());
        }
    }

    status
}
