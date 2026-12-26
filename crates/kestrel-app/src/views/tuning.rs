//! Native Afterburner-inspired GPU Tuning Studio (Kestrel Liquid-Glass UI).
//! - Zero-lag local UI draft state (never calls NVML or writes disk while dragging sliders)
//! - Properly tracked preset capsules (`Quiet Cap | Stock | Mild OC | Turbo OC`)
//! - 3 MSI-Afterburner-style save/load profile slots (`1 | 2 | 3`)
//! - Explicit `Apply` & `Reset` workflow with live `Pending` diff badge
//! - Live dual-column monitoring deck (Clocks, Power, Temp, Load, VRAM, Fan RPM)

use eframe::egui::{self, CornerRadius, Sense, Stroke, Vec2};
use hw_core::{GpuTuningCaps, GpuTuningPreset, GpuTuningProfile};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_CYAN, ACCENT_OK, ACCENT_PERF, BG_INSET, BORDER_HAIRLINE,
    SURFACE_LIGHT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::tuning_store::{load_tuning_store, save_tuning_store, TuningStore};
use crate::widgets;

pub struct TuningUiState {
    pub draft: GpuTuningProfile,
    pub store: TuningStore,
    pub active_slot: Option<usize>,
    pub active_preset: Option<GpuTuningPreset>,
    pub initialized: bool,
    pub last_status_note: Option<String>,
}

impl Default for TuningUiState {
    fn default() -> Self {
        let store = load_tuning_store();
        let draft = store.active.clone();
        Self {
            draft,
            store,
            active_slot: None,
            active_preset: None,
            initialized: false,
            last_status_note: None,
        }
    }
}

impl TuningUiState {
    fn sync_preset_match(&mut self, caps: &GpuTuningCaps) {
        self.active_preset = GpuTuningPreset::ALL
            .iter()
            .copied()
            .find(|&p| p.build(caps) == self.draft);
    }

    fn has_pending_changes(&self, applied: &GpuTuningProfile) -> bool {
        self.draft.core_offset_mhz != applied.core_offset_mhz
            || self.draft.mem_offset_mhz != applied.mem_offset_mhz
            || self.draft.power_limit_w != applied.power_limit_w
            || self.draft.temp_limit_c != applied.temp_limit_c
            || self.draft.lock_max_clock_mhz != applied.lock_max_clock_mhz
            || self.draft.apply_on_launch != applied.apply_on_launch
    }
}

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient, state: &mut TuningUiState) {
    let features = backend.report.device.features.clone();
    let caps = backend.gpu_tuning_caps.clone();
    let snap = backend.telemetry.as_ref();

    // Surface live backend Apply / Reset result immediately inside the Tuning card.
    if let Some((msg, ok)) = backend.gpu_tuning_result.take() {
        state.last_status_note = Some(if ok {
            format!("✓ {msg}")
        } else {
            format!("✕ {msg}")
        });
        if ok {
            state.draft = backend.gpu_tuning_profile.clone().sanitized(Some(&caps));
            state.sync_preset_match(&caps);
        }
    }

    // Seed draft ONCE from backend profile when capabilities first arrive
    if !state.initialized && (caps.nvml_present || caps.nvapi_present || backend.ready) {
        state.draft = backend.gpu_tuning_profile.clone().sanitized(Some(&caps));
        if state.draft.power_limit_w.is_none() {
            state.draft.power_limit_w = caps.current_power_limit_w.or(caps.default_power_limit_w);
        }
        if state.draft.temp_limit_c.is_none() && caps.temp_limit_supported {
            state.draft.temp_limit_c = caps.current_temp_limit_c.or(caps.default_temp_limit_c);
        }
        state.sync_preset_match(&caps);
        state.initialized = true;
    }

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
    } else if caps.nvapi_present {
        ("NVAPI + NVML", ACCENT_CYAN)
    } else if caps.nvml_present {
        ("NVML LIVE", ACCENT_CYAN)
    } else {
        ("READ-ONLY", TEXT_MUTED)
    };

    // -------------------------------------------------------------------------
    // 1. LIVE MONITORING DECK (Afterburner-style real-time readouts & graphs)
    // -------------------------------------------------------------------------
    theme::hero_card(ui, Some(status_badge.1), |ui| {
        theme::bento_header(ui, "GPU Tuning", &gpu_title, |ui| {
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

        // VRAM allocation bar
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
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width().max(120.0), 8.0),
                    Sense::hover(),
                );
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

        // Live 60s dual sparklines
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
                    egui::RichText::new("BOARD POWER · 60S")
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
    // 2. NATIVE OVERCLOCKING CONSOLE (Presets + Slots + Zero-Lag Sliders)
    // -------------------------------------------------------------------------
    let can_tune_any = (caps.nvml_present || caps.nvapi_present)
        && !caps.gpu_sleeping
        && (caps.core_offset_supported
            || caps.mem_offset_supported
            || caps.power_limit_supported
            || caps.temp_limit_supported
            || caps.clock_lock_supported);

    if can_tune_any {
        let pending = state.has_pending_changes(&backend.gpu_tuning_profile);
        theme::card(ui, Some(if pending { ACCENT_CUSTOM } else { ACCENT_CYAN }), |ui| {
            theme::bento_header(
                ui,
                "Overclocking",
                "Zero-lag draft · click Apply to commit to GPU",
                |ui| {
                    if ui.small_button("Reset Stock").clicked() {
                        state.draft = GpuTuningPreset::Stock.build(&caps);
                        state.active_preset = Some(GpuTuningPreset::Stock);
                        state.active_slot = None;
                        state.last_status_note = Some("Restored factory stock defaults.".to_string());
                        backend.send(BackendCmd::ResetGpuTuning);
                    }
                    if pending {
                        widgets::pill_badge(ui, "Pending Changes", Some(ACCENT_CUSTOM));
                    } else {
                        widgets::pill_badge(ui, "Synced", Some(ACCENT_OK));
                    }
                },
            );
            ui.add_space(14.0);

            // Row 1: Working Preset Capsules (tracks active_preset properly!)
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("PRESETS")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                ui.add_space(8.0);
                let opts: Vec<_> = GpuTuningPreset::ALL
                    .iter()
                    .map(|&p| (Some(p), p.label(), None))
                    .collect();
                if let Some(Some(picked)) =
                    widgets::segmented_bar(ui, &opts, state.active_preset)
                {
                    state.draft = picked.build(&caps);
                    state.active_preset = Some(picked);
                    state.active_slot = None;
                    let mut parts = Vec::new();
                    if caps.core_offset_supported {
                        parts.push(format!("Core {:+}", state.draft.core_offset_mhz));
                    }
                    if caps.mem_offset_supported {
                        parts.push(format!("VRAM {:+}", state.draft.mem_offset_mhz));
                    }
                    if caps.power_limit_supported {
                        if let Some(pw) = state.draft.power_limit_w {
                            parts.push(format!("{pw:.0}W"));
                        }
                    }
                    if caps.temp_limit_supported {
                        if let Some(tc) = state.draft.temp_limit_c {
                            parts.push(format!("Temp {tc}°C"));
                        }
                    }
                    if let Some(clk) = state.draft.lock_max_clock_mhz {
                        parts.push(format!("Cap {clk}MHz"));
                    }
                    state.last_status_note = Some(if parts.is_empty() {
                        format!(
                            "Loaded '{}' — driver locks raw knobs on this GPU.",
                            picked.label()
                        )
                    } else {
                        format!(
                            "Loaded '{}' ({}) — click Apply to commit.",
                            picked.label(),
                            parts.join(" · ")
                        )
                    });
                }
            });

            ui.add_space(10.0);

            // Row 2: Afterburner-Style Save / Load Profile Slots (1 | 2 | 3)
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("PROFILES")
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                ui.add_space(8.0);
                for idx in 0..3 {
                    let has_saved = state.store.slots[idx].is_some();
                    let label = if has_saved {
                        format!("Slot {} ●", idx + 1)
                    } else {
                        format!("Slot {}", idx + 1)
                    };
                    let selected = state.active_slot == Some(idx);
                    let btn = egui::Button::new(
                        egui::RichText::new(label)
                            .font(theme::mono(10.0))
                            .color(if selected {
                                theme::TEXT_ON_LIGHT
                            } else if has_saved {
                                TEXT_PRIMARY
                            } else {
                                TEXT_MUTED
                            }),
                    )
                    .fill(if selected { SURFACE_LIGHT } else { BG_INSET })
                    .corner_radius(CornerRadius::same(255));
                    if ui.add(btn).clicked() {
                        if let Some(saved) = state.store.slots[idx].clone() {
                            state.draft = saved.sanitized(Some(&caps));
                            state.active_slot = Some(idx);
                            state.sync_preset_match(&caps);
                            state.last_status_note =
                                Some(format!("Loaded Slot {} — click Apply to commit.", idx + 1));
                        } else {
                            state.last_status_note =
                                Some(format!("Slot {} is empty — click Save to store current tuning.", idx + 1));
                        }
                    }
                }
                ui.add_space(6.0);
                if ui.small_button("Save to Slot").clicked() {
                    let target = state.active_slot.unwrap_or(0);
                    state.store.slots[target] = Some(state.draft.clone().sanitized(Some(&caps)));
                    state.active_slot = Some(target);
                    let _ = save_tuning_store(&state.store);
                    state.last_status_note = Some(format!("Saved current tuning to Slot {}.", target + 1));
                }
            });

            ui.add_space(14.0);
            widgets::hairline_divider(ui);
            ui.add_space(14.0);

            let mut edited = false;

            // Core Clock Offset
            if caps.core_offset_supported {
                let mut v = state.draft.core_offset_mhz as f32;
                let lo = caps.core_offset_min_mhz.min(0) as f32;
                let hi = caps.core_offset_max_mhz.max(0) as f32;
                let v_txt = format!("{:+} MHz", v.round() as i32);
                tuning_slider_row(
                    ui,
                    "Core Clock Offset",
                    &mut v,
                    lo..=hi,
                    ACCENT_CYAN,
                    v_txt,
                    format!("Live: {:+} MHz  ·  Range {lo:.0} to {hi:+.0}", caps.current_core_offset_mhz),
                    &mut edited,
                );
                state.draft.core_offset_mhz = (v / 5.0).round() as i32 * 5;
                ui.add_space(12.0);
            } else {
                locked_knob_row(ui, "Core Clock Offset", "Locked by VBIOS / driver");
                ui.add_space(8.0);
            }

            // Memory Clock Offset
            if caps.mem_offset_supported {
                let mut v = state.draft.mem_offset_mhz as f32;
                let lo = caps.mem_offset_min_mhz.min(0) as f32;
                let hi = caps.mem_offset_max_mhz.max(0) as f32;
                let v_txt = format!("{:+} MHz", v.round() as i32);
                tuning_slider_row(
                    ui,
                    "Memory Clock Offset",
                    &mut v,
                    lo..=hi,
                    SURFACE_LIGHT,
                    v_txt,
                    format!("Live: {:+} MHz  ·  Range {lo:.0} to {hi:+.0}", caps.current_mem_offset_mhz),
                    &mut edited,
                );
                state.draft.mem_offset_mhz = (v / 25.0).round() as i32 * 25;
                ui.add_space(12.0);
            } else {
                locked_knob_row(ui, "Memory Clock Offset", "Locked by VBIOS / driver");
                ui.add_space(8.0);
            }

            // Temperature Target Limit (°C — NVAPI Thermal Policy, works on laptops!)
            if caps.temp_limit_supported {
                let lo = caps.min_temp_limit_c.unwrap_or(70) as f32;
                let hi = caps.max_temp_limit_c.unwrap_or(87) as f32;
                let def = caps.default_temp_limit_c.unwrap_or(hi as u32);
                let mut v = state
                    .draft
                    .temp_limit_c
                    .unwrap_or(caps.current_temp_limit_c.unwrap_or(def)) as f32;
                let v_txt = format!("{:.0} °C", v.round());
                tuning_slider_row(
                    ui,
                    "Temperature Limit",
                    &mut v,
                    lo..=hi,
                    ACCENT_PERF,
                    v_txt,
                    format!("Range {lo:.0}–{hi:.0}°C  ·  Stock {def}°C"),
                    &mut edited,
                );
                state.draft.temp_limit_c = Some(v.round() as u32);
                ui.add_space(12.0);
            }

            // Power Limit
            if caps.power_limit_supported {
                let lo = caps.min_power_limit_w.unwrap_or(40.0);
                let hi = caps.max_power_limit_w.unwrap_or(140.0);
                let def = caps.default_power_limit_w.unwrap_or(hi);
                let mut v = state
                    .draft
                    .power_limit_w
                    .unwrap_or(caps.current_power_limit_w.unwrap_or(def));
                let v_txt = format!("{v:.0} W");
                tuning_slider_row(
                    ui,
                    "Power Limit",
                    &mut v,
                    lo..=hi,
                    ACCENT_CUSTOM,
                    v_txt,
                    format!("Range {lo:.0}–{hi:.0}W  ·  Stock {def:.0}W"),
                    &mut edited,
                );
                state.draft.power_limit_w = Some(v.round());
                ui.add_space(12.0);
            } else {
                locked_knob_row(ui, "Power Limit", "Managed by Lenovo Fn + Q firmware");
                ui.add_space(8.0);
            }

            // Max Boost Clock Cap (cool/quiet underclocking)
            if caps.clock_lock_supported {
                let mut cap_on = state.draft.lock_max_clock_mhz.is_some();
                widgets::setting_row_w(
                    ui,
                    "Cap Max Boost Clock",
                    "Locks peak GPU MHz for cooler, quieter sustained sessions",
                    56.0,
                    |ui| {
                        if widgets::toggle_switch(ui, &mut cap_on).changed() {
                            state.draft.lock_max_clock_mhz = if cap_on { Some(1800) } else { None };
                            edited = true;
                        }
                    },
                );
                if let Some(ref mut clk) = state.draft.lock_max_clock_mhz {
                    let mut v = *clk as f32;
                    let v_txt = format!("{:.0} MHz", v.round());
                    tuning_slider_row(
                        ui,
                        "Max Locked Clock",
                        &mut v,
                        900.0..=2700.0,
                        ACCENT_OK,
                        v_txt,
                        "Lower MHz reduces heat & fan noise".to_string(),
                        &mut edited,
                    );
                    *clk = (v / 30.0).round() as u32 * 30;
                }
                ui.add_space(8.0);
            }

            if edited {
                state.sync_preset_match(&caps);
            }

            widgets::hairline_divider(ui);
            ui.add_space(10.0);

            widgets::setting_row_w(
                ui,
                "Apply on Launch",
                "Restores your last applied GPU profile automatically when Kestrel starts",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut state.draft.apply_on_launch).changed() {
                        state.store.active.apply_on_launch = state.draft.apply_on_launch;
                        let _ = save_tuning_store(&state.store);
                    }
                },
            );

            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::star_action_capsule(ui, "Apply", 136.0).clicked() {
                    let safe = state.draft.clone().sanitized(Some(&caps));
                    state.last_status_note = Some("Applying...".to_string());
                    backend.send(BackendCmd::ApplyGpuTuning(safe));
                }
                if pending && ui.small_button("Discard").clicked() {
                    state.draft = backend.gpu_tuning_profile.clone().sanitized(Some(&caps));
                    state.sync_preset_match(&caps);
                    state.last_status_note = Some("Reverted unsaved changes.".to_string());
                }
                if let Some(ref note) = state.last_status_note {
                    let col = if note.starts_with('✕') {
                        ACCENT_PERF
                    } else if note.starts_with('✓') {
                        ACCENT_OK
                    } else {
                        TEXT_SECONDARY
                    };
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(egui::RichText::new(note).font(theme::mono(10.0)).color(col))
                            .wrap(),
                    );
                }
            });
        });
    } else {
        theme::card(ui, None, |ui| {
            theme::bento_header(ui, "GPU Tuning Status", "Adapted to this laptop", |_| {});
            ui.add_space(10.0);
            let msg = if !features.has_discrete_gpu {
                "This laptop uses integrated graphics only. Hardware GPU overclocking is unavailable on iGPU-only machines — use Thermal & Fans to control sustained cooling and power modes."
            } else if caps.gpu_sleeping {
                "Your discrete NVIDIA GPU is currently asleep in D3cold to save battery. Launch a game or 3D app, then click Refresh to unlock live tuning."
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
