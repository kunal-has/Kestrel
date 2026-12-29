//! Lightweight coordinate-only input reactivity (`WH_KEYBOARD_LL`) and idle tracking
//! (`GetLastInputInfo`). Strictly NEVER records, stores, or logs typed characters/text.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use parking_lot::Mutex;

#[derive(Debug, Clone, Copy)]
pub struct ReactiveImpulse {
    pub x: f32,
    pub y: f32,
    pub started_at: Instant,
}

struct InputShared {
    impulses: Vec<ReactiveImpulse>,
    key_times: VecDeque<Instant>,
    hook_started: AtomicBool,
    wake_cb: Option<Arc<dyn Fn() + Send + Sync>>,
}

pub struct InputReactiveTracker {
    shared: Arc<Mutex<InputShared>>,
}

impl InputReactiveTracker {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Mutex::new(InputShared {
                impulses: Vec::with_capacity(24),
                key_times: VecDeque::with_capacity(64),
                hook_started: AtomicBool::new(false),
                wake_cb: None,
            })),
        }
    }

    pub fn set_wake_callback(&self, cb: Arc<dyn Fn() + Send + Sync>) {
        self.shared.lock().wake_cb = Some(cb);
    }

    pub fn has_active_activity(&self, max_age_secs: f32) -> bool {
        let g = self.shared.lock();
        let now = Instant::now();
        g.impulses
            .iter()
            .any(|imp| now.duration_since(imp.started_at).as_secs_f32() < max_age_secs)
            || g.key_times
                .back()
                .is_some_and(|t| now.duration_since(*t).as_secs_f32() < 4.0)
    }

    pub fn ensure_hook_started(&self) {
        let should_spawn = !self.shared.lock().hook_started.swap(true, Ordering::SeqCst);
        if should_spawn {
            #[cfg(windows)]
            spawn_vk_coord_hook(Arc::clone(&self.shared));
        }
    }

    /// Returns `(active_impulses, smoothed_typing_heat_0_to_1)`.
    pub fn snapshot(&self, max_age_secs: f32) -> (Vec<ReactiveImpulse>, f32) {
        let mut g = self.shared.lock();
        let now = Instant::now();
        g.impulses
            .retain(|imp| now.duration_since(imp.started_at).as_secs_f32() < max_age_secs);
        while g
            .key_times
            .front()
            .is_some_and(|t| now.duration_since(*t).as_secs_f32() > 4.0)
        {
            g.key_times.pop_front();
        }
        // ~12 keys/sec (~144 WPM) maps to full typing heat 1.0.
        let heat = (g.key_times.len() as f32 / 36.0).clamp(0.0, 1.0);
        (g.impulses.clone(), heat)
    }

    #[cfg(windows)]
    pub fn system_idle_seconds() -> f32 {
        use windows::Win32::System::SystemInformation::GetTickCount;
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

        unsafe {
            let mut lii = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            if GetLastInputInfo(&mut lii).as_bool() {
                let now = GetTickCount();
                now.wrapping_sub(lii.dwTime) as f32 / 1000.0
            } else {
                0.0
            }
        }
    }

    #[cfg(not(windows))]
    pub fn system_idle_seconds() -> f32 {
        0.0
    }
}

impl Default for InputReactiveTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
fn vk_to_normalized_xy(vk: u32) -> (f32, f32) {
    match vk {
        0x1B | 0x31 | 0x51 | 0x41 | 0x5A | 0x09 | 0x14 | 0xA0 | 0xA2 => (0.10, 0.50),
        0x32..=0x35 | 0x57 | 0x45 | 0x52 | 0x53 | 0x44 | 0x46 | 0x58 | 0x43 => (0.28, 0.50),
        0x36..=0x39 | 0x54 | 0x59 | 0x55 | 0x47 | 0x48 | 0x4A | 0x56 | 0x42 | 0x4E => (0.48, 0.50),
        0x49 | 0x4F | 0x50 | 0x4B | 0x4C | 0x4D | 0x0D | 0x08 | 0xA1 => (0.68, 0.48),
        0x25..=0x28 | 0x60..=0x6F => (0.88, 0.58),
        0x20 => (0.40, 0.85),
        _ => (0.50, 0.50),
    }
}

#[cfg(windows)]
fn spawn_vk_coord_hook(shared: Arc<Mutex<InputShared>>) {
    use std::sync::OnceLock;
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
    };

    static HOOK_TARGET: OnceLock<Arc<Mutex<InputShared>>> = OnceLock::new();
    let _ = HOOK_TARGET.set(shared);

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
            let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let (x, y) = vk_to_normalized_xy(kb.vkCode);
            if let Some(target) = HOOK_TARGET.get() {
                let wake = if let Some(mut g) = target.try_lock() {
                    let now = Instant::now();
                    if g.impulses.len() < 24 {
                        g.impulses.push(ReactiveImpulse {
                            x,
                            y,
                            started_at: now,
                        });
                    }
                    while g.key_times.len() >= 64 {
                        g.key_times.pop_front();
                    }
                    g.key_times.push_back(now);
                    g.wake_cb.clone()
                } else {
                    None
                };
                if let Some(cb) = wake {
                    cb();
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    let _ = std::thread::Builder::new()
        .name("kestrel-vk-reactive".to_string())
        .spawn(move || unsafe {
            let Ok(_hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) else {
                return;
            };
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}
