//! 4-Layer Linear Float RGB Compositor:
//! - Layer 0: Active Slot Effect (all 12 effects on the `24 × 6` linear RGB canvas)
//! - Layer 1: Optional Stackable Keypress Glow Overlay (`screen` blend)
//! - Layer 2: Smooth Profile Cross-Fader (`350ms` Ease-Out Cubic)
//! - Layer 3: System Event Overlays (AC Plug/Unplug Wave, `Fn + Q` Pulse, Volume/Brightness Bar, Idle Dim)

use std::time::Instant;

use hw_core::{
    AudioDeviceInfo, EffectKind, EngineSettings, LightingEffect, LightingProfile, LightingState,
    NativeMode, RgbColor, SystemEventOverlayKind, WaveDirection,
};

use crate::audio_dsp::{AudioFrame, AudioVisualizerEngine};
use crate::canvas::{
    ease_in_out_cubic, ease_out_cubic, LightingCanvas, LinearRgb, CANVAS_H, CANVAS_W,
};
use crate::effects::{apply_keypress_overlay, render_base_effect, EffectFrameInputs, EffectState};
use crate::input_reactive::InputReactiveTracker;
use crate::key_matrix::{sample_spectrum_led_colors, sample_wireframe_key_colors};
use crate::screen_sync::{ScreenSyncConfig, ScreenSyncEngine};

pub struct CompositorStepOutput {
    pub zones: [RgbColor; 4],
    pub strip_24_preview: Vec<RgbColor>,
    pub strip_24_led: Vec<RgbColor>,
    pub key_colors_preview: Vec<RgbColor>,
    pub spectrum_leds: Vec<RgbColor>,
    pub active_overlay: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TelemetryInputs {
    pub cpu_temp_c: f32,
    pub gpu_temp_c: f32,
    pub battery_pct: u8,
    pub ac_connected: bool,
}

impl Default for TelemetryInputs {
    fn default() -> Self {
        Self {
            cpu_temp_c: 48.0,
            gpu_temp_c: 42.0,
            battery_pct: 80,
            ac_connected: true,
        }
    }
}

struct ActiveOverlay {
    kind: SystemEventOverlayKind,
    color: LinearRgb,
    level_01: f32,
    started_at: Instant,
    duration_secs: f32,
    label: String,
}

pub struct LightingCompositor {
    active_profile: LightingProfile,
    settings: EngineSettings,
    started_at: Instant,
    prev_snapshot: LightingCanvas,
    current_canvas: LightingCanvas,
    crossfade_started_at: Option<Instant>,
    prev_brightness: f32,
    current_brightness: f32,
    idle_dim_factor: f32,
    is_idle_dimmed: bool,
    overlays: Vec<ActiveOverlay>,
    effect_state: EffectState,
    pub audio: AudioVisualizerEngine,
    pub screen: ScreenSyncEngine,
    pub input: InputReactiveTracker,
    last_audio: AudioFrame,
}

impl LightingCompositor {
    pub fn new(initial_profile: LightingProfile, settings: EngineSettings) -> Self {
        let br = if initial_profile.id == "off" {
            0.0
        } else {
            (initial_profile.brightness.min(100) as f32) / 100.0
        };
        let comp = Self {
            active_profile: initial_profile.clone(),
            settings: settings.clone(),
            started_at: Instant::now(),
            prev_snapshot: LightingCanvas::default(),
            current_canvas: LightingCanvas::default(),
            crossfade_started_at: None,
            prev_brightness: br,
            current_brightness: br,
            idle_dim_factor: 1.0,
            is_idle_dimmed: false,
            overlays: Vec::new(),
            effect_state: EffectState::new(),
            audio: AudioVisualizerEngine::new(),
            screen: ScreenSyncEngine::new(),
            input: InputReactiveTracker::new(),
            last_audio: AudioFrame::default(),
        };
        comp.audio.set_device(settings.audio_device_id);
        comp.sync_engines_for_profile(&initial_profile);
        comp
    }

    fn sync_engines_for_profile(&self, profile: &LightingProfile) {
        let is_music = profile.id != "off" && profile.effect == EffectKind::Music;
        if is_music {
            self.audio.ensure_started();
        }
        self.audio.set_active(is_music);

        let is_screen = profile.id != "off" && profile.effect == EffectKind::ScreenSync;
        if is_screen {
            self.screen.ensure_started();
        }
        self.screen.set_active(is_screen);
        if profile.id != "off"
            && (profile.effect == EffectKind::Reactive || profile.params.overlay_enabled)
        {
            self.input.ensure_hook_started();
        }
    }

    pub fn active_profile(&self) -> &LightingProfile {
        &self.active_profile
    }

    pub fn set_settings(&mut self, settings: EngineSettings) {
        self.audio.set_device(settings.audio_device_id.clone());
        self.settings = settings;
    }

    pub fn set_profile(&mut self, next: LightingProfile) {
        // Cross-fade only on slot or effect switches — NEVER when scrubbing Brightness/Color/Speed sliders!
        let crossfade_worthy =
            self.active_profile.id != next.id || self.active_profile.effect != next.effect;

        self.sync_engines_for_profile(&next);

        if crossfade_worthy && self.settings.events.crossfade_enabled {
            self.prev_snapshot = self.current_canvas.clone();
            self.prev_brightness = self.current_brightness;
            self.crossfade_started_at = Some(Instant::now());
        } else if !self.settings.events.crossfade_enabled {
            self.crossfade_started_at = None;
        }

        self.active_profile = next;
    }

    pub fn trigger_overlay(
        &mut self,
        kind: SystemEventOverlayKind,
        accent: Option<RgbColor>,
        level_01: f32,
        ignore_toggle: bool,
    ) {
        let ev_cfg = &self.settings.events;
        if !ignore_toggle {
            match kind {
                SystemEventOverlayKind::AcPlugIn if !ev_cfg.ac_plug_in => return,
                SystemEventOverlayKind::AcUnplug if !ev_cfg.ac_unplug => return,
                SystemEventOverlayKind::FnQMode if !ev_cfg.fn_q_pulse => return,
                SystemEventOverlayKind::LevelPreview if !ev_cfg.level_preview => return,
                _ => {}
            }
        }

        if kind == SystemEventOverlayKind::LevelPreview {
            self.overlays
                .retain(|ov| ov.kind != SystemEventOverlayKind::LevelPreview);
        }

        let (duration_secs, default_color, label) = match kind {
            SystemEventOverlayKind::AcPlugIn => (
                0.95,
                RgbColor::new(0xD1, 0xFA, 0xE5),
                "AC Plug-In Wave".to_string(),
            ),
            SystemEventOverlayKind::AcUnplug => (
                0.85,
                RgbColor::new(0x3B, 0x82, 0xF6),
                "AC Unplug Wave".to_string(),
            ),
            SystemEventOverlayKind::FnQMode => (
                0.75,
                RgbColor::new(0xE4, 0xE4, 0xE7),
                "Fn+Q Mode Pulse".to_string(),
            ),
            SystemEventOverlayKind::LevelPreview => (
                0.90,
                RgbColor::new(0xF4, 0xF4, 0xF5),
                "Level Preview".to_string(),
            ),
        };

        self.overlays.push(ActiveOverlay {
            kind,
            color: LinearRgb::from_srgb(accent.unwrap_or(default_color)),
            level_01: level_01.clamp(0.0, 1.0),
            started_at: Instant::now(),
            duration_secs,
            label,
        });
    }

    pub fn is_crossfading(&self) -> bool {
        self.crossfade_started_at.is_some()
    }

    pub fn has_active_overlays(&self) -> bool {
        !self.overlays.is_empty()
    }

    pub fn is_idle_dimmed(&self) -> bool {
        self.is_idle_dimmed
    }

    pub fn last_audio(&self) -> AudioFrame {
        self.last_audio
    }

    pub fn audio_device_name(&self) -> String {
        self.audio.bound_device_name()
    }

    pub fn audio_devices(&self) -> Vec<AudioDeviceInfo> {
        self.audio.devices()
    }

    pub fn latest_screen_sample(&self) -> Option<[RgbColor; 4]> {
        if self.active_profile.effect == EffectKind::ScreenSync {
            self.screen.latest_sample_srgb()
        } else {
            None
        }
    }

    pub fn is_settled_blackout(&self) -> bool {
        let is_off = self.active_profile.id == "off" || self.active_profile.brightness == 0;
        is_off
            && self.crossfade_started_at.is_none()
            && self.overlays.is_empty()
            && self.current_brightness <= 0.001
    }

    pub fn is_native_settled(&self) -> bool {
        self.active_profile.effect == EffectKind::HardwareNative
            && self.active_profile.id != "off"
            && self.active_profile.brightness > 0
            && self.crossfade_started_at.is_none()
            && self.overlays.is_empty()
            && self.idle_dim_factor >= 0.999
    }

    /// True when the system has crossed the configured idle-dim timeout (or woken back up)
    /// and the lighting actor needs to wake from idle sleep to animate the fade.
    pub fn needs_idle_dim_transition(&self) -> bool {
        if !self.settings.events.idle_dim_enabled {
            return self.is_idle_dimmed || self.idle_dim_factor < 0.999;
        }
        let timeout_secs = (self.settings.events.idle_timeout_min.max(1) as f32) * 60.0;
        let want_dim = InputReactiveTracker::system_idle_seconds() >= timeout_secs;
        want_dim != self.is_idle_dimmed
    }

    /// True when the active effect produces a steady image with no ongoing motion,
    /// allowing the lighting actor to sleep until the next keypress, telemetry tick, or edit.
    pub fn is_visually_settled(&self, telemetry: &TelemetryInputs) -> bool {
        if self.crossfade_started_at.is_some() || !self.overlays.is_empty() {
            return false;
        }
        if self.settings.events.idle_dim_enabled
            && self.idle_dim_factor > 0.001
            && self.idle_dim_factor < 0.999
        {
            return false;
        }
        if self.needs_idle_dim_transition() {
            return false;
        }
        let max_age = ((self.active_profile.params.reactive_fade_ms.max(150) as f32) / 1000.0).max(0.45);
        match self.active_profile.effect {
            EffectKind::Static => {
                !self.active_profile.params.overlay_enabled || !self.input.has_active_activity(max_age)
            }
            EffectKind::Thermal => {
                let hot = telemetry.cpu_temp_c.max(telemetry.gpu_temp_c) >= 88.0;
                !hot && (!self.active_profile.params.overlay_enabled || !self.input.has_active_activity(max_age))
            }
            EffectKind::Reactive => !self.input.has_active_activity(max_age),
            _ => false,
        }
    }

    pub fn native_state(&self) -> LightingState {
        let params = &self.active_profile.params;
        let effect = match params.native_mode {
            NativeMode::Static => LightingEffect::Static,
            NativeMode::Breath => LightingEffect::Breath,
            NativeMode::Smooth => LightingEffect::Smooth,
            NativeMode::Wave => match params.wave_direction {
                WaveDirection::Left => LightingEffect::WaveLeft,
                _ => LightingEffect::WaveRight,
            },
        };
        let speed = ((((params.speed.clamp(0.2, 2.5) - 0.2) / 2.3) * 3.0).round() as u8 + 1)
            .clamp(1, 4);
        LightingState {
            effect,
            brightness: self.active_profile.brightness,
            speed,
            zones: self.active_profile.zones,
            ..Default::default()
        }
    }

    pub fn step(
        &mut self,
        raw_dt: f32,
        telemetry: &TelemetryInputs,
        need_spectrum: bool,
    ) -> CompositorStepOutput {
        let dt = raw_dt.clamp(0.001, 0.05);
        let elapsed = self.started_at.elapsed().as_secs_f32();
        let params = &self.active_profile.params;

        let audio = if self.active_profile.id != "off"
            && self.active_profile.effect == EffectKind::Music
        {
            let af = self.audio.step(
                dt,
                12,
                params.music_smoothness_ms,
                params.music_sensitivity,
            );
            self.last_audio = af;
            af
        } else {
            self.last_audio = AudioFrame::default();
            AudioFrame::default()
        };

        let screen_cols = if self.active_profile.id != "off"
            && self.active_profile.effect == EffectKind::ScreenSync
        {
            self.screen.step(
                dt,
                ScreenSyncConfig {
                    vibrance: params.screen_vibrance,
                    smoothness_ms: params.screen_smoothness_ms,
                    ignore_black_bars: params.screen_ignore_black_bars,
                    area: params.screen_capture_area,
                    black_threshold: params.screen_black_threshold,
                    gamma: params.screen_gamma,
                    red_gain: params.screen_red_gain,
                    green_gain: params.screen_green_gain,
                    blue_gain: params.screen_blue_gain,
                    temperature: params.screen_temperature,
                },
            )
        } else {
            [LinearRgb::BLACK; 4]
        };

        let needs_input = self.active_profile.id != "off"
            && (self.active_profile.effect == EffectKind::Reactive || params.overlay_enabled);
        let (impulses, typing_heat) = if needs_input {
            let max_age = ((params.reactive_fade_ms.max(150) as f32) / 1000.0).max(0.45);
            self.input.snapshot(max_age)
        } else {
            (Vec::new(), 0.0)
        };

        let fx_inputs = EffectFrameInputs {
            profile: &self.active_profile,
            elapsed_secs: elapsed,
            dt,
            audio,
            screen_cols,
            reactive_impulses: &impulses,
            typing_heat,
            telemetry,
        };

        let mut base = LightingCanvas::default();
        render_base_effect(&mut base, &fx_inputs, &mut self.effect_state);

        if self.active_profile.id != "off"
            && self.active_profile.brightness > 0
            && params.overlay_enabled
            && !matches!(
                self.active_profile.effect,
                EffectKind::Reactive | EffectKind::HardwareNative
            )
            && !impulses.is_empty()
        {
            let ov_col = if params.overlay_white_flash {
                LinearRgb::new(1.0, 1.0, 1.0)
            } else {
                LinearRgb::from_srgb(params.overlay_color)
            };
            apply_keypress_overlay(&mut base, &impulses, ov_col);
        }

        let target_brightness = if self.active_profile.id == "off" {
            0.0
        } else {
            (self.active_profile.brightness.min(100) as f32) / 100.0
        };

        if let Some(started) = self.crossfade_started_at {
            let dur = (self.settings.events.crossfade_ms.max(80) as f32) / 1000.0;
            let raw_t = started.elapsed().as_secs_f32() / dur;
            if raw_t >= 1.0 {
                self.crossfade_started_at = None;
                self.current_brightness = target_brightness;
                self.current_canvas = base;
            } else {
                let k = ease_out_cubic(raw_t);
                let mut blended = self.prev_snapshot.clone();
                blended.lerp_from(&base, k);
                self.current_brightness =
                    self.prev_brightness + (target_brightness - self.prev_brightness) * k;
                self.current_canvas = blended;
            }
        } else {
            self.current_brightness = target_brightness;
            self.current_canvas = base;
        }

        let mut composed = self.current_canvas.clone();

        if self.settings.events.idle_dim_enabled && self.active_profile.id != "off" {
            let idle_secs = InputReactiveTracker::system_idle_seconds();
            let timeout_secs = (self.settings.events.idle_timeout_min.clamp(1, 15) as f32) * 60.0;
            if idle_secs >= timeout_secs {
                self.is_idle_dimmed = true;
                self.idle_dim_factor = (self.idle_dim_factor - dt / 1.8).max(0.0);
            } else {
                self.is_idle_dimmed = false;
                self.idle_dim_factor = (self.idle_dim_factor + dt / 0.35).min(1.0);
            }
        } else {
            self.is_idle_dimmed = false;
            self.idle_dim_factor = 1.0;
        }

        self.overlays
            .retain(|ov| ov.started_at.elapsed().as_secs_f32() < ov.duration_secs);
        let mut active_label = None;

        for ov in &self.overlays {
            let progress =
                (ov.started_at.elapsed().as_secs_f32() / ov.duration_secs).clamp(0.0, 1.0);
            active_label = Some(ov.label.clone());
            let env = (progress * std::f32::consts::PI).sin().max(0.0);

            for x in 0..CANVAS_W {
                let nx = x as f32 / (CANVAS_W - 1) as f32;
                let spatial = match ov.kind {
                    SystemEventOverlayKind::AcPlugIn => {
                        let center = ease_in_out_cubic(progress) * 1.3 - 0.15;
                        (-((nx - center).powi(2)) / 0.045).exp() * env
                    }
                    SystemEventOverlayKind::AcUnplug => {
                        let center = 1.15 - ease_in_out_cubic(progress) * 1.3;
                        (-((nx - center).powi(2)) / 0.045).exp() * env
                    }
                    SystemEventOverlayKind::FnQMode => {
                        let radius = ease_out_cubic(progress) * 0.65;
                        let dist = (nx - 0.5).abs();
                        (-((dist - radius).powi(2)) / 0.03).exp() * env
                    }
                    SystemEventOverlayKind::LevelPreview => {
                        let bar = ((ov.level_01 - nx) * 12.0).clamp(0.0, 1.0);
                        bar * (1.0 - (progress - 0.65).max(0.0) / 0.35).clamp(0.0, 1.0)
                    }
                };
                if spatial > 0.01 {
                    for y in 0..CANVAS_H {
                        let base_px = composed.get(x, y);
                        composed.set(x, y, base_px.screen(ov.color, spatial));
                    }
                }
            }
        }

        let final_brightness = if self.overlays.is_empty() {
            self.current_brightness * self.idle_dim_factor
        } else {
            (self.current_brightness * self.idle_dim_factor).max(0.65)
        };

        // Optional Vivid / Overdrive Limit Push: boosts saturation and lowers gamma curve slightly
        // so 4-Zone / Per-Key / LampArray LEDs hit maximum perceived punch without clipping hues.
        if self.settings.overdrive_boost {
            for y in 0..CANVAS_H {
                for x in 0..CANVAS_W {
                    let px = composed.get(x, y).boost_saturation(1.28);
                    composed.set(x, y, px);
                }
            }
        }
        let gamma = if self.settings.overdrive_boost {
            (self.settings.perceptual_gamma - 0.35).max(1.15)
        } else {
            self.settings.perceptual_gamma
        };
        let cal = self.settings.calibration;
        // Tighter Gaussian sigma for ScreenSync keeps black zones from bleeding neighbor light.
        let sigma = if self.active_profile.effect == EffectKind::ScreenSync {
            1.15
        } else {
            1.8
        };
        let zones = composed.downsample_four_zones_gaussian(final_brightness, gamma, cal, sigma);
        let strip_24_preview = composed.column_strip_24(final_brightness);
        let strip_24_led = composed.column_strip_24_led(final_brightness, gamma, cal);

        let exact_per_key = if self.active_profile.effect == EffectKind::Static
            && self.crossfade_started_at.is_none()
            && self.overlays.is_empty()
            && !self.active_profile.params.overlay_enabled
            && !self.active_profile.per_key_colors.is_empty()
        {
            Some(&self.active_profile.per_key_colors)
        } else {
            None
        };
        let key_colors_preview =
            sample_wireframe_key_colors(&composed, final_brightness, exact_per_key);
        let spectrum_leds = if need_spectrum {
            sample_spectrum_led_colors(&composed, final_brightness, gamma, cal, exact_per_key)
        } else {
            Vec::new()
        };

        CompositorStepOutput {
            zones,
            strip_24_preview,
            strip_24_led,
            key_colors_preview,
            spectrum_leds,
            active_overlay: active_label,
        }
    }
}
