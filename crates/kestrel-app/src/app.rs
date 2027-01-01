//! Kestrel UI desktop shell:
//! - Centered top pill navbar (`KESTREL` emblem + tab pills + window controls)
//! - Soft zero-cost ambient background glow behind panels
//! - Silent `Ctrl+1..7` keyboard shortcuts
//! - DX12 LowPower repaint pacing (`0 Hz` hidden in tray, automatic working-set trim).

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Key, Pos2, Rect, Sense, Stroke, Vec2, ViewportCommand,
};
use hw_core::KeyboardLightTier;

use crate::backend::{BackendClient, BackendCmd};
use crate::system;
use crate::theme::{
    self, ACCENT_CUSTOM, ACCENT_OK, ACCENT_PERF, BG_CARD_ALT, BG_HOVER, BG_INSET, BG_SHELL,
    BORDER_PILL, BORDER_SHELL, BORDER_STRONG, SURFACE_LIGHT, SURFACE_LIGHT_HOVER,
    TEXT_ON_LIGHT, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::tray::{TrayAction, TrayHandle};
use crate::updater::{UpdateStatus, CURRENT_VERSION};
use crate::views::{self, LightingUiState, ThermalUiState, TuningUiState};
use crate::widgets::{self, IconKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Overview,
    Thermal,
    Lighting,
    Power,
    Tuning,
    Hardware,
    Diagnostics,
}

impl NavTab {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Thermal => "Thermal",
            Self::Lighting => "Lighting",
            Self::Power => "Power",
            Self::Tuning => "Tuning",
            Self::Hardware => "Hardware",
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
    tuning_ui: TuningUiState,
    last_banner_time: Option<Instant>,
    quitting: bool,
}

impl KestrelApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start_minimized: bool) -> Self {
        if let Some(ref rs) = cc.wgpu_render_state {
            rs.device.on_uncaptured_error(std::sync::Arc::new(|err| {
                system::log_event("wgpu", &format!("Uncaptured GPU error (kept alive): {err}"));
            }));
        }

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
            tuning_ui: TuningUiState::default(),
            last_banner_time: None,
            quitting: false,
        }
    }

    fn show_lighting_tab(&self) -> bool {
        self.backend.ready
            && self.backend.report.device.lighting_tier != KeyboardLightTier::Unavailable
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
            system::clear_system_suspended();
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
                Some(NavTab::Tuning)
            } else if inp.key_pressed(Key::Num6) {
                Some(NavTab::Hardware)
            } else if inp.key_pressed(Key::Num7) {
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
            let show_rgb_tray = self.backend.report.device.lighting_tier.is_rgb();
            if let Ok(t) = TrayHandle::build(
                self.backend.report.device.features.thermal_control_tier,
                &self.backend.lighting_store,
                show_rgb_tray,
            ) {
                self.tray = Some(t);
            }
            if !show_light && self.active_tab == NavTab::Lighting {
                self.switch_tab(NavTab::Overview);
            }
        }

        let now_trim = Instant::now();
        let should_trim = !system::is_system_suspended()
            && (self.pending_trim_at.is_some_and(|due| now_trim >= due)
                || (!self.visible
                    && now_trim.duration_since(self.last_trim_at) >= Duration::from_secs(60)));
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

    /// Floating frosted-glass pill navbar matching the website's top floating pill bar.
    fn draw_floating_navbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let outer = ui.available_rect_before_wrap();

        // Full-width invisible drag strip so dragging above/beside the pill moves the window
        let outer_drag = ui.interact(
            outer,
            ui.scope_id().with("nav_outer_drag"),
            Sense::click_and_drag(),
        );
        if outer_drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if outer_drag.double_clicked() {
            let is_max = ctx.input(|inp| inp.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        }

        let pill_w = (outer.width() - 32.0).clamp(640.0, 1100.0);
        let pill_rect = Rect::from_center_size(
            Pos2::new(outer.center().x, outer.center().y + 2.0),
            Vec2::new(pill_w, 50.0),
        );

        // Paint floating glass pill shell
        {
            let p = ui.painter();
            p.rect_filled(pill_rect, CornerRadius::same(255), BG_CARD_ALT);
            p.rect_stroke(
                pill_rect,
                CornerRadius::same(255),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
                egui::StrokeKind::Inside,
            );
            // Subtle top glass rim gleam
            p.line_segment(
                [
                    Pos2::new(pill_rect.min.x + 26.0, pill_rect.min.y + 0.75),
                    Pos2::new(pill_rect.max.x - 26.0, pill_rect.min.y + 0.75),
                ],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 64)),
            );
        }

        // Drag support on empty areas inside the pill too
        let pill_drag = ui.interact(
            pill_rect,
            ui.scope_id().with("nav_pill_drag"),
            Sense::click_and_drag(),
        );
        if pill_drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if pill_drag.double_clicked() {
            let is_max = ctx.input(|inp| inp.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        }

        let show_lighting = self.show_lighting_tab();
        let inner = pill_rect.shrink2(Vec2::new(14.0, 0.0));

        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal_centered(|ui| {
                // 1. Left: Circular metallic Kestrel emblem + KESTREL wordmark
                let (emb_r, emb_resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                if let Some(tex) = &self.emblem_tex {
                    ui.painter().image(
                        tex.id(),
                        emb_r,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    widgets::paint_star_emblem_rot(
                        ui.painter(),
                        emb_r.center(),
                        9.0,
                        0.0,
                        SURFACE_LIGHT,
                    );
                }
                if emb_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if emb_resp.clicked() {
                    self.switch_tab(NavTab::Overview);
                }

                ui.add_space(4.0);
                let brand_resp = ui.add(
                    egui::Label::new(
                        egui::RichText::new("KESTREL")
                            .font(theme::display(15.0))
                            .color(TEXT_PRIMARY),
                    )
                    .sense(Sense::click()),
                );
                if brand_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if brand_resp.clicked() {
                    self.switch_tab(NavTab::Overview);
                }

                ui.add_space(18.0);

                // 2. Center: Floating pill navigation tabs
                let mut tabs = vec![NavTab::Overview, NavTab::Thermal];
                if show_lighting {
                    tabs.push(NavTab::Lighting);
                }
                tabs.push(NavTab::Power);
                tabs.push(NavTab::Tuning);
                tabs.push(NavTab::Hardware);
                tabs.push(NavTab::Diagnostics);

                let mut next_tab = None;
                ui.spacing_mut().item_spacing.x = 4.0;
                let is_white_only = self.backend.report.device.lighting_tier
                    == KeyboardLightTier::WhiteBacklight;
                for tab in tabs {
                    let active = self.active_tab == tab;
                    let upper = if tab == NavTab::Lighting && is_white_only {
                        "BACKLIGHT".to_string()
                    } else {
                        tab.label().to_ascii_uppercase()
                    };
                    let font = theme::mono(10.0);
                    let galley = ui
                        .painter()
                        .layout_no_wrap(upper.clone(), font.clone(), TEXT_PRIMARY);
                    let btn_w = galley.size().x + 18.0;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 28.0), Sense::click());
                    let act_t = ctx.animate_bool_with_time(resp.id.with("a"), active, 0.16);
                    let hov_t = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);

                    let p = ui.painter();
                    if act_t > 0.02 {
                        p.rect_filled(
                            r,
                            CornerRadius::same(255),
                            widgets::lerp_color(BG_INSET, SURFACE_LIGHT, act_t),
                        );
                    } else if hov_t > 0.02 {
                        p.rect_filled(
                            r,
                            CornerRadius::same(255),
                            Color32::from_rgba_unmultiplied(255, 255, 255, (hov_t * 20.0) as u8),
                        );
                    }

                    let fg = widgets::lerp_color(
                        widgets::lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t),
                        TEXT_ON_LIGHT,
                        act_t,
                    );
                    p.text(r.center(), Align2::CENTER_CENTER, &upper, font, fg);

                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() && !active {
                        next_tab = Some(tab);
                    }
                }
                if let Some(t) = next_tab {
                    self.switch_tab(t);
                }

                // 3. Right: Version pill + subtle circular window buttons
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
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
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                        let resp = resp.on_hover_text(tip);
                        let hov = ctx.animate_bool_with_time(resp.id.with(i), resp.hovered(), 0.10);
                        let fill = widgets::lerp_color(
                            BG_INSET,
                            if is_close { ACCENT_PERF } else { BG_HOVER },
                            hov,
                        );
                        let p = ui.painter();
                        p.circle_filled(r.center(), 13.0, fill);
                        p.circle_stroke(
                            r.center(),
                            13.0,
                            Stroke::new(
                                1.0,
                                widgets::lerp_color(
                                    BORDER_PILL,
                                    if is_close { ACCENT_PERF } else { BORDER_STRONG },
                                    hov,
                                ),
                            ),
                        );
                        widgets::paint_icon(
                            p,
                            Rect::from_center_size(r.center(), Vec2::splat(10.0)),
                            icon,
                            widgets::lerp_color(TEXT_SECONDARY, SURFACE_LIGHT_HOVER, hov),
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
                            }
                        }
                    }

                    ui.add_space(4.0);
                    let ver_col = match &self.backend.update_status {
                        UpdateStatus::Available(_) => Some(ACCENT_OK),
                        _ => None,
                    };
                    widgets::pill_badge(ui, &format!("v{CURRENT_VERSION}"), ver_col);
                });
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

        if system::take_show_window_request() {
            self.set_visible(ctx, true);
        }

        self.handle_keyboard_shortcuts(ctx);
        self.handle_tray_and_backend(ctx);

        if system::is_system_suspended() {
            ctx.request_repaint_after(Duration::from_secs(1));
        } else if system::take_resume_pending() {
            ctx.request_repaint();
        } else if self.visible && self.tab_switched_at.elapsed() < Duration::from_millis(180) {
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

        // Paint subtle ambient light across the viewport
        let full_rect = ctx.content_rect();
        {
            let bg_painter = ctx.layer_painter(egui::LayerId::background());
            bg_painter.rect_filled(full_rect, CornerRadius::ZERO, BG_SHELL);
            theme::paint_ambient_silk(&bg_painter, full_rect);
        }

        // 1. Top pill navbar
        egui::Panel::top("kestrel_floating_nav")
            .exact_size(74.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                self.draw_floating_navbar(ui);
            });

        // 2. Centered content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin::symmetric(20, 6)),
            )
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                let content_w = avail_w.min(1040.0);
                let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

                egui::ScrollArea::vertical()
                    .id_salt(format!("tab_scroll_{:?}", self.active_tab))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if side_pad > 0.5 {
                                ui.add_space(side_pad);
                            }
                            ui.allocate_ui_with_layout(
                                Vec2::new(content_w, 0.0),
                                egui::Layout::top_down(egui::Align::LEFT),
                                |ui| {
                                    ui.set_min_width(content_w);
                                    ui.set_max_width(content_w);

                                    // Compact rounded notification pills if any
                                    if self.backend.ready
                                        && !self.backend.report.device.backend_status.is_elevated
                                    {
                                        theme::panel_frame(
                                            Color32::from_rgba_premultiplied(38, 28, 12, 210),
                                            16,
                                            12,
                                        )
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.label(
                                                egui::RichText::new(
                                                    "Run as Administrator for full Lenovo WMI & fan control.",
                                                )
                                                .font(theme::mono(10.0))
                                                .color(ACCENT_CUSTOM),
                                            );
                                        });
                                        ui.add_space(10.0);
                                    }

                                    if let Some(err) = self.backend.banner_error.clone() {
                                        theme::panel_frame(
                                            Color32::from_rgba_premultiplied(40, 16, 18, 215),
                                            16,
                                            12,
                                        )
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&err)
                                                        .font(theme::mono(10.0))
                                                        .color(ACCENT_PERF),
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
                                        theme::panel_frame(
                                            Color32::from_rgba_premultiplied(14, 34, 22, 215),
                                            16,
                                            12,
                                        )
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.label(
                                                egui::RichText::new(&info)
                                                    .font(theme::mono(10.0))
                                                    .color(ACCENT_OK),
                                            );
                                        });
                                        ui.add_space(10.0);
                                    }

                                    if let UpdateStatus::Available(ref rel) =
                                        self.backend.update_status.clone()
                                    {
                                        if self.active_tab != NavTab::Hardware {
                                            theme::panel_frame(
                                                Color32::from_rgba_premultiplied(14, 34, 24, 215),
                                                16,
                                                12,
                                            )
                                            .show(ui, |ui| {
                                                ui.set_min_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "Kestrel {} is available",
                                                            rel.tag_name
                                                        ))
                                                        .font(theme::mono(11.5))
                                                        .color(ACCENT_OK),
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if rel.asset_url.is_some()
                                                                && ui
                                                                    .small_button("Update & Restart")
                                                                    .clicked()
                                                            {
                                                                self.backend.send(
                                                                    BackendCmd::InstallUpdate(
                                                                        rel.clone(),
                                                                    ),
                                                                );
                                                            }
                                                            if ui.small_button("Details").clicked()
                                                            {
                                                                self.switch_tab(NavTab::Hardware);
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                            ui.add_space(10.0);
                                        }
                                    }

                                    // Smooth 160ms entrance ease on tab switch
                                    let raw_t = (self.tab_switched_at.elapsed().as_secs_f32()
                                        / 0.16)
                                        .clamp(0.0, 1.0);
                                    let ease = 1.0 - (1.0 - raw_t).powi(3);
                                    let enter_offset = (1.0 - ease) * 6.0;
                                    if enter_offset > 0.1 {
                                        ui.add_space(enter_offset);
                                    }

                                    let mut next_tab = self.active_tab;
                                    match self.active_tab {
                                        NavTab::Overview => views::overview::show(
                                            ui,
                                            &mut self.backend,
                                            &mut next_tab,
                                        ),
                                        NavTab::Thermal => views::thermal::show(
                                            ui,
                                            &mut self.backend,
                                            &mut self.thermal_ui,
                                        ),
                                        NavTab::Lighting => views::lighting::show(
                                            ui,
                                            &mut self.backend,
                                            &mut self.lighting_ui,
                                        ),
                                        NavTab::Power => views::power::show(ui, &mut self.backend),
                                        NavTab::Tuning => views::tuning::show(
                                            ui,
                                            &mut self.backend,
                                            &mut self.tuning_ui,
                                        ),
                                        NavTab::Hardware => {
                                            views::hardware::show(ui, &mut self.backend)
                                        }
                                        NavTab::Diagnostics => {
                                            views::diagnostics::show(ui, &mut self.backend)
                                        }
                                    }
                                    if next_tab != self.active_tab {
                                        self.switch_tab(next_tab);
                                    }
                                    ui.add_space(16.0);
                                },
                            );
                        });
                    });
            });

        // Subtle 1px outer window border
        let shell_rect = full_rect.shrink(0.5);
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
