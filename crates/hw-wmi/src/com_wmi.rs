//! Direct Win32 COM `IWbemServices::ExecMethod` bridge for Lenovo `ROOT\WMI` classes.
//! Always resolves real instance `__RELPATH` strings, dynamically inspects method schemas,
//! retries `VT_I4` -> `VT_UI4` -> `VT_UI1` on `WBEM_E_TYPE_MISMATCH`, and packs byte arrays
//! into COM `SAFEARRAY(VT_UI1)` buffers identically to OEM tools.

#[cfg(windows)]
use core::ffi::c_void;

use hw_core::{FanTableInspectorRow, HwError, HwResult, WmiMethodInfo};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FanTableBounds {
    pub fan_id: u32,
    pub sensor_id: u32,
    pub mode: u32,
    pub min_temp_c: Option<u32>,
    pub max_temp_c: Option<u32>,
    pub min_fan_speed: Option<u32>,
    pub max_fan_speed: Option<u32>,
    pub default_max_rpm: Option<u32>,
    pub current_max_rpm: Option<u32>,
    pub raw_fan_table: Vec<u16>,
    pub raw_sensor_table: Vec<u16>,
}

impl FanTableBounds {
    pub fn to_inspector_row(&self, max_rpm_override: Option<u32>) -> FanTableInspectorRow {
        FanTableInspectorRow {
            fan_id: self.fan_id,
            sensor_id: self.sensor_id,
            mode: self.mode,
            min_temp_c: self.min_temp_c,
            max_temp_c: self.max_temp_c,
            min_fan_speed: self.min_fan_speed,
            max_fan_speed: self.max_fan_speed,
            max_rpm: max_rpm_override
                .or(self.current_max_rpm)
                .or(self.default_max_rpm),
            fan_steps: self.raw_fan_table.clone(),
            temp_steps: self.raw_sensor_table.clone(),
        }
    }
}

#[cfg(windows)]
const RPC_C_AUTHN_WINNT: u32 = 10;
#[cfg(windows)]
const RPC_C_AUTHZ_NONE: u32 = 0;
#[cfg(windows)]
const WBEM_E_TYPE_MISMATCH: i32 = 0x8004_1005u32 as i32;

#[cfg(windows)]
fn fmt_hr(err: &windows::core::Error) -> String {
    format!("{:#010X} ({})", err.code().0 as u32, err.message())
}

/// RAII wrapper around Win32 `VARIANT` calling `VariantClear` on drop.
#[cfg(windows)]
struct OwnedVariant(windows::Win32::System::Variant::VARIANT);

#[cfg(windows)]
impl OwnedVariant {
    fn empty() -> Self {
        Self(windows::Win32::System::Variant::VARIANT::default())
    }

    fn from_i4(val: i32) -> Self {
        use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_I4};
        Self(windows::Win32::System::Variant::VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_I4,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 { lVal: val },
                }),
            },
        })
    }

    fn from_u32(val: u32) -> Self {
        use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_UI4};
        Self(windows::Win32::System::Variant::VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_UI4,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 { ulVal: val },
                }),
            },
        })
    }

    fn from_u8(val: u8) -> Self {
        use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_UI1};
        Self(windows::Win32::System::Variant::VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_UI1,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 { bVal: val },
                }),
            },
        })
    }

    fn from_bstr(val: &str) -> Self {
        use windows::core::BSTR;
        use windows::Win32::System::Variant::{VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BSTR};
        Self(windows::Win32::System::Variant::VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_BSTR,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 {
                        bstrVal: std::mem::ManuallyDrop::new(BSTR::from(val)),
                    },
                }),
            },
        })
    }

    fn from_bytes(bytes: &[u8]) -> HwResult<Self> {
        use windows::Win32::System::Ole::{
            SafeArrayAccessData, SafeArrayCreateVector, SafeArrayDestroy, SafeArrayUnaccessData,
        };
        use windows::Win32::System::Variant::{
            VARENUM, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_ARRAY, VT_UI1,
        };

        unsafe {
            let sa = SafeArrayCreateVector(VT_UI1, 0, bytes.len() as u32);
            if sa.is_null() {
                return Err(HwError::Wmi {
                    context: "SafeArrayCreateVector(VT_UI1)".to_string(),
                    message: "returned null SAFEARRAY pointer".to_string(),
                });
            }
            let mut data_ptr: *mut c_void = std::ptr::null_mut();
            if let Err(e) = SafeArrayAccessData(sa, &mut data_ptr) {
                let _ = SafeArrayDestroy(sa);
                return Err(HwError::Wmi {
                    context: "SafeArrayAccessData".to_string(),
                    message: fmt_hr(&e),
                });
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), data_ptr.cast::<u8>(), bytes.len());
            if let Err(e) = SafeArrayUnaccessData(sa) {
                let _ = SafeArrayDestroy(sa);
                return Err(HwError::Wmi {
                    context: "SafeArrayUnaccessData".to_string(),
                    message: fmt_hr(&e),
                });
            }

            Ok(Self(windows::Win32::System::Variant::VARIANT {
                Anonymous: VARIANT_0 {
                    Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                        vt: VARENUM(VT_ARRAY.0 | VT_UI1.0),
                        wReserved1: 0,
                        wReserved2: 0,
                        wReserved3: 0,
                        Anonymous: VARIANT_0_0_0 { parray: sa },
                    }),
                },
            }))
        }
    }

    fn from_bytes_as_i4(bytes: &[u8]) -> HwResult<Self> {
        use windows::Win32::System::Ole::{
            SafeArrayAccessData, SafeArrayCreateVector, SafeArrayDestroy, SafeArrayUnaccessData,
        };
        use windows::Win32::System::Variant::{
            VARENUM, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_ARRAY, VT_I4,
        };

        unsafe {
            let sa = SafeArrayCreateVector(VT_I4, 0, bytes.len() as u32);
            if sa.is_null() {
                return Err(HwError::Wmi {
                    context: "SafeArrayCreateVector(VT_I4)".to_string(),
                    message: "returned null SAFEARRAY pointer".to_string(),
                });
            }
            let mut data_ptr: *mut c_void = std::ptr::null_mut();
            if let Err(e) = SafeArrayAccessData(sa, &mut data_ptr) {
                let _ = SafeArrayDestroy(sa);
                return Err(HwError::Wmi {
                    context: "SafeArrayAccessData(VT_I4)".to_string(),
                    message: fmt_hr(&e),
                });
            }
            let dst = std::slice::from_raw_parts_mut(data_ptr.cast::<i32>(), bytes.len());
            for (d, &b) in dst.iter_mut().zip(bytes.iter()) {
                *d = b as i32;
            }
            if let Err(e) = SafeArrayUnaccessData(sa) {
                let _ = SafeArrayDestroy(sa);
                return Err(HwError::Wmi {
                    context: "SafeArrayUnaccessData(VT_I4)".to_string(),
                    message: fmt_hr(&e),
                });
            }

            Ok(Self(windows::Win32::System::Variant::VARIANT {
                Anonymous: VARIANT_0 {
                    Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                        vt: VARENUM(VT_ARRAY.0 | VT_I4.0),
                        wReserved1: 0,
                        wReserved2: 0,
                        wReserved3: 0,
                        Anonymous: VARIANT_0_0_0 { parray: sa },
                    }),
                },
            }))
        }
    }
}

#[cfg(windows)]
impl Drop for OwnedVariant {
    fn drop(&mut self) {
        // SAFETY: `self.0` is an exclusively owned initialized VARIANT.
        unsafe {
            let _ = windows::Win32::System::Variant::VariantClear(&mut self.0);
        }
    }
}

/// Calls `CoUninitialize` on drop when this session initialized COM on the current thread.
#[cfg(windows)]
struct ComInitGuard(bool);

#[cfg(windows)]
impl Drop for ComInitGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(windows)]
pub struct ComWmiSession {
    services: windows::Win32::System::Wmi::IWbemServices,
    // Field drop order is declaration order: `services` drops before `CoUninitialize`.
    _com_guard: ComInitGuard,
}

#[cfg(windows)]
impl ComWmiSession {
    pub fn connect(namespace: &str) -> HwResult<Self> {
        use windows::core::BSTR;
        use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, CLSCTX_INPROC_SERVER,
            COINIT_MULTITHREADED, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
        };
        use windows::Win32::System::Wmi::{IWbemLocator, WbemLocator};

        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let com_guard = ComInitGuard(hr.is_ok());
            if hr.is_err() && hr != RPC_E_CHANGED_MODE {
                return Err(HwError::Wmi {
                    context: "CoInitializeEx".to_string(),
                    message: format!("{:#010X}", hr.0 as u32),
                });
            }

            let locator: IWbemLocator =
                CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).map_err(|e| {
                    HwError::Wmi {
                        context: "CoCreateInstance(WbemLocator)".to_string(),
                        message: fmt_hr(&e),
                    }
                })?;

            let ns = BSTR::from(namespace);
            let services = locator
                .ConnectServer(&ns, &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None)
                .map_err(|e| HwError::Wmi {
                    context: format!("ConnectServer({namespace})"),
                    message: fmt_hr(&e),
                })?;

            let _ = CoSetProxyBlanket(
                &services,
                RPC_C_AUTHN_WINNT,
                RPC_C_AUTHZ_NONE,
                None,
                RPC_C_AUTHN_LEVEL_CALL,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            );

            Ok(Self {
                services,
                _com_guard: com_guard,
            })
        }
    }

    pub fn first_instance_relpath(&self, class_name: &str) -> HwResult<String> {
        use windows::core::{w, BSTR};
        use windows::Win32::System::Wmi::{
            IWbemClassObject, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
        };

        let query = format!("SELECT * FROM {class_name}");
        unsafe {
            let enumerator = self
                .services
                .ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from(query.as_str()),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("ExecQuery({class_name})"),
                    message: fmt_hr(&e),
                })?;

            let mut objs: [Option<IWbemClassObject>; 1] = [None];
            let mut returned = 0u32;
            enumerator
                .Next(5000, &mut objs, &mut returned)
                .ok()
                .map_err(|e| HwError::Wmi {
                    context: format!("IEnumWbemClassObject::Next({class_name})"),
                    message: fmt_hr(&e),
                })?;

            let Some(obj) = objs[0].take() else {
                return Err(HwError::BackendUnavailable {
                    backend: "WMI",
                    reason: format!(
                        "No instance returned for {class_name} (run as Administrator for ACPI WMI instances)"
                    ),
                });
            };

            let mut val = OwnedVariant::empty();
            obj.Get(w!("__RELPATH"), 0, &mut val.0, None, None)
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}.__RELPATH"),
                    message: fmt_hr(&e),
                })?;

            variant_to_string(&val.0).ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}.__RELPATH"),
                message: "returned empty or non-string __RELPATH".to_string(),
            })
        }
    }

    /// Generic dynamic WMI COM instance method caller:
    /// 1. Resolves the live instance `__RELPATH`.
    /// 2. Calls `class_obj.GetMethod(method_name)` to inspect real `in_params` / `out_params`.
    /// 3. Spawns `in_params`, sets parameter by exact name (or first non-system input property),
    ///    and passes `VT_I4`, retrying `VT_UI4` and `VT_UI1` on `WBEM_E_TYPE_MISMATCH`.
    /// 4. Executes on `__RELPATH` and extracts the first matching numeric property from `out_params`
    ///    (checking `value`, `Data`, `CurrentFanSpeed`, `Speed`, then first non-system numeric property).
    ///
    /// Returns `(relpath, out_prop_name, u32_value)`.
    pub fn exec_wmi_instance_method(
        &self,
        class_name: &str,
        method_name: &str,
        input_arg: Option<(&str, u32)>,
    ) -> HwResult<(String, String, u32)> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            self.services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("GetObject({class_name})"),
                    message: fmt_hr(&e),
                })?;
            let class_obj = class_obj.ok_or_else(|| HwError::Wmi {
                context: format!("GetObject({class_name})"),
                message: "null class object".to_string(),
            })?;

            let method_w: Vec<u16> = method_name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut in_sig: Option<IWbemClassObject> = None;
            let mut out_sig: Option<IWbemClassObject> = None;
            class_obj
                .GetMethod(
                    windows::core::PCWSTR(method_w.as_ptr()),
                    0,
                    &mut in_sig,
                    &mut out_sig,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::GetMethod({method_name})"),
                    message: fmt_hr(&e),
                })?;

            let out_names = out_sig
                .as_ref()
                .map(list_non_system_properties)
                .unwrap_or_default();

            let mut out_params: Option<IWbemClassObject> = None;
            if let Some((preferred_in, raw_val)) = input_arg {
                let sig = in_sig.ok_or_else(|| HwError::Wmi {
                    context: format!("{class_name}::{method_name}"),
                    message: "method has no input parameter schema".to_string(),
                })?;
                let in_names = list_non_system_properties(&sig);
                let chosen_in = in_names
                    .iter()
                    .find(|n| n.eq_ignore_ascii_case(preferred_in))
                    .cloned()
                    .or_else(|| in_names.into_iter().next())
                    .unwrap_or_else(|| preferred_in.to_string());
                let prop_w: Vec<u16> = chosen_in.encode_utf16().chain(std::iter::once(0)).collect();

                let candidates: Vec<OwnedVariant> = if raw_val <= u8::MAX as u32 {
                    vec![
                        OwnedVariant::from_i4(raw_val as i32),
                        OwnedVariant::from_u32(raw_val),
                        OwnedVariant::from_u8(raw_val as u8),
                    ]
                } else {
                    vec![
                        OwnedVariant::from_i4(raw_val as i32),
                        OwnedVariant::from_u32(raw_val),
                    ]
                };

                let mut last_err = None;
                let mut succeeded = false;
                for var in &candidates {
                    let in_params = sig.SpawnInstance(0).map_err(|e| HwError::Wmi {
                        context: format!("SpawnInstance({method_name})"),
                        message: fmt_hr(&e),
                    })?;
                    if let Err(e) =
                        in_params.Put(windows::core::PCWSTR(prop_w.as_ptr()), 0, &var.0, 0)
                    {
                        if e.code().0 == WBEM_E_TYPE_MISMATCH {
                            last_err = Some(fmt_hr(&e));
                            continue;
                        }
                        return Err(HwError::Wmi {
                            context: format!("{class_name}::{method_name}.Put({chosen_in})"),
                            message: fmt_hr(&e),
                        });
                    }
                    let mut attempt_out: Option<IWbemClassObject> = None;
                    match self.services.ExecMethod(
                        &BSTR::from(relpath.as_str()),
                        &BSTR::from(method_name),
                        Default::default(),
                        None,
                        &in_params,
                        Some(&mut attempt_out),
                        None,
                    ) {
                        Ok(()) => {
                            out_params = attempt_out;
                            succeeded = true;
                            break;
                        }
                        Err(e) if e.code().0 == WBEM_E_TYPE_MISMATCH => {
                            last_err = Some(fmt_hr(&e));
                            continue;
                        }
                        Err(e) => {
                            return Err(HwError::Wmi {
                                context: format!("{relpath}::{method_name}({chosen_in}={raw_val:#X})"),
                                message: format!("HRESULT {}", fmt_hr(&e)),
                            });
                        }
                    }
                }
                if !succeeded {
                    return Err(HwError::Wmi {
                        context: format!("{relpath}::{method_name}({chosen_in}={raw_val:#X})"),
                        message: format!(
                            "Type mismatch across VT_I4/VT_UI4/VT_UI1: {}",
                            last_err.unwrap_or_default()
                        ),
                    });
                }
            } else {
                self.services
                    .ExecMethod(
                        &BSTR::from(relpath.as_str()),
                        &BSTR::from(method_name),
                        Default::default(),
                        None,
                        None,
                        Some(&mut out_params),
                        None,
                    )
                    .map_err(|e| HwError::Wmi {
                        context: format!("{relpath}::{method_name}"),
                        message: format!("HRESULT {}", fmt_hr(&e)),
                    })?;
            }

            let out_obj = out_params.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "ExecMethod returned null out_params".to_string(),
            })?;

            // Preferred output property names first, then any non-system numeric property.
            let mut probe_names = vec![
                "value".to_string(),
                "Data".to_string(),
                "CurrentFanSpeed".to_string(),
                "Speed".to_string(),
            ];
            for n in list_non_system_properties(&out_obj) {
                if !probe_names.iter().any(|p| p.eq_ignore_ascii_case(&n)) {
                    probe_names.push(n);
                }
            }
            for n in out_names {
                if !probe_names.iter().any(|p| p.eq_ignore_ascii_case(&n)) {
                    probe_names.push(n);
                }
            }

            for prop in &probe_names {
                let prop_w: Vec<u16> = prop.encode_utf16().chain(std::iter::once(0)).collect();
                let mut val = OwnedVariant::empty();
                if out_obj
                    .Get(windows::core::PCWSTR(prop_w.as_ptr()), 0, &mut val.0, None, None)
                    .is_ok()
                {
                    if let Some(num) = variant_to_u32(&val.0) {
                        return Ok((relpath, prop.clone(), num));
                    }
                }
            }

            Err(HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: format!(
                    "No numeric output property found (checked {:?})",
                    probe_names
                ),
            })
        }
    }

    /// Runtime WMI class method introspection via `BeginMethodEnumeration` / `NextMethod`.
    pub fn inspect_class_methods(&self, class_name: &str) -> Vec<WmiMethodInfo> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let mut results = Vec::new();
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            if self
                .services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .is_err()
            {
                return results;
            }
            let Some(class_obj) = class_obj else {
                return results;
            };
            if class_obj.BeginMethodEnumeration(0).is_err() {
                return results;
            }
            loop {
                let mut name_bstr = BSTR::new();
                let mut in_sig: Option<IWbemClassObject> = None;
                let mut out_sig: Option<IWbemClassObject> = None;
                let hr = class_obj.NextMethod(0, &mut name_bstr, &mut in_sig, &mut out_sig);
                if hr.is_err() || name_bstr.is_empty() {
                    break;
                }
                let method_name = name_bstr.to_string();
                let in_params = in_sig
                    .as_ref()
                    .map(list_non_system_properties)
                    .unwrap_or_default();
                let out_params = out_sig
                    .as_ref()
                    .map(list_non_system_properties)
                    .unwrap_or_default();
                results.push(WmiMethodInfo {
                    class_name: class_name.to_string(),
                    method_name,
                    in_params,
                    out_params,
                });
            }
            let _ = class_obj.EndMethodEnumeration();
        }
        results
    }

    pub fn exec_out_u32(
        &self,
        class_name: &str,
        method_name: &str,
        out_prop: &str,
    ) -> HwResult<(String, u32)> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut out_params: Option<IWbemClassObject> = None;
            self.services
                .ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    None,
                    Some(&mut out_params),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{relpath}::{method_name}"),
                    message: format!("HRESULT {}", fmt_hr(&e)),
                })?;

            let out_obj = out_params.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "ExecMethod returned null out_params".to_string(),
            })?;

            let mut val = OwnedVariant::empty();
            let prop_w: Vec<u16> = out_prop.encode_utf16().chain(std::iter::once(0)).collect();
            out_obj
                .Get(windows::core::PCWSTR(prop_w.as_ptr()), 0, &mut val.0, None, None)
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::{method_name}.{out_prop}"),
                    message: fmt_hr(&e),
                })?;

            let num = variant_to_u32(&val.0).ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}.{out_prop}"),
                message: "unexpected VARIANT type for integer output".to_string(),
            })?;
            Ok((relpath, num))
        }
    }

    pub fn exec_in_u32(
        &self,
        class_name: &str,
        method_name: &str,
        in_prop: &str,
        value: u32,
    ) -> HwResult<String> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            self.services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("GetObject({class_name})"),
                    message: fmt_hr(&e),
                })?;
            let class_obj = class_obj.ok_or_else(|| HwError::Wmi {
                context: format!("GetObject({class_name})"),
                message: "null class object".to_string(),
            })?;

            let method_w: Vec<u16> = method_name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut sig_obj: Option<IWbemClassObject> = None;
            class_obj
                .GetMethod(
                    windows::core::PCWSTR(method_w.as_ptr()),
                    0,
                    &mut sig_obj,
                    std::ptr::null_mut(),
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::GetMethod({method_name})"),
                    message: fmt_hr(&e),
                })?;
            let sig = sig_obj.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "method has no input parameter schema".to_string(),
            })?;

            let in_names = list_non_system_properties(&sig);
            let chosen_in = in_names
                .iter()
                .find(|n| n.eq_ignore_ascii_case(in_prop))
                .cloned()
                .or_else(|| in_names.into_iter().next())
                .unwrap_or_else(|| in_prop.to_string());
            let prop_w: Vec<u16> = chosen_in.encode_utf16().chain(std::iter::once(0)).collect();

            let candidates: Vec<OwnedVariant> = if value <= u8::MAX as u32 {
                vec![
                    OwnedVariant::from_i4(value as i32),
                    OwnedVariant::from_u32(value),
                    OwnedVariant::from_u8(value as u8),
                ]
            } else {
                vec![
                    OwnedVariant::from_i4(value as i32),
                    OwnedVariant::from_u32(value),
                ]
            };

            let mut last_err = None;
            for var in &candidates {
                let in_params = sig.SpawnInstance(0).map_err(|e| HwError::Wmi {
                    context: format!("SpawnInstance({method_name})"),
                    message: fmt_hr(&e),
                })?;
                if let Err(e) =
                    in_params.Put(windows::core::PCWSTR(prop_w.as_ptr()), 0, &var.0, 0)
                {
                    if e.code().0 == WBEM_E_TYPE_MISMATCH {
                        last_err = Some(fmt_hr(&e));
                        continue;
                    }
                    return Err(HwError::Wmi {
                        context: format!("{method_name}.Put({chosen_in})"),
                        message: fmt_hr(&e),
                    });
                }
                let mut out_params: Option<IWbemClassObject> = None;
                match self.services.ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    &in_params,
                    Some(&mut out_params),
                    None,
                ) {
                    Ok(()) => return Ok(relpath),
                    Err(e) if e.code().0 == WBEM_E_TYPE_MISMATCH => {
                        last_err = Some(fmt_hr(&e));
                        continue;
                    }
                    Err(e) => {
                        return Err(HwError::Wmi {
                            context: format!("{relpath}::{method_name}({chosen_in}={value})"),
                            message: format!("HRESULT {}", fmt_hr(&e)),
                        });
                    }
                }
            }

            Err(HwError::Wmi {
                context: format!("{relpath}::{method_name}({chosen_in}={value})"),
                message: format!(
                    "Type mismatch across VT_I4/VT_UI4/VT_UI1: {}",
                    last_err.unwrap_or_default()
                ),
            })
        }
    }

    pub fn exec_in_bytes(
        &self,
        class_name: &str,
        method_name: &str,
        in_prop: &str,
        bytes: &[u8],
    ) -> HwResult<String> {
        let var_u8 = OwnedVariant::from_bytes(bytes)?;
        match self.exec_with_single_param(class_name, method_name, in_prop, &var_u8.0) {
            Ok(rp) => Ok(rp),
            Err(e) if e.to_string().contains("0x80041005") => {
                let var_i4 = OwnedVariant::from_bytes_as_i4(bytes)?;
                self.exec_with_single_param(class_name, method_name, in_prop, &var_i4.0)
            }
            Err(e) => Err(e),
        }
    }

    pub fn exec_in_string(
        &self,
        class_name: &str,
        method_name: &str,
        in_prop: &str,
        value: &str,
        out_prop: &str,
    ) -> HwResult<String> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        let var = OwnedVariant::from_bstr(value);
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            self.services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("GetObject({class_name})"),
                    message: fmt_hr(&e),
                })?;
            let class_obj = class_obj.ok_or_else(|| HwError::Wmi {
                context: format!("GetObject({class_name})"),
                message: "null class object".to_string(),
            })?;

            let method_w: Vec<u16> = method_name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut sig_obj: Option<IWbemClassObject> = None;
            class_obj
                .GetMethod(
                    windows::core::PCWSTR(method_w.as_ptr()),
                    0,
                    &mut sig_obj,
                    std::ptr::null_mut(),
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::GetMethod({method_name})"),
                    message: fmt_hr(&e),
                })?;
            let in_params = sig_obj
                .ok_or_else(|| HwError::Wmi {
                    context: format!("{class_name}::{method_name}"),
                    message: "missing input schema".to_string(),
                })?
                .SpawnInstance(0)
                .map_err(|e| HwError::Wmi {
                    context: format!("SpawnInstance({method_name})"),
                    message: fmt_hr(&e),
                })?;
            let prop_w: Vec<u16> = in_prop.encode_utf16().chain(std::iter::once(0)).collect();
            in_params
                .Put(windows::core::PCWSTR(prop_w.as_ptr()), 0, &var.0, 0)
                .map_err(|e| HwError::Wmi {
                    context: format!("{method_name}.Put({in_prop})"),
                    message: fmt_hr(&e),
                })?;

            let mut out_params: Option<IWbemClassObject> = None;
            self.services
                .ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    &in_params,
                    Some(&mut out_params),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{relpath}::{method_name}"),
                    message: format!("HRESULT {}", fmt_hr(&e)),
                })?;

            let out_obj = out_params.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "null out_params".to_string(),
            })?;
            let mut out_val = OwnedVariant::empty();
            let out_w: Vec<u16> = out_prop.encode_utf16().chain(std::iter::once(0)).collect();
            out_obj
                .Get(windows::core::PCWSTR(out_w.as_ptr()), 0, &mut out_val.0, None, None)
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::{method_name}.{out_prop}"),
                    message: fmt_hr(&e),
                })?;
            Ok(variant_to_string(&out_val.0).unwrap_or_default())
        }
    }

    pub fn exec_no_in_out_string(
        &self,
        class_name: &str,
        method_name: &str,
        out_prop: &str,
    ) -> HwResult<String> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut out_params: Option<IWbemClassObject> = None;
            self.services
                .ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    None,
                    Some(&mut out_params),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{relpath}::{method_name}"),
                    message: format!("HRESULT {}", fmt_hr(&e)),
                })?;
            let out_obj = out_params.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "null out_params".to_string(),
            })?;
            let mut out_val = OwnedVariant::empty();
            let out_w: Vec<u16> = out_prop.encode_utf16().chain(std::iter::once(0)).collect();
            out_obj
                .Get(windows::core::PCWSTR(out_w.as_ptr()), 0, &mut out_val.0, None, None)
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::{method_name}.{out_prop}"),
                    message: fmt_hr(&e),
                })?;
            Ok(variant_to_string(&out_val.0).unwrap_or_default())
        }
    }

    fn exec_with_single_param(
        &self,
        class_name: &str,
        method_name: &str,
        in_prop: &str,
        var: &windows::Win32::System::Variant::VARIANT,
    ) -> HwResult<String> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            self.services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("GetObject({class_name})"),
                    message: fmt_hr(&e),
                })?;
            let class_obj = class_obj.ok_or_else(|| HwError::Wmi {
                context: format!("GetObject({class_name})"),
                message: "null class object".to_string(),
            })?;

            let method_w: Vec<u16> = method_name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut sig_obj: Option<IWbemClassObject> = None;
            class_obj
                .GetMethod(
                    windows::core::PCWSTR(method_w.as_ptr()),
                    0,
                    &mut sig_obj,
                    std::ptr::null_mut(),
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::GetMethod({method_name})"),
                    message: fmt_hr(&e),
                })?;
            let sig = sig_obj.ok_or_else(|| HwError::Wmi {
                context: format!("{class_name}::{method_name}"),
                message: "method has no input parameter schema".to_string(),
            })?;
            let in_names = list_non_system_properties(&sig);
            let chosen_in = in_names
                .iter()
                .find(|n| n.eq_ignore_ascii_case(in_prop))
                .cloned()
                .or_else(|| in_names.into_iter().next())
                .unwrap_or_else(|| in_prop.to_string());
            let in_params = sig.SpawnInstance(0).map_err(|e| HwError::Wmi {
                context: format!("SpawnInstance({method_name})"),
                message: fmt_hr(&e),
            })?;

            let prop_w: Vec<u16> = chosen_in.encode_utf16().chain(std::iter::once(0)).collect();
            in_params
                .Put(windows::core::PCWSTR(prop_w.as_ptr()), 0, var, 0)
                .map_err(|e| HwError::Wmi {
                    context: format!("{method_name}.Put({chosen_in})"),
                    message: fmt_hr(&e),
                })?;

            let mut out_params: Option<IWbemClassObject> = None;
            self.services
                .ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    &in_params,
                    Some(&mut out_params),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{relpath}::{method_name}"),
                    message: format!("HRESULT {}", fmt_hr(&e)),
                })?;
            Ok(relpath)
        }
    }

    pub fn exec_multi_in_u32(
        &self,
        class_name: &str,
        method_name: &str,
        args: &[(&str, u32)],
    ) -> HwResult<String> {
        use windows::core::BSTR;
        use windows::Win32::System::Wmi::IWbemClassObject;

        let relpath = self.first_instance_relpath(class_name)?;
        unsafe {
            let mut class_obj: Option<IWbemClassObject> = None;
            self.services
                .GetObject(
                    &BSTR::from(class_name),
                    Default::default(),
                    None,
                    Some(&mut class_obj),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("GetObject({class_name})"),
                    message: fmt_hr(&e),
                })?;
            let class_obj = class_obj.ok_or_else(|| HwError::Wmi {
                context: format!("GetObject({class_name})"),
                message: "null class object".to_string(),
            })?;

            let method_w: Vec<u16> = method_name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut sig_obj: Option<IWbemClassObject> = None;
            class_obj
                .GetMethod(
                    windows::core::PCWSTR(method_w.as_ptr()),
                    0,
                    &mut sig_obj,
                    std::ptr::null_mut(),
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{class_name}::GetMethod({method_name})"),
                    message: fmt_hr(&e),
                })?;
            let in_params = sig_obj
                .ok_or_else(|| HwError::Wmi {
                    context: format!("{class_name}::{method_name}"),
                    message: "missing input schema".to_string(),
                })?
                .SpawnInstance(0)
                .map_err(|e| HwError::Wmi {
                    context: format!("SpawnInstance({method_name})"),
                    message: fmt_hr(&e),
                })?;

            for &(prop, val) in args {
                let prop_w: Vec<u16> = prop.encode_utf16().chain(std::iter::once(0)).collect();
                let candidates: Vec<OwnedVariant> = if val <= u8::MAX as u32 {
                    vec![
                        OwnedVariant::from_i4(val as i32),
                        OwnedVariant::from_u32(val),
                        OwnedVariant::from_u8(val as u8),
                    ]
                } else {
                    vec![OwnedVariant::from_i4(val as i32), OwnedVariant::from_u32(val)]
                };
                let mut put_ok = false;
                let mut last_err = None;
                for v in &candidates {
                    match in_params.Put(windows::core::PCWSTR(prop_w.as_ptr()), 0, &v.0, 0) {
                        Ok(()) => {
                            put_ok = true;
                            break;
                        }
                        Err(e) if e.code().0 == WBEM_E_TYPE_MISMATCH => {
                            last_err = Some(fmt_hr(&e));
                        }
                        Err(e) => {
                            return Err(HwError::Wmi {
                                context: format!("{method_name}.Put({prop})"),
                                message: fmt_hr(&e),
                            });
                        }
                    }
                }
                if !put_ok {
                    return Err(HwError::Wmi {
                        context: format!("{method_name}.Put({prop})"),
                        message: format!(
                            "Type mismatch across VT_I4/VT_UI4/VT_UI1: {}",
                            last_err.unwrap_or_default()
                        ),
                    });
                }
            }

            let mut out_params: Option<IWbemClassObject> = None;
            self.services
                .ExecMethod(
                    &BSTR::from(relpath.as_str()),
                    &BSTR::from(method_name),
                    Default::default(),
                    None,
                    &in_params,
                    Some(&mut out_params),
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: format!("{relpath}::{method_name}"),
                    message: format!("HRESULT {}", fmt_hr(&e)),
                })?;
            Ok(relpath)
        }
    }

    pub fn exec_two_in_u32(
        &self,
        class_name: &str,
        method_name: &str,
        prop1: &str,
        val1: u32,
        prop2: &str,
        val2: u32,
    ) -> HwResult<String> {
        self.exec_multi_in_u32(class_name, method_name, &[(prop1, val1), (prop2, val2)])
    }

    pub fn query_fan_table_bounds(&self) -> HwResult<Vec<FanTableBounds>> {
        use windows::core::{w, BSTR};
        use windows::Win32::System::Wmi::{
            IWbemClassObject, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
        };

        let mut results = Vec::new();
        let mut max_rpms: Vec<(u32, Option<u32>, Option<u32>)> = Vec::new();

        unsafe {
            if let Ok(en) = self.services.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT * FROM LENOVO_FAN_MAX_SPEED_DATA"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            ) {
                loop {
                    let mut objs: [Option<IWbemClassObject>; 1] = [None];
                    let mut ret = 0u32;
                    if en.Next(3000, &mut objs, &mut ret).is_err() || ret == 0 {
                        break;
                    }
                    if let Some(obj) = objs[0].take() {
                        let fan_id = get_obj_u32(&obj, w!("Fan_Id")).unwrap_or(0);
                        let cur = get_obj_u32(&obj, w!("Fan_CurrentMaxSpeed"));
                        let def = get_obj_u32(&obj, w!("Fan_DefaultMaxSpeed"));
                        max_rpms.push((fan_id, cur, def));
                    }
                }
            }

            let enumerator = self
                .services
                .ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from("SELECT * FROM LENOVO_FAN_TABLE_DATA"),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                )
                .map_err(|e| HwError::Wmi {
                    context: "ExecQuery(LENOVO_FAN_TABLE_DATA)".to_string(),
                    message: fmt_hr(&e),
                })?;

            loop {
                let mut objs: [Option<IWbemClassObject>; 1] = [None];
                let mut ret = 0u32;
                if enumerator.Next(3000, &mut objs, &mut ret).is_err() || ret == 0 {
                    break;
                }
                if let Some(obj) = objs[0].take() {
                    let fan_id = get_obj_u32(&obj, w!("Fan_Id")).unwrap_or(0);
                    let sensor_id = get_obj_u32(&obj, w!("Sensor_ID")).unwrap_or(0);
                    let mode = get_obj_u32(&obj, w!("Mode")).unwrap_or(0);
                    let min_t = get_obj_u32(&obj, w!("MinSensorTemperature"))
                        .or_else(|| get_obj_u32(&obj, w!("CPU_Lower_Temp")))
                        .or_else(|| get_obj_u32(&obj, w!("GPU_Lower_Temp")));
                    let max_t = get_obj_u32(&obj, w!("MaxSensorTemperature"))
                        .or_else(|| get_obj_u32(&obj, w!("CPU_Upper_Temp")))
                        .or_else(|| get_obj_u32(&obj, w!("GPU_Upper_Temp")));
                    let min_s = get_obj_u32(&obj, w!("CurrentFanMinSpeed"));
                    let max_s = get_obj_u32(&obj, w!("CurrentFanMaxSpeed"));

                    let mut v_ft = OwnedVariant::empty();
                    let raw_fan_table = if obj
                        .Get(w!("FanTable_Data"), 0, &mut v_ft.0, None, None)
                        .is_ok()
                        || obj
                            .Get(w!("Fan1_Speed"), 0, &mut v_ft.0, None, None)
                            .is_ok()
                    {
                        variant_to_u16_vec(&v_ft.0)
                    } else {
                        Vec::new()
                    };

                    let mut v_st = OwnedVariant::empty();
                    let raw_sensor_table = if obj
                        .Get(w!("SensorTable_Data"), 0, &mut v_st.0, None, None)
                        .is_ok()
                        || obj
                            .Get(w!("CPU_Upper_Temp"), 0, &mut v_st.0, None, None)
                            .is_ok()
                    {
                        variant_to_u16_vec(&v_st.0)
                    } else {
                        Vec::new()
                    };

                    let max_match = max_rpms.iter().find(|(id, _, _)| *id == fan_id);
                    results.push(FanTableBounds {
                        fan_id,
                        sensor_id,
                        mode,
                        min_temp_c: min_t,
                        max_temp_c: max_t,
                        min_fan_speed: min_s,
                        max_fan_speed: max_s,
                        default_max_rpm: max_match.and_then(|x| x.2),
                        current_max_rpm: max_match.and_then(|x| x.1),
                        raw_fan_table,
                        raw_sensor_table,
                    });
                }
            }
        }
        Ok(results)
    }
}

#[cfg(windows)]
fn list_non_system_properties(
    obj: &windows::Win32::System::Wmi::IWbemClassObject,
) -> Vec<String> {
    use windows::core::BSTR;
    use windows::Win32::System::Ole::{
        SafeArrayDestroy, SafeArrayGetElement, SafeArrayGetLBound, SafeArrayGetUBound,
    };
    use windows::Win32::System::Wmi::WBEM_FLAG_NONSYSTEM_ONLY;

    unsafe {
        let Ok(sa) = obj.GetNames(None, WBEM_FLAG_NONSYSTEM_ONLY, std::ptr::null()) else {
            return Vec::new();
        };
        if sa.is_null() {
            return Vec::new();
        }
        let mut names = Vec::new();
        if let (Ok(lb), Ok(ub)) = (SafeArrayGetLBound(sa, 1), SafeArrayGetUBound(sa, 1)) {
            for idx in lb..=ub {
                let mut bstr = BSTR::new();
                if SafeArrayGetElement(sa, &idx, (&mut bstr as *mut BSTR).cast()).is_ok()
                    && !bstr.is_empty()
                {
                    names.push(bstr.to_string());
                }
            }
        }
        let _ = SafeArrayDestroy(sa);
        names
    }
}

#[cfg(windows)]
unsafe fn get_obj_u32(
    obj: &windows::Win32::System::Wmi::IWbemClassObject,
    name: windows::core::PCWSTR,
) -> Option<u32> {
    let mut val = OwnedVariant::empty();
    obj.Get(name, 0, &mut val.0, None, None).ok()?;
    variant_to_u32(&val.0)
}

#[cfg(windows)]
fn variant_to_string(var: &windows::Win32::System::Variant::VARIANT) -> Option<String> {
    use windows::Win32::System::Variant::VT_BSTR;
    unsafe {
        let inner = &var.Anonymous.Anonymous;
        if inner.vt == VT_BSTR && !inner.Anonymous.bstrVal.is_empty() {
            Some(inner.Anonymous.bstrVal.to_string())
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn variant_to_u32(var: &windows::Win32::System::Variant::VARIANT) -> Option<u32> {
    use windows::Win32::System::Variant::{VT_I1, VT_I2, VT_I4, VT_UI1, VT_UI2, VT_UI4};

    unsafe {
        let inner = &var.Anonymous.Anonymous;
        match inner.vt {
            VT_UI4 => Some(inner.Anonymous.ulVal),
            VT_UI2 => Some(inner.Anonymous.uiVal as u32),
            VT_UI1 => Some(inner.Anonymous.bVal as u32),
            VT_I4 if inner.Anonymous.lVal >= 0 => Some(inner.Anonymous.lVal as u32),
            VT_I2 if inner.Anonymous.iVal >= 0 => Some(inner.Anonymous.iVal as u32),
            VT_I1 if inner.Anonymous.cVal >= 0 => Some(inner.Anonymous.cVal as u32),
            _ => None,
        }
    }
}

#[cfg(windows)]
fn variant_to_u16_vec(var: &windows::Win32::System::Variant::VARIANT) -> Vec<u16> {
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayUnaccessData,
    };
    use windows::Win32::System::Variant::{VT_ARRAY, VT_I2, VT_I4, VT_UI1, VT_UI2, VT_UI4};

    unsafe {
        let inner = &var.Anonymous.Anonymous;
        if inner.vt.0 & VT_ARRAY.0 == 0 || inner.Anonymous.parray.is_null() {
            return Vec::new();
        }
        let sa = inner.Anonymous.parray;
        let Ok(lb) = SafeArrayGetLBound(sa, 1) else {
            return Vec::new();
        };
        let Ok(ub) = SafeArrayGetUBound(sa, 1) else {
            return Vec::new();
        };
        if ub < lb {
            return Vec::new();
        }
        let len = (ub - lb + 1) as usize;
        let elem_vt = inner.vt.0 & !VT_ARRAY.0;
        let mut ptr: *mut c_void = std::ptr::null_mut();
        if SafeArrayAccessData(sa, &mut ptr).is_err() || ptr.is_null() {
            return Vec::new();
        }
        let out = if elem_vt == VT_UI2.0 {
            std::slice::from_raw_parts(ptr.cast::<u16>(), len).to_vec()
        } else if elem_vt == VT_UI1.0 {
            std::slice::from_raw_parts(ptr.cast::<u8>(), len)
                .iter()
                .map(|&v| v as u16)
                .collect()
        } else if elem_vt == VT_I2.0 {
            std::slice::from_raw_parts(ptr.cast::<i16>(), len)
                .iter()
                .map(|&v| v.max(0) as u16)
                .collect()
        } else if elem_vt == VT_UI4.0 {
            std::slice::from_raw_parts(ptr.cast::<u32>(), len)
                .iter()
                .map(|&v| v.min(u16::MAX as u32) as u16)
                .collect()
        } else if elem_vt == VT_I4.0 {
            std::slice::from_raw_parts(ptr.cast::<i32>(), len)
                .iter()
                .map(|&v| v.clamp(0, u16::MAX as i32) as u16)
                .collect()
        } else {
            Vec::new()
        };
        let _ = SafeArrayUnaccessData(sa);
        out
    }
}

#[cfg(not(windows))]
pub struct ComWmiSession;

#[cfg(not(windows))]
impl ComWmiSession {
    pub fn connect(_namespace: &str) -> HwResult<Self> {
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
    pub fn query_fan_table_bounds(&self) -> HwResult<Vec<FanTableBounds>> {
        Ok(Vec::new())
    }
    pub fn inspect_class_methods(&self, _class_name: &str) -> Vec<WmiMethodInfo> {
        Vec::new()
    }
    pub fn exec_wmi_instance_method(
        &self,
        _class_name: &str,
        _method_name: &str,
        _input_arg: Option<(&str, u32)>,
    ) -> HwResult<(String, String, u32)> {
        Err(HwError::BackendUnavailable {
            backend: "WMI",
            reason: "Windows only".to_string(),
        })
    }
}
