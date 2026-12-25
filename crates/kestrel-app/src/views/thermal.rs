//! Thermal & Fans — Sculpted Matte Bento view:
//! - Live Thermal Profile selection sits persistently in the right-column Stacked Deck
//! - Center Hero Card features live RPM/temp bar, dynamic Fan Mode capsules, precision
//!   10-point oscilloscope fan curve editor with safety zone, and chalk Star Apply button
//! - Secondary Bento Card houses Hysteresis & Ramp Smoothing tuning.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use hw_core::{
    FanChannel, FanCurve, FanCurvePoint, FanMode, DEFAULT_HYSTERESIS_C, MAX_CURVE_TEMP_C,
    MIN_CURVE_TEMP_C,
};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, ACCENT_QUIET, BG_ELEVATED, BG_INSET,
    BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::views::overview::fmt_thousands;
use crate::widgets;

pub struct ThermalUiState {
    pub channel: FanChannel,
    pub draft_cpu: FanCurve,
    pub draft_gpu: FanCurve,
    pub dragging_idx: Option<usize>,
    pub unsaved_changes: bool,
    pub initialized_from_backend: bool,
}

impl Default for ThermalUiState {
    fn default() -> Self {
        Self {
            channel: FanChannel::Cpu,
            draft_cpu: FanCurve::default_cpu(),
            draft_gpu: FanCurve::default_gpu(),
            dragging_idx: None,
            unsaved_changes: false,
            initialized_from_backend: false,
        }
    }
}

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient, state: &mut ThermalUiState) {
    if backend.ready && !state.initialized_from_backend {
        state.draft_cpu = backend.fan_status.cpu_curve.clone();
        state.draft_gpu = backend.fan_status.gpu_curve.clone();
        state.initialized_from_backend = true;
    }

    let features = &backend.report.device.features;
    let tier = features.thermal_control_tier;
    let mode_acc = theme::thermal_accent(backend.active_thermal_mode);

    // Safety Override Alert if active
    if backend.fan_status.safety_override_active {
        egui::Frame::new()
            .fill(Color32::from_rgb(0x28, 0x0E, 0x10))
            .stroke(Stroke::new(1.0, ACCENT_PERF))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::symmetric(14, 8))
            .show(ui, |ui| {
                let reason = backend
                    .fan_status
                    .safety_reason
                    .as_deref()
                    .unwrap_or("Hardware thermal ceiling reached");
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "SAFETY OVERRIDE ACTIVE: {reason} — forcing 100% cooling"
                        ))
                        .font(theme::mono(11.0))
                        .color(ACCENT_PERF),
                    )
                    .wrap(),
                );
            });
        ui.add_space(10.0);
    }

    // 1. Focal Sculpted Hero Card
    theme::hero_card(ui, Some(mode_acc), |ui| {
        theme::bento_header(
            ui,
            "Thermal & Fans",
            &format!("{}  ·  {}", tier.label(), backend.fan_status.tier.label()),
            |ui| {
                let (status_txt, status_col) = if state.unsaved_changes {
                    ("Unsaved Draft", ACCENT_CUSTOM)
                } else {
                    match backend.fan_status.mode {
                        FanMode::BiosAuto => ("BIOS Auto", TEXT_SECONDARY),
                        FanMode::CustomCurve => ("Custom Curve", ACCENT_OK),
                        FanMode::FullSpeed => ("Max Speed", ACCENT_PERF),
                    }
                };
                widgets::pill_badge(ui, status_txt, Some(status_col));
            },
        );
        ui.add_space(10.0);

        // Recessed telemetry stat strip
        egui::Frame::new()
            .fill(BG_INSET)
            .stroke(Stroke::new(1.0, BORDER_HAIRLINE))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                let snap = backend.telemetry.as_ref();
                let cpu_t = snap
                    .and_then(|s| s.cpu_temp_c)
                    .map_or("N/A".to_string(), |v| format!("{v:.0}°C"));
                let cpu_sm = backend
                    .fan_status
                    .cpu_smoothed_temp_c
                    .map_or("--".to_string(), |v| format!("{v:.1}°C"));
                let gpu_t = if snap.is_some_and(|s| s.gpu_sleeping) {
                    "Sleeping".to_string()
                } else {
                    snap.and_then(|s| s.gpu_temp_c)
                        .map_or("N/A".to_string(), |v| format!("{v:.0}°C"))
                };
                let f1 = snap
                    .and_then(|s| s.fan_rpms.first().copied())
                    .map_or("N/A".to_string(), |r| format!("{} RPM", fmt_thousands(r)));
                let f2 = snap
                    .and_then(|s| s.fan_rpms.get(1).copied())
                    .map_or("N/A".to_string(), |r| format!("{} RPM", fmt_thousands(r)));

                let has_second_fan = features.fan_count != 1;
                let col_count = if has_second_fan { 4 } else { 3 };
                ui.columns(col_count, |cols| {
                    kv_block(&mut cols[0], "CPU RAW / AVG", &format!("{cpu_t} / {cpu_sm}"));
                    if features.has_discrete_gpu {
                        kv_block(&mut cols[1], "dGPU TEMP", &gpu_t);
                    } else {
                        kv_block(&mut cols[1], "GRAPHICS", "iGPU Only");
                    }
                    if features.fan_rpm_readable {
                        kv_block(
                            &mut cols[2],
                            if has_second_fan { "FAN 1 RPM" } else { "FAN RPM" },
                            &f1,
                        );
                        if has_second_fan {
                            kv_block(&mut cols[3], "FAN 2 RPM", &f2);
                        }
                    } else {
                        kv_block(
                            &mut cols[2],
                            if has_second_fan { "FAN 1 RPM" } else { "FAN RPM" },
                            "N/A",
                        );
                        if has_second_fan {
                            kv_block(&mut cols[3], "FAN 2 RPM", "N/A");
                        }
                    }
                });
            });

        if !backend.fan_status.curve_editable && !backend.fan_status.full_speed_supported {
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new("Read-Only Thermal Telemetry")
                    .font(theme::sans(13.0))
                    .color(TEXT_PRIMARY)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "Manual fan control is not exposed by Lenovo WMI or EnergyDrv on this chassis. Fans remain safely under BIOS automatic regulation.",
                    )
                    .font(theme::sans(12.0))
                    .color(TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "For ThinkPad or non-WMI EC models, install the signed PawnIO driver (never WinRing0) and place LpcACPIEC.bin in /profiles/ to unlock EC fan register 0x2F control.",
                    )
                    .font(theme::mono(10.5))
                    .color(TEXT_MUTED),
                )
                .wrap(),
            );
            return;
        }

        ui.add_space(12.0);

        // Dynamic Fan Mode capsules
        let mut mode_opts = vec![(FanMode::BiosAuto, "BIOS Auto", None)];
        if backend.fan_status.curve_editable {
            mode_opts.push((FanMode::CustomCurve, "Custom Curve", Some(ACCENT_CUSTOM)));
        }
        if backend.fan_status.full_speed_supported {
            mode_opts.push((FanMode::FullSpeed, "Max Fan Speed", Some(ACCENT_PERF)));
        }
        if let Some(m) = widgets::segmented_bar(ui, &mode_opts, backend.fan_status.mode) {
            if m == FanMode::BiosAuto {
                state.unsaved_changes = false;
            }
            backend.send(BackendCmd::SetFanMode(m));
        }

        if backend.fan_status.curve_editable {
            ui.add_space(10.0);

            // Fan Channel + Curve Presets
            let mut preset_applied: Option<FanCurve> = None;
            ui.horizontal_wrapped(|ui| {
                let mut ch_opts = vec![(FanChannel::Cpu, "CPU Fan", None)];
                if features.has_discrete_gpu {
                    ch_opts.push((FanChannel::Gpu, "GPU Fan", None));
                }
                if let Some(ch) = widgets::segmented_bar(ui, &ch_opts, state.channel) {
                    state.channel = ch;
                    state.dragging_idx = None;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (label, preset) in [
                        ("Aggressive", CurvePreset::Aggressive),
                        ("Balanced", CurvePreset::Balanced),
                        ("Quiet", CurvePreset::Quiet),
                    ] {
                        if ui.small_button(label).clicked() {
                            let c = preset_curve(state.channel, preset);
                            match state.channel {
                                FanChannel::Cpu => state.draft_cpu = c.clone(),
                                FanChannel::Gpu => state.draft_gpu = c.clone(),
                            }
                            state.dragging_idx = None;
                            state.unsaved_changes = true;
                            preset_applied = Some(c);
                        }
                    }
                    ui.label(
                        egui::RichText::new("Curve:")
                            .font(theme::sans(11.0))
                            .color(TEXT_MUTED),
                    );
                });
            });
            if let Some(c) = preset_applied {
                backend.send(BackendCmd::SaveFanCurveDraft(c));
            }
            ui.add_space(8.0);

            let curve = match state.channel {
                FanChannel::Cpu => &mut state.draft_cpu,
                FanChannel::Gpu => &mut state.draft_gpu,
            };
            let live_temp = match state.channel {
                FanChannel::Cpu => backend.fan_status.cpu_raw_temp_c,
                FanChannel::Gpu => backend.fan_status.gpu_raw_temp_c,
            };
            let safety_temp = state.channel.safety_temp_c();

            let (changed, stopped) =
                draw_curve_editor(ui, curve, safety_temp, live_temp, &mut state.dragging_idx);
            if changed {
                state.unsaved_changes = true;
            }
            if stopped {
                backend.send(BackendCmd::SaveFanCurveDraft(curve.clone()));
            }

            ui.add_space(10.0);

            // Signature Bottom Chalk Star Action Capsule (`Apply Curve`) + Reset + Apply Result
            ui.horizontal(|ui| {
                if widgets::star_action_capsule(ui, "Apply Curve", 142.0).clicked() {
                    let mut c = match state.channel {
                        FanChannel::Cpu => state.draft_cpu.clone(),
                        FanChannel::Gpu => state.draft_gpu.clone(),
                    };
                    c.mode = FanMode::CustomCurve;
                    let _ = c.validate_and_enforce_safety();
                    state.unsaved_changes = false;
                    backend.send(BackendCmd::ApplyFanCurve(c));
                }
                ui.add_space(4.0);
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Reset")
                                .font(theme::sans(11.5))
                                .color(TEXT_PRIMARY),
                        )
                        .corner_radius(CornerRadius::same(14)),
                    )
                    .clicked()
                {
                    let reset = match state.channel {
                        FanChannel::Cpu => {
                            state.draft_cpu = FanCurve::default_cpu();
                            state.draft_cpu.clone()
                        }
                        FanChannel::Gpu => {
                            state.draft_gpu = FanCurve::default_gpu();
                            state.draft_gpu.clone()
                        }
                    };
                    state.unsaved_changes = true;
                    backend.send(BackendCmd::SaveFanCurveDraft(reset));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref res) = backend.fan_status.last_apply_result {
                        let col = if res.verified {
                            ACCENT_OK
                        } else {
                            ACCENT_CUSTOM
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&res.message)
                                    .font(theme::mono(10.0))
                                    .color(col),
                            )
                            .truncate(),
                        );
                    }
                });
            });
        } else if backend.fan_status.full_speed_supported {
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "This backend supports BIOS Auto and Max Fan Speed overrides (no arbitrary 10-point curve table exposed).",
                    )
                    .font(theme::sans(12.0))
                    .color(TEXT_SECONDARY),
                )
                .wrap(),
            );
        }
    });

    // 2. Secondary Sculpted Card: Hysteresis & Smoothing
    if backend.fan_status.curve_editable {
        ui.add_space(12.0);
        let curve = match state.channel {
            FanChannel::Cpu => &mut state.draft_cpu,
            FanChannel::Gpu => &mut state.draft_gpu,
        };
        theme::card(ui, None, |ui| {
            theme::bento_header(ui, "Curve Tuning", "Hysteresis & ramp smoothing", |_| {});
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Hysteresis")
                        .font(theme::sans(12.0))
                        .color(TEXT_SECONDARY),
                );
                let mut h = curve.hysteresis_c as f32;
                let h_resp =
                    widgets::hairline_slider_f32(ui, &mut h, 2.0..=8.0, 140.0, ACCENT_QUIET);
                if h_resp.changed() {
                    curve.hysteresis_c = h.round() as u8;
                    state.unsaved_changes = true;
                }
                if h_resp.drag_stopped() {
                    backend.send(BackendCmd::SaveFanCurveDraft(curve.clone()));
                }
                ui.label(
                    egui::RichText::new(format!("{}°C", curve.hysteresis_c))
                        .font(theme::mono(11.5))
                        .color(TEXT_PRIMARY),
                );

                ui.add_space(22.0);
                ui.label(
                    egui::RichText::new("Ramp Smoothing")
                        .font(theme::sans(12.0))
                        .color(TEXT_SECONDARY),
                );
                let mut rs = backend.fan_status.ramp_smoothing_enabled;
                if widgets::toggle_switch(ui, &mut rs).changed() {
                    backend.send(BackendCmd::SetFanRampSmoothing(rs));
                }
            });
        });
    }
}

#[derive(Clone, Copy)]
enum CurvePreset {
    Quiet,
    Balanced,
    Aggressive,
}

fn preset_curve(channel: FanChannel, preset: CurvePreset) -> FanCurve {
    let points: [(u8, u8); 10] = match (channel, preset) {
        (FanChannel::Cpu, CurvePreset::Quiet) => [
            (35, 10), (45, 15), (55, 22), (62, 30), (68, 40),
            (74, 52), (80, 65), (85, 78), (90, 92), (92, 100),
        ],
        (FanChannel::Cpu, CurvePreset::Balanced) => [
            (35, 20), (45, 28), (55, 38), (62, 48), (68, 58),
            (74, 68), (80, 78), (85, 88), (90, 95), (92, 100),
        ],
        (FanChannel::Cpu, CurvePreset::Aggressive) => [
            (35, 35), (45, 45), (55, 56), (62, 66), (68, 76),
            (74, 84), (80, 90), (85, 95), (90, 100), (92, 100),
        ],
        (FanChannel::Gpu, CurvePreset::Quiet) => [
            (35, 10), (45, 14), (52, 22), (58, 30), (64, 42),
            (69, 54), (74, 66), (78, 78), (81, 90), (84, 100),
        ],
        (FanChannel::Gpu, CurvePreset::Balanced) => [
            (35, 18), (45, 26), (52, 36), (58, 48), (64, 58),
            (69, 68), (74, 78), (78, 88), (81, 95), (84, 100),
        ],
        (FanChannel::Gpu, CurvePreset::Aggressive) => [
            (35, 32), (45, 44), (52, 56), (58, 66), (64, 76),
            (69, 84), (74, 90), (78, 95), (81, 100), (84, 100),
        ],
    };
    let mut curve = FanCurve {
        channel,
        mode: FanMode::CustomCurve,
        points: points
            .into_iter()
            .map(|(temp_c, duty_pct)| FanCurvePoint { temp_c, duty_pct })
            .collect(),
        hysteresis_c: DEFAULT_HYSTERESIS_C,
        smoothing_window_ms: 2500,
    };
    let _ = curve.validate_and_enforce_safety();
    curve
}

fn kv_block(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(label)
                    .font(theme::sans(9.5))
                    .color(TEXT_MUTED),
            )
            .truncate(),
        );
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(value)
                    .font(theme::mono(13.0))
                    .color(TEXT_PRIMARY),
            )
            .truncate(),
        );
    });
}

fn draw_curve_editor(
    ui: &mut egui::Ui,
    curve: &mut FanCurve,
    safety_temp: u8,
    live_temp: Option<f32>,
    dragging_idx: &mut Option<usize>,
) -> (bool, bool) {
    let desired = Vec2::new(ui.available_width().max(360.0), 252.0);
    let (outer, resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let p = ui.painter();

    let pad_l = 44.0;
    let pad_r = 14.0;
    let pad_t = 24.0;
    let pad_b = 26.0;
    let plot = Rect::from_min_max(
        Pos2::new(outer.min.x + pad_l, outer.min.y + pad_t),
        Pos2::new(outer.max.x - pad_r, outer.max.y - pad_b),
    );

    let t_min = MIN_CURVE_TEMP_C as f32;
    let t_max = MAX_CURVE_TEMP_C as f32;

    let to_screen = |temp: f32, duty: f32| -> Pos2 {
        let tx = ((temp - t_min) / (t_max - t_min)).clamp(0.0, 1.0);
        let ty = (duty / 100.0).clamp(0.0, 1.0);
        Pos2::new(plot.min.x + tx * plot.width(), plot.max.y - ty * plot.height())
    };
    let from_screen = |pos: Pos2| -> (u8, u8) {
        let tx = ((pos.x - plot.min.x) / plot.width().max(1.0)).clamp(0.0, 1.0);
        let ty = ((plot.max.y - pos.y) / plot.height().max(1.0)).clamp(0.0, 1.0);
        (
            (t_min + tx * (t_max - t_min)).round().clamp(t_min, t_max) as u8,
            (ty * 100.0).round().clamp(0.0, 100.0) as u8,
        )
    };

    let live_str = live_temp.map_or("Live: N/A".to_string(), |t| format!("Live: {t:.0}°C"));
    let target_str = live_temp.map_or("Target: --".to_string(), |t| {
        format!("Target: {}%", curve.evaluate(t))
    });
    p.text(
        Pos2::new(plot.min.x, outer.min.y + 10.0),
        Align2::LEFT_CENTER,
        format!("{live_str}  ·  {target_str}"),
        theme::mono(10.0),
        ACCENT_QUIET,
    );
    p.text(
        Pos2::new(plot.max.x, outer.min.y + 10.0),
        Align2::RIGHT_CENTER,
        format!("SAFETY ≥{safety_temp}°C LOCKED 100%"),
        theme::mono(9.5),
        Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 210),
    );

    p.rect_filled(plot, CornerRadius::same(12), BG_INSET);
    p.rect_stroke(
        plot,
        CornerRadius::same(12),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    for t in (30..=100).step_by(10) {
        let x = to_screen(t as f32, 0.0).x;
        p.line_segment(
            [Pos2::new(x, plot.min.y + 4.0), Pos2::new(x, plot.max.y - 4.0)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)),
        );
        p.text(
            Pos2::new(x, plot.max.y + 12.0),
            Align2::CENTER_CENTER,
            format!("{t}°"),
            theme::mono(9.5),
            TEXT_MUTED,
        );
    }
    for d in (0..=100).step_by(20) {
        let y = to_screen(t_min, d as f32).y;
        p.line_segment(
            [Pos2::new(plot.min.x + 4.0, y), Pos2::new(plot.max.x - 4.0, y)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)),
        );
        p.text(
            Pos2::new(plot.min.x - 8.0, y),
            Align2::RIGHT_CENTER,
            format!("{d}%"),
            theme::mono(9.5),
            TEXT_MUTED,
        );
    }

    let sx = to_screen(safety_temp as f32, 0.0).x;
    let safety_rect = Rect::from_min_max(Pos2::new(sx, plot.min.y + 2.0), Pos2::new(plot.max.x - 2.0, plot.max.y - 2.0));
    p.rect_filled(
        safety_rect,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 22),
    );
    let mut hy = safety_rect.min.y;
    while hy < safety_rect.max.y + safety_rect.width() {
        let a = Pos2::new(safety_rect.min.x, hy);
        let b = Pos2::new(safety_rect.max.x, hy - safety_rect.width());
        let clipped_a = Pos2::new(a.x, a.y.clamp(safety_rect.min.y, safety_rect.max.y));
        let clipped_b = Pos2::new(b.x, b.y.clamp(safety_rect.min.y, safety_rect.max.y));
        p.line_segment(
            [clipped_a, clipped_b],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 34)),
        );
        hy += 10.0;
    }
    p.line_segment(
        [Pos2::new(sx, plot.min.y + 2.0), Pos2::new(sx, plot.max.y - 2.0)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 150)),
    );
    p.text(
        Pos2::new(safety_rect.center().x, plot.max.y - 24.0),
        Align2::CENTER_CENTER,
        "SAFETY",
        theme::sans(8.5),
        Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 195),
    );
    p.text(
        Pos2::new(safety_rect.center().x, plot.max.y - 12.0),
        Align2::CENTER_CENTER,
        format!("≥{safety_temp}°C"),
        theme::mono(9.0),
        Color32::from_rgba_unmultiplied(0xF2, 0x55, 0x55, 225),
    );

    if let Some(lt) = live_temp {
        let lx = to_screen(lt, 0.0).x;
        p.line_segment(
            [Pos2::new(lx, plot.min.y + 2.0), Pos2::new(lx, plot.max.y - 2.0)],
            Stroke::new(1.2, Color32::from_rgba_unmultiplied(0x4F, 0x8F, 0xFF, 175)),
        );
    }

    let mut changed = false;
    let mut stopped = false;
    if resp.drag_started() {
        if let Some(ptr) = resp.interact_pointer_pos() {
            let mut best: Option<(usize, f32)> = None;
            for (i, pt) in curve.points.iter().enumerate() {
                let sp = to_screen(pt.temp_c as f32, pt.duty_pct as f32);
                let d = sp.distance(ptr);
                if d < 16.0 && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((i, d));
                }
            }
            *dragging_idx = best.map(|(i, _)| i);
        }
    }
    if resp.dragged() {
        if let (Some(idx), Some(ptr)) = (*dragging_idx, resp.interact_pointer_pos()) {
            let (raw_t, raw_d) = from_screen(ptr);
            let min_t = if idx == 0 {
                MIN_CURVE_TEMP_C
            } else {
                curve.points[idx - 1].temp_c.saturating_add(1)
            };
            let max_t = if idx + 1 < curve.points.len() {
                curve.points[idx + 1].temp_c.saturating_sub(1)
            } else {
                MAX_CURVE_TEMP_C
            };
            let t = raw_t.clamp(min_t, max_t.max(min_t));
            let d = if t >= safety_temp { 100 } else { raw_d };
            if curve.points[idx].temp_c != t || curve.points[idx].duty_pct != d {
                curve.points[idx].temp_c = t;
                curve.points[idx].duty_pct = d;
                let _ = curve.validate_and_enforce_safety();
                changed = true;
            }
        }
    }
    if resp.drag_stopped() {
        if dragging_idx.is_some() {
            stopped = true;
        }
        *dragging_idx = None;
    }

    let pts: Vec<Pos2> = curve
        .points
        .iter()
        .map(|pt| to_screen(pt.temp_c as f32, pt.duty_pct as f32))
        .collect();
    if pts.len() >= 2 {
        let mut area = egui::Mesh::default();
        let top_col = Color32::from_rgba_unmultiplied(0xF5, 0xA5, 0x24, 34);
        for (i, &pt) in pts.iter().enumerate() {
            let bot = Pos2::new(pt.x, plot.max.y - 2.0);
            let idx = area.vertices.len() as u32;
            area.colored_vertex(pt, top_col);
            area.colored_vertex(bot, Color32::TRANSPARENT);
            if i > 0 {
                area.add_triangle(idx - 2, idx - 1, idx);
                area.add_triangle(idx - 1, idx + 1, idx);
            }
        }
        p.add(area);
    }
    for pair in pts.windows(2) {
        p.line_segment(
            [pair[0], pair[1]],
            Stroke::new(5.0, Color32::from_rgba_unmultiplied(0xF5, 0xA5, 0x24, 32)),
        );
        p.line_segment([pair[0], pair[1]], Stroke::new(2.2, ACCENT_CUSTOM));
    }

    if let Some(lt) = live_temp {
        let duty = curve.evaluate(lt) as f32;
        let op = to_screen(lt, duty);
        p.circle_filled(
            op,
            9.0,
            Color32::from_rgba_unmultiplied(0x4F, 0x8F, 0xFF, 52),
        );
        p.circle_filled(op, 4.2, ACCENT_QUIET);
        p.circle_stroke(op, 4.2, Stroke::new(1.2, TEXT_PRIMARY));
    }

    let hover = resp.hover_pos();
    for (i, pt) in curve.points.iter().enumerate() {
        let sp = pts[i];
        let locked = pt.temp_c >= safety_temp;
        let is_drag = *dragging_idx == Some(i);
        let is_hov = hover.is_some_and(|h| h.distance(sp) < 12.0);
        let rad = if is_drag || is_hov { 6.0 } else { 4.5 };
        let col = if locked { ACCENT_PERF } else { ACCENT_CUSTOM };
        p.circle_filled(sp, rad, BG_ELEVATED);
        p.circle_stroke(sp, rad, Stroke::new(2.0, col));

        if is_drag || is_hov {
            let lbl = format!("{}°C -> {}%", pt.temp_c, pt.duty_pct);
            let tx = sp.x.clamp(plot.min.x + 42.0, plot.max.x - 42.0);
            let ty = (sp.y - 20.0).max(plot.min.y + 12.0);
            let pill = Rect::from_center_size(Pos2::new(tx, ty), Vec2::new(82.0, 19.0));
            p.rect_filled(pill, CornerRadius::same(8), Color32::from_rgb(0x18, 0x1A, 0x20));
            p.rect_stroke(
                pill,
                CornerRadius::same(8),
                Stroke::new(1.0, BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );
            p.text(
                pill.center(),
                Align2::CENTER_CENTER,
                lbl,
                theme::mono(10.0),
                TEXT_PRIMARY,
            );
        }
    }

    (changed, stopped)
}
