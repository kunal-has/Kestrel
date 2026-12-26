//! Overview architectural dashboard:
//! - Top row: Focal multi-column KPI panel (Doto metrics + live thermal waveform) & Hatched Gauges
//! - Bottom row (3 architectural panels):
//!   1. Segmented Pill-Bar Telemetry (CPU, Load, Fans, Battery)
//!   2. Quick Hardware Controls & Live 24-Cell RGB Strip
//!   3. Rolling 60-Second Thermal Intensity Block Heatmap Matrix

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use hw_core::{ChargeMode, KeyboardLightTier, WhiteBacklightLevel};

use crate::app::NavTab;
use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_BALANCED, ACCENT_CUSTOM, ACCENT_CYAN, ACCENT_OK, ACCENT_PERF, BG_INSET,
    BORDER_HAIRLINE, SURFACE_LIGHT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient, active_tab: &mut NavTab) {
    let features = backend.report.device.features.clone();
    let tier = features.thermal_control_tier;
    let snap = backend.telemetry.as_ref();
    let smbios = &backend.report.device.smbios;
    let mode_acc = theme::thermal_accent(backend.active_thermal_mode);

    let cpu_t = snap.and_then(|s| s.cpu_temp_c);
    let cpu_load = snap.and_then(|s| s.cpu_load_pct);
    let cpu_mhz = snap.and_then(|s| s.cpu_freq_mhz);
    let gpu_sleeping = snap.is_some_and(|s| s.gpu_sleeping);
    let gpu_t = snap.and_then(|s| s.gpu_temp_c);
    let gpu_w = snap.and_then(|s| s.gpu_power_watts);
    let f1 = snap.and_then(|s| s.fan_rpms.first().copied());
    let f2 = snap.and_then(|s| s.fan_rpms.get(1).copied());
    let max_rpm = snap.and_then(|s| s.fan_max_rpm).unwrap_or(5200).max(3000) as f32;
    let bat_summary = snap
        .map(|s| &s.battery)
        .filter(|b| b.present)
        .map(|b| (b.charge_pct, b.charging, b.ac_connected, b.charge_rate_watts));
    let chassis_sub = if backend.ready {
        format!("{}  ·  {}", smbios.model, tier.label())
    } else {
        "Probing Lenovo ACPI / WMI / HID...".to_string()
    };

    // -------------------------------------------------------------------------
    // ROW 1: Focal Telemetry Hero (Left) + Architectural Hatched Gauges (Right)
    // -------------------------------------------------------------------------
    let avail_w = ui.available_width().max(640.0);
    let gap = 10.0;
    let left_w = ((avail_w - gap) * 0.62).floor();
    let right_w = (avail_w - gap - left_w).max(240.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // Left: Focal KPI & Live Waveform Panel
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(left_w);
                ui.set_max_width(left_w);
                theme::hero_card(ui, Some(mode_acc), |ui| {
                    theme::bento_header(ui, "Telemetry", &chassis_sub, |ui| {
                        widgets::inverted_pill(ui, tier.mode_label(backend.active_thermal_mode));
                    });
                    ui.add_space(10.0);

                    // 4-Column Hairline-Divided Hero KPI Strip
                    ui.columns(4, |cols| {
                        let cpu_val = cpu_t.map_or("--".to_string(), |v| format!("{v:.0}°C"));
                        let cpu_sub = match (cpu_load, cpu_mhz) {
                            (Some(l), Some(m)) => format!("{l:.0}% · {:.1}G", m as f32 / 1000.0),
                            (Some(l), None) => format!("{l:.0}% LOAD"),
                            (None, Some(m)) => format!("{:.2} GHZ", m as f32 / 1000.0),
                            _ => "CPU PKG".to_string(),
                        };
                        let cpu_col = match cpu_t {
                            Some(t) if t >= 88.0 => ACCENT_PERF,
                            Some(t) if t >= 75.0 => ACCENT_CUSTOM,
                            _ => TEXT_PRIMARY,
                        };
                        kpi_column(&mut cols[0], "CPU TEMP", &cpu_val, &cpu_sub, cpu_col);

                        let (gpu_val, gpu_sub, gpu_col) = if !features.has_discrete_gpu {
                            ("IGPU".to_string(), "INTEGRATED".to_string(), TEXT_SECONDARY)
                        } else if gpu_sleeping {
                            ("D3COLD".to_string(), "SLEEPING".to_string(), ACCENT_OK)
                        } else {
                            (
                                gpu_t.map_or("--".to_string(), |v| format!("{v:.0}°C")),
                                gpu_w.map_or("ACTIVE".to_string(), |w| format!("{w:.0}W DRAW")),
                                match gpu_t {
                                    Some(t) if t >= 82.0 => ACCENT_PERF,
                                    Some(t) if t >= 72.0 => ACCENT_CUSTOM,
                                    _ => TEXT_PRIMARY,
                                },
                            )
                        };
                        kpi_column(&mut cols[1], "DISCRETE GPU", &gpu_val, &gpu_sub, gpu_col);

                        let fan_val = f1.map_or("--".to_string(), fmt_thousands);
                        let fan_sub = f2.map_or_else(
                            || match backend.fan_status.mode {
                                hw_core::FanMode::BiosAuto => "BIOS AUTO".to_string(),
                                hw_core::FanMode::CustomCurve => "CUSTOM".to_string(),
                                hw_core::FanMode::FullSpeed => "MAX 100%".to_string(),
                            },
                            |r| format!("F2 {} RPM", fmt_thousands(r)),
                        );
                        kpi_column(&mut cols[2], "FAN 1 RPM", &fan_val, &fan_sub, TEXT_PRIMARY);

                        let (bat_val, bat_sub, bat_col) = bat_summary
                            .map(|(charge_pct, charging, ac_connected, charge_rate_watts)| {
                                let v = charge_pct.map_or("--%".to_string(), |p| format!("{p}%"));
                                let s = match charge_rate_watts {
                                    Some(w) => format!("{w:+.1}W"),
                                    None if ac_connected => "AC LINE".to_string(),
                                    None => "BATTERY".to_string(),
                                };
                                let c = if charging { ACCENT_OK } else { TEXT_PRIMARY };
                                (v, s, c)
                            })
                            .unwrap_or_else(|| {
                                ("AC".to_string(), "DESKTOP".to_string(), TEXT_SECONDARY)
                            });
                        kpi_column(&mut cols[3], "POWER", &bat_val, &bat_sub, bat_col);
                    });

                    ui.add_space(10.0);
                    widgets::draw_sparkline(ui, &backend.cpu_temp_hist, 30.0, 100.0, mode_acc, 44.0);
                    ui.add_space(10.0);

                    // Action strip
                    ui.horizontal(|ui| {
                        if widgets::star_action_capsule(ui, "Thermal Studio", 152.0).clicked() {
                            *active_tab = NavTab::Thermal;
                        }
                        if features.lighting_tier.is_rgb() {
                            ui.add_space(4.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("CYCLE RGB")
                                            .font(theme::mono(10.0))
                                            .color(TEXT_PRIMARY),
                                    )
                                    .corner_radius(CornerRadius::same(2)),
                                )
                                .clicked()
                            {
                                backend.send(BackendCmd::CycleLightingSlot);
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let upd_lbl = match &backend.update_status {
                                crate::updater::UpdateStatus::Available(r) => {
                                    format!("UPDATE {} ↗", r.tag_name)
                                }
                                crate::updater::UpdateStatus::Checking => "CHECKING...".to_string(),
                                crate::updater::UpdateStatus::UpToDate { .. } => {
                                    format!("v{} ✓", crate::updater::CURRENT_VERSION)
                                }
                                _ => format!("v{} · UPDATE", crate::updater::CURRENT_VERSION),
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(upd_lbl)
                                            .font(theme::mono(10.0))
                                            .color(match &backend.update_status {
                                                crate::updater::UpdateStatus::Available(_)
                                                | crate::updater::UpdateStatus::UpToDate { .. } => {
                                                    ACCENT_OK
                                                }
                                                _ => TEXT_SECONDARY,
                                            }),
                                    )
                                    .corner_radius(CornerRadius::same(2)),
                                )
                                .clicked()
                            {
                                if matches!(
                                    backend.update_status,
                                    crate::updater::UpdateStatus::Idle
                                        | crate::updater::UpdateStatus::Error(_)
                                ) {
                                    backend.send(BackendCmd::CheckForUpdates);
                                }
                                *active_tab = NavTab::Hardware;
                            }
                            if let Some(hz) = backend.display.current_refresh_hz {
                                widgets::pill_badge(ui, &format!("{hz} Hz"), None);
                            }
                        });
                    });
                });
            },
        );

        // Right: Dual Hatched Architectural Radial Dials
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(right_w);
                ui.set_max_width(right_w);
                theme::hero_card(ui, None, |ui| {
                    theme::bento_header(ui, "Load Index", "Live EC", |_| {});
                    ui.add_space(10.0);
                    ui.columns(2, |cols| {
                        let cpu_prog = cpu_t.map(|t| ((t - 25.0) / 75.0).clamp(0.0, 1.0));
                        let cpu_val = cpu_t.map_or("--".to_string(), |v| format!("{v:.0}°"));
                        let cpu_acc = match cpu_t {
                            Some(t) if t >= 88.0 => ACCENT_PERF,
                            Some(t) if t >= 75.0 => ACCENT_CUSTOM,
                            _ => SURFACE_LIGHT,
                        };
                        widgets::hatched_radial_dial(
                            &mut cols[0],
                            "CPU CORE",
                            &cpu_val,
                            &cpu_load.map_or("THERMAL".to_string(), |l| format!("{l:.0}% LOAD")),
                            cpu_prog,
                            cpu_acc,
                        );

                        if features.fan_rpm_readable {
                            let f_prog = f1.map(|r| (r as f32 / max_rpm).clamp(0.0, 1.0));
                            let f_pct = f_prog
                                .map_or("--".to_string(), |p| format!("{:.0}%", p * 100.0));
                            widgets::hatched_radial_dial(
                                &mut cols[1],
                                "COOLING",
                                &f_pct,
                                &f1.map_or("AUTO".to_string(), |r| format!("{} RPM", fmt_thousands(r))),
                                f_prog,
                                mode_acc,
                            );
                        } else {
                            let b_pct = bat_summary.and_then(|(p, _, _, _)| p);
                            let b_prog = b_pct.map(|p| (p as f32 / 100.0).clamp(0.0, 1.0));
                            widgets::hatched_radial_dial(
                                &mut cols[1],
                                "BATTERY",
                                &b_pct.map_or("--".to_string(), |p| format!("{p}%")),
                                "PACK",
                                b_prog,
                                ACCENT_OK,
                            );
                        }
                    });
                });
            },
        );
    });

    ui.add_space(10.0);

    // -------------------------------------------------------------------------
    // ROW 2: 3-Column Architectural Grid
    //   [1] Segmented Telemetry Bars   [2] Quick Controls & RGB   [3] Thermal Heatmap Matrix
    // -------------------------------------------------------------------------
    ui.columns(3, |cols| {
        // Col 1: Segmented Horizontal Pill-Bar Telemetry (Reference 1 "Traffic sources" motif)
        theme::card(&mut cols[0], None, |ui| {
            theme::bento_header(ui, "Subsystems", "Live", |_| {});
            ui.add_space(10.0);

            let cpu_frac = cpu_t.map(|t| ((t - 25.0) / 75.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            widgets::segmented_meter_row(
                ui,
                "CPU Thermal",
                &cpu_t.map_or("N/A".to_string(), |t| format!("{t:.0}°C")),
                cpu_frac,
                22,
                match cpu_t {
                    Some(t) if t >= 88.0 => ACCENT_PERF,
                    Some(t) if t >= 75.0 => ACCENT_CUSTOM,
                    _ => SURFACE_LIGHT,
                },
            );
            ui.add_space(8.0);

            let load_frac = cpu_load.map(|l| (l / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            widgets::segmented_meter_row(
                ui,
                "CPU Utilization",
                &cpu_load.map_or("N/A".to_string(), |l| format!("{l:.0}%")),
                load_frac,
                22,
                ACCENT_BALANCED,
            );
            ui.add_space(8.0);

            if features.fan_rpm_readable {
                let f1_frac = f1.map(|r| (r as f32 / max_rpm).clamp(0.0, 1.0)).unwrap_or(0.0);
                widgets::segmented_meter_row(
                    ui,
                    "Fan 1 (CPU)",
                    &f1.map_or("N/A".to_string(), |r| format!("{} RPM", fmt_thousands(r))),
                    f1_frac,
                    22,
                    mode_acc,
                );
                ui.add_space(8.0);

                if features.fan_count != 1 {
                    let f2_frac = f2.map(|r| (r as f32 / max_rpm).clamp(0.0, 1.0)).unwrap_or(0.0);
                    widgets::segmented_meter_row(
                        ui,
                        "Fan 2 (GPU)",
                        &f2.map_or("N/A".to_string(), |r| format!("{} RPM", fmt_thousands(r))),
                        f2_frac,
                        22,
                        ACCENT_CYAN,
                    );
                    ui.add_space(8.0);
                }
            }

            if let Some((charge_pct, charging, ac_connected, _)) = bat_summary {
                let b_pct = charge_pct.unwrap_or(0);
                let b_lbl = if charging {
                    format!("{b_pct}% · CHG")
                } else if ac_connected {
                    format!("{b_pct}% · AC")
                } else {
                    format!("{b_pct}% · BAT")
                };
                widgets::segmented_meter_row(
                    ui,
                    "Battery Pack",
                    &b_lbl,
                    b_pct as f32 / 100.0,
                    22,
                    if charging { ACCENT_OK } else { SURFACE_LIGHT },
                );
            }
        });

        // Col 2: Quick Hardware Controls & Live Lighting Strip
        draw_quick_controls_card(&mut cols[1], backend, &features, active_tab);

        // Col 3: Rolling 60-Second Thermal Activity Block Heatmap (Reference 1 "Sales by hour" motif)
        theme::card(&mut cols[2], None, |ui| {
            theme::bento_header(ui, "Thermal Matrix", "Last 60s", |_| {});
            ui.add_space(10.0);

            let (peak, avg) = if backend.cpu_temp_hist.is_empty() {
                (cpu_t, cpu_t)
            } else {
                let mut mx = f32::MIN;
                let mut sum = 0.0f32;
                for &v in &backend.cpu_temp_hist {
                    if v > mx {
                        mx = v;
                    }
                    sum += v;
                }
                (Some(mx), Some(sum / backend.cpu_temp_hist.len() as f32))
            };

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(
                            peak.map_or("--°C".to_string(), |v| format!("{v:.0}°C")),
                        )
                        .font(theme::display(21.0))
                        .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new("PEAK · 60S WINDOW")
                            .font(theme::mono(10.0))
                            .color(TEXT_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(
                                avg.map_or("--°C".to_string(), |v| format!("{v:.1}°C")),
                            )
                            .font(theme::mono(13.0))
                            .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new("AVG / SEC")
                                .font(theme::mono(10.0))
                                .color(TEXT_MUTED),
                        );
                    });
                });
            });

            ui.add_space(10.0);
            widgets::block_heatmap(ui, &backend.cpu_temp_hist, 32.0, 92.0, mode_acc, 5, 12);
        });
    });
}

fn kpi_column(ui: &mut egui::Ui, label: &str, value: &str, sub: &str, value_col: Color32) {
    egui::Frame::new()
        .fill(BG_INSET)
        .stroke(Stroke::new(1.0, BORDER_HAIRLINE))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                egui::RichText::new(label)
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(value)
                        .font(theme::display(21.0))
                        .color(value_col),
                )
                .truncate(),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(sub)
                        .font(theme::mono(10.0))
                        .color(TEXT_SECONDARY),
                )
                .truncate(),
            );
        });
}

fn draw_quick_controls_card(
    ui: &mut egui::Ui,
    backend: &mut BackendClient,
    features: &hw_core::HardwareCapabilities,
    active_tab: &mut NavTab,
) {
    let snap = backend.telemetry.as_ref();
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Controls", "", |ui| {
            if features.lighting_tier != KeyboardLightTier::Unavailable
                && ui.small_button("LIGHTING ↗").clicked()
            {
                *active_tab = NavTab::Lighting;
            }
        });
        ui.add_space(8.0);

        let mut any_row = false;
        let sep = |ui: &mut egui::Ui, any: &mut bool| {
            if *any {
                ui.add_space(4.0);
                widgets::hairline_divider(ui);
                ui.add_space(4.0);
            }
            *any = true;
        };

        if features.conservation_mode {
            sep(ui, &mut any_row);
            let mut cons = snap.is_some_and(|s| s.battery.charge_mode == ChargeMode::Conservation);
            widgets::setting_row_w(ui, "Conservation", "Cap 75–80%", 44.0, |ui| {
                if widgets::toggle_switch(ui, &mut cons).changed() {
                    backend.send(BackendCmd::SetChargeMode(if cons {
                        ChargeMode::Conservation
                    } else {
                        ChargeMode::Normal
                    }));
                }
            });
        }

        if features.rapid_charge {
            sep(ui, &mut any_row);
            let mut rapid = snap.is_some_and(|s| s.battery.charge_mode == ChargeMode::RapidCharge);
            widgets::setting_row_w(ui, "Rapid Charge", "Fast charging", 44.0, |ui| {
                if widgets::toggle_switch(ui, &mut rapid).changed() {
                    backend.send(BackendCmd::SetChargeMode(if rapid {
                        ChargeMode::RapidCharge
                    } else {
                        ChargeMode::Normal
                    }));
                }
            });
        }

        if features.thinkpad_charge_thresholds {
            sep(ui, &mut any_row);
            let th = backend.thinkpad_thresholds.unwrap_or_default();
            widgets::setting_row_w(ui, "Charge Limits", "ThinkPad", 110.0, |ui| {
                if ui.small_button("EDIT").clicked() {
                    *active_tab = NavTab::Power;
                }
                widgets::pill_badge(ui, &format!("{}–{}%", th.start_pct, th.stop_pct), Some(ACCENT_OK));
            });
        }

        if features.always_on_usb {
            sep(ui, &mut any_row);
            let mut usb = snap
                .and_then(|s| s.battery.always_on_usb)
                .or(backend.thinkpad_always_on_usb)
                .unwrap_or(false);
            widgets::setting_row_w(ui, "Always-On USB", "Sleep power", 44.0, |ui| {
                if widgets::toggle_switch(ui, &mut usb).changed() {
                    backend.send(BackendCmd::SetAlwaysOnUsb(usb));
                }
            });
        }

        if features.refresh_rate_control {
            sep(ui, &mut any_row);
            let rates = backend.report.device.display_modes.available_hz.clone();
            let cur = backend.display.current_refresh_hz.unwrap_or(0);
            let opts: Vec<(u32, String)> = rates.iter().map(|&hz| (hz, format!("{hz}Hz"))).collect();
            let seg_opts: Vec<(u32, &str, Option<Color32>)> =
                opts.iter().map(|(hz, s)| (*hz, s.as_str(), None)).collect();
            if let Some(hz) = widgets::segmented_bar(ui, &seg_opts, cur) {
                backend.send(BackendCmd::SetRefreshRate(hz));
            }
        }

        if features.lighting_tier != KeyboardLightTier::Unavailable {
            sep(ui, &mut any_row);
            if features.lighting_tier.is_rgb() {
                draw_mini_rgb_strip(ui, backend);
                ui.add_space(6.0);
                let active_id = backend.lighting_store.active_id.clone();
                let opts = [
                    ("off", "OFF", None),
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
                    (WhiteBacklightLevel::Off, "OFF", None),
                    (WhiteBacklightLevel::Low, "LOW", None),
                    (WhiteBacklightLevel::High, "HIGH", None),
                    (WhiteBacklightLevel::Auto, "AUTO", None),
                ];
                if let Some(lvl) = widgets::segmented_bar(ui, &opts, backend.white_level) {
                    backend.send(BackendCmd::SetWhiteBacklight(lvl));
                }
            }
        }

        if !any_row {
            ui.label(
                egui::RichText::new("Hardware telemetry online.")
                    .font(theme::mono(11.5))
                    .color(TEXT_SECONDARY),
            );
        }
    });
}

fn draw_mini_rgb_strip(ui: &mut egui::Ui, backend: &BackendClient) {
    let avail_w = ui.available_width().max(140.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 16.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    let is_off = backend.lighting_store.active_id == "off";
    let inner = rect.shrink(3.0);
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
            Color32::from_rgb(24, 26, 33)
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
            CornerRadius::same(1),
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
