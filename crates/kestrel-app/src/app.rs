//! Main application shell: 3-column layout, tray lifecycle, and frame pacing.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2, ViewportCommand,
};
use hw_core::{EffectKind, FanMode, KeyboardLightTier};

use crate::backend::{BackendClient, BackendCmd};
use crate::system;
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, BG_CARD_ALT, BG_HOVER, BG_INSET, BG_RAIL,
    BG_SHELL, BORDER_HAIRLINE, BORDER_PILL, BORDER_SHELL, BORDER_STRONG, SURFACE_LIGHT,
    SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::tray::{TrayAction, TrayHandle};
use crate::updater::UpdateStatus;
use crate::views::{self, LightingUiState, ThermalUiState};
use crate::widgets::{self, DeckItem, IconKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Overview,
    Thermal,
    Lighting,
    Power,
    Hardware,
    Diagnostics,
}

impl NavTab {
    fn tooltip(self) -> &'static str {
        match self {
            Self::Overview => "Overview — Mission Control",
            Self::Thermal => "Thermal & Fans",
            Self::Lighting => "Lighting Studio",
            Self::Power => "Power & Battery",
            Self::Hardware => "Hardware & Display",
            Self::Diagnostics => "Diagnostics",
        }
    }
}

pub struct KestrelApp {
    backend: BackendClient,
    tray: Option<TrayHandle>,
    tray_built_for_ready: bool,
    emblem_tex: Option<egui::TextureHandle>,
    last_trim_at: Instant,
    pending_trim_at: Option<Instant>,
    active_tab: NavTab,
    tab_switched_at: Instant,
    visible: bool,
    thermal_ui: ThermalUiState,
    lighting_ui: LightingUiState,
    last_banner_time: Option<Instant>,
    quitting: bool,
}

impl KestrelApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start_minimized: bool) -> Self {
        let visible = !start_minimized;
        let backend = BackendClient::start(cc.egui_ctx.clone(), visible);
        let tray = TrayHandle::build(
            hw_core::ThermalControlTier::WindowsPowerOverlay,
            &backend.lighting_store,
            false,
        )
        .ok();

        let emblem_tex = Some(cc.egui_ctx.load_texture(
            "kestrel_emblem",
            crate::icon::load_emblem_color_image(),
            egui::TextureOptions::LINEAR,
        ));

        Self {
            backend,
            tray,
            tray_built_for_ready: false,
            emblem_tex,
            last_trim_at: Instant::now(),
            pending_trim_at: Some(Instant::now() + Duration::from_secs(4)),
            active_tab: NavTab::Overview,
            tab_switched_at: Instant::now(),
            visible,
            thermal_ui: ThermalUiState::default(),
            lighting_ui: LightingUiState::default(),
            last_banner_time: None,
            quitting: false,
        }
    }

    fn switch_tab(&mut self, tab: NavTab) {
        if self.active_tab != tab {
            self.active_tab = tab;
            self.tab_switched_at = Instant::now();
            self.pending_trim_at = Some(Instant::now() + Duration::from_secs(3));
        }
    }

    fn set_visible(&mut self, ctx: &egui::Context, visible: bool) {
        self.visible = visible;
        self.backend.set_ui_visible(visible);
        ctx.send_viewport_cmd(ViewportCommand::Visible(visible));
        if visible {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.pending_trim_at = Some(Instant::now() + Duration::from_secs(3));
            ctx.request_repaint();
        } else {
            system::trim_working_set();
            self.last_trim_at = Instant::now();
            self.pending_trim_at = Some(Instant::now() + Duration::from_millis(1200));
        }
    }

    fn toggle_visibility(&mut self, ctx: &egui::Context) {
        let next = !self.visible;
        self.set_visible(ctx, next);
    }

    fn quit_app(&mut self, ctx: &egui::Context) {
        if self.quitting {
            return;
        }
        self.quitting = true;
        self.backend.shutdown_and_wait();
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn handle_tray_and_backend(&mut self, ctx: &egui::Context) {
        let toggle_from_wmi = self.backend.drain_events();
        if toggle_from_wmi {
            self.toggle_visibility(ctx);
        }

        // If an installer / self-update was launched cleanly, restore fans and close Kestrel so upgrade completes.
        if matches!(self.backend.update_status, UpdateStatus::ReadyToRestart { .. })
            && !self.quitting
        {
            self.quit_app(ctx);
        }

        if self.backend.ready && !self.tray_built_for_ready {
            self.tray_built_for_ready = true;
            self.pending_trim_at = Some(Instant::now() + Duration::from_secs(3));
            let show_light =
                self.backend.report.device.lighting_tier != KeyboardLightTier::Unavailable;
            if let Ok(t) = TrayHandle::build(
                self.backend.report.device.features.thermal_control_tier,
                &self.backend.lighting_store,
                show_light,
            ) {
                self.tray = Some(t);
            }
            if !show_light && self.active_tab == NavTab::Lighting {
                self.switch_tab(NavTab::Overview);
            }
        }

        // Trim cold startup/tab-switch/tray pages once settled; avoid periodic trims while visible.
        let now_trim = Instant::now();
        let should_trim = self.pending_trim_at.is_some_and(|due| now_trim >= due)
            || (!self.visible && now_trim.duration_since(self.last_trim_at) >= Duration::from_secs(60));
        if should_trim {
            self.pending_trim_at = None;
            self.last_trim_at = now_trim;
            system::trim_working_set();
        }

        let actions = self
            .tray
            .as_ref()
            .map(|t| t.poll_actions())
            .unwrap_or_default();
        for action in actions {
            match action {
                TrayAction::ShowHide => self.toggle_visibility(ctx),
                TrayAction::SetThermalMode(m) => self.backend.send(BackendCmd::SetThermalMode(m)),
                TrayAction::SetLightingProfile(id) => {
                    self.backend.send(BackendCmd::SelectLightingProfile(id));
                }
                TrayAction::Quit => self.quit_app(ctx),
            }
        }

        if self.backend.banner_info.is_some() {
            let now = Instant::now();
            match self.last_banner_time {
                None => self.last_banner_time = Some(now),
                Some(t) if now.duration_since(t) >= Duration::from_secs(4) => {
                    self.backend.banner_info = None;
                    self.last_banner_time = None;
                }
                _ => {}
            }
        } else {
            self.last_banner_time = None;
        }
    }

    /// Far-left floating icon pill rail with rotating star emblem, smoothly gliding active orb,
    /// and interactive bottom battery orb.
    fn draw_left_rail(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let show_lighting = !self.backend.ready
            || self.backend.report.device.lighting_tier != KeyboardLightTier::Unavailable;

        let mut items: Vec<(NavTab, IconKind)> = vec![
            (NavTab::Overview, IconKind::Overview),
            (NavTab::Thermal, IconKind::Thermal),
        ];
        if show_lighting {
            items.push((NavTab::Lighting, IconKind::Lighting));
        }
        items.push((NavTab::Power, IconKind::Power));
        items.push((NavTab::Hardware, IconKind::Hardware));
        items.push((NavTab::Diagnostics, IconKind::Diagnostics));

        let avail = ui.available_rect_before_wrap();
        let rail_cx = avail.min.x + 25.0;

        // 1. Top circular 4-point star emblem (smooth hover rotation + drag window + click -> Overview)
        let top_rect =
            Rect::from_center_size(Pos2::new(rail_cx, avail.min.y + 23.0), Vec2::splat(46.0));
        let top_resp = ui
            .interact(
                top_rect,
                ui.scope_id().with("rail_star"),
                Sense::click_and_drag(),
            )
            .on_hover_text("Kestrel · Drag to move window");
        if top_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if top_resp.clicked() {
            self.switch_tab(NavTab::Overview);
        }
        let top_hov = ctx.animate_bool_with_time(top_resp.id, top_resp.hovered(), 0.22);
        {
            let p = ui.painter();
            let radius = 22.5 + top_hov * 1.2;
            if let Some(tex) = &self.emblem_tex {
                let img_rect = Rect::from_center_size(top_rect.center(), Vec2::splat(radius * 2.0));
                p.image(
                    tex.id(),
                    img_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                if top_hov > 0.01 {
                    p.circle_stroke(
                        top_rect.center(),
                        radius,
                        Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, (top_hov * 90.0) as u8),
                        ),
                    );
                }
            } else {
                p.circle_filled(
                    top_rect.center(),
                    radius,
                    widgets::lerp_color(BG_RAIL, BG_CARD_ALT, top_hov),
                );
                widgets::paint_star_emblem_rot(
                    p,
                    top_rect.center(),
                    10.2 + top_hov * 1.1,
                    top_hov * std::f32::consts::FRAC_PI_4,
                    widgets::lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, top_hov),
                );
            }
        }

        // 2. Tall floating pill dock
        let dock_top = top_rect.max.y + 14.0;
        let dock_bot = avail.max.y;
        let dock_rect = Rect::from_min_max(
            Pos2::new(rail_cx - 23.0, dock_top),
            Pos2::new(rail_cx + 23.0, dock_bot),
        );
        {
            let p = ui.painter();
            p.rect_filled(dock_rect, CornerRadius::same(23), BG_RAIL);
            p.rect_stroke(
                dock_rect,
                CornerRadius::same(23),
                Stroke::new(1.0, BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );
        }

        let mut target_orb_y = dock_rect.min.y + 36.0;
        let step_y = 44.0;
        let start_y = dock_rect.min.y + 36.0;

        for (idx, &(tab, icon)) in items.iter().enumerate() {
            let active = self.active_tab == tab;
            let cy = start_y + idx as f32 * step_y;
            if active {
                target_orb_y = cy;
            }
            let btn_rect = Rect::from_center_size(Pos2::new(rail_cx, cy), Vec2::splat(36.0));
            let resp = ui
                .interact(btn_rect, ui.scope_id().with(("nav_tab", idx)), Sense::click())
                .on_hover_text(tab.tooltip());
            let act_t = ctx.animate_bool_with_time(resp.id.with("a"), active, 0.18);
            let hov_t = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.14);
            let p = ui.painter();

            let glow_t = act_t.max(hov_t * 0.65);
            if glow_t > 0.01 {
                let circle_col = widgets::lerp_color(
                    BG_HOVER,
                    Color32::from_rgba_unmultiplied(226, 229, 236, 30),
                    act_t,
                );
                p.circle_filled(btn_rect.center(), 14.5 + glow_t * 2.0, circle_col);
            }

            let fg = widgets::lerp_color(
                widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t),
                SURFACE_LIGHT_HOVER,
                act_t,
            );
            widgets::paint_icon(
                p,
                Rect::from_center_size(btn_rect.center(), Vec2::splat(17.0)),
                icon,
                fg,
            );

            if !active {
                match tab {
                    NavTab::Thermal if self.backend.fan_status.mode == FanMode::FullSpeed => {
                        p.circle_filled(
                            Pos2::new(btn_rect.max.x - 5.0, btn_rect.min.y + 6.0),
                            2.5,
                            ACCENT_PERF,
                        );
                    }
                    NavTab::Lighting
                        if self.backend.report.device.lighting_tier.is_rgb()
                            && self.backend.lighting_store.active_id != "off" =>
                    {
                        let z = self
                            .backend
                            .lighting_frame
                            .as_ref()
                            .map(|f| f.zones[0])
                            .unwrap_or(self.backend.lighting_store.active_profile().zones[0]);
                        p.circle_filled(
                            Pos2::new(btn_rect.max.x - 5.0, btn_rect.min.y + 6.0),
                            2.6,
                            Color32::from_rgb(z.r, z.g, z.b),
                        );
                    }
                    _ => {}
                }
            }

            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                self.switch_tab(tab);
            }
        }

        // Signature chalk-white circular orb gliding smoothly vertically along the dock rim!
        {
            let smooth_y = ctx.animate_value_with_time(
                ui.scope_id().with("rail_orb_y"),
                target_orb_y,
                0.22,
            );
            let orb_c = Pos2::new(dock_rect.max.x + 1.0, smooth_y);
            let core_col = match self.active_tab {
                NavTab::Thermal => theme::thermal_accent(self.backend.active_thermal_mode),
                NavTab::Lighting if self.backend.lighting_store.active_id != "off" => {
                    let z = self
                        .backend
                        .lighting_frame
                        .as_ref()
                        .map(|f| f.zones[0])
                        .unwrap_or(self.backend.lighting_store.active_profile().zones[0]);
                    Color32::from_rgb(z.r, z.g, z.b)
                }
                _ => TEXT_ON_LIGHT,
            };
            let p = ui.painter();
            p.circle_filled(orb_c, 10.5, BG_SHELL);
            p.circle_filled(
                orb_c,
                9.5,
                Color32::from_rgba_unmultiplied(core_col.r(), core_col.g(), core_col.b(), 36),
            );
            p.circle_filled(orb_c, 7.2, SURFACE_LIGHT);
            p.circle_filled(orb_c, 2.5, core_col);
        }

        // 3. Bottom circular battery / power orb nestled at the foot of the pill dock
        let bot_center = Pos2::new(rail_cx, dock_rect.max.y - 23.0);
        let bot_rect = Rect::from_center_size(bot_center, Vec2::splat(38.0));
        let bat = self.backend.telemetry.as_ref().map(|t| &t.battery);
        let pct_opt = bat.and_then(|b| b.charge_pct);
        let ac = bat.is_some_and(|b| b.ac_connected);
        let charging = bat.is_some_and(|b| b.charging);
        let tip = match pct_opt {
            Some(p) if charging => format!("Battery {p}% · Charging (click for Power)"),
            Some(p) if ac => format!("Battery {p}% · AC Connected (click for Power)"),
            Some(p) => format!("Battery {p}% · Discharging (click for Power)"),
            None => "Power & Battery".to_string(),
        };
        let bot_resp = ui
            .interact(bot_rect, ui.scope_id().with("rail_bot_orb"), Sense::click())
            .on_hover_text(tip);
        let bot_hov = ctx.animate_bool_with_time(bot_resp.id, bot_resp.hovered(), 0.16);
        {
            let p = ui.painter();
            p.circle_filled(
                bot_center,
                17.5 + bot_hov * 1.0,
                widgets::lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, bot_hov),
            );
            if charging {
                p.circle_stroke(bot_center, 18.0 + bot_hov * 0.8, Stroke::new(1.8, ACCENT_OK));
            }
            let lbl = pct_opt
                .map(|v| format!("{v}%"))
                .unwrap_or_else(|| if ac { "AC".into() } else { "--".into() });
            p.text(
                bot_center,
                Align2::CENTER_CENTER,
                lbl,
                theme::mono(10.0),
                TEXT_ON_LIGHT,
            );
        }
        if bot_resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if bot_resp.clicked() {
            self.switch_tab(NavTab::Power);
        }
    }

    /// Right persistent bento column:
    /// 1. Draggable top status capsule + circular Min/Max/Close buttons
    /// 2. Smoothly animated Overlapping Stacked Card Deck (Thermal Modes OR RGB Slots)
    /// 3. Interactive hover-fanning Layered Swatch Card
    /// 4. Clean bottom chassis signature line (with guaranteed bottom clearance).
    fn draw_right_bento_column(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let avail_w = ui.available_width();

        // 1. Top Draggable Status Capsule + Circular Window Controls
        let (cap_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 36.0), Sense::hover());
        {
            let p = ui.painter();
            p.rect_filled(cap_rect, CornerRadius::same(18), BG_CARD_ALT);
            p.rect_stroke(
                cap_rect,
                CornerRadius::same(18),
                Stroke::new(1.0, BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );
        }

        let drag_rect = Rect::from_min_max(
            cap_rect.min,
            Pos2::new(
                (cap_rect.max.x - 90.0).max(cap_rect.min.x + 20.0),
                cap_rect.max.y,
            ),
        );
        let drag_resp = ui
            .interact(drag_rect, ui.scope_id().with("right_top_drag"), Sense::drag())
            .on_hover_text("Drag to move window");
        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        {
            let p = ui.painter();
            let dot_col = if !self.backend.ready {
                TEXT_MUTED
            } else if self.backend.report.device.backend_status.is_elevated {
                ACCENT_OK
            } else {
                ACCENT_CUSTOM
            };
            p.circle_filled(
                Pos2::new(cap_rect.min.x + 15.0, cap_rect.center().y),
                3.4,
                dot_col,
            );

            let status_txt = if let Some(ref snap) = self.backend.telemetry {
                let mut parts: Vec<String> = Vec::with_capacity(2);
                if let Some(c) = snap.cpu_temp_c {
                    parts.push(format!("{c:.0}°C"));
                }
                if let Some(&rpm) = snap.fan_rpms.first() {
                    parts.push(format!("{} RPM", views::overview::fmt_thousands(rpm)));
                }
                if parts.is_empty() {
                    "KESTREL".to_string()
                } else {
                    parts.join(" · ")
                }
            } else if self.backend.ready {
                self.backend.report.device.smbios.family.label().to_string()
            } else {
                "Probing...".to_string()
            };
            p.text(
                Pos2::new(cap_rect.min.x + 26.0, cap_rect.center().y),
                Align2::LEFT_CENTER,
                status_txt,
                theme::mono(10.5),
                TEXT_PRIMARY,
            );
        }

        let btn_specs = [
            (cap_rect.max.x - 70.0, IconKind::Minimize, false, "Minimize"),
            (
                cap_rect.max.x - 44.0,
                IconKind::Maximize,
                false,
                "Maximize / Restore",
            ),
            (cap_rect.max.x - 18.0, IconKind::Close, true, "Hide to Tray"),
        ];
        for (i, (bx, icon, is_close, tip)) in btn_specs.into_iter().enumerate() {
            let brect =
                Rect::from_center_size(Pos2::new(bx, cap_rect.center().y), Vec2::splat(22.0));
            let bresp = ui
                .interact(brect, ui.scope_id().with(("win_btn", i)), Sense::click())
                .on_hover_text(tip);
            let bhov = ctx.animate_bool_with_time(bresp.id, bresp.hovered(), 0.14);
            let p = ui.painter();
            let fill = widgets::lerp_color(
                BG_INSET,
                if is_close { ACCENT_PERF } else { BG_HOVER },
                bhov,
            );
            p.circle_filled(brect.center(), 10.5, fill);
            p.circle_stroke(
                brect.center(),
                10.5,
                Stroke::new(
                    1.0,
                    widgets::lerp_color(
                        BORDER_PILL,
                        if is_close { ACCENT_PERF } else { BORDER_STRONG },
                        bhov,
                    ),
                ),
            );
            widgets::paint_icon(
                p,
                Rect::from_center_size(brect.center(), Vec2::splat(10.5)),
                icon,
                widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, bhov),
            );
            if bresp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if bresp.clicked() {
                match icon {
                    IconKind::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                    IconKind::Maximize => {
                        let is_max = ctx.input(|inp| inp.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
                    }
                    IconKind::Close => self.set_visible(&ctx, false),
                    _ => {}
                }
            }
        }

        ui.add_space(12.0);

        // 2. Smoothly Animated Stacked Card Deck (zero text clipping!)
        let is_rgb = self.backend.report.device.lighting_tier.is_rgb();
        if self.active_tab == NavTab::Lighting && is_rgb {
            self.draw_lighting_slot_deck(ui);
        } else {
            self.draw_thermal_mode_deck(ui);
        }

        ui.add_space(12.0);

        // 3. Interactive Hover-Fanning Layered Swatch Card
        let rem_h = (ui.available_height() - 28.0).clamp(132.0, 224.0);
        if is_rgb {
            let active_prof = self.backend.lighting_store.active_profile();
            let is_off = active_prof.id == "off";
            let swatches = if is_off {
                [
                    Color32::from_rgb(0x2A, 0x2E, 0x39),
                    Color32::from_rgb(0x3D, 0x43, 0x52),
                    Color32::from_rgb(0x5B, 0x62, 0x73),
                ]
            } else if self.active_tab == NavTab::Lighting
                && !matches!(
                    active_prof.effect,
                    EffectKind::Static | EffectKind::ScreenSync | EffectKind::HardwareNative
                )
            {
                let stops = active_prof.params.theme.stops(
                    active_prof.params.color_1,
                    active_prof.params.color_2,
                );
                let s0 = stops[0];
                let s1 = stops[stops.len() / 2];
                let s2 = *stops.last().unwrap_or(&s0);
                [
                    Color32::from_rgb(s0.r, s0.g, s0.b),
                    Color32::from_rgb(s1.r, s1.g, s1.b),
                    Color32::from_rgb(s2.r, s2.g, s2.b),
                ]
            } else {
                let zones = self
                    .backend
                    .lighting_frame
                    .as_ref()
                    .map(|f| f.zones)
                    .unwrap_or(active_prof.zones);
                [
                    Color32::from_rgb(zones[0].r, zones[0].g, zones[0].b),
                    Color32::from_rgb(zones[1].r, zones[1].g, zones[1].b),
                    Color32::from_rgb(zones[3].r, zones[3].g, zones[3].b),
                ]
            };

            if self.active_tab == NavTab::Lighting {
                let cap = if is_off {
                    "Backlight Off".to_string()
                } else {
                    format!(
                        "{} · {}",
                        active_prof.effect.label(),
                        active_prof.params.theme.label()
                    )
                };
                if widgets::fanned_swatch_card(ui, "Presets", &cap, swatches, rem_h)
                    .on_hover_text("Toggle built-in & custom lighting presets")
                    .clicked()
                {
                    self.lighting_ui.presets_open = !self.lighting_ui.presets_open;
                }
            } else {
                let cap = if is_off {
                    "Off · Click to open".to_string()
                } else {
                    format!("{} · {}", active_prof.name, active_prof.effect.label())
                };
                if widgets::fanned_swatch_card(ui, "Lighting", &cap, swatches, rem_h)
                    .on_hover_text("Open Lighting Studio")
                    .clicked()
                {
                    self.switch_tab(NavTab::Lighting);
                }
            }
        } else {
            let bat = self.backend.telemetry.as_ref().map(|t| &t.battery);
            let cap = bat
                .and_then(|b| b.health_pct.map(|h| format!("Health {h:.0}%")))
                .unwrap_or_else(|| "Power & Charge".to_string());
            let swatches = [
                Color32::from_rgb(0x2A, 0x31, 0x40),
                ACCENT_OK,
                SURFACE_LIGHT,
            ];
            if widgets::fanned_swatch_card(ui, "Battery", &cap, swatches, rem_h)
                .on_hover_text("Open Power & Battery")
                .clicked()
            {
                self.switch_tab(NavTab::Power);
            }
        }

        // 4. Clean Bottom Chassis Signature Line (guaranteed clearance)
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.add_space(4.0);
            let foot = if self.backend.ready {
                let s = &self.backend.report.device.smbios;
                let id = if s.mtm.is_empty() { &s.model } else { &s.mtm };
                format!("{} · {} · {}", s.family.label(), id, s.bios_version)
            } else {
                "KESTREL HARDWARE ENGINE".to_string()
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(foot)
                        .font(theme::mono(9.5))
                        .color(TEXT_MUTED),
                )
                .truncate(),
            );
        });
    }

    fn draw_thermal_mode_deck(&mut self, ui: &mut egui::Ui) {
        let tier = self.backend.report.device.features.thermal_control_tier;
        let opts = tier.mode_options();
        let cpu_badge = self
            .backend
            .telemetry
            .as_ref()
            .and_then(|t| t.cpu_temp_c)
            .map(|c| format!("{c:.0}°C"))
            .unwrap_or_default();

        let mut items: Vec<DeckItem<'_, hw_core::ThermalMode>> = Vec::with_capacity(opts.len());
        for (mode, label) in &opts {
            let desc = match mode {
                hw_core::ThermalMode::Quiet => "Silent & cool",
                hw_core::ThermalMode::Balanced => "Adaptive daily",
                hw_core::ThermalMode::Performance => "Max sustained",
                hw_core::ThermalMode::Custom => "Custom curve",
            };
            let badge = if *mode == self.backend.active_thermal_mode {
                cpu_badge.as_str()
            } else {
                ""
            };
            items.push(DeckItem {
                value: *mode,
                title: label,
                subtitle: desc,
                badge,
                accent: theme::thermal_accent(*mode),
            });
        }

        if let Some(picked) =
            widgets::stacked_deck(ui, "thermal_deck", &items, self.backend.active_thermal_mode)
        {
            self.backend.send(BackendCmd::SetThermalMode(picked));
        }
    }

    fn draw_lighting_slot_deck(&mut self, ui: &mut egui::Ui) {
        let slot_ids = ["slot-1", "slot-2", "slot-3", "slot-4", "off"];
        let active_id = self.backend.lighting_store.active_id.clone();

        struct OwnedSlot {
            id: &'static str,
            title: String,
            sub: String,
            badge: String,
            accent: Color32,
        }
        let mut owned: Vec<OwnedSlot> = Vec::with_capacity(5);
        for &sid in &slot_ids {
            if sid == "off" {
                owned.push(OwnedSlot {
                    id: sid,
                    title: "Off".to_string(),
                    sub: "Backlight disabled".to_string(),
                    badge: "0%".to_string(),
                    accent: TEXT_MUTED,
                });
            } else if let Some(p) = self
                .backend
                .lighting_store
                .profiles
                .iter()
                .find(|p| p.id == sid)
            {
                let z = if active_id == sid {
                    self.backend
                        .lighting_frame
                        .as_ref()
                        .map(|f| f.zones[0])
                        .unwrap_or(p.zones[0])
                } else {
                    p.zones[0]
                };
                owned.push(OwnedSlot {
                    id: sid,
                    title: p.name.clone(),
                    sub: p.effect.label().to_string(),
                    badge: format!("{}%", p.brightness),
                    accent: Color32::from_rgb(z.r, z.g, z.b),
                });
            }
        }

        let deck_items: Vec<DeckItem<'_, &str>> = owned
            .iter()
            .map(|s| DeckItem {
                value: s.id,
                title: s.title.as_str(),
                subtitle: s.sub.as_str(),
                badge: s.badge.as_str(),
                accent: s.accent,
            })
            .collect();

        if let Some(picked) =
            widgets::stacked_deck(ui, "lighting_deck", &deck_items, active_id.as_str())
        {
            self.backend
                .send(BackendCmd::SelectLightingProfile(picked.to_string()));
        }
    }

    fn handle_edge_resizing(&self, ctx: &egui::Context) {
        use egui::viewport::ResizeDirection;
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let rect = ctx.content_rect();
        let edge = 5.0;
        let left = pos.x <= rect.min.x + edge;
        let right = pos.x >= rect.max.x - edge;
        let top = pos.y <= rect.min.y + edge;
        let bottom = pos.y >= rect.max.y - edge;
        let dir = match (left, right, top, bottom) {
            (true, _, true, _) => Some(ResizeDirection::NorthWest),
            (_, true, true, _) => Some(ResizeDirection::NorthEast),
            (true, _, _, true) => Some(ResizeDirection::SouthWest),
            (_, true, _, true) => Some(ResizeDirection::SouthEast),
            (true, _, _, _) => Some(ResizeDirection::West),
            (_, true, _, _) => Some(ResizeDirection::East),
            (_, _, true, _) => Some(ResizeDirection::North),
            (_, _, _, true) => Some(ResizeDirection::South),
            _ => None,
        };
        if let Some(d) = dir {
            let cursor = match d {
                ResizeDirection::North | ResizeDirection::South => egui::CursorIcon::ResizeVertical,
                ResizeDirection::East | ResizeDirection::West => egui::CursorIcon::ResizeHorizontal,
                ResizeDirection::NorthWest | ResizeDirection::SouthEast => {
                    egui::CursorIcon::ResizeNwSe
                }
                ResizeDirection::NorthEast | ResizeDirection::SouthWest => {
                    egui::CursorIcon::ResizeNeSw
                }
            };
            ctx.set_cursor_icon(cursor);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
            }
        }
    }
}

impl eframe::App for KestrelApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.quitting && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.set_visible(ctx, false);
        }

        self.handle_tray_and_backend(ctx);

        // Repaint on demand: egui drives hover/deck animations automatically, and the
        // backend triggers repaints when telemetry or lighting preview frames arrive.
        if self.visible && self.tab_switched_at.elapsed() < Duration::from_millis(190) {
            ctx.request_repaint();
        } else if self.backend.learn_fn_space_until.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        } else {
            ctx.request_repaint_after(Duration::from_millis(if self.visible { 900 } else { 350 }));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_edge_resizing(&ctx);

        // Far-left floating icon pill rail (ZERO separator lines!)
        egui::Panel::left("kestrel_bento_rail")
            .exact_size(72.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_SHELL)
                    .inner_margin(egui::Margin {
                        left: 12,
                        right: 6,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                self.draw_left_rail(ui);
            });

        // Right persistent bento column (ZERO separator lines!)
        egui::Panel::right("kestrel_bento_right")
            .exact_size(276.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_SHELL)
                    .inner_margin(egui::Margin {
                        left: 6,
                        right: 12,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                self.draw_right_bento_column(ui);
            });

        // Center sculpted bento stage
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_SHELL)
                    .inner_margin(egui::Margin {
                        left: 6,
                        right: 6,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                // Invisible top bezel drag handle across center panel
                let top_drag_rect = Rect::from_min_size(
                    Pos2::new(ui.max_rect().min.x, ui.max_rect().min.y - 12.0),
                    Vec2::new(ui.max_rect().width(), 12.0),
                );
                let td = ui.interact(
                    top_drag_rect,
                    ui.scope_id().with("center_top_drag"),
                    Sense::drag(),
                );
                if td.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }

                if self.backend.ready && !self.backend.report.device.backend_status.is_elevated {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x23, 0x1A, 0x0A))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(0xF5, 0xA8, 0x28, 90),
                        ))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                egui::RichText::new("Running without Administrator privileges — ACPI WMI writes and EnergyDrv access may be restricted.")
                                    .font(theme::sans(11.5))
                                    .color(ACCENT_CUSTOM),
                            );
                        });
                    ui.add_space(10.0);
                }

                if let Some(err) = self.backend.banner_error.clone() {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x23, 0x0E, 0x10))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(0xF2, 0x57, 0x57, 110),
                        ))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let text_w = (ui.available_width() - 78.0).max(160.0);
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(text_w, 0.0),
                                    egui::Layout::top_down(egui::Align::LEFT),
                                    |ui| {
                                        ui.set_max_width(text_w);
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(err)
                                                    .font(theme::mono(11.0))
                                                    .color(ACCENT_PERF),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Dismiss").clicked() {
                                            self.backend.banner_error = None;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(10.0);
                } else if let Some(info) = self.backend.banner_info.clone() {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x0E, 0x1E, 0x15))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(0x34, 0xD3, 0x74, 90),
                        ))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(info)
                                    .font(theme::mono(11.0))
                                    .color(ACCENT_OK),
                            );
                        });
                    ui.add_space(10.0);
                }

                if let UpdateStatus::Available(ref rel) = self.backend.update_status.clone() {
                    if self.active_tab != NavTab::Hardware {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(0x10, 0x20, 0x1A))
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(0x34, 0xD3, 0x74, 95),
                            ))
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(egui::Margin::symmetric(14, 8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "New Kestrel update available: {}",
                                            rel.tag_name
                                        ))
                                        .font(theme::sans(11.5))
                                        .color(ACCENT_OK)
                                        .strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if rel.asset_url.is_some()
                                                && ui.small_button("Update & Restart").clicked()
                                            {
                                                self.backend
                                                    .send(BackendCmd::InstallUpdate(rel.clone()));
                                            }
                                            if ui.small_button("Details").clicked() {
                                                self.switch_tab(NavTab::Hardware);
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(10.0);
                    }
                }

                // 180ms cubic ease-out entrance offset on tab switch
                let raw_t =
                    (self.tab_switched_at.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - raw_t).powi(3);
                let enter_offset = (1.0 - ease) * 9.0;

                egui::ScrollArea::vertical()
                    .id_salt(format!("tab_scroll_{:?}", self.active_tab))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width());
                        if enter_offset > 0.1 {
                            ui.add_space(enter_offset);
                        }
                        let mut next_tab = self.active_tab;
                        match self.active_tab {
                            NavTab::Overview => {
                                views::overview::show(ui, &mut self.backend, &mut next_tab)
                            }
                            NavTab::Thermal => {
                                views::thermal::show(ui, &mut self.backend, &mut self.thermal_ui)
                            }
                            NavTab::Lighting => {
                                views::lighting::show(ui, &mut self.backend, &mut self.lighting_ui)
                            }
                            NavTab::Power => views::power::show(ui, &mut self.backend),
                            NavTab::Hardware => views::hardware::show(ui, &mut self.backend),
                            NavTab::Diagnostics => views::diagnostics::show(ui, &mut self.backend),
                        }
                        if next_tab != self.active_tab {
                            self.switch_tab(next_tab);
                        }
                        ui.add_space(10.0);
                    });
            });

        // Outer chassis rim
        let shell_rect = ctx.content_rect().shrink(0.5);
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            ui.scope_id().with("kestrel_shell_rim"),
        ))
        .rect_stroke(
            shell_rect,
            CornerRadius::same(10),
            Stroke::new(1.0, BORDER_SHELL),
            egui::StrokeKind::Inside,
        );
    }

    fn on_exit(&mut self) {
        if !self.quitting {
            self.quitting = true;
            self.backend.shutdown_and_wait();
        }
    }
}
