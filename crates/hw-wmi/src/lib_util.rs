//! Shared Win32 / ACPI utility helpers for `hw-wmi`.

/// Reads `MSAcpi_ThermalZoneTemperature` in `ROOT\WMI`, returning `(celsius, raw_decikelvin, status)`.
#[cfg(windows)]
pub fn read_acpi_thermal_zone_detailed() -> (Option<f32>, Option<u32>, String) {
    use std::collections::HashMap;
    use wmi::{Variant, WMIConnection};

    let con = match WMIConnection::with_namespace_path(crate::probe::WMI_NAMESPACE_LENOVO) {
        Ok(c) => c,
        Err(e) => return (None, None, format!("Connect ROOT\\WMI: {e}")),
    };
    let rows: Vec<HashMap<String, Variant>> = match con
        .raw_query("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature")
    {
        Ok(r) => r,
        Err(e) => return (None, None, format!("Query failed: {e}")),
    };
    let mut best_c: Option<f32> = None;
    let mut best_raw: Option<u32> = None;
    for row in rows {
        if let Some(dk) = crate::probe::variant_to_u32(row.get("CurrentTemperature")) {
            let c = (dk as f32 - 2732.0) / 10.0;
            if (10.0..=115.0).contains(&c) && best_c.is_none_or(|prev| c > prev) {
                best_c = Some((c * 10.0).round() / 10.0);
                best_raw = Some(dk);
            }
        }
    }
    match best_c {
        Some(c) => (Some(c), best_raw, "OK".to_string()),
        None => (None, None, "No valid thermal zone in 10..=115°C".to_string()),
    }
}

#[cfg(windows)]
pub fn read_acpi_thermal_zone_c() -> Option<f32> {
    read_acpi_thermal_zone_detailed().0
}

/// Tier-4 Windows performance counter thermal zone fallback (`ROOT\CIMV2::Win32_PerfFormattedData_Counters_ThermalZoneInformation`).
/// Works across ThinkPad, IdeaPad, Yoga, and ThinkBook models where `MSAcpi_ThermalZoneTemperature` is restricted.
#[cfg(windows)]
pub fn read_perf_thermal_zone_detailed() -> (Option<f32>, String) {
    use std::collections::HashMap;
    use wmi::{Variant, WMIConnection};

    let con = match WMIConnection::with_namespace_path(crate::probe::WMI_NAMESPACE_CIMV2) {
        Ok(c) => c,
        Err(e) => return (None, format!("Connect ROOT\\CIMV2: {e}")),
    };
    let rows: Vec<HashMap<String, Variant>> = match con.raw_query(
        "SELECT HighPrecisionTemperature, Temperature FROM Win32_PerfFormattedData_Counters_ThermalZoneInformation",
    ) {
        Ok(r) => r,
        Err(e) => return (None, format!("Query failed: {e}")),
    };
    let mut best_c: Option<f32> = None;
    for row in rows {
        let c_opt = crate::probe::variant_to_u32(row.get("HighPrecisionTemperature"))
            .filter(|&dk| dk > 2732)
            .map(|dk| (dk as f32 - 2732.0) / 10.0)
            .or_else(|| {
                crate::probe::variant_to_u32(row.get("Temperature"))
                    .filter(|&k| k > 273)
                    .map(|k| k as f32 - 273.15)
            });
        if let Some(c) = c_opt {
            if (10.0..=115.0).contains(&c) && best_c.is_none_or(|prev| c > prev) {
                best_c = Some((c * 10.0).round() / 10.0);
            }
        }
    }
    match best_c {
        Some(c) => (Some(c), "OK".to_string()),
        None => (None, "No valid thermal zone in 10..=115°C".to_string()),
    }
}

#[cfg(not(windows))]
pub fn read_perf_thermal_zone_detailed() -> (Option<f32>, String) {
    (None, "Windows only".to_string())
}

#[cfg(not(windows))]
pub fn read_acpi_thermal_zone_detailed() -> (Option<f32>, Option<u32>, String) {
    (None, None, "Windows only".to_string())
}

#[cfg(not(windows))]
pub fn read_acpi_thermal_zone_c() -> Option<f32> {
    None
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPowerInformation {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

#[cfg(windows)]
static PREV_CPU_TIMES: std::sync::Mutex<Option<(u64, u64, u64)>> = std::sync::Mutex::new(None);

/// Reads `(cpu_load_pct, cpu_current_mhz)` using Win32 `GetSystemTimes` delta and
/// `CallNtPowerInformation(ProcessorInformation)`.
#[cfg(windows)]
pub fn read_cpu_load_and_clock() -> (Option<f32>, Option<u32>) {
    use core::ffi::c_void;
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Power::{CallNtPowerInformation, ProcessorInformation};
    use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
    use windows::Win32::System::Threading::GetSystemTimes;

    let ft_u64 = |ft: FILETIME| -> u64 { ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64 };

    let load_pct = unsafe {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
            let cur = (ft_u64(idle), ft_u64(kernel), ft_u64(user));
            let mut prev_guard = PREV_CPU_TIMES.lock().ok();
            let pct = if let Some(ref mut guard) = prev_guard {
                let res = guard.and_then(|(pi, pk, pu)| {
                    let di = cur.0.saturating_sub(pi);
                    let dk = cur.1.saturating_sub(pk);
                    let du = cur.2.saturating_sub(pu);
                    let total = dk.saturating_add(du);
                    if total == 0 {
                        None
                    } else {
                        let busy = total.saturating_sub(di);
                        Some(((busy as f32 / total as f32) * 100.0).clamp(0.0, 100.0))
                    }
                });
                **guard = Some(cur);
                res
            } else {
                None
            };
            pct.map(|v| (v * 10.0).round() / 10.0)
        } else {
            None
        }
    };

    let mhz = unsafe {
        let mut si = SYSTEM_INFO::default();
        GetSystemInfo(&mut si);
        let n_cpu = si.dwNumberOfProcessors.clamp(1, 256) as usize;
        let mut buf = vec![ProcessorPowerInformation::default(); n_cpu];
        let byte_len = (buf.len() * std::mem::size_of::<ProcessorPowerInformation>()) as u32;
        let status = CallNtPowerInformation(
            ProcessorInformation,
            None,
            0,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            byte_len,
        );
        if status.0 == 0 {
            buf.iter()
                .map(|p| p.current_mhz)
                .filter(|&m| m > 0)
                .max()
        } else {
            None
        }
    };

    (load_pct, mhz)
}

#[cfg(not(windows))]
pub fn read_cpu_load_and_clock() -> (Option<f32>, Option<u32>) {
    (None, None)
}

/// Polls `WmiMonitorBrightness` in `ROOT\WMI` when enabled and triggers `on_change(pct)`
/// whenever the display brightness percentage changes.
#[cfg(windows)]
pub fn spawn_brightness_watcher(
    enabled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    on_change: impl Fn(u8) + Send + 'static,
) {
    use std::collections::HashMap;
    use std::sync::atomic::Ordering;
    use std::time::Duration;
    use wmi::{Variant, WMIConnection};

    let _ = std::thread::Builder::new()
        .name("kestrel-brightness-watch".to_string())
        .spawn(move || {
            let Ok(con) = WMIConnection::with_namespace_path(crate::probe::WMI_NAMESPACE_LENOVO)
            else {
                return;
            };
            let mut last_pct: Option<u8> = None;
            let mut verified = false;

            loop {
                if !enabled.load(Ordering::Relaxed) {
                    last_pct = None;
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }

                let rows: Result<Vec<HashMap<String, Variant>>, _> =
                    con.raw_query("SELECT CurrentBrightness FROM WmiMonitorBrightness");
                match rows {
                    Ok(list) => {
                        verified = true;
                        let cur = list
                            .iter()
                            .find_map(|row| crate::probe::variant_to_u32(row.get("CurrentBrightness")))
                            .map(|v| v.min(100) as u8);
                        if let Some(pct) = cur {
                            if let Some(prev) = last_pct {
                                if prev != pct {
                                    on_change(pct);
                                    last_pct = Some(pct);
                                }
                            } else {
                                last_pct = Some(pct);
                            }
                        }
                    }
                    Err(_) => {
                        if !verified {
                            return;
                        }
                    }
                }

                std::thread::sleep(Duration::from_millis(500));
            }
        });
}

#[cfg(not(windows))]
pub fn spawn_brightness_watcher(
    _enabled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    _on_change: impl Fn(u8) + Send + 'static,
) {
}
