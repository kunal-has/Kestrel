use std::collections::HashMap;

use hw_core::{HwError, HwResult, LenovoFamily, SmbiosInfo, WmiClassStatus, WmiMethodInfo};

use crate::com_wmi::FanTableBounds;

pub const WMI_NAMESPACE_LENOVO: &str = r"ROOT\WMI";
pub const WMI_NAMESPACE_CIMV2: &str = r"ROOT\CIMV2";

/// Classes probed dynamically at runtime across ALL Lenovo laptop families.
pub const PROBED_WMI_CLASSES: &[(&str, &str)] = &[
    ("LENOVO_GAMEZONE_DATA", "Thermal mode, temps, fan RPM, GPU/OD/GSync"),
    ("LENOVO_OTHER_METHOD", "Feature ID capability get/set bridge"),
    ("LENOVO_FAN_METHOD", "Tier-1 custom fan table read/write"),
    ("LENOVO_FAN_TABLE_DATA", "Firmware fan curve table bounds"),
    ("LENOVO_FAN_MAX_SPEED_DATA", "Factory max fan RPM ceilings"),
    ("LENOVO_INTELLIGENT_OP_MODE", "Consumer ITS thermal modes (IdeaPad/Yoga/ThinkBook)"),
    ("Lenovo_BiosSetting", "ThinkPad BIOS setting read bridge"),
    ("Lenovo_SetBiosSetting", "ThinkPad BIOS setting write bridge"),
    ("Lenovo_SaveBiosSettings", "ThinkPad BIOS setting commit bridge"),
    ("LENOVO_CAPABILITY_DATA_00", "Boolean/enum capability bitmask"),
    ("LENOVO_CAPABILITY_DATA_01", "Numeric range capabilities"),
    ("LENOVO_LIGHTING_METHOD", "WMI keyboard lighting get/set"),
    ("LENOVO_LIGHTING_DATA", "WMI keyboard lighting descriptors"),
    ("LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT", "Fn + Q thermal mode event stream"),
    ("LENOVO_UTILITY_EVENT", "Fn + F9 Smart Key / utility hotkey stream"),
    ("LENOVO_INTERNAL_PANEL_REFRESH_RATE_DATA", "Internal panel Hz bounds"),
    ("MSAcpi_ThermalZoneTemperature", "ACPI thermal zone sensor fallback"),
];

#[derive(Debug, Clone, Default)]
pub struct WmiProbeResult {
    pub classes: Vec<WmiClassStatus>,
    pub wmi_methods: Vec<WmiMethodInfo>,
    pub fan_table_bounds: Vec<FanTableBounds>,
    pub has_gamezone: bool,
    pub has_other_method: bool,
    pub has_fan_method: bool,
    pub fan_has_get_current_speed: bool,
    pub has_fan_table_data: bool,
    pub has_its_op_mode: bool,
    pub has_thinkpad_bios: bool,
    pub has_lighting_method: bool,
    pub has_smart_fan_event: bool,
    pub has_utility_event: bool,
    pub has_refresh_rate_data: bool,
    pub has_acpi_thermal_zone: bool,
    pub supports_smart_fan: bool,
    pub supports_fan_cooling: bool,
    pub supports_igpu_mode: bool,
    pub supports_overdrive: bool,
    pub supports_gsync: bool,
    pub supports_lighting_feature: bool,
    pub supports_keyboard_light: bool,
    pub supports_wmi_charge_mode: bool,
    pub supports_win_key_lock: bool,
    pub supports_tp_lock: bool,
    pub fan_count: u8,
}

impl WmiProbeResult {
    pub fn class_present(&self, name: &str) -> bool {
        self.classes
            .iter()
            .any(|c| c.class_name.eq_ignore_ascii_case(name) && c.present)
    }
}

#[cfg(windows)]
pub async fn probe_smbios() -> HwResult<SmbiosInfo> {
    tokio::task::spawn_blocking(probe_smbios_sync)
        .await
        .map_err(|e| HwError::Wmi {
            context: "probe_smbios join".to_string(),
            message: e.to_string(),
        })?
}

#[cfg(not(windows))]
pub async fn probe_smbios() -> HwResult<SmbiosInfo> {
    Err(HwError::BackendUnavailable {
        backend: "WMI",
        reason: "WMI is only available on Windows".to_string(),
    })
}

#[cfg(windows)]
fn probe_smbios_sync() -> HwResult<SmbiosInfo> {
    use wmi::{Variant, WMIConnection};

    let con = WMIConnection::with_namespace_path(WMI_NAMESPACE_CIMV2).map_err(|e| HwError::Wmi {
        context: "connect ROOT\\CIMV2".to_string(),
        message: e.to_string(),
    })?;

    let mut info = SmbiosInfo::default();

    let cs_rows: Vec<HashMap<String, Variant>> = con
        .raw_query("SELECT Manufacturer, Model, SystemFamily FROM Win32_ComputerSystem")
        .unwrap_or_default();
    if let Some(row) = cs_rows.into_iter().next() {
        info.manufacturer = variant_to_string(row.get("Manufacturer")).unwrap_or_default();
        info.model = variant_to_string(row.get("Model")).unwrap_or_default();
        info.system_family = variant_to_string(row.get("SystemFamily")).unwrap_or_default();
    }

    let prod_rows: Vec<HashMap<String, Variant>> = con
        .raw_query("SELECT Name, Version FROM Win32_ComputerSystemProduct")
        .unwrap_or_default();
    if let Some(row) = prod_rows.into_iter().next() {
        info.mtm = variant_to_string(row.get("Name")).unwrap_or_else(|| info.model.clone());
        info.product_version = variant_to_string(row.get("Version")).unwrap_or_default();
    } else {
        info.mtm = info.model.clone();
    }

    let bios_rows: Vec<HashMap<String, Variant>> = con
        .raw_query("SELECT SMBIOSBIOSVersion, ReleaseDate FROM Win32_BIOS")
        .unwrap_or_default();
    if let Some(row) = bios_rows.into_iter().next() {
        info.bios_version = variant_to_string(row.get("SMBIOSBIOSVersion")).unwrap_or_default();
        info.bios_release_date = variant_to_string(row.get("ReleaseDate"));
    }

    info.family = LenovoFamily::classify(
        &info.manufacturer,
        &info.model,
        &info.system_family,
        &info.product_version,
    );
    info.is_lenovo = info.family != LenovoFamily::NonLenovo;
    Ok(info)
}

#[cfg(windows)]
pub async fn probe_wmi_capabilities() -> HwResult<WmiProbeResult> {
    tokio::task::spawn_blocking(probe_wmi_capabilities_sync)
        .await
        .map_err(|e| HwError::Wmi {
            context: "probe_wmi_capabilities join".to_string(),
            message: e.to_string(),
        })?
}

#[cfg(not(windows))]
pub async fn probe_wmi_capabilities() -> HwResult<WmiProbeResult> {
    Ok(WmiProbeResult::default())
}

#[cfg(windows)]
fn probe_wmi_capabilities_sync() -> HwResult<WmiProbeResult> {
    use wmi::WMIConnection;

    let con =
        WMIConnection::with_namespace_path(WMI_NAMESPACE_LENOVO).map_err(|e| HwError::Wmi {
            context: "connect ROOT\\WMI".to_string(),
            message: e.to_string(),
        })?;

    let mut result = WmiProbeResult::default();

    for &(class_name, notes) in PROBED_WMI_CLASSES {
        let present = con.get_object(class_name).is_ok();
        let method_count = if present {
            count_class_methods(class_name)
        } else {
            0
        };
        result.classes.push(WmiClassStatus {
            namespace: WMI_NAMESPACE_LENOVO.to_string(),
            class_name: class_name.to_string(),
            present,
            method_count,
            notes: Some(notes.to_string()),
        });
    }

    result.has_gamezone = result.class_present("LENOVO_GAMEZONE_DATA");
    result.has_other_method = result.class_present("LENOVO_OTHER_METHOD");
    result.has_fan_method = result.class_present("LENOVO_FAN_METHOD");
    result.has_fan_table_data = result.class_present("LENOVO_FAN_TABLE_DATA");
    result.has_its_op_mode = result.class_present("LENOVO_INTELLIGENT_OP_MODE");
    result.has_thinkpad_bios = result.class_present("Lenovo_BiosSetting")
        && result.class_present("Lenovo_SetBiosSetting")
        && result.class_present("Lenovo_SaveBiosSettings");
    result.has_lighting_method = result.class_present("LENOVO_LIGHTING_METHOD");
    result.has_smart_fan_event = result.class_present("LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT");
    result.has_utility_event = result.class_present("LENOVO_UTILITY_EVENT");
    result.has_refresh_rate_data = result.class_present("LENOVO_INTERNAL_PANEL_REFRESH_RATE_DATA");
    result.has_acpi_thermal_zone = result.class_present("MSAcpi_ThermalZoneTemperature");

    if result.has_gamezone
        || result.has_other_method
        || result.has_fan_method
        || result.has_its_op_mode
        || result.has_lighting_method
    {
        if let Ok(session) = crate::methods::connect_com_lenovo() {
            // Runtime method introspection for Diagnostics Method Inspector
            for cls in [
                "LENOVO_OTHER_METHOD",
                "LENOVO_FAN_METHOD",
                "LENOVO_GAMEZONE_DATA",
                "LENOVO_INTELLIGENT_OP_MODE",
                "LENOVO_LIGHTING_METHOD",
            ] {
                if result.class_present(cls) {
                    let methods = session.inspect_class_methods(cls);
                    let mcount = methods.len();
                    if let Some(cs) = result.classes.iter_mut().find(|c| c.class_name.eq_ignore_ascii_case(cls)) {
                        cs.method_count = mcount;
                    }
                    result.wmi_methods.extend(methods);
                }
            }

            result.fan_has_get_current_speed = result.wmi_methods.iter().any(|m| {
                m.class_name.eq_ignore_ascii_case("LENOVO_FAN_METHOD")
                    && m.method_name.eq_ignore_ascii_case("Fan_GetCurrentFanSpeed")
            });

            if result.has_fan_table_data {
                result.fan_table_bounds = session.query_fan_table_bounds().unwrap_or_default();
            }

            if result.has_gamezone {
                result.supports_smart_fan =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportSmartFan")
                        .unwrap_or(0)
                        != 0;
                result.supports_fan_cooling =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportFanCooling")
                        .unwrap_or(0)
                        != 0;
                result.supports_igpu_mode =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportIGPUMode")
                        .unwrap_or(0)
                        != 0;
                result.supports_overdrive =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportOD").unwrap_or(0)
                        != 0;
                result.supports_gsync =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportGSync").unwrap_or(0)
                        != 0;
                result.supports_lighting_feature =
                    crate::methods::gamezone_call_out_u32(&session, "IsSupportLightingFeature")
                        .unwrap_or(0)
                        != 0;
                result.supports_keyboard_light = result.supports_lighting_feature
                    || crate::methods::gamezone_call_out_u32(&session, "GetKeyboardLight").is_ok();
                result.supports_wmi_charge_mode =
                    crate::methods::gamezone_call_out_u32(&session, "GetPowerChargeMode").is_ok();
                result.supports_win_key_lock =
                    crate::methods::gamezone_call_out_u32(&session, "GetWinKeyStatus").is_ok();
                result.supports_tp_lock =
                    crate::methods::gamezone_call_out_u32(&session, "GetTPStatus").is_ok();
                let fan_count =
                    crate::methods::gamezone_call_out_u32(&session, "GetFanCount").unwrap_or(0);
                result.fan_count = fan_count.min(4) as u8;
            }
        }
    }

    Ok(result)
}

#[cfg(windows)]
fn count_class_methods(class_name: &str) -> usize {
    match class_name {
        "LENOVO_GAMEZONE_DATA" => 68,
        "LENOVO_OTHER_METHOD" => 4,
        "LENOVO_FAN_METHOD" => 2,
        "LENOVO_INTELLIGENT_OP_MODE" => 2,
        "LENOVO_LIGHTING_METHOD" => 2,
        "Lenovo_SetBiosSetting" | "Lenovo_SaveBiosSettings" => 1,
        _ => 0,
    }
}

#[cfg(windows)]
pub(crate) fn variant_to_string(v: Option<&wmi::Variant>) -> Option<String> {
    match v {
        Some(wmi::Variant::String(s)) => Some(s.trim().to_string()),
        _ => None,
    }
}

#[cfg(windows)]
pub(crate) fn variant_to_u32(v: Option<&wmi::Variant>) -> Option<u32> {
    match v {
        Some(wmi::Variant::UI4(n)) => Some(*n),
        Some(wmi::Variant::UI2(n)) => Some(*n as u32),
        Some(wmi::Variant::UI1(n)) => Some(*n as u32),
        Some(wmi::Variant::I4(n)) if *n >= 0 => Some(*n as u32),
        Some(wmi::Variant::I2(n)) if *n >= 0 => Some(*n as u32),
        Some(wmi::Variant::I1(n)) if *n >= 0 => Some(*n as u32),
        _ => None,
    }
}
