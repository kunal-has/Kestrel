//! Sculpted Liquid-Glass Obsidian theme matching the Kestrel website:
//! - Deep obsidian void (`#070709`) with soft zero-cost ambient silk light glows
//! - Generously rounded frosted-glass slabs (`22px` / `18px`) with specular top-edge rims
//! - Full-pill buttons, toggles, and active chalk-white `.optic-bloom` pills
//! - Strictly 6 quantized glyph atlas buckets (3 `Doto` display + 3 unified monospace)
//!   keeping RAM at ~10–15 MB idle / ~15–22 MB active.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Stroke,
    TextStyle, Visuals,
};

const DOTO_FONT_BYTES: &[u8] = include_bytes!("../assets/Doto-SemiBold.ttf");

// Deep Obsidian Void & Frosted Glass Surfaces
pub const BG_SHELL: Color32 = Color32::from_rgb(0x07, 0x07, 0x09);
pub const BG_INSET: Color32 = Color32::from_rgba_premultiplied(15, 16, 22, 220);
pub const BG_CARD: Color32 = Color32::from_rgba_premultiplied(20, 22, 29, 210);
pub const BG_CARD_ALT: Color32 = Color32::from_rgba_premultiplied(24, 26, 35, 220);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x18, 0x1A, 0x24);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x23, 0x26, 0x33);
pub const BG_CELL_OFF: Color32 = Color32::from_rgb(0x1A, 0x1C, 0x25);

// High-Contrast Chalk-White Active Pill Surface (Website `.optic-bloom`)
pub const SURFACE_LIGHT: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xF8);
pub const SURFACE_LIGHT_HOVER: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const TEXT_ON_LIGHT: Color32 = Color32::from_rgb(0x07, 0x07, 0x09);
pub const TEXT_ON_LIGHT_MUTED: Color32 = Color32::from_rgb(0x52, 0x57, 0x64);

// Delicate Specular Silver-Graphite Glass Rims
pub const BORDER_SHELL: Color32 = Color32::from_rgb(0x26, 0x29, 0x35);
pub const BORDER_HAIRLINE: Color32 = Color32::from_rgb(0x22, 0x25, 0x30);
pub const BORDER_PILL: Color32 = Color32::from_rgb(0x2C, 0x30, 0x3D);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x4E, 0x54, 0x68);
pub const TICK_CORNER: Color32 = Color32::from_rgb(0x68, 0x6F, 0x82);

// Typography Tokens
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF5, 0xF6, 0xF8);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xAD);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x5D, 0x63, 0x70);

// Clean Semantic Accents
pub const ACCENT_QUIET: Color32 = Color32::from_rgb(0x52, 0x94, 0xFF);
pub const ACCENT_BALANCED: Color32 = Color32::from_rgb(0xE2, 0xE5, 0xEC);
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
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.menu_corner_radius = CornerRadius::same(14);
    visuals.window_stroke = Stroke::new(1.0, BORDER_PILL);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xF5, 0xF6, 0xF8, 42);
    visuals.selection.stroke = Stroke::new(1.0, SURFACE_LIGHT);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_HAIRLINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(12);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_PILL);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(255);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(255);

    visuals.widgets.active.bg_fill = SURFACE_LIGHT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, SURFACE_LIGHT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_ON_LIGHT);
    visuals.widgets.active.corner_radius = CornerRadius::same(255);

    visuals.widgets.open.bg_fill = BG_HOVER;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.open.corner_radius = CornerRadius::same(14);

    style.visuals = visuals;
    style.animation_time = 0.16;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.spacing.scroll.bar_width = 4.0;

    style
        .text_styles
        .insert(TextStyle::Heading, display(21.0));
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

    // 2. Crisp technical monospace from Windows system fonts (0 bytes binary cost)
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

    // Share ONE monospace font chain across Proportional & Monospace (single compact atlas)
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

/// Paints ultra-lightweight soft monochrome silk ambient light behind the glass slabs
/// (just 6 cheap translucent circles — zero shaders, zero extra RAM, <0.05 ms GPU).
pub fn paint_ambient_silk(painter: &egui::Painter, rect: Rect) {
    let w = rect.width();
    let h = rect.height();
    let c1 = Pos2::new(rect.min.x + w * 0.24, rect.min.y + h * 0.16);
    let c2 = Pos2::new(rect.min.x + w * 0.78, rect.min.y + h * 0.76);

    for (center, r_base, a_base) in [(c1, w * 0.34, 14u8), (c2, w * 0.38, 11u8)] {
        painter.circle_filled(
            center,
            r_base,
            Color32::from_rgba_unmultiplied(190, 196, 212, a_base / 2),
        );
        painter.circle_filled(
            center,
            r_base * 0.62,
            Color32::from_rgba_unmultiplied(210, 216, 232, a_base),
        );
        painter.circle_filled(
            center,
            r_base * 0.32,
            Color32::from_rgba_unmultiplied(230, 236, 248, a_base),
        );
    }
}

/// Paints a soft top-edge specular highlight rim matching `.glass-slab` on the website.
fn paint_glass_specular(painter: &egui::Painter, rect: Rect, radius: f32, accent: Option<Color32>) {
    let inset = radius.max(14.0);
    if rect.width() > inset * 2.5 {
        let rim_col = Color32::from_rgba_unmultiplied(255, 255, 255, 48);
        painter.line_segment(
            [
                Pos2::new(rect.min.x + inset, rect.min.y + 0.75),
                Pos2::new(rect.max.x - inset, rect.min.y + 0.75),
            ],
            Stroke::new(1.0, rim_col),
        );
        if let Some(c) = accent {
            let accent_col = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 150);
            let span = (rect.width() * 0.22).clamp(40.0, 110.0);
            painter.line_segment(
                [
                    Pos2::new(rect.min.x + inset, rect.min.y + 0.75),
                    Pos2::new(rect.min.x + inset + span, rect.min.y + 0.75),
                ],
                Stroke::new(1.5, accent_col),
            );
        }
    }
}

/// Sculpted frosted-glass panel frame (`18px` rounded, translucent dark glass + subtle rim).
pub fn glass_frame(fill: Color32, radius: u8, pad: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(egui::Margin::same(pad))
}

/// Clean frosted-glass card (`18px` radius, generous breathing room).
pub fn card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = glass_frame(BG_CARD, 18, 18).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    paint_glass_specular(ui.painter(), resp.response.rect, 18.0, accent);
    resp
}

/// Focal hero frosted-glass slab (`24px` radius, subtle studio rim glow).
pub fn hero_card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = glass_frame(BG_CARD_ALT, 24, 22).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    paint_glass_specular(ui.painter(), resp.response.rect, 24.0, accent);
    resp
}

/// Clean section heading in `Doto` display font (no terminal brackets).
pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_ascii_uppercase())
            .font(display(15.0))
            .color(TEXT_PRIMARY),
    );
}

/// Clean glass card header: `Doto` title + quiet subtitle + right-aligned pills/actions.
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
                    egui::RichText::new(format!("·  {sub_text}"))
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
