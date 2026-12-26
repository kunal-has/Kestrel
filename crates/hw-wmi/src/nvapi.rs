//! Native NVIDIA `nvapi64.dll` dynamic loader (`LOAD_LIBRARY_SEARCH_SYSTEM32`, zero link-time deps).
//!
//! Uses the exact same driver interface MSI Afterburner uses on Windows consumer GeForce GPUs:
//! - `NvAPI_GPU_GetPstates20` / `NvAPI_GPU_SetPstates20` (Core & Memory clock offsets in kHz, Voltage offset)
//! - `NvAPI_GPU_ClientPowerPoliciesGetInfo` / `GetStatus` / `SetStatus` (Power limit %)
//! - `NvAPI_GPU_ClientThermalPoliciesGetInfo` / `GetStatus` / `SetStatus` (Temperature limit °C)
//!
//! Never wakes a sleeping Optimus dGPU in D3cold (caller guards with `is_nvidia_dgpu_awake()`).

#[cfg(windows)]
use core::ffi::c_void;
#[cfg(windows)]
use std::sync::OnceLock;

/// Live NVAPI capability & state snapshot for GPU 0.
#[derive(Debug, Clone, Default)]
pub struct NvapiCaps {
    pub available: bool,
    pub gpu_name: String,
    pub core_offset_supported: bool,
    pub core_offset_min_mhz: i32,
    pub core_offset_max_mhz: i32,
    pub current_core_offset_mhz: i32,
    pub mem_offset_supported: bool,
    pub mem_offset_min_mhz: i32,
    pub mem_offset_max_mhz: i32,
    pub current_mem_offset_mhz: i32,
    pub power_pct_supported: bool,
    pub power_pct_min: u32,
    pub power_pct_default: u32,
    pub power_pct_max: u32,
    pub current_power_pct: u32,
    pub temp_limit_supported: bool,
    pub temp_limit_min_c: u32,
    pub temp_limit_default_c: u32,
    pub temp_limit_max_c: u32,
    pub current_temp_limit_c: u32,
}

#[cfg(windows)]
mod win {
    use super::*;
    use windows::core::{s, w};
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };

    const ID_INITIALIZE: u32 = 0x0150E828;
    const ID_ENUM_PHYSICAL_GPUS: u32 = 0xE5AC921F;
    const ID_GPU_GET_FULL_NAME: u32 = 0xCEEE8E9F;
    const ID_GPU_GET_PSTATES20: u32 = 0x6FF81213;
    const ID_GPU_SET_PSTATES20: u32 = 0x0F4DAE6B;
    const ID_GPU_POWER_POLICIES_GET_INFO: u32 = 0x34206D86;
    const ID_GPU_POWER_POLICIES_GET_STATUS: u32 = 0x70916171;
    const ID_GPU_POWER_POLICIES_SET_STATUS: u32 = 0xAD95F5ED;
    const ID_GPU_THERMAL_POLICIES_GET_INFO: u32 = 0x0D258BB5;
    const ID_GPU_THERMAL_POLICIES_GET_STATUS: u32 = 0xE9C425A1;
    const ID_GPU_THERMAL_POLICIES_SET_STATUS: u32 = 0x34C0B13D;

    pub const NVAPI_GPU_PUBLIC_CLOCK_GRAPHICS: u32 = 0;
    pub const NVAPI_GPU_PUBLIC_CLOCK_MEMORY: u32 = 4;

    const NVAPI_MAX_PHYSICAL_GPUS: usize = 64;
    const NVAPI_MAX_PSTATE20_PSTATES: usize = 16;
    const NVAPI_MAX_PSTATE20_CLOCKS: usize = 8;
    const NVAPI_MAX_PSTATE20_BASE_VOLTAGES: usize = 4;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvParamDelta {
        pub value: i32,
        pub min: i32,
        pub max: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPstate20ClockEntry {
        pub domain_id: u32,
        pub type_id: u32,
        pub is_editable: u32,
        pub freq_delta_khz: NvParamDelta,
        // Union: single { freq_khz } or range { min_freq, max_freq, domain_id, min_v, max_v }
        pub data: [u32; 5],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPstate20BaseVoltageEntry {
        pub domain_id: u32,
        pub is_editable: u32,
        pub volt_uv: u32,
        pub volt_delta_uv: NvParamDelta,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPstate20Entry {
        pub pstate_id: u32,
        pub is_editable: u32,
        pub clocks: [NvPstate20ClockEntry; NVAPI_MAX_PSTATE20_CLOCKS],
        pub base_voltages: [NvPstate20BaseVoltageEntry; NVAPI_MAX_PSTATE20_BASE_VOLTAGES],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPstate20Ov {
        pub num_voltages: u32,
        pub voltages: [NvPstate20BaseVoltageEntry; NVAPI_MAX_PSTATE20_BASE_VOLTAGES],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvPstates20InfoV2 {
        pub version: u32,
        pub is_editable: u32,
        pub num_pstates: u32,
        pub num_clocks: u32,
        pub num_base_voltages: u32,
        pub pstates: [NvPstate20Entry; NVAPI_MAX_PSTATE20_PSTATES],
        pub ov: NvPstate20Ov,
    }

    impl Default for NvPstates20InfoV2 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (2 << 16),
                is_editable: 0,
                num_pstates: 0,
                num_clocks: 0,
                num_base_voltages: 0,
                pstates: [NvPstate20Entry::default(); NVAPI_MAX_PSTATE20_PSTATES],
                ov: NvPstate20Ov::default(),
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvPstates20InfoV1 {
        pub version: u32,
        pub is_editable: u32,
        pub num_pstates: u32,
        pub num_clocks: u32,
        pub num_base_voltages: u32,
        pub pstates: [NvPstate20Entry; NVAPI_MAX_PSTATE20_PSTATES],
    }

    impl Default for NvPstates20InfoV1 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (1 << 16),
                is_editable: 0,
                num_pstates: 0,
                num_clocks: 0,
                num_base_voltages: 0,
                pstates: [NvPstate20Entry::default(); NVAPI_MAX_PSTATE20_PSTATES],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPowerPolicyInfoEntry {
        pub pstate: u32,
        pub rsvd0: [u32; 2],
        pub min_power: u32, // percentage * 1000 (e.g. 50000 = 50%)
        pub rsvd1: [u32; 2],
        pub def_power: u32,
        pub rsvd2: [u32; 2],
        pub max_power: u32,
        pub rsvd3: [u32; 2],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvPowerPoliciesInfoV1 {
        pub version: u32,
        pub valid: u8,
        pub count: u8,
        pub pad: [u8; 2],
        pub entries: [NvPowerPolicyInfoEntry; 4],
    }

    impl Default for NvPowerPoliciesInfoV1 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (1 << 16),
                valid: 0,
                count: 0,
                pad: [0; 2],
                entries: [NvPowerPolicyInfoEntry::default(); 4],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvPowerPolicyStatusEntry {
        pub rsvd0: u32,
        pub rsvd1: u32,
        pub power: u32, // percentage * 1000
        pub rsvd2: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvPowerPoliciesStatusV1 {
        pub version: u32,
        pub count: u32,
        pub entries: [NvPowerPolicyStatusEntry; 4],
    }

    impl Default for NvPowerPoliciesStatusV1 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (1 << 16),
                count: 0,
                entries: [NvPowerPolicyStatusEntry::default(); 4],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvThermalPolicyInfoEntry {
        pub controller: u32,
        pub rsvd0: u32,
        pub min_temp: i32, // deg C << 8
        pub def_temp: i32, // deg C << 8
        pub max_temp: i32, // deg C << 8
        pub default_flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvThermalPoliciesInfoV2 {
        pub version: u32,
        pub flags: u32,
        pub entries: [NvThermalPolicyInfoEntry; 4],
    }

    impl Default for NvThermalPoliciesInfoV2 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (2 << 16),
                flags: 0,
                entries: [NvThermalPolicyInfoEntry::default(); 4],
            }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct NvThermalPolicyStatusEntry {
        pub controller: u32,
        pub value: u32, // deg C << 8
        pub flags: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct NvThermalPoliciesStatusV2 {
        pub version: u32,
        pub flags: u32,
        pub entries: [NvThermalPolicyStatusEntry; 4],
    }

    impl Default for NvThermalPoliciesStatusV2 {
        fn default() -> Self {
            Self {
                version: (std::mem::size_of::<Self>() as u32) | (2 << 16),
                flags: 0,
                entries: [NvThermalPolicyStatusEntry::default(); 4],
            }
        }
    }

    type FnQueryInterface = unsafe extern "C" fn(u32) -> *const c_void;
    type FnInit = unsafe extern "C" fn() -> i32;
    type FnEnumGpus = unsafe extern "C" fn(*mut [*mut c_void; NVAPI_MAX_PHYSICAL_GPUS], *mut u32) -> i32;
    type FnGetName = unsafe extern "C" fn(*mut c_void, *mut [u8; 64]) -> i32;
    type FnGetPstates20 = unsafe extern "C" fn(*mut c_void, *mut NvPstates20InfoV2) -> i32;
    type FnSetPstates20 = unsafe extern "C" fn(*mut c_void, *const NvPstates20InfoV1) -> i32;
    type FnPowerGetInfo = unsafe extern "C" fn(*mut c_void, *mut NvPowerPoliciesInfoV1) -> i32;
    type FnPowerGetStatus = unsafe extern "C" fn(*mut c_void, *mut NvPowerPoliciesStatusV1) -> i32;
    type FnPowerSetStatus = unsafe extern "C" fn(*mut c_void, *const NvPowerPoliciesStatusV1) -> i32;
    type FnThermalGetInfo = unsafe extern "C" fn(*mut c_void, *mut NvThermalPoliciesInfoV2) -> i32;
    type FnThermalGetStatus = unsafe extern "C" fn(*mut c_void, *mut NvThermalPoliciesStatusV2) -> i32;
    type FnThermalSetStatus = unsafe extern "C" fn(*mut c_void, *const NvThermalPoliciesStatusV2) -> i32;

    pub struct NvapiTable {
        pub enum_gpus: FnEnumGpus,
        pub get_name: Option<FnGetName>,
        pub get_pstates20: Option<FnGetPstates20>,
        pub set_pstates20: Option<FnSetPstates20>,
        pub power_get_info: Option<FnPowerGetInfo>,
        pub power_get_status: Option<FnPowerGetStatus>,
        pub power_set_status: Option<FnPowerSetStatus>,
        pub thermal_get_info: Option<FnThermalGetInfo>,
        pub thermal_get_status: Option<FnThermalGetStatus>,
        pub thermal_set_status: Option<FnThermalSetStatus>,
    }

    static NVAPI_TABLE: OnceLock<NvapiTable> = OnceLock::new();

    pub fn nvapi_dll_exists() -> bool {
        hw_core::system32_dir().join("nvapi64.dll").exists()
    }

    pub fn nvapi_table() -> Result<&'static NvapiTable, String> {
        if let Some(t) = NVAPI_TABLE.get() {
            return Ok(t);
        }
        unsafe fn qi<T: Copy>(query: FnQueryInterface, id: u32) -> Option<T> {
            let p = query(id);
            if p.is_null() {
                None
            } else {
                Some(std::mem::transmute_copy(&p))
            }
        }
        unsafe {
            let lib = LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
                .map_err(|e| format!("LoadLibraryExW(nvapi64.dll): {e}"))?;

            let res = (|| -> Result<NvapiTable, String> {
                let query: FnQueryInterface = std::mem::transmute(
                    GetProcAddress(lib, s!("nvapi_QueryInterface"))
                        .ok_or_else(|| "missing nvapi_QueryInterface".to_string())?,
                );
                let init: FnInit = qi(query, ID_INITIALIZE)
                    .ok_or_else(|| "missing NvAPI_Initialize".to_string())?;
                let rc = init();
                if rc != 0 {
                    return Err(format!("NvAPI_Initialize returned {rc}"));
                }
                let enum_gpus: FnEnumGpus = qi(query, ID_ENUM_PHYSICAL_GPUS)
                    .ok_or_else(|| "missing NvAPI_EnumPhysicalGPUs".to_string())?;
                Ok(NvapiTable {
                    enum_gpus,
                    get_name: qi(query, ID_GPU_GET_FULL_NAME),
                    get_pstates20: qi(query, ID_GPU_GET_PSTATES20),
                    set_pstates20: qi(query, ID_GPU_SET_PSTATES20),
                    power_get_info: qi(query, ID_GPU_POWER_POLICIES_GET_INFO),
                    power_get_status: qi(query, ID_GPU_POWER_POLICIES_GET_STATUS),
                    power_set_status: qi(query, ID_GPU_POWER_POLICIES_SET_STATUS),
                    thermal_get_info: qi(query, ID_GPU_THERMAL_POLICIES_GET_INFO),
                    thermal_get_status: qi(query, ID_GPU_THERMAL_POLICIES_GET_STATUS),
                    thermal_set_status: qi(query, ID_GPU_THERMAL_POLICIES_SET_STATUS),
                })
            })();

            match res {
                Ok(tbl) => {
                    let _ = NVAPI_TABLE.set(tbl);
                    Ok(NVAPI_TABLE.get().unwrap())
                }
                Err(e) => {
                    let _ = FreeLibrary(lib);
                    Err(e)
                }
            }
        }
    }

    pub fn primary_gpu(tbl: &NvapiTable) -> Result<*mut c_void, String> {
        let mut handles = [std::ptr::null_mut(); NVAPI_MAX_PHYSICAL_GPUS];
        let mut count = 0u32;
        let rc = unsafe { (tbl.enum_gpus)(&mut handles, &mut count) };
        if rc != 0 || count == 0 || handles[0].is_null() {
            return Err(format!("NvAPI_EnumPhysicalGPUs failed (code {rc}, count {count})"));
        }
        Ok(handles[0])
    }

    pub fn probe_nvapi_caps_inner() -> NvapiCaps {
        let mut caps = NvapiCaps::default();
        if !nvapi_dll_exists() {
            return caps;
        }
        let tbl = match nvapi_table() {
            Ok(t) => t,
            Err(_) => return caps,
        };
        let gpu = match primary_gpu(tbl) {
            Ok(g) => g,
            Err(_) => return caps,
        };
        caps.available = true;

        if let Some(f) = tbl.get_name {
            let mut buf = [0u8; 64];
            if unsafe { f(gpu, &mut buf) } == 0 {
                let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
                caps.gpu_name = String::from_utf8_lossy(&buf[..end]).trim().to_string();
            }
        }

        // Probe P-States 2.0 (Core & Memory clock offsets — exact Afterburner path!)
        if let Some(get_ps) = tbl.get_pstates20 {
            let mut info = NvPstates20InfoV2::default();
            let rc = unsafe { get_ps(gpu, &mut info) };
            if rc == 0 && info.num_pstates > 0 {
                let n_ps = (info.num_pstates as usize).min(NVAPI_MAX_PSTATE20_PSTATES);
                let n_clk = (info.num_clocks as usize).min(NVAPI_MAX_PSTATE20_CLOCKS);
                // P-State 0 (3D Performance) is where Afterburner applies Core & Memory OC.
                if let Some(p0) = info.pstates[..n_ps].iter().find(|p| p.pstate_id == 0) {
                    for clk in &p0.clocks[..n_clk] {
                        let editable = (info.is_editable & 1) != 0
                            && (p0.is_editable & 1) != 0
                            && (clk.is_editable & 1) != 0;
                        let cur_mhz = clk.freq_delta_khz.value / 1000;
                        let min_mhz = clk.freq_delta_khz.min / 1000;
                        let max_mhz = clk.freq_delta_khz.max / 1000;
                        if clk.domain_id == NVAPI_GPU_PUBLIC_CLOCK_GRAPHICS {
                            caps.current_core_offset_mhz = cur_mhz;
                            if editable && tbl.set_pstates20.is_some() && max_mhz > min_mhz {
                                caps.core_offset_supported = true;
                                caps.core_offset_min_mhz = min_mhz.max(-400);
                                caps.core_offset_max_mhz = max_mhz.min(400);
                            }
                        } else if clk.domain_id == NVAPI_GPU_PUBLIC_CLOCK_MEMORY {
                            // Memory delta in NVAPI is in kHz of effective clock (or half on GDDR6);
                            // clamp safely to Afterburner laptop bounds.
                            caps.current_mem_offset_mhz = cur_mhz;
                            if editable && tbl.set_pstates20.is_some() && max_mhz > min_mhz {
                                caps.mem_offset_supported = true;
                                caps.mem_offset_min_mhz = min_mhz.max(-600);
                                caps.mem_offset_max_mhz = max_mhz.min(1200);
                            }
                        }
                    }
                }
            }
        }

        // Probe Power Policy (% limit)
        if let (Some(get_info), Some(get_status)) = (tbl.power_get_info, tbl.power_get_status) {
            let mut info = NvPowerPoliciesInfoV1::default();
            let mut status = NvPowerPoliciesStatusV1 {
                count: 1,
                ..Default::default()
            };
            if unsafe { get_info(gpu, &mut info) } == 0
                && info.count > 0
                && unsafe { get_status(gpu, &mut status) } == 0
            {
                let e = info.entries[0];
                let min_pct = e.min_power / 1000;
                let def_pct = e.def_power / 1000;
                let max_pct = e.max_power / 1000;
                let cur_pct = status.entries[0].power / 1000;
                if max_pct > min_pct && (20..=200).contains(&def_pct) && tbl.power_set_status.is_some() {
                    caps.power_pct_supported = true;
                    caps.power_pct_min = min_pct.max(30);
                    caps.power_pct_default = def_pct;
                    caps.power_pct_max = max_pct.min(150);
                    caps.current_power_pct = cur_pct.clamp(caps.power_pct_min, caps.power_pct_max);
                }
            }
        }

        // Probe Thermal Target Policy (°C limit — works on many laptops even when power limit is locked!)
        if let (Some(get_info), Some(get_status)) = (tbl.thermal_get_info, tbl.thermal_get_status) {
            let mut info = NvThermalPoliciesInfoV2::default();
            let mut status = NvThermalPoliciesStatusV2::default();
            if unsafe { get_info(gpu, &mut info) } == 0
                && info.flags > 0
                && unsafe { get_status(gpu, &mut status) } == 0
            {
                let e = info.entries[0];
                let min_c = (e.min_temp >> 8).max(0) as u32;
                let def_c = (e.def_temp >> 8).max(0) as u32;
                let max_c = (e.max_temp >> 8).max(0) as u32;
                let cur_c = status.entries[0].value >> 8;
                if max_c > min_c && (60..=95).contains(&def_c) && tbl.thermal_set_status.is_some() {
                    caps.temp_limit_supported = true;
                    caps.temp_limit_min_c = min_c.max(60);
                    caps.temp_limit_default_c = def_c;
                    caps.temp_limit_max_c = max_c.min(92);
                    caps.current_temp_limit_c = cur_c.clamp(caps.temp_limit_min_c, caps.temp_limit_max_c);
                }
            }
        }

        caps
    }

    pub fn set_clock_offsets_inner(
        core_mhz: Option<i32>,
        mem_mhz: Option<i32>,
    ) -> Result<(), String> {
        let tbl = nvapi_table()?;
        let gpu = primary_gpu(tbl)?;
        let set_ps = tbl
            .set_pstates20
            .ok_or_else(|| "NvAPI_GPU_SetPstates20 unavailable".to_string())?;

        let mut req = NvPstates20InfoV1 {
            num_pstates: 1,
            ..Default::default()
        };
        req.pstates[0].pstate_id = 0; // P0 (3D Performance)

        let mut idx = 0usize;
        if let Some(c) = core_mhz {
            req.pstates[0].clocks[idx].domain_id = NVAPI_GPU_PUBLIC_CLOCK_GRAPHICS;
            req.pstates[0].clocks[idx].type_id = 0; // Single
            req.pstates[0].clocks[idx].freq_delta_khz.value = c.saturating_mul(1000);
            idx += 1;
        }
        if let Some(m) = mem_mhz {
            req.pstates[0].clocks[idx].domain_id = NVAPI_GPU_PUBLIC_CLOCK_MEMORY;
            req.pstates[0].clocks[idx].type_id = 0;
            req.pstates[0].clocks[idx].freq_delta_khz.value = m.saturating_mul(1000);
            idx += 1;
        }
        if idx == 0 {
            return Ok(());
        }
        req.num_clocks = idx as u32;

        let rc = unsafe { set_ps(gpu, &req) };
        if rc == 0 {
            Ok(())
        } else if rc == -137 {
            Err("Administrator privileges required (NVAPI -137)".to_string())
        } else {
            Err(format!("NVAPI clock offset error ({rc})"))
        }
    }

    pub fn set_power_limit_pct_inner(pct: u32) -> Result<(), String> {
        let tbl = nvapi_table()?;
        let gpu = primary_gpu(tbl)?;
        let set_pw = tbl
            .power_set_status
            .ok_or_else(|| "NvAPI_GPU_ClientPowerPoliciesSetStatus unavailable".to_string())?;
        let mut status = NvPowerPoliciesStatusV1 {
            count: 1,
            ..Default::default()
        };
        status.entries[0].power = pct.saturating_mul(1000);
        let rc = unsafe { set_pw(gpu, &status) };
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("NVAPI Power Limit error ({rc})"))
        }
    }

    pub fn set_temp_limit_c_inner(temp_c: u32) -> Result<(), String> {
        let tbl = nvapi_table()?;
        let gpu = primary_gpu(tbl)?;
        let get_st = tbl
            .thermal_get_status
            .ok_or_else(|| "NvAPI_GPU_ClientThermalPoliciesGetStatus unavailable".to_string())?;
        let set_st = tbl
            .thermal_set_status
            .ok_or_else(|| "NvAPI_GPU_ClientThermalPoliciesSetStatus unavailable".to_string())?;

        let mut status = NvThermalPoliciesStatusV2::default();
        let grc = unsafe { get_st(gpu, &mut status) };
        if grc != 0 {
            return Err(format!("NVAPI Thermal GetStatus error ({grc})"));
        }
        status.entries[0].value = temp_c << 8;
        let rc = unsafe { set_st(gpu, &status) };
        if rc == 0 {
            Ok(())
        } else if rc == -137 {
            Err("Administrator privileges required (NVAPI -137)".to_string())
        } else {
            Err(format!("NVAPI Temp Limit error ({rc})"))
        }
    }
}

pub fn has_nvapi() -> bool {
    #[cfg(windows)]
    {
        win::nvapi_dll_exists()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn probe_nvapi_caps() -> NvapiCaps {
    #[cfg(windows)]
    {
        win::probe_nvapi_caps_inner()
    }
    #[cfg(not(windows))]
    {
        NvapiCaps::default()
    }
}

pub fn nvapi_set_clock_offsets(core_mhz: Option<i32>, mem_mhz: Option<i32>) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_clock_offsets_inner(core_mhz, mem_mhz)
    }
    #[cfg(not(windows))]
    {
        let _ = (core_mhz, mem_mhz);
        Err("Windows only".to_string())
    }
}

pub fn nvapi_set_power_limit_pct(pct: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_power_limit_pct_inner(pct)
    }
    #[cfg(not(windows))]
    {
        let _ = pct;
        Err("Windows only".to_string())
    }
}

pub fn nvapi_set_temp_limit_c(temp_c: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        win::set_temp_limit_c_inner(temp_c)
    }
    #[cfg(not(windows))]
    {
        let _ = temp_c;
        Err("Windows only".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Live hardware probe: run with `cargo test -p hw-wmi probe_live_nvapi -- --ignored --nocapture`
    fn probe_live_nvapi() {
        let caps = probe_nvapi_caps();
        println!("NVAPI LIVE CAPS: {caps:#?}");
        let set_noop = nvapi_set_clock_offsets(Some(caps.current_core_offset_mhz), Some(caps.current_mem_offset_mhz));
        println!("SetPstates20 no-op result: {set_noop:?}");
        if caps.temp_limit_supported {
            let set_t = nvapi_set_temp_limit_c(caps.current_temp_limit_c);
            println!("SetTempLimit no-op result: {set_t:?}");
        }
    }
}
