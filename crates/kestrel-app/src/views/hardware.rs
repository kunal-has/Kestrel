//! Hardware & Display view: refresh rate, GPU MUX, GitHub updates, input locks, and autostart.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Sense, Stroke, Vec2};
use hw_core::{GpuWorkingMode, SmartKeyAction};

use crate::backend::{BackendClient, BackendCmd};
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, ACCENT_QUIET, BG_HOVER, BG_INSET, BORDER_PILL,
    BORDER_STRONG, SURFACE_LIGHT, SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT,
    TEXT_ON_LIGHT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::updater::{open_author_profile, UpdateStatus, CURRENT_VERSION};
use crate::widgets;

pub fn show(ui: &mut egui::Ui, backend: &mut BackendClient) {
    let features = backend.report.device.features.clone();
    let disp_caps = backend.report.device.display_modes.clone();

    let panel_sub = if disp_caps.width > 0 && disp_caps.height > 0 {
        format!(
            "{}×{}  ·  {} mode(s)",
            disp_caps.width,
            disp_caps.height,
            disp_caps.available_hz.len()
        )
    } else {
        "Internal display & graphics".to_string()
    };

    // 1. Focal Display & Graphics Hero Bento Card
    theme::hero_card(ui, Some(ACCENT_QUIET), |ui| {
        theme::bento_header(ui, "Display & Graphics", &panel_sub, |ui| {
            if let Some(hz) = backend.display.current_refresh_hz {
                widgets::pill_badge(ui, &format!("{hz} Hz Active"), Some(ACCENT_OK));
            }
        });
        ui.add_space(12.0);

        ui.label(
            egui::RichText::new("Internal Panel Refresh Rate")
                .font(theme::sans(12.5))
                .color(TEXT_PRIMARY)
                .strong(),
        );
        ui.add_space(6.0);

        if disp_caps.available_hz.is_empty() {
            ui.label(
                egui::RichText::new("No switchable refresh rates reported by Windows.")
                    .font(theme::sans(11.5))
                    .color(TEXT_MUTED),
            );
        } else {
            let cur = backend.display.current_refresh_hz.unwrap_or(0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for &hz in &disp_caps.available_hz {
                    let active = cur == hz;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(102.0, 48.0), Sense::click());
                    let p = ui.painter();
                    let bg = if active {
                        if resp.hovered() {
                            SURFACE_LIGHT_HOVER
                        } else {
                            SURFACE_LIGHT
                        }
                    } else if resp.hovered() {
                        BG_HOVER
                    } else {
                        BG_INSET
                    };
                    let border = if active {
                        SURFACE_LIGHT
                    } else if resp.hovered() {
                        BORDER_STRONG
                    } else {
                        BORDER_PILL
                    };
                    p.rect_filled(rect, CornerRadius::same(2), bg);
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(2),
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );
                    p.text(
                        Pos2::new(rect.center().x, rect.center().y - 6.5),
                        Align2::CENTER_CENTER,
                        format!("{hz} Hz"),
                        theme::display(15.0),
                        if active { TEXT_ON_LIGHT } else { TEXT_PRIMARY },
                    );
                    let tag = if hz <= 60 {
                        "BATTERY"
                    } else if hz >= 144 {
                        "HIGH-HZ"
                    } else {
                        "SMOOTH"
                    };
                    p.text(
                        Pos2::new(rect.center().x, rect.center().y + 10.5),
                        Align2::CENTER_CENTER,
                        tag,
                        theme::mono(10.0),
                        if active {
                            TEXT_ON_LIGHT_MUTED
                        } else {
                            TEXT_MUTED
                        },
                    );
                    if resp.clicked() && !active {
                        backend.send(BackendCmd::SetRefreshRate(hz));
                    }
                }
            });
        }

        if features.gpu_mode_switch {
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("GPU Working Mode (MUX)")
                    .font(theme::sans(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(
                    "Switch between Hybrid, dGPU Only (reboot required), iGPU Only, or Hybrid Auto",
                )
                .font(theme::sans(10.8))
                .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            let mut opts = vec![(GpuWorkingMode::Hybrid, "Hybrid", None)];
            if features.gsync_switch {
                opts.push((GpuWorkingMode::DgpuOnly, "dGPU Only", Some(ACCENT_CUSTOM)));
            }
            if features.igpu_mode_switch {
                opts.push((GpuWorkingMode::IgpuOnly, "iGPU Only", Some(ACCENT_OK)));
                opts.push((GpuWorkingMode::Auto, "Hybrid Auto", None));
            }
            if let Some(m) = widgets::segmented_bar(ui, &opts, backend.display.gpu_mode) {
                backend.send(BackendCmd::SetGpuMode(m));
            }
        }

        if features.overdrive {
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            let mut od = backend.display.overdrive_enabled.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Panel Overdrive",
                "Reduces pixel response time for high-Hz panels",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut od).changed() {
                        backend.send(BackendCmd::SetOverdrive(od));
                    }
                },
            );
        }

        if features.gsync_switch {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            let mut gs = backend.display.gsync_enabled.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "G-Sync / Direct MUX",
                "Routes internal panel directly to discrete GPU (reboot required)",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut gs).changed() {
                        backend.send(BackendCmd::SetGsync(gs));
                    }
                },
            );
        }
    });

    ui.add_space(12.0);

    // 2. Built-in Software Update
    theme::card(ui, Some(ACCENT_OK), |ui| {
        theme::bento_header(
            ui,
            "Software Update",
            "Keep Kestrel up to date",
            |ui| {
                widgets::pill_badge(ui, &format!("v{CURRENT_VERSION}"), Some(ACCENT_OK));
            },
        );
        ui.add_space(10.0);

        widgets::setting_row_w(
            ui,
            "Automatically Check for Updates",
            "Silently checks once on launch for new versions",
            56.0,
            |ui| {
                if widgets::toggle_switch(ui, &mut backend.updater_config.auto_check).changed() {
                    backend.send(BackendCmd::SaveUpdaterConfig(backend.updater_config.clone()));
                }
            },
        );

        ui.add_space(10.0);
        let status = backend.update_status.clone();
        ui.horizontal_wrapped(|ui| {
            let busy = matches!(
                status,
                UpdateStatus::Checking
                    | UpdateStatus::Downloading
                    | UpdateStatus::ReadyToRestart { .. }
            );
            match &status {
                UpdateStatus::Available(rel) => {
                    if rel.asset_url.is_some()
                        && widgets::star_action_capsule(ui, "Update & Restart", 162.0).clicked()
                    {
                        backend.send(BackendCmd::InstallUpdate(rel.clone()));
                    }
                    widgets::pill_badge(
                        ui,
                        &format!("Version {} ready", rel.tag_name),
                        Some(ACCENT_OK),
                    );
                }
                _ => {
                    if !busy
                        && widgets::star_action_capsule(ui, "Check for Updates", 162.0).clicked()
                    {
                        backend.send(BackendCmd::CheckForUpdates);
                    }
                    match &status {
                        UpdateStatus::Idle => {
                            ui.label(
                                egui::RichText::new(format!("You're on Kestrel v{CURRENT_VERSION}"))
                                    .font(theme::sans(11.5))
                                    .color(TEXT_MUTED),
                            );
                        }
                        UpdateStatus::Checking => {
                            widgets::pill_badge(ui, "Checking for updates...", Some(ACCENT_QUIET));
                        }
                        UpdateStatus::UpToDate { checked_tag } => {
                            widgets::pill_badge(
                                ui,
                                &format!("Up to date ({checked_tag})"),
                                Some(ACCENT_OK),
                            );
                        }
                        UpdateStatus::Downloading => {
                            widgets::pill_badge(ui, "Downloading update...", Some(ACCENT_CUSTOM));
                        }
                        UpdateStatus::ReadyToRestart { message } => {
                            ui.label(
                                egui::RichText::new(message)
                                    .font(theme::mono(11.0))
                                    .color(ACCENT_OK),
                            );
                        }
                        UpdateStatus::Error(err) => {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(err)
                                        .font(theme::mono(10.5))
                                        .color(ACCENT_PERF),
                                )
                                .wrap(),
                            );
                        }
                        UpdateStatus::Available(_) => {}
                    }
                }
            }
        });

        if let UpdateStatus::Available(ref rel) = status {
            if !rel.notes.is_empty() {
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(BG_INSET)
                    .stroke(Stroke::new(1.0, crate::theme::BORDER_HAIRLINE))
                    .corner_radius(CornerRadius::same(2))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(format!("{} — What's New", rel.title))
                                .font(theme::sans(11.5))
                                .color(TEXT_PRIMARY)
                                .strong(),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&rel.notes)
                                    .font(theme::mono(10.0))
                                    .color(TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    });
            }
        }
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Made by Kunal")
                    .font(theme::sans(11.0))
                    .color(TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let link = ui.add(
                    egui::Label::new(
                        egui::RichText::new("github.com/kunal-has ↗")
                            .font(theme::mono(10.5))
                            .color(TEXT_SECONDARY),
                    )
                    .sense(Sense::click()),
                );
                if link.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if link.clicked() {
                    open_author_profile();
                }
            });
        });
    });

    ui.add_space(12.0);

    // 3. Input & Function Keys
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Input & Keys", "Locks & firmware hotkeys", |_| {});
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

        if features.win_key_lock {
            sep(ui, &mut first);
            let mut wl = backend.display.win_key_locked.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Win Key Lock",
                "Disable Windows key during full-screen sessions",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut wl).changed() {
                        backend.send(BackendCmd::SetWinKeyLock(wl));
                    }
                },
            );
        }
        if features.touchpad_lock {
            sep(ui, &mut first);
            let mut tp = backend.display.touchpad_locked.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Touchpad Lock",
                "Toggle internal touchpad via firmware WMI",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut tp).changed() {
                        backend.send(BackendCmd::SetTouchpadLock(tp));
                    }
                },
            );
        }
        if features.fn_lock {
            sep(ui, &mut first);
            let mut fl = backend
                .telemetry
                .as_ref()
                .and_then(|t| t.battery.fn_lock)
                .or(backend.thinkpad_fn_lock)
                .unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "Fn Lock",
                "Swap F1–F12 vs media/hotkey primary behavior",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut fl).changed() {
                        backend.send(BackendCmd::SetFnLock(fl));
                    }
                },
            );
        }
        if features.fn_ctrl_swap {
            sep(ui, &mut first);
            let mut swap = backend.fn_ctrl_swap.unwrap_or(false);
            widgets::setting_row_w(
                ui,
                "ThinkPad Fn / Ctrl Swap",
                "Writes Lenovo_SetBiosSetting + SaveBiosSettings (reboot required)",
                56.0,
                |ui| {
                    if widgets::toggle_switch(ui, &mut swap).changed() {
                        backend.fn_ctrl_swap = Some(swap);
                        backend.send(BackendCmd::SetFnCtrlSwap(swap));
                    }
                },
            );
        }

        if features.utility_events || backend.report.device.wmi_gamezone {
            sep(ui, &mut first);
            ui.label(
                egui::RichText::new("Fn + F9 Smart Key Action")
                    .font(theme::sans(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new("Handled silently via ROOT\\WMI::LENOVO_UTILITY_EVENT")
                    .font(theme::sans(10.8))
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            let opts = [
                (SmartKeyAction::ToggleWindow, "Toggle Window", None),
                (SmartKeyAction::CycleThermalMode, "Cycle Thermal", None),
                (SmartKeyAction::Disabled, "Disabled", None),
            ];
            if let Some(a) = widgets::segmented_bar(ui, &opts, backend.smart_key_action) {
                backend.smart_key_action = a;
                backend.send(BackendCmd::SetSmartKeyAction(a));
            }
        } else if first {
            ui.label(
                egui::RichText::new(
                    "No Lenovo input-lock WMI or BIOS toggles detected on this chassis.",
                )
                .font(theme::sans(11.5))
                .color(TEXT_MUTED),
            );
        }
    });

    ui.add_space(12.0);

    // 4. Windows Startup
    theme::card(ui, None, |ui| {
        theme::bento_header(ui, "Windows Startup", "Admin scheduled task", |_| {});
        ui.add_space(8.0);
        let mut auto = backend.autostart;
        widgets::setting_row_w(
            ui,
            "Launch at Windows Startup (Admin)",
            "Registers 'KestrelAutostart' with Highest privileges and --minimized",
            56.0,
            |ui| {
                if widgets::toggle_switch(ui, &mut auto).changed() {
                    backend.send(BackendCmd::SetAutostart(auto));
                }
            },
        );
    });
}
