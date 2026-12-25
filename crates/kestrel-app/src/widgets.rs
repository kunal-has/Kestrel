//! Sculpted Matte Bento animated custom vector widgets:
//! - Rotating-hover 4-point star emblem (`paint_star_emblem`, `star_action_capsule`)
//! - Smoothly animated **Overlapping Stacked Card Deck** (`stacked_deck`) with ZERO text clipping
//! - Interactive hover-fanning **Layered Swatch Card** (`fanned_swatch_card`) with ambient glow
//! - Fluid spring-eased capsules (`segmented_bar`, `pill_grid`), radial arc dials, and sliders.

use std::collections::VecDeque;

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::theme::{
    self, ACCENT_OK, ACCENT_QUIET, BG_CARD, BG_CARD_ALT, BG_ELEVATED, BG_HOVER, BG_INSET,
    BORDER_HAIRLINE, BORDER_PILL, BORDER_STRONG, DECK_STEP_0, DECK_STEP_1, DECK_STEP_2,
    SURFACE_LIGHT, SURFACE_LIGHT_HOVER, TEXT_MUTED, TEXT_ON_LIGHT, TEXT_ON_LIGHT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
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

/// Paints the crisp 4-point star emblem with optional smooth rotation angle.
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
    let st = Stroke::new(1.5, color);

    match kind {
        IconKind::Overview => {
            let p1 = Rect::from_min_max(Pos2::new(c.x - r, c.y - r), Pos2::new(c.x - 1.2, c.y - 1.2));
            let p2 = Rect::from_min_max(Pos2::new(c.x + 1.2, c.y - r), Pos2::new(c.x + r, c.y + 1.2));
            let p3 = Rect::from_min_max(Pos2::new(c.x - r, c.y + 1.2), Pos2::new(c.x - 1.2, c.y + r));
            let p4 = Rect::from_min_max(Pos2::new(c.x + 1.2, c.y + 3.2), Pos2::new(c.x + r, c.y + r));
            for p in [p1, p2, p3, p4] {
                painter.rect_stroke(p, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            }
        }
        IconKind::Thermal => {
            painter.circle_stroke(Pos2::new(c.x, c.y + r * 0.52), r * 0.42, st);
            painter.line_segment([Pos2::new(c.x - 2.0, c.y + r * 0.18), Pos2::new(c.x - 2.0, c.y - r * 0.8)], st);
            painter.line_segment([Pos2::new(c.x + 2.0, c.y + r * 0.18), Pos2::new(c.x + 2.0, c.y - r * 0.8)], st);
            painter.line_segment([Pos2::new(c.x - 2.0, c.y - r * 0.8), Pos2::new(c.x + 2.0, c.y - r * 0.8)], st);
        }
        IconKind::Lighting => {
            let kb = Rect::from_center_size(c, Vec2::new(r * 2.1, r * 1.35));
            painter.rect_stroke(kb, CornerRadius::same(3), st, egui::StrokeKind::Inside);
            for i in -1..=1 {
                let x = c.x + i as f32 * r * 0.55;
                painter.line_segment([Pos2::new(x - 1.0, c.y - 1.8), Pos2::new(x + 1.0, c.y - 1.8)], st);
            }
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y + 2.2), Pos2::new(c.x + r * 0.55, c.y + 2.2)], st);
        }
        IconKind::Power => {
            let body = Rect::from_center_size(Pos2::new(c.x - 1.0, c.y), Vec2::new(r * 1.85, r * 1.1));
            painter.rect_stroke(body, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(body.max.x + 2.2, c.y - 2.5), Pos2::new(body.max.x + 2.2, c.y + 2.5)],
                Stroke::new(2.0, color),
            );
            painter.line_segment([Pos2::new(c.x - 2.0, c.y - 2.0), Pos2::new(c.x - 2.0, c.y + 2.0)], st);
        }
        IconKind::Hardware => {
            let chip = Rect::from_center_size(c, Vec2::new(r * 1.25, r * 1.25));
            painter.rect_stroke(chip, CornerRadius::same(2), st, egui::StrokeKind::Inside);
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
            painter.line_segment([Pos2::new(c.x - r * 0.75, c.y + 1.0), Pos2::new(c.x + r * 0.75, c.y + 1.0)], st);
        }
        IconKind::Maximize => {
            let b = Rect::from_center_size(c, Vec2::splat(r * 1.25));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
        }
        IconKind::Close => {
            painter.line_segment([Pos2::new(c.x - r * 0.62, c.y - r * 0.62), Pos2::new(c.x + r * 0.62, c.y + r * 0.62)], st);
            painter.line_segment([Pos2::new(c.x + r * 0.62, c.y - r * 0.62), Pos2::new(c.x - r * 0.62, c.y + r * 0.62)], st);
        }
    }
}

/// Smoothly animated tactile pill toggle.
pub fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired = Vec2::new(38.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_with_time(resp.id, *value, 0.16);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let bg = lerp_color(BG_INSET, SURFACE_LIGHT, how_on);
    let border = lerp_color(lerp_color(BORDER_PILL, BORDER_STRONG, hov), SURFACE_LIGHT, how_on);
    let knob = lerp_color(TEXT_SECONDARY, TEXT_ON_LIGHT, how_on);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), bg);
    p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let cx = egui::lerp(rect.min.x + 10.0..=rect.max.x - 10.0, how_on);
    p.circle_filled(Pos2::new(cx, rect.center().y), 6.4 + hov * 0.4, knob);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn pill_badge(ui: &mut egui::Ui, text: &str, dot_color: Option<Color32>) {
    egui::Frame::new()
        .fill(BG_INSET)
        .stroke(Stroke::new(1.0, BORDER_PILL))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                if let Some(c) = dot_color {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 2.8, c);
                }
                ui.label(
                    egui::RichText::new(text)
                        .font(theme::mono(10.5))
                        .color(TEXT_SECONDARY),
                );
            });
        });
}

/// Signature chalk-white floating capsule button with animated rotating 4-point star emblem!
pub fn star_action_capsule(ui: &mut egui::Ui, label: &str, width: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.20);
    let bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov);
    let p = ui.painter();

    // Subtle luminous halo on hover
    if hov > 0.01 {
        p.rect_filled(
            rect.expand(1.5 * hov),
            CornerRadius::same(17),
            Color32::from_rgba_unmultiplied(226, 229, 236, (34.0 * hov) as u8),
        );
    }
    p.rect_filled(rect, CornerRadius::same(16), bg);
    let star_c = Pos2::new(rect.min.x + 16.0, rect.center().y);
    p.circle_filled(star_c, 10.5, TEXT_ON_LIGHT);
    paint_star_emblem_rot(
        p,
        star_c,
        5.8 + hov * 0.6,
        hov * std::f32::consts::FRAC_PI_4,
        SURFACE_LIGHT_HOVER,
    );
    p.text(
        Pos2::new(rect.min.x + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::sans(12.0),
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
        0.14,
    );
    let t = ((*value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let p = ui.painter();
    let track = Rect::from_min_max(
        Pos2::new(rect.min.x + 7.0, rect.center().y - 2.3),
        Pos2::new(rect.max.x - 7.0, rect.center().y + 2.3),
    );
    p.rect_filled(track, CornerRadius::same(3), BG_INSET);
    let fill = Rect::from_min_max(
        track.min,
        Pos2::new(egui::lerp(track.x_range(), t), track.max.y),
    );
    let fill_col = if accent == ACCENT_QUIET {
        SURFACE_LIGHT
    } else {
        accent
    };
    p.rect_filled(fill, CornerRadius::same(3), fill_col);
    let kx = fill.max.x;
    let kc = Pos2::new(kx, rect.center().y);
    if hot > 0.01 {
        p.circle_filled(
            kc,
            9.5 * hot,
            Color32::from_rgba_unmultiplied(fill_col.r(), fill_col.g(), fill_col.b(), (42.0 * hot) as u8),
        );
    }
    let rad = 5.0 + hot * 1.4;
    p.circle_filled(kc, rad, SURFACE_LIGHT_HOVER);
    p.circle_stroke(kc, rad, Stroke::new(1.2, BG_INSET));
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    resp
}

/// Smoothly animated outlined matte capsules with crisp chalk-platinum active fill.
pub fn segmented_bar<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    options: &[(T, &str, Option<Color32>)],
    current: T,
) -> Option<T> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
        for &(val, label, dot) in options {
            let active = val == current;
            let font = theme::sans(11.8);
            let galley = ui
                .painter()
                .layout_no_wrap(label.to_string(), font.clone(), TEXT_PRIMARY);
            let pad_l = if dot.is_some() { 20.0 } else { 13.0 };
            let btn_w = (galley.size().x + pad_l + 13.0).max(48.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 27.0), Sense::click());

            let act_t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.16);
            let hov_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);

            let idle_bg = lerp_color(BG_INSET, BG_HOVER, hov_t);
            let act_bg = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov_t);
            let bg = lerp_color(idle_bg, act_bg, act_t);
            let border = lerp_color(
                lerp_color(BORDER_PILL, BORDER_STRONG, hov_t),
                SURFACE_LIGHT,
                act_t,
            );
            let text_col = lerp_color(lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hov_t), TEXT_ON_LIGHT, act_t);

            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(13), bg);
            p.rect_stroke(rect, CornerRadius::same(13), Stroke::new(1.0, border), egui::StrokeKind::Inside);

            if let Some(dc) = dot {
                let dpos = Pos2::new(rect.min.x + 11.0, rect.center().y);
                let dot_draw = if active && dc == SURFACE_LIGHT {
                    TEXT_ON_LIGHT
                } else {
                    dc
                };
                p.circle_filled(dpos, 3.0, dot_draw);
                p.text(
                    Pos2::new(rect.min.x + 19.5, rect.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    font,
                    text_col,
                );
            } else {
                p.text(rect.center(), Align2::CENTER_CENTER, label, font, text_col);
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

/// Multi-row sculpted animated capsule grid (e.g. 12 lighting effects in 2×6).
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
        .max(48.0);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for row in options.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(val, label, tooltip) in row {
                    let active = val == current;
                    let (rect, mut resp) =
                        ui.allocate_exact_size(Vec2::new(pill_w, 29.0), Sense::click());
                    if !tooltip.is_empty() {
                        resp = resp.on_hover_text(tooltip);
                    }
                    let act_t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.16);
                    let hov_t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);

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
                    p.rect_filled(rect, CornerRadius::same(14), bg);
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(14),
                        Stroke::new(1.0, border),
                        egui::StrokeKind::Inside,
                    );

                    let mut font = theme::sans(11.8);
                    let galley = p.layout_no_wrap(label.to_string(), font.clone(), TEXT_PRIMARY);
                    if galley.size().x > pill_w - 12.0 {
                        font = theme::sans(10.5);
                    }
                    p.text(rect.center(), Align2::CENTER_CENTER, label, font, text_col);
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

/// Data item for the signature right-column **Animated Stacked Card Deck**.
pub struct DeckItem<'a, T: Copy> {
    pub value: T,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub badge: &'a str,
    pub accent: Color32,
}

/// Renders the signature **Animated Overlapping Stacked Card Deck**:
/// - Smoothly animates card heights, color morphs, and hover lift (`0.20s`)
/// - ZERO text clipping: the expanded chalk-platinum active card sits cleanly ABOVE the card
///   below it with breathing space, while inactive cards subtly layer their sculpted matte edges!
pub fn stacked_deck<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id_salt: &str,
    items: &[DeckItem<'_, T>],
    current: T,
) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let mut picked = None;
    let width = ui.available_width().max(200.0);
    let n = items.len();
    let active_idx = items.iter().position(|it| it.value == current);

    let inactive_h = if n >= 5 { 46.0 } else if n == 4 { 52.0 } else { 58.0 };
    let active_h = if n >= 5 { 74.0 } else if n == 4 { 82.0 } else { 90.0 };
    let overlap_inactive = if n >= 5 { 6.0 } else { 8.0 };

    // Smoothly animate each card's active factor `0.0..=1.0` so switching glides fluidly!
    let base_id = ui.scope_id().with(id_salt);
    let mut act_ts = Vec::with_capacity(n);
    for i in 0..n {
        let is_act = Some(i) == active_idx;
        let t = ui.ctx().animate_bool_with_time(base_id.with(("act", i)), is_act, 0.20);
        act_ts.push(t);
    }

    // Compute exact vertical geometry — active card NEVER overlaps the title of the card below it!
    let mut rects: Vec<Rect> = Vec::with_capacity(n);
    let mut cursor_y = 0.0f32;
    for i in 0..n {
        let t = act_ts[i];
        let h = egui::lerp(inactive_h..=active_h, t);
        rects.push(Rect::from_min_size(Pos2::new(0.0, cursor_y), Vec2::new(width, h)));
        // Inactive cards subtly layer by `overlap_inactive`; active card gets clean `+6px` gap below!
        let step_delta = egui::lerp((h - overlap_inactive)..=(h + 6.0), t);
        cursor_y += step_delta;
    }
    let total_h = rects.last().map(|r| r.max.y).unwrap_or(100.0);

    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let origin = outer.min;

    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let clicked = ui.input(|i| i.pointer.primary_clicked());

    // Draw inactive cards back-to-front top-to-bottom, and active card on top (cleanly above next card!)
    let mut draw_order: Vec<usize> = (0..n).filter(|&i| Some(i) != active_idx).collect();
    if let Some(ai) = active_idx {
        draw_order.push(ai);
    }

    let hovered_idx = pointer_pos.and_then(|pos| {
        draw_order
            .iter()
            .rev()
            .copied()
            .find(|&i| rects[i].translate(origin.to_vec2()).contains(pos))
    });

    let p = ui.painter();
    for (step_pos, &i) in draw_order.iter().enumerate() {
        let item = &items[i];
        let act_t = act_ts[i];
        let hov_t = ui
            .ctx()
            .animate_bool_with_time(base_id.with(("hov", i)), hovered_idx == Some(i), 0.14);

        // Gentle upward hover lift on inactive cards
        let lift = -2.0 * hov_t * (1.0 - act_t);
        let r = rects[i].translate(origin.to_vec2() + Vec2::new(0.0, lift));

        // Soft separation halo shadow behind overlapping upper edge
        if i > 0 || act_t > 0.1 {
            p.rect_filled(
                r.expand2(Vec2::new(0.0, 2.0)),
                CornerRadius::same(19),
                Color32::from_rgba_unmultiplied(8, 10, 14, 150),
            );
        }

        let base_step = match step_pos % 3 {
            0 => DECK_STEP_0,
            1 => DECK_STEP_1,
            _ => DECK_STEP_2,
        };
        let idle_fill = lerp_color(base_step, BG_HOVER, hov_t * 0.7);
        let act_fill = lerp_color(SURFACE_LIGHT, SURFACE_LIGHT_HOVER, hov_t * 0.6);
        let fill = lerp_color(idle_fill, act_fill, act_t);
        let border = lerp_color(
            lerp_color(BORDER_HAIRLINE, BORDER_STRONG, hov_t),
            Color32::from_rgb(0xF5, 0xF7, 0xFC),
            act_t,
        );

        p.rect_filled(r, CornerRadius::same(17), fill);
        p.rect_stroke(
            r,
            CornerRadius::same(17),
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );

        // Signature vertical tactile pill grip on left edge
        let grip_h = egui::lerp(18.0..=28.0, act_t);
        let grip_y = egui::lerp((r.min.y + 19.0)..=r.center().y, act_t);
        let grip = Rect::from_center_size(Pos2::new(r.min.x + 15.0, grip_y), Vec2::new(8.5, grip_h));
        let grip_fill = lerp_color(
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            Color32::from_rgba_unmultiplied(item.accent.r(), item.accent.g(), item.accent.b(), 44),
            act_t,
        );
        let grip_stroke = lerp_color(BORDER_STRONG, item.accent, act_t.max(hov_t * 0.5));
        p.rect_filled(grip, CornerRadius::same(4), grip_fill);
        p.rect_stroke(
            grip,
            CornerRadius::same(4),
            Stroke::new(1.2, grip_stroke),
            egui::StrokeKind::Inside,
        );

        let text_x = r.min.x + 30.0;
        let title_col = lerp_color(TEXT_PRIMARY, TEXT_ON_LIGHT, act_t);
        let sub_col = lerp_color(TEXT_SECONDARY, TEXT_ON_LIGHT_MUTED, act_t);
        let title_size = egui::lerp(12.2..=14.5, act_t);
        let title_y = egui::lerp((r.min.y + 19.0)..=(r.center().y - 10.0), act_t);

        p.text(
            Pos2::new(text_x, title_y),
            Align2::LEFT_CENTER,
            item.title,
            theme::sans(title_size),
            title_col,
        );

        // Smoothly reveal subtitle as card expands (always readable, zero overlap!)
        if !item.subtitle.is_empty() && act_t > 0.35 {
            let alpha = (((act_t - 0.35) / 0.65).clamp(0.0, 1.0) * 255.0) as u8;
            p.text(
                Pos2::new(text_x, r.center().y + 10.0),
                Align2::LEFT_CENTER,
                item.subtitle,
                theme::sans(11.0),
                Color32::from_rgba_unmultiplied(sub_col.r(), sub_col.g(), sub_col.b(), alpha),
            );
        }

        // Right-aligned live badge + semantic dot on active card
        if !item.badge.is_empty() {
            let badge_y = egui::lerp((r.min.y + 19.0)..=(r.min.y + 18.0), act_t);
            if act_t > 0.3 {
                p.circle_filled(Pos2::new(r.max.x - 15.0, badge_y), 4.0 * act_t, item.accent);
                p.text(
                    Pos2::new(r.max.x - 25.0, badge_y),
                    Align2::RIGHT_CENTER,
                    item.badge,
                    theme::mono(10.0),
                    sub_col,
                );
            } else {
                p.text(
                    Pos2::new(r.max.x - 14.0, badge_y),
                    Align2::RIGHT_CENTER,
                    item.badge,
                    theme::mono(10.0),
                    sub_col,
                );
            }
        }
    }

    if hovered_idx.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if clicked {
        if let Some(hi) = hovered_idx {
            if Some(hi) != active_idx {
                picked = Some(items[hi].value);
            }
        }
    }

    picked
}

/// Interactive **Bottom-Right Layered Fan-Card** with smooth hover fan-out animation & ambient glow!
pub fn fanned_swatch_card(
    ui: &mut egui::Ui,
    pill_label: &str,
    caption: &str,
    swatches: [Color32; 3],
    height: f32,
) -> egui::Response {
    let width = ui.available_width().max(200.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.22);
    let p = ui.painter();

    let bg = lerp_color(BG_CARD, BG_CARD_ALT, hov);
    p.rect_filled(rect, CornerRadius::same(20), bg);

    // Subtle ambient color glow blooming behind the fanned cards
    let clipped = p.with_clip_rect(rect.shrink(1.0));
    let glow_c = swatches[1];
    clipped.circle_filled(
        Pos2::new(rect.max.x - 42.0, rect.max.y - 24.0),
        rect.width() * (0.42 + 0.08 * hov),
        Color32::from_rgba_unmultiplied(glow_c.r(), glow_c.g(), glow_c.b(), (24.0 + 26.0 * hov) as u8),
    );

    // Three angled cards fan wider & lift gently on hover!
    let pivot = Pos2::new(rect.max.x + 8.0, rect.max.y + 18.0);
    let card_w = rect.width() * 0.56;
    let card_h = rect.height() * 0.85;
    let angles_deg = [
        -34.0 - 5.5 * hov,
        -20.0 - 2.0 * hov,
        -7.0 + 2.5 * hov,
    ];
    let offsets = [
        Vec2::new(-58.0 - 6.0 * hov, -8.0 - 5.0 * hov),
        Vec2::new(-32.0 - 2.0 * hov, -4.0 - 6.0 * hov),
        Vec2::new(-8.0 + 1.0 * hov, 2.0 - 4.0 * hov),
    ];

    for i in 0..3 {
        let ang = angles_deg[i].to_radians();
        let center = pivot + offsets[i] - Vec2::new(card_w * 0.42, card_h * 0.48);
        let poly = rotated_rounded_quad(center, card_w, card_h, ang, 13.0);
        let shade = match i {
            0 => lerp_color(DECK_STEP_0, swatches[0], 0.52),
            1 => lerp_color(DECK_STEP_2, swatches[1], 0.62),
            _ => lerp_color(SURFACE_LIGHT, swatches[2], 0.45),
        };
        clipped.add(Shape::convex_polygon(
            poly,
            shade,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(12, 14, 19, 120)),
        ));
    }

    p.rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0, lerp_color(BORDER_HAIRLINE, BORDER_STRONG, hov)),
        egui::StrokeKind::Inside,
    );

    // Top-left chalk-white pill header
    let font = theme::sans(11.0);
    let galley = p.layout_no_wrap(pill_label.to_string(), font.clone(), TEXT_ON_LIGHT);
    let pill_r = Rect::from_min_size(
        Pos2::new(rect.min.x + 14.0, rect.min.y + 14.0),
        Vec2::new((galley.size().x + 20.0).min(rect.width() - 62.0), 22.0),
    );
    p.rect_filled(pill_r, CornerRadius::same(11), SURFACE_LIGHT);
    p.text(pill_r.center(), Align2::CENTER_CENTER, pill_label, font, TEXT_ON_LIGHT);

    // Top-right circular action button morphing to chalk-white on hover!
    let orb_c = Pos2::new(rect.max.x - 24.0, rect.min.y + 25.0);
    p.circle_filled(orb_c, 13.0, lerp_color(BG_INSET, SURFACE_LIGHT, hov));
    p.circle_stroke(orb_c, 13.0, Stroke::new(1.0, lerp_color(BORDER_PILL, SURFACE_LIGHT, hov)));
    p.text(
        orb_c,
        Align2::CENTER_CENTER,
        "↗",
        theme::sans(11.5),
        lerp_color(TEXT_PRIMARY, TEXT_ON_LIGHT, hov),
    );

    if !caption.is_empty() {
        p.text(
            Pos2::new(rect.min.x + 16.0, rect.min.y + 47.0),
            Align2::LEFT_CENTER,
            caption,
            theme::mono(10.2),
            TEXT_SECONDARY,
        );
    }

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn rotated_rounded_quad(center: Pos2, w: f32, h: f32, angle_rad: f32, r: f32) -> Vec<Pos2> {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let r = r.min(hw * 0.45).min(hh * 0.45);
    let corners = [
        (hw - r, -hh + r, -std::f32::consts::FRAC_PI_2, 0.0),
        (hw - r, hh - r, 0.0, std::f32::consts::FRAC_PI_2),
        (-hw + r, hh - r, std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (
            -hw + r,
            -hh + r,
            std::f32::consts::PI,
            std::f32::consts::PI + std::f32::consts::FRAC_PI_2,
        ),
    ];
    let (sa, ca) = angle_rad.sin_cos();
    let mut pts = Vec::with_capacity(20);
    for (cx, cy, a0, a1) in corners {
        for s in 0..=3 {
            let a = a0 + (a1 - a0) * (s as f32 / 3.0);
            let lx = cx + r * a.cos();
            let ly = cy + r * a.sin();
            pts.push(Pos2::new(
                center.x + lx * ca - ly * sa,
                center.y + lx * sa + ly * ca,
            ));
        }
    }
    pts
}

/// Smoothly animated radial arc telemetry dial.
pub fn radial_dial(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    sub_text: &str,
    progress_01: Option<f32>,
    accent: Color32,
) {
    let total_w = ui.available_width().max(118.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, 124.0), Sense::hover());
    let target_f = progress_01.unwrap_or(0.0).clamp(0.0, 1.0);
    let anim_f = ui
        .ctx()
        .animate_value_with_time(resp.id.with(label), target_f, 0.28);
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(16), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    let center = Pos2::new(rect.center().x, rect.min.y + 62.0);
    let radius = 38.0;
    let start_ang = 148.0_f32.to_radians();
    let sweep_ang = 244.0_f32.to_radians();

    paint_arc(p, center, radius, start_ang, sweep_ang, 28, Stroke::new(5.5, BG_ELEVATED));
    if progress_01.is_some() && anim_f > 0.008 {
        let act = sweep_ang * anim_f;
        paint_arc(
            p,
            center,
            radius,
            start_ang,
            act,
            28,
            Stroke::new(10.0, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 30)),
        );
        paint_arc(p, center, radius, start_ang, act, 28, Stroke::new(5.5, accent));
        let ea = start_ang + act;
        p.circle_filled(
            Pos2::new(center.x + radius * ea.cos(), center.y + radius * ea.sin()),
            3.4,
            SURFACE_LIGHT_HOVER,
        );
    }

    p.text(
        Pos2::new(rect.center().x, rect.min.y + 14.0),
        Align2::CENTER_CENTER,
        label.to_ascii_uppercase(),
        theme::sans(9.5),
        TEXT_MUTED,
    );
    let val_font = if value_text.len() > 6 {
        theme::mono(14.0)
    } else {
        theme::mono(18.5)
    };
    p.text(
        Pos2::new(center.x, center.y - 2.0),
        Align2::CENTER_CENTER,
        value_text,
        val_font,
        TEXT_PRIMARY,
    );
    if !sub_text.is_empty() {
        p.text(
            Pos2::new(center.x, rect.max.y - 16.0),
            Align2::CENTER_CENTER,
            sub_text,
            theme::mono(10.0),
            TEXT_SECONDARY,
        );
    }
}

fn paint_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_rad: f32,
    sweep_rad: f32,
    segments: usize,
    stroke: Stroke,
) {
    let segs = segments.max(4);
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = start_rad + sweep_rad * (i as f32 / segs as f32);
        pts.push(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
    for pair in pts.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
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

    p.rect_filled(rect, CornerRadius::same(12), BG_INSET);
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, BORDER_HAIRLINE),
        egui::StrokeKind::Inside,
    );

    if samples.len() < 2 {
        p.line_segment(
            [
                Pos2::new(rect.min.x + 8.0, rect.center().y),
                Pos2::new(rect.max.x - 8.0, rect.center().y),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
        );
        return;
    }

    let span = (max_val - min_val).max(1.0);
    let pad = 6.0;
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
    let base_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34);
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
        p.line_segment([pair[0], pair[1]], Stroke::new(1.6, accent));
    }
    if let Some(&last) = pts.last() {
        p.circle_filled(last, 2.8, SURFACE_LIGHT_HOVER);
    }
}

/// Visual segmented battery gauge with cap & start threshold markers.
pub fn battery_cell_bar(
    ui: &mut egui::Ui,
    pct: u8,
    charging: bool,
    ac_connected: bool,
    cap_marker_pct: Option<u8>,
    start_marker_pct: Option<u8>,
) {
    let avail_w = ui.available_width().max(180.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 30.0), Sense::hover());
    let frac = ui
        .ctx()
        .animate_value_with_time(resp.id.with("bat"), (pct.min(100) as f32) / 100.0, 0.25);
    let p = ui.painter();

    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 3.0),
        Pos2::new(rect.max.x - 8.0, rect.max.y - 3.0),
    );
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(bar.max.x + 1.5, bar.center().y - 5.0),
            Pos2::new(rect.max.x, bar.center().y + 5.0),
        ),
        CornerRadius::same(3),
        BORDER_STRONG,
    );

    p.rect_filled(bar, CornerRadius::same(10), BG_INSET);
    p.rect_stroke(
        bar,
        CornerRadius::same(10),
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

    let inner = bar.shrink(3.5);
    let fill_w = (inner.width() * frac).max(if pct > 0 { 6.0 } else { 0.0 });
    if fill_w > 0.0 {
        let fill_rect = Rect::from_min_size(inner.min, Vec2::new(fill_w, inner.height()));
        p.rect_filled(fill_rect, CornerRadius::same(7), fill_col);
    }

    for seg in 1..10 {
        let x = inner.min.x + inner.width() * (seg as f32 / 10.0);
        p.line_segment(
            [Pos2::new(x, inner.min.y), Pos2::new(x, inner.max.y)],
            Stroke::new(1.2, Color32::from_rgba_unmultiplied(13, 15, 19, 150)),
        );
    }

    if let Some(st) = start_marker_pct {
        let sx = inner.min.x + inner.width() * (st.min(100) as f32 / 100.0);
        p.line_segment(
            [Pos2::new(sx, bar.min.y - 1.0), Pos2::new(sx, bar.max.y + 1.0)],
            Stroke::new(1.6, ACCENT_QUIET),
        );
    }
    if let Some(cap) = cap_marker_pct {
        let cx = inner.min.x + inner.width() * (cap.min(100) as f32 / 100.0);
        p.line_segment(
            [Pos2::new(cx, bar.min.y - 1.0), Pos2::new(cx, bar.max.y + 1.0)],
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
                            .font(theme::sans(12.5))
                            .color(TEXT_PRIMARY),
                    )
                    .truncate(),
                );
                if !desc.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(desc)
                                .font(theme::sans(10.8))
                                .color(TEXT_SECONDARY),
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
