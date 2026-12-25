//! Kestrel "Sculpted Matte Bento" design system:
//! Deep obsidian-graphite tonal hierarchy with whisper-thin matte borders (zero harsh white lines),
//! chalk-platinum active surfaces with obsidian ink contrast, full-width architectural bento alignment,
//! and surgical semantic hardware accents.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Stroke,
    TextStyle, Visuals,
};

// Sculpted Matte Bento Tonal Surface Hierarchy (distinct matte elevation steps)
pub const BG_SHELL: Color32 = Color32::from_rgb(0x0D, 0x0F, 0x13); // Deep matte obsidian floor
pub const BG_INSET: Color32 = Color32::from_rgb(0x12, 0x15, 0x1C); // Recessed graph / keyboard bed
pub const BG_RAIL: Color32 = Color32::from_rgb(0x17, 0x1A, 0x22); // Floating icon pill dock
pub const BG_CARD: Color32 = Color32::from_rgb(0x19, 0x1D, 0x26); // Primary bento card
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(0x1F, 0x24, 0x2F); // Elevated focal hero card
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x26, 0x2C, 0x38); // Elevated control / pill
pub const BG_HOVER: Color32 = Color32::from_rgb(0x2F, 0x36, 0x45);

// Signature High-Contrast Chalk-Platinum Active Surface
pub const SURFACE_LIGHT: Color32 = Color32::from_rgb(0xE2, 0xE5, 0xEC);
pub const SURFACE_LIGHT_HOVER: Color32 = Color32::from_rgb(0xEE, 0xF0, 0xF6);
pub const TEXT_ON_LIGHT: Color32 = Color32::from_rgb(0x10, 0x12, 0x18);
pub const TEXT_ON_LIGHT_MUTED: Color32 = Color32::from_rgb(0x4E, 0x55, 0x66);

// Stacked Deck Stepped Matte Graphite Greys
pub const DECK_STEP_0: Color32 = Color32::from_rgb(0x23, 0x28, 0x33);
pub const DECK_STEP_1: Color32 = Color32::from_rgb(0x2C, 0x32, 0x40);
pub const DECK_STEP_2: Color32 = Color32::from_rgb(0x36, 0x3D, 0x4E);

// Whisper-Thin Matte Graphite Borders (strictly opaque matte tones — zero premultiplied white glare!)
pub const BORDER_SHELL: Color32 = Color32::from_rgb(0x28, 0x2D, 0x3A);
pub const BORDER_HAIRLINE: Color32 = Color32::from_rgb(0x23, 0x28, 0x34);
pub const BORDER_PILL: Color32 = Color32::from_rgb(0x2E, 0x34, 0x44);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x47, 0x50, 0x66);

// Typography Tokens
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xF8);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9C, 0xA4, 0xB5);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x64, 0x6C, 0x7E);

// Surgical Semantic Hardware Accents
pub const ACCENT_QUIET: Color32 = Color32::from_rgb(0x52, 0x94, 0xFF);
pub const ACCENT_BALANCED: Color32 = Color32::from_rgb(0xDC, 0xDF, 0xE6);
pub const ACCENT_PERF: Color32 = Color32::from_rgb(0xF2, 0x57, 0x57);
pub const ACCENT_CUSTOM: Color32 = Color32::from_rgb(0xF5, 0xA8, 0x28);
pub const ACCENT_OK: Color32 = Color32::from_rgb(0x34, 0xD3, 0x74);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0x38, 0xD9, 0xF0);

pub fn install_theme(ctx: &egui::Context) {
    load_windows_fonts(ctx);

    let mut style = (*ctx.global_style()).clone();
    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.panel_fill = BG_SHELL;
    visuals.window_fill = BG_CARD;
    visuals.extreme_bg_color = BG_INSET;
    visuals.faint_bg_color = BG_CARD;
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.menu_corner_radius = CornerRadius::same(12);
    visuals.window_stroke = Stroke::new(1.0, BORDER_HAIRLINE);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xE2, 0xE5, 0xEC, 42);
    visuals.selection.stroke = Stroke::new(1.0, SURFACE_LIGHT);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_HAIRLINE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_PILL);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = SURFACE_LIGHT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, SURFACE_LIGHT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_ON_LIGHT);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    visuals.widgets.open.bg_fill = BG_HOVER;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.open.corner_radius = CornerRadius::same(10);

    style.visuals = visuals;
    style.animation_time = 0.16;
    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(12.0, 5.5);
    style.spacing.window_margin = egui::Margin::same(12);
    style.spacing.scroll.bar_width = 4.0;

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(17.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(12.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(12.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.0, FontFamily::Monospace),
    );

    ctx.set_global_style(style);
}

fn load_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    for path in [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("kestrel_ui".to_string(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "kestrel_ui".to_string());
            break;
        }
    }

    for path in [
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\CascadiaMono.ttf",
        r"C:\Windows\Fonts\CascadiaCode.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("kestrel_mono".to_string(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "kestrel_mono".to_string());
            break;
        }
    }

    // Ensure monospace has a fallback to proportional if no mono font was found.
    if fonts
        .families
        .get(&FontFamily::Monospace)
        .is_none_or(|f| f.is_empty())
    {
        if let Some(prop) = fonts.families.get(&FontFamily::Proportional).cloned() {
            fonts.families.insert(FontFamily::Monospace, prop);
        }
    }

    ctx.set_fonts(fonts);
}

/// Quantizes font requests to 6 crisp typographic steps so egui's GPU glyph atlas stays tiny (~65% less font RAM).
fn quantize_font_size(size: f32) -> f32 {
    if size <= 10.2 {
        9.5
    } else if size <= 11.4 {
        11.0
    } else if size <= 12.7 {
        12.0
    } else if size <= 15.0 {
        13.5
    } else if size <= 19.5 {
        16.5
    } else {
        24.0
    }
}

pub fn mono(size: f32) -> FontId {
    FontId::new(quantize_font_size(size), FontFamily::Monospace)
}

pub fn sans(size: f32) -> FontId {
    FontId::new(quantize_font_size(size), FontFamily::Proportional)
}

/// Sculpted Bento Card frame (`radius 20px`) with subtle matte border.
pub fn bento_frame(fill: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, BORDER_HAIRLINE))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::same(16))
}

/// Full-width Sculpted Bento Card (`100%` column width so all bento tiles align flush!).
pub fn card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = bento_frame(BG_CARD).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    paint_top_rim(ui.painter(), resp.response.rect, accent);
    resp
}

/// Full-width Elevated Focal Hero Bento Card (`BG_CARD_ALT`) with soft ambient top highlight.
pub fn hero_card<R>(
    ui: &mut egui::Ui,
    accent: Option<Color32>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = bento_frame(BG_CARD_ALT).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });
    paint_top_rim(ui.painter(), resp.response.rect, accent);
    resp
}

pub fn paint_top_rim(painter: &egui::Painter, rect: Rect, accent: Option<Color32>) {
    let inset = 28.0;
    if rect.width() <= inset * 2.0 {
        return;
    }
    let col = accent
        .map(|c| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 110))
        .unwrap_or(Color32::from_rgba_unmultiplied(255, 255, 255, 18));
    painter.line_segment(
        [
            Pos2::new(rect.min.x + inset, rect.min.y + 0.8),
            Pos2::new(rect.max.x - inset, rect.min.y + 0.8),
        ],
        Stroke::new(1.0, col),
    );
}

/// Minimal pill-dot section label inside cards.
pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (dot_r, _) = ui.allocate_exact_size(egui::vec2(6.0, 12.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(dot_r.center(), 2.3, SURFACE_LIGHT);
        ui.label(
            egui::RichText::new(text.to_ascii_uppercase())
                .font(sans(10.0))
                .color(TEXT_SECONDARY)
                .strong(),
        );
    });
}

/// Sculpted chalk-pill header inside bento cards + right-aligned badges/actions.
pub fn bento_header(
    ui: &mut egui::Ui,
    pill_title: &str,
    sub_text: &str,
    right: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(SURFACE_LIGHT)
            .corner_radius(CornerRadius::same(11))
            .inner_margin(egui::Margin::symmetric(11, 4))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(pill_title)
                        .font(sans(11.5))
                        .color(TEXT_ON_LIGHT)
                        .strong(),
                );
            });
        if !sub_text.is_empty() {
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(sub_text)
                        .font(sans(11.5))
                        .color(TEXT_SECONDARY),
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
