//! Overview dashboard: CPU/GPU/fan telemetry dials, thermal history, and quick hardware controls.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use hw_core::{ChargeMode, KeyboardLightTier, WhiteBacklightLevel};

use crate::app::NavTab;
use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_BALANCED, ACCENT_CUSTOM, ACCENT_CYAN, ACCENT_OK, ACCENT_PERF, ACCENT_QUIET,
    BG_INSET, BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient, active_tab: &mut NavTab) {
    let features = backend.report.device.features.clone();
    let tier = features.thermal_control_tier;
    let snap = backend.telemetry.as_ref();
    let smbios = &backend.report.device.smbios;
    let mode_acc = theme::thermal_accent(backend.active_thermal_mode);

    let chassis_sub = if backend.ready {
        format!(
            "{} {}  ·  {}",
            smbios.family.label(),
            smbios.model,
            tier.label()
        )
    } else {
        "Probing Lenovo hardware subsystems...".to_string()
    };

    // 1. Sculpted Focal Hero Bento Card
    theme::hero_card(ui, Some(mode_acc), |ui| {
        theme::bento_header(ui, "Mission Control", &chassis_sub, |ui| {
            widgets::pill_badge(
                ui,
                tier.mode_label(backend.active_thermal_mode),
                Some(mode_acc),
            );
        });
        ui.add_space(12.0);

        // Live Radial Telemetry Cluster (adapts to 1, 2, or 3 dials cleanly)
        let cols_count =
            1 + usize::from(features.has_discrete_gpu) + usize::from(features.fan_rpm_readable);
        ui.columns(cols_count, |cols| {
            let mut idx = 0;

            let cpu_t = snap.and_then(|s| s.cpu_temp_c);
            let cpu_val = cpu_t.map_or("N/A".to_string(), |v| format!("{v:.0}°C"));
            let cpu_sub = match (
                snap.and_then(|s| s.cpu_load_pct),
                snap.and_then(|s| s.cpu_freq_mhz),
            ) {
                (Some(l), Some(m)) => format!("{l:.0}% · {:.2}GHz", m as f32 / 1000.0),
                (Some(l), None) => format!("{l:.0}% load"),
                (None, Some(m)) => format!("{:.2} GHz", m as f32 / 1000.0),
                (None, None) => "Processor".to_string(),
            };
            let cpu_acc = match cpu_t {
                Some(t) if t >= 88.0 => ACCENT_PERF,
                Some(t) if t >= 75.0 => ACCENT_CUSTOM,
                _ => ACCENT_QUIET,
            };
            let cpu_prog = cpu_t.map(|t| ((t - 25.0) / 75.0).clamp(0.0, 1.0));
            widgets::radial_dial(&mut cols[idx], "CPU Thermal", &cpu_val, &cpu_sub, cpu_prog, cpu_acc);
            idx += 1;

            if features.has_discrete_gpu {
                let sleeping = snap.is_some_and(|s| s.gpu_sleeping);
                let gpu_t = snap.and_then(|s| s.gpu_temp_c);
                let gpu_val = if sleeping {
                    "D3cold".to_string()
                } else {
                    gpu_t.map_or("N/A".to_string(), |v| format!("{v:.0}°C"))
                };
                let gpu_sub = if sleeping {
                    "Zero-Wake Sleep".to_string()
                } else {
                    snap.and_then(|s| s.gpu_power_watts)
                        .map_or("Active dGPU".to_string(), |w| format!("{w:.0} W draw"))
                };
                let gpu_acc = if sleeping {
                    TEXT_MUTED
                } else {
                    match gpu_t {
                        Some(t) if t >= 80.0 => ACCENT_PERF,
                        Some(t) if t >= 70.0 => ACCENT_CUSTOM,
                        _ => ACCENT_CYAN,
                    }
                };
                let gpu_prog = if sleeping {
                    Some(0.0)
                } else {
                    gpu_t.map(|t| ((t - 25.0) / 70.0).clamp(0.0, 1.0))
                };
                widgets::radial_dial(&mut cols[idx], "Discrete GPU", &gpu_val, &gpu_sub, gpu_prog, gpu_acc);
                idx += 1;
            }

            if features.fan_rpm_readable {
                let f1 = snap.and_then(|s| s.fan_rpms.first().copied());
                let f2 = snap.and_then(|s| s.fan_rpms.get(1).copied());
                let fval = f1.map_or("N/A".to_string(), fmt_thousands);
                let fan_mode_str = match backend.fan_status.mode {
                    hw_core::FanMode::BiosAuto => "BIOS Auto",
                    hw_core::FanMode::CustomCurve => "Custom Curve",
                    hw_core::FanMode::FullSpeed => "Max Speed",
                };
                let fsub = f2.map_or(fan_mode_str.to_string(), |r| {
                    format!("F2 {} RPM", fmt_thousands(r))
                });
                let max_rpm = snap.and_then(|s| s.fan_max_rpm).unwrap_or(5600).max(3000) as f32;
                let f_prog = f1.map(|r| (r as f32 / max_rpm).clamp(0.0, 1.0));
                widgets::radial_dial(
                    &mut cols[idx],
                    "Cooling Fans",
                    &fval,
                    &fsub,
                    f_prog,
                    ACCENT_BALANCED,
                );
            }
        });

        ui.add_space(10.0);

        // Full-width live CPU thermal waveform
        widgets::draw_sparkline(ui, &backend.cpu_temp_hist, 30.0, 100.0, mode_acc, 40.0);

        ui.add_space(12.0);

        // Signature Bottom-Left Chalk Star Action Capsule + Quick Secondary Action
        ui.horizontal(|ui| {
            if widgets::star_action_capsule(ui, "Thermal Studio", 154.0).clicked() {
                *active_tab = NavTab::Thermal;
            }
            if features.lighting_tier.is_rgb() {
                ui.add_space(4.0);
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Cycle RGB Slot")
                                .font(theme::sans(11.5))
                                .color(TEXT_PRIMARY),
                        )
                        .corner_radius(CornerRadius::same(14)),
                    )
                    .clicked()
                {
                    backend.send(BackendCmd::CycleLightingSlot);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let upd_lbl = match &backend.update_status {
                    crate::updater::UpdateStatus::Available(r) => format!("Update {} ↗", r.tag_name),
                    crate::updater::UpdateStatus::Checking => "Checking...".to_string(),
                    crate::updater::UpdateStatus::UpToDate { .. } => {
                        format!("v{} ✓", crate::updater::CURRENT_VERSION)
                    }
                    _ => format!("v{} · Updates", crate::updater::CURRENT_VERSION),
                };
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(upd_lbl)
                                .font(theme::mono(10.5))
                                .color(match &backend.update_status {
                                    crate::updater::UpdateStatus::Available(_)
                                    | crate::updater::UpdateStatus::UpToDate { .. } => ACCENT_OK,
                                    _ => TEXT_PRIMARY,
                                }),
                        )
                        .corner_radius(CornerRadius::same(11)),
                    )
                    .on_hover_text("Check for software updates")
                    .clicked()
                {
                    if matches!(
                        backend.update_status,
                        crate::updater::UpdateStatus::Idle | crate::updater::UpdateStatus::Error(_)
                    ) {
                        backend.send(BackendCmd::CheckForUpdates);
                    }
                    *active_tab = NavTab::Hardware;
                }
                if let Some(hz) = backend.display.current_refresh_hz {
                    widgets::pill_badge(ui, &format!("{hz} Hz"), None);
                }
                if let Some(bat) = snap.map(|s| &s.battery).filter(|b| b.present) {
                    if let Some(w) = bat.charge_rate_watts {
                        widgets::pill_badge(
                            ui,
                            &format!("{w:+.1} W"),
                            Some(if bat.charging { ACCENT_OK } else { ACCENT_CUSTOM }),
                        );
                    }
                }
            });
        });
    });

    ui.add_space(12.0);

    // 2. Sculpted Bottom Bento Deck (2 clean columns)
    let has_lighting = features.lighting_tier != KeyboardLightTier::Unavailable;
    let has_bat = snap.is_some_and(|s| s.battery.present);
    if has_lighting || has_bat {
        ui.columns(2, |cols| {
            draw_quick_toggles_card(&mut cols[0], backend, &features, active_tab);
            draw_live_status_card(&mut cols[1], backend, &features, active_tab);
        });
    } else {
        draw_quick_toggles_card(ui, backend, &features, active_tab);
    }
}

fn draw_quick_toggles_card(
    ui: &mut egui::Ui,
    backend: &mut BackendClient,
    features: &hw_core::HardwareCapabilities,
    active_tab: &mut NavTab,
) {
    let snap = backend.telemetry.as_ref();
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Quick Controls", "", |_| {});
        ui.add_space(10.0);

        let mut first = true;
        let sep = |ui: &mut egui::Ui, first: &mut bool| {
            if !*first {
                ui.add_space(5.0);
                ui.separator();
                ui.add_space(5.0);
            }
            *first = false;
        };

        if features.conservation_mode {
            sep(ui, &mut first);
            let mut cons = snap.is_some_and(|s| s.battery.charge_mode == ChargeMode::Conservation);
            widgets::setting_row_w(
                ui,
                "Conservation",
                "Cap charge at 75–80%",
                52.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut cons).changed() {
                        backend.send(BackendCmd::SetChargeMode(if cons {
                            ChargeMode::Conservation
                        } else {
                            ChargeMode::Normal
                        }));
                    }
                },
            );
        }

        if features.rapid_charge {
            sep(ui, &mut first);
            let mut rapid = snap.is_some_and(|s| s.battery.charge_mode == ChargeMode::RapidCharge);
            widgets::setting_row_w(
                ui,
                "Rapid Charge",
                "High-current charging",
                52.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut rapid).changed() {
                        backend.send(BackendCmd::SetChargeMode(if rapid {
                            ChargeMode::RapidCharge
                        } else {
                            ChargeMode::Normal
                        }));
                    }
                },
            );
        }

        if features.thinkpad_charge_thresholds {
            sep(ui, &mut first);
            let th = backend.thinkpad_thresholds.unwrap_or_default();
            widgets::setting_row_w(
                ui,
                "Charge Limits",
                "ThinkPad thresholds",
                122.0,
                |ui| {
                    if ui.small_button("Edit").clicked() {
                        *active_tab = NavTab::Power;
                    }
                    widgets::pill_badge(
                        ui,
                        &format!("{}–{}%", th.start_pct, th.stop_pct),
                        Some(ACCENT_OK),
                    );
                },
            );
        }

        if features.always_on_usb {
            sep(ui, &mut first);
            let mut usb = snap
                .and_then(|s| s.battery.always_on_usb)
                .or(backend.thinkpad_always_on_usb)
                .unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Always-On USB",
                "Power ports while asleep",
                52.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut usb).changed() {
                        backend.send(BackendCmd::SetAlwaysOnUsb(usb));
                    }
                },
            );
        }

        if features.refresh_rate_control {
            sep(ui, &mut first);
            let rates = backend.report.device.display_modes.available_hz.clone();
            let cur = backend.display.current_refresh_hz.unwrap_or(0);
            ui.label(
                egui::RichText::new("Panel Refresh Rate")
                    .font(theme::sans(12.0))
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            let opts: Vec<(u32, String)> = rates.iter().map(|&hz| (hz, format!("{hz} Hz"))).collect();
            let seg_opts: Vec<(u32, &str, Option<Color32>)> =
                opts.iter().map(|(hz, s)| (*hz, s.as_str(), None)).collect();
            if let Some(hz) = widgets::segmented_bar(ui, &seg_opts, cur) {
                backend.send(BackendCmd::SetRefreshRate(hz));
            }
        }

        if first {
            ui.label(
                egui::RichText::new("Thermal & power telemetry active.")
                    .font(theme::sans(12.0))
                    .color(TEXT_SECONDARY),
            );
        }
    });
}

fn draw_live_status_card(
    ui: &mut egui::Ui,
    backend: &mut BackendClient,
    features: &hw_core::HardwareCapabilities,
    active_tab: &mut NavTab,
) {
    let snap = backend.telemetry.as_ref();
    theme::card(ui, None, |ui| {
        if features.lighting_tier != KeyboardLightTier::Unavailable {
            theme::bento_header(ui, "Lighting", "", |ui| {
                if ui.small_button("Studio ↗").clicked() {
                    *active_tab = NavTab::Lighting;
                }
            });
            ui.add_space(8.0);

            if features.lighting_tier.is_rgb() {
                draw_mini_rgb_strip(ui, backend);
                ui.add_space(8.0);
                let active_id = backend.lighting_store.active_id.clone();
                let opts = [
                    ("off", "Off", None),
                    ("slot-1", "1", None),
                    ("slot-2", "2", None),
                    ("slot-3", "3", None),
                    ("slot-4", "4", None),
                ];
                if let Some(picked) = widgets::segmented_bar(ui, &opts, active_id.as_str()) {
                    backend.send(BackendCmd::SelectLightingProfile(picked.to_string()));
                }
            } else {
                let opts = [
                    (WhiteBacklightLevel::Off, "Off", None),
                    (WhiteBacklightLevel::Low, "Low", None),
                    (WhiteBacklightLevel::High, "High", None),
                    (WhiteBacklightLevel::Auto, "Auto", None),
                ];
                if let Some(lvl) = widgets::segmented_bar(ui, &opts, backend.white_level) {
                    backend.send(BackendCmd::SetWhiteBacklight(lvl));
                }
            }
        }

        if let Some(bat) = snap.map(|s| &s.battery).filter(|b| b.present) {
            if features.lighting_tier != KeyboardLightTier::Unavailable {
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
            }
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Battery")
                        .font(theme::sans(12.5))
                        .color(TEXT_PRIMARY)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let pct_txt = bat
                        .charge_pct
                        .map_or("--%".to_string(), |p| format!("{p}%"));
                    let health_txt = bat
                        .health_pct
                        .map_or(String::new(), |h| format!(" · Health {h:.0}%"));
                    ui.label(
                        egui::RichText::new(format!("{pct_txt}{health_txt}"))
                            .font(theme::mono(10.5))
                            .color(TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(6.0);
            let cap_marker = if bat.charge_mode == ChargeMode::Conservation {
                Some(80)
            } else {
                backend.thinkpad_thresholds.map(|t| t.stop_pct)
            };
            let start_marker = backend.thinkpad_thresholds.map(|t| t.start_pct);
            widgets::battery_cell_bar(
                ui,
                bat.charge_pct.unwrap_or(0),
                bat.charging,
                bat.ac_connected,
                cap_marker,
                start_marker,
            );
        }
    });
}

fn draw_mini_rgb_strip(ui: &mut egui::Ui, backend: &BackendClient) {
    let avail_w = ui.available_width().max(160.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    let is_off = backend.lighting_store.active_id == "off";
    let inner = rect.shrink(4.0);
    let cols = 24usize;
    let cell_w = inner.width() / cols as f32;
    let strip = backend.lighting_frame.as_ref().map(|f| f.strip_24.as_slice());
    let zones = backend
        .lighting_frame
        .as_ref()
        .map(|f| f.zones)
        .unwrap_or(backend.lighting_store.active_profile().zones);

    for i in 0..cols {
        let c = if is_off {
            Color32::from_rgb(28, 31, 38)
        } else if let Some(s) = strip.filter(|s| s.len() >= cols) {
            Color32::from_rgb(s[i].r, s[i].g, s[i].b)
        } else {
            let z = zones[(i * 4 / cols).min(3)];
            Color32::from_rgb(z.r, z.g, z.b)
        };
        let x0 = inner.min.x + i as f32 * cell_w + 0.6;
        let x1 = inner.min.x + (i + 1) as f32 * cell_w - 0.6;
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x0, inner.min.y), Pos2::new(x1, inner.max.y)),
            CornerRadius::same(3),
            c,
        );
    }
}

pub fn fmt_thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}
