//! Architectural monochrome obsidian palette, 6-bucket quantized Doto + Monospace typography,
//! and sharp corner-tick grid container primitives.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Stroke,
    TextStyle, Visuals,
};

const DOTO_FONT_BYTES: &[u8] = include_bytes!("../assets/Doto-SemiBold.ttf");

// Pure Obsidian Architectural Surface Elevation
pub const BG_SHELL: Color32 = Color32::from_rgb(0x08, 0x08, 0x0A);
pub const BG_RAIL: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0D);
pub const BG_INSET: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x10);
pub const BG_CARD: Color32 = Color32::from_rgb(0x0E, 0x0F, 0x13);
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x18, 0x1A, 0x22);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x21, 0x24, 0x2F);
pub const BG_CELL_OFF: Color32 = Color32::from_rgb(0x17, 0x19, 0x21);

// High-Contrast Inverted Chalk Surface (Active Controls & Keycaps)
pub const SURFACE_LIGHT: Color32 = Color32::from_rgb(0xEE, 0xF0, 0xF5);
pub const SURFACE_LIGHT_HOVER: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const TEXT_ON_LIGHT: Color32 = Color32::from_rgb(0x08, 0x08, 0x0A);
pub const TEXT_ON_LIGHT_MUTED: Color32 = Color32::from_rgb(0x52, 0x57, 0x64);

// Razor-Sharp Opaque Matte Graphite Hairlines (zero premultiplied glare on DX12)
pub const BORDER_SHELL: Color32 = Color32::from_rgb(0x24, 0x27, 0x32);
pub const BORDER_HAIRLINE: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x26);
pub const BORDER_PILL: Color32 = Color32::from_rgb(0x28, 0x2B, 0x36);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x46, 0x4C, 0x5E);
pub const TICK_CORNER: Color32 = Color32::from_rgb(0x68, 0x6F, 0x82);

// Typography Tokens
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xF8);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x8D, 0x93, 0xA3);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x56, 0x5C, 0x6B);

// Surgical Semantic Hardware Accents
pub const ACCENT_QUIET: Color32 = Color32::from_rgb(0x52, 0x94, 0xFF);
pub const ACCENT_BALANCED: Color32 = Color32::from_rgb(0xDC, 0xDF, 0xE6);
pub const ACCENT_PERF: Color32 = Color32::from_rgb(0xF2, 0x57, 0x57);
pub const ACCENT_CUSTOM: Color32 = Color32::from_rgb(0xF5, 0xA8, 0x28);
pub const ACCENT_OK: Color32 = Color32::from_rgb(0x34, 0xD3, 0x74);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0x38, 0xD9, 0xF0);

pub fn display_family() -> FontFamily {
    FontFamily::Name(Arc::from("doto"))
}

pub fn install_theme(ctx: &egui::Context) {
    load_kestrel_fonts(ctx);

    let mut style = (*ctx.global_style()).clone();
    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.panel_fill = BG_SHELL;
    visuals.window_fill = BG_CARD;
    visuals.extreme_bg_color = BG_INSET;
    visuals.faint_bg_color = BG_CARD;
    visuals.window_corner_radius = CornerRadius::same(4);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.window_stroke = Stroke::new(1.0, BORDER_HAIRLINE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xEE, 0xF0, 0xF5, 42);
    visuals.selection.stroke = Stroke::new(1.0, SURFACE_LIGHT);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_HAIRLINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(3);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_PILL);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(3);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(3);

    visuals.widgets.active.bg_fill = SURFACE_LIGHT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, SURFACE_LIGHT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_ON_LIGHT);
    visuals.widgets.active.corner_radius = CornerRadius::same(3);

    visuals.widgets.open.bg_fill = BG_HOVER;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.open.corner_radius = CornerRadius::same(3);

    style.visuals = visuals;
    style.animation_time = 0.14;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 4.5);
    style.spacing.window_margin = egui::Margin::same(10);
    style.spacing.scroll.bar_width = 3.5;

    style
        .text_styles
        .insert(TextStyle::Heading, display(20.0));
    style.text_styles.insert(TextStyle::Body, mono(11.5));
    style.text_styles.insert(TextStyle::Button, mono(11.5));
    style.text_styles.insert(TextStyle::Small, mono(10.0));
    style.text_styles.insert(TextStyle::Monospace, mono(11.5));

    ctx.set_global_style(style);
}

fn load_kestrel_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // 1. Embedded compact 38 KB dot-matrix Doto display font (SIL OFL)
    fonts.font_data.insert(
        "kestrel_doto".to_string(),
        FontData::from_static(DOTO_FONT_BYTES).into(),
    );

    // 2. Primary crisp technical monospace from Windows system fonts (0 bytes binary cost)
    let mut has_mono = false;
    for path in [
        r"C:\Windows\Fonts\CascadiaMono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\CascadiaCode.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("kestrel_mono".to_string(), FontData::from_owned(bytes).into());
            has_mono = true;
            break;
        }
    }

    // Minimal Unicode symbol fallback (arrows/symbols if absent in Consolas)
    let mut has_fallback = false;
    for path in [
        r"C:\Windows\Fonts\seguisym.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "kestrel_sym".to_string(),
                FontData::from_owned(bytes).into(),
            );
            has_fallback = true;
            break;
        }
    }

    let mut ui_chain: Vec<String> = Vec::with_capacity(3);
    if has_mono {
        ui_chain.push("kestrel_mono".to_string());
    }
    if has_fallback {
        ui_chain.push("kestrel_sym".to_string());
    }
    if ui_chain.is_empty() {
        ui_chain.push("kestrel_doto".to_string());
    }

    // Share ONE monospace font chain across both Proportional & Monospace so egui only builds
    // one shared UI glyph atlas instead of two separate font atlases (lower RAM!).
    fonts
        .families
        .insert(FontFamily::Monospace, ui_chain.clone());
    fonts
        .families
        .insert(FontFamily::Proportional, ui_chain.clone());

    let mut doto_chain = vec!["kestrel_doto".to_string()];
    doto_chain.extend(ui_chain);
    fonts.families.insert(display_family(), doto_chain);

    ctx.set_fonts(fonts);
}

/// Quantizes UI monospace sizes to 3 crisp steps (`10.0`, `11.5`, `13.0`).
pub(crate) fn quantize_mono_size(size: f32) -> f32 {
    if size <= 10.6 {
        10.0
    } else if size <= 12.2 {
        11.5
    } else {
        13.0
    }
}

/// Quantizes dot-matrix Doto display sizes to 3 crisp steps (`15.0`, `21.0`, `28.0`).
pub(crate) fn quantize_display_size(size: f32) -> f32 {
    if size <= 17.5 {
        15.0
    } else if size <= 24.0 {
        21.0
    } else {
        28.0
    }
}

/// Dot-matrix `Doto` display font for page titles, hero metrics, and section headings.
pub fn display(size: f32) -> FontId {
    FontId::new(quantize_display_size(size), display_family())
}

/// Crisp technical monospace font (`CascadiaMono` / `Consolas`) for UI & telemetry.
pub fn mono(size: f32) -> FontId {
    FontId::new(quantize_mono_size(size), FontFamily::Monospace)
}

/// Unified technical UI font sharing the exact same 3-step monospace atlas (zero extra RAM).
pub fn sans(size: f32) -> FontId {
    mono(size)
}

/// Sharp architectural panel frame (`radius 2px`, `1px` opaque hairline).
pub fn panel_frame(fill: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, BORDER_HAIRLINE))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::same(14))
}

/// Paints crisp illuminated L-shaped corner ticks (`┌ ┐ └ ┘`) inspired by architectural HUD grids.
pub fn paint_corner_ticks(painter: &egui::Painter, rect: Rect, len: f32, color: Color32) {
    let st = Stroke::new(1.0, color);
    let r = rect.shrink(0.5);
    // Top-left
    painter.line_segment([r.left_top(), Pos2::new(r.min.x + len, r.min.y)], st);
    painter.line_segment([r.left_top(), Pos2::new(r.min.x, r.min.y + len)], st);
    // Top-right
    painter.line_segment([r.right_top(), Pos2::new(r.max.x - len, r.min.y)], st);
    painter.line_segment([r.right_top(), Pos2::new(r.max.x, r.min.y + len)], st);
    // Bottom-left
    painter.line_segment([r.left_bottom(), Pos2::new(r.min.x + len, r.max.y)], st);
    painter.line_segment([r.left_bottom(), Pos2::new(r.min.x, r.max.y - len)], st);
    // Bottom-right
    painter.line_segment([r.right_bottom(), Pos2::new(r.max.x - len, r.max.y)], st);
    painter.line_segment([r.right_bottom(), Pos2::new(r.max.x, r.max.y - len)], st);
}

/// Full-width architectural grid card with subtle corner ticks.
pub fn card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = panel_frame(BG_CARD).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    let tick_col = accent.unwrap_or(BORDER_STRONG);
    paint_corner_ticks(ui.painter(), resp.response.rect, 6.0, tick_col);
    resp
}

/// Full-width focal hero panel with illuminated corner ticks and optional top accent hairline.
pub fn hero_card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = panel_frame(BG_CARD_ALT).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    paint_corner_ticks(ui.painter(), resp.response.rect, 8.0, accent.unwrap_or(TICK_CORNER));
    if let Some(c) = accent {
        let r = resp.response.rect;
        ui.painter().line_segment(
            [Pos2::new(r.min.x + 12.0, r.min.y + 0.5), Pos2::new(r.min.x + 76.0, r.min.y + 0.5)],
            Stroke::new(1.5, c),
        );
    }
    resp
}

/// Editorial `[ / ]` section index label.
pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(
            egui::RichText::new("[/]")
                .font(mono(10.0))
                .color(TEXT_MUTED),
        );
        ui.label(
            egui::RichText::new(text.to_ascii_uppercase())
                .font(display(15.0))
                .color(TEXT_PRIMARY),
        );
    });
}

/// Architectural panel header: crisp Doto title + muted technical subtitle + right-aligned badges/actions.
pub fn bento_header(
    ui: &mut egui::Ui,
    title: &str,
    sub_text: &str,
    right: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title.to_ascii_uppercase())
                .font(display(15.0))
                .color(TEXT_PRIMARY),
        );
        if !sub_text.is_empty() {
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("/ {sub_text}"))
                        .font(mono(10.0))
                        .color(TEXT_MUTED),
                )
                .truncate(),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
    });
}

pub fn thermal_accent(mode: hw_core::ThermalMode) -> Color32 {
    match mode {
        hw_core::ThermalMode::Quiet => ACCENT_QUIET,
        hw_core::ThermalMode::Balanced => ACCENT_BALANCED,
        hw_core::ThermalMode::Performance => ACCENT_PERF,
        hw_core::ThermalMode::Custom => ACCENT_CUSTOM,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn glyph_atlas_stays_within_six_buckets() {
        let mut buckets: BTreeSet<(&'static str, u32)> = BTreeSet::new();
        for sz in [8.0, 9.5, 10.0, 10.5, 11.0, 11.5, 12.0, 12.5, 13.0, 14.0, 18.0, 26.0] {
            buckets.insert(("mono", (mono(sz).size * 10.0) as u32));
            buckets.insert(("sans", (sans(sz).size * 10.0) as u32));
            buckets.insert(("doto", (display(sz).size * 10.0) as u32));
        }
        // `sans` shares the exact same FontFamily::Monospace atlas as `mono`, so distinct
        // `(FontFamily, size)` entries are strictly 3 mono + 3 doto = 6.
        let mut unique_real: BTreeSet<(u8, u32)> = BTreeSet::new();
        for sz in [8.0, 9.5, 10.0, 10.5, 11.0, 11.5, 12.0, 12.5, 13.0, 14.0, 18.0, 26.0] {
            let m = mono(sz);
            let s = sans(sz);
            let d = display(sz);
            assert_eq!(m.family, s.family);
            unique_real.insert((0, (m.size * 10.0) as u32));
            unique_real.insert((0, (s.size * 10.0) as u32));
            unique_real.insert((1, (d.size * 10.0) as u32));
        }
        assert!(
            unique_real.len() <= 6,
            "expected <= 6 glyph atlas buckets, got {}",
            unique_real.len()
        );
    }

    #[test]
    fn embedded_doto_font_is_compact_and_valid_ttf() {
        assert!(DOTO_FONT_BYTES.len() < 100_000, "Doto subset should stay under 100 KB");
        assert_eq!(&DOTO_FONT_BYTES[..4], &[0x00, 0x01, 0x00, 0x00]);
    }
}
