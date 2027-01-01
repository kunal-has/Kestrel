//! Lighting tab (Kestrel UI):
//! - Top Row: `Off | Slot 1..4` quick slots (synced 1:1 with `Fn + Space`), `Presets` dropdown
//!   (10 built-in + unlimited user presets + JSON import/export), and Master Brightness.
//! - Middle Hero: Vivid 25–30 FPS wireframe keyboard preview with clickable `Zone 1–4` bars.
//! - Effect Picker: Complete 12-effect suite arranged in 2 even rows of 6 pills.
//! - Effect Settings: Universal 1-click Color Theme chips (9 curated + Custom 2-Color), live 4-band
//!   audio meter & Windows output device selector in Music, untouched Screen Sync controls, and
//!   stackable `Typing Ripple Overlay` toggle.
//! - Bottom: Collapsed-by-default `Events & Automations` drawer (event waves with Test buttons,
//!   idle dim, battery slot switching, `Fn + Q` lighting sync, LED calibration, HID pace & `Fn + Space`).

use std::path::PathBuf;

use eframe::egui::{self, Align2, Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Stroke, Vec2};
use hw_core::{
    builtin_presets, BatteryLightAction, CaptureArea, ColorTheme, EffectKind, EffectParams,
    HidPaceMode, KeyGroup, KeyboardLightTier, LedCalibration, LightingProfile, MusicMode,
    NativeMode, ReactiveStyle, RgbColor, SystemEventOverlayKind, ThermalSource, WaveDirection,
    WhiteBacklightLevel, WhiteEffectKind,
};
use hw_keyboard::{key_indices_for_group, wireframe_keys, WIREFRAME_ROWS};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_OK, ACCENT_PERF, ACCENT_QUIET, BG_ELEVATED, BG_HOVER, BG_INSET, BORDER_HAIRLINE,
    BORDER_PILL, BORDER_STRONG, SURFACE_LIGHT, SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub struct LightingUiState {
    pub per_zone: bool,
    pub selected_zone: usize,
    pub selected_keys: Vec<u8>,
    pub active_key_group: Option<KeyGroup>,
    pub color_slot: usize, // 0 = Color 1, 1 = Color 2
    pub picker_h: f32,
    pub picker_s: f32,
    pub picker_v: f32,
    pub hex_buf: String,
    pub last_sync_key: String,
    pub presets_open: bool,
    pub preset_name_buf: String,
    pub preset_status: Option<(String, bool)>,
    pub rename_id: Option<String>,
    pub rename_buf: String,
    pub import_buf: String,
    pub import_open: bool,
    pub hovered_zone: Option<usize>,
}

impl Default for LightingUiState {
    fn default() -> Self {
        let initial = RgbColor::ICE_WHITE;
        let (h, s, v) = initial.to_hsv();
        Self {
            per_zone: false,
            selected_zone: 0,
            selected_keys: Vec::new(),
            active_key_group: None,
            color_slot: 0,
            picker_h: h,
            picker_s: s,
            picker_v: v,
            hex_buf: initial.to_hex(),
            last_sync_key: String::new(),
            presets_open: false,
            preset_name_buf: String::new(),
            preset_status: None,
            rename_id: None,
            rename_buf: String::new(),
            import_buf: String::new(),
            import_open: false,
            hovered_zone: None,
        }
    }
}

impl LightingUiState {
    fn sync_picker(&mut self, c: RgbColor) {
        let (h, s, v) = c.to_hsv();
        if s > 0.01 {
            self.picker_h = h;
        }
        self.picker_s = s;
        self.picker_v = v;
        self.hex_buf = c.to_hex();
    }
}

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient, state: &mut LightingUiState) {
    match backend.report.device.lighting_tier {
        KeyboardLightTier::Unavailable => {
            theme::hero_card(ui, None, |ui| {
                theme::bento_header(ui, "Lighting Studio", "No backlight detected", |_| {});
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("No keyboard backlight detected on this laptop.")
                        .font(theme::sans(12.5))
                        .color(TEXT_SECONDARY),
                );
            });
        }
        KeyboardLightTier::WhiteBacklight => show_white_backlight(ui, backend),
        _ => show_rgb_lighting(ui, backend, state),
    }
}

fn show_white_backlight(ui: &mut egui::Ui, backend: &mut BackendClient) {
    let mut cfg = backend.lighting_store.settings.white_fx.clone();
    let wf = backend.white_fx_frame.clone();
    let mut cfg_dirty = false;

    // 1. Focal Hardware Detection + Live White Glow Hero Slab
    theme::hero_card(ui, Some(SURFACE_LIGHT), |ui| {
        theme::bento_header(
            ui,
            "Lighting Studio",
            "Single-Lit White Backlight  ·  No RGB Colors",
            |ui| {
                let badge = if wf.backend_badge.is_empty() {
                    "Single-Lit White".to_string()
                } else {
                    wf.backend_badge.clone()
                };
                widgets::pill_badge(ui, "Safe EC · ~10 Hz", Some(ACCENT_OK));
                widgets::pill_badge(ui, &badge, Some(SURFACE_LIGHT));
            },
        );
        ui.add_space(14.0);

        // Live White Backlight Intensity Bar (mirrors Off / Low / High state in real time)
        let active_lvl = if cfg.effect == WhiteEffectKind::Static {
            backend.white_level
        } else {
            wf.active_level
        };
        let glow_frac = match active_lvl {
            WhiteBacklightLevel::Off => 0.0,
            WhiteBacklightLevel::Low => 0.45,
            WhiteBacklightLevel::High => 1.0,
            WhiteBacklightLevel::Auto => 0.65,
        };
        let (bar_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width().max(180.0), 34.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(bar_r, CornerRadius::same(14), BG_INSET);
        p.rect_stroke(
            bar_r,
            CornerRadius::same(14),
            Stroke::new(1.0, BORDER_HAIRLINE),
            egui::StrokeKind::Inside,
        );
        let segs = 12usize;
        let inner = bar_r.shrink(6.0);
        let gap = 5.0;
        let sw = ((inner.width() - gap * (segs - 1) as f32) / segs as f32).max(6.0);
        let lit_col = if glow_frac > 0.7 {
            Color32::from_rgb(0xFF, 0xFF, 0xFF)
        } else if glow_frac > 0.1 {
            Color32::from_rgb(0xB8, 0xBE, 0xCC)
        } else {
            BG_ELEVATED
        };
        for i in 0..segs {
            let x0 = inner.min.x + i as f32 * (sw + gap);
            let sr = Rect::from_min_max(Pos2::new(x0, inner.min.y), Pos2::new(x0 + sw, inner.max.y));
            p.rect_filled(sr, CornerRadius::same(6), if glow_frac > 0.05 { lit_col } else { BG_ELEVATED });
        }
        p.text(
            bar_r.center(),
            Align2::CENTER_CENTER,
            format!("LIVE OUTPUT  ·  {}", active_lvl.label().to_ascii_uppercase()),
            theme::mono(10.0),
            if glow_frac > 0.3 { TEXT_ON_LIGHT } else { TEXT_SECONDARY },
        );

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(
                "Detected a single-color white keyboard. RGB color pickers and per-zone gradients are hidden automatically — Music Pulse, Breathe, Reactive, and Thermal Pulse modulate your white LED brightness safely.",
            )
            .font(theme::mono(10.0))
            .color(TEXT_MUTED),
        );
    });

    ui.add_space(12.0);

    // 2. Effect Picker (5 White-Backlight Modes)
    theme::card(ui, None, |ui| {
        let fx_opts: Vec<_> = WhiteEffectKind::ALL
            .iter()
            .map(|&f| (f, f.label(), ""))
            .collect();
        if let Some(picked) = widgets::pill_grid(ui, &fx_opts, cfg.effect, 5) {
            cfg.effect = picked;
            cfg_dirty = true;
        }
    });

    ui.add_space(12.0);

    // 3. Mode-Specific Controls
    theme::card(ui, None, |ui| match cfg.effect {
        WhiteEffectKind::Static => {
            widgets::setting_row_w(
                ui,
                "Backlight Level",
                "Firmware white LED brightness step",
                290.0,
                |ui| {
                    let opts = [
                        (WhiteBacklightLevel::Off, "Off", None),
                        (WhiteBacklightLevel::Low, "Low", None),
                        (WhiteBacklightLevel::High, "High", None),
                        (WhiteBacklightLevel::Auto, "Auto", None),
                    ];
                    if let Some(lvl) = widgets::segmented_bar(ui, &opts, backend.white_level) {
                        backend.send(BackendCmd::SetWhiteBacklight(lvl));
                    }
                },
            );
        }
        WhiteEffectKind::MusicPulse => {
            // Audio device picker
            let cur_dev_id = backend.lighting_store.settings.audio_device_id.clone();
            let selected_label = match cur_dev_id.as_deref() {
                None => "Auto (System Default)".to_string(),
                Some(id) => wf
                    .audio_devices
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| "Selected Output".to_string()),
            };
            let mut next_dev: Option<Option<String>> = None;
            ui.horizontal(|ui| {
                label_col(ui, "Audio Source");
                egui::ComboBox::from_id_salt("kestrel_white_audio_src")
                    .width(260.0)
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(cur_dev_id.is_none(), "Auto (System Default)")
                            .clicked()
                            && cur_dev_id.is_some()
                        {
                            next_dev = Some(None);
                        }
                        for dev in &wf.audio_devices {
                            let sel = cur_dev_id.as_deref() == Some(dev.id.as_str());
                            if ui.selectable_label(sel, &dev.name).clicked() && !sel {
                                next_dev = Some(Some(dev.id.clone()));
                            }
                        }
                    });
            });
            if let Some(new_id) = next_dev {
                let mut settings = backend.lighting_store.settings.clone();
                settings.audio_device_id = new_id;
                backend.send(BackendCmd::SetLightingSettings(settings));
            }
            ui.add_space(10.0);

            // Live 4-band audio meter (shared visual component)
            let dev_name = if wf.audio_device_name.is_empty() {
                "Waiting for audio..."
            } else {
                wf.audio_device_name.as_str()
            };
            draw_audio_bars_panel(ui, wf.audio_bands, wf.audio_beat, dev_name);
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                label_col(ui, "Idle Base");
                let opts = [
                    (WhiteBacklightLevel::Off, "Off", None),
                    (WhiteBacklightLevel::Low, "Low", None),
                ];
                let cur_base = if cfg.base_level == WhiteBacklightLevel::Off {
                    WhiteBacklightLevel::Off
                } else {
                    WhiteBacklightLevel::Low
                };
                if let Some(b) = widgets::segmented_bar(ui, &opts, cur_base) {
                    cfg.base_level = b;
                    cfg_dirty = true;
                }
            });
            ui.add_space(6.0);
            slider_row(
                ui,
                "Sensitivity",
                &mut cfg.music_sensitivity,
                0.5..=2.5,
                |v| format!("{v:.2}x"),
                &mut cfg_dirty,
            );
            ui.add_space(4.0);
            slider_row(
                ui,
                "Beat Threshold",
                &mut cfg.beat_threshold,
                0.20..=0.80,
                |v| format!("{:.0}%", v * 100.0),
                &mut cfg_dirty,
            );
            ui.add_space(6.0);
            if let Some(ref err) = wf.last_error {
                ui.label(
                    egui::RichText::new(format!("Backlight write warning: {err}"))
                        .font(theme::mono(10.0))
                        .color(ACCENT_PERF),
                );
                ui.add_space(4.0);
            }
            ui.label(
                egui::RichText::new("Safe EC pacing caps hardware writes to ~10 Hz so bass kicks flash crisply without stressing firmware.")
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
        }
        WhiteEffectKind::Breathe => {
            slider_row(
                ui,
                "Speed",
                &mut cfg.speed,
                0.3..=2.5,
                |v| format!("{v:.1}x"),
                &mut cfg_dirty,
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Smoothly cycles Off → Low → High → Low using discrete hardware brightness steps.")
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
        }
        WhiteEffectKind::ReactiveFlash => {
            ui.horizontal(|ui| {
                label_col(ui, "Idle Base");
                let opts = [
                    (WhiteBacklightLevel::Off, "Off", None),
                    (WhiteBacklightLevel::Low, "Low", None),
                ];
                let cur_base = if cfg.base_level == WhiteBacklightLevel::Off {
                    WhiteBacklightLevel::Off
                } else {
                    WhiteBacklightLevel::Low
                };
                if let Some(b) = widgets::segmented_bar(ui, &opts, cur_base) {
                    cfg.base_level = b;
                    cfg_dirty = true;
                }
            });
            ui.add_space(6.0);
            let mut hold = cfg.reactive_hold_ms as f32;
            if slider_row_changed(ui, "Hold Duration", &mut hold, 150.0..=2000.0, |v| {
                format!("{v:.0} ms")
            }) {
                cfg.reactive_hold_ms = hold.round() as u16;
                cfg_dirty = true;
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Dims when idle and brightens to High the instant you type (never records keystrokes).")
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
        }
        WhiteEffectKind::ThermalPulse => {
            let mut warn = cfg.thermal_warn_c as f32;
            if slider_row_changed(ui, "High-Temp Trigger", &mut warn, 55.0..=95.0, |v| {
                format!("{v:.0}°C")
            }) {
                cfg.thermal_warn_c = warn.round() as u8;
                cfg_dirty = true;
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Stays calm at low temps, steps to High at the trigger temperature, and pulses if +10°C hotter.")
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
        }
    });

    if cfg_dirty {
        backend.lighting_store.settings.white_fx = cfg.clone();
        backend.send(BackendCmd::SetWhiteFxSettings(cfg));
    }
}

fn show_rgb_lighting(ui: &mut egui::Ui, backend: &mut BackendClient, state: &mut LightingUiState) {
    let mut profile = backend.lighting_store.active_profile();
    let is_off = profile.id == "off";
    let tier = backend.report.device.lighting_tier;
    let is_spectrum = tier == KeyboardLightTier::PerKeySpectrum;

    // Sync picker cleanly whenever active slot, effect, zone/keys, color slot, theme, or single-color changes.
    let first_sel_key = state.selected_keys.first().copied();
    let sync_key = format!(
        "{}:{:?}:{}:{:?}:{}:{:?}:{}",
        profile.id,
        profile.effect,
        state.selected_zone,
        first_sel_key,
        state.color_slot,
        profile.params.theme,
        profile.params.single_color
    );
    if state.last_sync_key != sync_key {
        state.last_sync_key = sync_key;
        let target = match profile.effect {
            EffectKind::Static if is_spectrum && state.per_zone => first_sel_key
                .and_then(|k| {
                    profile.per_key_colors.get(&k).copied().or_else(|| {
                        wireframe_keys()
                            .get(k as usize)
                            .map(|slot| profile.zones[slot.zone])
                    })
                })
                .unwrap_or(profile.zones[state.selected_zone]),
            EffectKind::Static | EffectKind::HardwareNative => profile.zones[state.selected_zone],
            _ if profile.params.single_color => profile.params.color_1,
            _ if profile.params.theme == ColorTheme::Custom && state.color_slot == 1 => {
                profile.params.color_2
            }
            _ => profile.params.color_1,
        };
        state.sync_picker(target);
    }

    // Main lighting preview card: Header + Wireframe Preview + Presets + Quick Slots & Brightness
    let sub = if is_off {
        "Backlight Off  ·  Fn + Space synced".to_string()
    } else {
        format!("{}  ·  {}", profile.name, profile.effect.label())
    };
    let hero_accent = if is_off {
        None
    } else {
        let z = backend
            .lighting_frame
            .as_ref()
            .map(|f| f.zones[1])
            .unwrap_or(profile.zones[0]);
        Some(Color32::from_rgb(z.r, z.g, z.b))
    };
    let mut dirty = false;
    theme::hero_card(ui, hero_accent, |ui| {
        theme::bento_header(ui, "Lighting Studio", &sub, |ui| {
            if let Some(ref f) = backend.lighting_frame {
                if !is_off {
                    widgets::pill_badge(
                        ui,
                        &format!("{:2} Hz · {:4.1}ms", f.effective_hz, f.commit_ms),
                        Some(ACCENT_OK),
                    );
                }
            }
            widgets::pill_badge(ui, tier.color_depth_label(), None);
            widgets::pill_badge(ui, tier.label(), Some(ACCENT_QUIET));
        });
        ui.add_space(10.0);

        let clickable = !is_off
            && matches!(
                profile.effect,
                EffectKind::Static | EffectKind::HardwareNative
            );
        draw_wireframe_keyboard(ui, backend, state, &profile, clickable);
        ui.add_space(10.0);

        // Signature Bottom Action Bar (strict single-row `horizontal` — zero right-to-left wrap bounce!)
        ui.horizontal(|ui| {
            let cap_lbl = if state.presets_open {
                "Close Presets"
            } else {
                "Presets"
            };
            if widgets::star_action_capsule(ui, cap_lbl, 126.0).clicked() {
                state.presets_open = !state.presets_open;
            }
            ui.add_space(4.0);
            let slot_opts = [
                ("off", "Off", None),
                ("slot-1", "1", None),
                ("slot-2", "2", None),
                ("slot-3", "3", None),
                ("slot-4", "4", None),
            ];
            if let Some(picked) = widgets::segmented_bar(ui, &slot_opts, profile.id.as_str()) {
                backend.send(BackendCmd::SelectLightingProfile(picked.to_string()));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_sized(
                    [36.0, 18.0],
                    egui::Label::new(
                        egui::RichText::new(format!("{}%", profile.brightness))
                            .font(theme::mono(11.0))
                            .color(TEXT_PRIMARY),
                    ),
                );
                let mut br = profile.brightness as f32;
                if widgets::hairline_slider_f32(ui, &mut br, 0.0..=100.0, 104.0, ACCENT_QUIET)
                    .changed()
                    && !is_off
                {
                    profile.brightness = br.round() as u8;
                    dirty = true;
                }
                ui.label(
                    egui::RichText::new("Bright")
                        .font(theme::sans(11.0))
                        .color(TEXT_SECONDARY),
                );
            });
        });
    });

    // Presets Popout Panel
    if state.presets_open {
        ui.add_space(10.0);
        draw_presets_panel(ui, backend, state, &profile, is_off);
    }

    ui.add_space(10.0);

    // Complete 12-Effect Suite (2 clean even rows of 6) + Effect Settings
    if is_off {
        theme::card(ui, None, |ui| {
            ui.label(
                egui::RichText::new(
                    "Keyboard backlight is Off. Choose a slot in the right deck, load a Preset, or press Fn + Space.",
                )
                .font(theme::sans(12.5))
                .color(TEXT_SECONDARY),
            );
        });
    } else {
        theme::card(ui, None, |ui| {
            let mut fx_opts: Vec<(EffectKind, &str, &str)> = Vec::with_capacity(12);
            for &fx in EffectKind::ROW_1.iter().chain(EffectKind::ROW_2.iter()) {
                let tip = if fx == EffectKind::HardwareNative {
                    "Direct ITE firmware mode · 0% CPU"
                } else {
                    ""
                };
                fx_opts.push((fx, fx.label(), tip));
            }
            if let Some(picked_fx) = widgets::pill_grid(ui, &fx_opts, profile.effect, 6) {
                profile.effect = picked_fx;
                dirty = true;
            }
        });

        ui.add_space(10.0);

        theme::card(ui, None, |ui| {
            match profile.effect {
                EffectKind::Static => {
                    draw_zone_color_editor(ui, backend, state, &mut profile, &mut dirty, true);
                }
                EffectKind::Breathe => {
                    color_source_bar(
                        ui,
                        "Color Mode",
                        "Theme Cycle",
                        "1 Color",
                        &mut profile.params.single_color,
                        &mut dirty,
                    );
                    ui.add_space(8.0);
                    if !profile.params.single_color {
                        if theme_row(ui, state, &mut profile.params) {
                            dirty = true;
                        }
                    } else if compact_color_picker(ui, state, &mut profile.params.color_1) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Min Brightness",
                        &mut profile.params.breathe_floor,
                        0.0..=0.5,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                }
                EffectKind::Wave => {
                    if theme_row(ui, state, &mut profile.params) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Spread",
                        &mut profile.params.wave_spread,
                        0.5..=2.0,
                        |v| format!("{v:.2}x"),
                        &mut dirty,
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        label_col(ui, "Direction");
                        let dirs: Vec<_> = WaveDirection::ALL
                            .iter()
                            .map(|&d| (d, d.label(), None))
                            .collect();
                        if let Some(d) =
                            widgets::segmented_bar(ui, &dirs, profile.params.wave_direction)
                        {
                            profile.params.wave_direction = d;
                            dirty = true;
                        }
                    });
                }
                EffectKind::ScreenSync => {
                    // Live 4-zone color-corrected sample strip (shows OFF when black turns LEDs off)
                    if let Some(zones) = backend
                        .lighting_frame
                        .as_ref()
                        .and_then(|f| f.screen_sync_sample)
                    {
                        ui.horizontal_wrapped(|ui| {
                            label_col(ui, "Live Zones");
                            for (i, &c) in zones.iter().enumerate() {
                                let (sw, _) =
                                    ui.allocate_exact_size(Vec2::new(42.0, 18.0), Sense::hover());
                                let is_black = c == RgbColor::BLACK;
                                ui.painter().rect_filled(
                                    sw,
                                    CornerRadius::same(3),
                                    if is_black {
                                        BG_INSET
                                    } else {
                                        Color32::from_rgb(c.r, c.g, c.b)
                                    },
                                );
                                ui.painter().rect_stroke(
                                    sw,
                                    CornerRadius::same(3),
                                    Stroke::new(1.0, BORDER_HAIRLINE),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().text(
                                    sw.center(),
                                    Align2::CENTER_CENTER,
                                    if is_black {
                                        "OFF".to_string()
                                    } else {
                                        format!("Z{}", i + 1)
                                    },
                                    theme::mono(9.0),
                                    if is_black {
                                        TEXT_MUTED
                                    } else {
                                        let lum = 0.2126 * c.r as f32
                                            + 0.7152 * c.g as f32
                                            + 0.0722 * c.b as f32;
                                        if lum > 140.0 {
                                            Color32::from_rgb(12, 14, 18)
                                        } else {
                                            Color32::WHITE
                                        }
                                    },
                                );
                            }
                        });
                        ui.add_space(8.0);
                    }

                    // 1-click LED Color Correction Presets
                    ui.horizontal_wrapped(|ui| {
                        label_col(ui, "Color Preset");
                        if ui.small_button("Lenovo Balanced").clicked() {
                            profile.params.screen_vibrance = 1.5;
                            profile.params.screen_gamma = 1.8;
                            profile.params.screen_black_threshold = 0.08;
                            profile.params.screen_red_gain = 1.0;
                            profile.params.screen_green_gain = 0.90;
                            profile.params.screen_blue_gain = 0.82;
                            profile.params.screen_temperature = 0.0;
                            profile.params.screen_floor = 0.0;
                            dirty = true;
                        }
                        if ui.small_button("Neutral").clicked() {
                            profile.params.screen_vibrance = 1.25;
                            profile.params.screen_gamma = 1.6;
                            profile.params.screen_black_threshold = 0.06;
                            profile.params.screen_red_gain = 1.0;
                            profile.params.screen_green_gain = 1.0;
                            profile.params.screen_blue_gain = 1.0;
                            profile.params.screen_temperature = 0.0;
                            profile.params.screen_floor = 0.0;
                            dirty = true;
                        }
                        if ui.small_button("Warm Cinema").clicked() {
                            profile.params.screen_vibrance = 1.65;
                            profile.params.screen_gamma = 2.1;
                            profile.params.screen_black_threshold = 0.10;
                            profile.params.screen_red_gain = 1.05;
                            profile.params.screen_green_gain = 0.86;
                            profile.params.screen_blue_gain = 0.72;
                            profile.params.screen_temperature = 0.25;
                            profile.params.screen_floor = 0.0;
                            dirty = true;
                        }
                        if ui.small_button("Vivid").clicked() {
                            profile.params.screen_vibrance = 2.0;
                            profile.params.screen_gamma = 1.9;
                            profile.params.screen_black_threshold = 0.08;
                            profile.params.screen_red_gain = 1.05;
                            profile.params.screen_green_gain = 0.92;
                            profile.params.screen_blue_gain = 0.88;
                            profile.params.screen_temperature = 0.0;
                            profile.params.screen_floor = 0.0;
                            dirty = true;
                        }
                    });
                    ui.add_space(8.0);

                    slider_row(
                        ui,
                        "Vibrance",
                        &mut profile.params.screen_vibrance,
                        0.5..=2.5,
                        |v| format!("{v:.2}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "LED Gamma",
                        &mut profile.params.screen_gamma,
                        1.0..=3.0,
                        |v| format!("{v:.2}"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Black Cutoff",
                        &mut profile.params.screen_black_threshold,
                        0.0..=0.25,
                        |v| format!("{:.0}% (LED Off)", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Color Temp",
                        &mut profile.params.screen_temperature,
                        -1.0..=1.0,
                        |v| {
                            if v > 0.05 {
                                format!("Warm +{:.0}%", v * 100.0)
                            } else if v < -0.05 {
                                format!("Cool {:.0}%", v * 100.0)
                            } else {
                                "Neutral".to_string()
                            }
                        },
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Red Gain",
                        &mut profile.params.screen_red_gain,
                        0.40..=1.20,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Green Gain",
                        &mut profile.params.screen_green_gain,
                        0.40..=1.20,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Blue Gain",
                        &mut profile.params.screen_blue_gain,
                        0.40..=1.20,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    let mut sm = profile.params.screen_smoothness_ms as f32;
                    if slider_row_changed(ui, "Smoothness", &mut sm, 50.0..=250.0, |v| {
                        format!("{v:.0} ms")
                    }) {
                        profile.params.screen_smoothness_ms = sm.round() as u16;
                        dirty = true;
                    }
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Brightness Floor",
                        &mut profile.params.screen_floor,
                        0.0..=0.30,
                        |v| {
                            if v <= 0.005 {
                                "0% (True Black Off)".to_string()
                            } else {
                                format!("{:.0}%", v * 100.0)
                            }
                        },
                        &mut dirty,
                    );
                    ui.add_space(6.0);
                    widgets::setting_row_w(
                        ui,
                        "Ignore Black Bars",
                        "Skips dark cinema letterbox rows at the top and bottom of the screen",
                        64.0,
                        |ui| {
                            if widgets::toggle_switch(
                                ui,
                                &mut profile.params.screen_ignore_black_bars,
                            )
                            .changed()
                            {
                                dirty = true;
                            }
                        },
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        label_col(ui, "Capture Area");
                        let areas: Vec<_> = CaptureArea::ALL
                            .iter()
                            .map(|&a| (a, a.label(), None))
                            .collect();
                        if let Some(a) =
                            widgets::segmented_bar(ui, &areas, profile.params.screen_capture_area)
                        {
                            profile.params.screen_capture_area = a;
                            dirty = true;
                        }
                    });
                }
                EffectKind::Music => {
                    // 1. 5 Music Visualizers
                    let modes: Vec<_> = MusicMode::ALL
                        .iter()
                        .map(|&m| (m, m.label(), None))
                        .collect();
                    if let Some(m) = widgets::segmented_bar(ui, &modes, profile.params.music_mode) {
                        profile.params.music_mode = m;
                        dirty = true;
                    }
                    ui.add_space(8.0);

                    // 2. Theme or Custom Color
                    color_source_bar(
                        ui,
                        "Color Mode",
                        "Theme",
                        "Custom Color",
                        &mut profile.params.single_color,
                        &mut dirty,
                    );
                    ui.add_space(8.0);
                    if !profile.params.single_color {
                        if theme_row(ui, state, &mut profile.params) {
                            dirty = true;
                        }
                    } else if compact_color_picker(ui, state, &mut profile.params.color_1) {
                        dirty = true;
                    }
                    ui.add_space(8.0);

                    // 3. Audio Source dropdown (Auto System Default + active Windows outputs)
                    let audio_devices = backend
                        .lighting_frame
                        .as_ref()
                        .map(|f| f.audio_devices.clone())
                        .unwrap_or_default();
                    let cur_dev_id = backend.lighting_store.settings.audio_device_id.clone();
                    let selected_label = match cur_dev_id.as_deref() {
                        None => "Auto (System Default)".to_string(),
                        Some(id) => audio_devices
                            .iter()
                            .find(|d| d.id == id)
                            .map(|d| d.name.clone())
                            .unwrap_or_else(|| "Selected Output".to_string()),
                    };
                    let mut next_dev_id: Option<Option<String>> = None;
                    ui.horizontal(|ui| {
                        label_col(ui, "Audio Source");
                        egui::ComboBox::from_id_salt("kestrel_audio_src")
                            .width(260.0)
                            .selected_text(selected_label)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(cur_dev_id.is_none(), "Auto (System Default)")
                                    .clicked()
                                    && cur_dev_id.is_some()
                                {
                                    next_dev_id = Some(None);
                                }
                                for dev in &audio_devices {
                                    let sel = cur_dev_id.as_deref() == Some(dev.id.as_str());
                                    if ui.selectable_label(sel, &dev.name).clicked() && !sel {
                                        next_dev_id = Some(Some(dev.id.clone()));
                                    }
                                }
                            });
                    });
                    if let Some(new_id) = next_dev_id {
                        let mut settings = backend.lighting_store.settings.clone();
                        settings.audio_device_id = new_id;
                        backend.send(BackendCmd::SetLightingSettings(settings));
                    }
                    ui.add_space(8.0);

                    // 4. Live 4-Band Mini Meter + Beat LED + Bound Device Name
                    draw_audio_mini_meter(ui, backend, &profile);
                    ui.add_space(8.0);

                    // 5. DSP Controls
                    slider_row(
                        ui,
                        "Sensitivity",
                        &mut profile.params.music_sensitivity,
                        0.5..=2.5,
                        |v| format!("{v:.2}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    let mut sm = profile.params.music_smoothness_ms as f32;
                    if slider_row_changed(ui, "Smoothness", &mut sm, 60.0..=300.0, |v| {
                        format!("{v:.0} ms")
                    }) {
                        profile.params.music_smoothness_ms = sm.round() as u16;
                        dirty = true;
                    }
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Idle Floor",
                        &mut profile.params.music_idle_floor,
                        0.0..=0.20,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Zone Bleed",
                        &mut profile.params.music_bleed,
                        0.0..=0.15,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                }
                EffectKind::Reactive => {
                    ui.horizontal(|ui| {
                        label_col(ui, "Style");
                        let styles: Vec<_> = ReactiveStyle::ALL
                            .iter()
                            .map(|&s| (s, s.label(), None))
                            .collect();
                        if let Some(st) =
                            widgets::segmented_bar(ui, &styles, profile.params.reactive_style)
                        {
                            profile.params.reactive_style = st;
                            dirty = true;
                        }
                    });
                    ui.add_space(8.0);
                    color_source_bar(
                        ui,
                        "Color Mode",
                        "Theme",
                        "1 Color",
                        &mut profile.params.single_color,
                        &mut dirty,
                    );
                    ui.add_space(8.0);
                    if !profile.params.single_color {
                        if theme_row(ui, state, &mut profile.params) {
                            dirty = true;
                        }
                    } else if compact_color_picker(ui, state, &mut profile.params.color_1) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Base Dim Glow",
                        &mut profile.params.reactive_base_glow,
                        0.0..=0.40,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    let mut fade = profile.params.reactive_fade_ms as f32;
                    if slider_row_changed(ui, "Fade Speed", &mut fade, 150.0..=900.0, |v| {
                        format!("{v:.0} ms")
                    }) {
                        profile.params.reactive_fade_ms = fade.round() as u16;
                        dirty = true;
                    }
                }
                EffectKind::Aurora => {
                    if theme_row(ui, state, &mut profile.params) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Contrast",
                        &mut profile.params.aurora_contrast,
                        0.5..=2.0,
                        |v| format!("{v:.2}x"),
                        &mut dirty,
                    );
                }
                EffectKind::Comet => {
                    ui.horizontal(|ui| {
                        label_col(ui, "Direction");
                        let cur_dir = match profile.params.comet_direction {
                            WaveDirection::Left => WaveDirection::Left,
                            WaveDirection::Bounce => WaveDirection::Bounce,
                            _ => WaveDirection::Right,
                        };
                        let dirs = [
                            (WaveDirection::Left, "Left", None),
                            (WaveDirection::Right, "Right", None),
                            (WaveDirection::Bounce, "Bounce", None),
                        ];
                        if let Some(d) = widgets::segmented_bar(ui, &dirs, cur_dir) {
                            profile.params.comet_direction = d;
                            dirty = true;
                        }
                    });
                    ui.add_space(8.0);
                    color_source_bar(
                        ui,
                        "Color Mode",
                        "Theme",
                        "1 Color",
                        &mut profile.params.single_color,
                        &mut dirty,
                    );
                    ui.add_space(8.0);
                    if !profile.params.single_color {
                        if theme_row(ui, state, &mut profile.params) {
                            dirty = true;
                        }
                    } else if compact_color_picker(ui, state, &mut profile.params.color_1) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Tail Length",
                        &mut profile.params.comet_tail,
                        0.10..=0.80,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Background Dim",
                        &mut profile.params.comet_bg_dim,
                        0.0..=0.30,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                }
                EffectKind::Fire => {
                    slider_row(
                        ui,
                        "Intensity",
                        &mut profile.params.fire_intensity,
                        0.3..=1.5,
                        |v| format!("{v:.2}x"),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                }
                EffectKind::Starlight => {
                    if theme_row(ui, state, &mut profile.params) {
                        dirty = true;
                    }
                    ui.add_space(8.0);
                    slider_row(
                        ui,
                        "Density",
                        &mut profile.params.star_density,
                        0.10..=1.0,
                        |v| format!("{:.0}%", v * 100.0),
                        &mut dirty,
                    );
                    ui.add_space(4.0);
                    slider_row(
                        ui,
                        "Speed",
                        &mut profile.params.speed,
                        0.2..=2.5,
                        |v| format!("{v:.1}x"),
                        &mut dirty,
                    );
                }
                EffectKind::Thermal => {
                    let live_temp = backend.telemetry.as_ref().and_then(|t| match profile.params.thermal_source {
                        ThermalSource::Cpu => t.cpu_temp_c,
                        ThermalSource::Gpu => t.gpu_temp_c,
                        ThermalSource::Max => match (t.cpu_temp_c, t.gpu_temp_c) {
                            (Some(c), Some(g)) => Some(c.max(g)),
                            (Some(c), None) => Some(c),
                            (None, Some(g)) => Some(g),
                            (None, None) => None,
                        },
                    });
                    ui.horizontal(|ui| {
                        label_col(ui, "Sensor Source");
                        let srcs: Vec<_> = ThermalSource::ALL
                            .iter()
                            .map(|&s| (s, s.label(), None))
                            .collect();
                        if let Some(s) =
                            widgets::segmented_bar(ui, &srcs, profile.params.thermal_source)
                        {
                            profile.params.thermal_source = s;
                            dirty = true;
                        }
                        ui.add_space(12.0);
                        let txt = live_temp
                            .map(|c| format!("{c:.0}°C"))
                            .unwrap_or_else(|| "--°C".to_string());
                        widgets::pill_badge(ui, &txt, Some(ACCENT_QUIET));
                    });
                    ui.add_space(10.0);
                    draw_thermal_legend(ui);
                }
                EffectKind::HardwareNative => {
                    ui.horizontal(|ui| {
                        label_col(ui, "Firmware Mode");
                        let modes: Vec<_> = NativeMode::ALL
                            .iter()
                            .map(|&m| (m, m.label(), None))
                            .collect();
                        if let Some(m) =
                            widgets::segmented_bar(ui, &modes, profile.params.native_mode)
                        {
                            profile.params.native_mode = m;
                            dirty = true;
                        }
                    });
                    ui.add_space(6.0);
                    let mut step_val =
                        ((((profile.params.speed.clamp(0.2, 2.5) - 0.2) / 2.3) * 3.0).round()
                            + 1.0)
                            .clamp(1.0, 4.0);
                    if slider_row_changed(ui, "Speed", &mut step_val, 1.0..=4.0, |v| {
                        format!("{}", v.round() as u8)
                    }) {
                        let n = step_val.round().clamp(1.0, 4.0);
                        profile.params.speed = 0.2 + ((n - 1.0) / 3.0) * 2.3;
                        dirty = true;
                    }
                    if profile.params.native_mode == NativeMode::Wave {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            label_col(ui, "Direction");
                            let cur = if profile.params.wave_direction == WaveDirection::Left {
                                WaveDirection::Left
                            } else {
                                WaveDirection::Right
                            };
                            let dirs = [
                                (WaveDirection::Left, "Left", None),
                                (WaveDirection::Right, "Right", None),
                            ];
                            if let Some(d) = widgets::segmented_bar(ui, &dirs, cur) {
                                profile.params.wave_direction = d;
                                dirty = true;
                            }
                        });
                    }
                    ui.add_space(10.0);
                    draw_zone_color_editor(ui, backend, state, &mut profile, &mut dirty, false);
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(
                            "Sends one HID packet — software engine sleeps (0% CPU).",
                        )
                        .font(theme::sans(11.0))
                        .color(TEXT_MUTED),
                    );
                }
            }

            // Stackable Typing Ripple Overlay row (for all effects except Reactive & HardwareNative)
            if !matches!(
                profile.effect,
                EffectKind::Reactive | EffectKind::HardwareNative
            ) {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                widgets::setting_row_w(
                    ui,
                    "Add Keypress Glow on Top",
                    "Softly blooms over the active effect when typing",
                    64.0,
                    |ui| {
                        if widgets::toggle_switch(ui, &mut profile.params.overlay_enabled).changed()
                        {
                            dirty = true;
                        }
                    },
                );
                if profile.params.overlay_enabled {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let opts = [
                            (true, "White Flash", None),
                            (false, "Accent", None),
                        ];
                        if let Some(wf) =
                            widgets::segmented_bar(ui, &opts, profile.params.overlay_white_flash)
                        {
                            profile.params.overlay_white_flash = wf;
                            dirty = true;
                        }
                        if !profile.params.overlay_white_flash {
                            ui.add_space(8.0);
                            const ACCENTS: [RgbColor; 8] = [
                                RgbColor::new(0xFF, 0xFF, 0xFF),
                                RgbColor::new(0x7D, 0xD3, 0xFC),
                                RgbColor::new(0x22, 0xD3, 0xEE),
                                RgbColor::new(0x8B, 0x5C, 0xF6),
                                RgbColor::new(0xDC, 0x14, 0x3C),
                                RgbColor::new(0xFF, 0xB0, 0x00),
                                RgbColor::new(0x10, 0xB9, 0x81),
                                RgbColor::new(0xFF, 0x2B, 0xD6),
                            ];
                            for &ac in &ACCENTS {
                                let selected = profile.params.overlay_color == ac;
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                ui.painter().rect_filled(
                                    r,
                                    CornerRadius::same(3),
                                    Color32::from_rgb(ac.r, ac.g, ac.b),
                                );
                                ui.painter().rect_stroke(
                                    r,
                                    CornerRadius::same(3),
                                    Stroke::new(
                                        if selected { 1.8 } else { 1.0 },
                                        if selected {
                                            Color32::WHITE
                                        } else {
                                            BORDER_HAIRLINE
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                if resp.clicked() {
                                    profile.params.overlay_color = ac;
                                    dirty = true;
                                }
                            }
                        }
                    });
                }
            }
        });
    }

    if dirty {
        // Optimistic immediate UI update (zero round-trip lag while scrubbing sliders)
        backend.lighting_store.update_slot(profile.clone());
        backend.send(BackendCmd::SaveLightingProfile(profile.clone()));
    }

    ui.add_space(12.0);

    // Clean Expandable Events & Automations Drawer (Collapsed by Default)
    draw_events_and_automations_drawer(ui, backend);
}

fn load_preset_into_active_slot(
    backend: &mut BackendClient,
    state: &mut LightingUiState,
    active_profile: &LightingProfile,
    is_off: bool,
    mut loaded: LightingProfile,
) {
    let target_id = if is_off {
        "slot-1".to_string()
    } else {
        active_profile.id.clone()
    };
    let target_name = backend
        .lighting_store
        .profiles
        .iter()
        .find(|p| p.id == target_id)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "Slot 1".to_string());
    let preset_label = loaded.name.clone();
    loaded.id = target_id.clone();
    loaded.name = target_name.clone();
    if is_off {
        backend.lighting_store.set_active(&target_id);
        backend.send(BackendCmd::SelectLightingProfile(target_id));
    }
    backend.lighting_store.update_slot(loaded.clone());
    backend.send(BackendCmd::SaveLightingProfile(loaded));
    state.preset_status = Some((format!("Loaded '{preset_label}' into {target_name}"), true));
}

fn draw_presets_panel(
    ui: &mut egui::Ui,
    backend: &mut BackendClient,
    state: &mut LightingUiState,
    active_profile: &LightingProfile,
    is_off: bool,
) {
    theme::card(ui, None, |ui| {
        theme::section_label(ui, "BUILT-IN PRESETS");
        ui.add_space(4.0);
        let builtins = builtin_presets();
        let built_opts: Vec<(Option<usize>, &str, &str)> = builtins
            .iter()
            .enumerate()
            .map(|(i, p)| (Some(i), p.name.as_str(), ""))
            .collect();
        if let Some(Some(idx)) = widgets::pill_grid(ui, &built_opts, None, 5) {
            load_preset_into_active_slot(
                backend,
                state,
                active_profile,
                is_off,
                builtins[idx].clone(),
            );
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        theme::section_label(ui, "YOUR PRESETS");
        ui.add_space(4.0);

        let mut user_presets = backend.lighting_store.user_presets.clone();
        let mut presets_changed = false;

        if user_presets.is_empty() {
            ui.label(
                egui::RichText::new("No custom presets saved yet.")
                    .font(theme::sans(11.5))
                    .color(TEXT_MUTED),
            );
        } else {
            let mut delete_idx: Option<usize> = None;
            let mut load_preset: Option<LightingProfile> = None;
            for (idx, preset) in user_presets.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let is_renaming = state.rename_id.as_deref() == Some(preset.id.as_str());
                    if is_renaming {
                        ui.add(
                            egui::TextEdit::singleline(&mut state.rename_buf)
                                .desired_width(180.0)
                                .font(theme::sans(12.0)),
                        );
                        if ui.small_button("OK").clicked() {
                            let trimmed = state.rename_buf.trim();
                            if !trimmed.is_empty() {
                                preset.name = trimmed.to_string();
                                presets_changed = true;
                            }
                            state.rename_id = None;
                        }
                        if ui.small_button("Cancel").clicked() {
                            state.rename_id = None;
                        }
                    } else {
                        let name_w = (ui.available_width() - 220.0).max(120.0);
                        ui.add_sized(
                            [name_w, 20.0],
                            egui::Label::new(
                                egui::RichText::new(&preset.name)
                                    .font(theme::sans(12.0))
                                    .color(TEXT_PRIMARY),
                            )
                            .truncate(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Delete").clicked() {
                                delete_idx = Some(idx);
                            }
                            if ui.small_button("Rename").clicked() {
                                state.rename_id = Some(preset.id.clone());
                                state.rename_buf = preset.name.clone();
                            }
                            if ui.small_button("Load").clicked() {
                                load_preset = Some(preset.clone());
                            }
                            widgets::pill_badge(ui, preset.effect.label(), None);
                        });
                    }
                });
            }
            if let Some(idx) = delete_idx {
                let removed = user_presets.remove(idx);
                presets_changed = true;
                state.preset_status = Some((format!("Deleted preset '{}'", removed.name), true));
            }
            if let Some(loaded) = load_preset {
                load_preset_into_active_slot(backend, state, active_profile, is_off, loaded);
            }
        }

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.preset_name_buf)
                    .hint_text("Save current as preset...")
                    .desired_width(210.0)
                    .font(theme::sans(12.0)),
            );
            let can_save = !is_off && !state.preset_name_buf.trim().is_empty();
            if ui
                .add_enabled(can_save, egui::Button::new("Save Preset"))
                .clicked()
            {
                let mut saved = active_profile.clone();
                let name = state.preset_name_buf.trim().to_string();
                saved.id = format!("user-{}", chrono::Utc::now().timestamp_millis());
                saved.name = name.clone();
                user_presets.push(saved);
                state.preset_name_buf.clear();
                presets_changed = true;
                state.preset_status = Some((format!("Saved preset '{name}'"), true));
            }

            ui.add_space(10.0);
            if ui.small_button("Export JSON").clicked() {
                match serde_json::to_string_pretty(&user_presets) {
                    Ok(json) => {
                        ui.ctx().copy_text(json.clone());
                        let mut file_note = String::new();
                        if let Some(appdata) = std::env::var_os("APPDATA") {
                            let dir = PathBuf::from(appdata).join("Kestrel");
                            let _ = std::fs::create_dir_all(&dir);
                            let path = dir.join("lighting_presets_export.json");
                            if std::fs::write(&path, &json).is_ok() {
                                file_note = format!(" + {}", path.display());
                            }
                        }
                        state.preset_status = Some((
                            format!("Exported {} preset(s) to clipboard{file_note}", user_presets.len()),
                            true,
                        ));
                    }
                    Err(e) => {
                        state.preset_status = Some((format!("Export failed: {e}"), false));
                    }
                }
            }
            if ui.small_button("Import JSON").clicked() {
                state.import_open = !state.import_open;
            }
        });

        if state.import_open {
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut state.import_buf)
                    .desired_rows(6)
                    .desired_width(ui.available_width())
                    .font(theme::mono(11.0))
                    .hint_text("Paste exported preset JSON array or single preset JSON..."),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.small_button("Import").clicked() {
                    const MAX_IMPORT_BYTES: usize = 256 * 1024;
                    const MAX_USER_PRESETS: usize = 50;
                    if state.import_buf.len() > MAX_IMPORT_BYTES {
                        state.preset_status = Some((
                            "Import rejected: JSON exceeds 256 KB limit".to_string(),
                            false,
                        ));
                    } else {
                        let parsed = serde_json::from_str::<Vec<LightingProfile>>(&state.import_buf)
                            .or_else(|_| {
                                serde_json::from_str::<LightingProfile>(&state.import_buf)
                                    .map(|single| vec![single])
                            });
                        match parsed {
                            Ok(mut items) => {
                                let remaining = MAX_USER_PRESETS.saturating_sub(user_presets.len());
                                items.truncate(remaining);
                                let now_ms = chrono::Utc::now().timestamp_millis();
                                let count = items.len();
                                for (i, item) in items.iter_mut().enumerate() {
                                    let collides = !item.id.starts_with("user-")
                                        || user_presets.iter().any(|p| p.id == item.id);
                                    if collides {
                                        item.id = format!("user-{}-{}", now_ms, i);
                                    }
                                    let clean_name: String = item
                                        .name
                                        .trim()
                                        .chars()
                                        .filter(|c| !c.is_control())
                                        .take(64)
                                        .collect();
                                    item.name = if clean_name.is_empty() {
                                        format!("Imported {}", i + 1)
                                    } else {
                                        clean_name
                                    };
                                    sanitize_imported_profile(item);
                                }
                                user_presets.extend(items);
                                presets_changed = true;
                                state.import_buf.clear();
                                state.import_open = false;
                                state.preset_status =
                                    Some((format!("Imported {count} preset(s)"), true));
                            }
                            Err(e) => {
                                state.preset_status = Some((format!("Invalid JSON: {e}"), false));
                            }
                        }
                    }
                }
                if ui.small_button("Close").clicked() {
                    state.import_open = false;
                }
            });
        }

        if let Some((ref msg, ok)) = state.preset_status {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(msg)
                    .font(theme::mono(10.5))
                    .color(if ok { ACCENT_OK } else { ACCENT_PERF }),
            );
        }

        if presets_changed {
            backend.send(BackendCmd::SetUserPresets(user_presets));
        }
    });
}

fn draw_zone_color_editor(
    ui: &mut egui::Ui,
    backend: &mut BackendClient,
    state: &mut LightingUiState,
    profile: &mut LightingProfile,
    dirty: &mut bool,
    show_favorites: bool,
) {
    let is_spectrum_per_key =
        show_favorites && backend.report.device.lighting_tier == KeyboardLightTier::PerKeySpectrum;

    ui.horizontal_wrapped(|ui| {
        let scope_opts = if is_spectrum_per_key {
            [(false, "All Keys", None), (true, "Per-Key", None)]
        } else {
            [(false, "All Zones", None), (true, "Per Zone", None)]
        };
        if let Some(pz) = widgets::segmented_bar(ui, &scope_opts, state.per_zone) {
            state.per_zone = pz;
            if is_spectrum_per_key && pz && state.selected_keys.is_empty() {
                state.active_key_group = Some(KeyGroup::Wasd);
                state.selected_keys = key_indices_for_group(KeyGroup::Wasd);
            }
        }
        if state.per_zone && !is_spectrum_per_key {
            ui.add_space(8.0);
            for (z, &c) in profile.zones.iter().enumerate() {
                let active = state.selected_zone == z;
                let (r, resp) = ui.allocate_exact_size(Vec2::new(54.0, 24.0), Sense::click());
                ui.painter().rect_filled(r, CornerRadius::same(3), BG_ELEVATED);
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(3),
                    Stroke::new(1.0, if active { BORDER_STRONG } else { BORDER_HAIRLINE }),
                    egui::StrokeKind::Inside,
                );
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(r.min.x + 6.0, r.min.y + 6.0),
                        Pos2::new(r.min.x + 17.0, r.max.y - 6.0),
                    ),
                    CornerRadius::same(2),
                    Color32::from_rgb(c.r, c.g, c.b),
                );
                ui.painter().text(
                    Pos2::new(r.min.x + 23.0, r.center().y),
                    Align2::LEFT_CENTER,
                    format!("Z{}", z + 1),
                    theme::mono(10.5),
                    if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                if resp.clicked() {
                    state.selected_zone = z;
                    state.sync_picker(c);
                }
            }
        }
    });

    // Per-Key Spectrum quick-select group chips (`WASD | Arrows | F-Row | Numpad | Modifiers`)
    if is_spectrum_per_key && state.per_zone {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for &grp in KeyGroup::ALL {
                let active = state.active_key_group == Some(grp);
                let font = theme::sans(11.5);
                let galley = ui
                    .painter()
                    .layout_no_wrap(grp.label().to_string(), font.clone(), TEXT_PRIMARY);
                let w = (galley.size().x + 18.0).ceil();
                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(4),
                    if active {
                        BG_HOVER
                    } else if resp.hovered() {
                        BG_ELEVATED
                    } else {
                        BG_INSET
                    },
                );
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(4),
                    Stroke::new(1.0, if active { BORDER_STRONG } else { BORDER_HAIRLINE }),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    grp.label(),
                    font,
                    if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                if resp.clicked() {
                    state.active_key_group = Some(grp);
                    state.selected_keys = key_indices_for_group(grp);
                    if let Some(&first_k) = state.selected_keys.first() {
                        let col = profile
                            .per_key_colors
                            .get(&first_k)
                            .copied()
                            .or_else(|| {
                                wireframe_keys()
                                    .get(first_k as usize)
                                    .map(|s| profile.zones[s.zone])
                            })
                            .unwrap_or(profile.zones[0]);
                        state.sync_picker(col);
                    }
                }
            }
            if !profile.per_key_colors.is_empty() && ui.small_button("Clear Custom").clicked() {
                profile.per_key_colors.clear();
                *dirty = true;
            }
        });
        ui.add_space(2.0);
        let sel_desc = if let Some(grp) = state.active_key_group {
            format!(
                "{} keys selected ({}) — click any key on preview or Shift+Click to multi-select",
                state.selected_keys.len(),
                grp.label()
            )
        } else {
            format!(
                "{} key(s) selected — click any key on preview or Shift+Click to multi-select",
                state.selected_keys.len()
            )
        };
        ui.label(
            egui::RichText::new(sel_desc)
                .font(theme::sans(10.5))
                .color(TEXT_MUTED),
        );
    }

    ui.add_space(10.0);
    let mut c = if is_spectrum_per_key && state.per_zone {
        state
            .selected_keys
            .first()
            .and_then(|k| {
                profile.per_key_colors.get(k).copied().or_else(|| {
                    wireframe_keys()
                        .get(*k as usize)
                        .map(|slot| profile.zones[slot.zone])
                })
            })
            .unwrap_or(profile.zones[state.selected_zone])
    } else {
        profile.zones[state.selected_zone]
    };

    if compact_color_picker(ui, state, &mut c) {
        if is_spectrum_per_key && state.per_zone {
            for &k in &state.selected_keys {
                profile.per_key_colors.insert(k, c);
            }
        } else if state.per_zone {
            profile.zones[state.selected_zone] = c;
        } else {
            profile.zones = [c; 4];
            profile.per_key_colors.clear();
        }
        profile.params.color_1 = c;
        *dirty = true;
    }

    if show_favorites {
        ui.add_space(8.0);
        let mut favs = backend.lighting_store.favorite_colors.clone();
        let mut favs_changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Favorites")
                    .font(theme::sans(11.0))
                    .color(TEXT_MUTED),
            );
            let mut remove_idx: Option<usize> = None;
            for (idx, &fc) in favs.iter().take(12).enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(3),
                    Color32::from_rgb(fc.r, fc.g, fc.b),
                );
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(3),
                    Stroke::new(
                        1.0,
                        if resp.hovered() {
                            BORDER_STRONG
                        } else {
                            BORDER_HAIRLINE
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
                let resp = resp.on_hover_text(format!("{} (Right-click to remove)", fc.to_hex()));
                if resp.clicked() {
                    if is_spectrum_per_key && state.per_zone {
                        for &k in &state.selected_keys {
                            profile.per_key_colors.insert(k, fc);
                        }
                    } else if state.per_zone {
                        profile.zones[state.selected_zone] = fc;
                    } else {
                        profile.zones = [fc; 4];
                        profile.per_key_colors.clear();
                    }
                    profile.params.color_1 = fc;
                    state.sync_picker(fc);
                    *dirty = true;
                } else if resp.secondary_clicked() {
                    remove_idx = Some(idx);
                }
            }
            if let Some(idx) = remove_idx {
                favs.remove(idx);
                favs_changed = true;
            }
            if ui.small_button("+ Save").clicked() {
                let cur = c;
                if !favs.contains(&cur) {
                    if favs.len() >= 12 {
                        favs.remove(0);
                    }
                    favs.push(cur);
                    favs_changed = true;
                }
            }
        });
        if favs_changed {
            backend.send(BackendCmd::SetFavoriteColors(favs));
        }
    }
}

fn color_source_bar(
    ui: &mut egui::Ui,
    label: &str,
    theme_label: &str,
    single_label: &str,
    single_color: &mut bool,
    dirty: &mut bool,
) {
    ui.horizontal(|ui| {
        label_col(ui, label);
        let opts = [(false, theme_label, None), (true, single_label, None)];
        if let Some(v) = widgets::segmented_bar(ui, &opts, *single_color) {
            *single_color = v;
            *dirty = true;
        }
    });
}

/// Universal 1-click Color Theme chip row (9 curated + Custom 2-Color with single picker).
fn theme_row(ui: &mut egui::Ui, state: &mut LightingUiState, params: &mut EffectParams) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for &th in ColorTheme::ALL {
            let active = params.theme == th;
            let stops = th.stops(params.color_1, params.color_2);
            let dot_count = stops.len().min(3);
            let font = theme::sans(11.5);
            let galley = ui
                .painter()
                .layout_no_wrap(th.label().to_string(), font.clone(), TEXT_PRIMARY);
            let dots_w = (dot_count as f32) * 8.5 + 8.0;
            let w = (dots_w + galley.size().x + 12.0).ceil();
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
            let act_t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.16);
            let hov_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
            let idle_bg = widgets::lerp_color(BG_INSET, BG_HOVER, hov_t);
            let act_bg = widgets::lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov_t);
            let fill = widgets::lerp_color(idle_bg, act_bg, act_t);
            let border = widgets::lerp_color(
                widgets::lerp_color(BORDER_PILL, BORDER_STRONG, hov_t),
                SURFACE_LIGHT,
                act_t,
            );
            let text_col = widgets::lerp_color(
                widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t),
                TEXT_ON_LIGHT,
                act_t,
            );
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(2), fill);
            p.rect_stroke(
                rect,
                CornerRadius::same(2),
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            for (i, &c) in stops.iter().take(3).enumerate() {
                let cx = rect.min.x + 10.0 + i as f32 * 8.5;
                p.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, rect.center().y), Vec2::splat(5.5)),
                    CornerRadius::same(1),
                    Color32::from_rgb(c.r, c.g, c.b),
                );
            }
            p.text(
                Pos2::new(rect.min.x + dots_w + 3.0, rect.center().y),
                Align2::LEFT_CENTER,
                th.label(),
                font,
                text_col,
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() && !active {
                params.theme = th;
                changed = true;
            }
        }
    });

    if params.theme == ColorTheme::Custom {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (idx, lbl, col) in [
                (0usize, "Color 1", params.color_1),
                (1usize, "Color 2", params.color_2),
            ] {
                let active = state.color_slot == idx;
                let (r, resp) = ui.allocate_exact_size(Vec2::new(92.0, 26.0), Sense::click());
                ui.painter().rect_filled(r, CornerRadius::same(4), BG_ELEVATED);
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(4),
                    Stroke::new(1.0, if active { BORDER_STRONG } else { BORDER_HAIRLINE }),
                    egui::StrokeKind::Inside,
                );
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(r.min.x + 7.0, r.min.y + 6.0),
                        Pos2::new(r.min.x + 21.0, r.max.y - 6.0),
                    ),
                    CornerRadius::same(2),
                    Color32::from_rgb(col.r, col.g, col.b),
                );
                ui.painter().text(
                    Pos2::new(r.min.x + 28.0, r.center().y),
                    Align2::LEFT_CENTER,
                    lbl,
                    theme::sans(11.5),
                    if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                if resp.clicked() {
                    state.color_slot = idx;
                    state.sync_picker(col);
                }
            }
        });
        ui.add_space(8.0);
        let target = if state.color_slot == 0 {
            &mut params.color_1
        } else {
            &mut params.color_2
        };
        if compact_color_picker(ui, state, target) {
            changed = true;
        }
    }

    changed
}

fn draw_audio_bars_panel(ui: &mut egui::Ui, bands: [f32; 4], beat: f32, dev_name: &str) {
    let band_color = |i: usize| -> Color32 {
        match i {
            0 => Color32::from_rgb(0xFF, 0xFF, 0xFF),
            1 => Color32::from_rgb(0xE2, 0xE5, 0xEC),
            2 => Color32::from_rgb(0xC2, 0xC7, 0xD2),
            _ => Color32::from_rgb(0x9A, 0xA0, 0xAD),
        }
    };
    draw_audio_bars_colored(ui, bands, beat, dev_name, band_color);
}

fn draw_audio_mini_meter(ui: &mut egui::Ui, backend: &BackendClient, profile: &LightingProfile) {
    let frame = backend.lighting_frame.as_ref();
    let bands = frame.map(|f| f.audio_bands).unwrap_or([0.0; 4]);
    let beat = frame.map(|f| f.audio_beat).unwrap_or(0.0);
    let dev_name = frame
        .map(|f| f.audio_device_name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("System Default");

    let stops = profile
        .params
        .theme
        .stops(profile.params.color_1, profile.params.color_2);
    let band_color = |i: usize| -> Color32 {
        let c = if profile.params.single_color {
            profile.params.color_1
        } else {
            let pos = (i as f32 / 3.0) * (stops.len().saturating_sub(1)) as f32;
            stops[(pos.round() as usize).min(stops.len() - 1)]
        };
        Color32::from_rgb(c.r, c.g, c.b)
    };
    draw_audio_bars_colored(ui, bands, beat, dev_name, band_color);
}

fn draw_audio_bars_colored(
    ui: &mut egui::Ui,
    bands: [f32; 4],
    beat: f32,
    dev_name: &str,
    band_color: impl Fn(usize) -> Color32,
) {

    let avail_w = ui.available_width().max(320.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 64.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0x0D, 0x0E, 0x11));
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    // Left section: 4 segmented LED-style live frequency bars
    let labels = ["Sub-Bass", "Bass", "Vocals", "Treble"];
    let bars_w = (avail_w * 0.62).max(200.0);
    let slot_w = (bars_w - 20.0) / 4.0;
    let bar_top = rect.min.y + 8.0;
    let bar_bot = rect.max.y - 18.0;
    let bar_max_h = (bar_bot - bar_top).max(12.0);
    let seg_count = 7usize;
    let seg_gap = 1.5_f32;
    let seg_h = ((bar_max_h - seg_gap * (seg_count - 1) as f32) / seg_count as f32).max(2.0);

    for (i, &lbl) in labels.iter().enumerate() {
        let bx0 = rect.min.x + 10.0 + i as f32 * slot_w + 5.0;
        let bx1 = rect.min.x + 10.0 + (i + 1) as f32 * slot_w - 5.0;
        let lvl = bands[i].clamp(0.0, 1.0);
        let lit = (lvl * seg_count as f32).ceil() as usize;
        let bcol = band_color(i);

        for s in 0..seg_count {
            let sy1 = bar_bot - s as f32 * (seg_h + seg_gap);
            let sy0 = sy1 - seg_h;
            let srect = Rect::from_min_max(Pos2::new(bx0, sy0), Pos2::new(bx1, sy1));
            let col = if s < lit && lvl > 0.02 {
                bcol
            } else {
                BG_ELEVATED
            };
            p.rect_filled(srect, CornerRadius::same(1), col);
        }

        p.text(
            Pos2::new((bx0 + bx1) * 0.5, rect.max.y - 9.0),
            Align2::CENTER_CENTER,
            lbl,
            theme::mono(9.5),
            TEXT_SECONDARY,
        );
    }

    // Right section: live Beat indicator + Bound audio device name
    let info_x = rect.min.x + bars_w + 10.0;
    let info_w = (rect.max.x - info_x - 10.0).max(80.0);
    let beat_alpha = ((0.20 + 0.80 * beat.clamp(0.0, 1.0)) * 255.0).round() as u8;
    p.circle_filled(
        Pos2::new(info_x + 5.0, rect.min.y + 18.0),
        4.5,
        Color32::from_rgba_unmultiplied(0x22, 0xC5, 0x5E, beat_alpha),
    );
    p.text(
        Pos2::new(info_x + 15.0, rect.min.y + 18.0),
        Align2::LEFT_CENTER,
        if beat > 0.35 { "Beat Trigger" } else { "Audio Live" },
        theme::mono(10.5),
        if beat > 0.35 { TEXT_PRIMARY } else { TEXT_SECONDARY },
    );

    let bound_rect = Rect::from_min_max(
        Pos2::new(info_x, rect.min.y + 30.0),
        Pos2::new(info_x + info_w, rect.max.y - 6.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(bound_rect), |ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(format!("Bound: {dev_name}"))
                    .font(theme::sans(10.5))
                    .color(TEXT_MUTED),
            )
            .truncate(),
        );
    });
}

fn draw_thermal_legend(ui: &mut egui::Ui) {
    let avail_w = ui.available_width().max(260.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 34.0), Sense::hover());
    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 2.0),
        Pos2::new(rect.max.x, rect.min.y + 14.0),
    );
    let stops = [
        (0.0, Color32::from_rgb(0x1D, 0x4E, 0xD8)),
        (0.35, Color32::from_rgb(0xBF, 0xE9, 0xFF)),
        (0.68, Color32::from_rgb(0xFF, 0xB0, 0x00)),
        (1.0, Color32::from_rgb(0xDC, 0x14, 0x3C)),
    ];
    let mut mesh = Mesh::default();
    for (i, &(t, col)) in stops.iter().enumerate() {
        let x = egui::lerp(bar.x_range(), t);
        let idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(Pos2::new(x, bar.min.y), col);
        mesh.colored_vertex(Pos2::new(x, bar.max.y), col);
        if i > 0 {
            mesh.add_triangle(idx - 2, idx - 1, idx);
            mesh.add_triangle(idx - 1, idx + 1, idx);
        }
    }
    let p = ui.painter();
    p.add(mesh);
    p.rect_stroke(
        bar,
        CornerRadius::same(2),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );
    let ticks = [
        (0.0, "<50°C", Align2::LEFT_CENTER),
        (0.35, "65°C", Align2::CENTER_CENTER),
        (0.68, "78°C", Align2::CENTER_CENTER),
        (1.0, "≥88°C", Align2::RIGHT_CENTER),
    ];
    for &(t, lbl, align) in &ticks {
        let x = egui::lerp(bar.x_range(), t);
        p.text(
            Pos2::new(x, rect.max.y - 8.0),
            align,
            lbl,
            theme::mono(10.0),
            TEXT_SECONDARY,
        );
    }
}

fn draw_events_and_automations_drawer(ui: &mut egui::Ui, backend: &mut BackendClient) {
    theme::card(ui, None, |ui| {
        egui::CollapsingHeader::new(
            egui::RichText::new("Events & Automations")
                .font(theme::sans(12.5))
                .color(TEXT_PRIMARY),
        )
        .default_open(false)
        .show(ui, |ui| {
            let mut settings = backend.lighting_store.settings.clone();
            let mut s_dirty = false;

            ui.add_space(6.0);
            theme::section_label(ui, "EVENT ANIMATIONS");
            ui.add_space(4.0);

            event_toggle_row(
                ui,
                "AC Charger Plug-In Wave",
                "Luminous left-to-right wave when connecting AC power",
                &mut settings.events.ac_plug_in,
                SystemEventOverlayKind::AcPlugIn,
                backend,
                &mut s_dirty,
            );
            event_toggle_row(
                ui,
                "AC Charger Unplug Wave",
                "Receding right-to-left wave when disconnecting AC power",
                &mut settings.events.ac_unplug,
                SystemEventOverlayKind::AcUnplug,
                backend,
                &mut s_dirty,
            );
            event_toggle_row(
                ui,
                "Fn + Q Thermal Mode Pulse",
                "Center-out ripple in the active thermal mode accent color",
                &mut settings.events.fn_q_pulse,
                SystemEventOverlayKind::FnQMode,
                backend,
                &mut s_dirty,
            );
            event_toggle_row(
                ui,
                "Volume / Brightness Bar",
                "Brief 900ms horizontal level bar when volume or screen brightness changes",
                &mut settings.events.level_preview,
                SystemEventOverlayKind::LevelPreview,
                backend,
                &mut s_dirty,
            );

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            theme::section_label(ui, "SMART AUTOMATIONS");
            ui.add_space(4.0);

            let current_idle = if !settings.events.idle_dim_enabled {
                0u8
            } else {
                match settings.events.idle_timeout_min {
                    1 => 1,
                    3 => 3,
                    5 => 5,
                    _ => 10,
                }
            };
            widgets::setting_row_w(
                ui,
                "Auto-Dim After Idle",
                "Fade keyboard lighting out during inactivity and wake on input",
                310.0,
                |ui| {
                    let opts = [
                        (0u8, "Off", None),
                        (1u8, "1m", None),
                        (3u8, "3m", None),
                        (5u8, "5m", None),
                        (10u8, "10m", None),
                    ];
                    if let Some(m) = widgets::segmented_bar(ui, &opts, current_idle) {
                        if m == 0 {
                            settings.events.idle_dim_enabled = false;
                        } else {
                            settings.events.idle_dim_enabled = true;
                            settings.events.idle_timeout_min = m;
                        }
                        s_dirty = true;
                    }
                },
            );
            ui.add_space(4.0);

            widgets::setting_row_w(
                ui,
                "Switch Slot on Battery",
                "Automatically switches lighting when unplugging AC and restores on plug-in",
                180.0,
                |ui| {
                    egui::ComboBox::from_id_salt("kestrel_battery_light")
                        .width(160.0)
                        .selected_text(settings.automations.on_battery.label())
                        .show_ui(ui, |ui| {
                            for &act in BatteryLightAction::ALL {
                                if ui
                                    .selectable_value(
                                        &mut settings.automations.on_battery,
                                        act,
                                        act.label(),
                                    )
                                    .changed()
                                {
                                    s_dirty = true;
                                }
                            }
                        });
                },
            );
            ui.add_space(4.0);

            widgets::setting_row_w(
                ui,
                "Sync Lighting with Fn + Q Mode",
                "Optionally switch quick slots when changing thermal modes",
                64.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut settings.automations.sync_fn_q).changed() {
                        s_dirty = true;
                    }
                },
            );
            if settings.automations.sync_fn_q {
                let thermal_tier = backend.report.device.features.thermal_control_tier;
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    fnq_slot_combo(
                        ui,
                        "kestrel_fnq_quiet",
                        thermal_tier.mode_label(hw_core::ThermalMode::Quiet),
                        &mut settings.automations.fn_q_quiet,
                        &mut s_dirty,
                    );
                    fnq_slot_combo(
                        ui,
                        "kestrel_fnq_bal",
                        thermal_tier.mode_label(hw_core::ThermalMode::Balanced),
                        &mut settings.automations.fn_q_balanced,
                        &mut s_dirty,
                    );
                    fnq_slot_combo(
                        ui,
                        "kestrel_fnq_perf",
                        thermal_tier.mode_label(hw_core::ThermalMode::Performance),
                        &mut settings.automations.fn_q_performance,
                        &mut s_dirty,
                    );
                });
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            theme::section_label(ui, "HARDWARE & SYNC");
            ui.add_space(4.0);

            let mut warm = settings.calibration.is_warm_white();
            widgets::setting_row_w(
                ui,
                "Warm-White LED Calibration",
                "Balances strong green/blue laptop LEDs (1.00 / 0.86 / 0.78)",
                64.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut warm).changed() {
                        settings.calibration = if warm {
                            LedCalibration::LENOVO_WARM_WHITE
                        } else {
                            LedCalibration::default()
                        };
                        s_dirty = true;
                    }
                },
            );
            ui.add_space(4.0);

            widgets::setting_row_w(
                ui,
                "Vivid Overdrive Boost",
                "Pushes LED saturation & dynamic contrast harder for maximum 4-Zone / Per-Key punch",
                64.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut settings.overdrive_boost).changed() {
                        s_dirty = true;
                    }
                },
            );
            ui.add_space(4.0);

            let commit_readout = backend
                .lighting_frame
                .as_ref()
                .map(|f| format!("{:.1} ms · {} Hz", f.commit_ms, f.effective_hz))
                .unwrap_or_else(|| "-- ms".to_string());
            let cur_pace = match settings.pace_mode {
                HidPaceMode::AutoPace => HidPaceMode::AutoPace,
                HidPaceMode::Hz15 | HidPaceMode::Hz20 | HidPaceMode::Hz25 | HidPaceMode::Hz30 => {
                    HidPaceMode::Hz30
                }
                HidPaceMode::Hz45 => HidPaceMode::Hz45,
                HidPaceMode::Hz60 => HidPaceMode::Hz60,
            };
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("HID Refresh Rate")
                        .font(theme::sans(12.5))
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(commit_readout)
                            .font(theme::mono(10.5))
                            .color(TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(4.0);
            let opts = [
                (HidPaceMode::AutoPace, "Auto-Pace (60Hz)", None),
                (HidPaceMode::Hz30, "30 Hz", None),
                (HidPaceMode::Hz45, "45 Hz", None),
                (HidPaceMode::Hz60, "60 Hz", None),
            ];
            if let Some(p) = widgets::segmented_bar(ui, &opts, cur_pace) {
                settings.pace_mode = p;
                s_dirty = true;
            }
            ui.add_space(4.0);

            let btn_label = if let Some(dl) = backend.learn_fn_space_until {
                let secs = dl
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs_f32()
                    .ceil() as u32;
                format!("Press Fn+Space ({secs}s)...")
            } else {
                "Detect Fn + Space".to_string()
            };
            widgets::setting_row_w(
                ui,
                "Fn + Space Sync",
                "Binds your laptop's Fn + Space hotkey to cycle Off -> Slot 1 -> 2 -> 3 -> 4",
                290.0,
                |ui| {
                    if ui.small_button("Test Fn + Space Cycle").clicked() {
                        backend.send(BackendCmd::CycleLightingSlot);
                    }
                    if ui.small_button(btn_label).clicked()
                        && backend.learn_fn_space_until.is_none()
                    {
                        backend.send(BackendCmd::StartLearnFnSpace);
                    }
                },
            );

            if s_dirty {
                backend.send(BackendCmd::SetLightingSettings(settings));
            }
        });
    });
}

fn event_toggle_row(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    val: &mut bool,
    kind: SystemEventOverlayKind,
    backend: &BackendClient,
    dirty: &mut bool,
) {
    widgets::setting_row_w(ui, title, desc, 130.0, |ui| {
        if ui.small_button("Test").clicked() {
            backend.send(BackendCmd::TriggerLightingOverlayTest(kind));
        }
        if widgets::toggle_switch(ui, val).changed() {
            *dirty = true;
        }
    });
}

fn fnq_slot_combo(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    value: &mut Option<u8>,
    dirty: &mut bool,
) {
    let slot_label = |v: Option<u8>| -> &'static str {
        match v {
            None => "No change",
            Some(0) => "Off",
            Some(1) => "Slot 1",
            Some(2) => "Slot 2",
            Some(3) => "Slot 3",
            Some(_) => "Slot 4",
        }
    };
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(theme::sans(11.5))
                .color(TEXT_SECONDARY),
        );
        egui::ComboBox::from_id_salt(id_salt)
            .width(100.0)
            .selected_text(slot_label(*value))
            .show_ui(ui, |ui| {
                for opt in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
                    if ui.selectable_value(value, opt, slot_label(opt)).changed() {
                        *dirty = true;
                    }
                }
            });
    });
}

fn draw_wireframe_keyboard(
    ui: &mut egui::Ui,
    backend: &BackendClient,
    state: &mut LightingUiState,
    profile: &LightingProfile,
    clickable: bool,
) {
    let tier = backend.report.device.lighting_tier;
    let is_spectrum_static =
        clickable && tier == KeyboardLightTier::PerKeySpectrum && profile.effect == EffectKind::Static;
    let frame = backend.lighting_frame.as_ref();
    let key_colors = frame.map(|f| f.key_colors.as_slice()).unwrap_or(&[]);
    let strip = frame.map(|f| &f.strip_24);
    let zones = frame.map(|f| f.zones).unwrap_or(profile.zones);
    let desired = Vec2::new(ui.available_width().max(480.0), 176.0);
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(2), BG_INSET);
    // Subtle 4-zone ambient RGB deck glow behind keycaps!
    let is_off_preview = profile.id == "off" || profile.brightness == 0;
    if !is_off_preview {
        let gw = rect.width() / 4.0;
        for (z, &zc) in zones.iter().enumerate() {
            let glow_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + z as f32 * gw + 4.0, rect.min.y + 4.0),
                Pos2::new(rect.min.x + (z + 1) as f32 * gw - 4.0, rect.max.y - 24.0),
            );
            p.rect_filled(
                glow_rect,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(zc.r, zc.g, zc.b, 20),
            );
        }
    }
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    let pad = 12.0;
    let inner = rect.shrink(pad);
    let hover_pos = resp.hover_pos();
    state.hovered_zone = hover_pos.map(|pos| {
        let rel_x = ((pos.x - inner.min.x) / inner.width().max(1.0)).clamp(0.0, 0.999);
        ((rel_x * 4.0).floor() as usize).min(3)
    });

    let keys = wireframe_keys();
    let keys_h = (inner.height() - 26.0).max(60.0);
    let row_h = keys_h / WIREFRAME_ROWS.len() as f32;
    let click_pos = if clickable && resp.clicked() {
        resp.interact_pointer_pos()
    } else {
        None
    };
    let shift_held = ui.input(|i| i.modifiers.shift);
    let mut clicked_key: Option<u8> = None;

    let mut key_idx = 0usize;
    for (r_idx, &count) in WIREFRAME_ROWS.iter().enumerate() {
        let key_w = (inner.width() - (count as f32 - 1.0) * 3.0) / count as f32;
        let y = inner.min.y + r_idx as f32 * row_h;
        for c_idx in 0..count {
            let x = inner.min.x + c_idx as f32 * (key_w + 3.0);
            let krect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(key_w, row_h - 3.0));
            let nx = ((c_idx as f32 + 0.5) / count as f32).clamp(0.0, 1.0);
            let col = if let Some(&kc) = key_colors.get(key_idx) {
                kc
            } else if let Some(s24) = strip.filter(|s| !s.is_empty()) {
                let idx = (nx * (s24.len() - 1) as f32).round() as usize;
                s24[idx.min(s24.len() - 1)]
            } else {
                let z = (nx * 4.0).floor().min(3.0) as usize;
                zones[z]
            };

            let key_u8 = key_idx as u8;
            let key_selected =
                is_spectrum_static && state.per_zone && state.selected_keys.contains(&key_u8);
            let key_hovered = is_spectrum_static && hover_pos.is_some_and(|hp| krect.contains(hp));

            let fill = Color32::from_rgb(
                (18.0 * 0.14 + col.r as f32 * 0.86).round().clamp(0.0, 255.0) as u8,
                (21.0 * 0.14 + col.g as f32 * 0.86).round().clamp(0.0, 255.0) as u8,
                (28.0 * 0.14 + col.b as f32 * 0.86).round().clamp(0.0, 255.0) as u8,
            );
            p.rect_filled(krect, CornerRadius::same(3), fill);
            if key_selected {
                p.rect_stroke(
                    krect,
                    CornerRadius::same(3),
                    Stroke::new(1.5, Color32::WHITE),
                    egui::StrokeKind::Inside,
                );
            } else if key_hovered {
                p.rect_stroke(
                    krect,
                    CornerRadius::same(3),
                    Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 190)),
                    egui::StrokeKind::Inside,
                );
            }

            if is_spectrum_static && (key_selected || key_hovered) {
                if let Some(slot) = keys.get(key_idx) {
                    let lum = 0.2126 * fill.r() as f32
                        + 0.7152 * fill.g() as f32
                        + 0.0722 * fill.b() as f32;
                    let lbl_col = if lum > 150.0 {
                        Color32::from_rgb(12, 14, 18)
                    } else {
                        Color32::WHITE
                    };
                    p.text(
                        krect.center(),
                        Align2::CENTER_CENTER,
                        slot.label,
                        theme::mono(8.5),
                        lbl_col,
                    );
                }
            }

            if let Some(cp) = click_pos {
                if krect.contains(cp) {
                    clicked_key = Some(key_u8);
                }
            }
            key_idx += 1;
        }
    }

    // Crisp Zone 1–4 indicator bars + labels underneath
    let bar_y = rect.max.y - 22.0;
    let zone_w = inner.width() / 4.0;
    let is_static_like = matches!(
        profile.effect,
        EffectKind::Static | EffectKind::HardwareNative
    );
    for (z, &zc) in zones.iter().enumerate() {
        let zx0 = inner.min.x + z as f32 * zone_w + 3.0;
        let zx1 = inner.min.x + (z + 1) as f32 * zone_w - 3.0;
        let highlight = clickable
            && !is_spectrum_static
            && is_static_like
            && (state.hovered_zone == Some(z) || (state.per_zone && state.selected_zone == z));
        let bar_h = if highlight { 4.0 } else { 2.0 };
        p.rect_filled(
            Rect::from_min_max(Pos2::new(zx0, bar_y - bar_h), Pos2::new(zx1, bar_y)),
            CornerRadius::same(1),
            Color32::from_rgb(zc.r, zc.g, zc.b),
        );
        p.text(
            Pos2::new((zx0 + zx1) * 0.5, rect.max.y - 9.0),
            Align2::CENTER_CENTER,
            format!("Zone {}", z + 1),
            theme::mono(9.5),
            if highlight { TEXT_PRIMARY } else { TEXT_MUTED },
        );
    }

    if let Some(pos) = click_pos {
        if is_spectrum_static {
            if let Some(k) = clicked_key {
                state.per_zone = true;
                state.active_key_group = None;
                if shift_held {
                    if let Some(idx) = state.selected_keys.iter().position(|&x| x == k) {
                        if state.selected_keys.len() > 1 {
                            state.selected_keys.remove(idx);
                        }
                    } else {
                        state.selected_keys.push(k);
                    }
                } else {
                    state.selected_keys = vec![k];
                }
                let col = profile
                    .per_key_colors
                    .get(&k)
                    .copied()
                    .or_else(|| keys.get(k as usize).map(|s| profile.zones[s.zone]))
                    .unwrap_or(profile.zones[0]);
                state.sync_picker(col);
            }
        } else {
            let rel_x = ((pos.x - inner.min.x) / inner.width().max(1.0)).clamp(0.0, 0.999);
            let z = ((rel_x * 4.0).floor() as usize).min(3);
            state.per_zone = true;
            state.selected_zone = z;
            state.sync_picker(profile.zones[z]);
        }
    }
}

/// Clean compact 24-bit picker: 2D SV square + Hue bar + HEX input.
fn compact_color_picker(
    ui: &mut egui::Ui,
    state: &mut LightingUiState,
    color: &mut RgbColor,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let sv_size = 120.0;
        let (sv_rect, sv_resp) =
            ui.allocate_exact_size(Vec2::new(sv_size, sv_size), Sense::click_and_drag());
        let pure = RgbColor::from_hsv(state.picker_h, 1.0, 1.0);
        let mut mesh = Mesh::default();
        mesh.colored_vertex(sv_rect.min, Color32::WHITE);
        mesh.colored_vertex(
            Pos2::new(sv_rect.max.x, sv_rect.min.y),
            Color32::from_rgb(pure.r, pure.g, pure.b),
        );
        mesh.colored_vertex(sv_rect.max, Color32::BLACK);
        mesh.colored_vertex(Pos2::new(sv_rect.min.x, sv_rect.max.y), Color32::BLACK);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(mesh);
        ui.painter().rect_stroke(
            sv_rect,
            CornerRadius::same(2),
            Stroke::new(1.0, BORDER_HAIRLINE),
            egui::StrokeKind::Inside,
        );
        let cx = sv_rect.min.x + state.picker_s * sv_rect.width();
        let cy = sv_rect.min.y + (1.0 - state.picker_v) * sv_rect.height();
        ui.painter()
            .circle_stroke(Pos2::new(cx, cy), 5.5, Stroke::new(1.6, Color32::BLACK));
        ui.painter()
            .circle_stroke(Pos2::new(cx, cy), 4.5, Stroke::new(1.3, Color32::WHITE));
        if sv_resp.clicked() || sv_resp.dragged() {
            if let Some(ptr) = sv_resp.interact_pointer_pos() {
                state.picker_s =
                    ((ptr.x - sv_rect.min.x) / sv_rect.width().max(1.0)).clamp(0.0, 1.0);
                state.picker_v =
                    (1.0 - (ptr.y - sv_rect.min.y) / sv_rect.height().max(1.0)).clamp(0.0, 1.0);
                *color = RgbColor::from_hsv(state.picker_h, state.picker_s, state.picker_v);
                state.hex_buf = color.to_hex();
                changed = true;
            }
        }

        let (hue_rect, hue_resp) =
            ui.allocate_exact_size(Vec2::new(18.0, sv_size), Sense::click_and_drag());
        let stops = [
            (0.0, Color32::from_rgb(255, 0, 0)),
            (1.0 / 6.0, Color32::from_rgb(255, 255, 0)),
            (2.0 / 6.0, Color32::from_rgb(0, 255, 0)),
            (3.0 / 6.0, Color32::from_rgb(0, 255, 255)),
            (4.0 / 6.0, Color32::from_rgb(0, 0, 255)),
            (5.0 / 6.0, Color32::from_rgb(255, 0, 255)),
            (1.0, Color32::from_rgb(255, 0, 0)),
        ];
        let mut hmesh = Mesh::default();
        for (i, &(t, col)) in stops.iter().enumerate() {
            let y = hue_rect.min.y + t * hue_rect.height();
            let idx = hmesh.vertices.len() as u32;
            hmesh.colored_vertex(Pos2::new(hue_rect.min.x, y), col);
            hmesh.colored_vertex(Pos2::new(hue_rect.max.x, y), col);
            if i > 0 {
                hmesh.add_triangle(idx - 2, idx - 1, idx);
                hmesh.add_triangle(idx - 1, idx + 1, idx);
            }
        }
        ui.painter().add(hmesh);
        ui.painter().rect_stroke(
            hue_rect,
            CornerRadius::same(2),
            Stroke::new(1.0, BORDER_HAIRLINE),
            egui::StrokeKind::Inside,
        );
        let hy = hue_rect.min.y + (state.picker_h / 360.0) * hue_rect.height();
        ui.painter().rect_stroke(
            Rect::from_center_size(Pos2::new(hue_rect.center().x, hy), Vec2::new(22.0, 4.0)),
            CornerRadius::same(1),
            Stroke::new(1.5, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
        if hue_resp.clicked() || hue_resp.dragged() {
            if let Some(ptr) = hue_resp.interact_pointer_pos() {
                state.picker_h = (((ptr.y - hue_rect.min.y) / hue_rect.height().max(1.0))
                    .clamp(0.0, 1.0)
                    * 360.0)
                    .clamp(0.0, 359.9);
                *color = RgbColor::from_hsv(state.picker_h, state.picker_s, state.picker_v);
                state.hex_buf = color.to_hex();
                changed = true;
            }
        }

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let (sw, _) = ui.allocate_exact_size(Vec2::new(56.0, 24.0), Sense::hover());
            ui.painter().rect_filled(
                sw,
                CornerRadius::same(4),
                Color32::from_rgb(color.r, color.g, color.b),
            );
            ui.painter().rect_stroke(
                sw,
                CornerRadius::same(4),
                Stroke::new(1.0, BORDER_STRONG),
                egui::StrokeKind::Inside,
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("HEX")
                        .font(theme::sans(10.5))
                        .color(TEXT_MUTED),
                );
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.hex_buf)
                        .desired_width(78.0)
                        .font(theme::mono(11.5)),
                );
                if te.changed() {
                    if let Some(c) = RgbColor::from_hex(&state.hex_buf) {
                        *color = c;
                        let (h, s, v) = c.to_hsv();
                        if s > 0.01 {
                            state.picker_h = h;
                        }
                        state.picker_s = s;
                        state.picker_v = v;
                        changed = true;
                    }
                }
            });
            ui.label(
                egui::RichText::new(format!("RGB  {} / {} / {}", color.r, color.g, color.b))
                    .font(theme::mono(10.5))
                    .color(TEXT_SECONDARY),
            );
            let active_badge = if changed { ACCENT_OK } else { TEXT_MUTED };
            ui.label(
                egui::RichText::new("Auto-saved to active slot")
                    .font(theme::sans(10.0))
                    .color(active_badge),
            );
        });
    });
    changed
}

fn label_col(ui: &mut egui::Ui, text: &str) {
    ui.add_sized(
        [120.0, 20.0],
        egui::Label::new(
            egui::RichText::new(text)
                .font(theme::sans(12.0))
                .color(TEXT_SECONDARY),
        )
        .truncate(),
    );
}

fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    fmt: impl FnOnce(f32) -> String,
    dirty: &mut bool,
) {
    if slider_row_changed(ui, label, val, range, fmt) {
        *dirty = true;
    }
}

fn slider_row_changed(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    fmt: impl FnOnce(f32) -> String,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        label_col(ui, label);
        if widgets::hairline_slider_f32(ui, val, range, 220.0, ACCENT_QUIET).changed() {
            changed = true;
        }
        let readout = fmt(*val);
        ui.label(
            egui::RichText::new(readout)
                .font(theme::mono(11.5))
                .color(TEXT_PRIMARY),
        );
    });
    changed
}

fn clamp_finite(v: &mut f32, min: f32, max: f32, default: f32) {
    if !v.is_finite() {
        *v = default;
    } else {
        *v = v.clamp(min, max);
    }
}

fn sanitize_imported_profile(p: &mut LightingProfile) {
    p.brightness = p.brightness.min(100);
    if p.per_key_colors.len() > 128 {
        let keys_to_keep: Vec<u8> = p.per_key_colors.keys().copied().take(128).collect();
        p.per_key_colors.retain(|k, _| keys_to_keep.contains(k));
    }
    let pr = &mut p.params;
    clamp_finite(&mut pr.speed, 0.1, 4.0, 1.0);
    clamp_finite(&mut pr.breathe_floor, 0.0, 0.8, 0.08);
    clamp_finite(&mut pr.wave_spread, 0.2, 3.0, 1.0);
    clamp_finite(&mut pr.screen_vibrance, 0.5, 2.5, 1.5);
    pr.screen_smoothness_ms = pr.screen_smoothness_ms.clamp(20, 600);
    clamp_finite(&mut pr.screen_floor, 0.0, 0.5, 0.0);
    clamp_finite(&mut pr.screen_black_threshold, 0.0, 0.25, 0.08);
    clamp_finite(&mut pr.screen_gamma, 1.0, 3.0, 1.8);
    clamp_finite(&mut pr.screen_red_gain, 0.40, 1.20, 1.0);
    clamp_finite(&mut pr.screen_green_gain, 0.40, 1.20, 0.90);
    clamp_finite(&mut pr.screen_blue_gain, 0.40, 1.20, 0.82);
    clamp_finite(&mut pr.screen_temperature, -1.0, 1.0, 0.0);
    clamp_finite(&mut pr.music_sensitivity, 0.2, 3.0, 1.0);
    pr.music_smoothness_ms = pr.music_smoothness_ms.clamp(40, 400);
    clamp_finite(&mut pr.music_idle_floor, 0.0, 0.5, 0.08);
    clamp_finite(&mut pr.music_bleed, 0.0, 0.5, 0.08);
    pr.reactive_fade_ms = pr.reactive_fade_ms.clamp(60, 2000);
    clamp_finite(&mut pr.reactive_base_glow, 0.0, 0.6, 0.10);
    clamp_finite(&mut pr.aurora_contrast, 0.5, 2.5, 1.2);
    clamp_finite(&mut pr.comet_tail, 0.1, 0.9, 0.35);
    clamp_finite(&mut pr.comet_bg_dim, 0.0, 0.4, 0.05);
    clamp_finite(&mut pr.fire_intensity, 0.2, 2.5, 1.0);
    clamp_finite(&mut pr.star_density, 0.1, 1.0, 0.5);
}
