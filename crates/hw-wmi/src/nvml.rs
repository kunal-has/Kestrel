//! Dynamic runtime loader for NVIDIA `nvml.dll` (zero link-time dependency)
//! with a zero-wake `DEVPKEY_Device_PowerData` check so sleeping Optimus dGPUs
//! in D3cold are NEVER woken just to poll telemetry.

#[cfg(windows)]
use core::ffi::c_void;
#[cfg(windows)]
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub enum NvmlStatus {
    Sleeping,
    Unavailable(String),
    Active {
        temp_c: Option<f32>,
        power_w: Option<f32>,
    },
}

#[cfg(windows)]
type FnNvmlInitV2 = unsafe extern "system" fn() -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetHandleByIndexV2 = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetTemperature = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetPowerUsage = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;

#[cfg(windows)]
struct NvmlTable {
    get_handle: FnNvmlDeviceGetHandleByIndexV2,
    get_temp: FnNvmlDeviceGetTemperature,
    get_power: FnNvmlDeviceGetPowerUsage,
}

#[cfg(windows)]
static NVML_TABLE: OnceLock<NvmlTable> = OnceLock::new();

#[cfg(windows)]
fn nvml_dll_exists() -> bool {
    std::path::Path::new(r"C:\Windows\System32\nvml.dll").exists()
        || std::env::var_os("WINDIR")
            .map(|w| std::path::PathBuf::from(w).join("System32").join("nvml.dll").exists())
            .unwrap_or(false)
}

#[cfg(windows)]
fn nvml_table() -> Result<&'static NvmlTable, String> {
    if let Some(table) = NVML_TABLE.get() {
        return Ok(table);
    }
    use windows::core::{s, w};
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    unsafe {
        let lib = LoadLibraryW(w!("nvml.dll"))
            .or_else(|_| LoadLibraryW(w!(r"C:\Windows\System32\nvml.dll")))
            .map_err(|e| format!("LoadLibraryW(nvml.dll): {e}"))?;

        let load_res = (|| -> Result<NvmlTable, String> {
            let init: FnNvmlInitV2 = std::mem::transmute(
                GetProcAddress(lib, s!("nvmlInit_v2"))
                    .ok_or_else(|| "missing nvmlInit_v2".to_string())?,
            );
            let rc = init();
            if rc != 0 {
                return Err(format!("nvmlInit_v2 returned code {rc}"));
            }
            let get_handle: FnNvmlDeviceGetHandleByIndexV2 = std::mem::transmute(
                GetProcAddress(lib, s!("nvmlDeviceGetHandleByIndex_v2"))
                    .ok_or_else(|| "missing nvmlDeviceGetHandleByIndex_v2".to_string())?,
            );
            let get_temp: FnNvmlDeviceGetTemperature = std::mem::transmute(
                GetProcAddress(lib, s!("nvmlDeviceGetTemperature"))
                    .ok_or_else(|| "missing nvmlDeviceGetTemperature".to_string())?,
            );
            let get_power: FnNvmlDeviceGetPowerUsage = std::mem::transmute(
                GetProcAddress(lib, s!("nvmlDeviceGetPowerUsage"))
                    .ok_or_else(|| "missing nvmlDeviceGetPowerUsage".to_string())?,
            );
            Ok(NvmlTable {
                get_handle,
                get_temp,
                get_power,
            })
        })();

        match load_res {
            Ok(table) => {
                let _ = NVML_TABLE.set(table);
                Ok(NVML_TABLE.get().unwrap())
            }
            Err(err) => {
                let _ = FreeLibrary(lib);
                Err(err)
            }
        }
    }
}

/// Checks if any NVIDIA PCI display adapter (`VEN_10DE`) is currently in `D0` active state
/// via `DEVPKEY_Device_PowerData` (`PD_MostRecentPowerState` at byte offset 4).
/// Returns `Some(true)` if awake (`D0`), `Some(false)` if sleeping (`D1`–`D3`), `None` if unknown.
#[cfg(windows)]
fn is_nvidia_dgpu_awake() -> Option<bool> {
    use windows::core::GUID;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
        SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW, DIGCF_PRESENT, SP_DEVINFO_DATA,
    };
    use windows::Win32::Devices::Properties::DEVPROPTYPE;
    use windows::Win32::Foundation::DEVPROPKEY;

    // GUID_DEVCLASS_DISPLAY = {4d36e968-e325-11ce-bfc1-08002be10318}
    const GUID_DISPLAY: GUID = GUID::from_u128(0x4d36e968_e325_11ce_bfc1_08002be10318);
    // DEVPKEY_Device_PowerData = {a45c254e-df1c-4efd-8020-67d146a850e0}, pid = 32
    const DEVPKEY_POWER_DATA: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
        pid: 32,
    };

    unsafe {
        let hdev = SetupDiGetClassDevsW(Some(&GUID_DISPLAY), None, None, DIGCF_PRESENT).ok()?;
        let mut idx = 0u32;
        let mut found_nvidia = false;
        let mut any_awake = false;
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
            if !inst_id.contains("VEN_10DE") {
                continue;
            }
            found_nvidia = true;

            let mut prop_type = DEVPROPTYPE(0);
            let mut power_buf = [0u8; 64];
            let mut out_len = 0u32;
            if SetupDiGetDevicePropertyW(
                hdev,
                &info,
                &DEVPKEY_POWER_DATA,
                &mut prop_type,
                Some(&mut power_buf),
                Some(&mut out_len),
                0,
            )
            .is_ok()
                && out_len >= 8
            {
                // CM_POWER_DATA: offset 0 = PD_Size (u32), offset 4 = PD_MostRecentPowerState (u32)
                // DEVICE_POWER_STATE: 1 = PowerDeviceD0 (awake), 2..=4 = D1/D2/D3 (sleeping)
                let d_state = u32::from_le_bytes([
                    power_buf[4],
                    power_buf[5],
                    power_buf[6],
                    power_buf[7],
                ]);
                if d_state == 1 {
                    any_awake = true;
                }
            } else {
                // Unknown power state: avoid claiming sleeping falsely.
                let _ = SetupDiDestroyDeviceInfoList(hdev);
                return None;
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(hdev);
        if found_nvidia {
            Some(any_awake)
        } else {
            None
        }
    }
}

/// Checks whether `nvml.dll` is present on disk WITHOUT calling `nvmlInit_v2`
/// (prevents waking a sleeping discrete GPU during startup probing).
pub fn has_nvml() -> bool {
    #[cfg(windows)]
    {
        nvml_dll_exists()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Queries NVIDIA GPU temperature and power WITHOUT waking a D3cold dGPU.
pub fn sample_nvml_detailed() -> NvmlStatus {
    #[cfg(windows)]
    {
        if !nvml_dll_exists() {
            return NvmlStatus::Unavailable("nvml.dll not installed".to_string());
        }
        // Zero-wake power-state guard BEFORE touching NVML!
        if matches!(is_nvidia_dgpu_awake(), Some(false)) {
            return NvmlStatus::Sleeping;
        }
        let tbl = match nvml_table() {
            Ok(t) => t,
            Err(e) => return NvmlStatus::Unavailable(e),
        };
        let mut dev: *mut c_void = std::ptr::null_mut();
        let h_rc = unsafe { (tbl.get_handle)(0, &mut dev) };
        if h_rc != 0 || dev.is_null() {
            return NvmlStatus::Unavailable(format!("nvmlDeviceGetHandleByIndex_v2 code {h_rc}"));
        }
        let mut temp_c = 0u32;
        let t_rc = unsafe { (tbl.get_temp)(dev, 0, &mut temp_c) };
        let temp = if t_rc == 0 && (10..=120).contains(&temp_c) {
            Some(temp_c as f32)
        } else {
            None
        };
        let mut power_mw = 0u32;
        let p_rc = unsafe { (tbl.get_power)(dev, &mut power_mw) };
        let power = if p_rc == 0 && power_mw < 500_000 {
            Some((power_mw as f32 / 1000.0 * 10.0).round() / 10.0)
        } else {
            None
        };
        if temp.is_none() && power.is_none() {
            NvmlStatus::Unavailable(format!("temp_rc={t_rc}, power_rc={p_rc}"))
        } else {
            NvmlStatus::Active {
                temp_c: temp,
                power_w: power,
            }
        }
    }
    #[cfg(not(windows))]
    {
        NvmlStatus::Unavailable("Windows only".to_string())
    }
}

/// Convenience tuple wrapper returning `(gpu_temp_c, gpu_power_watts)`.
pub fn sample_nvml_gpu() -> (Option<f32>, Option<f32>) {
    match sample_nvml_detailed() {
        NvmlStatus::Active { temp_c, power_w } => (temp_c, power_w),
        _ => (None, None),
    }
}
