//! Safe high-level wrappers routing Lenovo `ROOT\WMI` calls directly through
//! `ComWmiSession` (`IWbemServices::ExecMethod` on exact `__RELPATH` instances).

#[cfg(windows)]
use hw_core::HwResult;

#[cfg(windows)]
use crate::com_wmi::ComWmiSession;
#[cfg(windows)]
use crate::probe::WMI_NAMESPACE_LENOVO;

/// `LENOVO_OTHER_METHOD` feature IDs verified on modern LOQ / Legion / Yoga / ThinkBook firmware.
pub const OTHER_FEATURE_FULL_FAN_SPEED: u32 = 0x0402_0000;
pub const OTHER_FEATURE_FAN1_RPM: u32 = 0x0403_0001;
pub const OTHER_FEATURE_FAN2_RPM: u32 = 0x0403_0002;
pub const OTHER_FEATURE_CPU_TEMP: u32 = 0x0504_0000;
pub const OTHER_FEATURE_GPU_TEMP: u32 = 0x0505_0000;

#[cfg(windows)]
pub fn connect_com_lenovo() -> HwResult<ComWmiSession> {
    ComWmiSession::connect(WMI_NAMESPACE_LENOVO)
}

#[cfg(windows)]
pub fn connect_lenovo_wmi() -> HwResult<wmi::WMIConnection> {
    wmi::WMIConnection::with_namespace_path(WMI_NAMESPACE_LENOVO).map_err(|e| {
        hw_core::HwError::Wmi {
            context: "connect ROOT\\WMI".to_string(),
            message: e.to_string(),
        }
    })
}

#[cfg(windows)]
pub fn gamezone_call_out_u32(session: &ComWmiSession, method: &str) -> HwResult<u32> {
    session
        .exec_out_u32("LENOVO_GAMEZONE_DATA", method, "Data")
        .map(|(_, v)| v)
}

#[cfg(windows)]
pub fn gamezone_call_out_u32_with_path(
    session: &ComWmiSession,
    method: &str,
) -> HwResult<(String, u32)> {
    session.exec_out_u32("LENOVO_GAMEZONE_DATA", method, "Data")
}

#[cfg(windows)]
pub fn gamezone_call_in_u32(session: &ComWmiSession, method: &str, value: u32) -> HwResult<String> {
    session.exec_in_u32("LENOVO_GAMEZONE_DATA", method, "Data", value)
}

#[cfg(windows)]
pub fn gamezone_set_igpu_mode(session: &ComWmiSession, mode: u32) -> HwResult<String> {
    session.exec_in_u32("LENOVO_GAMEZONE_DATA", "SetIGPUModeStatus", "mode", mode)
}

#[cfg(windows)]
pub fn gamezone_notify_dgpu_status(session: &ComWmiSession, available: bool) -> HwResult<String> {
    session.exec_in_u32(
        "LENOVO_GAMEZONE_DATA",
        "NotifyDGPUStatus",
        "status",
        u32::from(available),
    )
}

#[cfg(windows)]
pub fn gamezone_get_dgpu_hwid(session: &ComWmiSession) -> HwResult<String> {
    session.exec_no_in_out_string("LENOVO_GAMEZONE_DATA", "GetDGPUHWId", "Data")
}

#[cfg(windows)]
pub fn other_method_get_feature(
    session: &ComWmiSession,
    feature_id: u32,
) -> HwResult<(String, String, u32)> {
    session.exec_wmi_instance_method("LENOVO_OTHER_METHOD", "GetFeatureValue", Some(("IDs", feature_id)))
}

#[cfg(windows)]
pub fn other_method_set_feature(
    session: &ComWmiSession,
    feature_id: u32,
    value: u32,
) -> HwResult<String> {
    session.exec_two_in_u32(
        "LENOVO_OTHER_METHOD",
        "SetFeatureValue",
        "IDs",
        feature_id,
        "value",
        value,
    )
}

#[cfg(windows)]
pub fn fan_method_get_current_speed(session: &ComWmiSession, fan_id: u32) -> HwResult<u32> {
    session
        .exec_wmi_instance_method("LENOVO_FAN_METHOD", "Fan_GetCurrentFanSpeed", Some(("FanID", fan_id)))
        .map(|(_, _, v)| v)
}

#[cfg(windows)]
pub fn fan_method_set_table(session: &ComWmiSession, payload: &[u8; 64]) -> HwResult<String> {
    session.exec_in_bytes("LENOVO_FAN_METHOD", "Fan_Set_Table", "FanTable", payload)
}

#[cfg(windows)]
pub fn fan_method_set_full_speed(session: &ComWmiSession, enabled: bool) -> HwResult<String> {
    session.exec_in_u32(
        "LENOVO_FAN_METHOD",
        "Fan_Set_FullSpeed",
        "Status",
        u32::from(enabled),
    )
}

#[cfg(windows)]
pub fn lighting_method_set_status(
    session: &ComWmiSession,
    lighting_id: u8,
    brightness_level: u8,
    state_type: u8,
) -> HwResult<()> {
    let _ = session.exec_multi_in_u32(
        "LENOVO_LIGHTING_METHOD",
        "Set_Lighting_Current_Status",
        &[
            ("Lighting_ID", lighting_id as u32),
            ("Current_State_Type", state_type as u32),
            ("Current_Brightness_Level", brightness_level as u32),
        ],
    )?;
    Ok(())
}
