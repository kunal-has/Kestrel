//! Dynamic runtime loader for NVIDIA `nvml.dll` (zero link-time dependency,
//! strictly `LOAD_LIBRARY_SEARCH_SYSTEM32`) with a zero-wake `DEVPKEY_Device_PowerData`
//! check so sleeping Optimus dGPUs in D3cold are NEVER woken just to poll telemetry.
//!
//! Also exposes optional safe GPU tuning APIs (power limit, core/mem VF clock offsets,
//! locked boost clocks) probed dynamically via `GetProcAddress`.

#[cfg(windows)]
use core::ffi::c_void;
#[cfg(windows)]
use std::sync::OnceLock;

use hw_core::{GpuTuningCaps, GpuTuningProfile};

#[derive(Debug, Clone)]
pub enum NvmlStatus {
    Sleeping,
    Unavailable(String),
    Active {
        temp_c: Option<f32>,
        power_w: Option<f32>,
        core_clock_mhz: Option<u32>,
        mem_clock_mhz: Option<u32>,
        util_pct: Option<u8>,
        vram_used_mb: Option<u64>,
        vram_total_mb: Option<u64>,
    },
}

#[cfg(windows)]
#[repr(C)]
struct NvmlUtilization {
    gpu: u32,
    memory: u32,
}

#[cfg(windows)]
#[repr(C)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

#[cfg(windows)]
type FnNvmlInitV2 = unsafe extern "system" fn() -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetHandleByIndexV2 = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetName = unsafe extern "system" fn(*mut c_void, *mut u8, u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetTemperature = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetPowerUsage = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetClockInfo = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetUtilizationRates =
    unsafe extern "system" fn(*mut c_void, *mut NvmlUtilization) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetMemoryInfo = unsafe extern "system" fn(*mut c_void, *mut NvmlMemory) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetU32 = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetU32Pair = unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceSetU32 = unsafe extern "system" fn(*mut c_void, u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetTempThreshold = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetI32 = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceSetI32 = unsafe extern "system" fn(*mut c_void, i32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceGetI32Pair = unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceSetU32Pair = unsafe extern "system" fn(*mut c_void, u32, u32) -> i32;
#[cfg(windows)]
type FnNvmlDeviceVoid = unsafe extern "system" fn(*mut c_void) -> i32;

#[cfg(windows)]
struct NvmlTable {
    get_handle: FnNvmlDeviceGetHandleByIndexV2,
    get_temp: FnNvmlDeviceGetTemperature,
    get_power: FnNvmlDeviceGetPowerUsage,
    get_name: Option<FnNvmlDeviceGetName>,
    get_clock: Option<FnNvmlDeviceGetClockInfo>,
    get_util: Option<FnNvmlDeviceGetUtilizationRates>,
    get_mem: Option<FnNvmlDeviceGetMemoryInfo>,
    get_power_limit: Option<FnNvmlDeviceGetU32>,
    get_default_power_limit: Option<FnNvmlDeviceGetU32>,
    get_power_constraints: Option<FnNvmlDeviceGetU32Pair>,
    set_power_limit: Option<FnNvmlDeviceSetU32>,
    get_temp_threshold: Option<FnNvmlDeviceGetTempThreshold>,
    get_gpc_offset: Option<FnNvmlDeviceGetI32>,
    set_gpc_offset: Option<FnNvmlDeviceSetI32>,
    get_gpc_min_max: Option<FnNvmlDeviceGetI32Pair>,
    get_mem_offset: Option<FnNvmlDeviceGetI32>,
    set_mem_offset: Option<FnNvmlDeviceSetI32>,
    get_mem_min_max: Option<FnNvmlDeviceGetI32Pair>,
    set_locked_clocks: Option<FnNvmlDeviceSetU32Pair>,
    reset_locked_clocks: Option<FnNvmlDeviceVoid>,
}

#[cfg(windows)]
static NVML_TABLE: OnceLock<NvmlTable> = OnceLock::new();

#[cfg(windows)]
fn nvml_dll_exists() -> bool {
    hw_core::system32_dir().join("nvml.dll").exists()
}

#[cfg(windows)]
fn nvml_rc_msg(rc: i32) -> String {
    match rc {
        0 => "OK".to_string(),
        2 => "Invalid argument (code 2)".to_string(),
        3 => "Locked / not supported by driver or VBIOS (code 3)".to_string(),
        4 => "Permission denied — run as Administrator (code 4)".to_string(),
        6 => "GPU not found (code 6)".to_string(),
        9 => "Driver not loaded (code 9)".to_string(),
        _ => format!("NVML driver error (code {rc})"),
    }
}

#[cfg(windows)]
fn nvml_table() -> Result<&'static NvmlTable, String> {
    if let Some(table) = NVML_TABLE.get() {
        return Ok(table);
    }
    use windows::core::{s, w, PCSTR};
    use windows::Win32::Foundation::{FreeLibrary, HMODULE};
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };

    unsafe fn opt_sym<T: Copy>(lib: HMODULE, name: PCSTR) -> Option<T> {
        let addr = GetProcAddress(lib, name)?;
        Some(std::mem::transmute_copy(&addr))
    }

    unsafe {
        // Strictly load from System32 only (prevents DLL search-order hijacking).
        let lib = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            .map_err(|e| format!("LoadLibraryExW(nvml.dll): {e}"))?;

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
                get_name: opt_sym(lib, s!("nvmlDeviceGetName")),
                get_clock: opt_sym(lib, s!("nvmlDeviceGetClockInfo")),
                get_util: opt_sym(lib, s!("nvmlDeviceGetUtilizationRates")),
                get_mem: opt_sym(lib, s!("nvmlDeviceGetMemoryInfo")),
                get_power_limit: opt_sym(lib, s!("nvmlDeviceGetPowerManagementLimit")),
                get_default_power_limit: opt_sym(lib, s!("nvmlDeviceGetPowerManagementDefaultLimit")),
                get_power_constraints: opt_sym(
                    lib,
                    s!("nvmlDeviceGetPowerManagementLimitConstraints"),
                ),
                set_power_limit: opt_sym(lib, s!("nvmlDeviceSetPowerManagementLimit")),
                get_temp_threshold: opt_sym(lib, s!("nvmlDeviceGetTemperatureThreshold")),
                get_gpc_offset: opt_sym(lib, s!("nvmlDeviceGetGpcClkVfOffset")),
                set_gpc_offset: opt_sym(lib, s!("nvmlDeviceSetGpcClkVfOffset")),
                get_gpc_min_max: opt_sym(lib, s!("nvmlDeviceGetGpcClkMinMaxVfOffset")),
                get_mem_offset: opt_sym(lib, s!("nvmlDeviceGetMemClkVfOffset")),
                set_mem_offset: opt_sym(lib, s!("nvmlDeviceSetMemClkVfOffset")),
                get_mem_min_max: opt_sym(lib, s!("nvmlDeviceGetMemClkMinMaxVfOffset")),
                set_locked_clocks: opt_sym(lib, s!("nvmlDeviceSetGpuLockedClocks")),
                reset_locked_clocks: opt_sym(lib, s!("nvmlDeviceResetGpuLockedClocks")),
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
#[cfg(windows)]
fn is_nvidia_dgpu_awake() -> Option<bool> {
    use windows::core::GUID;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
        SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW, DIGCF_PRESENT, SP_DEVINFO_DATA,
    };
    use windows::Win32::Devices::Properties::DEVPROPTYPE;
    use windows::Win32::Foundation::DEVPROPKEY;

    const GUID_DISPLAY: GUID = GUID::from_u128(0x4d36e968_e325_11ce_bfc1_08002be10318);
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

/// Checks whether `nvml.dll` is present on disk WITHOUT calling `nvmlInit_v2`.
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

/// Queries NVIDIA GPU temperature, power, clocks, utilization, and VRAM WITHOUT waking D3cold.
pub fn sample_nvml_detailed() -> NvmlStatus {
    #[cfg(windows)]
    {
        if !nvml_dll_exists() {
            return NvmlStatus::Unavailable("nvml.dll not installed".to_string());
        }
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

        let core_clock_mhz = tbl.get_clock.and_then(|f| {
            let mut mhz = 0u32;
            (unsafe { f(dev, 0, &mut mhz) } == 0 && mhz > 0).then_some(mhz)
        });
        let mem_clock_mhz = tbl.get_clock.and_then(|f| {
            let mut mhz = 0u32;
            (unsafe { f(dev, 2, &mut mhz) } == 0 && mhz > 0).then_some(mhz)
        });
        let util_pct = tbl.get_util.and_then(|f| {
            let mut u = NvmlUtilization { gpu: 0, memory: 0 };
            (unsafe { f(dev, &mut u) } == 0).then_some(u.gpu.min(100) as u8)
        });
        let (vram_used_mb, vram_total_mb) = tbl
            .get_mem
            .and_then(|f| {
                let mut m = NvmlMemory {
                    total: 0,
                    free: 0,
                    used: 0,
                };
                if unsafe { f(dev, &mut m) } == 0 && m.total > 0 {
                    Some((Some(m.used / (1024 * 1024)), Some(m.total / (1024 * 1024))))
                } else {
                    None
                }
            })
            .unwrap_or((None, None));

        if temp.is_none() && power.is_none() && core_clock_mhz.is_none() {
            NvmlStatus::Unavailable(format!("temp_rc={t_rc}, power_rc={p_rc}"))
        } else {
            NvmlStatus::Active {
                temp_c: temp,
                power_w: power,
                core_clock_mhz,
                mem_clock_mhz,
                util_pct,
                vram_used_mb,
                vram_total_mb,
            }
        }
    }
    #[cfg(not(windows))]
    {
        NvmlStatus::Unavailable("Windows only".to_string())
    }
}

/// Probes safe GPU tuning capabilities (power limits, clock offsets, locked clocks)
/// without waking a sleeping Optimus dGPU.
pub fn probe_nvml_tuning_caps() -> GpuTuningCaps {
    #[cfg(windows)]
    {
        let mut caps = GpuTuningCaps {
            nvml_present: nvml_dll_exists(),
            nvapi_present: crate::nvapi::has_nvapi(),
            ..Default::default()
        };
        if !caps.nvml_present && !caps.nvapi_present {
            caps.driver_note = Some("No NVIDIA NVML/NVAPI driver detected".to_string());
            return caps;
        }
        if matches!(is_nvidia_dgpu_awake(), Some(false)) {
            caps.gpu_sleeping = true;
            caps.driver_note =
                Some("dGPU is asleep in D3cold — keeping it asleep to save battery.".to_string());
            return caps;
        }

        // 1. Primary consumer GeForce tuning engine: NVAPI (exact MSI Afterburner path!)
        let nvapi_caps = crate::nvapi::probe_nvapi_caps();
        if nvapi_caps.available {
            caps.nvapi_present = true;
            if !nvapi_caps.gpu_name.is_empty() {
                caps.gpu_name = nvapi_caps.gpu_name.clone();
            }
            if nvapi_caps.core_offset_supported {
                caps.core_offset_supported = true;
                caps.core_offset_min_mhz = nvapi_caps.core_offset_min_mhz;
                caps.core_offset_max_mhz = nvapi_caps.core_offset_max_mhz;
                caps.current_core_offset_mhz = nvapi_caps.current_core_offset_mhz;
            }
            if nvapi_caps.mem_offset_supported {
                caps.mem_offset_supported = true;
                caps.mem_offset_min_mhz = nvapi_caps.mem_offset_min_mhz;
                caps.mem_offset_max_mhz = nvapi_caps.mem_offset_max_mhz;
                caps.current_mem_offset_mhz = nvapi_caps.current_mem_offset_mhz;
            }
            if nvapi_caps.temp_limit_supported {
                caps.temp_limit_supported = true;
                caps.min_temp_limit_c = Some(nvapi_caps.temp_limit_min_c);
                caps.default_temp_limit_c = Some(nvapi_caps.temp_limit_default_c);
                caps.max_temp_limit_c = Some(nvapi_caps.temp_limit_max_c);
                caps.current_temp_limit_c = Some(nvapi_caps.current_temp_limit_c);
                caps.thermal_limit_c = Some(nvapi_caps.current_temp_limit_c);
            }
        }

        // 2. Supplement with NVML (locked boost clocks, wattage limits, fallback offsets)
        let tbl = match nvml_table() {
            Ok(t) => t,
            Err(e) => {
                if !caps.nvapi_present {
                    caps.driver_note = Some(e);
                }
                return caps;
            }
        };
        let mut dev: *mut c_void = std::ptr::null_mut();
        if unsafe { (tbl.get_handle)(0, &mut dev) } != 0 || dev.is_null() {
            if !caps.nvapi_present {
                caps.driver_note = Some("Could not acquire GPU handle via NVML".to_string());
            }
            return caps;
        }

        if caps.gpu_name.is_empty() {
            if let Some(f) = tbl.get_name {
                let mut buf = [0u8; 96];
                if unsafe { f(dev, buf.as_mut_ptr(), buf.len() as u32) } == 0 {
                    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                    caps.gpu_name = String::from_utf8_lossy(&buf[..end]).trim().to_string();
                }
            }
        }

        if let (Some(get_lim), Some(get_con)) = (tbl.get_power_limit, tbl.get_power_constraints) {
            let mut cur_mw = 0u32;
            let mut min_mw = 0u32;
            let mut max_mw = 0u32;
            let ok_cur = unsafe { get_lim(dev, &mut cur_mw) } == 0;
            let ok_con = unsafe { get_con(dev, &mut min_mw, &mut max_mw) } == 0;
            if ok_cur {
                caps.current_power_limit_w = Some((cur_mw as f32 / 1000.0).round());
            }
            if let Some(get_def) = tbl.get_default_power_limit {
                let mut def_mw = 0u32;
                if unsafe { get_def(dev, &mut def_mw) } == 0 {
                    caps.default_power_limit_w = Some((def_mw as f32 / 1000.0).round());
                }
            }
            if ok_cur && ok_con && max_mw > min_mw && tbl.set_power_limit.is_some() {
                caps.min_power_limit_w = Some((min_mw as f32 / 1000.0).round());
                caps.max_power_limit_w = Some((max_mw as f32 / 1000.0).round());
                caps.power_limit_supported = true;
            }
        }

        if let Some(get_t) = tbl.get_temp_threshold {
            let mut t = 0u32;
            // 3 = NVML_TEMPERATURE_THRESHOLD_GPU_MAX (fallback 1 = SLOWDOWN)
            if (unsafe { get_t(dev, 3, &mut t) } == 0 || unsafe { get_t(dev, 1, &mut t) } == 0)
                && (50..=115).contains(&t)
            {
                caps.thermal_limit_c = Some(t);
            }
        }

        let mut cur_core_ok = false;
        if let Some(get_off) = tbl.get_gpc_offset {
            let mut cur = 0i32;
            if unsafe { get_off(dev, &mut cur) } == 0 {
                caps.current_core_offset_mhz = cur;
                cur_core_ok = true;
            }
        }
        if let Some(get_mm) = tbl.get_gpc_min_max {
            let mut lo = 0i32;
            let mut hi = 0i32;
            if unsafe { get_mm(dev, &mut lo, &mut hi) } == 0 && hi > lo && tbl.set_gpc_offset.is_some()
            {
                caps.core_offset_supported = true;
                caps.core_offset_min_mhz = lo.max(-350);
                caps.core_offset_max_mhz = hi.min(300);
            }
        }
        // Fallback for laptop drivers that support SetGpcClkVfOffset without exporting MinMax query.
        if !caps.core_offset_supported && cur_core_ok && tbl.set_gpc_offset.is_some() {
            caps.core_offset_supported = true;
            caps.core_offset_min_mhz = -250;
            caps.core_offset_max_mhz = 200;
        }
        // Final no-op check: only enable if driver actually exports SetGpcClkVfOffset and accepts it.
        if !caps.core_offset_supported {
            if let Some(set_off) = tbl.set_gpc_offset {
                if unsafe { set_off(dev, caps.current_core_offset_mhz) } == 0 {
                    caps.core_offset_supported = true;
                    caps.core_offset_min_mhz = -250;
                    caps.core_offset_max_mhz = 200;
                }
            }
        }

        let mut cur_mem_ok = false;
        if let Some(get_off) = tbl.get_mem_offset {
            let mut cur = 0i32;
            if unsafe { get_off(dev, &mut cur) } == 0 {
                caps.current_mem_offset_mhz = cur;
                cur_mem_ok = true;
            }
        }
        if let Some(get_mm) = tbl.get_mem_min_max {
            let mut lo = 0i32;
            let mut hi = 0i32;
            if unsafe { get_mm(dev, &mut lo, &mut hi) } == 0 && hi > lo && tbl.set_mem_offset.is_some()
            {
                caps.mem_offset_supported = true;
                caps.mem_offset_min_mhz = lo.max(-600);
                caps.mem_offset_max_mhz = hi.min(1200);
            }
        }
        // Fallback for laptop drivers that support SetMemClkVfOffset without exporting MinMax query.
        if !caps.mem_offset_supported && cur_mem_ok && tbl.set_mem_offset.is_some() {
            caps.mem_offset_supported = true;
            caps.mem_offset_min_mhz = -500;
            caps.mem_offset_max_mhz = 800;
        }
        // Final no-op check: only enable if driver actually exports SetMemClkVfOffset and accepts it.
        if !caps.mem_offset_supported {
            if let Some(set_off) = tbl.set_mem_offset {
                if unsafe { set_off(dev, caps.current_mem_offset_mhz) } == 0 {
                    caps.mem_offset_supported = true;
                    caps.mem_offset_min_mhz = -500;
                    caps.mem_offset_max_mhz = 800;
                }
            }
        }

        caps.clock_lock_supported = tbl.set_locked_clocks.is_some() && tbl.reset_locked_clocks.is_some();
        if !caps.power_limit_supported
            && !caps.core_offset_supported
            && !caps.mem_offset_supported
            && !caps.temp_limit_supported
        {
            caps.driver_note = Some(
                "Driver/VBIOS locks raw offsets on this GPU. Locked boost clock & Thermal Modes remain available."
                    .to_string(),
            );
        }
        caps
    }
    #[cfg(not(windows))]
    {
        GpuTuningCaps::default()
    }
}

/// Applies a sanitized GPU tuning profile via NVAPI (primary Afterburner path) + NVML,
/// returning a concise status summary.
pub fn apply_nvml_tuning(profile: &GpuTuningProfile) -> Result<String, String> {
    #[cfg(windows)]
    {
        let caps = probe_nvml_tuning_caps();
        if caps.gpu_sleeping {
            return Err("dGPU is sleeping in D3cold — launch a GPU app or switch MUX first.".to_string());
        }
        if !caps.nvml_present && !caps.nvapi_present {
            return Err("NVIDIA NVAPI/NVML driver not available.".to_string());
        }

        let safe = profile.clone().sanitized(Some(&caps));
        let mut applied = Vec::new();
        let mut errors = Vec::new();

        // 1. Core & Memory Clock Offsets — NVAPI P-States 2.0 FIRST (works on consumer GeForce laptops!)
        let mut clocks_done_via_nvapi = false;
        if caps.nvapi_present && (caps.core_offset_supported || caps.mem_offset_supported) {
            let c_arg = caps.core_offset_supported.then_some(safe.core_offset_mhz);
            let m_arg = caps.mem_offset_supported.then_some(safe.mem_offset_mhz);
            match crate::nvapi::nvapi_set_clock_offsets(c_arg, m_arg) {
                Ok(()) => {
                    clocks_done_via_nvapi = true;
                    if let Some(c) = c_arg {
                        applied.push(format!("Core {c:+} MHz"));
                    }
                    if let Some(m) = m_arg {
                        applied.push(format!("VRAM {m:+} MHz"));
                    }
                }
                Err(e) => {
                    errors.push(format!("NVAPI clocks: {e}"));
                }
            }
        }

        // 2. Temperature Target Limit (°C) via NVAPI
        if caps.temp_limit_supported {
            if let Some(tc) = safe.temp_limit_c {
                match crate::nvapi::nvapi_set_temp_limit_c(tc) {
                    Ok(()) => applied.push(format!("Temp Limit {tc}°C")),
                    Err(e) => errors.push(format!("Temp limit: {e}")),
                }
            }
        }

        // 3. NVML fallback offsets + Power Limit (W) + Boost Clock Cap (MHz)
        if let Ok(tbl) = nvml_table() {
            let mut dev: *mut c_void = std::ptr::null_mut();
            if unsafe { (tbl.get_handle)(0, &mut dev) } == 0 && !dev.is_null() {
                if !clocks_done_via_nvapi && caps.core_offset_supported {
                    if let Some(f) = tbl.set_gpc_offset {
                        let r = unsafe { f(dev, safe.core_offset_mhz) };
                        if r == 0 {
                            applied.push(format!("Core {:+} MHz", safe.core_offset_mhz));
                        } else if errors.is_empty() {
                            errors.push(format!("Core offset: {}", nvml_rc_msg(r)));
                        }
                    }
                }
                if !clocks_done_via_nvapi && caps.mem_offset_supported {
                    if let Some(f) = tbl.set_mem_offset {
                        let r = unsafe { f(dev, safe.mem_offset_mhz) };
                        if r == 0 {
                            applied.push(format!("VRAM {:+} MHz", safe.mem_offset_mhz));
                        } else if errors.is_empty() {
                            errors.push(format!("VRAM offset: {}", nvml_rc_msg(r)));
                        }
                    }
                }
                if caps.power_limit_supported {
                    if let (Some(pw), Some(f)) = (safe.power_limit_w, tbl.set_power_limit) {
                        let mw = (pw.round() as u32) * 1000;
                        let r = unsafe { f(dev, mw) };
                        if r == 0 {
                            applied.push(format!("Power {:.0}W", pw));
                        } else if r != 3 {
                            errors.push(format!("Power limit: {}", nvml_rc_msg(r)));
                        }
                    }
                }
                if caps.clock_lock_supported {
                    if let Some(max_clk) = safe.lock_max_clock_mhz {
                        if let Some(f) = tbl.set_locked_clocks {
                            let r = unsafe { f(dev, 210, max_clk) };
                            if r == 0 {
                                applied.push(format!("Max Clock {max_clk} MHz"));
                            } else {
                                errors.push(format!("Clock cap: {}", nvml_rc_msg(r)));
                            }
                        }
                    } else if let Some(f) = tbl.reset_locked_clocks {
                        if unsafe { f(dev) } == 0 && applied.is_empty() && errors.is_empty() {
                            applied.push("Unlocked boost clock (Stock)".to_string());
                        }
                    }
                }
            }
        }

        if applied.is_empty() && !errors.is_empty() {
            Err(errors.join(" · "))
        } else if !errors.is_empty() {
            Ok(format!(
                "Applied {} (note: {})",
                applied.join(" · "),
                errors.join(", ")
            ))
        } else if applied.is_empty() {
            Ok("No writable tuning knobs on this GPU driver.".to_string())
        } else {
            Ok(format!("Applied {}", applied.join(" · ")))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = profile;
        Err("Windows only".to_string())
    }
}

/// Resets GPU core/memory offsets, temp limit, locked clocks, and power limit back to stock.
pub fn reset_nvml_tuning() -> Result<String, String> {
    #[cfg(windows)]
    {
        let caps = probe_nvml_tuning_caps();
        if caps.gpu_sleeping || (!caps.nvml_present && !caps.nvapi_present) {
            return Ok("Reset profile to stock defaults.".to_string());
        }
        if caps.nvapi_present {
            let _ = crate::nvapi::nvapi_set_clock_offsets(Some(0), Some(0));
            if let Some(def_t) = caps.default_temp_limit_c {
                let _ = crate::nvapi::nvapi_set_temp_limit_c(def_t);
            }
        }
        if let Ok(tbl) = nvml_table() {
            let mut dev: *mut c_void = std::ptr::null_mut();
            if unsafe { (tbl.get_handle)(0, &mut dev) } == 0 && !dev.is_null() {
                if let Some(f) = tbl.set_gpc_offset {
                    let _ = unsafe { f(dev, 0) };
                }
                if let Some(f) = tbl.set_mem_offset {
                    let _ = unsafe { f(dev, 0) };
                }
                if let Some(f) = tbl.reset_locked_clocks {
                    let _ = unsafe { f(dev) };
                }
                if let (Some(def_w), Some(f)) = (caps.default_power_limit_w, tbl.set_power_limit) {
                    let _ = unsafe { f(dev, (def_w.round() as u32) * 1000) };
                }
            }
        }
        Ok("Restored GPU to factory stock clocks, temp & power limits.".to_string())
    }
    #[cfg(not(windows))]
    {
        Err("Windows only".to_string())
    }
}

/// Convenience tuple wrapper returning `(gpu_temp_c, gpu_power_watts)`.
pub fn sample_nvml_gpu() -> (Option<f32>, Option<f32>) {
    match sample_nvml_detailed() {
        NvmlStatus::Active {
            temp_c, power_w, ..
        } => (temp_c, power_w),
        _ => (None, None),
    }
}
