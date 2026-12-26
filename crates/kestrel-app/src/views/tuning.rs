//! Safe GPU & Performance Tuning Studio (Afterburner-inspired, Kestrel Liquid-Glass style).
//! Dynamically adapts to each laptop's real NVML / GPU capabilities:
//! - Discrete NVIDIA GPU awake (D0): live clock/power/VRAM ring gauges, 60s sparklines,
//!   1-click presets (`Quiet Cap | Stock | Mild OC | Turbo OC`), safe clamped sliders for
//!   Core Offset, VRAM Offset, Power Limit, and Max Boost Clock Lock, plus `Reset to Stock`.
//! - dGPU asleep (D3cold): honors battery life with zero wake-ups and explains status clearly.
//! - Integrated-only laptops: shows CPU frequency/load/thermal tuning instead of dead sliders.

use eframe::egui::{self, CornerRadius, Sense, Stroke, Vec2};
use hw_core::GpuTuningPreset;

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_CYAN, ACCENT_OK, ACCENT_PERF, ACCENT_QUIET, BG_INSET,
    BORDER_HAIRLINE, SURFACE_LIGHT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient) {
    let features = backend.report.device.features.clone();
    let caps = backend.gpu_tuning_caps.clone();
    let mut draft = backend.gpu_tuning_profile.clone();
    let snap = backend.telemetry.as_ref();
    let mode_acc = theme::thermal_accent(backend.active_thermal_mode);

    let gpu_title = if !caps.gpu_name.is_empty() {
        caps.gpu_name.clone()
    } else if let Some(ref name) = backend.report.device.gpu_topology.discrete_gpu_name {
        name.clone()
    } else if let Some(ref igpu) = backend.report.device.gpu_topology.integrated_gpu_name {
        igpu.clone()
    } else {
        "Graphics Processor".to_string()
    };

    let status_badge = if !features.has_discrete_gpu {
        ("IGPU ONLY", TEXT_SECONDARY)
    } else if caps.gpu_sleeping || snap.is_some_and(|s| s.gpu_sleeping) {
        ("D3COLD SLEEP", ACCENT_OK)
    } else if caps.nvml_present {
        ("NVML LIVE", ACCENT_CYAN)
    } else {
        ("READ-ONLY", TEXT_MUTED)
    };

    // -------------------------------------------------------------------------
    // 1. HERO FROSTED-GLASS SLAB: Live Clocks, Power, VRAM & Temp Ring Gauges
    // -------------------------------------------------------------------------
    theme::hero_card(ui, Some(status_badge.1), |ui| {
        theme::bento_header(ui, "Performance Tuning", &gpu_title, |ui| {
            if ui.small_button("Refresh").clicked() {
                backend.send(BackendCmd::RefreshGpuTuning);
            }
            widgets::pill_badge(ui, status_badge.0, Some(status_badge.1));
        });
        ui.add_space(16.0);

        let core_clk = snap.and_then(|s| s.gpu_core_clock_mhz);
        let mem_clk = snap.and_then(|s| s.gpu_mem_clock_mhz);
        let gpu_temp = snap.and_then(|s| s.gpu_temp_c);
        let gpu_util = snap.and_then(|s| s.gpu_util_pct);
        let gpu_pw = snap.and_then(|s| s.gpu_power_watts);
        let vram_used = snap.and_then(|s| s.gpu_vram_used_mb);
        let vram_total = snap.and_then(|s| s.gpu_vram_total_mb);

        ui.columns(4, |cols| {
            let core_val = core_clk.map_or("--".to_string(), |c| format!("{c}"));
            let core_sub = if core_clk.is_some() {
                format!("MHZ · {:+} OFF", caps.current_core_offset_mhz)
            } else {
                "CORE CLOCK".to_string()
            };
            widgets::clean_ring_gauge(
                &mut cols[0],
                "Core Clock",
                &core_val,
                &core_sub,
                core_clk.map(|c| (c as f32 / 2800.0).clamp(0.0, 1.0)),
                ACCENT_CYAN,
            );

            let mem_val = mem_clk.map_or("--".to_string(), |c| format!("{c}"));
            let mem_sub = if mem_clk.is_some() {
                format!("MHZ · {:+} OFF", caps.current_mem_offset_mhz)
            } else {
                "MEMORY CLOCK".to_string()
            };
            widgets::clean_ring_gauge(
                &mut cols[1],
                "VRAM Clock",
                &mem_val,
                &mem_sub,
                mem_clk.map(|c| (c as f32 / 10000.0).clamp(0.0, 1.0)),
                SURFACE_LIGHT,
            );

            let pw_cap = caps.current_power_limit_w.unwrap_or(115.0).max(30.0);
            let pw_val = gpu_pw.map_or("--".to_string(), |w| format!("{w:.0}W"));
            let pw_sub = caps
                .current_power_limit_w
                .map_or("POWER DRAW".to_string(), |lim| format!("LIMIT {lim:.0}W"));
            widgets::clean_ring_gauge(
                &mut cols[2],
                "Board Power",
                &pw_val,
                &pw_sub,
                gpu_pw.map(|w| (w / pw_cap).clamp(0.0, 1.0)),
                ACCENT_CUSTOM,
            );

            let temp_val = gpu_temp.map_or("--".to_string(), |t| format!("{t:.0}°C"));
            let temp_sub = match (gpu_util, caps.thermal_limit_c) {
                (Some(u), Some(lim)) => format!("{u}% LOAD · MAX {lim}°C"),
                (Some(u), None) => format!("{u}% LOAD"),
                (None, Some(lim)) => format!("MAX {lim}°C"),
                _ => "TEMP & LOAD".to_string(),
            };
            let temp_col = match gpu_temp {
                Some(t) if t >= 82.0 => ACCENT_PERF,
                Some(t) if t >= 72.0 => ACCENT_CUSTOM,
                _ => SURFACE_LIGHT,
            };
            widgets::clean_ring_gauge(
                &mut cols[3],
                "Thermals",
                &temp_val,
                &temp_sub,
                gpu_temp.map(|t| ((t - 25.0) / 70.0).clamp(0.0, 1.0)),
                temp_col,
            );
        });

        // VRAM allocation bar (shown only when awake and reported)
        if let (Some(used), Some(total)) = (vram_used, vram_total) {
            if total > 0 {
                ui.add_space(14.0);
                let frac = (used as f32 / total as f32).clamp(0.0, 1.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("VRAM USAGE")
                            .font(theme::mono(10.0))
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{used} / {total} MB  ({:.0}%)", frac * 100.0))
                                .font(theme::mono(10.0))
                                .color(TEXT_SECONDARY),
                        );
                    });
                });
                ui.add_space(4.0);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width().max(120.0), 8.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::same(255), BG_INSET);
                p.rect_stroke(
                    rect,
                    CornerRadius::same(255),
                    Stroke::new(1.0, BORDER_HAIRLINE),
                    egui::StrokeKind::Inside,
                );
                let fw = (rect.width() * frac).max(if frac > 0.01 { 8.0 } else { 0.0 });
                if fw > 0.5 {
                    p.rect_filled(
                        egui::Rect::from_min_size(rect.min, Vec2::new(fw, rect.height())),
                        CornerRadius::same(255),
                        ACCENT_CYAN,
                    );
                }
            }
        }

        // Live 60s sparklines (Core Clock + Board Power)
        if backend.gpu_core_clock_hist.len() >= 2 || backend.gpu_power_hist.len() >= 2 {
            ui.add_space(14.0);
            ui.columns(2, |cols| {
                cols[0].label(
                    egui::RichText::new("CORE CLOCK · 60S")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                cols[0].add_space(4.0);
                widgets::draw_sparkline(
                    &mut cols[0],
                    &backend.gpu_core_clock_hist,
                    0.0,
                    2800.0,
                    ACCENT_CYAN,
                    48.0,
                );

                cols[1].label(
                    egui::RichText::new("GPU POWER · 60S")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                cols[1].add_space(4.0);
                widgets::draw_sparkline(
                    &mut cols[1],
                    &backend.gpu_power_hist,
                    0.0,
                    caps.max_power_limit_w.unwrap_or(140.0).max(60.0),
                    ACCENT_CUSTOM,
                    48.0,
                );
            });
        }
    });

    ui.add_space(14.0);

    // -------------------------------------------------------------------------
    // 2. SAFE GPU TUNING CONTROLS (Adapts strictly to real driver capabilities)
    // -------------------------------------------------------------------------
    let can_tune_any = caps.nvml_present
        && !caps.gpu_sleeping
        && (caps.core_offset_supported
            || caps.mem_offset_supported
            || caps.power_limit_supported
            || caps.clock_lock_supported);

    if can_tune_any {
        theme::card(ui, Some(ACCENT_CUSTOM), |ui| {
            theme::bento_header(
                ui,
                "GPU Tuning",
                "Hardware-clamped NVML offsets & power limit",
                |ui| {
                    if ui.small_button("Reset to Stock").clicked() {
                        backend.send(BackendCmd::ResetGpuTuning);
                    }
                },
            );
            ui.add_space(12.0);

            // 1-Click Presets
            let mut preset_picked = None;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("PRESET")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                ui.add_space(8.0);
                let opts: Vec<_> = GpuTuningPreset::ALL
                    .iter()
                    .map(|&p| (p, p.label(), None))
                    .collect();
                if let Some(p) = widgets::segmented_bar(ui, &opts, GpuTuningPreset::Stock) {
                    preset_picked = Some(p);
                }
            });
            if let Some(preset) = preset_picked {
                draft = preset.build(&caps);
                backend.send(BackendCmd::SaveGpuTuningDraft(draft.clone()));
            }

            ui.add_space(14.0);
            widgets::hairline_divider(ui);
            ui.add_space(14.0);

            let mut changed = false;

            // Core Clock Offset slider
            if caps.core_offset_supported {
                let mut v = draft.core_offset_mhz as f32;
                let v_txt = format!("{:+} MHz", v.round() as i32);
                let lo = caps.core_offset_min_mhz.min(0) as f32;
                let hi = caps.core_offset_max_mhz.max(0) as f32;
                tuning_slider_row(
                    ui,
                    "Core Clock Offset",
                    &mut v,
                    lo..=hi,
                    ACCENT_CYAN,
                    v_txt,
                    format!("Active: {:+} MHz", caps.current_core_offset_mhz),
                    &mut changed,
                );
                draft.core_offset_mhz = (v / 5.0).round() as i32 * 5;
                ui.add_space(10.0);
            } else {
                locked_knob_row(ui, "Core Clock Offset", "Locked by VBIOS / driver");
                ui.add_space(8.0);
            }

            // Memory Clock Offset slider
            if caps.mem_offset_supported {
                let mut v = draft.mem_offset_mhz as f32;
                let v_txt = format!("{:+} MHz", v.round() as i32);
                let lo = caps.mem_offset_min_mhz.min(0) as f32;
                let hi = caps.mem_offset_max_mhz.max(0) as f32;
                tuning_slider_row(
                    ui,
                    "Memory Clock Offset",
                    &mut v,
                    lo..=hi,
                    SURFACE_LIGHT,
                    v_txt,
                    format!("Active: {:+} MHz", caps.current_mem_offset_mhz),
                    &mut changed,
                );
                draft.mem_offset_mhz = (v / 25.0).round() as i32 * 25;
                ui.add_space(10.0);
            } else {
                locked_knob_row(ui, "Memory Clock Offset", "Locked by VBIOS / driver");
                ui.add_space(8.0);
            }

            // Power Limit slider
            if caps.power_limit_supported {
                let lo = caps.min_power_limit_w.unwrap_or(40.0);
                let hi = caps.max_power_limit_w.unwrap_or(140.0);
                let def = caps.default_power_limit_w.unwrap_or(hi);
                let mut v = draft.power_limit_w.unwrap_or(caps.current_power_limit_w.unwrap_or(def));
                let v_txt = format!("{v:.0} W");
                tuning_slider_row(
                    ui,
                    "GPU Power Limit",
                    &mut v,
                    lo..=hi,
                    ACCENT_CUSTOM,
                    v_txt,
                    format!("Range {lo:.0}–{hi:.0}W · Stock {def:.0}W"),
                    &mut changed,
                );
                draft.power_limit_w = Some(v.round());
                ui.add_space(10.0);
            } else {
                locked_knob_row(ui, "GPU Power Limit", "Managed by Lenovo Fn + Q firmware");
                ui.add_space(8.0);
            }

            // Optional Max Boost Clock Cap (cool/quiet underclocking)
            if caps.clock_lock_supported {
                let mut cap_on = draft.lock_max_clock_mhz.is_some();
                widgets::setting_row_w(
                    ui,
                    "Cap Maximum Boost Clock",
                    "Limits peak GPU MHz for cooler, quieter sustained gaming",
                    56.0,
                    |ui| {
                        if widgets::toggle_switch(ui, &mut cap_on).changed() {
                            draft.lock_max_clock_mhz = if cap_on { Some(1800) } else { None };
                            changed = true;
                        }
                    },
                );
                if let Some(ref mut clk) = draft.lock_max_clock_mhz {
                    let mut v = *clk as f32;
                    let v_txt = format!("{:.0} MHz", v.round());
                    tuning_slider_row(
                        ui,
                        "Max Locked Clock",
                        &mut v,
                        900.0..=2700.0,
                        ACCENT_OK,
                        v_txt,
                        "Lower MHz = lower heat & fan noise".to_string(),
                        &mut changed,
                    );
                    *clk = (v / 30.0).round() as u32 * 30;
                }
                ui.add_space(8.0);
            }

            widgets::hairline_divider(ui);
            ui.add_space(10.0);

            widgets::setting_row_w(
                ui,
                "Apply Saved Profile on Launch",
                "Automatically restores your tuned profile when Kestrel starts",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut draft.apply_on_launch).changed() {
                        changed = true;
                    }
                },
            );

            if changed {
                backend.send(BackendCmd::SaveGpuTuningDraft(draft.clone()));
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if widgets::star_action_capsule(ui, "Apply Tuning", 168.0).clicked() {
                    backend.send(BackendCmd::ApplyGpuTuning(draft.clone()));
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("Clamped to safe laptop limits · Administrator required")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
            });
        });
    } else {
        theme::card(ui, None, |ui| {
            theme::bento_header(ui, "GPU Tuning Status", "Adapted to this laptop", |_| {});
            ui.add_space(10.0);
            let msg = if !features.has_discrete_gpu {
                "This laptop uses integrated graphics only. Hardware clock/offset overclocking is hidden automatically — use Thermal & Power profiles below to push CPU & sustained cooling."
            } else if caps.gpu_sleeping {
                "Your discrete NVIDIA GPU is currently asleep in D3cold to save battery. Kestrel won't wake it unnecessarily — open a game or 3D app, then click Refresh to tune clocks & power."
            } else {
                caps.driver_note
                    .as_deref()
                    .unwrap_or("Raw GPU overclocking offsets are unavailable on this driver.")
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(msg)
                        .font(theme::mono(11.0))
                        .color(TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
    }

    ui.add_space(14.0);

    // -------------------------------------------------------------------------
    // 3. CPU & PLATFORM POWER TUNING (Universal across every Lenovo laptop)
    // -------------------------------------------------------------------------
    theme::card(ui, Some(mode_acc), |ui| {
        let tier = features.thermal_control_tier;
        theme::bento_header(ui, "CPU & Power Envelope", tier.label(), |ui| {
            widgets::inverted_pill(ui, tier.mode_label(backend.active_thermal_mode));
        });
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            let cpu_mhz = snap
                .and_then(|s| s.cpu_freq_mhz)
                .map_or("--".to_string(), |m| format!("{:.2} GHz", m as f32 / 1000.0));
            let cpu_load = snap
                .and_then(|s| s.cpu_load_pct)
                .map_or("--".to_string(), |l| format!("{l:.0}%"));
            let cpu_temp = snap
                .and_then(|s| s.cpu_temp_c)
                .map_or("--".to_string(), |t| format!("{t:.0}°C"));

            widgets::pill_badge(ui, &format!("Clock {cpu_mhz}"), Some(ACCENT_QUIET));
            widgets::pill_badge(ui, &format!("Load {cpu_load}"), None);
            widgets::pill_badge(ui, &format!("Temp {cpu_temp}"), Some(mode_acc));
        });

        ui.add_space(12.0);
        let opts: Vec<_> = tier
            .mode_options()
            .iter()
            .map(|&(m, lbl)| (m, lbl, Some(theme::thermal_accent(m))))
            .collect();
        if let Some(m) = widgets::segmented_bar(ui, &opts, backend.active_thermal_mode) {
            backend.send(BackendCmd::SetThermalMode(m));
        }

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "Mobile Intel / AMD CPUs lock multiplier overclocking in firmware; Thermal Modes adjust PL1/PL2 sustained power and boost behavior safely.",
            )
            .font(theme::mono(10.0))
            .color(TEXT_MUTED),
        );
    });
}

#[allow(clippy::too_many_arguments)]
fn tuning_slider_row(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    accent: egui::Color32,
    value_text: String,
    hint: String,
    changed: &mut bool,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(theme::mono(11.5))
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(value_text)
                    .font(theme::display(15.0))
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(hint)
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
        });
    });
    ui.add_space(4.0);
    let w = ui.available_width().max(220.0);
    if widgets::hairline_slider_f32(ui, val, range, w, accent).changed() {
        *changed = true;
    }
}

fn locked_knob_row(ui: &mut egui::Ui, label: &str, reason: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(theme::mono(11.5))
                .color(TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            widgets::pill_badge(ui, reason, None);
        });
    });
}
