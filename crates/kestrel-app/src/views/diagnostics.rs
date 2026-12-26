//! Diagnostics view (all technical readouts live here):
//! - Top action bar: `Refresh Probe` + `Copy Diagnostics Report` (plain-text clipboard dump)
//! - Card 1: 4-column Platform & Active Backends Grid + Live Screen Sync Sample RGB strip
//! - Card 2: 1s Live Raw Sensor Probe Table
//! - Card 3: Conflict Guard (Windows Dynamic Lighting, Lenovo services, `\Lenovo\` tasks)
//! - Card 4: Collapsible WMI Method & Fan Table Inspector (plus last 64B `Fan_Set_Table` payload)
//! - Card 5: Live Self-Tests + Scrollable Monospace Log

use eframe::egui::{self, Color32, CornerRadius, Vec2};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient) {
    // Top Bento Action Card (handle mutable banner update before borrowing `backend.report`)
    let mut copy_clicked = false;
    theme::hero_card(ui, None, |ui| {
        theme::bento_header(
            ui,
            "Diagnostics",
            "WMI / HID / EnergyDrv probe inspector & self-tests",
            |ui| {
                if ui.small_button("Copy Report").clicked() {
                    copy_clicked = true;
                }
                if ui.small_button("Refresh Probe").clicked() {
                    backend.send(BackendCmd::RefreshProbe);
                }
            },
        );
    });
    if copy_clicked {
        let dump = build_report_text(backend);
        ui.ctx().copy_text(dump);
        backend.banner_info = Some("Diagnostics report copied to clipboard".to_string());
    }
    ui.add_space(12.0);

    let dev = &backend.report.device;

    // Card 1 — Platform & Active Backends Grid (4 clean columns)
    theme::section_label(ui, "Platform & Active Backends");
    ui.add_space(6.0);
    theme::card(ui, None, |ui| {
        let running_svcs: Vec<&str> = backend
            .services
            .iter()
            .filter(|s| s.state.eq_ignore_ascii_case("Running"))
            .map(|s| s.service_name.as_str())
            .collect();
        let svcs_joined = if running_svcs.is_empty() {
            "None running".to_string()
        } else {
            running_svcs.join(", ")
        };
        let display_summary = format!(
            "{}x{} ({} modes)",
            dev.display_modes.width,
            dev.display_modes.height,
            dev.display_modes.available_hz.len()
        );
        let snap = backend.telemetry.as_ref();
        let commit_str = backend
            .lighting_frame
            .as_ref()
            .map(|f| format!("{:.2} ms @ {} Hz", f.commit_ms, f.effective_hz))
            .unwrap_or_else(|| "Idle".to_string());

        ui.columns(4, |cols| {
            card_col(
                &mut cols[0],
                "SYSTEM",
                &[
                    ("Mfg", dev.smbios.manufacturer.as_str()),
                    ("Model", dev.smbios.model.as_str()),
                    ("Family", dev.smbios.family.label()),
                    ("MTM", dev.smbios.mtm.as_str()),
                    ("BIOS", dev.smbios.bios_version.as_str()),
                ],
            );
            card_col(
                &mut cols[1],
                "ELEVATION & CONFLICTS",
                &[
                    (
                        "Privilege",
                        if dev.backend_status.is_elevated {
                            "Administrator"
                        } else {
                            "Standard"
                        },
                    ),
                    (
                        "Dyn Lighting",
                        if backend.dynamic_lighting {
                            "Enabled (Conflict)"
                        } else {
                            "Disabled"
                        },
                    ),
                    ("Services", svcs_joined.as_str()),
                    ("Display", display_summary.as_str()),
                ],
            );
            card_col(
                &mut cols[2],
                "ACTIVE SENSOR SOURCES",
                &[
                    (
                        "CPU Temp",
                        snap.and_then(|s| s.temp_source.as_deref()).unwrap_or("N/A"),
                    ),
                    (
                        "GPU Temp",
                        snap.and_then(|s| s.gpu_source.as_deref())
                            .unwrap_or(if dev.gpu_topology.has_discrete_gpu {
                                "N/A"
                            } else {
                                "iGPU Only"
                            }),
                    ),
                    (
                        "Fan 1 RPM",
                        snap.and_then(|s| s.fan1_source.as_deref()).unwrap_or("N/A"),
                    ),
                    (
                        "Fan 2 RPM",
                        snap.and_then(|s| s.fan2_source.as_deref()).unwrap_or("N/A"),
                    ),
                ],
            );
            card_col(
                &mut cols[3],
                "LIGHTING & FAN TIERS",
                &[
                    ("Lighting", dev.lighting_tier.label()),
                    ("HID Latency", &commit_str),
                    ("Thermal", dev.features.thermal_control_tier.label()),
                    ("Fan Tier", dev.features.fan_control_tier.label()),
                ],
            );
        });
    });

    ui.add_space(10.0);

    // Live Screen Sync Sample RGB readout
    theme::card(ui, None, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Screen Sync Sample:")
                    .font(theme::sans(11.5))
                    .color(TEXT_SECONDARY),
            );
            if let Some(zones) = backend.lighting_frame.as_ref().and_then(|f| f.screen_sync_sample) {
                for (i, c) in zones.iter().enumerate() {
                    let (sw, _) = ui.allocate_exact_size(Vec2::splat(11.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        sw,
                        CornerRadius::same(2),
                        Color32::from_rgb(c.r, c.g, c.b),
                    );
                    ui.label(
                        egui::RichText::new(format!("Z{}({})", i + 1, c.to_hex()))
                            .font(theme::mono(11.0))
                            .color(TEXT_PRIMARY),
                    );
                    if i < 3 {
                        ui.add_space(6.0);
                    }
                }
            } else {
                ui.label(
                    egui::RichText::new("Inactive (select Screen Sync in Lighting)")
                        .font(theme::mono(11.0))
                        .color(TEXT_MUTED),
                );
            }
        });
    });

    ui.add_space(12.0);

    // Card 2 — Live Raw Sensor Probe Table (1s live refresh)
    theme::section_label(ui, "Live Raw Sensor Probe Table (1s Refresh)");
    ui.add_space(6.0);
    theme::card(ui, None, |ui| {
        let probes = backend
            .telemetry
            .as_ref()
            .map(|t| t.raw_probes.as_slice())
            .unwrap_or(&[]);
        if probes.is_empty() {
            ui.label(
                egui::RichText::new("Waiting for first 1s telemetry cycle...")
                    .font(theme::mono(11.0))
                    .color(TEXT_MUTED),
            );
        } else {
            egui::Grid::new("raw_sensor_probe_grid")
                .num_columns(4)
                .min_col_width(96.0)
                .spacing([16.0, 6.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("PROBE NAME").font(theme::sans(10.0)).color(TEXT_MUTED));
                    ui.label(egui::RichText::new("RAW VALUE").font(theme::sans(10.0)).color(TEXT_MUTED));
                    ui.label(egui::RichText::new("NORMALIZED").font(theme::sans(10.0)).color(TEXT_MUTED));
                    ui.label(egui::RichText::new("STATUS / HRESULT").font(theme::sans(10.0)).color(TEXT_MUTED));
                    ui.end_row();

                    for pr in probes {
                        ui.label(
                            egui::RichText::new(&pr.probe_name)
                                .font(theme::mono(10.5))
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(&pr.raw_value)
                                .font(theme::mono(10.5))
                                .color(TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(&pr.normalized_value)
                                .font(theme::mono(10.5))
                                .color(if pr.status_ok { ACCENT_OK } else { TEXT_MUTED }),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&pr.status_text)
                                    .font(theme::mono(10.0))
                                    .color(if pr.status_ok { TEXT_SECONDARY } else { ACCENT_CUSTOM }),
                            )
                            .wrap(),
                        );
                        ui.end_row();
                    }
                });
        }
    });

    ui.add_space(12.0);

    // Card 3 — Conflict Guard (moved from Hardware & Display)
    ui.horizontal(|ui| {
        theme::section_label(ui, "Conflict Guard");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Refresh").clicked() {
                backend.send(BackendCmd::RefreshSystemLists);
            }
        });
    });
    ui.add_space(6.0);
    theme::card(ui, None, |ui| {
        let mut dl = backend.dynamic_lighting;
        widgets::setting_row(
            ui,
            "Windows Dynamic Lighting",
            if dl {
                "Enabled — may fight Kestrel HID RGB writes"
            } else {
                "Disabled (recommended for HID RGB)"
            },
            |ui| {
                if widgets::toggle_switch(ui, &mut dl).changed() {
                    backend.send(BackendCmd::SetDynamicLighting(dl));
                }
            },
        );

        ui.separator();
        ui.label(
            egui::RichText::new("Lenovo Background Services")
                .font(theme::sans(11.5))
                .color(TEXT_SECONDARY),
        );
        ui.add_space(6.0);
        let avail_w = ui.available_width();
        let name_col_w = (avail_w - 205.0).max(220.0);
        for (idx, svc) in backend.services.clone().into_iter().enumerate() {
            let row_bg = if idx % 2 == 1 {
                Color32::from_rgba_unmultiplied(255, 255, 255, 6)
            } else {
                Color32::TRANSPARENT
            };
            egui::Frame::new()
                .fill(row_bg)
                .corner_radius(CornerRadius::same(2))
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(name_col_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.set_max_width(name_col_w);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&svc.display_name)
                                            .font(theme::sans(12.0))
                                            .color(if svc.installed {
                                                TEXT_PRIMARY
                                            } else {
                                                TEXT_MUTED
                                            }),
                                    )
                                    .wrap(),
                                )
                                .on_hover_text(format!("Service ID: {}", svc.service_name));
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if svc.installed {
                                let running = svc.state.eq_ignore_ascii_case("Running");
                                if ui
                                    .add_sized(
                                        [66.0, 22.0],
                                        egui::Button::new(
                                            egui::RichText::new(if running {
                                                "Pause"
                                            } else {
                                                "Restore"
                                            })
                                            .font(theme::sans(11.0)),
                                        ),
                                    )
                                    .clicked()
                                {
                                    backend.send(BackendCmd::SetServicePaused {
                                        name: svc.service_name.clone(),
                                        pause: running,
                                    });
                                }
                            } else {
                                ui.add_sized(
                                    [66.0, 22.0],
                                    egui::Label::new(
                                        egui::RichText::new("--")
                                            .font(theme::mono(10.0))
                                            .color(TEXT_MUTED),
                                    ),
                                );
                            }
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(&svc.state)
                                    .font(theme::mono(10.5))
                                    .color(if svc.state == "Running" {
                                        ACCENT_CUSTOM
                                    } else {
                                        TEXT_MUTED
                                    }),
                            );
                        });
                    });
                });
        }

        if !backend.tasks.is_empty() {
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Scheduled Tasks (\\Lenovo\\)")
                    .font(theme::sans(11.5))
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            let task_name_w = (ui.available_width() - 185.0).max(240.0);
            for (idx, task) in backend.tasks.clone().into_iter().enumerate() {
                let row_bg = if idx % 2 == 1 {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 6)
                } else {
                    Color32::TRANSPARENT
                };
                egui::Frame::new()
                    .fill(row_bg)
                    .corner_radius(CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(task_name_w, 0.0),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    ui.set_max_width(task_name_w);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&task.task_name)
                                                .font(theme::mono(11.0))
                                                .color(TEXT_PRIMARY),
                                        )
                                        .wrap(),
                                    )
                                    .on_hover_text(&task.task_path);
                                },
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let disabled = task.state.eq_ignore_ascii_case("Disabled");
                                    if ui
                                        .add_sized(
                                            [66.0, 22.0],
                                            egui::Button::new(
                                                egui::RichText::new(if disabled {
                                                    "Enable"
                                                } else {
                                                    "Disable"
                                                })
                                                .font(theme::sans(11.0)),
                                            ),
                                        )
                                        .clicked()
                                    {
                                        backend.send(BackendCmd::SetScheduledTaskEnabled {
                                            path: task.task_path.clone(),
                                            enabled: disabled,
                                        });
                                    }
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new(&task.state)
                                            .font(theme::mono(10.0))
                                            .color(if disabled {
                                                TEXT_MUTED
                                            } else {
                                                TEXT_SECONDARY
                                            }),
                                    );
                                },
                            );
                        });
                    });
            }
        }
    });

    ui.add_space(12.0);

    // Card 4 — Collapsible WMI Method & Fan Table Inspector
    theme::card(ui, None, |ui| {
        egui::CollapsingHeader::new(
            egui::RichText::new(format!(
                "WMI Method & Fan Table Inspector  ({} method(s), {} table row(s))",
                backend.report.wmi_methods.len(),
                backend.report.fan_table_rows.len()
            ))
            .font(theme::sans(12.5))
            .color(TEXT_PRIMARY),
        )
        .default_open(false)
        .show(ui, |ui| {
            ui.add_space(6.0);
            if !backend.report.fan_table_rows.is_empty() {
                theme::section_label(ui, "Parsed LENOVO_FAN_TABLE_DATA");
                ui.add_space(4.0);
                for row in &backend.report.fan_table_rows {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "Fan {} • Sensor {} • Mode {} • Temp [{:?}..{:?}] • Speed [{:?}..{:?}] • MaxRPM {:?}",
                                row.fan_id,
                                row.sensor_id,
                                row.mode,
                                row.min_temp_c,
                                row.max_temp_c,
                                row.min_fan_speed,
                                row.max_fan_speed,
                                row.max_rpm
                            ))
                            .font(theme::mono(10.5))
                            .color(TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                    if !row.temp_steps.is_empty() || !row.fan_steps.is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "  Temps: {:?}  |  Steps: {:?}",
                                    row.temp_steps, row.fan_steps
                                ))
                                .font(theme::mono(10.0))
                                .color(TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    }
                }
                ui.add_space(8.0);
            }

            if let Some(ref payload) = backend.report.last_fan_table_payload {
                theme::section_label(ui, "Last 10-Point Fan_Set_Table Payload");
                ui.add_space(4.0);
                let steps: Vec<u16> = (0..10)
                    .filter_map(|i| {
                        let o = 6 + i * 2;
                        if o + 1 < payload.len() {
                            Some(u16::from_le_bytes([payload[o], payload[o + 1]]))
                        } else {
                            None
                        }
                    })
                    .collect();
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Steps: {steps:?}  |  Bytes[0..26]: {:02X?}",
                            &payload[..payload.len().min(26)]
                        ))
                        .font(theme::mono(10.0))
                        .color(ACCENT_OK),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
            }

            theme::section_label(ui, "Discovered WMI Class Methods");
            ui.add_space(4.0);
            if backend.report.wmi_methods.is_empty() {
                ui.label(
                    egui::RichText::new("No Lenovo WMI class methods discovered.")
                        .font(theme::mono(10.5))
                        .color(TEXT_MUTED),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("wmi_methods_scroll")
                    .max_height(180.0)
                    .show(ui, |ui| {
                        egui::Grid::new("wmi_methods_grid")
                            .num_columns(3)
                            .spacing([14.0, 4.0])
                            .striped(true)
                            .show(ui, |ui| {
                                for m in &backend.report.wmi_methods {
                                    ui.label(
                                        egui::RichText::new(&m.class_name)
                                            .font(theme::mono(10.0))
                                            .color(TEXT_SECONDARY),
                                    );
                                    ui.label(
                                        egui::RichText::new(&m.method_name)
                                            .font(theme::mono(10.0))
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "in={:?}  out={:?}",
                                                m.in_params, m.out_params
                                            ))
                                            .font(theme::mono(9.5))
                                            .color(TEXT_MUTED),
                                        )
                                        .wrap(),
                                    );
                                    ui.end_row();
                                }
                            });
                    });
            }
        });
    });

    ui.add_space(12.0);

    // Card 4 — Live Self-Tests + Scrollable Monospace Log
    theme::section_label(ui, "Live Hardware Self-Tests & Event Log");
    ui.add_space(6.0);
    theme::card(ui, None, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            if ui.button("Test Thermal Mode").clicked() {
                backend.send(BackendCmd::TestThermalMode);
            }
            if ui.button("Test Fan Table Read/Write").clicked() {
                backend.send(BackendCmd::TestFanTable);
            }
            if ui.button("Test Full Speed (3s Pulse)").clicked() {
                backend.send(BackendCmd::TestFullSpeedPulse);
            }
            if ui.button("Test Keyboard HID (Pulse Cobalt)").clicked() {
                backend.send(BackendCmd::TestKeyboardHid);
            }
            if ui.button("Clear Log").clicked() {
                backend.event_logs.clear();
                backend.diag_results.clear();
            }
        });

        for res in &backend.diag_results {
            ui.add_space(8.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let col = if res.ok { ACCENT_OK } else { ACCENT_PERF };
                ui.label(
                    egui::RichText::new(if res.ok { "PASS" } else { "FAIL" })
                        .font(theme::mono(10.5))
                        .color(col)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new(&res.test_name)
                        .font(theme::sans(12.0))
                        .color(TEXT_PRIMARY),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&res.summary)
                            .font(theme::mono(10.5))
                            .color(TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            });
            for line in &res.lines {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("  {line}"))
                            .font(theme::mono(10.0))
                            .color(TEXT_MUTED),
                    )
                    .wrap(),
                );
            }
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);

        egui::ScrollArea::vertical()
            .id_salt("diag_event_log_scroll")
            .max_height(220.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if backend.event_logs.is_empty() {
                    ui.label(
                        egui::RichText::new("No events logged yet.")
                            .font(theme::mono(10.5))
                            .color(TEXT_MUTED),
                    );
                } else {
                    for entry in backend.event_logs.iter().rev() {
                        let col = match entry.level.as_str() {
                            "error" => ACCENT_PERF,
                            "warn" => ACCENT_CUSTOM,
                            "ok" => ACCENT_OK,
                            _ => TEXT_SECONDARY,
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "{} [{}] {}",
                                    entry.timestamp.format("%H:%M:%S"),
                                    entry.subsystem,
                                    entry.message
                                ))
                                .font(theme::mono(10.5))
                                .color(col),
                            )
                            .wrap(),
                        );
                    }
                }
            });
    });
}

fn card_col(ui: &mut egui::Ui, heading: &str, pairs: &[(&str, &str)]) {
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(heading)
                .font(theme::sans(10.0))
                .color(TEXT_MUTED),
        );
        ui.add_space(4.0);
        for (k, v) in pairs {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(*k)
                        .font(theme::sans(10.0))
                        .color(TEXT_MUTED),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(*v)
                        .font(theme::mono(10.5))
                        .color(TEXT_PRIMARY),
                )
                .wrap(),
            );
            ui.add_space(3.0);
        }
    });
}

fn build_report_text(backend: &BackendClient) -> String {
    let dev = &backend.report.device;
    let mut s = String::new();
    s.push_str("=== KESTREL DIAGNOSTICS REPORT ===\n");
    s.push_str(&format!(
        "System: {} | {} | MTM={} | Family={} | BIOS={}\n",
        dev.smbios.manufacturer,
        dev.smbios.model,
        dev.smbios.mtm,
        dev.smbios.family.label(),
        dev.smbios.bios_version
    ));
    s.push_str(&format!(
        "Elevated: {} | Status: {}\n",
        dev.backend_status.is_elevated, dev.backend_status.status_summary
    ));
    s.push_str(&format!(
        "Backends: GameZone={} | ThinkPad={} | ITS={} | EnergyDrv={} | PawnIO={} | Lighting={}\n",
        dev.wmi_gamezone,
        dev.wmi_thinkpad,
        dev.wmi_its,
        dev.energy_drv,
        dev.pawnio_ec,
        dev.lighting_tier.label()
    ));
    s.push_str(&format!(
        "GPU Mode: {} | GSync/MUX={:?} (supported={}) | iGPU_Mode_Supported={}\n",
        backend.display.gpu_mode.label(),
        backend.display.gsync_enabled,
        backend.display.gsync_supported,
        backend.display.igpu_mode_supported
    ));
    if let Some(zones) = backend.lighting_frame.as_ref().and_then(|f| f.screen_sync_sample) {
        s.push_str(&format!(
            "Screen Sync Sample: Z1({}) Z2({}) Z3({}) Z4({})\n",
            zones[0].to_hex(),
            zones[1].to_hex(),
            zones[2].to_hex(),
            zones[3].to_hex()
        ));
    } else {
        s.push_str("Screen Sync Sample: Inactive\n");
    }
    s.push_str("\n--- RAW SENSOR PROBES ---\n");
    if let Some(ref t) = backend.telemetry {
        for p in &t.raw_probes {
            s.push_str(&format!(
                "{} | raw={} | norm={} | ok={} | {}\n",
                p.probe_name, p.raw_value, p.normalized_value, p.status_ok, p.status_text
            ));
        }
    }
    s.push_str("\n--- FAN TABLE DATA ---\n");
    for row in &backend.report.fan_table_rows {
        s.push_str(&format!(
            "Fan={} Sensor={} Mode={} Temp=[{:?}..{:?}] Speed=[{:?}..{:?}] MaxRPM={:?} Temps={:?} Steps={:?}\n",
            row.fan_id, row.sensor_id, row.mode, row.min_temp_c, row.max_temp_c,
            row.min_fan_speed, row.max_fan_speed, row.max_rpm, row.temp_steps, row.fan_steps
        ));
    }
    s.push_str("\n--- HID INTERFACES ---\n");
    for h in &backend.report.hid_controllers {
        s.push_str(&format!(
            "VID={:04X} PID={:04X} UP={:04X} U={:04X} Tier={:?} Path={}\n",
            h.vendor_id, h.product_id, h.usage_page, h.usage, h.detected_tier, h.path
        ));
    }
    s.push_str("\n--- LAST 30 LOG LINES ---\n");
    for entry in backend.event_logs.iter().rev().take(30) {
        s.push_str(&format!(
            "{} [{}] {}\n",
            entry.timestamp.format("%H:%M:%S"),
            entry.subsystem,
            entry.message
        ));
    }
    s
}
