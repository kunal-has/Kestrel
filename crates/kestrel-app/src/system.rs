//! Windows OS integration: elevation check, single-instance mutex, display Hz switching,
//! Task Scheduler autostart (Admin, `--minimized`), Conflict Guard (Windows Dynamic Lighting,
//! conflicting Lenovo services & `\Lenovo\` scheduled tasks), and power/sleep/shutdown safety hooks.

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI8, Ordering};
use std::sync::{Arc, OnceLock};

use hw_core::{
    silent_system_command, DisplayCapabilities, FanController, ScheduledTaskStatus, ServiceStatus,
};
use parking_lot::{Mutex, RwLock};
use tracing::{info, warn};

const SINGLE_INSTANCE_MUTEX: &str = r"Global\KestrelSingleInstanceMutex";
const SINGLE_INSTANCE_MUTEX_LOCAL: &str = r"Local\KestrelSingleInstanceMutex";
const POWER_WINDOW_CLASS: &str = "KestrelPowerSafetyWindow";
const AUTOSTART_TASK_NAME: &str = "KestrelAutostart";
/// Custom Win32 message posted to `KestrelPowerSafetyWindow` by a second launched instance
/// so a tray-hidden Kestrel restores cleanly (`self.visible = true`) instead of staying hidden.
#[cfg(windows)]
const WM_KESTREL_SHOW: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x42;

static SAFETY_FAN: OnceLock<Arc<dyn FanController>> = OnceLock::new();
static ON_RESUME_CB: OnceLock<Arc<dyn Fn() + Send + Sync>> = OnceLock::new();
static ON_POWER_CHANGE_CB: OnceLock<Arc<dyn Fn(bool) + Send + Sync>> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());
/// `-1` = unknown, `0` = on battery, `1` = on AC adapter.
static LAST_AC_STATE: AtomicI8 = AtomicI8::new(-1);
/// True while Windows has broadcast `PBT_APMSUSPEND` and not yet broadcast resume.
static SYSTEM_SUSPENDED: AtomicBool = AtomicBool::new(false);
/// Set on `PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND` so the UI schedules a clean refresh.
static RESUME_PENDING: AtomicBool = AtomicBool::new(false);
/// Set when a second Kestrel launch asks the running instance to show & focus its window.
static SHOW_WINDOW_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn is_system_suspended() -> bool {
    SYSTEM_SUSPENDED.load(Ordering::Acquire)
}

pub fn clear_system_suspended() {
    SYSTEM_SUSPENDED.store(false, Ordering::Release);
}

pub fn take_resume_pending() -> bool {
    RESUME_PENDING.swap(false, Ordering::AcqRel)
}

pub fn take_show_window_request() -> bool {
    SHOW_WINDOW_REQUESTED.swap(false, Ordering::AcqRel)
}

pub fn log_file_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .or_else(|| std::env::var_os("TEMP"))
        .map(|d| PathBuf::from(d).join("Kestrel").join("kestrel.log"))
}

/// Appends a timestamped line to `%APPDATA%\Kestrel\kestrel.log` (auto-rotated at 256 KB).
pub fn log_event(tag: &str, message: &str) {
    let Some(path) = log_file_path() else {
        return;
    };
    let _guard = LOG_LOCK.lock();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 256 * 1024 {
            let prev = path.with_extension("log.prev");
            let _ = std::fs::remove_file(&prev);
            let _ = std::fs::rename(&path, &prev);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let _ = writeln!(f, "[{ts}] [{tag}] {message}");
    }
}

/// Displays a native Win32 error dialog so startup failures never silently vanish in GUI builds.
#[cfg(windows)]
pub fn show_error_dialog(title: &str, message: &str) {
    use std::iter::once;
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

    let title_w: Vec<u16> = title.encode_utf16().chain(once(0)).collect();
    let msg_w: Vec<u16> = message.encode_utf16().chain(once(0)).collect();
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(msg_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
pub fn show_error_dialog(_title: &str, _message: &str) {}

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
    fn signal_existing_instance() {
        use std::iter::once;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            FindWindowW, PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };

        let cls_w: Vec<u16> = POWER_WINDOW_CLASS.encode_utf16().chain(once(0)).collect();
        if let Ok(power_hwnd) = unsafe { FindWindowW(PCWSTR(cls_w.as_ptr()), None) } {
            if !power_hwnd.is_invalid() {
                unsafe {
                    let _ = PostMessageW(Some(power_hwnd), WM_KESTREL_SHOW, WPARAM(0), LPARAM(0));
                }
            }
        }

        let title_w: Vec<u16> = "Kestrel".encode_utf16().chain(once(0)).collect();
        if let Ok(hwnd) = unsafe { FindWindowW(None, PCWSTR(title_w.as_ptr())) } {
            if !hwnd.is_invalid() {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
        }
    }

    #[cfg(windows)]
    pub fn acquire_or_focus_existing() -> Option<Self> {
        use std::iter::once;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{
            GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, HANDLE,
        };
        use windows::Win32::System::Threading::CreateMutexW;

        let name_w: Vec<u16> = SINGLE_INSTANCE_MUTEX.encode_utf16().chain(once(0)).collect();
        match unsafe { CreateMutexW(None, false, PCWSTR(name_w.as_ptr())) } {
            Ok(handle) => {
                let last = unsafe { GetLastError() };
                if last == ERROR_ALREADY_EXISTS {
                    log_event("startup", "Existing Kestrel instance detected; signaling window restore");
                    Self::signal_existing_instance();
                    unsafe {
                        let _ = windows::Win32::Foundation::CloseHandle(handle);
                    }
                    return None;
                }
                Some(Self { handle })
            }
            Err(err) => {
                let last = unsafe { GetLastError() };
                if last == ERROR_ACCESS_DENIED {
                    // Another (elevated) session already owns the Global mutex.
                    log_event("startup", "Global mutex access denied (existing elevated instance); signaling window restore");
                    Self::signal_existing_instance();
                    return None;
                }
                // Never silently fail to launch if Global\ namespace is restricted on this OS config:
                // fall back to Local\ mutex and continue launching.
                log_event(
                    "startup",
                    &format!("Global CreateMutexW failed ({err}); falling back to Local mutex"),
                );
                let local_w: Vec<u16> = SINGLE_INSTANCE_MUTEX_LOCAL
                    .encode_utf16()
                    .chain(once(0))
                    .collect();
                match unsafe { CreateMutexW(None, false, PCWSTR(local_w.as_ptr())) } {
                    Ok(handle) => {
                        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                            Self::signal_existing_instance();
                            unsafe {
                                let _ = windows::Win32::Foundation::CloseHandle(handle);
                            }
                            return None;
                        }
                        Some(Self { handle })
                    }
                    Err(e2) => {
                        log_event("startup", &format!("Local CreateMutexW failed ({e2}); continuing launch"));
                        Some(Self {
                            handle: HANDLE::default(),
                        })
                    }
                }
            }
        }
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

// Windows Dynamic Lighting registry toggle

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

// Task Scheduler autostart (elevated, --minimized)

pub fn is_autostart_enabled() -> bool {
    let Ok(out) = silent_system_command("schtasks.exe")
        .args(["/Query", "/TN", AUTOSTART_TASK_NAME])
        .output()
    else {
        return false;
    };
    out.status.success()
}

fn is_unsafe_autostart_location(exe: &std::path::Path) -> bool {
    let low = exe.to_string_lossy().to_ascii_lowercase();
    low.contains(r"\downloads\")
        || low.contains(r"\desktop\")
        || low.contains(r"\appdata\local\temp\")
        || low.contains(r"\windows\temp\")
}

pub fn set_autostart_enabled(enabled: bool) -> Result<bool, String> {
    if !enabled {
        let out = silent_system_command("schtasks.exe")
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
    if is_unsafe_autostart_location(&exe) {
        return Err(
            "For security, move Kestrel.exe out of Downloads/Desktop/Temp (or use the Setup installer into Program Files) before enabling Admin Startup."
                .to_string(),
        );
    }
    let xml = build_autostart_task_xml(&exe.to_string_lossy());
    // Write XML exclusively (`create_new`) inside Admin-protected `%ProgramData%\Kestrel\tmp`
    // rather than user-writable `%TEMP%` to prevent local TOCTOU/symlink task hijacking.
    let tmp_dir = std::env::var_os("ProgramData")
        .map(std::path::PathBuf::from)
        .or_else(|| exe.parent().map(std::path::PathBuf::from))
        .ok_or_else(|| "unable to locate secure autostart staging dir".to_string())?
        .join("Kestrel")
        .join("tmp");
    std::fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("failed to prepare autostart staging dir: {e}"))?;
    let dir_meta = std::fs::symlink_metadata(&tmp_dir)
        .map_err(|e| format!("failed to stat autostart staging dir: {e}"))?;
    if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
        return Err("Refusing to use symlinked autostart staging directory".to_string());
    }
    let stamp = format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let xml_path = tmp_dir.join(format!("autostart-{stamp}.xml"));
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&xml_path)
            .map_err(|e| format!("failed to create autostart task XML: {e}"))?;
        f.write_all(xml.as_bytes())
            .map_err(|e| format!("failed to write autostart task XML: {e}"))?;
    }
    let out = silent_system_command("schtasks.exe")
        .args([
            "/Create",
            "/TN",
            AUTOSTART_TASK_NAME,
            "/XML",
            &xml_path.to_string_lossy(),
            "/F",
        ])
        .output();
    let _ = std::fs::remove_file(&xml_path);
    let out = out.map_err(|e| format!("schtasks create failed: {e}"))?;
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

fn xml_escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Builds a Task Scheduler XML definition that runs elevated at logon AND never stops or blocks
/// on battery power (`DisallowStartIfOnBatteries=false`, `StopIfGoingOnBatteries=false`).
pub(crate) fn build_autostart_task_xml(exe_path: &str) -> String {
    let escaped = xml_escape(exe_path);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>"{escaped}"</Command>
      <Arguments>--minimized</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

// Conflicting OEM services and \Lenovo\ scheduled tasks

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
    let Ok(out) = silent_system_command("schtasks.exe")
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

pub(crate) fn is_allowed_lenovo_task_path(task_path: &str) -> bool {
    task_path.to_ascii_lowercase().starts_with(r"\lenovo\")
        && task_path.len() <= 256
        && !task_path.contains("..")
        && !task_path.contains('"')
        && !task_path.chars().any(|c| c.is_control())
}

pub fn set_scheduled_task_enabled(task_path: &str, enabled: bool) -> Result<(), String> {
    if !is_allowed_lenovo_task_path(task_path) {
        return Err("Refusing to modify scheduled task outside \\Lenovo\\".to_string());
    }
    let flag = if enabled { "/ENABLE" } else { "/DISABLE" };
    let out = silent_system_command("schtasks.exe")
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
    let out = silent_system_command("sc.exe")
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
    let Ok(out) = silent_system_command("sc.exe").args(["query", service_name]).output() else {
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
    let out = silent_system_command("sc.exe").args(["qc", service_name]).output().ok()?;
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

// Sleep, shutdown, and power-source broadcast hooks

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

pub fn install_early_panic_logger() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        log_event("panic", &format!("thread='{thread}' {panic_info}"));
        prev(panic_info);
    }));
}

pub fn install_panic_safety_hook(fan_controller: Arc<dyn FanController>) {
    let _ = SAFETY_FAN.set(Arc::clone(&fan_controller));
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        log_event("panic", &format!("thread='{thread}' {panic_info}"));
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

/// Reads the live AC adapter state directly from Win32 `GetSystemPowerStatus`.
#[cfg(windows)]
pub fn is_ac_power_connected() -> Option<bool> {
    let mut sps = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
    if unsafe { windows::Win32::System::Power::GetSystemPowerStatus(&mut sps) }.is_ok()
        && sps.ACLineStatus != 255
    {
        Some(sps.ACLineStatus == 1)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn is_ac_power_connected() -> Option<bool> {
    None
}

/// Deduplicated AC↔Battery state transition dispatcher shared between the Win32
/// `WM_POWERBROADCAST` window and the 1 Hz telemetry poller fallback.
pub fn notify_ac_state_change(on_ac: bool) {
    let next = if on_ac { 1i8 } else { 0i8 };
    let prev = LAST_AC_STATE.swap(next, Ordering::SeqCst);
    if prev != -1 && prev != next {
        if let Some(cb) = ON_POWER_CHANGE_CB.get() {
            cb(on_ac);
        }
    }
}

pub fn spawn_power_shutdown_listener(
    fan_controller: Arc<dyn FanController>,
    on_resume: Arc<dyn Fn() + Send + Sync>,
    on_power_change: Arc<dyn Fn(bool) + Send + Sync>,
) {
    let _ = SAFETY_FAN.set(fan_controller);
    let _ = ON_RESUME_CB.set(on_resume);
    let _ = ON_POWER_CHANGE_CB.set(on_power_change);

    if let Some(ac) = is_ac_power_connected() {
        LAST_AC_STATE.store(if ac { 1 } else { 0 }, Ordering::SeqCst);
    }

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
    use windows::core::{GUID, PCWSTR};
    use windows::Win32::Foundation::{HANDLE, HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Power::{
        RegisterPowerSettingNotification, UnregisterPowerSettingNotification,
        POWERBROADCAST_SETTING,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, DEVICE_NOTIFY_WINDOW_HANDLE, MSG, PBT_APMPOWERSTATUSCHANGE,
        PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE,
        WINDOW_EX_STYLE, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION, WNDCLASSW,
        WS_OVERLAPPED,
    };

    // Official Microsoft GUID_ACDC_POWER_SOURCE ({5D3E9A59-E9D5-4B00-A6BD-FF34FF516548}).
    const GUID_ACDC_POWER_SOURCE: GUID = GUID::from_u128(0x5d3e_9a59_e9d5_4b00_a6bd_ff34_ff51_6548);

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
                    SYSTEM_SUSPENDED.store(true, Ordering::Release);
                    log_event("power", "PBT_APMSUSPEND: entering sleep; pausing UI paints & restoring BIOS Auto");
                    warn!("System entering sleep/suspend; restoring BIOS Auto fan control");
                    if let Some(fan) = SAFETY_FAN.get() {
                        restore_bios_auto_blocking(fan);
                    }
                } else if event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMRESUMESUSPEND {
                    SYSTEM_SUSPENDED.store(false, Ordering::Release);
                    RESUME_PENDING.store(true, Ordering::Release);
                    log_event(
                        "power",
                        &format!("System resumed from sleep (event={event:#X})"),
                    );
                    if let Some(cb) = ON_RESUME_CB.get() {
                        cb();
                    }
                } else if event == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
                    let pbs = lparam.0 as *const POWERBROADCAST_SETTING;
                    if (*pbs).PowerSetting == GUID_ACDC_POWER_SOURCE && (*pbs).DataLength >= 4 {
                        // 0 = PoAc (AC plugged in), 1 = PoDc (Battery), 2 = PoHot (UPS/Short-term)
                        let src = std::ptr::read_unaligned(
                            std::ptr::addr_of!((*pbs).Data).cast::<u32>(),
                        );
                        notify_ac_state_change(src == 0);
                    }
                } else if event == PBT_APMPOWERSTATUSCHANGE {
                    if let Some(on_ac) = is_ac_power_connected() {
                        notify_ac_state_change(on_ac);
                    }
                }
                LRESULT(1)
            }
            m if m == WM_KESTREL_SHOW => {
                SYSTEM_SUSPENDED.store(false, Ordering::Release);
                SHOW_WINDOW_REQUESTED.store(true, Ordering::Release);
                LRESULT(1)
            }
            WM_QUERYENDSESSION => {
                // Windows is only querying whether logoff/shutdown may proceed; do not mutate
                // firmware twice or before another app could cancel the transition.
                LRESULT(1)
            }
            WM_ENDSESSION => {
                if wparam.0 != 0 {
                    warn!("Windows shutdown/logoff confirmed; calming thermal mode & restoring BIOS Auto");
                    if let Some(fan) = SAFETY_FAN.get() {
                        restore_bios_auto_blocking(fan);
                    }
                    calm_thermal_on_signout();
                }
                LRESULT(1)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    let class_name: Vec<u16> = format!("{POWER_WINDOW_CLASS}\0").encode_utf16().collect();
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
        // Must be a hidden top-level window rather than HWND_MESSAGE so Windows
        // delivers WM_POWERBROADCAST and WM_ENDSESSION broadcasts.
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(HINSTANCE(hmodule.0)),
            None,
        ) else {
            return;
        };
        let power_reg = RegisterPowerSettingNotification(
            HANDLE(hwnd.0),
            &GUID_ACDC_POWER_SOURCE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
        .ok();
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if let Some(h) = power_reg {
            let _ = UnregisterPowerSettingNotification(h);
        }
    }
}

/// Steps aggressive `Performance (3)` / `Custom (255)` down to calm `Balanced (2)` on Windows
/// sign-out/shutdown so idle background maintenance on the login screen does not surge fans.
/// On next logon, `KestrelAutostart` re-applies the user's AC/Battery rules automatically.
#[cfg(windows)]
fn calm_thermal_on_signout() {
    use hw_core::{ThermalMode, WindowsPowerMode};
    if let Ok(session) = hw_wmi::ComWmiSession::connect(r"ROOT\WMI") {
        if let Ok((_, raw)) =
            session.exec_out_u32("LENOVO_GAMEZONE_DATA", "GetSmartFanMode", "Data")
        {
            if raw == ThermalMode::Performance.to_wmi_code()
                || raw == ThermalMode::Custom.to_wmi_code()
            {
                let _ = session.exec_in_u32(
                    "LENOVO_GAMEZONE_DATA",
                    "SetSmartFanMode",
                    "Data",
                    ThermalMode::Balanced.to_wmi_code(),
                );
            }
        }
    }
    let _ = hw_power::set_windows_power_mode(WindowsPowerMode::Balanced);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_xml_allows_battery_operation_and_escapes_path() {
        let xml = build_autostart_task_xml(r"D:\A & B\Kestrel.exe");
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains(r#"<Command>"D:\A &amp; B\Kestrel.exe"</Command>"#));
    }

    #[test]
    fn scheduled_task_allowlist_blocks_non_lenovo_and_traversal() {
        assert!(is_allowed_lenovo_task_path(r"\Lenovo\LenovoNowTask"));
        assert!(!is_allowed_lenovo_task_path(r"\Microsoft\Windows\Defender\Scan"));
        assert!(!is_allowed_lenovo_task_path(r"\Lenovo\..\Microsoft\Evil"));
        assert!(!is_allowed_lenovo_task_path(r"\Lenovo\Bad\nTask"));
    }
}
