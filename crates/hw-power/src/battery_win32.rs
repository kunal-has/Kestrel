//! Universal Win32 battery telemetry reader using SetupAPI (`GUID_DEVCLASS_BATTERY`)
//! and `DeviceIoControl` (`IOCTL_BATTERY_QUERY_TAG` / `INFORMATION` / `STATUS`).
//! Works on EVERY laptop family without `\\.\EnergyDrv`.

use hw_core::BatteryTelemetry;

#[cfg(windows)]
const IOCTL_BATTERY_QUERY_TAG: u32 = 0x0029_4040;
#[cfg(windows)]
const IOCTL_BATTERY_QUERY_INFORMATION: u32 = 0x0029_4044;
#[cfg(windows)]
const IOCTL_BATTERY_QUERY_STATUS: u32 = 0x0029_404C;

#[cfg(windows)]
const BATTERY_INFORMATION_LEVEL: i32 = 0;
#[cfg(windows)]
const BATTERY_TEMPERATURE_LEVEL: i32 = 2;
#[cfg(windows)]
const BATTERY_ESTIMATED_TIME_LEVEL: i32 = 3;
#[cfg(windows)]
const BATTERY_DEVICE_NAME_LEVEL: i32 = 4;
#[cfg(windows)]
const BATTERY_MANUFACTURE_NAME_LEVEL: i32 = 6;

#[cfg(windows)]
const BATTERY_POWER_ON_LINE: u32 = 0x0000_0001;
#[cfg(windows)]
const BATTERY_DISCHARGING: u32 = 0x0000_0002;
#[cfg(windows)]
const BATTERY_CHARGING: u32 = 0x0000_0004;

#[cfg(windows)]
const BATTERY_UNKNOWN_CAPACITY: u32 = 0xFFFF_FFFF;
#[cfg(windows)]
const BATTERY_UNKNOWN_VOLTAGE: u32 = 0xFFFF_FFFF;
#[cfg(windows)]
const BATTERY_UNKNOWN_RATE: i32 = i32::MIN;
#[cfg(windows)]
const BATTERY_UNKNOWN_TIME: u32 = 0xFFFF_FFFF;

#[cfg(windows)]
const GUID_DEVINTERFACE_BATTERY: windows::core::GUID = windows::core::GUID::from_values(
    0x7263_1E54,
    0x78A4,
    0x11D0,
    [0xBC, 0xF7, 0x00, 0xAA, 0x00, 0xB7, 0xB3, 0x2A],
);

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct BatteryQueryInformation {
    battery_tag: u32,
    information_level: i32,
    at_rate: i32,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct BatteryInformationRaw {
    capabilities: u32,
    technology: u8,
    reserved: [u8; 3],
    chemistry: [u8; 4],
    designed_capacity: u32,
    full_charged_capacity: u32,
    default_alert1: u32,
    default_alert2: u32,
    critical_bias: u32,
    cycle_count: u32,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct BatteryWaitStatus {
    battery_tag: u32,
    timeout: u32,
    power_state: u32,
    low_capacity: u32,
    high_capacity: u32,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct BatteryStatusRaw {
    power_state: u32,
    capacity: u32,
    voltage: u32,
    rate: i32,
}

#[cfg(windows)]
pub fn is_ac_connected() -> bool {
    let mut sps = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
    // SAFETY: Stack-allocated SYSTEM_POWER_STATUS.
    unsafe {
        if windows::Win32::System::Power::GetSystemPowerStatus(&mut sps).is_ok() {
            return sps.ACLineStatus == 1;
        }
    }
    true
}

#[cfg(not(windows))]
pub fn is_ac_connected() -> bool {
    true
}

/// Reads real battery telemetry directly from Windows Battery Class Driver via SetupAPI.
/// Aggregates multiple batteries cleanly if a ThinkPad has both internal + removable packs.
#[cfg(windows)]
pub fn query_win32_battery() -> BatteryTelemetry {
    use core::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA,
    };
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    let mut out = BatteryTelemetry {
        ac_connected: is_ac_connected(),
        ..Default::default()
    };

    let Ok(hdev) = (unsafe {
        SetupDiGetClassDevsW(
            Some(&GUID_DEVINTERFACE_BATTERY),
            None,
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    }) else {
        apply_sps_fallback(&mut out);
        return out;
    };

    let mut total_design_mwh: u64 = 0;
    let mut total_full_mwh: u64 = 0;
    let mut total_cur_mwh: u64 = 0;
    let mut total_rate_mw: i64 = 0;
    let mut got_rate = false;
    let mut got_any = false;
    let mut max_cycles: Option<u32> = None;
    let mut cell_temps: Vec<f32> = Vec::new();
    let mut voltage_mv: Option<u32> = None;
    let mut est_seconds: Option<u32> = None;

    let mut idx = 0u32;
    loop {
        let mut if_data = SP_DEVICE_INTERFACE_DATA {
            cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
            ..Default::default()
        };
        let ok = unsafe {
            SetupDiEnumDeviceInterfaces(
                hdev,
                None,
                &GUID_DEVINTERFACE_BATTERY,
                idx,
                &mut if_data,
            )
        };
        if ok.is_err() {
            break;
        }
        idx += 1;

        let mut req_len = 0u32;
        unsafe {
            let _ = SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &if_data,
                None,
                0,
                Some(&mut req_len),
                None,
            );
        }
        if !(8..=8192).contains(&req_len) {
            continue;
        }

        let mut buf = vec![0u8; req_len as usize];
        // SP_DEVICE_INTERFACE_DETAIL_DATA_W.cbSize: 8 on x64, 6 on x86.
        let cb_size: u32 = if cfg!(target_pointer_width = "64") { 8 } else { 6 };
        buf[0..4].copy_from_slice(&cb_size.to_le_bytes());

        let ok_detail = unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &if_data,
                Some(buf.as_mut_ptr().cast()),
                req_len,
                Some(&mut req_len),
                None,
            )
        };
        if ok_detail.is_err() {
            continue;
        }

        let path_ptr = unsafe { buf.as_ptr().add(4).cast::<u16>() };
        let Ok(handle) = (unsafe {
            CreateFileW(
                PCWSTR(path_ptr),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        }) else {
            continue;
        };

        if !handle.is_invalid() {
            let mut wait_ms: u32 = 0;
            let mut tag: u32 = 0;
            let mut bytes_ret: u32 = 0;
            let tag_ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_TAG,
                    Some((&mut wait_ms as *mut u32).cast::<c_void>()),
                    std::mem::size_of::<u32>() as u32,
                    Some((&mut tag as *mut u32).cast::<c_void>()),
                    std::mem::size_of::<u32>() as u32,
                    Some(&mut bytes_ret),
                    None,
                )
            }
            .is_ok()
                && tag != 0;

            if tag_ok {
                got_any = true;
                let mut q_info = BatteryQueryInformation {
                    battery_tag: tag,
                    information_level: BATTERY_INFORMATION_LEVEL,
                    at_rate: 0,
                };
                let mut bi = BatteryInformationRaw::default();
                let mut ret = 0u32;
                let info_ok = unsafe {
                    DeviceIoControl(
                        handle,
                        IOCTL_BATTERY_QUERY_INFORMATION,
                        Some((&mut q_info as *mut BatteryQueryInformation).cast::<c_void>()),
                        std::mem::size_of::<BatteryQueryInformation>() as u32,
                        Some((&mut bi as *mut BatteryInformationRaw).cast::<c_void>()),
                        std::mem::size_of::<BatteryInformationRaw>() as u32,
                        Some(&mut ret),
                        None,
                    )
                }
                .is_ok();

                if info_ok {
                    if bi.designed_capacity > 0 && bi.designed_capacity != BATTERY_UNKNOWN_CAPACITY {
                        total_design_mwh += bi.designed_capacity as u64;
                    }
                    if bi.full_charged_capacity > 0
                        && bi.full_charged_capacity != BATTERY_UNKNOWN_CAPACITY
                    {
                        total_full_mwh += bi.full_charged_capacity as u64;
                    }
                    if bi.cycle_count > 0 {
                        max_cycles = Some(max_cycles.unwrap_or(0).max(bi.cycle_count));
                    }
                }

                // Cell temperature (tenths of Kelvin).
                let mut q_temp = BatteryQueryInformation {
                    battery_tag: tag,
                    information_level: BATTERY_TEMPERATURE_LEVEL,
                    at_rate: 0,
                };
                let mut temp_dk = 0u32;
                if unsafe {
                    DeviceIoControl(
                        handle,
                        IOCTL_BATTERY_QUERY_INFORMATION,
                        Some((&mut q_temp as *mut BatteryQueryInformation).cast::<c_void>()),
                        std::mem::size_of::<BatteryQueryInformation>() as u32,
                        Some((&mut temp_dk as *mut u32).cast::<c_void>()),
                        std::mem::size_of::<u32>() as u32,
                        Some(&mut ret),
                        None,
                    )
                }
                .is_ok()
                    && temp_dk > 2000
                    && temp_dk < 4000
                {
                    cell_temps.push(temp_dk as f32 / 10.0 - 273.15);
                }

                // Estimated remaining runtime in seconds.
                let mut q_time = BatteryQueryInformation {
                    battery_tag: tag,
                    information_level: BATTERY_ESTIMATED_TIME_LEVEL,
                    at_rate: 0,
                };
                let mut secs = 0u32;
                if unsafe {
                    DeviceIoControl(
                        handle,
                        IOCTL_BATTERY_QUERY_INFORMATION,
                        Some((&mut q_time as *mut BatteryQueryInformation).cast::<c_void>()),
                        std::mem::size_of::<BatteryQueryInformation>() as u32,
                        Some((&mut secs as *mut u32).cast::<c_void>()),
                        std::mem::size_of::<u32>() as u32,
                        Some(&mut ret),
                        None,
                    )
                }
                .is_ok()
                    && secs != BATTERY_UNKNOWN_TIME
                    && secs > 0
                {
                    est_seconds = Some(est_seconds.unwrap_or(0).saturating_add(secs));
                }

                // Device / Manufacturer strings (first pack).
                if out.device_name.is_none() {
                    out.device_name = query_battery_string(handle, tag, BATTERY_DEVICE_NAME_LEVEL);
                }
                if out.manufacturer.is_none() {
                    out.manufacturer =
                        query_battery_string(handle, tag, BATTERY_MANUFACTURE_NAME_LEVEL);
                }

                // Live status (PowerState, Capacity mWh, Voltage mV, Rate mW).
                let mut ws = BatteryWaitStatus {
                    battery_tag: tag,
                    ..Default::default()
                };
                let mut st = BatteryStatusRaw::default();
                if unsafe {
                    DeviceIoControl(
                        handle,
                        IOCTL_BATTERY_QUERY_STATUS,
                        Some((&mut ws as *mut BatteryWaitStatus).cast::<c_void>()),
                        std::mem::size_of::<BatteryWaitStatus>() as u32,
                        Some((&mut st as *mut BatteryStatusRaw).cast::<c_void>()),
                        std::mem::size_of::<BatteryStatusRaw>() as u32,
                        Some(&mut ret),
                        None,
                    )
                }
                .is_ok()
                {
                    if st.power_state & BATTERY_POWER_ON_LINE != 0 {
                        out.ac_connected = true;
                    }
                    if st.power_state & BATTERY_CHARGING != 0 {
                        out.charging = true;
                    }
                    if st.capacity != BATTERY_UNKNOWN_CAPACITY {
                        total_cur_mwh += st.capacity as u64;
                    }
                    if st.voltage != BATTERY_UNKNOWN_VOLTAGE && st.voltage > 0 && voltage_mv.is_none()
                    {
                        voltage_mv = Some(st.voltage);
                    }
                    if st.rate != BATTERY_UNKNOWN_RATE {
                        got_rate = true;
                        let signed = if st.power_state & BATTERY_DISCHARGING != 0 && st.rate > 0 {
                            -(st.rate as i64)
                        } else {
                            st.rate as i64
                        };
                        total_rate_mw += signed;
                    }
                }
            }
            unsafe {
                let _ = CloseHandle(handle);
            }
        }
    }

    unsafe {
        let _ = SetupDiDestroyDeviceInfoList(hdev);
    }

    if !got_any {
        apply_sps_fallback(&mut out);
        return out;
    }

    out.present = true;
    if total_design_mwh > 0 {
        out.design_capacity_mwh = Some(total_design_mwh as u32);
    }
    if total_full_mwh > 0 {
        out.full_charge_capacity_mwh = Some(total_full_mwh as u32);
        let pct = ((total_cur_mwh as f64 / total_full_mwh as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        out.charge_pct = Some(pct);
    }
    if total_design_mwh > 0 && total_full_mwh > 0 {
        let health = ((total_full_mwh as f64 / total_design_mwh as f64) * 100.0)
            .clamp(0.0, 100.0) as f32;
        out.health_pct = Some((health * 10.0).round() / 10.0);
        out.wear_level_pct = Some(((100.0 - health).max(0.0) * 10.0).round() / 10.0);
    }
    if got_rate {
        let watts = total_rate_mw as f32 / 1000.0;
        out.charge_rate_watts = Some((watts * 10.0).round() / 10.0);
    }
    out.cycle_count = max_cycles;
    if !cell_temps.is_empty() {
        let avg = cell_temps.iter().sum::<f32>() / cell_temps.len() as f32;
        out.cell_temp_c = Some((avg * 10.0).round() / 10.0);
    }
    out.voltage_mv = voltage_mv;
    out.estimated_minutes_remaining = est_seconds.map(|s| s / 60);

    // Ensure charge_pct falls back gracefully to SPS if capacity wasn't reported.
    if out.charge_pct.is_none() {
        apply_sps_fallback(&mut out);
    }
    out
}

#[cfg(windows)]
fn query_battery_string(
    handle: windows::Win32::Foundation::HANDLE,
    tag: u32,
    level: i32,
) -> Option<String> {
    use core::ffi::c_void;
    use windows::Win32::System::IO::DeviceIoControl;

    let mut q = BatteryQueryInformation {
        battery_tag: tag,
        information_level: level,
        at_rate: 0,
    };
    let mut wide = [0u16; 128];
    let mut ret = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_BATTERY_QUERY_INFORMATION,
            Some((&mut q as *mut BatteryQueryInformation).cast::<c_void>()),
            std::mem::size_of::<BatteryQueryInformation>() as u32,
            Some(wide.as_mut_ptr().cast::<c_void>()),
            (wide.len() * 2) as u32,
            Some(&mut ret),
            None,
        )
    }
    .is_ok();
    if !ok || ret < 2 {
        return None;
    }
    let len = wide.iter().position(|&c| c == 0).unwrap_or((ret / 2) as usize);
    let s = String::from_utf16_lossy(&wide[..len]).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(windows)]
fn apply_sps_fallback(out: &mut BatteryTelemetry) {
    let mut sps = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
    if unsafe { windows::Win32::System::Power::GetSystemPowerStatus(&mut sps) }.is_ok() {
        out.ac_connected = sps.ACLineStatus == 1;
        if sps.BatteryLifePercent != 255 {
            out.present = true;
            out.charge_pct = Some(sps.BatteryLifePercent.min(100));
        }
        if sps.BatteryFlag & 8 != 0 {
            out.charging = true;
        }
    }
}

#[cfg(not(windows))]
pub fn query_win32_battery() -> BatteryTelemetry {
    BatteryTelemetry::default()
}
