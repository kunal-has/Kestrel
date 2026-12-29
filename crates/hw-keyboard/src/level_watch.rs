//! Lightweight Windows master audio volume watcher driving the brief 900ms
//! `Volume / Brightness Bar` keyboard event overlay when enabled.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(windows)]
pub fn spawn_volume_watcher(
    enabled: Arc<AtomicBool>,
    on_change: impl Fn(f32) + Send + 'static,
) {
    use std::time::{Duration, Instant};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    let _ = std::thread::Builder::new()
        .name("kestrel-volume-watch".to_string())
        .spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

            let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return;
            };

            let mut endpoint: Option<IAudioEndpointVolume> = None;
            let mut last_rebind = Instant::now() - Duration::from_secs(5);
            let mut last_level: Option<f32> = None;

            loop {
                if !enabled.load(Ordering::Relaxed) {
                    last_level = None;
                    endpoint = None;
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }

                if endpoint.is_none() || last_rebind.elapsed() >= Duration::from_secs(2) {
                    endpoint = enumerator
                        .GetDefaultAudioEndpoint(eRender, eMultimedia)
                        .ok()
                        .and_then(|dev| dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok());
                    last_rebind = Instant::now();
                }

                if let Some(ref ep) = endpoint {
                    let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                    let scalar = if muted {
                        Ok(0.0f32)
                    } else {
                        ep.GetMasterVolumeLevelScalar()
                    };
                    match scalar {
                        Ok(v) => {
                            let clamped = v.clamp(0.0, 1.0);
                            if let Some(prev) = last_level {
                                if (clamped - prev).abs() > 0.004 {
                                    on_change(clamped);
                                    last_level = Some(clamped);
                                }
                            } else {
                                last_level = Some(clamped);
                            }
                        }
                        Err(_) => {
                            endpoint = None;
                        }
                    }
                }

                std::thread::sleep(Duration::from_millis(150));
            }
        });
}

#[cfg(not(windows))]
pub fn spawn_volume_watcher(
    _enabled: Arc<AtomicBool>,
    _on_change: impl Fn(f32) + Send + 'static,
) {
}
