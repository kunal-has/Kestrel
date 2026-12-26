//! Clean, airy website-inspired Overview dashboard:
//! - Top Hero Frosted-Glass Slab: laptop identity, 4 minimalist circular ring gauges
//!   (CPU, GPU, Fans, Battery), and 1-click floating Thermal Mode pill selector
//! - Bottom 2-Column Clean Glass Cards: Quick Hardware Controls + System & Lighting Snapshot.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};
use hw_core::{ChargeMode, KeyboardLightTier, WhiteBacklightLevel};

use crate::app::NavTab;
use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_CYAN, ACCENT_OK, ACCENT_PERF, BG_INSET, BORDER_PILL, SURFACE_LIGHT,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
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

    let model_subtitle = if backend.ready {
        format!("{}  ·  {}", smbios.model, tier.label())
    } else {
        "Detecting Lenovo hardware...".to_string()
    };

    // -------------------------------------------------------------------------
    // 1. HERO FROSTED-GLASS SLAB (4 Clean Ring Gauges + 1-Click Thermal Mode)
    // -------------------------------------------------------------------------
    theme::hero_card(ui, Some(mode_acc), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    egui::RichText::new("MISSION CONTROL")
                        .font(theme::display(21.0))
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(&model_subtitle)
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::inverted_pill(ui, tier.mode_label(backend.active_thermal_mode));
                if let Some(hz) = backend.display.current_refresh_hz {
                    widgets::pill_badge(ui, &format!("{hz} Hz"), None);
                }
            });
        });

        ui.add_space(18.0);

        // 4 Clean Minimal Circular Ring Gauges (exact website Footprint aesthetic)
        ui.columns(4, |cols| {
            // 1. CPU
            let cpu_val = cpu_t.map_or("--".to_string(), |v| format!("{v:.0}°C"));
            let cpu_sub = cpu_load.map_or("IDLE".to_string(), |l| format!("{l:.0}% LOAD"));
            let cpu_col = match cpu_t {
                Some(t) if t >= 88.0 => ACCENT_PERF,
                Some(t) if t >= 75.0 => ACCENT_CUSTOM,
                _ => SURFACE_LIGHT,
            };
            widgets::clean_ring_gauge(
                &mut cols[0],
                "CPU",
                &cpu_val,
                &cpu_sub,
                cpu_t.map(|t| ((t - 25.0) / 75.0).clamp(0.0, 1.0)),
                cpu_col,
            );

            // 2. GPU
            let (gpu_val, gpu_sub, gpu_prog, gpu_col) = if !features.has_discrete_gpu {
                ("iGPU".to_string(), "INTEGRATED".to_string(), Some(0.18), TEXT_SECONDARY)
            } else if gpu_sleeping {
                ("D3cold".to_string(), "SLEEPING".to_string(), Some(0.12), ACCENT_OK)
            } else {
                (
                    gpu_t.map_or("--".to_string(), |v| format!("{v:.0}°C")),
                    gpu_w.map_or("ACTIVE".to_string(), |w| format!("{w:.0}W DRAW")),
                    gpu_t.map(|t| ((t - 25.0) / 70.0).clamp(0.0, 1.0)),
                    match gpu_t {
                        Some(t) if t >= 82.0 => ACCENT_PERF,
                        Some(t) if t >= 72.0 => ACCENT_CUSTOM,
                        _ => SURFACE_LIGHT,
                    },
                )
            };
            widgets::clean_ring_gauge(&mut cols[1], "GPU", &gpu_val, &gpu_sub, gpu_prog, gpu_col);

            // 3. FANS
            let fan_val = f1.map_or("AUTO".to_string(), fmt_thousands);
            let fan_sub = match (f1, f2) {
                (Some(_), Some(r2)) => format!("F2 {} RPM", fmt_thousands(r2)),
                (Some(_), None) => "RPM".to_string(),
                _ => "BIOS MANAGED".to_string(),
            };
            widgets::clean_ring_gauge(
                &mut cols[2],
                "FANS",
                &fan_val,
                &fan_sub,
                f1.map(|r| (r as f32 / max_rpm).clamp(0.0, 1.0)),
                SURFACE_LIGHT,
            );

            // 4. BATTERY
            let (bat_val, bat_sub, bat_prog, bat_col) = bat_summary
                .map(|(pct, charging, ac, watts)| {
                    let v = pct.map_or("--%".to_string(), |p| format!("{p}%"));
                    let s = match watts {
                        Some(w) => format!("{w:+.1}W"),
                        None if ac => "AC LINE".to_string(),
                        None => "ON BATTERY".to_string(),
                    };
                    let c = if charging {
                        ACCENT_OK
                    } else if pct.is_some_and(|p| p <= 20) {
                        ACCENT_PERF
                    } else {
                        SURFACE_LIGHT
                    };
                    (v, s, pct.map(|p| p as f32 / 100.0), c)
                })
                .unwrap_or_else(|| ("AC".to_string(), "PLUGGED IN".to_string(), Some(1.0), SURFACE_LIGHT));
            widgets::clean_ring_gauge(&mut cols[3], "POWER", &bat_val, &bat_sub, bat_prog, bat_col);
        });

        ui.add_space(18.0);
        widgets::hairline_divider(ui);
        ui.add_space(14.0);

        // 1-Click Floating Thermal Mode Pill Selector
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("THERMAL MODE")
                    .font(theme::mono(10.0))
                    .color(TEXT_MUTED),
            );
            ui.add_space(10.0);
            let opts: Vec<_> = tier
                .mode_options()
                .iter()
                .map(|&(m, lbl)| (m, lbl, Some(theme::thermal_accent(m))))
                .collect();
            if let Some(m) = widgets::segmented_bar(ui, &opts, backend.active_thermal_mode) {
                backend.send(BackendCmd::SetThermalMode(m));
            }
        });
    });

    ui.add_space(16.0);

    // -------------------------------------------------------------------------
    // 2. BOTTOM 2-COLUMN CLEAN GLASS CARDS (Quick Controls + Studio Shortcuts)
    // -------------------------------------------------------------------------
    let avail_w = ui.available_width().max(600.0);
    let gap = 16.0;
    let col_w = ((avail_w - gap) * 0.5).floor();

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // Left: Quick Hardware Controls
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                theme::card(ui, None, |ui| {
                    theme::bento_header(ui, "Quick Controls", "Direct EC", |_| {});
                    ui.add_space(14.0);

                    let bat_charge_mode = backend
                        .telemetry
                        .as_ref()
                        .map(|s| s.battery.charge_mode);
                    let cur_usb = backend
                        .telemetry
                        .as_ref()
                        .and_then(|s| s.battery.always_on_usb)
                        .or(backend.thinkpad_always_on_usb)
                        .unwrap_or(false);

                    if features.thinkpad_charge_thresholds {
                        let th = backend.thinkpad_thresholds.unwrap_or_default();
                        widgets::setting_row_w(
                            ui,
                            "Battery Thresholds",
                            "ThinkPad charge stop limit",
                            130.0,
                            |ui| {
                                if ui.small_button("Configure").clicked() {
                                    *active_tab = NavTab::Power;
                                }
                                widgets::pill_badge(
                                    ui,
                                    &format!("{}–{}%", th.start_pct, th.stop_pct),
                                    Some(ACCENT_OK),
                                );
                            },
                        );
                    } else if features.conservation_mode {
                        let mut cons = bat_charge_mode == Some(ChargeMode::Conservation);
                        widgets::setting_row_w(
                            ui,
                            "Conservation Mode",
                            "Cap charge at 75–80% for battery longevity",
                            54.0,
                            |ui| {
                                if widgets::toggle_switch(ui, &mut cons).changed() {
                                    let next = if cons {
                                        ChargeMode::Conservation
                                    } else {
                                        ChargeMode::Normal
                                    };
                                    backend.send(BackendCmd::SetChargeMode(next));
                                }
                            },
                        );
                    }

                    if features.rapid_charge {
                        ui.add_space(6.0);
                        let mut rapid = bat_charge_mode == Some(ChargeMode::RapidCharge);
                        widgets::setting_row_w(
                            ui,
                            "Rapid Charge",
                            "High-speed AC charging",
                            54.0,
                            |ui| {
                                if widgets::toggle_switch(ui, &mut rapid).changed() {
                                    let next = if rapid {
                                        ChargeMode::RapidCharge
                                    } else {
                                        ChargeMode::Normal
                                    };
                                    backend.send(BackendCmd::SetChargeMode(next));
                                }
                            },
                        );
                    }

                    if features.fan_full_speed_supported {
                        ui.add_space(6.0);
                        let mut full_spd = backend.fan_status.mode == hw_core::FanMode::FullSpeed;
                        widgets::setting_row_w(
                            ui,
                            "Full Fan Speed",
                            "Max cooling override",
                            54.0,
                            |ui| {
                                if widgets::toggle_switch(ui, &mut full_spd).changed() {
                                    backend.send(BackendCmd::SetFanMode(if full_spd {
                                        hw_core::FanMode::FullSpeed
                                    } else {
                                        hw_core::FanMode::BiosAuto
                                    }));
                                }
                            },
                        );
                    }

                    if features.always_on_usb {
                        ui.add_space(6.0);
                        let mut usb = cur_usb;
                        widgets::setting_row_w(
                            ui,
                            "Always-On USB",
                            "Power USB ports while sleeping",
                            54.0,
                            |ui| {
                                if widgets::toggle_switch(ui, &mut usb).changed() {
                                    backend.send(BackendCmd::SetAlwaysOnUsb(usb));
                                }
                            },
                        );
                    }

                    // Clean Keyboard Lighting Quick Row
                    if features.lighting_tier != KeyboardLightTier::Unavailable {
                        ui.add_space(10.0);
                        widgets::hairline_divider(ui);
                        ui.add_space(12.0);
                        if features.lighting_tier.is_rgb() {
                            let prof_name = backend.lighting_store.active_profile().name.clone();
                            let zones = backend.lighting_store.active_profile().zones;
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Keyboard RGB")
                                        .font(theme::mono(11.5))
                                        .color(TEXT_PRIMARY),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Cycle Slot").clicked() {
                                            backend.send(BackendCmd::CycleLightingSlot);
                                        }
                                        widgets::pill_badge(ui, &prof_name, Some(ACCENT_CYAN));
                                    },
                                );
                            });
                            ui.add_space(8.0);
                            draw_soft_rgb_bar(ui, &zones);
                        } else {
                            let opts = [
                                (WhiteBacklightLevel::Off, "Off", None),
                                (WhiteBacklightLevel::Low, "Low", None),
                                (WhiteBacklightLevel::High, "High", None),
                            ];
                            if let Some(lvl) =
                                widgets::segmented_bar(ui, &opts, backend.white_level)
                            {
                                backend.send(BackendCmd::SetWhiteBacklight(lvl));
                            }
                        }
                    }
                });
            },
        );

        // Right: Clean System Snapshot & Studio Actions
        ui.allocate_ui_with_layout(
            Vec2::new(col_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                theme::card(ui, None, |ui| {
                    theme::bento_header(ui, "System", "Live snapshot", |_| {});
                    ui.add_space(14.0);

                    clean_kv_row(
                        ui,
                        "Chassis",
                        if smbios.mtm.is_empty() {
                            &smbios.model
                        } else {
                            &smbios.mtm
                        },
                    );
                    clean_kv_row(
                        ui,
                        "Display",
                        &backend
                            .display
                            .current_refresh_hz
                            .map_or("Native".to_string(), |hz| format!("{hz} Hz")),
                    );
                    clean_kv_row(
                        ui,
                        "Fan Control",
                        match backend.fan_status.mode {
                            hw_core::FanMode::BiosAuto => "BIOS Auto",
                            hw_core::FanMode::CustomCurve => "Custom Curve",
                            hw_core::FanMode::FullSpeed => "Full Speed",
                        },
                    );
                    clean_kv_row(
                        ui,
                        "Software",
                        &match &backend.update_status {
                            crate::updater::UpdateStatus::Available(r) => {
                                format!("Update {} ready", r.tag_name)
                            }
                            crate::updater::UpdateStatus::UpToDate { .. } => {
                                format!("v{} · Up to date", crate::updater::CURRENT_VERSION)
                            }
                            _ => format!("v{}", crate::updater::CURRENT_VERSION),
                        },
                    );

                    ui.add_space(16.0);
                    ui.horizontal_wrapped(|ui| {
                        if widgets::star_action_capsule(ui, "Thermal Studio", 152.0).clicked() {
                            *active_tab = NavTab::Thermal;
                        }
                        if ui
                            .add_sized(
                                Vec2::new(102.0, 34.0),
                                egui::Button::new(
                                    egui::RichText::new("TUNING")
                                        .font(theme::mono(10.0))
                                        .color(TEXT_PRIMARY),
                                )
                                .corner_radius(CornerRadius::same(255)),
                            )
                            .clicked()
                        {
                            *active_tab = NavTab::Tuning;
                        }
                        if features.lighting_tier != KeyboardLightTier::Unavailable
                            && ui
                                .add_sized(
                                    Vec2::new(118.0, 34.0),
                                    egui::Button::new(
                                        egui::RichText::new("LIGHTING LAB")
                                            .font(theme::mono(10.0))
                                            .color(TEXT_PRIMARY),
                                    )
                                    .corner_radius(CornerRadius::same(255)),
                                )
                                .clicked()
                        {
                            *active_tab = NavTab::Lighting;
                        }
                    });
                });
            },
        );
    });

    ui.add_space(16.0);

    // -------------------------------------------------------------------------
    // 3. LAPTOP CAPABILITY MATRIX (Clearly differentiates what THIS laptop supports)
    // -------------------------------------------------------------------------
    theme::card(ui, None, |ui| {
        theme::bento_header(
            ui,
            "Device Capabilities",
            &format!("{} · Probed live from hardware", smbios.family.label()),
            |_| {},
        );
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            cap_chip(ui, &format!("Thermal: {}", tier.label()), features.thermal_mode_control);
            cap_chip(
                ui,
                if features.fan_curve_editable {
                    "Fan Curve: Editable"
                } else if features.fan_rpm_readable {
                    "Fans: RPM Read-Only"
                } else {
                    "Fans: BIOS Auto"
                },
                features.fan_curve_editable,
            );
            cap_chip(
                ui,
                &format!("Keyboard: {}", features.lighting_tier.label()),
                features.lighting_tier != KeyboardLightTier::Unavailable,
            );
            cap_chip(
                ui,
                if features.thinkpad_charge_thresholds {
                    "Battery: Start/Stop %"
                } else if features.conservation_mode {
                    "Battery: Conservation"
                } else {
                    "Battery: Monitor Only"
                },
                features.thinkpad_charge_thresholds || features.conservation_mode,
            );
            cap_chip(
                ui,
                if features.gpu_mode_switch {
                    "GPU MUX: Supported"
                } else {
                    "GPU MUX: Not Present"
                },
                features.gpu_mode_switch,
            );
            cap_chip(
                ui,
                if features.gpu_tuning_supported {
                    "GPU Tuning: NVML"
                } else {
                    "GPU Tuning: iGPU / Locked"
                },
                features.gpu_tuning_supported,
            );
        });
    });
}

fn cap_chip(ui: &mut egui::Ui, text: &str, supported: bool) {
    widgets::pill_badge(
        ui,
        text,
        Some(if supported { ACCENT_OK } else { TEXT_MUTED }),
    );
}

fn clean_kv_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(theme::mono(11.5))
                .color(TEXT_SECONDARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(value)
                        .font(theme::mono(11.5))
                        .color(TEXT_PRIMARY),
                )
                .truncate(),
            );
        });
    });
    ui.add_space(6.0);
}

fn draw_soft_rgb_bar(ui: &mut egui::Ui, zones: &[hw_core::RgbColor; 4]) {
    let w = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 10.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(255), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(255),
        Stroke::new(1.0, BORDER_PILL),
        egui::StrokeKind::Inside,
    );
    let inner = rect.shrink(2.0);
    let gap = 3.0;
    let zw = ((inner.width() - gap * 3.0) / 4.0).max(8.0);
    for (i, z) in zones.iter().enumerate() {
        let x0 = inner.min.x + i as f32 * (zw + gap);
        let seg = Rect::from_min_size(Pos2::new(x0, inner.min.y), Vec2::new(zw, inner.height()));
        let col = if z.r == 0 && z.g == 0 && z.b == 0 {
            Color32::from_rgb(0x1C, 0x1E, 0x26)
        } else {
            Color32::from_rgb(z.r, z.g, z.b)
        };
        p.rect_filled(seg, CornerRadius::same(255), col);
    }
}

pub fn fmt_thousands(n: u32) -> String {
    if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}
