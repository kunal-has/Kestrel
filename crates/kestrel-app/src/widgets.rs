//! Architectural monochrome vector UI primitives:
//! - Crisp hairline icons, sharp toggles, sliders, segmented controls & pill grids
//! - Segmented pill-bar rows (`segmented_meter_row`), hatched architectural radial gauges
//!   (`hatched_radial_dial`), rolling 60-sample block intensity matrix (`block_heatmap`),
//!   and inverted keycap shortcut badges (`keycap_hint`).

use std::collections::VecDeque;

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::theme::{
    self, ACCENT_OK, ACCENT_QUIET, BG_CELL_OFF, BG_ELEVATED, BG_HOVER, BG_INSET, BORDER_HAIRLINE,
    BORDER_PILL, BORDER_STRONG, SURFACE_LIGHT, SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT,
    TEXT_PRIMARY, TEXT_SECONDARY, TICK_CORNER,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Overview,
    Thermal,
    Lighting,
    Power,
    Hardware,
    Diagnostics,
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
        IconKind::Overview => {
            let gap = 1.4;
            let p1 = Rect::from_min_max(Pos2::new(c.x - r, c.y - r), Pos2::new(c.x - gap, c.y - gap));
            let p2 = Rect::from_min_max(Pos2::new(c.x + gap, c.y - r), Pos2::new(c.x + r, c.y - gap));
            let p3 = Rect::from_min_max(Pos2::new(c.x - r, c.y + gap), Pos2::new(c.x - gap, c.y + r));
            let p4 = Rect::from_min_max(Pos2::new(c.x + gap, c.y + gap), Pos2::new(c.x + r, c.y + r));
            for p in [p1, p2, p3, p4] {
                painter.rect_stroke(p, CornerRadius::same(1), st, egui::StrokeKind::Inside);
            }
        }
        IconKind::Thermal => {
            painter.circle_stroke(Pos2::new(c.x, c.y + r * 0.52), r * 0.40, st);
            painter.line_segment(
                [Pos2::new(c.x - 1.9, c.y + r * 0.16), Pos2::new(c.x - 1.9, c.y - r * 0.82)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + 1.9, c.y + r * 0.16), Pos2::new(c.x + 1.9, c.y - r * 0.82)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - 1.9, c.y - r * 0.82), Pos2::new(c.x + 1.9, c.y - r * 0.82)],
                st,
            );
        }
        IconKind::Lighting => {
            let kb = Rect::from_center_size(c, Vec2::new(r * 2.1, r * 1.32));
            painter.rect_stroke(kb, CornerRadius::same(1), st, egui::StrokeKind::Inside);
            for i in -1..=1 {
                let x = c.x + i as f32 * r * 0.55;
                painter.line_segment([Pos2::new(x - 1.0, c.y - 1.8), Pos2::new(x + 1.0, c.y - 1.8)], st);
            }
            painter.line_segment(
                [Pos2::new(c.x - r * 0.55, c.y + 2.2), Pos2::new(c.x + r * 0.55, c.y + 2.2)],
                st,
            );
        }
        IconKind::Power => {
            let body = Rect::from_center_size(Pos2::new(c.x - 1.0, c.y), Vec2::new(r * 1.85, r * 1.08));
            painter.rect_stroke(body, CornerRadius::same(1), st, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(body.max.x + 2.0, c.y - 2.4), Pos2::new(body.max.x + 2.0, c.y + 2.4)],
                Stroke::new(1.8, color),
            );
            painter.line_segment([Pos2::new(c.x - 2.0, c.y - 1.8), Pos2::new(c.x - 2.0, c.y + 1.8)], st);
        }
        IconKind::Hardware => {
            let chip = Rect::from_center_size(c, Vec2::new(r * 1.24, r * 1.24));
            painter.rect_stroke(chip, CornerRadius::same(1), st, egui::StrokeKind::Inside);
            for d in [-0.35f32, 0.35] {
                let o = r * d;
                painter.line_segment([Pos2::new(c.x + o, chip.min.y), Pos2::new(c.x + o, chip.min.y - 2.5)], st);
                painter.line_segment([Pos2::new(c.x + o, chip.max.y), Pos2::new(c.x + o, chip.max.y + 2.5)], st);
                painter.line_segment([Pos2::new(chip.min.x, c.y + o), Pos2::new(chip.min.x - 2.5, c.y + o)], st);
                painter.line_segment([Pos2::new(chip.max.x, c.y + o), Pos2::new(chip.max.x + 2.5, c.y + o)], st);
            }
        }
        IconKind::Diagnostics => {
            let pts = [
                Pos2::new(c.x - r, c.y),
                Pos2::new(c.x - r * 0.45, c.y),
                Pos2::new(c.x - r * 0.15, c.y - r * 0.72),
                Pos2::new(c.x + r * 0.2, c.y + r * 0.68),
                Pos2::new(c.x + r * 0.5, c.y),
                Pos2::new(c.x + r, c.y),
            ];
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], st);
            }
        }
        IconKind::Minimize => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.75, c.y + 1.0), Pos2::new(c.x + r * 0.75, c.y + 1.0)],
                st,
            );
        }
        IconKind::Maximize => {
            let b = Rect::from_center_size(c, Vec2::splat(r * 1.25));
            painter.rect_stroke(b, CornerRadius::same(1), st, egui::StrokeKind::Inside);
        }
        IconKind::Close => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.62, c.y - r * 0.62), Pos2::new(c.x + r * 0.62, c.y + r * 0.62)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + r * 0.62, c.y - r * 0.62), Pos2::new(c.x - r * 0.62, c.y + r * 0.62)],
                st,
            );
        }
    }
}

/// Crisp architectural slide toggle (sharp 2px housing + inverted chalk block thumb).
pub fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired = Vec2::new(36.0, 18.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_with_time(resp.id, *value, 0.14);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.10);
    let bg = lerp_color(BG_INSET, SURFACE_LIGHT, how_on);
    let border = lerp_color(lerp_color(BORDER_PILL, BORDER_STRONG, hov), SURFACE_LIGHT, how_on);
    let knob = lerp_color(TEXT_SECONDARY, TEXT_ON_LIGHT, how_on);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let kx = egui::lerp((rect.min.x + 3.0)..=(rect.max.x - 15.0), how_on);
    let thumb = Rect::from_min_size(Pos2::new(kx, rect.min.y + 3.0), Vec2::new(12.0, 12.0));
    p.rect_filled(thumb, CornerRadius::same(1), knob);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Compact architectural status tag (`1px` hairline, optional crisp square indicator dot).
pub fn pill_badge(ui: &mut egui::Ui, text: &str, dot_color: Option<Color32>) {
    egui::Frame::new()
        .fill(BG_INSET)
        .stroke(Stroke::new(1.0, BORDER_PILL))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if let Some(c) = dot_color {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                    ui.painter().rect_filled(
                        Rect::from_center_size(r.center(), Vec2::splat(5.0)),
                        CornerRadius::same(1),
                        c,
                    );
                }
                ui.label(
                    egui::RichText::new(text.to_ascii_uppercase())
                        .font(theme::mono(10.0))
                        .color(TEXT_SECONDARY),
                );
            });
        });
}

/// High-contrast inverted chalk badge (like Reference 1's `100%` / `53%` / `ACTIVE` pills).
pub fn inverted_pill(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(SURFACE_LIGHT)
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text.to_ascii_uppercase())
                    .font(theme::mono(10.0))
                    .color(TEXT_ON_LIGHT),
            );
        });
}

/// Inverted keycap shortcut button inspired by Reference 2 (`^1 OVERVIEW`).
pub fn keycap_hint(ui: &mut egui::Ui, key: &str, label: &str, active: bool) -> egui::Response {
    let key_font = theme::mono(10.0);
    let lbl_font = theme::mono(10.0);
    let key_w = (key.len() as f32 * 6.5 + 8.0).max(20.0);
    let lbl_w = label.len() as f32 * 6.4 + 6.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(key_w + lbl_w + 4.0, 18.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.10);
    let p = ui.painter();

    let key_rect = Rect::from_min_size(Pos2::new(rect.min.x, rect.min.y + 1.0), Vec2::new(key_w, 16.0));
    let key_bg = if active {
        SURFACE_LIGHT_HOVER
    } else {
        lerp_color(BG_ELEVATED, SURFACE_LIGHT, hov)
    };
    let key_fg = if active || hov > 0.5 {
        TEXT_ON_LIGHT
    } else {
        TEXT_PRIMARY
    };
    p.rect_filled(key_rect, CornerRadius::same(1), key_bg);
    p.text(key_rect.center(), Align2::CENTER_CENTER, key, key_font, key_fg);

    let lbl_col = if active {
        TEXT_PRIMARY
    } else {
        lerp_color(TEXT_MUTED, TEXT_PRIMARY, hov)
    };
    p.text(
        Pos2::new(key_rect.max.x + 5.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        lbl_font,
        lbl_col,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Primary inverted chalk architectural action button with subtle star marker.
pub fn star_action_capsule(ui: &mut egui::Ui, label: &str, width: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 29.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.16);
    let bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov);
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(2), bg);
    let star_c = Pos2::new(rect.min.x + 14.0, rect.center().y);
    paint_star_emblem_rot(
        p,
        star_c,
        5.0 + hov * 0.5,
        hov * std::f32::consts::FRAC_PI_4,
        TEXT_ON_LIGHT,
    );
    p.text(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        label.to_ascii_uppercase(),
        theme::mono(11.5),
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
    let desired = Vec2::new(width, 18.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let min = *range.start();
    let max = *range.end();
    if (resp.clicked() || resp.dragged()) && (max - min).abs() > 1e-6 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t =
                ((pos.x - (rect.min.x + 6.0)) / (rect.width() - 12.0).max(1.0)).clamp(0.0, 1.0);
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
        Pos2::new(rect.min.x + 6.0, rect.center().y - 2.0),
        Pos2::new(rect.max.x - 6.0, rect.center().y + 2.0),
    );
    p.rect_filled(track, CornerRadius::same(1), BG_CELL_OFF);
    let fill = Rect::from_min_max(
        track.min,
        Pos2::new(egui::lerp(track.x_range(), t), track.max.y),
    );
    let fill_col = if accent == ACCENT_QUIET {
        SURFACE_LIGHT
    } else {
        accent
    };
    p.rect_filled(fill, CornerRadius::same(1), fill_col);

    let kx = fill.max.x;
    let thumb = Rect::from_center_size(
        Pos2::new(kx, rect.center().y),
        Vec2::new(7.0 + hot * 1.5, 12.0 + hot * 1.5),
    );
    p.rect_filled(thumb, CornerRadius::same(1), SURFACE_LIGHT_HOVER);
    p.rect_stroke(
        thumb,
        CornerRadius::same(1),
        Stroke::new(1.0, BG_INSET),
        egui::StrokeKind::Inside,
    );
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    resp
}

/// Crisp architectural segmented control (sharp 2px tabs, inverted chalk active fill).
pub fn segmented_bar<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, Option<Color32>)],
    current: T,
) -> Option<T> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for &(val, label, dot) in options {
            let active = val == current;
            let font = theme::mono(11.5);
            let upper = label.to_ascii_uppercase();
            let galley = ui
                .painter()
                .layout_no_wrap(upper.clone(), font.clone(), TEXT_PRIMARY);
            let pad_l = if dot.is_some() { 18.0 } else { 10.0 };
            let btn_w = (galley.size().x + pad_l + 10.0).max(40.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 25.0), Sense::click());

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
            p.rect_filled(rect, CornerRadius::same(2), bg);
            p.rect_stroke(
                rect,
                CornerRadius::same(2),
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );

            if let Some(dc) = dot {
                let dpos = Pos2::new(rect.min.x + 9.0, rect.center().y);
                let dot_draw = if active && dc == SURFACE_LIGHT {
                    TEXT_ON_LIGHT
                } else {
                    dc
                };
                p.rect_filled(
                    Rect::from_center_size(dpos, Vec2::splat(5.0)),
                    CornerRadius::same(1),
                    dot_draw,
                );
                p.text(
                    Pos2::new(rect.min.x + 17.0, rect.center().y),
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

/// Multi-row sharp architectural button grid (e.g. 12 lighting effects in 2×6).
pub fn pill_grid<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, &str)],
    current: T,
    cols: usize,
) -> Option<T> {
    let cols = cols.max(1);
    let mut picked = None;
    let avail = ui.available_width().max(240.0);
    let gap = 5.0;
    let pill_w = ((avail - (cols.saturating_sub(1) as f32) * gap) / cols as f32)
        .floor()
        .max(48.0);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        for row in options.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(val, label, tooltip) in row {
                    let active = val == current;
                    let (rect, mut resp) =
                        ui.allocate_exact_size(Vec2::new(pill_w, 27.0), Sense::click());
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
                    p.rect_filled(rect, CornerRadius::same(2), bg);
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(2),
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );

                    let upper = label.to_ascii_uppercase();
                    let mut font = theme::mono(11.5);
                    let galley = p.layout_no_wrap(upper.clone(), font.clone(), TEXT_PRIMARY);
                    if galley.size().x > pill_w - 10.0 {
                        font = theme::mono(10.0);
                    }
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

/// Segmented horizontal pill-bar row inspired by Reference 1's "Traffic sources" list.
/// Zero allocations; adapts cleanly to any column width.
pub fn segmented_meter_row(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    fraction_01: f32,
    segments: usize,
    active_color: Color32,
) {
    let segs = segments.clamp(8, 40);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(theme::mono(11.5))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(value_text)
                        .font(theme::mono(11.5))
                        .color(TEXT_SECONDARY),
                );
            });
        });

        let avail_w = ui.available_width().max(80.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 6.0), Sense::hover());
        let anim_f = ui.ctx().animate_value_with_time(
            resp.id.with(label),
            fraction_01.clamp(0.0, 1.0),
            0.22,
        );
        let p = ui.painter();
        let gap = 2.5;
        let seg_w = ((rect.width() - gap * (segs.saturating_sub(1) as f32)) / segs as f32).max(2.0);
        let lit = (anim_f * segs as f32).round() as usize;

        for i in 0..segs {
            let x0 = rect.min.x + i as f32 * (seg_w + gap);
            let seg_rect =
                Rect::from_min_max(Pos2::new(x0, rect.min.y), Pos2::new(x0 + seg_w, rect.max.y));
            let col = if i < lit { active_color } else { BG_CELL_OFF };
            p.rect_filled(seg_rect, CornerRadius::same(1), col);
        }
    });
}

/// Hatched architectural radial gauge inspired by Reference 1's monochrome hatched pie chart.
/// Draws an ultra-crisp outer dial with diagonal architectural hatch strokes inside the active
/// progress arc + a clean center dot-matrix readout.
pub fn hatched_radial_dial(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    sub_text: &str,
    progress_01: Option<f32>,
    accent: Color32,
) {
    let total_w = ui.available_width().max(136.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, 152.0), Sense::hover());
    let target_f = progress_01.unwrap_or(0.0).clamp(0.0, 1.0);
    let anim_f = ui
        .ctx()
        .animate_value_with_time(resp.id.with(label), target_f, 0.24);
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(2), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    let center = Pos2::new(rect.center().x, rect.min.y + 78.0);
    let outer_r = 46.0;
    let inner_r = 32.0;

    // Subtle concentric hairline rings
    p.circle_stroke(center, outer_r, Stroke::new(1.0, BORDER_PILL));
    p.circle_stroke(center, inner_r, Stroke::new(1.0, BORDER_HAIRLINE));

    // Radial tick marks around perimeter (24 fine architectural graduations)
    let start_ang = -std::f32::consts::FRAC_PI_2;
    let total_ticks = 36usize;
    let lit_ticks = (anim_f * total_ticks as f32).round() as usize;
    for i in 0..total_ticks {
        let a = start_ang + std::f32::consts::TAU * (i as f32 / total_ticks as f32);
        let (sa, ca) = a.sin_cos();
        let is_lit = progress_01.is_some() && i < lit_ticks;
        let r0 = if is_lit { inner_r + 2.5 } else { inner_r + 5.0 };
        let r1 = outer_r - 2.0;
        let col = if is_lit { accent } else { BG_CELL_OFF };
        let sw = if is_lit { 2.0 } else { 1.1 };
        p.line_segment(
            [
                Pos2::new(center.x + r0 * ca, center.y + r0 * sa),
                Pos2::new(center.x + r1 * ca, center.y + r1 * sa),
            ],
            Stroke::new(sw, col),
        );
    }

    // Fine diagonal hatch lines inside the inner circle for architectural texture (Reference 1 nod)
    let hatch_col = Color32::from_rgb(0x16, 0x18, 0x20);
    let r_hatch = inner_r - 3.0;
    let mut off = -r_hatch * 1.4;
    while off <= r_hatch * 1.4 {
        // Line y = -x + off clipped to circle x^2 + y^2 = r_hatch^2
        let disc = 2.0 * r_hatch * r_hatch - off * off;
        if disc > 0.0 {
            let root = disc.sqrt();
            let x1 = (off - root) * 0.5;
            let y1 = off - x1;
            let x2 = (off + root) * 0.5;
            let y2 = off - x2;
            p.line_segment(
                [Pos2::new(center.x + x1, center.y + y1), Pos2::new(center.x + x2, center.y + y2)],
                Stroke::new(1.0, hatch_col),
            );
        }
        off += 5.5;
    }

    // Solid dark disc backing the center text so numbers stay ultra-legible
    p.circle_filled(center, 22.0, BG_INSET);

    p.text(
        Pos2::new(rect.min.x + 10.0, rect.min.y + 13.0),
        Align2::LEFT_CENTER,
        label.to_ascii_uppercase(),
        theme::mono(10.0),
        TEXT_MUTED,
    );
    let val_font = if value_text.len() > 5 {
        theme::mono(13.0)
    } else {
        theme::display(21.0)
    };
    p.text(
        Pos2::new(center.x, center.y),
        Align2::CENTER_CENTER,
        value_text,
        val_font,
        TEXT_PRIMARY,
    );
    if !sub_text.is_empty() {
        p.text(
            Pos2::new(center.x, rect.max.y - 12.0),
            Align2::CENTER_CENTER,
            sub_text,
            theme::mono(10.0),
            TEXT_SECONDARY,
        );
    }
}

/// Rolling discrete cell intensity heatmap inspired by Reference 1's "Sales by hour" grid.
/// Maps the latest `rows * cols` samples onto crisp monochrome/accented cells with a `LOW ... HIGH` legend.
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
    let gap = 2.5;
    let cell_h = 11.0;
    let grid_h = rows as f32 * cell_h + (rows.saturating_sub(1) as f32) * gap;
    let legend_h = 16.0;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(avail_w, grid_h + legend_h + 6.0), Sense::hover());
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

        // Right-align the rolling history so newest samples sit at the bottom-right cell.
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
        p.rect_filled(cell, CornerRadius::same(1), col);
        if sample_opt.is_none() {
            p.rect_stroke(
                cell,
                CornerRadius::same(1),
                Stroke::new(0.8, BORDER_HAIRLINE),
                egui::StrokeKind::Inside,
            );
        }
    }

    // Minimal `LOWER ░░▒▒▓▓██ HIGHER` legend
    let ly = outer.min.y + grid_h + 12.0;
    p.text(
        Pos2::new(outer.min.x, ly),
        Align2::LEFT_CENTER,
        "LOWER",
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
    let mut sx = outer.min.x + 42.0;
    for sc in steps {
        p.rect_filled(
            Rect::from_center_size(Pos2::new(sx, ly), Vec2::splat(7.0)),
            CornerRadius::same(1),
            sc,
        );
        sx += 10.0;
    }
    p.text(
        Pos2::new(sx + 4.0, ly),
        Align2::LEFT_CENTER,
        "HIGHER",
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

    p.rect_filled(rect, CornerRadius::same(2), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    // Subtle horizontal grid rule at midpoint
    p.line_segment(
        [
            Pos2::new(rect.min.x + 4.0, rect.center().y),
            Pos2::new(rect.max.x - 4.0, rect.center().y),
        ],
        Stroke::new(1.0, Color32::from_rgb(0x14, 0x16, 0x1C)),
    );

    if samples.len() < 2 {
        return;
    }

    let span = (max_val - min_val).max(1.0);
    let pad = 5.0;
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
    let base_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 28);
    for (i, &pt) in pts.iter().enumerate() {
        let bot = Pos2::new(pt.x, rect.max.y - 2.0);
        let idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(pt, base_col);
        mesh.colored_vertex(bot, Color32::TRANSPARENT);
        if i > 0 {
            mesh.add_triangle(idx - 2, idx - 1, idx);
            mesh.add_triangle(idx - 1, idx + 1, idx);
        }
    }
    p.add(mesh);

    for pair in pts.windows(2) {
        p.line_segment([pair[0], pair[1]], Stroke::new(1.5, accent));
    }
    if let Some(&last) = pts.last() {
        p.rect_filled(
            Rect::from_center_size(last, Vec2::splat(4.5)),
            CornerRadius::same(1),
            SURFACE_LIGHT_HOVER,
        );
    }
}

/// Visual segmented architectural battery bar with Start / Stop threshold markers.
pub fn battery_cell_bar(
    ui: &mut egui::Ui,
    pct: u8,
    charging: bool,
    ac_connected: bool,
    cap_marker_pct: Option<u8>,
    start_marker_pct: Option<u8>,
) {
    let avail_w = ui.available_width().max(180.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 24.0), Sense::hover());
    let frac = ui
        .ctx()
        .animate_value_with_time(resp.id.with("bat"), (pct.min(100) as f32) / 100.0, 0.22);
    let p = ui.painter();

    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 3.0),
        Pos2::new(rect.max.x - 7.0, rect.max.y - 3.0),
    );
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(bar.max.x + 2.0, bar.center().y - 4.0),
            Pos2::new(rect.max.x, bar.center().y + 4.0),
        ),
        CornerRadius::same(1),
        TICK_CORNER,
    );

    p.rect_filled(bar, CornerRadius::same(2), BG_INSET);
    p.rect_stroke(
        bar,
        CornerRadius::same(2),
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
    let segs = 20usize;
    let gap = 2.0;
    let seg_w = ((inner.width() - gap * (segs - 1) as f32) / segs as f32).max(2.0);
    let lit = (frac * segs as f32).round() as usize;
    for i in 0..segs {
        let x0 = inner.min.x + i as f32 * (seg_w + gap);
        let seg = Rect::from_min_max(Pos2::new(x0, inner.min.y), Pos2::new(x0 + seg_w, inner.max.y));
        p.rect_filled(seg, CornerRadius::same(1), if i < lit { fill_col } else { BG_CELL_OFF });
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
    ui.add_space(2.0);
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let k = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * k) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * k) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * k) as u8,
    )
}

/// Subtle architectural horizontal rule (`1px` opaque hairline).
pub fn hairline_divider(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(20.0), 1.0), Sense::hover());
    ui.painter().line_segment(
        [Pos2::new(r.min.x, r.center().y), Pos2::new(r.max.x, r.center().y)],
        Stroke::new(1.0, BORDER_HAIRLINE),
    );
}
