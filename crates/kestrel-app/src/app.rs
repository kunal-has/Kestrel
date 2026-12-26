//! Architectural desktop shell:
//! - 52px slim left vertical icon rail (metallic Kestrel emblem + grouped crisp icons)
//! - 44px top header bar (Doto title, 1-click Thermal Mode switcher, frameless window controls)
//! - 26px bottom keyboard-shortcut strip (`Ctrl+1..6` inverted keycaps + live telemetry summary)
//! - Zero-bloat DX12 LowPower repaint pacing (`0 Hz` hidden in tray, automatic working-set trim).

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Key, Pos2, Rect, Sense, Stroke, Vec2, ViewportCommand,
};
use hw_core::{KeyboardLightTier, ThermalMode};

use crate::backend::{BackendClient, BackendCmd};
use crate::system;
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, BG_ELEVATED, BG_HOVER, BG_INSET, BG_RAIL,
    BG_SHELL, BORDER_HAIRLINE, BORDER_PILL, BORDER_SHELL, BORDER_STRONG, SURFACE_LIGHT,
    SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::tray::{TrayAction, TrayHandle};
use crate::updater::{UpdateStatus, CURRENT_VERSION};
use crate::views::overview::fmt_thousands;
use crate::views::{self, LightingUiState, ThermalUiState};
use crate::widgets::{self, IconKind};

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
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Thermal => "Thermal & Fans",
            Self::Lighting => "Lighting Studio",
            Self::Power => "Power & Battery",
            Self::Hardware => "Hardware & Display",
            Self::Diagnostics => "Diagnostics",
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::Thermal => "THERMAL",
            Self::Lighting => "LIGHTING",
            Self::Power => "POWER",
            Self::Hardware => "HARDWARE",
            Self::Diagnostics => "DIAG",
        }
    }

    fn icon(self) -> IconKind {
        match self {
            Self::Overview => IconKind::Overview,
            Self::Thermal => IconKind::Thermal,
            Self::Lighting => IconKind::Lighting,
            Self::Power => IconKind::Power,
            Self::Hardware => IconKind::Hardware,
            Self::Diagnostics => IconKind::Diagnostics,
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

    fn show_lighting_tab(&self) -> bool {
        !self.backend.ready
            || self.backend.report.device.lighting_tier != KeyboardLightTier::Unavailable
    }

    fn switch_tab(&mut self, tab: NavTab) {
        if tab == NavTab::Lighting && !self.show_lighting_tab() {
            return;
        }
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

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if !self.visible || ctx.egui_wants_keyboard_input() {
            return;
        }
        let target = ctx.input(|inp| {
            if !inp.modifiers.ctrl || inp.modifiers.alt || inp.modifiers.shift {
                return None;
            }
            if inp.key_pressed(Key::Num1) {
                Some(NavTab::Overview)
            } else if inp.key_pressed(Key::Num2) {
                Some(NavTab::Thermal)
            } else if inp.key_pressed(Key::Num3) {
                Some(NavTab::Lighting)
            } else if inp.key_pressed(Key::Num4) {
                Some(NavTab::Power)
            } else if inp.key_pressed(Key::Num5) {
                Some(NavTab::Hardware)
            } else if inp.key_pressed(Key::Num6) {
                Some(NavTab::Diagnostics)
            } else {
                None
            }
        });
        if let Some(tab) = target {
            self.switch_tab(tab);
        }
    }

    fn handle_tray_and_backend(&mut self, ctx: &egui::Context) {
        let toggle_from_wmi = self.backend.drain_events();
        if toggle_from_wmi {
            self.toggle_visibility(ctx);
        }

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

        let now_trim = Instant::now();
        let should_trim = self.pending_trim_at.is_some_and(|due| now_trim >= due)
            || (!self.visible
                && now_trim.duration_since(self.last_trim_at) >= Duration::from_secs(60));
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

    /// Slim 52px vertical icon rail inspired by Reference 1.
    fn draw_left_rail(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let show_lighting = self.show_lighting_tab();
        let avail = ui.available_rect_before_wrap();
        let cx = avail.center().x;

        // 1. Top circular metallic Kestrel emblem (aligns vertically with the 44px top bar)
        let emblem_rect = Rect::from_center_size(Pos2::new(cx, avail.min.y + 22.0), Vec2::splat(30.0));
        let emb_resp = ui
            .interact(
                emblem_rect,
                ui.scope_id().with("rail_emblem"),
                Sense::click_and_drag(),
            )
            .on_hover_text("Kestrel · Drag to move window");
        if emb_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if emb_resp.clicked() {
            self.switch_tab(NavTab::Overview);
        }
        let emb_hov = ctx.animate_bool_with_time(emb_resp.id, emb_resp.hovered(), 0.16);
        {
            let p = ui.painter();
            let rad = 14.0 + emb_hov * 0.8;
            if let Some(tex) = &self.emblem_tex {
                p.image(
                    tex.id(),
                    Rect::from_center_size(emblem_rect.center(), Vec2::splat(rad * 2.0)),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                widgets::paint_star_emblem_rot(p, emblem_rect.center(), 9.0, 0.0, SURFACE_LIGHT);
            }
            // Horizontal hairline dividing header logo cell from navigation group
            p.line_segment(
                [Pos2::new(avail.min.x, avail.min.y + 44.0), Pos2::new(avail.max.x, avail.min.y + 44.0)],
                Stroke::new(1.0, BORDER_HAIRLINE),
            );
        }

        // 2. Primary navigation icon group
        let mut primary: Vec<NavTab> = vec![NavTab::Overview, NavTab::Thermal];
        if show_lighting {
            primary.push(NavTab::Lighting);
        }
        primary.push(NavTab::Power);
        primary.push(NavTab::Hardware);

        let mut y = avail.min.y + 62.0;
        for tab in primary {
            let btn_rect = Rect::from_center_size(Pos2::new(cx, y), Vec2::splat(34.0));
            let active = self.active_tab == tab;
            let resp = ui
                .interact(btn_rect, ui.scope_id().with(("nav", tab as u8)), Sense::click())
                .on_hover_text(tab.title());
            let act_t = ctx.animate_bool_with_time(resp.id.with("a"), active, 0.14);
            let hov_t = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);

            let p = ui.painter();
            if act_t > 0.01 || hov_t > 0.01 {
                let bg = widgets::lerp_color(BG_RAIL, BG_ELEVATED, act_t.max(hov_t * 0.65));
                let stroke_col = widgets::lerp_color(BORDER_HAIRLINE, BORDER_STRONG, act_t.max(hov_t * 0.5));
                p.rect_filled(btn_rect, CornerRadius::same(3), bg);
                p.rect_stroke(
                    btn_rect,
                    CornerRadius::same(3),
                    Stroke::new(1.0, stroke_col),
                    egui::StrokeKind::Inside,
                );
            }
            if act_t > 0.05 {
                let bar_h = 14.0 * act_t;
                p.rect_filled(
                    Rect::from_center_size(Pos2::new(avail.min.x + 1.5, y), Vec2::new(2.0, bar_h)),
                    CornerRadius::same(1),
                    SURFACE_LIGHT,
                );
            }
            let icon_col = widgets::lerp_color(
                widgets::lerp_color(TEXT_MUTED, TEXT_PRIMARY, hov_t),
                SURFACE_LIGHT_HOVER,
                act_t,
            );
            widgets::paint_icon(
                p,
                Rect::from_center_size(btn_rect.center(), Vec2::splat(16.0)),
                tab.icon(),
                icon_col,
            );
            if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                self.switch_tab(tab);
            }
            y += 42.0;
        }

        // 3. Bottom utility group: Diagnostics + Battery % indicator
        let diag_y = avail.max.y - 26.0;
        let diag_rect = Rect::from_center_size(Pos2::new(cx, diag_y), Vec2::splat(34.0));
        let diag_active = self.active_tab == NavTab::Diagnostics;
        let diag_resp = ui
            .interact(diag_rect, ui.scope_id().with("nav_diag"), Sense::click())
            .on_hover_text("Diagnostics & Conflict Guard");
        let diag_act = ctx.animate_bool_with_time(diag_resp.id.with("a"), diag_active, 0.14);
        let diag_hov = ctx.animate_bool_with_time(diag_resp.id.with("h"), diag_resp.hovered(), 0.10);
        {
            let p = ui.painter();
            if diag_act > 0.01 || diag_hov > 0.01 {
                p.rect_filled(
                    diag_rect,
                    CornerRadius::same(3),
                    widgets::lerp_color(BG_RAIL, BG_ELEVATED, diag_act.max(diag_hov * 0.65)),
                );
                p.rect_stroke(
                    diag_rect,
                    CornerRadius::same(3),
                    Stroke::new(1.0, widgets::lerp_color(BORDER_HAIRLINE, BORDER_STRONG, diag_act.max(diag_hov * 0.5))),
                    egui::StrokeKind::Inside,
                );
            }
            if diag_act > 0.05 {
                p.rect_filled(
                    Rect::from_center_size(Pos2::new(avail.min.x + 1.5, diag_y), Vec2::new(2.0, 14.0 * diag_act)),
                    CornerRadius::same(1),
                    SURFACE_LIGHT,
                );
            }
            widgets::paint_icon(
                p,
                Rect::from_center_size(diag_rect.center(), Vec2::splat(16.0)),
                IconKind::Diagnostics,
                widgets::lerp_color(
                    widgets::lerp_color(TEXT_MUTED, TEXT_PRIMARY, diag_hov),
                    SURFACE_LIGHT_HOVER,
                    diag_act,
                ),
            );
        }
        if diag_resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if diag_resp.clicked() {
            self.switch_tab(NavTab::Diagnostics);
        }

        // Live battery micro-badge right above Diagnostics
        if let Some(bat) = self
            .backend
            .telemetry
            .as_ref()
            .map(|t| &t.battery)
            .filter(|b| b.present)
        {
            let pct = bat.charge_pct.unwrap_or(0);
            let bat_rect = Rect::from_center_size(Pos2::new(cx, diag_y - 40.0), Vec2::new(36.0, 22.0));
            let bat_resp = ui
                .interact(bat_rect, ui.scope_id().with("rail_bat"), Sense::click())
                .on_hover_text(format!(
                    "Battery {pct}% · {}",
                    if bat.ac_connected { "AC Connected" } else { "On Battery" }
                ));
            let col = if bat.charging {
                ACCENT_OK
            } else if pct <= 20 {
                ACCENT_PERF
            } else {
                TEXT_SECONDARY
            };
            let p = ui.painter();
            p.rect_filled(bat_rect, CornerRadius::same(2), BG_INSET);
            p.rect_stroke(
                bat_rect,
                CornerRadius::same(2),
                Stroke::new(1.0, if bat_resp.hovered() { BORDER_STRONG } else { BORDER_HAIRLINE }),
                egui::StrokeKind::Inside,
            );
            p.text(
                bat_rect.center(),
                Align2::CENTER_CENTER,
                format!("{pct}%"),
                theme::mono(10.0),
                col,
            );
            if bat_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if bat_resp.clicked() {
                self.switch_tab(NavTab::Power);
            }
        }
    }

    /// 44px architectural top bar: active page Doto title, 1-click Thermal Mode switcher, window buttons.
    fn draw_top_header(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let bar_rect = ui.available_rect_before_wrap();

        // Background drag surface so dragging anywhere on empty top bar moves the window
        let drag_resp = ui.interact(
            bar_rect,
            ui.scope_id().with("top_bar_drag"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag_resp.double_clicked() {
            let is_max = ctx.input(|inp| inp.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        }

        ui.horizontal_centered(|ui| {
            ui.add_space(12.0);
            let (icon_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            widgets::paint_icon(ui.painter(), icon_r, self.active_tab.icon(), TEXT_SECONDARY);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(self.active_tab.title().to_ascii_uppercase())
                    .font(theme::display(15.0))
                    .color(TEXT_PRIMARY),
            );
            if self.backend.ready {
                let s = &self.backend.report.device.smbios;
                let id = if s.mtm.is_empty() { &s.model } else { &s.mtm };
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!("/ {} · {}", s.family.label(), id))
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
            }

            // Right side: Window Controls + Compact 1-click Thermal Mode Switcher
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                // Frameless window buttons (Close -> Hide to Tray, Maximize, Minimize)
                let is_max = ctx.input(|inp| inp.viewport().maximized.unwrap_or(false));
                let btns = [
                    (IconKind::Close, true, "Hide to Tray"),
                    (
                        IconKind::Maximize,
                        false,
                        if is_max { "Restore" } else { "Maximize" },
                    ),
                    (IconKind::Minimize, false, "Minimize"),
                ];
                for (i, (icon, is_close, tip)) in btns.into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
                    let resp = resp.on_hover_text(tip);
                    let hov = ctx.animate_bool_with_time(resp.id.with(i), resp.hovered(), 0.10);
                    let fill = widgets::lerp_color(
                        BG_INSET,
                        if is_close { ACCENT_PERF } else { BG_HOVER },
                        hov,
                    );
                    let p = ui.painter();
                    p.rect_filled(r, CornerRadius::same(2), fill);
                    p.rect_stroke(
                        r,
                        CornerRadius::same(2),
                        Stroke::new(
                            1.0,
                            widgets::lerp_color(
                                BORDER_HAIRLINE,
                                if is_close { ACCENT_PERF } else { BORDER_STRONG },
                                hov,
                            ),
                        ),
                        egui::StrokeKind::Inside,
                    );
                    widgets::paint_icon(
                        p,
                        Rect::from_center_size(r.center(), Vec2::splat(10.5)),
                        icon,
                        widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov),
                    );
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        match icon {
                            IconKind::Minimize => {
                                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                            }
                            IconKind::Maximize => {
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
                            }
                            IconKind::Close => self.set_visible(&ctx, false),
                            _ => {}
                        }
                    }
                }

                // Vertical 1px separator
                ui.add_space(6.0);
                let (sep_r, _) = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover());
                ui.painter().line_segment(
                    [sep_r.center_top(), sep_r.center_bottom()],
                    Stroke::new(1.0, BORDER_PILL),
                );
                ui.add_space(6.0);

                // Compact 1-click Thermal Mode switcher (rendered right-to-left -> reverse iter)
                let tier = self.backend.report.device.features.thermal_control_tier;
                let opts = tier.mode_options();
                let mut picked_mode: Option<ThermalMode> = None;
                for &(mode, full_lbl) in opts.iter().rev() {
                    let short = match mode {
                        ThermalMode::Quiet => "QUIET",
                        ThermalMode::Balanced => "BAL",
                        ThermalMode::Performance => "PERF",
                        ThermalMode::Custom => "CUSTOM",
                    };
                    let active = self.backend.active_thermal_mode == mode;
                    let acc = theme::thermal_accent(mode);
                    let w = (short.len() as f32 * 6.8 + 20.0).max(48.0);
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
                    let resp = resp.on_hover_text(format!("Thermal Mode: {full_lbl}"));
                    let act_t = ctx.animate_bool_with_time(resp.id.with("tm_a"), active, 0.14);
                    let hov_t = ctx.animate_bool_with_time(resp.id.with("tm_h"), resp.hovered(), 0.10);

                    let bg = widgets::lerp_color(
                        widgets::lerp_color(BG_INSET, BG_HOVER, hov_t),
                        SURFACE_LIGHT,
                        act_t,
                    );
                    let border = widgets::lerp_color(
                        widgets::lerp_color(BORDER_PILL, BORDER_STRONG, hov_t),
                        SURFACE_LIGHT,
                        act_t,
                    );
                    let fg = widgets::lerp_color(
                        widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t),
                        TEXT_ON_LIGHT,
                        act_t,
                    );
                    let p = ui.painter();
                    p.rect_filled(r, CornerRadius::same(2), bg);
                    p.rect_stroke(
                        r,
                        CornerRadius::same(2),
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );
                    p.rect_filled(
                        Rect::from_center_size(Pos2::new(r.min.x + 8.0, r.center().y), Vec2::splat(4.5)),
                        CornerRadius::same(1),
                        if active && mode == ThermalMode::Balanced {
                            TEXT_ON_LIGHT
                        } else {
                            acc
                        },
                    );
                    p.text(
                        Pos2::new(r.min.x + 15.0, r.center().y),
                        Align2::LEFT_CENTER,
                        short,
                        theme::mono(10.0),
                        fg,
                    );
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() && !active {
                        picked_mode = Some(mode);
                    }
                }
                if let Some(m) = picked_mode {
                    self.backend.send(BackendCmd::SetThermalMode(m));
                }
            });
        });
    }

    /// 26px monochrome keyboard-navigation strip inspired by Reference 2.
    fn draw_bottom_status_bar(&mut self, ui: &mut egui::Ui) {
        let show_lighting = self.show_lighting_tab();
        ui.horizontal_centered(|ui| {
            ui.add_space(10.0);
            ui.spacing_mut().item_spacing.x = 10.0;

            let shortcuts: [(NavTab, &str); 6] = [
                (NavTab::Overview, "^1"),
                (NavTab::Thermal, "^2"),
                (NavTab::Lighting, "^3"),
                (NavTab::Power, "^4"),
                (NavTab::Hardware, "^5"),
                (NavTab::Diagnostics, "^6"),
            ];
            let mut next_tab = None;
            for (tab, key) in shortcuts {
                if tab == NavTab::Lighting && !show_lighting {
                    continue;
                }
                if widgets::keycap_hint(ui, key, tab.short_label(), self.active_tab == tab)
                    .clicked()
                {
                    next_tab = Some(tab);
                }
            }
            if let Some(t) = next_tab {
                self.switch_tab(t);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(format!("v{CURRENT_VERSION}"))
                        .font(theme::mono(10.0))
                        .color(TEXT_MUTED),
                );
                if let Some(snap) = self.backend.telemetry.as_ref() {
                    let cpu_s = snap
                        .cpu_temp_c
                        .map_or("--°C".to_string(), |t| format!("{t:.0}°C"));
                    let fan_s = snap
                        .fan_rpms
                        .first()
                        .map_or(String::new(), |r| format!("  ·  FAN {} RPM", fmt_thousands(*r)));
                    ui.label(
                        egui::RichText::new(format!("CPU {cpu_s}{fan_s}  ·"))
                            .font(theme::mono(10.0))
                            .color(TEXT_SECONDARY),
                    );
                }
            });
        });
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

        self.handle_keyboard_shortcuts(ctx);
        self.handle_tray_and_backend(ctx);

        if self.visible && self.tab_switched_at.elapsed() < Duration::from_millis(180) {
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

        // 1. Slim 52px Left Vertical Icon Rail
        egui::Panel::left("kestrel_icon_rail")
            .exact_size(52.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BG_RAIL).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                self.draw_left_rail(ui);
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [r.right_top(), r.right_bottom()],
                    Stroke::new(1.0, BORDER_HAIRLINE),
                );
            });

        // 2. Top 44px Architectural Title & Quick-Mode Header
        egui::Panel::top("kestrel_top_bar")
            .exact_size(44.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BG_RAIL).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                self.draw_top_header(ui);
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(1.0, BORDER_HAIRLINE),
                );
            });

        // 3. Bottom 26px Keyboard-Nav Hint & Live Status Bar
        egui::Panel::bottom("kestrel_bottom_bar")
            .exact_size(26.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BG_RAIL).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                let r = ui.max_rect();
                ui.painter().line_segment(
                    [r.left_top(), r.right_top()],
                    Stroke::new(1.0, BORDER_HAIRLINE),
                );
                self.draw_bottom_status_bar(ui);
            });

        // 4. Full-Width Obsidian Architectural Dashboard Stage
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_SHELL)
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ui, |ui| {
                if self.backend.ready && !self.backend.report.device.backend_status.is_elevated {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x1C, 0x15, 0x09))
                        .stroke(Stroke::new(1.0, ACCENT_CUSTOM))
                        .corner_radius(CornerRadius::same(2))
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(
                                    "[!] NOT ELEVATED — Run as Administrator for ACPI WMI & EnergyDrv writes.",
                                )
                                .font(theme::mono(10.0))
                                .color(ACCENT_CUSTOM),
                            );
                        });
                    ui.add_space(10.0);
                }

                if let Some(err) = self.backend.banner_error.clone() {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x1C, 0x0C, 0x0E))
                        .stroke(Stroke::new(1.0, ACCENT_PERF))
                        .corner_radius(CornerRadius::same(2))
                        .inner_margin(egui::Margin::symmetric(12, 7))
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
                                                egui::RichText::new(format!("[ERR] {err}"))
                                                    .font(theme::mono(10.0))
                                                    .color(ACCENT_PERF),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("DISMISS").clicked() {
                                            self.backend.banner_error = None;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(10.0);
                } else if let Some(info) = self.backend.banner_info.clone() {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x0B, 0x18, 0x10))
                        .stroke(Stroke::new(1.0, ACCENT_OK))
                        .corner_radius(CornerRadius::same(2))
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                egui::RichText::new(format!("[OK] {info}"))
                                    .font(theme::mono(10.0))
                                    .color(ACCENT_OK),
                            );
                        });
                    ui.add_space(10.0);
                }

                if let UpdateStatus::Available(ref rel) = self.backend.update_status.clone() {
                    if self.active_tab != NavTab::Hardware {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(0x0B, 0x18, 0x12))
                            .stroke(Stroke::new(1.0, ACCENT_OK))
                            .corner_radius(CornerRadius::same(2))
                            .inner_margin(egui::Margin::symmetric(12, 7))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "[UPDATE] Kestrel {} available",
                                            rel.tag_name
                                        ))
                                        .font(theme::mono(11.5))
                                        .color(ACCENT_OK),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if rel.asset_url.is_some()
                                                && ui.small_button("UPDATE & RESTART").clicked()
                                            {
                                                self.backend
                                                    .send(BackendCmd::InstallUpdate(rel.clone()));
                                            }
                                            if ui.small_button("DETAILS").clicked() {
                                                self.switch_tab(NavTab::Hardware);
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(10.0);
                    }
                }

                // Crisp 160ms entrance ease on tab switch
                let raw_t =
                    (self.tab_switched_at.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - raw_t).powi(3);
                let enter_offset = (1.0 - ease) * 6.0;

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

        // Crisp 1px outer chassis rim
        let shell_rect = ctx.content_rect().shrink(0.5);
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            ui.scope_id().with("kestrel_shell_rim"),
        ))
        .rect_stroke(
            shell_rect,
            CornerRadius::same(2),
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
