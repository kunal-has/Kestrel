//! Clean Liquid-Glass vector UI primitives matching the Kestrel website:
//! - Pill toggles, pill badges, chalk-white `.optic-bloom` CTA capsules, smooth sliders
//! - Website-style circular ring gauges (`clean_ring_gauge`), rounded glass pill bars,
//!   and smooth sparklines / battery bars.

use std::collections::VecDeque;

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::theme::{
    self, ACCENT_OK, ACCENT_QUIET, BG_CELL_OFF, BG_ELEVATED, BG_HOVER, BG_INSET, BORDER_HAIRLINE,
    BORDER_PILL, BORDER_STRONG, SURFACE_LIGHT, SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT,
    TEXT_PRIMARY, TEXT_SECONDARY, TICK_CORNER,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Minimize,
    Maximize,
    Close,
}

/// Paints a crisp 4-point star emblem with optional smooth rotation angle.
pub fn paint_star_emblem_rot(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    angle_rad: f32,
    color: Color32,
) {
    let r = radius;
    let inner = r * 0.28;
    let raw = [
        (0.0, -r),
        (inner, -inner),
        (r, 0.0),
        (inner, inner),
        (0.0, r),
        (-inner, inner),
        (-r, 0.0),
        (-inner, -inner),
    ];
    let (sa, ca) = angle_rad.sin_cos();
    let pts = raw
        .into_iter()
        .map(|(x, y)| Pos2::new(center.x + x * ca - y * sa, center.y + x * sa + y * ca))
        .collect();
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let st = Stroke::new(1.35, color);

    match kind {
        IconKind::Minimize => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.7, c.y + 0.5), Pos2::new(c.x + r * 0.7, c.y + 0.5)],
                st,
            );
        }
        IconKind::Maximize => {
            let b = Rect::from_center_size(c, Vec2::splat(r * 1.18));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
        }
        IconKind::Close => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.58, c.y - r * 0.58), Pos2::new(c.x + r * 0.58, c.y + r * 0.58)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + r * 0.58, c.y - r * 0.58), Pos2::new(c.x - r * 0.58, c.y + r * 0.58)],
                st,
            );
        }
    }
}

/// Smooth full-pill slide toggle (frosted dark pill when off, chalk-white pill when on).
pub fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired = Vec2::new(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_with_time(resp.id, *value, 0.16);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);
    let bg = lerp_color(BG_INSET, SURFACE_LIGHT, how_on);
    let border = lerp_color(lerp_color(BORDER_PILL, BORDER_STRONG, hov), SURFACE_LIGHT, how_on);
    let knob = lerp_color(TEXT_SECONDARY, TEXT_ON_LIGHT, how_on);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(255), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(255),
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let kx = egui::lerp((rect.min.x + 11.0)..=(rect.max.x - 11.0), how_on);
    p.circle_filled(Pos2::new(kx, rect.center().y), 7.0, knob);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Frosted glass status pill (full-pill radius, optional circular indicator dot).
pub fn pill_badge(ui: &mut egui::Ui, text: &str, dot_color: Option<Color32>) {
    egui::Frame::new()
        .fill(BG_INSET)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(c) = dot_color {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.0, c);
                }
                ui.label(
                    egui::RichText::new(text.to_ascii_uppercase())
                        .font(theme::mono(10.0))
                        .color(TEXT_SECONDARY),
                );
            });
        });
}

/// High-contrast chalk-white pill badge (matches website `.optic-bloom` pills).
pub fn inverted_pill(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(SURFACE_LIGHT)
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text.to_ascii_uppercase())
                    .font(theme::mono(10.0))
                    .color(TEXT_ON_LIGHT),
            );
        });
}

/// Primary chalk-white pill CTA button with soft luminous hover glow.
pub fn star_action_capsule(ui: &mut egui::Ui, label: &str, width: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov);
    let p = ui.painter();

    if hov > 0.02 {
        p.rect_filled(
            rect.expand(2.5),
            CornerRadius::same(255),
            Color32::from_rgba_unmultiplied(255, 255, 255, (hov * 32.0) as u8),
        );
    }
    p.rect_filled(rect, CornerRadius::same(255), bg);
    let star_c = Pos2::new(rect.min.x + 17.0, rect.center().y);
    paint_star_emblem_rot(
        p,
        star_c,
        4.8 + hov * 0.5,
        hov * std::f32::consts::FRAC_PI_4,
        TEXT_ON_LIGHT,
    );
    p.text(
        Pos2::new(rect.min.x + 29.0, rect.center().y),
        Align2::LEFT_CENTER,
        label.to_ascii_uppercase(),
        theme::mono(10.0),
        TEXT_ON_LIGHT,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn hairline_slider_f32(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    accent: Color32,
) -> egui::Response {
    let desired = Vec2::new(width, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    if (resp.clicked() || resp.dragged()) && (max - min).abs() > 1e-6 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t =
                ((pos.x - (rect.min.x + 7.0)) / (rect.width() - 14.0).max(1.0)).clamp(0.0, 1.0);
            *value = min + t * (max - min);
            resp.mark_changed();
        }
    }
    let hot = ui.ctx().animate_bool_with_time(
        resp.id.with("sl"),
        resp.hovered() || resp.dragged(),
        0.12,
    );
    let t = ((*value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let p = ui.painter();
    let track = Rect::from_min_max(
        Pos2::new(rect.min.x + 7.0, rect.center().y - 2.5),
        Pos2::new(rect.max.x - 7.0, rect.center().y + 2.5),
    );
    p.rect_filled(track, CornerRadius::same(255), BG_CELL_OFF);
    let fill = Rect::from_min_max(
        track.min,
        Pos2::new(egui::lerp(track.x_range(), t), track.max.y),
    );
    let fill_col = if accent == ACCENT_QUIET {
        SURFACE_LIGHT
    } else {
        accent
    };
    p.rect_filled(fill, CornerRadius::same(255), fill_col);

    let kx = fill.max.x;
    p.circle_filled(Pos2::new(kx, rect.center().y), 6.0 + hot * 1.2, SURFACE_LIGHT_HOVER);
    p.circle_stroke(
        Pos2::new(kx, rect.center().y),
        6.0 + hot * 1.2,
        Stroke::new(1.2, BG_INSET),
    );
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    resp
}

/// Floating frosted-glass pill segmented selector (chalk-white active pill).
pub fn segmented_bar<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, Option<Color32>)],
    current: T,
) -> Option<T> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for &(val, label, dot) in options {
            let active = val == current;
            let font = theme::mono(10.0);
            let upper = label.to_ascii_uppercase();
            let galley = ui
                .painter()
                .layout_no_wrap(upper.clone(), font.clone(), TEXT_PRIMARY);
            let pad_l = if dot.is_some() { 20.0 } else { 14.0 };
            let btn_w = (galley.size().x + pad_l + 14.0).max(48.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 28.0), Sense::click());

            let act_t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.14);
            let hov_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);

            let idle_bg = lerp_color(BG_INSET, BG_HOVER, hov_t);
            let act_bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov_t);
            let bg = lerp_color(idle_bg, act_bg, act_t);
            let border = lerp_color(
                lerp_color(BORDER_PILL, BORDER_STRONG, hov_t),
                SURFACE_LIGHT,
                act_t,
            );
            let text_col =
                lerp_color(lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t), TEXT_ON_LIGHT, act_t);

            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(255), bg);
            p.rect_stroke(
                rect,
                CornerRadius::same(255),
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );

            if let Some(dc) = dot {
                let dpos = Pos2::new(rect.min.x + 11.0, rect.center().y);
                let dot_draw = if active && (dc == SURFACE_LIGHT || dc == theme::ACCENT_BALANCED) {
                    TEXT_ON_LIGHT
                } else {
                    dc
                };
                p.circle_filled(dpos, 3.0, dot_draw);
                p.text(
                    Pos2::new(rect.min.x + 20.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &upper,
                    font,
                    text_col,
                );
            } else {
                p.text(rect.center(), Align2::CENTER_CENTER, &upper, font, text_col);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() && !active {
                picked = Some(val);
            }
        }
    });
    picked
}

/// Multi-row rounded glass pill grid (e.g. 12 lighting effects in 2×6).
pub fn pill_grid<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, &str)],
    current: T,
    cols: usize,
) -> Option<T> {
    let cols = cols.max(1);
    let mut picked = None;
    let avail = ui.available_width().max(240.0);
    let gap = 6.0;
    let pill_w = ((avail - (cols.saturating_sub(1) as f32) * gap) / cols as f32)
        .floor()
        .max(52.0);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for row in options.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(val, label, tooltip) in row {
                    let active = val == current;
                    let (rect, mut resp) =
                        ui.allocate_exact_size(Vec2::new(pill_w, 30.0), Sense::click());
                    if !tooltip.is_empty() {
                        resp = resp.on_hover_text(tooltip);
                    }
                    let act_t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.14);
                    let hov_t =
                        ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);

                    let idle_bg = lerp_color(BG_INSET, BG_HOVER, hov_t);
                    let act_bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov_t);
                    let bg = lerp_color(idle_bg, act_bg, act_t);
                    let border = lerp_color(
                        lerp_color(BORDER_PILL, BORDER_STRONG, hov_t),
                        SURFACE_LIGHT,
                        act_t,
                    );
                    let text_col = lerp_color(
                        lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t),
                        TEXT_ON_LIGHT,
                        act_t,
                    );

                    let p = ui.painter();
                    p.rect_filled(rect, CornerRadius::same(255), bg);
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(255),
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );

                    let upper = label.to_ascii_uppercase();
                    let font = theme::mono(10.0);
                    p.text(rect.center(), Align2::CENTER_CENTER, &upper, font, text_col);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() && !active {
                        picked = Some(val);
                    }
                }
            });
        }
    });
    picked
}

/// Clean minimalist circular ring gauge matching the website's `Footprint` glass tiles.
/// Thin translucent ring track + crisp white/semantic arc + `Doto` number + quiet label.
pub fn clean_ring_gauge(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    sub_text: &str,
    progress_01: Option<f32>,
    accent: Color32,
) {
    let total_w = ui.available_width().max(130.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, 166.0), Sense::hover());
    let target_f = progress_01.unwrap_or(0.0).clamp(0.0, 1.0);
    let anim_f = ui
        .ctx()
        .animate_value_with_time(resp.id.with(label), target_f, 0.24);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.16);
    let p = ui.painter();

    let tile_bg = lerp_color(
        Color32::from_rgb(0x11, 0x13, 0x19),
        Color32::from_rgb(0x16, 0x18, 0x20),
        hov,
    );
    let tile_border = Color32::from_rgba_unmultiplied(255, 255, 255, (24.0 + hov * 24.0) as u8);
    p.rect_filled(rect, CornerRadius::same(20), tile_bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0, tile_border),
        egui::StrokeKind::Inside,
    );

    // Subtle top rim gleam
    p.line_segment(
        [
            Pos2::new(rect.min.x + 20.0, rect.min.y + 0.75),
            Pos2::new(rect.max.x - 20.0, rect.min.y + 0.75),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
    );

    // Clean thin ring (like website Footprint SVG gauges)
    let center = Pos2::new(rect.center().x, rect.min.y + 52.0);
    let radius = 26.0;
    p.circle_stroke(
        center,
        radius,
        Stroke::new(2.5, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
    );

    if progress_01.is_some() && anim_f > 0.01 {
        let start_ang = -std::f32::consts::FRAC_PI_2;
        let sweep = std::f32::consts::TAU * anim_f;
        let steps = ((sweep / 0.14).ceil() as usize).clamp(4, 48);
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = start_ang + sweep * (i as f32 / steps as f32);
                Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(2.8, accent)));
    }

    // Center micro-dot
    p.circle_filled(
        center,
        3.0,
        if progress_01.is_some() { accent } else { TEXT_MUTED },
    );

    // Doto hero metric below the ring
    let val_font = if value_text.len() > 6 {
        theme::display(15.0)
    } else {
        theme::display(21.0)
    };
    p.text(
        Pos2::new(rect.center().x, rect.min.y + 106.0),
        Align2::CENTER_CENTER,
        value_text,
        val_font,
        TEXT_PRIMARY,
    );

    // Quiet uppercase label + secondary detail
    p.text(
        Pos2::new(rect.center().x, rect.min.y + 132.0),
        Align2::CENTER_CENTER,
        label.to_ascii_uppercase(),
        theme::mono(10.0),
        TEXT_SECONDARY,
    );
    if !sub_text.is_empty() {
        p.text(
            Pos2::new(rect.center().x, rect.min.y + 149.0),
            Align2::CENTER_CENTER,
            sub_text,
            theme::mono(10.0),
            TEXT_MUTED,
        );
    }
}

/// Soft rounded rolling intensity cells (used by Power wattage history).
pub fn block_heatmap(
    ui: &mut egui::Ui,
    samples: &VecDeque<f32>,
    min_val: f32,
    max_val: f32,
    accent: Color32,
    rows: usize,
    cols: usize,
) {
    let rows = rows.clamp(2, 6);
    let cols = cols.clamp(8, 24);
    let total = rows * cols;
    let avail_w = ui.available_width().max(180.0);
    let gap = 3.0;
    let cell_h = 10.0;
    let grid_h = rows as f32 * cell_h + (rows.saturating_sub(1) as f32) * gap;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(avail_w, grid_h + 20.0), Sense::hover());
    let p = ui.painter();

    let cell_w = ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(4.0);
    let span = (max_val - min_val).max(1.0);
    let n = samples.len();

    for idx in 0..total {
        let r = idx / cols;
        let c = idx % cols;
        let x0 = outer.min.x + c as f32 * (cell_w + gap);
        let y0 = outer.min.y + r as f32 * (cell_h + gap);
        let cell = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(cell_w, cell_h));

        let sample_opt = if idx + n >= total {
            samples.get(idx + n - total).copied()
        } else {
            None
        };

        let col = if let Some(v) = sample_opt {
            let t = ((v - min_val) / span).clamp(0.0, 1.0);
            if t < 0.08 {
                BG_CELL_OFF
            } else if t < 0.85 {
                lerp_color(BG_ELEVATED, Color32::from_rgb(0xA4, 0xAB, 0xBA), t)
            } else {
                lerp_color(SURFACE_LIGHT, accent, ((t - 0.85) / 0.15).clamp(0.0, 1.0))
            }
        } else {
            BG_INSET
        };
        p.rect_filled(cell, CornerRadius::same(3), col);
    }

    let ly = outer.min.y + grid_h + 12.0;
    p.text(
        Pos2::new(outer.min.x, ly),
        Align2::LEFT_CENTER,
        "LOW",
        theme::mono(10.0),
        TEXT_MUTED,
    );
    let steps = [
        BG_CELL_OFF,
        Color32::from_rgb(0x36, 0x3A, 0x46),
        Color32::from_rgb(0x6E, 0x74, 0x84),
        Color32::from_rgb(0xB8, 0xBE, 0xCC),
        accent,
    ];
    let mut sx = outer.min.x + 34.0;
    for sc in steps {
        p.circle_filled(Pos2::new(sx, ly), 3.2, sc);
        sx += 10.0;
    }
    p.text(
        Pos2::new(sx + 4.0, ly),
        Align2::LEFT_CENTER,
        "HIGH",
        theme::mono(10.0),
        TEXT_MUTED,
    );
}

pub fn draw_sparkline(
    ui: &mut egui::Ui,
    samples: &VecDeque<f32>,
    min_val: f32,
    max_val: f32,
    accent: Color32,
    height: f32,
) {
    let desired = Vec2::new(ui.available_width().max(40.0), height);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(14), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    if samples.len() < 2 {
        return;
    }

    let span = (max_val - min_val).max(1.0);
    let pad = 8.0;
    let w = (rect.width() - pad * 2.0).max(1.0);
    let h = (rect.height() - pad * 2.0).max(1.0);

    let pts: Vec<Pos2> = samples
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let tx = i as f32 / (samples.len() - 1) as f32;
            let ty = ((v - min_val) / span).clamp(0.0, 1.0);
            Pos2::new(rect.min.x + pad + tx * w, rect.max.y - pad - ty * h)
        })
        .collect();

    let mut mesh = egui::Mesh::default();
    let base_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 30);
    for (i, &pt) in pts.iter().enumerate() {
        let bot = Pos2::new(pt.x, rect.max.y - 4.0);
        let idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(pt, base_col);
        mesh.colored_vertex(bot, Color32::TRANSPARENT);
        if i > 0 {
            mesh.add_triangle(idx - 2, idx - 1, idx);
            mesh.add_triangle(idx - 1, idx + 1, idx);
        }
    }
    p.add(mesh);

    p.add(Shape::line(pts.clone(), Stroke::new(1.8, accent)));
    if let Some(&last) = pts.last() {
        p.circle_filled(last, 3.0, SURFACE_LIGHT_HOVER);
    }
}

/// Smooth pill battery bar with Start / Stop threshold markers.
pub fn battery_cell_bar(
    ui: &mut egui::Ui,
    pct: u8,
    charging: bool,
    ac_connected: bool,
    cap_marker_pct: Option<u8>,
    start_marker_pct: Option<u8>,
) {
    let avail_w = ui.available_width().max(180.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
    let frac = ui
        .ctx()
        .animate_value_with_time(resp.id.with("bat"), (pct.min(100) as f32) / 100.0, 0.22);
    let p = ui.painter();

    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 4.0),
        Pos2::new(rect.max.x - 6.0, rect.max.y - 4.0),
    );
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(bar.max.x + 2.0, bar.center().y - 3.5),
            Pos2::new(rect.max.x, bar.center().y + 3.5),
        ),
        CornerRadius::same(2),
        TICK_CORNER,
    );

    p.rect_filled(bar, CornerRadius::same(255), BG_INSET);
    p.rect_stroke(
        bar,
        CornerRadius::same(255),
        Stroke::new(1.0, BORDER_PILL),
        egui::StrokeKind::Inside,
    );

    let fill_col = if charging {
        ACCENT_OK
    } else if pct <= 15 {
        theme::ACCENT_PERF
    } else if pct <= 30 {
        theme::ACCENT_CUSTOM
    } else if ac_connected {
        SURFACE_LIGHT
    } else {
        ACCENT_OK
    };

    let inner = bar.shrink(3.0);
    let fill_w = (inner.width() * frac).max(if frac > 0.01 { 8.0 } else { 0.0 });
    if fill_w > 0.5 {
        p.rect_filled(
            Rect::from_min_size(inner.min, Vec2::new(fill_w, inner.height())),
            CornerRadius::same(255),
            fill_col,
        );
    }

    if let Some(st) = start_marker_pct {
        let sx = inner.min.x + inner.width() * (st.min(100) as f32 / 100.0);
        p.line_segment(
            [Pos2::new(sx, bar.min.y - 2.0), Pos2::new(sx, bar.max.y + 2.0)],
            Stroke::new(1.5, ACCENT_QUIET),
        );
    }
    if let Some(cap) = cap_marker_pct {
        let cx = inner.min.x + inner.width() * (cap.min(100) as f32 / 100.0);
        p.line_segment(
            [Pos2::new(cx, bar.min.y - 2.0), Pos2::new(cx, bar.max.y + 2.0)],
            Stroke::new(2.0, theme::ACCENT_CUSTOM),
        );
    }
}

pub fn setting_row(ui: &mut egui::Ui, title: &str, desc: &str, control: impl FnOnce(&mut egui::Ui)) {
    setting_row_w(ui, title, desc, 240.0, control);
}

pub fn setting_row_w(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    right_reserve: f32,
    control: impl FnOnce(&mut egui::Ui),
) {
    let total_w = ui.available_width().max(240.0);
    let left_w = (total_w - right_reserve - 14.0).max(140.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_max_width(left_w);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(title)
                            .font(theme::mono(11.5))
                            .color(TEXT_PRIMARY),
                    )
                    .truncate(),
                );
                if !desc.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(desc)
                                .font(theme::mono(10.0))
                                .color(TEXT_MUTED),
                        )
                        .wrap(),
                    );
                }
            },
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
    ui.add_space(3.0);
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let k = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * k) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * k) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * k) as u8,
    )
}

/// Subtle horizontal glass hairline divider.
pub fn hairline_divider(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(20.0), 1.0), Sense::hover());
    ui.painter().line_segment(
        [Pos2::new(r.min.x, r.center().y), Pos2::new(r.max.x, r.center().y)],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
    );
}
