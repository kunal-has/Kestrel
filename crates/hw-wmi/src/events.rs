//! Async Lenovo WMI event subscribers:
//! - `LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT` (`Fn + Q`: `1`=Quiet, `2`=Balanced, `3`=Performance, `255`=Custom)
//! - `LENOVO_UTILITY_EVENT` (`Fn + Space`: `0x1000`, `0x0010`, `0x0011`, `0x0024`; `Fn + F9` Smart Key)
//! - `LENOVO_GAMEZONE_KEY_EVENT` (secondary backup listener logging every event property)

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use hw_core::{ThermalMode, ThermalModeEvent, UtilityKeyEvent};
use tokio::sync::broadcast;
use tracing::{info, warn};

pub const SMART_FAN_EVENT_QUERY: &str = "SELECT * FROM LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT";
pub const UTILITY_EVENT_QUERY: &str = "SELECT * FROM LENOVO_UTILITY_EVENT";
pub const GAMEZONE_KEY_EVENT_QUERY: &str = "SELECT * FROM LENOVO_GAMEZONE_KEY_EVENT";

/// Built-in verified Lenovo `Fn + Space` backlight-cycle codes:
/// - `4096` (`0x1000`): Legion / LOQ `SpecialKey::FnSpace`
/// - `16` (`0x0010`), `17` (`0x0011`), `24` (`0x0018`), `32..=36` (`0x0020..=0x0024`),
///   and `0x1010`/`0x1011`/`0x1018`/`0x1020`/`0x1024`: IdeaPad / Yoga / LOQ / Legion BIOS codes
pub const BUILTIN_FN_SPACE_CODES: &[u32] = &[
    0x1000, 0x0010, 0x0011, 0x0018, 0x0020, 0x0021, 0x0022, 0x0023, 0x0024, 0x1010, 0x1011,
    0x1018, 0x1020, 0x1024,
];

/// Returns true if the WMI event class itself is dedicated to keyboard/RGB lighting state changes
/// (in which case ANY event on that class indicates a physical `Fn + Space` / lighting transition).
pub fn is_lighting_event_class(class_name: &str) -> bool {
    let up = class_name.to_ascii_uppercase();
    up.contains("LIGHTING")
        || up.contains("RGB")
        || up.contains("BACKLIGHT")
        || up.contains("SPECTRUM")
}

/// Returns true for Lenovo `Fn + Space` backlight-cycle event codes (built-in or user-learned).
pub fn is_fn_space_press(code: u32, custom_codes: &[u32]) -> bool {
    BUILTIN_FN_SPACE_CODES.contains(&code) || custom_codes.contains(&code)
}

/// Known `LENOVO_UTILITY_EVENT.PressTypeDataVal` codes emitted by the Lenovo Smart Key (`Fn + F9`).
/// Strictly excludes `Fn + Space` backlight cycle codes (`0x1000`, `0x0010`, `0x0011`, `0x0024`)
/// so pressing `Fn + Space` never hides/toggles the window!
pub fn is_smart_key_press(code: u32) -> bool {
    matches!(code, 0x04 | 0x0C | 0x16 | 0x1001)
}

pub struct FnQListenerHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl FnQListenerHandle {
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for FnQListenerHandle {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }
}

pub struct UtilityListenerHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl UtilityListenerHandle {
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for UtilityListenerHandle {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }
}

/// Spawns a dedicated background listener thread for `LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT`.
pub fn spawn_fn_q_listener(tx: broadcast::Sender<ThermalModeEvent>) -> FnQListenerHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop_flag);

    let join_handle = std::thread::Builder::new()
        .name("kestrel-wmi-fnq".to_string())
        .spawn(move || {
            #[cfg(windows)]
            {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_time()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        warn!("failed to create Fn+Q WMI listener runtime: {e}");
                        return;
                    }
                };
                rt.block_on(run_windows_event_loop(tx, thread_stop));
            }
            #[cfg(not(windows))]
            {
                let _ = (tx, thread_stop);
            }
        })
        .ok();

    FnQListenerHandle {
        stop_flag,
        join_handle,
    }
}

/// Spawns dedicated background listener threads for `LENOVO_UTILITY_EVENT`,
/// `LENOVO_GAMEZONE_KEY_EVENT`, `LENOVO_LIGHTING_EVENT`, `LENOVO_GAMEZONE_LIGHTING_EVENT`,
/// and any other dynamically discovered Lenovo lighting/key WMI event class in `ROOT\WMI`.
pub fn spawn_utility_event_listener(tx: broadcast::Sender<UtilityKeyEvent>) -> UtilityListenerHandle {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop_flag);
    let tx_extra = tx.clone();
    let stop_extra = Arc::clone(&stop_flag);

    let join_handle = std::thread::Builder::new()
        .name("kestrel-wmi-utility".to_string())
        .spawn(move || {
            #[cfg(windows)]
            {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_time()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        warn!("failed to create LENOVO_UTILITY_EVENT runtime: {e}");
                        return;
                    }
                };
                rt.block_on(run_utility_event_loop(tx, thread_stop));
            }
            #[cfg(not(windows))]
            {
                let _ = (tx, thread_stop);
            }
        })
        .ok();

    // Single shared lightweight runtime for all additional Lenovo key / lighting WMI event classes
    // (saves ~5–7 OS threads & ~15 MB RAM compared to 1 runtime per WMI class).
    #[cfg(windows)]
    let _ = std::thread::Builder::new()
        .name("kestrel-wmi-extra".to_string())
        .spawn(move || {
            let classes = discover_extra_lenovo_event_classes();
            if classes.is_empty() {
                return;
            }
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
            else {
                return;
            };
            let local = tokio::task::LocalSet::new();
            rt.block_on(local.run_until(async move {
                let mut handles = Vec::with_capacity(classes.len());
                for cls in classes {
                    let tx_c = tx_extra.clone();
                    let stop_c = Arc::clone(&stop_extra);
                    handles.push(tokio::task::spawn_local(run_named_event_loop(
                        cls, tx_c, stop_c,
                    )));
                }
                for h in handles {
                    let _ = h.await;
                }
            }));
        });
    #[cfg(not(windows))]
    let _ = (tx_extra, stop_extra);

    UtilityListenerHandle {
        stop_flag,
        join_handle,
    }
}

#[cfg(windows)]
async fn run_windows_event_loop(
    tx: broadcast::Sender<ThermalModeEvent>,
    stop_flag: Arc<AtomicBool>,
) {
    use futures_util::StreamExt;
    use crate::probe::variant_to_u32;

    while !stop_flag.load(Ordering::Relaxed) {
        let con = match crate::methods::connect_lenovo_wmi() {
            Ok(c) => c,
            Err(e) => {
                warn!("Fn+Q WMI connect failed, retrying in 5s: {e}");
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
        };

        let stream = match con.exec_notification_query_async(SMART_FAN_EVENT_QUERY) {
            Ok(s) => {
                info!("Subscribed to LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT");
                s
            }
            Err(e) => {
                warn!("Fn+Q event subscription failed ({e}); retrying in 10s");
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            }
        };
        let mut stream = std::pin::pin!(stream);

        loop {
            if stop_flag.load(Ordering::Relaxed) {
                return;
            }
            match tokio::time::timeout(Duration::from_secs(2), stream.next()).await {
                Ok(Some(Ok(event_obj))) => {
                    let raw_code = event_obj
                        .get_property("mode")
                        .ok()
                        .and_then(|v| variant_to_u32(Some(&v)))
                        .unwrap_or(0);
                    if let Some(mode) = ThermalMode::from_wmi_code(raw_code) {
                        let _ = tx.send(ThermalModeEvent {
                            mode,
                            raw_code,
                            source: "Fn+Q (WMI)".to_string(),
                            timestamp: Utc::now(),
                        });
                    } else {
                        warn!("Received unknown SmartFanMode event code: {raw_code}");
                    }
                }
                Ok(Some(Err(e))) => {
                    warn!("Fn+Q WMI stream error ({e}); re-subscribing");
                    break;
                }
                Ok(None) => {
                    warn!("Fn+Q WMI event stream ended; re-subscribing");
                    break;
                }
                Err(_) => {}
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

#[cfg(windows)]
fn extract_event_props(event_obj: &wmi::IWbemClassWrapper) -> (u32, String) {
    use crate::probe::variant_to_u32;

    // Prefer exact known Lenovo event payload fields first (never let a 0 field overwrite a non-zero code).
    let mut primary = 0u32;
    for preferred in ["PressTypeDataVal", "EventData", "Data", "KeyCode", "mode"] {
        if let Ok(val) = event_obj.get_property(preferred) {
            if let Some(num) = variant_to_u32(Some(&val)) {
                if num != 0 {
                    primary = num;
                    break;
                }
            }
        }
    }

    let mut parts = Vec::new();
    if let Ok(props) = event_obj.list_properties() {
        for prop in props {
            if prop.starts_with("__") {
                continue;
            }
            if let Ok(val) = event_obj.get_property(&prop) {
                if let Some(num) = variant_to_u32(Some(&val)) {
                    parts.push(format!("{prop}={num} ({num:#X})"));
                    if primary == 0 && num != 0 {
                        primary = num;
                    }
                } else {
                    parts.push(format!("{prop}={val:?}"));
                }
            }
        }
    }
    (primary, parts.join(", "))
}

#[cfg(windows)]
async fn run_utility_event_loop(
    tx: broadcast::Sender<UtilityKeyEvent>,
    stop_flag: Arc<AtomicBool>,
) {
    use futures_util::StreamExt;

    while !stop_flag.load(Ordering::Relaxed) {
        let con = match crate::methods::connect_lenovo_wmi() {
            Ok(c) => c,
            Err(e) => {
                warn!("LENOVO_UTILITY_EVENT connect failed, retrying in 5s: {e}");
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
        };

        let stream = match con.exec_notification_query_async(UTILITY_EVENT_QUERY) {
            Ok(s) => {
                info!("Subscribed to LENOVO_UTILITY_EVENT");
                s
            }
            Err(e) => {
                warn!("LENOVO_UTILITY_EVENT subscription failed ({e}); retrying in 10s");
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            }
        };
        let mut stream = std::pin::pin!(stream);

        loop {
            if stop_flag.load(Ordering::Relaxed) {
                return;
            }
            match tokio::time::timeout(Duration::from_secs(2), stream.next()).await {
                Ok(Some(Ok(event_obj))) => {
                    let (raw, detail) = extract_event_props(&event_obj);
                    let ev = UtilityKeyEvent {
                        press_type_raw: raw,
                        press_type_hex: format!("{raw:#06X}"),
                        matched_smart_key: is_smart_key_press(raw),
                        matched_fn_space: is_fn_space_press(raw, &[]),
                        detail,
                        source: "LENOVO_UTILITY_EVENT".to_string(),
                        timestamp: Utc::now(),
                    };
                    info!(
                        "Utility event {} (fn_space={}, smart_key={}, {})",
                        ev.press_type_hex, ev.matched_fn_space, ev.matched_smart_key, ev.detail
                    );
                    let _ = tx.send(ev);
                }
                Ok(Some(Err(e))) => {
                    warn!("LENOVO_UTILITY_EVENT stream error ({e}); re-subscribing");
                    break;
                }
                Ok(None) => {
                    warn!("LENOVO_UTILITY_EVENT stream ended; re-subscribing");
                    break;
                }
                Err(_) => {}
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

#[cfg(windows)]
fn discover_extra_lenovo_event_classes() -> Vec<String> {
    use std::collections::{HashMap, HashSet};
    use wmi::Variant;

    let Ok(con) = crate::methods::connect_lenovo_wmi() else {
        return Vec::new();
    };

    let mut found: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert("LENOVO_UTILITY_EVENT".to_string());
    seen.insert("LENOVO_GAMEZONE_SMART_FAN_MODE_EVENT".to_string());

    // 1. Known Lenovo lighting & key WMI event classes across Legion, LOQ, IdeaPad, Yoga, ThinkBook.
    let known = [
        "LENOVO_GAMEZONE_KEY_EVENT",
        "LENOVO_LIGHTING_EVENT",
        "LENOVO_GAMEZONE_LIGHTING_EVENT",
        "LENOVO_GAMEZONE_KEYBOARD_LIGHTING_EVENT",
        "LENOVO_RGB_KEYBOARD_EVENT",
        "LENOVO_SPECTRUM_EVENT",
        "LENOVO_KEYBOARD_BACKLIGHT_EVENT",
    ];
    for cls in known {
        if con.get_object(cls).is_ok() && seen.insert(cls.to_string()) {
            found.push(cls.to_string());
        }
    }

    // 2. Dynamically discover any additional `LENOVO_*EVENT*` lighting/key class in `ROOT\WMI`.
    if let Ok(rows) = con.raw_query::<HashMap<String, Variant>>(
        "SELECT * FROM meta_class WHERE __CLASS LIKE 'LENOVO%EVENT%'",
    ) {
        for row in rows {
            if let Some(Variant::String(name)) = row.get("__CLASS") {
                let up = name.to_ascii_uppercase();
                if seen.contains(&up) {
                    continue;
                }
                let relevant = up.contains("LIGHT")
                    || up.contains("RGB")
                    || up.contains("BACKLIGHT")
                    || up.contains("SPECTRUM")
                    || up.contains("KEY")
                    || up.contains("HOTKEY");
                if relevant && seen.insert(up) {
                    found.push(name.clone());
                }
            }
        }
    }
    found
}

#[cfg(windows)]
async fn run_named_event_loop(
    class_name: String,
    tx: broadcast::Sender<UtilityKeyEvent>,
    stop_flag: Arc<AtomicBool>,
) {
    use futures_util::StreamExt;

    let query = format!("SELECT * FROM {class_name}");
    let is_light_cls = is_lighting_event_class(&class_name);

    while !stop_flag.load(Ordering::Relaxed) {
        let Ok(con) = crate::methods::connect_lenovo_wmi() else {
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };
        let Ok(stream) = con.exec_notification_query_async(&query) else {
            return;
        };
        info!("Subscribed to {class_name} (lighting_class={is_light_cls})");
        let mut stream = std::pin::pin!(stream);
        loop {
            if stop_flag.load(Ordering::Relaxed) {
                return;
            }
            match tokio::time::timeout(Duration::from_secs(2), stream.next()).await {
                Ok(Some(Ok(event_obj))) => {
                    let (raw, detail) = extract_event_props(&event_obj);
                    let ev = UtilityKeyEvent {
                        press_type_raw: raw,
                        press_type_hex: format!("{raw:#06X}"),
                        matched_smart_key: !is_light_cls && is_smart_key_press(raw),
                        matched_fn_space: is_light_cls || is_fn_space_press(raw, &[]),
                        detail,
                        source: class_name.clone(),
                        timestamp: Utc::now(),
                    };
                    info!(
                        "WMI {} {} (fn_space={}, smart_key={}, {})",
                        ev.source,
                        ev.press_type_hex,
                        ev.matched_fn_space,
                        ev.matched_smart_key,
                        ev.detail
                    );
                    let _ = tx.send(ev);
                }
                Ok(Some(Err(_))) | Ok(None) => break,
                Err(_) => {}
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_fn_space_and_smart_key_codes() {
        assert!(is_fn_space_press(0x1000, &[]));
        assert!(is_fn_space_press(4096, &[]));
        assert!(is_fn_space_press(0x0010, &[]));
        assert!(is_fn_space_press(0x0011, &[]));
        assert!(is_fn_space_press(0x0024, &[]));
        assert!(is_fn_space_press(0xABCD, &[0xABCD]));

        // Fn + Space codes must NEVER match Fn + F9 Smart Key.
        assert!(!is_smart_key_press(0x1000));
        assert!(!is_smart_key_press(0x0010));
        assert!(!is_smart_key_press(0x0011));
        assert!(!is_smart_key_press(0x0024));
        assert!(is_smart_key_press(0x04));
        assert!(!is_smart_key_press(0x00));
    }
}
