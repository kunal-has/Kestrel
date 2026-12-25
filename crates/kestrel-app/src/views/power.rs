//! Power & Battery — Sculpted Matte Bento view:
//! 1. Hero Card: Giant charge %, segmented battery cell gauge, 8-metric SetupAPI telemetry grid,
//!    and live wattage sparkline
//! 2. Adaptive Charge & USB Controls (`Normal / Conservation / Rapid` OR ThinkPad `Start / Stop %`
//!    thresholds, `Always-On USB`, `Flip to Boot`)
//! 3. Optional AC / Battery Automation Rules.

use eframe::egui;
use hw_core::{ChargeMode, ThermalMode, ThinkPadChargeThresholds};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_QUIET, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient) {
    let features = backend.report.device.features.clone();
    let thermal_tier = features.thermal_control_tier;
    let bat = backend.telemetry.as_ref().map(|t| t.battery.clone());

    let sub = if let Some(ref b) = bat.as_ref().filter(|b| b.present) {
        if b.ac_connected {
            if b.charging {
                "AC Connected · Charging"
            } else {
                "AC Connected · Protected"
            }
        } else {
            "On Battery Power"
        }
    } else {
        "Win32 SetupAPI diagnostics"
    };

    // 1. Hero Battery Telemetry Bento Card
    theme::hero_card(ui, Some(ACCENT_OK), |ui| {
        theme::bento_header(ui, "Power & Battery", sub, |ui| {
            if let Some(ref b) = bat.as_ref().filter(|b| b.present) {
                if let Some(mins) =
                    b.estimated_minutes_remaining.filter(|&m| m > 0 && !b.ac_connected)
                {
                    let hrs = mins / 60;
                    let rem = mins % 60;
                    widgets::pill_badge(
                        ui,
                        &format!("~{hrs}h {rem:02}m left"),
                        Some(ACCENT_CUSTOM),
                    );
                }
            }
        });
        ui.add_space(12.0);

        if bat.as_ref().is_none_or(|b| !b.present) {
            ui.label(
                egui::RichText::new("No battery detected or running on AC desktop power.")
                    .font(theme::sans(12.0))
                    .color(TEXT_SECONDARY),
            );
        } else if let Some(ref b) = bat {
            let pct = b.charge_pct.unwrap_or(0);
            let cap_marker = if b.charge_mode == ChargeMode::Conservation {
                Some(80)
            } else {
                backend.thinkpad_thresholds.map(|t| t.stop_pct)
            };
            let start_marker = backend.thinkpad_thresholds.map(|t| t.start_pct);

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{pct}%"))
                        .font(theme::mono(26.0))
                        .color(TEXT_PRIMARY)
                        .strong(),
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    widgets::battery_cell_bar(
                        ui,
                        pct,
                        b.charging,
                        b.ac_connected,
                        cap_marker,
                        start_marker,
                    );
                });
            });

            ui.add_space(12.0);
            ui.columns(4, |cols| {
                kv(
                    &mut cols[0],
                    "CHARGE RATE",
                    &b.charge_rate_watts
                        .map_or("N/A".into(), |w| format!("{w:+.1} W")),
                );
                kv(
                    &mut cols[1],
                    "HEALTH",
                    &b.health_pct.map_or("N/A".into(), |h| format!("{h:.1}%")),
                );
                kv(
                    &mut cols[2],
                    "WEAR LEVEL",
                    &b.wear_level_pct.map_or("N/A".into(), |w| format!("{w:.1}%")),
                );
                kv(
                    &mut cols[3],
                    "CYCLES",
                    &b.cycle_count.map_or("N/A".into(), |c| c.to_string()),
                );
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            ui.columns(4, |cols| {
                kv(
                    &mut cols[0],
                    "DESIGN / FULL",
                    &format!(
                        "{} / {}",
                        b.design_capacity_mwh
                            .map_or("N/A".into(), |v| format!("{:.1}Wh", v as f32 / 1000.0)),
                        b.full_charge_capacity_mwh
                            .map_or("N/A".into(), |v| format!("{:.1}Wh", v as f32 / 1000.0))
                    ),
                );
                kv(
                    &mut cols[1],
                    "CELL TEMP",
                    &b.cell_temp_c
                        .map_or("N/A".into(), |t| format!("{t:.1}°C")),
                );
                kv(
                    &mut cols[2],
                    "VOLTAGE",
                    &b.voltage_mv
                        .map_or("N/A".into(), |v| format!("{:.2} V", v as f32 / 1000.0)),
                );
                kv(&mut cols[3], "MODE", b.charge_mode.label());
            });

            if !backend.bat_watt_hist.is_empty() {
                ui.add_space(10.0);
                let watt_acc = if b.charging { ACCENT_OK } else { ACCENT_QUIET };
                widgets::draw_sparkline(ui, &backend.bat_watt_hist, -65.0, 95.0, watt_acc, 36.0);
            }

            if b.manufacturer.is_some() || b.device_name.is_some() {
                ui.add_space(6.0);
                let id_line = format!(
                    "Pack: {} {}",
                    b.manufacturer.as_deref().unwrap_or(""),
                    b.device_name.as_deref().unwrap_or(""),
                );
                ui.label(
                    egui::RichText::new(id_line)
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
            }
        }
    });

    ui.add_space(12.0);

    // 2. Adaptive Charge & USB Controls
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Charge & USB", "Hardware charge protection", |_| {});
        ui.add_space(10.0);

        if features.conservation_mode || features.rapid_charge {
            let cur = bat
                .as_ref()
                .map(|b| b.charge_mode)
                .unwrap_or(ChargeMode::Normal);
            ui.label(
                egui::RichText::new("Charge Mode")
                    .font(theme::sans(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(
                    "Conservation caps battery at 75–80%; Rapid Charge enables high-current charging",
                )
                .font(theme::sans(10.8))
                .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            let mut opts = vec![(ChargeMode::Normal, "Normal", None)];
            if features.conservation_mode {
                opts.push((ChargeMode::Conservation, "Conservation", Some(ACCENT_OK)));
            }
            if features.rapid_charge {
                opts.push((ChargeMode::RapidCharge, "Rapid Charge", Some(ACCENT_QUIET)));
            }
            if let Some(m) = widgets::segmented_bar(ui, &opts, cur) {
                backend.send(BackendCmd::SetChargeMode(m));
            }
            if features.always_on_usb || features.flip_to_boot {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
        } else if features.thinkpad_charge_thresholds {
            let mut th = backend.thinkpad_thresholds.unwrap_or_default();
            let mut start_f = th.start_pct as f32;
            let mut stop_f = th.stop_pct as f32;
            let mut th_changed = false;
            widgets::setting_row_w(
                ui,
                "ThinkPad Charge Thresholds",
                "Written to Lenovo Power Manager (PWRMGRV / IBMPmDrv)",
                240.0,
                |ui| {
                    if ui.small_button("Reset 100%").clicked() {
                        let full = ThinkPadChargeThresholds {
                            start_pct: 95,
                            stop_pct: 100,
                        };
                        backend.thinkpad_thresholds = Some(full);
                        backend.send(BackendCmd::SetThinkPadThresholds(full));
                    }
                    if ui.small_button("Apply").clicked() {
                        backend.send(BackendCmd::SetThinkPadThresholds(th));
                    }
                    ui.label(
                        egui::RichText::new(format!("{}–{}%", th.start_pct, th.stop_pct))
                            .font(theme::mono(11.5))
                            .color(TEXT_PRIMARY),
                    );
                },
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Start below")
                        .font(theme::sans(11.5))
                        .color(TEXT_SECONDARY),
                );
                if widgets::hairline_slider_f32(ui, &mut start_f, 20.0..=95.0, 150.0, ACCENT_QUIET)
                    .changed()
                {
                    th.start_pct = start_f.round() as u8;
                    if th.stop_pct < th.start_pct.saturating_add(5) {
                        th.stop_pct = th.start_pct.saturating_add(5).min(100);
                    }
                    th_changed = true;
                }
                ui.label(
                    egui::RichText::new(format!("{}%", th.start_pct))
                        .font(theme::mono(11.0))
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Stop at")
                        .font(theme::sans(11.5))
                        .color(TEXT_SECONDARY),
                );
                if widgets::hairline_slider_f32(ui, &mut stop_f, 25.0..=100.0, 150.0, ACCENT_OK)
                    .changed()
                {
                    th.stop_pct = stop_f.round() as u8;
                    if th.start_pct.saturating_add(5) > th.stop_pct {
                        th.start_pct = th.stop_pct.saturating_sub(5).max(20);
                    }
                    th_changed = true;
                }
                ui.label(
                    egui::RichText::new(format!("{}%", th.stop_pct))
                        .font(theme::mono(11.0))
                        .color(TEXT_PRIMARY),
                );
            });
            if th_changed {
                backend.thinkpad_thresholds = Some(th);
            }
            if features.always_on_usb || features.flip_to_boot {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
        } else {
            ui.label(
                egui::RichText::new("Charge mode toggles require Lenovo EnergyDrv (AcpiVpc.sys), WMI GameZone charge control, or ThinkPad Power Manager (PWRMGRV / IBMPmDrv).")
                    .font(theme::sans(11.5))
                    .color(TEXT_SECONDARY),
            );
            if features.always_on_usb || features.flip_to_boot {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
        }

        if features.always_on_usb {
            let mut usb = bat
                .as_ref()
                .and_then(|b| b.always_on_usb)
                .or(backend.thinkpad_always_on_usb)
                .unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Always-On USB",
                "Power USB ports for charging during sleep/shutdown",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut usb).changed() {
                        backend.send(BackendCmd::SetAlwaysOnUsb(usb));
                    }
                },
            );
        }

        if features.flip_to_boot {
            if features.always_on_usb {
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
            }
            let mut ftb = backend.thinkpad_flip_to_boot.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Flip to Boot",
                "Automatically power on when opening the laptop lid",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut ftb).changed() {
                        backend.thinkpad_flip_to_boot = Some(ftb);
                        backend.send(BackendCmd::SetFlipToBoot(ftb));
                    }
                },
            );
        }
    });

    ui.add_space(12.0);

    // 3. Optional AC / Battery Automation Rules
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Power Automation", "Optional AC / Battery rules", |_| {});
        ui.add_space(8.0);
        let mut changed = false;
        widgets::setting_row_w(
            ui,
            "Enable Power Source Rules",
            "Automatically switch thermal profile and refresh rate on AC plug/unplug",
            56.0,
            |ui| {
                if widgets::toggle_switch(ui, &mut backend.power_rules.enabled).changed() {
                    changed = true;
                }
            },
        );
        if backend.power_rules.enabled {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            let rates = backend.report.device.display_modes.available_hz.clone();
            ui.columns(2, |cols| {
                cols[0].label(
                    egui::RichText::new("ON AC ADAPTER")
                        .font(theme::sans(10.0))
                        .color(ACCENT_OK)
                        .strong(),
                );
                cols[0].add_space(4.0);
                cols[0].horizontal_wrapped(|ui| {
                    for m in [
                        ThermalMode::Quiet,
                        ThermalMode::Balanced,
                        ThermalMode::Performance,
                    ] {
                        if ui
                            .selectable_label(
                                backend.power_rules.on_ac.thermal_mode == m,
                                thermal_tier.mode_label(m),
                            )
                            .clicked()
                        {
                            backend.power_rules.on_ac.thermal_mode = m;
                            changed = true;
                        }
                    }
                });
                if !rates.is_empty() {
                    cols[0].add_space(4.0);
                    cols[0].horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("Hz:")
                                .font(theme::mono(10.5))
                                .color(TEXT_SECONDARY),
                        );
                        if ui
                            .selectable_label(
                                backend.power_rules.on_ac.refresh_rate_hz.is_none(),
                                "Keep",
                            )
                            .clicked()
                        {
                            backend.power_rules.on_ac.refresh_rate_hz = None;
                            changed = true;
                        }
                        for hz in &rates {
                            if ui
                                .selectable_label(
                                    backend.power_rules.on_ac.refresh_rate_hz == Some(*hz),
                                    format!("{hz}"),
                                )
                                .clicked()
                            {
                                backend.power_rules.on_ac.refresh_rate_hz = Some(*hz);
                                changed = true;
                            }
                        }
                    });
                }

                cols[1].label(
                    egui::RichText::new("ON BATTERY")
                        .font(theme::sans(10.0))
                        .color(ACCENT_CUSTOM)
                        .strong(),
                );
                cols[1].add_space(4.0);
                cols[1].horizontal_wrapped(|ui| {
                    for m in [
                        ThermalMode::Quiet,
                        ThermalMode::Balanced,
                        ThermalMode::Performance,
                    ] {
                        if ui
                            .selectable_label(
                                backend.power_rules.on_battery.thermal_mode == m,
                                thermal_tier.mode_label(m),
                            )
                            .clicked()
                        {
                            backend.power_rules.on_battery.thermal_mode = m;
                            changed = true;
                        }
                    }
                });
                if !rates.is_empty() {
                    cols[1].add_space(4.0);
                    cols[1].horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("Hz:")
                                .font(theme::mono(10.5))
                                .color(TEXT_SECONDARY),
                        );
                        if ui
                            .selectable_label(
                                backend.power_rules.on_battery.refresh_rate_hz.is_none(),
                                "Keep",
                            )
                            .clicked()
                        {
                            backend.power_rules.on_battery.refresh_rate_hz = None;
                            changed = true;
                        }
                        for hz in &rates {
                            if ui
                                .selectable_label(
                                    backend.power_rules.on_battery.refresh_rate_hz == Some(*hz),
                                    format!("{hz}"),
                                )
                                .clicked()
                            {
                                backend.power_rules.on_battery.refresh_rate_hz = Some(*hz);
                                changed = true;
                            }
                        }
                    });
                }
            });
        }
        if changed {
            backend.send(BackendCmd::SavePowerRules(backend.power_rules.clone()));
        }
    });
}

fn kv(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(theme::sans(9.5))
                .color(TEXT_MUTED),
        );
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(value)
                    .font(theme::mono(13.5))
                    .color(TEXT_PRIMARY),
            )
            .truncate(),
        );
    });
}
