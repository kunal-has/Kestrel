//! Windows OS integration: elevation check, single-instance mutex, display Hz switching,
//! Task Scheduler autostart (Admin, `--minimized`), Conflict Guard (Windows Dynamic Lighting,
//! conflicting Lenovo services & `\Lenovo\` scheduled tasks), and power/sleep/shutdown safety hooks.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use hw_core::{
    silent_command, DisplayCapabilities, FanController, ScheduledTaskStatus, ServiceStatus,
};
use parking_lot::RwLock;
use tracing::{info, warn};

const SINGLE_INSTANCE_MUTEX: &str = r"Global\KestrelSingleInstanceMutex";
const AUTOSTART_TASK_NAME: &str = "KestrelAutostart";

static SAFETY_FAN: OnceLock<Arc<dyn FanController>> = OnceLock::new();
static ON_RESUME_CB: OnceLock<Arc<dyn Fn() + Send + Sync>> = OnceLock::new();
static ON_POWER_CHANGE_CB: OnceLock<Arc<dyn Fn(bool) + Send + Sync>> = OnceLock::new();

pub const MANAGED_SERVICES: &[(&str, &str)] = &[
    ("LenovoVantageService", "Lenovo Vantage Service"),
    ("LITSSVC", "Lenovo Intelligent Thermal Solution"),
    ("LenovoFnAndFunctionKeys", "Lenovo Fn and Function Keys"),
    ("ImControllerService", "System Interface Foundation (ImController)"),
];

/// Holds the single-instance Win32 mutex for the lifetime of the process.
pub struct SingleInstanceGuard {
    #[cfg(windows)]
    handle: windows::Win32::Foundation::HANDLE,
}

impl SingleInstanceGuard {
    #[cfg(windows)]
    pub fn acquire_or_focus_existing() -> Option<Self> {
        use std::iter::once;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;
        use windows::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
        };

        let name_w: Vec<u16> = SINGLE_INSTANCE_MUTEX.encode_utf16().chain(once(0)).collect();
        let handle = unsafe { CreateMutexW(None, false, PCWSTR(name_w.as_ptr())) }.ok()?;
        let last = unsafe { GetLastError() };
        if last == ERROR_ALREADY_EXISTS {
            let title_w: Vec<u16> = "Kestrel".encode_utf16().chain(once(0)).collect();
            if let Ok(hwnd) = unsafe { FindWindowW(None, PCWSTR(title_w.as_ptr())) } {
                if !hwnd.is_invalid() {
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                        let _ = SetForegroundWindow(hwnd);
                    }
                }
            }
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
            }
            return None;
        }
        Some(Self { handle })
    }

    #[cfg(not(windows))]
    pub fn acquire_or_focus_existing() -> Option<Self> {
        Some(Self {})
    }
}

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(windows)]
pub fn is_process_elevated() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_process_elevated() -> bool {
    false
}

/// Hints Windows to trim cold initialization & hidden-window pages from the process working set,
/// keeping resident RAM lean (<90 MB visible, ~15–25 MB in system tray).
#[cfg(windows)]
pub fn trim_working_set() {
    use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

/// Enumerates real supported internal panel refresh rates via `EnumDisplaySettingsW`.
#[cfg(windows)]
pub fn query_display_capabilities() -> DisplayCapabilities {
    use std::collections::BTreeSet;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
    };

    let mut current_dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    if !unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut current_dm) }.as_bool() {
        return DisplayCapabilities::default();
    }

    let cur_w = current_dm.dmPelsWidth;
    let cur_h = current_dm.dmPelsHeight;
    let cur_bpp = current_dm.dmBitsPerPel;
    let current_hz = Some(current_dm.dmDisplayFrequency).filter(|&hz| hz > 0);

    let mut rates = BTreeSet::new();
    let mut mode_idx = 0u32;
    loop {
        let mut dm = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        if !unsafe { EnumDisplaySettingsW(None, ENUM_DISPLAY_SETTINGS_MODE(mode_idx), &mut dm) }
            .as_bool()
        {
            break;
        }
        if dm.dmPelsWidth == cur_w
            && dm.dmPelsHeight == cur_h
            && dm.dmBitsPerPel == cur_bpp
            && dm.dmDisplayFrequency >= 30
        {
            rates.insert(dm.dmDisplayFrequency);
        }
        mode_idx += 1;
    }

    DisplayCapabilities {
        current_hz,
        available_hz: rates.into_iter().collect(),
        width: cur_w,
        height: cur_h,
    }
}

#[cfg(not(windows))]
pub fn query_display_capabilities() -> DisplayCapabilities {
    DisplayCapabilities::default()
}

#[cfg(windows)]
pub fn set_display_refresh_rate(target_hz: u32) -> Result<u32, String> {
    use windows::Win32::Graphics::Gdi::{
        ChangeDisplaySettingsExW, EnumDisplaySettingsW, CDS_TEST, CDS_UPDATEREGISTRY, DEVMODEW,
        DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY, ENUM_CURRENT_SETTINGS,
    };

    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    if !unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool() {
        return Err("EnumDisplaySettingsW failed to read current display mode".to_string());
    }

    dm.dmDisplayFrequency = target_hz;
    dm.dmFields |= DM_DISPLAYFREQUENCY;

    let test_rc = unsafe { ChangeDisplaySettingsExW(None, Some(&dm), None, CDS_TEST, None) };
    if test_rc != DISP_CHANGE_SUCCESSFUL {
        return Err(format!(
            "Display driver rejected {target_hz} Hz (DISP_CHANGE={})",
            test_rc.0
        ));
    }

    let apply_rc =
        unsafe { ChangeDisplaySettingsExW(None, Some(&dm), None, CDS_UPDATEREGISTRY, None) };
    if apply_rc != DISP_CHANGE_SUCCESSFUL {
        return Err(format!(
            "Failed to apply {target_hz} Hz (DISP_CHANGE={})",
            apply_rc.0
        ));
    }
    Ok(target_hz)
}

#[cfg(not(windows))]
pub fn set_display_refresh_rate(_target_hz: u32) -> Result<u32, String> {
    Err("Windows only".to_string())
}

/* ==================== Windows Dynamic Lighting ==================== */

#[cfg(windows)]
pub fn get_windows_dynamic_lighting() -> bool {
    hw_keyboard::check_windows_dynamic_lighting_conflict()
}

#[cfg(not(windows))]
pub fn get_windows_dynamic_lighting() -> bool {
    false
}

#[cfg(windows)]
pub fn set_windows_dynamic_lighting(enabled: bool) -> Result<bool, String> {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCreateKeyExW, RegSetValueExW, HKEY_CURRENT_USER, KEY_WRITE, REG_DWORD,
        REG_OPTION_NON_VOLATILE,
    };

    let mut hkey = Default::default();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Lighting"),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if rc.is_err() {
        return Err(format!("RegCreateKeyExW failed ({rc:?})"));
    }
    let val: u32 = u32::from(enabled);
    let set_rc = unsafe {
        RegSetValueExW(
            hkey,
            w!("AmbientLightingEnabled"),
            None,
            REG_DWORD,
            Some(&val.to_le_bytes()),
        )
    };
    let _ = unsafe { windows::Win32::System::Registry::RegCloseKey(hkey) };
    if set_rc.is_err() {
        return Err(format!("RegSetValueExW failed ({set_rc:?})"));
    }
    Ok(enabled)
}

#[cfg(not(windows))]
pub fn set_windows_dynamic_lighting(enabled: bool) -> Result<bool, String> {
    Ok(enabled)
}

/* ==================== Task Scheduler Autostart (Admin) ==================== */

pub fn is_autostart_enabled() -> bool {
    let Ok(out) = silent_command("schtasks.exe")
        .args(["/Query", "/TN", AUTOSTART_TASK_NAME])
        .output()
    else {
        return false;
    };
    out.status.success()
}

pub fn set_autostart_enabled(enabled: bool) -> Result<bool, String> {
    if !enabled {
        let out = silent_command("schtasks.exe")
            .args(["/Delete", "/TN", AUTOSTART_TASK_NAME, "/F"])
            .output()
            .map_err(|e| format!("schtasks delete failed: {e}"))?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr);
            if !msg.to_ascii_lowercase().contains("cannot find") {
                return Err(format!("Failed to remove startup task: {}", msg.trim()));
            }
        }
        return Ok(false);
    }

    let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
    let tr = format!("\"{}\" --minimized", exe.display());
    let out = silent_command("schtasks.exe")
        .args([
            "/Create",
            "/TN",
            AUTOSTART_TASK_NAME,
            "/TR",
            &tr,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/F",
        ])
        .output()
        .map_err(|e| format!("schtasks create failed: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let std = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "Failed to register startup task: {} {}",
            std.trim(),
            err.trim()
        ));
    }
    Ok(true)
}

/* ==================== Conflict Guard (Services & \Lenovo\ Tasks) ==================== */

#[derive(Debug, Clone)]
struct SavedServiceState {
    original_start_type: String,
    was_running: bool,
}

#[derive(Default)]
pub struct ServiceManager {
    saved_states: RwLock<HashMap<String, SavedServiceState>>,
}

impl ServiceManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list_services(&self) -> Vec<ServiceStatus> {
        let saved = self.saved_states.read();
        MANAGED_SERVICES
            .iter()
            .map(|(name, display)| {
                let state = query_service_state(name);
                let installed = state != "Not Installed";
                ServiceStatus {
                    service_name: (*name).to_string(),
                    display_name: (*display).to_string(),
                    state,
                    installed,
                    paused_by_app: saved.contains_key(*name),
                }
            })
            .collect()
    }

    pub fn set_service_paused(&self, service_name: &str, pause: bool) -> Result<ServiceStatus, String> {
        let (_, display_name) = MANAGED_SERVICES
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(service_name))
            .copied()
            .ok_or_else(|| format!("Service '{service_name}' is not in managed allowlist"))?;

        if pause {
            let prev_start = query_start_type(service_name).unwrap_or_else(|| "demand".into());
            let prev_running = query_service_state(service_name)
                .to_ascii_uppercase()
                .contains("RUNNING");

            run_sc(&["config", service_name, "start=", "disabled"])?;
            if prev_running {
                let _ = run_sc(&["stop", service_name]);
            }
            self.saved_states.write().insert(
                service_name.to_string(),
                SavedServiceState {
                    original_start_type: prev_start,
                    was_running: prev_running,
                },
            );
        } else {
            let saved = self.saved_states.write().remove(service_name);
            let restore_start = saved
                .as_ref()
                .map(|s| s.original_start_type.as_str())
                .unwrap_or("auto");
            let should_start = saved.as_ref().is_none_or(|s| s.was_running);

            run_sc(&["config", service_name, "start=", restore_start])?;
            if should_start {
                let _ = run_sc(&["start", service_name]);
            }
        }

        let state = query_service_state(service_name);
        Ok(ServiceStatus {
            service_name: service_name.to_string(),
            display_name: display_name.to_string(),
            installed: state != "Not Installed",
            state,
            paused_by_app: self.saved_states.read().contains_key(service_name),
        })
    }
}

pub fn list_lenovo_scheduled_tasks() -> Vec<ScheduledTaskStatus> {
    let Ok(out) = silent_command("schtasks.exe")
        .args(["/Query", "/FO", "CSV", "/NH"])
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut tasks = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line
            .split("\",\"")
            .map(|s| s.trim_matches('"').trim())
            .collect();
        if cols.len() >= 3 && cols[0].to_ascii_lowercase().starts_with(r"\lenovo\") {
            let full = cols[0].to_string();
            let name = full.rsplit('\\').next().unwrap_or(&full).to_string();
            tasks.push(ScheduledTaskStatus {
                task_path: full,
                task_name: name,
                state: cols[2].to_string(),
            });
        }
    }
    tasks.sort_by(|a, b| a.task_path.cmp(&b.task_path));
    tasks
}

pub fn set_scheduled_task_enabled(task_path: &str, enabled: bool) -> Result<(), String> {
    let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
    let out = silent_command("schtasks.exe")
        .args(["/Change", "/TN", task_path, flag])
        .output()
        .map_err(|e| format!("schtasks change failed: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let std = String::from_utf8_lossy(&out.stdout);
        return Err(format!("{} {}", std.trim(), err.trim()));
    }
    Ok(())
}

fn run_sc(args: &[&str]) -> Result<String, String> {
    let out = silent_command("sc.exe")
        .args(args)
        .output()
        .map_err(|e| format!("failed to invoke sc.exe: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        return Err(format!("sc.exe {:?} failed: {}", args, stdout.trim()));
    }
    Ok(stdout)
}

fn query_service_state(service_name: &str) -> String {
    let Ok(out) = silent_command("sc.exe").args(["query", service_name]).output() else {
        return "Unknown".to_string();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        return "Not Installed".to_string();
    }
    for line in text.lines() {
        if line.contains("STATE") {
            if line.contains("RUNNING") {
                return "Running".to_string();
            }
            if line.contains("STOPPED") {
                return "Stopped".to_string();
            }
            if line.contains("PAUSED") {
                return "Paused".to_string();
            }
            return line.split(':').nth(1).unwrap_or("Unknown").trim().to_string();
        }
    }
    "Unknown".to_string()
}

fn query_start_type(service_name: &str) -> Option<String> {
    let out = silent_command("sc.exe").args(["qc", service_name]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains("START_TYPE") {
            if line.contains("AUTO_START") {
                return Some("auto".to_string());
            }
            if line.contains("DEMAND_START") {
                return Some("demand".to_string());
            }
            if line.contains("DISABLED") {
                return Some("disabled".to_string());
            }
        }
    }
    None
}

/* ==================== Fail-Safe BIOS Auto Restore Hooks ==================== */

pub fn restore_bios_auto_blocking(fan_controller: &Arc<dyn FanController>) {
    if !fan_controller.is_supported() {
        return;
    }
    let fan = Arc::clone(fan_controller);
    if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
    {
        if let Err(e) = rt.block_on(fan.restore_bios_auto()) {
            warn!("Fail-safe BIOS Auto restore returned error: {e}");
        } else {
            info!("Fail-safe BIOS Auto fan control restored");
        }
    }
}

pub fn install_panic_safety_hook(fan_controller: Arc<dyn FanController>) {
    let _ = SAFETY_FAN.set(Arc::clone(&fan_controller));
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        warn!("Panic detected; attempting fail-safe BIOS Auto fan restore");
        restore_bios_auto_blocking(&fan_controller);
        default_hook(panic_info);
    }));
}

pub fn spawn_ctrl_c_safety_listener(rt: &tokio::runtime::Handle, fan_controller: Arc<dyn FanController>) {
    rt.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            warn!("Ctrl+C received; restoring BIOS Auto fan control");
            let _ = fan_controller.restore_bios_auto().await;
            std::process::exit(0);
        }
    });
}

pub fn spawn_power_shutdown_listener(
    fan_controller: Arc<dyn FanController>,
    on_resume: Arc<dyn Fn() + Send + Sync>,
    on_power_change: Arc<dyn Fn(bool) + Send + Sync>,
) {
    let _ = SAFETY_FAN.set(fan_controller);
    let _ = ON_RESUME_CB.set(on_resume);
    let _ = ON_POWER_CHANGE_CB.set(on_power_change);

    #[cfg(windows)]
    {
        let _ = std::thread::Builder::new()
            .name("kestrel-power-safety".to_string())
            .spawn(run_win32_power_loop);
    }
}

#[cfg(windows)]
fn run_win32_power_loop() {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, HWND_MESSAGE, MSG, PBT_APMPOWERSTATUSCHANGE, PBT_APMRESUMEAUTOMATIC,
        PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, WINDOW_EX_STYLE, WINDOW_STYLE, WM_ENDSESSION,
        WM_POWERBROADCAST, WM_QUERYENDSESSION, WNDCLASSW,
    };

    unsafe extern "system" fn wnd_proc(
        hwnd: windows::Win32::Foundation::HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_POWERBROADCAST => {
                let event = wparam.0 as u32;
                if event == PBT_APMSUSPEND {
                    warn!("System entering sleep/suspend; restoring BIOS Auto fan control");
                    if let Some(fan) = SAFETY_FAN.get() {
                        restore_bios_auto_blocking(fan);
                    }
                } else if event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMRESUMESUSPEND {
                    if let Some(cb) = ON_RESUME_CB.get() {
                        cb();
                    }
                } else if event == PBT_APMPOWERSTATUSCHANGE {
                    let mut sps = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
                    if windows::Win32::System::Power::GetSystemPowerStatus(&mut sps).is_ok() {
                        let on_ac = sps.ACLineStatus == 1;
                        if let Some(cb) = ON_POWER_CHANGE_CB.get() {
                            cb(on_ac);
                        }
                    }
                }
                LRESULT(1)
            }
            WM_QUERYENDSESSION | WM_ENDSESSION => {
                warn!("Windows shutdown/logoff received; restoring BIOS Auto fan control");
                if let Some(fan) = SAFETY_FAN.get() {
                    restore_bios_auto_blocking(fan);
                }
                LRESULT(1)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    let class_name: Vec<u16> = "KestrelPowerSafetyWindow\0".encode_utf16().collect();
    let title: Vec<u16> = "KestrelPowerSafety".encode_utf16().chain(once(0)).collect();

    unsafe {
        let hmodule = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: HINSTANCE(hmodule.0),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let Ok(_hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(HINSTANCE(hmodule.0)),
            None,
        ) else {
            return;
        };
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
