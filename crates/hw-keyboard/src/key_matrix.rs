//! Universal keyboard key matrix, key-group lookup (`WASD`, `Arrows`, `F-Row`, `Numpad`,
//! `Modifiers`), and 2D canvas-to-key sampling for both Per-Key Spectrum HID (`0x048D` 960B)
//! and the interactive wireframe preview.

use std::collections::HashMap;
use std::sync::OnceLock;

use hw_core::{KeyGroup, LedCalibration, RgbColor};

use crate::canvas::{LightingCanvas, LinearRgb, CANVAS_H, CANVAS_W};

/// Exact 6-row wireframe layout (`15 + 14 + 14 + 13 + 12 + 9 = 77` keys).
pub const WIREFRAME_ROWS: [usize; 6] = [15, 14, 14, 13, 12, 9];
pub const WIREFRAME_KEY_COUNT: usize = 77;
pub const SPECTRUM_KEY_SLOTS: usize = 101;

#[derive(Debug, Clone, Copy)]
pub struct KeySlot {
    pub idx: u8,
    pub row: u8,
    pub col: u8,
    pub nx: f32,
    pub ny: f32,
    pub zone: usize,
    pub label: &'static str,
    pub group: Option<KeyGroup>,
}

const ROW_0_LABELS: [&str; 15] = [
    "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Del",
    "Num",
];
const ROW_1_LABELS: [&str; 14] = [
    "`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "Bksp", "N7",
];
const ROW_2_LABELS: [&str; 14] = [
    "Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "N4",
];
const ROW_3_LABELS: [&str; 13] = [
    "Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "Ent", "N1",
];
const ROW_4_LABELS: [&str; 12] = [
    "Shf", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "↑", "N0",
];
const ROW_5_LABELS: [&str; 9] = [
    "Ctrl", "Fn", "Alt", "Space", "Alt", "Ctrl", "←", "↓", "→",
];

fn classify_group(row: usize, col: usize) -> Option<KeyGroup> {
    match (row, col) {
        // F1..F12
        (0, 1..=12) => Some(KeyGroup::FRow),
        // W, A, S, D
        (2, 2) | (3, 1..=3) => Some(KeyGroup::Wasd),
        // Up, Left, Down, Right
        (4, 10) | (5, 6..=8) => Some(KeyGroup::Arrows),
        // Rightmost numpad column block
        (0, 14) | (1, 13) | (2, 13) | (3, 12) | (4, 11) => Some(KeyGroup::Numpad),
        // Modifiers & Space
        (0, 0) | (2, 0) | (3, 0) | (4, 0) | (5, 0..=5) => Some(KeyGroup::Modifiers),
        _ => None,
    }
}

pub fn wireframe_keys() -> &'static [KeySlot] {
    static KEYS: OnceLock<Vec<KeySlot>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let row_labels: [&[&str]; 6] = [
            &ROW_0_LABELS,
            &ROW_1_LABELS,
            &ROW_2_LABELS,
            &ROW_3_LABELS,
            &ROW_4_LABELS,
            &ROW_5_LABELS,
        ];
        let mut out = Vec::with_capacity(WIREFRAME_KEY_COUNT);
        let mut idx = 0u8;
        for (r, &count) in WIREFRAME_ROWS.iter().enumerate() {
            let ny = (r as f32 + 0.5) / WIREFRAME_ROWS.len() as f32;
            for c in 0..count {
                let nx = (c as f32 + 0.5) / count as f32;
                let zone = (nx * 4.0).floor().min(3.0) as usize;
                let label = row_labels[r].get(c).copied().unwrap_or("");
                out.push(KeySlot {
                    idx,
                    row: r as u8,
                    col: c as u8,
                    nx,
                    ny,
                    zone,
                    label,
                    group: classify_group(r, c),
                });
                idx = idx.saturating_add(1);
            }
        }
        out
    })
}

pub fn key_indices_for_group(group: KeyGroup) -> Vec<u8> {
    wireframe_keys()
        .iter()
        .filter(|k| k.group == Some(group))
        .map(|k| k.idx)
        .collect()
}

/// Paints custom per-key overrides onto the `24 × 6` linear RGB canvas so Static per-key
/// designs blend smoothly into overlays, cross-fades, and downsampled previews.
pub fn paint_per_key_overrides(canvas: &mut LightingCanvas, per_key: &HashMap<u8, RgbColor>) {
    if per_key.is_empty() {
        return;
    }
    let keys = wireframe_keys();
    for (&idx, &col) in per_key {
        let Some(slot) = keys.get(idx as usize) else {
            continue;
        };
        let cx = ((slot.nx * (CANVAS_W - 1) as f32).round() as usize).min(CANVAS_W - 1);
        let cy = (slot.row as usize).min(CANVAS_H - 1);
        canvas.set(cx, cy, LinearRgb::from_srgb(col));
    }
}

/// Samples the `24 × 6` canvas onto the 77 wireframe keys.
/// When `per_key_override` is `Some` (e.g. Static mode), explicit per-key colors take exact precedence
/// so crisp single-key accents don't bleed into neighboring keys.
pub fn sample_wireframe_key_colors(
    canvas: &LightingCanvas,
    brightness: f32,
    per_key_override: Option<&HashMap<u8, RgbColor>>,
) -> Vec<RgbColor> {
    let keys = wireframe_keys();
    let mut out = Vec::with_capacity(keys.len());
    for k in keys {
        let lin = if let Some(c) = per_key_override.and_then(|m| m.get(&k.idx)) {
            LinearRgb::from_srgb(*c)
        } else {
            canvas.sample(k.nx, k.ny)
        };
        out.push(lin.to_srgb_preview(brightness));
    }
    out
}

/// Samples the `24 × 6` canvas (calibrated with gamma & LED balance) into 101 Spectrum HID LED slots
/// for 960-byte `0x07 0xA1` Per-Key Spectrum streaming.
pub fn sample_spectrum_led_colors(
    canvas: &LightingCanvas,
    brightness: f32,
    gamma: f32,
    cal: LedCalibration,
    per_key_override: Option<&HashMap<u8, RgbColor>>,
) -> Vec<RgbColor> {
    let keys = wireframe_keys();
    let mut out = Vec::with_capacity(SPECTRUM_KEY_SLOTS);
    for i in 0..SPECTRUM_KEY_SLOTS {
        let lin = if let Some(k) = keys.get(i) {
            if let Some(c) = per_key_override.and_then(|m| m.get(&k.idx)) {
                LinearRgb::from_srgb(*c)
            } else {
                canvas.sample(k.nx, k.ny)
            }
        } else {
            // Remaining perimeter/numpad LEDs map smoothly along the bottom/right perimeter.
            let extra_t = ((i - keys.len()) as f32)
                / (SPECTRUM_KEY_SLOTS.saturating_sub(keys.len()).max(1) as f32);
            canvas.sample(extra_t.clamp(0.0, 1.0), 0.85)
        };
        out.push(lin.to_led_rgb(brightness, gamma, cal));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wireframe_matrix_has_exact_77_keys_and_all_groups_populated() {
        let keys = wireframe_keys();
        assert_eq!(keys.len(), WIREFRAME_KEY_COUNT);
        assert_eq!(key_indices_for_group(KeyGroup::Wasd).len(), 4);
        assert_eq!(key_indices_for_group(KeyGroup::Arrows).len(), 4);
        assert_eq!(key_indices_for_group(KeyGroup::FRow).len(), 12);
        assert!(!key_indices_for_group(KeyGroup::Numpad).is_empty());
        assert!(!key_indices_for_group(KeyGroup::Modifiers).is_empty());
    }
}
