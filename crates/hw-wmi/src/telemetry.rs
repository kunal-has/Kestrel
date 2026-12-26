use async_trait::async_trait;
use chrono::Utc;
use hw_core::{
    BatteryTelemetry, ChargeMode, HwError, HwResult, RawSensorProbe, TelemetrySnapshot,
    TelemetrySource, ThermalMode,
};

use crate::fan::normalize_fan_rpm;

#[derive(Debug, Clone, Copy)]
pub struct TelemetryCapabilities {
    pub has_gamezone: bool,
    pub has_other_method: bool,
    pub fan_has_get_current_speed: bool,
    pub has_acpi_thermal_zone: bool,
    pub has_discrete_gpu: bool,
    pub fan_count: u8,
}

pub struct WmiTelemetrySource {
    caps: TelemetryCapabilities,
}

impl WmiTelemetrySource {
    pub fn new(caps: TelemetryCapabilities) -> Self {
        Self { caps }
    }
}

#[async_trait]
impl TelemetrySource for WmiTelemetrySource {
    fn backend_name(&self) -> &'static str {
        "Universal WMI / ACPI / NVML Telemetry"
    }

    async fn sample(&self) -> HwResult<TelemetrySnapshot> {
        #[cfg(windows)]
        {
            let caps = self.caps;
            tokio::task::spawn_blocking(move || sample_telemetry_sync(caps, None))
                .await
                .map_err(|e| HwError::Wmi {
                    context: "telemetry sample join".to_string(),
                    message: e.to_string(),
                })?
        }

        #[cfg(not(windows))]
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
}

/// Samples the full telemetry waterfall using an optional persistent `ComWmiSession`
/// (reused on the dedicated `kestrel-telemetry` thread initialized with `COINIT_MULTITHREADED`).
#[cfg(windows)]
pub fn sample_telemetry_sync(
    caps: TelemetryCapabilities,
    existing_session: Option<&crate::com_wmi::ComWmiSession>,
) -> HwResult<TelemetrySnapshot> {
    let owned_session = if existing_session.is_none()
        && (caps.has_other_method || caps.has_gamezone || caps.fan_has_get_current_speed)
    {
        crate::methods::connect_com_lenovo().ok()
    } else {
        None
    };
    let session = existing_session.or(owned_session.as_ref());

    let mut raw_probes: Vec<RawSensorProbe> = Vec::with_capacity(14);
    let mut cpu_temp_c: Option<f32> = None;
    let mut temp_source: Option<String> = None;
    let mut gpu_temp_c: Option<f32> = None;
    let mut gpu_sleeping = false;
    let mut gpu_source: Option<String> = None;
    let mut gpu_power_watts: Option<f32> = None;
    let mut gpu_core_clock_mhz: Option<u32> = None;
    let mut gpu_mem_clock_mhz: Option<u32> = None;
    let mut gpu_util_pct: Option<u8> = None;
    let mut gpu_vram_used_mb: Option<u64> = None;
    let mut gpu_vram_total_mb: Option<u64> = None;
    let mut fan1_rpm: Option<u32> = None;
    let mut fan1_source: Option<String> = None;
    let mut fan2_rpm: Option<u32> = None;
    let mut fan2_source: Option<String> = None;
    let mut cpu_freq_mhz: Option<u32> = None;
    let fan_max_rpm: Option<u32> = None;
    let mut thermal_mode = ThermalMode::Balanced;
    let charge_mode = ChargeMode::Normal;

    // 1. LENOVO_OTHER_METHOD (modern LOQ / Legion / Yoga / ThinkBook primary source)
    if let Some(s) = session.filter(|_| caps.has_other_method) {
        match crate::methods::other_method_get_feature(s, crate::methods::OTHER_FEATURE_CPU_TEMP) {
            Ok((_rp, prop, raw)) => {
                let valid = (10..=115).contains(&raw);
                if valid {
                    cpu_temp_c = Some(raw as f32);
                    temp_source = Some("OTHER_METHOD".to_string());
                }
                raw_probes.push(RawSensorProbe {
                    probe_name: "OTHER_METHOD (0x05040000) CPU Temp".to_string(),
                    raw_value: format!("{raw} ({prop})"),
                    normalized_value: if valid {
                        format!("{raw}°C")
                    } else {
                        "Invalid".to_string()
                    },
                    status_ok: valid,
                    status_text: if valid {
                        "OK (HRESULT 0x00000000)".to_string()
                    } else {
                        "Out of range 10..=115°C".to_string()
                    },
                });
            }
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x05040000) CPU Temp".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }

        match crate::methods::other_method_get_feature(s, crate::methods::OTHER_FEATURE_GPU_TEMP) {
            Ok((_rp, prop, raw)) => {
                let valid = (10..=110).contains(&raw);
                raw_probes.push(RawSensorProbe {
                    probe_name: "OTHER_METHOD (0x05050000) GPU Temp".to_string(),
                    raw_value: format!("{raw} ({prop})"),
                    normalized_value: if valid {
                        format!("{raw}°C")
                    } else {
                        "Invalid".to_string()
                    },
                    status_ok: valid,
                    status_text: if valid {
                        "OK (HRESULT 0x00000000)".to_string()
                    } else {
                        "Out of range 10..=110°C".to_string()
                    },
                });
                if caps.has_discrete_gpu && valid {
                    gpu_temp_c = Some(raw as f32);
                    gpu_source = Some("OTHER_METHOD".to_string());
                }
            }
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x05050000) GPU Temp".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }

        match crate::methods::other_method_get_feature(s, crate::methods::OTHER_FEATURE_FAN1_RPM) {
            Ok((_rp, prop, raw)) => match normalize_fan_rpm(raw) {
                Ok(rpm) => {
                    fan1_rpm = Some(rpm);
                    fan1_source = Some("OTHER_METHOD".to_string());
                    raw_probes.push(RawSensorProbe {
                        probe_name: "OTHER_METHOD (0x04030001) Fan 1 RPM".to_string(),
                        raw_value: format!("{raw} ({prop})"),
                        normalized_value: format!("{rpm} RPM"),
                        status_ok: true,
                        status_text: if raw > 0 && raw <= 85 {
                            "OK (×100 scaled)".to_string()
                        } else {
                            "OK (HRESULT 0x00000000)".to_string()
                        },
                    });
                }
                Err(msg) => raw_probes.push(RawSensorProbe {
                    probe_name: "OTHER_METHOD (0x04030001) Fan 1 RPM".to_string(),
                    raw_value: format!("{raw} ({prop})"),
                    normalized_value: "Rejected".to_string(),
                    status_ok: false,
                    status_text: msg,
                }),
            },
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x04030001) Fan 1 RPM".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }

        match crate::methods::other_method_get_feature(s, crate::methods::OTHER_FEATURE_FAN2_RPM) {
            Ok((_rp, prop, raw)) => match normalize_fan_rpm(raw) {
                Ok(rpm) => {
                    fan2_rpm = Some(rpm);
                    fan2_source = Some("OTHER_METHOD".to_string());
                    raw_probes.push(RawSensorProbe {
                        probe_name: "OTHER_METHOD (0x04030002) Fan 2 RPM".to_string(),
                        raw_value: format!("{raw} ({prop})"),
                        normalized_value: format!("{rpm} RPM"),
                        status_ok: true,
                        status_text: if raw > 0 && raw <= 85 {
                            "OK (×100 scaled)".to_string()
                        } else {
                            "OK (HRESULT 0x00000000)".to_string()
                        },
                    });
                }
                Err(msg) => raw_probes.push(RawSensorProbe {
                    probe_name: "OTHER_METHOD (0x04030002) Fan 2 RPM".to_string(),
                    raw_value: format!("{raw} ({prop})"),
                    normalized_value: "Rejected".to_string(),
                    status_ok: false,
                    status_text: msg,
                }),
            },
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x04030002) Fan 2 RPM".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }

        match crate::methods::other_method_get_feature(
            s,
            crate::methods::OTHER_FEATURE_FULL_FAN_SPEED,
        ) {
            Ok((_rp, prop, raw)) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x04020000) Full Fan Speed".to_string(),
                raw_value: format!("{raw} ({prop})"),
                normalized_value: if raw != 0 {
                    "Active".to_string()
                } else {
                    "Off".to_string()
                },
                status_ok: true,
                status_text: "OK (HRESULT 0x00000000)".to_string(),
            }),
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "OTHER_METHOD (0x04020000) Full Fan Speed".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }
    }

    // 2. Older Legion Gen 6/7 LENOVO_FAN_METHOD::Fan_GetCurrentFanSpeed fallback
    if let Some(s) = session
        .filter(|_| caps.fan_has_get_current_speed && fan1_rpm.is_none() && fan2_rpm.is_none())
    {
        if let Ok(raw1) = crate::methods::fan_method_get_current_speed(s, 1) {
            if let Ok(rpm) = normalize_fan_rpm(raw1) {
                fan1_rpm = Some(rpm);
                fan1_source = Some("FAN_METHOD".to_string());
            }
            if let Ok(raw2) = crate::methods::fan_method_get_current_speed(s, 2) {
                if let Ok(rpm) = normalize_fan_rpm(raw2) {
                    fan2_rpm = Some(rpm);
                    fan2_source = Some("FAN_METHOD".to_string());
                }
            }
        } else if let Ok(raw0) = crate::methods::fan_method_get_current_speed(s, 0) {
            if let Ok(rpm) = normalize_fan_rpm(raw0) {
                fan1_rpm = Some(rpm);
                fan1_source = Some("FAN_METHOD".to_string());
            }
            if let Ok(raw1) = crate::methods::fan_method_get_current_speed(s, 1) {
                if let Ok(rpm) = normalize_fan_rpm(raw1) {
                    fan2_rpm = Some(rpm);
                    fan2_source = Some("FAN_METHOD".to_string());
                }
            }
        }
    }

    // 3. LENOVO_GAMEZONE_DATA probes (only query fallback sensors when OTHER_METHOD didn't provide them)
    if let Some(s) = session.filter(|_| caps.has_gamezone) {
        match crate::methods::gamezone_call_out_u32(s, "GetSmartFanMode") {
            Ok(raw) => {
                if let Some(m) = ThermalMode::from_wmi_code(raw) {
                    thermal_mode = m;
                }
                raw_probes.push(RawSensorProbe {
                    probe_name: "GAMEZONE GetSmartFanMode".to_string(),
                    raw_value: raw.to_string(),
                    normalized_value: ThermalMode::from_wmi_code(raw)
                        .map(|m| m.label().to_string())
                        .unwrap_or_else(|| "Unknown".to_string()),
                    status_ok: true,
                    status_text: "OK".to_string(),
                });
            }
            Err(e) => raw_probes.push(RawSensorProbe {
                probe_name: "GAMEZONE GetSmartFanMode".to_string(),
                raw_value: "--".to_string(),
                normalized_value: "--".to_string(),
                status_ok: false,
                status_text: e.to_string(),
            }),
        }

        if cpu_temp_c.is_none() {
            match crate::methods::gamezone_call_out_u32(s, "GetCPUTemp") {
                Ok(raw) => {
                    let valid = (10..=115).contains(&raw);
                    if valid {
                        cpu_temp_c = Some(raw as f32);
                        temp_source = Some("GameZone WMI".to_string());
                    }
                    raw_probes.push(RawSensorProbe {
                        probe_name: "GAMEZONE GetCPUTemp".to_string(),
                        raw_value: raw.to_string(),
                        normalized_value: if valid {
                            format!("{raw}°C")
                        } else {
                            "Invalid".to_string()
                        },
                        status_ok: valid,
                        status_text: if valid {
                            "OK".to_string()
                        } else {
                            "Out of range".to_string()
                        },
                    });
                }
                Err(e) => raw_probes.push(RawSensorProbe {
                    probe_name: "GAMEZONE GetCPUTemp".to_string(),
                    raw_value: "--".to_string(),
                    normalized_value: "--".to_string(),
                    status_ok: false,
                    status_text: e.to_string(),
                }),
            }
        }

        if caps.has_discrete_gpu && gpu_temp_c.is_none() {
            match crate::methods::gamezone_call_out_u32(s, "GetGPUTemp") {
                Ok(raw) => {
                    let valid = (10..=110).contains(&raw);
                    if valid {
                        gpu_temp_c = Some(raw as f32);
                        gpu_source = Some("GameZone WMI".to_string());
                    }
                    raw_probes.push(RawSensorProbe {
                        probe_name: "GAMEZONE GetGPUTemp".to_string(),
                        raw_value: raw.to_string(),
                        normalized_value: if valid {
                            format!("{raw}°C")
                        } else {
                            "Invalid".to_string()
                        },
                        status_ok: valid,
                        status_text: if valid {
                            "OK".to_string()
                        } else {
                            "Out of range".to_string()
                        },
                    });
                }
                Err(e) => raw_probes.push(RawSensorProbe {
                    probe_name: "GAMEZONE GetGPUTemp".to_string(),
                    raw_value: "--".to_string(),
                    normalized_value: "--".to_string(),
                    status_ok: false,
                    status_text: e.to_string(),
                }),
            }
        }

        if fan1_rpm.is_none() {
            match crate::methods::gamezone_call_out_u32(s, "GetFan1Speed") {
                Ok(raw) => match normalize_fan_rpm(raw) {
                    Ok(rpm) => {
                        fan1_rpm = Some(rpm);
                        fan1_source = Some("GameZone WMI".to_string());
                        raw_probes.push(RawSensorProbe {
                            probe_name: "GAMEZONE GetFan1Speed".to_string(),
                            raw_value: raw.to_string(),
                            normalized_value: format!("{rpm} RPM"),
                            status_ok: true,
                            status_text: "OK".to_string(),
                        });
                    }
                    Err(msg) => raw_probes.push(RawSensorProbe {
                        probe_name: "GAMEZONE GetFan1Speed".to_string(),
                        raw_value: raw.to_string(),
                        normalized_value: "Rejected".to_string(),
                        status_ok: false,
                        status_text: msg,
                    }),
                },
                Err(e) => raw_probes.push(RawSensorProbe {
                    probe_name: "GAMEZONE GetFan1Speed".to_string(),
                    raw_value: "--".to_string(),
                    normalized_value: "--".to_string(),
                    status_ok: false,
                    status_text: e.to_string(),
                }),
            }
        }

        if fan2_rpm.is_none() {
            match crate::methods::gamezone_call_out_u32(s, "GetFan2Speed") {
                Ok(raw) => match normalize_fan_rpm(raw) {
                    Ok(rpm) => {
                        fan2_rpm = Some(rpm);
                        fan2_source = Some("GameZone WMI".to_string());
                        raw_probes.push(RawSensorProbe {
                            probe_name: "GAMEZONE GetFan2Speed".to_string(),
                            raw_value: raw.to_string(),
                            normalized_value: format!("{rpm} RPM"),
                            status_ok: true,
                            status_text: "OK".to_string(),
                        });
                    }
                    Err(msg) => raw_probes.push(RawSensorProbe {
                        probe_name: "GAMEZONE GetFan2Speed".to_string(),
                        raw_value: raw.to_string(),
                        normalized_value: "Rejected".to_string(),
                        status_ok: false,
                        status_text: msg,
                    }),
                },
                Err(e) => raw_probes.push(RawSensorProbe {
                    probe_name: "GAMEZONE GetFan2Speed".to_string(),
                    raw_value: "--".to_string(),
                    normalized_value: "--".to_string(),
                    status_ok: false,
                    status_text: e.to_string(),
                }),
            }
        }
    }

    // 4. NVIDIA NVML direct (zero-wake D3cold check FIRST!)
    if caps.has_discrete_gpu {
        match crate::nvml::sample_nvml_detailed() {
            crate::nvml::NvmlStatus::Sleeping => {
                gpu_sleeping = true;
                gpu_temp_c = None;
                gpu_power_watts = None;
                gpu_source = Some("NVML (D3cold)".to_string());
                raw_probes.push(RawSensorProbe {
                    probe_name: "NVML (nvml.dll) dGPU".to_string(),
                    raw_value: "D3cold".to_string(),
                    normalized_value: "Sleeping".to_string(),
                    status_ok: true,
                    status_text: "OK (Skipped NVML to keep dGPU asleep)".to_string(),
                });
            }
            crate::nvml::NvmlStatus::Active {
                temp_c,
                power_w,
                core_clock_mhz,
                mem_clock_mhz,
                util_pct,
                vram_used_mb,
                vram_total_mb,
            } => {
                if let Some(t) = temp_c {
                    gpu_temp_c = Some(t);
                    gpu_source = Some("NVML".to_string());
                }
                if let Some(w) = power_w {
                    gpu_power_watts = Some(w);
                }
                gpu_core_clock_mhz = core_clock_mhz;
                gpu_mem_clock_mhz = mem_clock_mhz;
                gpu_util_pct = util_pct;
                gpu_vram_used_mb = vram_used_mb;
                gpu_vram_total_mb = vram_total_mb;
                raw_probes.push(RawSensorProbe {
                    probe_name: "NVML (nvml.dll) dGPU".to_string(),
                    raw_value: format!("T={:?} P={:?}", temp_c.map(|v| v as u32), power_w),
                    normalized_value: match (temp_c, power_w) {
                        (Some(t), Some(w)) => format!("{t:.0}°C / {w:.1}W"),
                        (Some(t), None) => format!("{t:.0}°C"),
                        (None, Some(w)) => format!("{w:.1}W"),
                        _ => "--".to_string(),
                    },
                    status_ok: true,
                    status_text: "OK (D0 active)".to_string(),
                });
            }
            crate::nvml::NvmlStatus::Unavailable(msg) => {
                raw_probes.push(RawSensorProbe {
                    probe_name: "NVML (nvml.dll) dGPU".to_string(),
                    raw_value: "--".to_string(),
                    normalized_value: "--".to_string(),
                    status_ok: false,
                    status_text: msg,
                });
            }
        }
    }

    // 5. Universal ACPI Thermal Zone fallback (only open WMIConnection if primary sources missed CPU temp)
    if cpu_temp_c.is_none() && caps.has_acpi_thermal_zone {
        let (acpi_c, acpi_raw, acpi_status) = crate::lib_util::read_acpi_thermal_zone_detailed();
        if let Some(t) = acpi_c {
            cpu_temp_c = Some(t);
            temp_source = Some("ACPI ThermalZone".to_string());
        }
        raw_probes.push(RawSensorProbe {
            probe_name: "MSAcpi_ThermalZoneTemperature".to_string(),
            raw_value: acpi_raw.map_or("--".to_string(), |r| format!("{r} dK")),
            normalized_value: acpi_c.map_or("--".to_string(), |c| format!("{c:.1}°C")),
            status_ok: acpi_c.is_some(),
            status_text: acpi_status,
        });
    }

    // 5b. Universal Windows ThermalZoneInformation PerfCounter fallback (ThinkPad / IdeaPad / Yoga)
    if cpu_temp_c.is_none() {
        let (perf_c, perf_status) = crate::lib_util::read_perf_thermal_zone_detailed();
        if let Some(t) = perf_c {
            cpu_temp_c = Some(t);
            temp_source = Some("Win32 ThermalZone".to_string());
        }
        raw_probes.push(RawSensorProbe {
            probe_name: "Win32 ThermalZoneInformation".to_string(),
            raw_value: perf_c.map_or("--".to_string(), |c| format!("{c:.1}°C")),
            normalized_value: perf_c.map_or("--".to_string(), |c| format!("{c:.1}°C")),
            status_ok: perf_c.is_some(),
            status_text: perf_status,
        });
    }

    // 6. Universal Win32 CPU Load % & Clock MHz
    let (cpu_load_pct, win_mhz) = crate::lib_util::read_cpu_load_and_clock();
    if cpu_freq_mhz.is_none() {
        cpu_freq_mhz = win_mhz;
    }

    let mut fan_rpms = Vec::with_capacity(2);
    if let Some(r1) = fan1_rpm {
        fan_rpms.push(r1);
        if let Some(r2) = fan2_rpm {
            fan_rpms.push(r2);
        }
    } else if let Some(r2) = fan2_rpm {
        fan_rpms.push(0);
        fan_rpms.push(r2);
    }

    Ok(TelemetrySnapshot {
        timestamp: Utc::now(),
        cpu_temp_c,
        cpu_load_pct,
        gpu_temp_c,
        gpu_sleeping,
        cpu_freq_mhz,
        gpu_power_watts,
        gpu_core_clock_mhz,
        gpu_mem_clock_mhz,
        gpu_util_pct,
        gpu_vram_used_mb,
        gpu_vram_total_mb,
        fan_rpms,
        fan_max_rpm,
        thermal_mode,
        battery: BatteryTelemetry {
            charge_mode,
            ..Default::default()
        },
        safety_override_active: false,
        temp_source,
        gpu_source,
        fan1_source,
        fan2_source,
        raw_probes,
    })
}
