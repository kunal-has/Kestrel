//! Complete 12-effect high-contrast lighting renderer on the `24 × 6` linear RGB canvas
//! plus stackable keypress glow overlay.

use std::f32::consts::PI;

use hw_core::{
    EffectKind, LightingProfile, MusicMode, ReactiveStyle, RgbColor, ThermalSource, WaveDirection,
};

use crate::audio_dsp::AudioFrame;
use crate::canvas::{
    lerp_vivid_srgb, sample_palette_vivid, sample_palette_vivid_clamped, smooth_noise_2d,
    LightingCanvas, LinearRgb, CANVAS_H, CANVAS_W,
};
use crate::compositor::TelemetryInputs;
use crate::input_reactive::ReactiveImpulse;

struct Star {
    x: f32,
    born: f32,
    life: f32,
    u: f32,
}

pub struct EffectState {
    beat_color_idx: usize,
    last_beat_count: u32,
    audio_wave_phase: f32,
    shock_outer: f32,
    heat: f32,
    thermal_c: Option<f32>,
    rng: u32,
    stars: Vec<Star>,
}

impl EffectState {
    pub fn new() -> Self {
        Self {
            beat_color_idx: 0,
            last_beat_count: 0,
            audio_wave_phase: 0.0,
            shock_outer: 0.0,
            heat: 0.0,
            thermal_c: None,
            rng: 0x9E37_79B9,
            stars: Vec::with_capacity(16),
        }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    #[inline]
    fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f32) / (u32::MAX as f32)
    }
}

impl Default for EffectState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct EffectFrameInputs<'a> {
    pub profile: &'a LightingProfile,
    pub elapsed_secs: f32,
    pub dt: f32,
    pub audio: AudioFrame,
    pub screen_cols: [LinearRgb; 4],
    pub reactive_impulses: &'a [ReactiveImpulse],
    pub typing_heat: f32,
    pub telemetry: &'a TelemetryInputs,
}

#[inline]
fn fill_col(canvas: &mut LightingCanvas, x: usize, c: LinearRgb) {
    for y in 0..CANVAS_H {
        canvas.set(x, y, c);
    }
}

#[inline]
fn tri(x: f32) -> f32 {
    1.0 - (2.0 * x.rem_euclid(1.0) - 1.0).abs()
}

pub fn render_base_effect(
    canvas: &mut LightingCanvas,
    input: &EffectFrameInputs<'_>,
    st: &mut EffectState,
) {
    let p = input.profile;
    if p.id == "off" || p.brightness == 0 {
        canvas.clear(LinearRgb::BLACK);
        return;
    }

    let speed = p.params.speed.clamp(0.2, 2.5);
    let t = input.elapsed_secs * speed;
    let stops = p.params.theme.stops(p.params.color_1, p.params.color_2);

    match p.effect {
        EffectKind::Static | EffectKind::HardwareNative => {
            for x in 0..CANVAS_W {
                let z = (x * 4 / CANVAS_W).min(3);
                fill_col(canvas, x, LinearRgb::from_srgb(p.zones[z]));
            }
            crate::key_matrix::paint_per_key_overrides(canvas, &p.per_key_colors);
        }
        EffectKind::Breathe => {
            let ph = input.elapsed_secs * 0.28 * speed;
            let local = ph.rem_euclid(1.0);
            let b = (PI * local).sin().powi(2);
            let floor = p.params.breathe_floor.clamp(0.0, 0.5);
            let level = floor + (1.0 - floor) * b;
            let color = if p.params.single_color {
                LinearRgb::from_srgb(p.params.color_1)
            } else {
                LinearRgb::from_srgb(stops[(ph.floor() as usize) % stops.len()])
            };
            canvas.clear(color.scale(level));
        }
        EffectKind::Wave => {
            let spread = p.params.wave_spread.clamp(0.5, 2.0);
            for x in 0..CANVAS_W {
                let nx = x as f32 / (CANVAS_W - 1) as f32;
                let deg = match p.params.wave_direction {
                    WaveDirection::Right => nx * 3.0 * 85.0 * spread - t * 120.0,
                    WaveDirection::Left => nx * 3.0 * 85.0 * spread + t * 120.0,
                    WaveDirection::CenterOut => {
                        (nx - 0.5).abs() * 2.0 * 1.5 * 85.0 * spread - t * 120.0
                    }
                    WaveDirection::Bounce => nx * 255.0 * spread + tri(t * 0.25) * 360.0,
                };
                let c = sample_palette_vivid(&stops, deg / 360.0);
                fill_col(canvas, x, c);
            }
        }
        EffectKind::ScreenSync => {
            let floor = p.params.screen_floor.clamp(0.0, 0.30);
            for x in 0..CANVAS_W {
                let xf = x as f32 / (CANVAS_W - 1) as f32;
                let pos = xf * 3.0;
                let i0 = pos.floor() as usize;
                let i1 = (i0 + 1).min(3);
                let mut c = input.screen_cols[i0].lerp(input.screen_cols[i1], pos - i0 as f32);
                if floor > 0.0 {
                    let lum = c.luminance();
                    if lum < floor {
                        c = if lum < 1e-4 {
                            LinearRgb::new(floor, floor, floor)
                        } else {
                            c.scale((floor / lum).min(8.0))
                        };
                    }
                }
                fill_col(canvas, x, c);
            }
        }
        EffectKind::Music => {
            let f = p.params.music_idle_floor.clamp(0.0, 0.20);
            let bleed = p.params.music_bleed.clamp(0.0, 0.15);
            let raw = input.audio.bands;
            let mut b = [0.0f32; 4];
            for i in 0..4 {
                let mean_neighbors = match i {
                    0 => raw[1],
                    3 => raw[2],
                    _ => (raw[i - 1] + raw[i + 1]) * 0.5,
                };
                b[i] = (raw[i] * (1.0 - bleed) + mean_neighbors * bleed).clamp(0.0, 1.0);
            }

            let zone_col = |z: usize| -> LinearRgb {
                if p.params.single_color {
                    LinearRgb::from_srgb(p.params.color_1)
                } else {
                    sample_palette_vivid_clamped(&stops, z as f32 / 3.0)
                }
            };

            match p.params.music_mode {
                MusicMode::BandEq => {
                    for x in 0..CANVAS_W {
                        let z = (x * 4 / CANVAS_W).min(3);
                        let lvl = f + (1.0 - f) * b[z];
                        fill_col(canvas, x, zone_col(z).scale(lvl));
                    }
                }
                MusicMode::CenterShockwave => {
                    let center = b[0].max(input.audio.beat);
                    let rel_tau = (p.params.music_smoothness_ms.clamp(60, 300) as f32) / 1000.0;
                    let tau = if center > st.shock_outer {
                        0.070
                    } else {
                        rel_tau
                    };
                    let alpha = (1.0 - (-input.dt / tau).exp()).clamp(0.0, 1.0);
                    st.shock_outer =
                        (st.shock_outer + (center - st.shock_outer) * alpha).clamp(0.0, 1.0);
                    for x in 0..CANVAS_W {
                        let nx = x as f32 / (CANVAS_W - 1) as f32;
                        let d = (nx - 0.5).abs() * 2.0;
                        let v = center + (st.shock_outer - center) * d;
                        let lvl = f + (1.0 - f) * v;
                        let col = if p.params.single_color {
                            LinearRgb::from_srgb(p.params.color_1)
                        } else {
                            sample_palette_vivid_clamped(&stops, d)
                        };
                        fill_col(canvas, x, col.scale(lvl));
                    }
                }
                MusicMode::BeatColorJump => {
                    if input.audio.beat_count != st.last_beat_count {
                        st.last_beat_count = input.audio.beat_count;
                        let span = (stops.len().saturating_sub(1)).max(1);
                        let step = 1 + (st.next_u32() as usize % span);
                        st.beat_color_idx = (st.beat_color_idx + step) % stops.len();
                    }
                    let col = if p.params.single_color {
                        LinearRgb::from_srgb(p.params.color_1)
                    } else {
                        LinearRgb::from_srgb(stops[st.beat_color_idx % stops.len()])
                    };
                    for x in 0..CANVAS_W {
                        let z = (x * 4 / CANVAS_W).min(3);
                        let lvl = f + (1.0 - f) * input.audio.beat.max(0.5 * b[z]);
                        fill_col(canvas, x, col.scale(lvl));
                    }
                }
                MusicMode::BassFlash => {
                    let lvl = f + (1.0 - f) * b[0];
                    let col = if p.params.single_color {
                        LinearRgb::from_srgb(p.params.color_1)
                    } else {
                        sample_palette_vivid(&stops, input.elapsed_secs * 0.03)
                    };
                    canvas.clear(col.scale(lvl));
                }
                MusicMode::AudioWave => {
                    st.audio_wave_phase = (st.audio_wave_phase
                        + input.dt * (0.15 + 1.6 * input.audio.energy) * speed)
                        .rem_euclid(1.0);
                    let lvl = f + (1.0 - f) * (0.25 + 0.75 * input.audio.energy);
                    for x in 0..CANVAS_W {
                        let nx = x as f32 / (CANVAS_W - 1) as f32;
                        let col = if p.params.single_color {
                            LinearRgb::from_srgb(p.params.color_1)
                        } else {
                            sample_palette_vivid(&stops, nx * 0.75 + st.audio_wave_phase)
                        };
                        fill_col(canvas, x, col.scale(lvl));
                    }
                }
            }
        }
        EffectKind::Reactive => {
            let fade = (p.params.reactive_fade_ms.clamp(150, 900) as f32) / 1000.0;
            let glow = p.params.reactive_base_glow.clamp(0.0, 0.40);
            let base_c = if p.params.single_color {
                LinearRgb::from_srgb(p.params.color_1)
            } else {
                LinearRgb::from_srgb(stops[0])
            };

            match p.params.reactive_style {
                ReactiveStyle::ZoneRipple => {
                    canvas.clear(base_c.scale(glow));
                    for (idx, imp) in input.reactive_impulses.iter().enumerate() {
                        let age = imp.started_at.elapsed().as_secs_f32();
                        if age >= fade {
                            continue;
                        }
                        let fade_k = (1.0 - age / fade).powf(1.6);
                        let radius = age * 1.95;
                        let bloom_fade = (1.0 - age / (fade * 0.35)).clamp(0.0, 1.0);
                        let accent = if p.params.single_color {
                            LinearRgb::from_srgb(p.params.color_1)
                        } else {
                            sample_palette_vivid(&stops, imp.x + idx as f32 * 0.17)
                        };
                        for x in 0..CANVAS_W {
                            let nx = x as f32 / (CANVAS_W - 1) as f32;
                            for y in 0..CANVAS_H {
                                let ny = y as f32 / (CANVAS_H - 1) as f32;
                                let dist = ((nx - imp.x).powi(2) + ((ny - imp.y) * 0.42).powi(2))
                                    .sqrt();
                                let ring = (-((dist - radius).powi(2)) / 0.018).exp() * fade_k;
                                let core = (-(dist * dist) / 0.025).exp() * bloom_fade;
                                let strength = ring.max(core).clamp(0.0, 1.0);
                                if strength > 0.01 {
                                    let cur = canvas.get(x, y);
                                    canvas.set(x, y, cur.add_clamped(accent.scale(strength)));
                                }
                            }
                        }
                    }
                }
                ReactiveStyle::KeyFlash => {
                    canvas.clear(base_c.scale(glow));
                    for (idx, imp) in input.reactive_impulses.iter().enumerate() {
                        let age = imp.started_at.elapsed().as_secs_f32();
                        if age >= fade {
                            continue;
                        }
                        let fade_k = (1.0 - age / fade).powf(1.6);
                        let accent = if p.params.single_color {
                            LinearRgb::from_srgb(p.params.color_1)
                        } else {
                            sample_palette_vivid(&stops, imp.x + idx as f32 * 0.17)
                        };
                        for x in 0..CANVAS_W {
                            let nx = x as f32 / (CANVAS_W - 1) as f32;
                            for y in 0..CANVAS_H {
                                let ny = y as f32 / (CANVAS_H - 1) as f32;
                                let dist_sq =
                                    (nx - imp.x).powi(2) + ((ny - imp.y) * 0.42).powi(2);
                                let strength = (-dist_sq / 0.012).exp() * fade_k;
                                if strength > 0.01 {
                                    let cur = canvas.get(x, y);
                                    canvas.set(x, y, cur.add_clamped(accent.scale(strength)));
                                }
                            }
                        }
                    }
                }
                ReactiveStyle::TypingHeat => {
                    let alpha = (1.0 - (-input.dt / 0.6).exp()).clamp(0.0, 1.0);
                    st.heat = (st.heat + (input.typing_heat - st.heat) * alpha).clamp(0.0, 1.0);
                    let heat_col = if p.params.single_color {
                        LinearRgb::from_srgb(p.params.color_1)
                    } else {
                        sample_palette_vivid_clamped(&stops, st.heat)
                    };
                    canvas.clear(heat_col.scale(glow + (1.0 - glow) * st.heat));
                    for (idx, imp) in input.reactive_impulses.iter().enumerate() {
                        let age = imp.started_at.elapsed().as_secs_f32();
                        if age >= fade {
                            continue;
                        }
                        let fade_k = (1.0 - age / fade).powf(1.6) * 0.5;
                        let accent = if p.params.single_color {
                            LinearRgb::from_srgb(p.params.color_1)
                        } else {
                            sample_palette_vivid(&stops, imp.x + idx as f32 * 0.17)
                        };
                        for x in 0..CANVAS_W {
                            let nx = x as f32 / (CANVAS_W - 1) as f32;
                            for y in 0..CANVAS_H {
                                let ny = y as f32 / (CANVAS_H - 1) as f32;
                                let dist_sq =
                                    (nx - imp.x).powi(2) + ((ny - imp.y) * 0.42).powi(2);
                                let strength = (-dist_sq / 0.012).exp() * fade_k;
                                if strength > 0.01 {
                                    let cur = canvas.get(x, y);
                                    canvas.set(x, y, cur.add_clamped(accent.scale(strength)));
                                }
                            }
                        }
                    }
                }
            }
        }
        EffectKind::Aurora => {
            let contrast = p.params.aurora_contrast.clamp(0.5, 2.0);
            for x in 0..CANVAS_W {
                let nx = x as f32 / (CANVAS_W - 1) as f32;
                let n2 = smooth_noise_2d(nx * 3.7 - t * 0.11, 5.0 + t * 0.05);
                let lvl = 0.06
                    + 0.94 * (((n2 - 0.5) * contrast * 2.0 + 0.5).clamp(0.0, 1.0)).powf(1.4);
                for y in 0..CANVAS_H {
                    let ny = y as f32 / (CANVAS_H - 1) as f32;
                    let n1 = smooth_noise_2d(nx * 2.2 + t * 0.18, ny * 0.6 + t * 0.07);
                    let col = sample_palette_vivid(&stops, n1 * 0.8 + t * 0.02);
                    canvas.set(x, y, col.scale(lvl));
                }
            }
        }
        EffectKind::Comet => {
            let (pos, dir) = match p.params.comet_direction {
                WaveDirection::Left => (1.0 - ((t * 0.32).rem_euclid(1.0) * 1.4 - 0.2), -1.0_f32),
                WaveDirection::Bounce => {
                    let phase = (t * 0.2).rem_euclid(1.0);
                    (tri(phase) * 1.2 - 0.1, if phase < 0.5 { 1.0 } else { -1.0 })
                }
                WaveDirection::Right | WaveDirection::CenterOut => {
                    ((t * 0.32).rem_euclid(1.0) * 1.4 - 0.2, 1.0_f32)
                }
            };
            let tail = p.params.comet_tail.clamp(0.1, 0.8);
            let bg_dim = p.params.comet_bg_dim.clamp(0.0, 0.30);
            let base_col = if p.params.single_color {
                LinearRgb::from_srgb(p.params.color_1)
            } else {
                sample_palette_vivid(&stops, t * 0.05)
            };
            let bg = base_col.scale(bg_dim);
            let white = LinearRgb::new(1.0, 1.0, 1.0);

            for x in 0..CANVAS_W {
                let nx = x as f32 / (CANVAS_W - 1) as f32;
                let behind = (pos - nx) * dir;
                let intensity = if behind >= 0.0 {
                    (-behind / tail).exp()
                } else {
                    (-(behind * behind) / 0.0015).exp()
                };
                let head_glow = 0.35 * (-(behind * behind) / 0.002).exp();
                let c = base_col.lerp(white, head_glow);
                fill_col(canvas, x, bg.lerp(c, intensity));
            }
        }
        EffectKind::Fire => {
            const FIRE_STOPS: [RgbColor; 4] = [
                RgbColor::new(0x5A, 0x00, 0x00),
                RgbColor::new(0xB0, 0x10, 0x05),
                RgbColor::new(0xFF, 0x55, 0x00),
                RgbColor::new(0xFF, 0xC0, 0x30),
            ];
            let intensity = p.params.fire_intensity.clamp(0.3, 1.5);
            for x in 0..CANVAS_W {
                let nx = x as f32 / (CANVAS_W - 1) as f32;
                let h = ((0.6 * smooth_noise_2d(nx * 6.0, t * 3.2)
                    + 0.4 * smooth_noise_2d(nx * 13.0 + 7.0, t * 7.0))
                    * intensity)
                    .clamp(0.0, 1.0);
                let col = sample_palette_vivid_clamped(&FIRE_STOPS, h);
                fill_col(canvas, x, col.scale(0.25 + 0.75 * h));
            }
        }
        EffectKind::Starlight => {
            canvas.clear(LinearRgb::from_srgb(stops[0]).scale(0.06));
            let density = p.params.star_density.clamp(0.1, 1.0);
            let prob = (input.dt * density * 6.0 * speed).clamp(0.0, 1.0);
            if st.stars.len() < 16 && st.next_f32() < prob {
                let sx = st.next_f32() * CANVAS_W as f32;
                let life = 0.6 + st.next_f32() * 0.8;
                let u = st.next_f32();
                st.stars.push(Star {
                    x: sx,
                    born: input.elapsed_secs,
                    life,
                    u,
                });
            }
            st.stars.retain(|s| {
                input.elapsed_secs >= s.born && (input.elapsed_secs - s.born) < s.life
            });
            for star in &st.stars {
                let age = input.elapsed_secs - star.born;
                let s = (PI * age / star.life).sin().powi(2);
                let col = sample_palette_vivid(&stops, star.u);
                for x in 0..CANVAS_W {
                    let w = s * (-((x as f32 - star.x).powi(2)) / 1.2).exp();
                    if w > 0.005 {
                        for y in 0..CANVAS_H {
                            let cur = canvas.get(x, y);
                            canvas.set(x, y, cur.add_clamped(col.scale(w)));
                        }
                    }
                }
            }
        }
        EffectKind::Thermal => {
            let raw_c = match p.params.thermal_source {
                ThermalSource::Cpu => input.telemetry.cpu_temp_c,
                ThermalSource::Gpu => input.telemetry.gpu_temp_c,
                ThermalSource::Max => input.telemetry.cpu_temp_c.max(input.telemetry.gpu_temp_c),
            };
            let temp = match st.thermal_c {
                Some(prev) => {
                    let a = (1.0 - (-input.dt / 1.5).exp()).clamp(0.0, 1.0);
                    let next = prev + (raw_c - prev) * a;
                    st.thermal_c = Some(next);
                    next
                }
                None => {
                    st.thermal_c = Some(raw_c);
                    raw_c
                }
            };

            const COBALT: RgbColor = RgbColor::new(0x1D, 0x4E, 0xD8);
            const ICE: RgbColor = RgbColor::new(0xBF, 0xE9, 0xFF);
            const AMBER: RgbColor = RgbColor::new(0xFF, 0xB0, 0x00);
            const CRIMSON: RgbColor = RgbColor::new(0xDC, 0x14, 0x3C);

            let lin = if temp <= 50.0 {
                LinearRgb::from_srgb(COBALT)
            } else if temp < 65.0 {
                LinearRgb::from_srgb(lerp_vivid_srgb(COBALT, ICE, (temp - 50.0) / 15.0))
            } else if temp < 78.0 {
                LinearRgb::from_srgb(lerp_vivid_srgb(ICE, AMBER, (temp - 65.0) / 13.0))
            } else if temp < 88.0 {
                LinearRgb::from_srgb(lerp_vivid_srgb(AMBER, CRIMSON, (temp - 78.0) / 10.0))
            } else {
                let pulse = 0.75 + 0.25 * (input.elapsed_secs * 4.0).sin();
                LinearRgb::from_srgb(CRIMSON).scale(pulse)
            };
            canvas.clear(lin);
        }
    }
}

/// Stackable soft keypress glow blended cleanly via `screen` on top of any active effect.
pub fn apply_keypress_overlay(
    canvas: &mut LightingCanvas,
    impulses: &[ReactiveImpulse],
    color: LinearRgb,
) {
    for imp in impulses {
        let age = imp.started_at.elapsed().as_secs_f32();
        if age >= 0.45 {
            continue;
        }
        let fade = (1.0 - age / 0.45).powf(1.6);
        for x in 0..CANVAS_W {
            let nx = x as f32 / (CANVAS_W - 1) as f32;
            for y in 0..CANVAS_H {
                let ny = y as f32 / (CANVAS_H - 1) as f32;
                let dist_sq = (nx - imp.x).powi(2) + ((ny - imp.y) * 0.42).powi(2);
                let strength = (-dist_sq / 0.02).exp() * fade;
                if strength > 0.01 {
                    let base = canvas.get(x, y);
                    canvas.set(x, y, base.screen(color, strength));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hw_core::{ColorTheme, EffectParams};

    #[test]
    fn color_theme_stops_have_expected_lengths() {
        let c1 = RgbColor::new(255, 0, 0);
        let c2 = RgbColor::new(0, 0, 255);
        assert_eq!(ColorTheme::Rainbow.stops(c1, c2).len(), 6);
        assert_eq!(ColorTheme::PureWhite.stops(c1, c2).len(), 1);
        assert_eq!(ColorTheme::Custom.stops(c1, c2).len(), 2);
        for &theme in ColorTheme::ALL {
            assert!(!theme.stops(c1, c2).is_empty());
        }
    }

    #[test]
    fn music_band_eq_keeps_zones_distinct_with_high_contrast() {
        let profile = LightingProfile {
            id: "slot-4".to_string(),
            name: "Slot 4".to_string(),
            effect: EffectKind::Music,
            brightness: 100,
            zones: [RgbColor::ICE_WHITE; 4],
            per_key_colors: std::collections::HashMap::new(),
            params: EffectParams {
                music_mode: MusicMode::BandEq,
                music_idle_floor: 0.08,
                music_bleed: 0.0,
                theme: ColorTheme::PureWhite,
                ..Default::default()
            },
        };
        let tel = TelemetryInputs::default();
        let inputs = EffectFrameInputs {
            profile: &profile,
            elapsed_secs: 1.0,
            dt: 1.0 / 60.0,
            audio: AudioFrame {
                bands: [1.0, 0.0, 0.0, 0.0],
                beat: 1.0,
                beat_count: 1,
                energy: 0.4,
            },
            screen_cols: [LinearRgb::BLACK; 4],
            reactive_impulses: &[],
            typing_heat: 0.0,
            telemetry: &tel,
        };
        let mut canvas = LightingCanvas::default();
        let mut st = EffectState::new();
        render_base_effect(&mut canvas, &inputs, &mut st);

        let z0_lum = canvas.get(2, 0).luminance();
        let z3_lum = canvas.get(20, 0).luminance();
        assert!(
            z0_lum > z3_lum * 8.0,
            "Expected Zone 0 ({z0_lum}) to be far brighter than Zone 3 ({z3_lum})"
        );
    }
}
