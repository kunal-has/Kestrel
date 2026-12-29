//! Embedded high-contrast circular metallic Kestrel emblem icons for window,
//! taskbar, system tray, and in-app navigation emblem (zero runtime decoding).

const ICON_32_RGBA: &[u8] = include_bytes!("../assets/icon_32.rgba");
const ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");
const ICON_128_RGBA: &[u8] = include_bytes!("../assets/icon_128.rgba");

pub fn render_kestrel_rgba(size: u32) -> Vec<u8> {
    match size {
        32 => ICON_32_RGBA.to_vec(),
        128 => ICON_128_RGBA.to_vec(),
        _ => ICON_64_RGBA.to_vec(),
    }
}

pub fn load_emblem_color_image() -> eframe::egui::ColorImage {
    eframe::egui::ColorImage::from_rgba_unmultiplied([128, 128], ICON_128_RGBA)
}
