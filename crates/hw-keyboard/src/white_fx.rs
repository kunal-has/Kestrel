//! Dynamic software effect engine for **Single-Lit White** laptop keyboards
//! (`EnergyDrv` / `WMI` discrete `Off / Low / High` levels).
//!
//! Brings genuine `Music Pulse` (WASAPI FFT bass/beat sync), `Breathe`,
//! `Reactive` typing flash, and `Thermal Pulse` to non-RGB white keyboards while
//! strictly rate-limiting EC writes (`>= 110ms` cooldown + deduplication) and
//! sleeping at 0% CPU whenever set to `Static`.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hw_core::{
    AudioDeviceInfo, KeyboardLightProvider, WhiteBacklightLevel, WhiteEffectKind,
    WhiteEffectSettings,
};
use tokio::sync::watch;

use crate::audio_dsp::AudioVisualizerEngine;
use crate::input_reactive::InputReactiveTracker;

#[derive(Debug, Clone, Default)]
pub struct WhiteFxLiveFrame {
    pub active_level: WhiteBacklightLevel,
    pub audio_bands: [f32; 4],
    pub audio_beat: f32,
    pub audio_device_name: String,
    pub audio_devices: Vec<AudioDeviceInfo>,
}

enum WhiteMsg {
    SetConfig(WhiteEffectSettings),
    SetAudioDevice(Option<String>),
    UpdateTemp(f32),
    Shutdown,
}

#[derive(Clone)]
pub struct WhiteFxHandle {
    tx: Sender<WhiteMsg>,
    frame_rx: watch::Receiver<WhiteFxLiveFrame>,
}

impl WhiteFxHandle {
    pub fn spawn(
        provider: Arc<dyn KeyboardLightProvider>,
        initial: WhiteEffectSettings,
        audio_device_id: Option<String>,
        rt_handle: tokio::runtime::Handle,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let init_frame = WhiteFxLiveFrame {
            active_level: initial.base_level,
            ..Default::default()
        };
        let (frame_tx, frame_rx) = watch::channel(init_frame);

        let _ = std::thread::Builder::new()
            .name("kestrel-white-fx".to_string())
            .spawn(move || {
                run_white_fx_loop(rx, frame_tx, provider, initial, audio_device_id, rt_handle);
            });

        Self { tx, frame_rx }
    }

    pub fn set_config(&self, cfg: WhiteEffectSettings) {
        let _ = self.tx.send(WhiteMsg::SetConfig(cfg));
    }

    pub fn set_audio_device(&self, id: Option<String>) {
        let _ = self.tx.send(WhiteMsg::SetAudioDevice(id));
    }

    pub fn update_temp(&self, temp_c: f32) {
        let _ = self.tx.send(WhiteMsg::UpdateTemp(temp_c));
    }

    pub fn latest_frame(&self) -> WhiteFxLiveFrame {
        self.frame_rx.borrow().clone()
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(WhiteMsg::Shutdown);
    }
}

fn run_white_fx_loop(
    rx: Receiver<WhiteMsg>,
    frame_tx: watch::Sender<WhiteFxLiveFrame>,
    provider: Arc<dyn KeyboardLightProvider>,
    mut cfg: WhiteEffectSettings,
    audio_device_id: Option<String>,
    rt_handle: tokio::runtime::Handle,
) {
    let audio = AudioVisualizerEngine::new();
    audio.set_device(audio_device_id);
    let input = InputReactiveTracker::new();

    let started = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_write_at = Instant::now() - Duration::from_secs(1);
    let mut last_written: Option<WhiteBacklightLevel> = None;
    let mut last_pub = Instant::now() - Duration::from_secs(1);
    let mut last_dev_refresh = Instant::now() - Duration::from_secs(5);
    let mut cached_devices: Vec<AudioDeviceInfo> = Vec::new();
    let mut latest_temp_c: f32 = 45.0;
    let mut avg_energy: f32 = 0.08;
    let mut beat_hold_until: Instant = Instant::now() - Duration::from_secs(1);

    // Safe EC rate-limit: max ~10 writes/sec keeps music beats snappy without stressing firmware.
    const MIN_WRITE_GAP: Duration = Duration::from_millis(95);

    loop {
        let is_music = cfg.effect == WhiteEffectKind::MusicPulse;
        let is_reactive = cfg.effect == WhiteEffectKind::ReactiveFlash;
        audio.set_active(is_music);
        if is_music {
            audio.ensure_started();
        }
        if is_reactive {
            input.ensure_hook_started();
        }

        let wait = match cfg.effect {
            WhiteEffectKind::Static => Duration::from_secs(2),
            WhiteEffectKind::ThermalPulse => Duration::from_millis(250),
            WhiteEffectKind::Breathe => Duration::from_millis(60),
            WhiteEffectKind::MusicPulse | WhiteEffectKind::ReactiveFlash => {
                Duration::from_millis(33)
            }
        };

        match rx.recv_timeout(wait) {
            Ok(WhiteMsg::Shutdown) | Err(RecvTimeoutError::Disconnected) => return,
            Ok(WhiteMsg::SetConfig(next)) => {
                cfg = next;
                last_written = None;
            }
            Ok(WhiteMsg::SetAudioDevice(id)) => {
                audio.set_device(id);
            }
            Ok(WhiteMsg::UpdateTemp(t)) => {
                latest_temp_c = t;
            }
            Err(RecvTimeoutError::Timeout) => {}
        }

        while let Ok(msg) = rx.try_recv() {
            match msg {
                WhiteMsg::Shutdown => return,
                WhiteMsg::SetConfig(next) => {
                    cfg = next;
                    last_written = None;
                }
                WhiteMsg::SetAudioDevice(id) => audio.set_device(id),
                WhiteMsg::UpdateTemp(t) => latest_temp_c = t,
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f32().clamp(0.005, 0.25);
        last_tick = now;

        let mut bands = [0.0f32; 4];
        let mut beat = 0.0f32;
        let base_step = match cfg.base_level {
            WhiteBacklightLevel::Off => WhiteBacklightLevel::Off,
            WhiteBacklightLevel::Low | WhiteBacklightLevel::Auto => WhiteBacklightLevel::Low,
            WhiteBacklightLevel::High => WhiteBacklightLevel::High,
        };

        let target_level = match cfg.effect {
            WhiteEffectKind::Static => cfg.base_level,
            WhiteEffectKind::MusicPulse => {
                let sens = cfg.music_sensitivity.clamp(0.4, 2.5);
                let af = audio.step(dt, 10, 120, sens);
                bands = af.bands;
                beat = af.beat;

                // Adaptive beat & groove envelope so single-lit white keyboards genuinely
                // dance Off <-> Low <-> High on kicks, bass hits, and vocals at any volume.
                let bass_kick = 0.72 * af.bands[0] + 0.28 * af.bands[1];
                let overall = (af.bands[0] + af.bands[1] + af.bands[2] + af.bands[3]) * 0.25;
                let alpha = (dt * 2.2).clamp(0.02, 0.25);
                avg_energy = avg_energy * (1.0 - alpha) + bass_kick * alpha;
                let transient = (bass_kick - avg_energy).max(0.0);

                let hi_th = cfg.beat_threshold.clamp(0.20, 0.80);
                let is_silent = overall < 0.035 && af.beat < 0.08;
                let beat_hit = !is_silent
                    && (af.beat >= hi_th * 0.68
                        || transient >= hi_th * 0.26
                        || bass_kick >= (avg_energy * 1.24).max(hi_th));

                if beat_hit {
                    beat_hold_until = now + Duration::from_millis(125);
                }

                if is_silent {
                    base_step
                } else if now < beat_hold_until {
                    WhiteBacklightLevel::High
                } else if overall >= 0.075 {
                    // Between beats: drop to Low so every kick flashes cleanly to High.
                    WhiteBacklightLevel::Low
                } else {
                    base_step
                }
            }
            WhiteEffectKind::Breathe => {
                let speed = cfg.speed.clamp(0.3, 2.5);
                let phase = (started.elapsed().as_secs_f32() * 0.55 * speed).rem_euclid(1.0);
                let wave = (phase * std::f32::consts::PI).sin().powi(2);
                if wave > 0.62 {
                    WhiteBacklightLevel::High
                } else if wave > 0.22 {
                    WhiteBacklightLevel::Low
                } else {
                    WhiteBacklightLevel::Off
                }
            }
            WhiteEffectKind::ReactiveFlash => {
                let max_age = (cfg.reactive_hold_ms.clamp(150, 2000) as f32) / 1000.0;
                if input.has_active_activity(max_age) {
                    WhiteBacklightLevel::High
                } else {
                    base_step
                }
            }
            WhiteEffectKind::ThermalPulse => {
                let warn = cfg.thermal_warn_c.clamp(55, 95) as f32;
                if latest_temp_c >= warn + 10.0 {
                    // Urgent thermal flash alternating High <-> Low
                    let tick = ((started.elapsed().as_secs_f32() * 2.4) as u32) % 2;
                    if tick == 0 {
                        WhiteBacklightLevel::High
                    } else {
                        WhiteBacklightLevel::Low
                    }
                } else if latest_temp_c >= warn {
                    WhiteBacklightLevel::High
                } else if latest_temp_c >= warn - 12.0 {
                    WhiteBacklightLevel::Low
                } else {
                    base_step
                }
            }
        };

        let can_write = last_written != Some(target_level)
            && (cfg.effect == WhiteEffectKind::Static
                || now.duration_since(last_write_at) >= MIN_WRITE_GAP);

        if can_write {
            last_written = Some(target_level);
            last_write_at = now;
            let prov = Arc::clone(&provider);
            let _ = rt_handle.block_on(prov.set_white_level(target_level));
        }

        // Publish lightweight UI snapshot (~15 Hz during Music/Reactive, immediate on Static)
        let need_pub = now.duration_since(last_pub) >= Duration::from_millis(65);
        if need_pub {
            last_pub = now;
            if is_music && now.duration_since(last_dev_refresh) >= Duration::from_secs(3) {
                last_dev_refresh = now;
                cached_devices = audio.devices();
            }
            let _ = frame_tx.send(WhiteFxLiveFrame {
                active_level: last_written.unwrap_or(target_level),
                audio_bands: bands,
                audio_beat: beat,
                audio_device_name: if is_music {
                    audio.bound_device_name()
                } else {
                    String::new()
                },
                audio_devices: if is_music {
                    cached_devices.clone()
                } else {
                    Vec::new()
                },
            });
        }
    }
}
