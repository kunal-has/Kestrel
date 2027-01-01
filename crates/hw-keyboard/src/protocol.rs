//! Verified pure USB HID feature report builders for Lenovo/ITE `0x048D` controllers.

use hw_core::{LightingEffect, LightingState, RgbColor};

pub const FOUR_ZONE_REPORT_LEN: usize = 33;
pub const SPECTRUM_REPORT_LEN: usize = 960;
pub const LAMPARRAY_MULTI_MAX_LAMPS: usize = 8;
pub const LAMPARRAY_MULTI_REPORT_LEN: usize = 3 + LAMPARRAY_MULTI_MAX_LAMPS * 6;

/// Builds the exact verified 33-byte HID Feature Report for Lenovo/ITE 4-Zone RGB
/// (`VID: 0x048D`, `usage_page: 0xFF89`, `usage: 0x00CC`):
/// - `buf[0] = 0xCC` (Report ID)
/// - `buf[1] = 0x16` (Set 4-Zone RGB command)
/// - `buf[2]`: `0x00`=Off, `0x01`=Static, `0x03`=Breath, `0x04`=Smooth, `0x06`=Wave
/// - `buf[3]`: Speed (`1..=4`)
/// - `buf[4]`: Brightness (`0x00`=Off; `0x02`=High locked for smooth RGB-scaled `1..=100%`)
/// - `buf[5..17]`: 4 zones × 3 RGB bytes `[z1_r, z1_g, z1_b, ..., z4_r, z4_g, z4_b]`
/// - `buf[18] = 0x01` (Wave Right), `buf[19] = 0x01` (Wave Left), `buf[20..33] = 0x00`
pub fn build_four_zone_report(state: &LightingState) -> [u8; FOUR_ZONE_REPORT_LEN] {
    let mut buf = [0u8; FOUR_ZONE_REPORT_LEN];
    buf[0] = 0xCC;
    buf[1] = 0x16;

    // True hardware blackout at 0% brightness or Off effect.
    if state.effect == LightingEffect::Off || state.brightness == 0 {
        buf[2] = 0x00;
        buf[3] = state.speed.clamp(1, 4);
        buf[4] = 0x00;
        return buf;
    }

    buf[2] = state.effect.to_four_zone_code();
    buf[3] = state.speed.clamp(1, 4);
    // Lock hardware brightness at High (0x02) and scale RGB proportionally for smooth 1–100% steps.
    buf[4] = 0x02;

    for (idx, zone) in state.zones.iter().enumerate() {
        let scaled = zone.scaled(state.brightness);
        let base = 5 + idx * 3;
        buf[base] = scaled.r;
        buf[base + 1] = scaled.g;
        buf[base + 2] = scaled.b;
    }

    match state.effect {
        LightingEffect::WaveRight => {
            buf[18] = 0x01;
        }
        LightingEffect::WaveLeft => {
            buf[19] = 0x01;
        }
        _ => {}
    }

    buf
}

/// Fast path for software effect streaming into 4-Zone hardware (`0xCC 0x16 Static`).
pub fn build_four_zone_static_rgb(
    zones: [RgbColor; 4],
    brightness_pct: u8,
) -> [u8; FOUR_ZONE_REPORT_LEN] {
    let mut buf = [0u8; FOUR_ZONE_REPORT_LEN];
    buf[0] = 0xCC;
    buf[1] = 0x16;
    if brightness_pct == 0 {
        buf[2] = 0x00;
        buf[4] = 0x00;
        return buf;
    }
    buf[2] = 0x01;
    buf[3] = 0x01;
    buf[4] = 0x02;
    for (idx, zone) in zones.iter().enumerate() {
        let scaled = zone.scaled(brightness_pct);
        let base = 5 + idx * 3;
        buf[base] = scaled.r;
        buf[base + 1] = scaled.g;
        buf[base + 2] = scaled.b;
    }
    buf
}

/// Builds a 960-byte Spectrum HID brightness command frame (`0x07, 0xCE, 0xC0, 0x03`).
pub fn build_spectrum_brightness_report(brightness_pct: u8) -> [u8; SPECTRUM_REPORT_LEN] {
    let mut pkt = [0u8; SPECTRUM_REPORT_LEN];
    pkt[0] = 0x07;
    pkt[1] = 0xCE;
    pkt[2] = 0xC0;
    pkt[3] = 0x03;
    pkt[4] = ((brightness_pct.min(100) as f32 / 100.0) * 9.0).round() as u8;
    pkt
}

/// Builds a 960-byte Spectrum HID effect frame (`0x07, 0xCB, 0xC0, 0x03`).
pub fn build_spectrum_effect_report(
    effect: LightingEffect,
    speed: u8,
    base_color: RgbColor,
) -> [u8; SPECTRUM_REPORT_LEN] {
    let mut pkt = [0u8; SPECTRUM_REPORT_LEN];
    pkt[0] = 0x07;
    pkt[1] = 0xCB;
    pkt[2] = 0xC0;
    pkt[3] = 0x03;
    pkt[4] = match effect {
        LightingEffect::Off => 0x00,
        LightingEffect::Static => 0x0B,
        LightingEffect::Breath => 0x03,
        LightingEffect::Smooth => 0x04,
        LightingEffect::WaveLeft => 0x05,
        LightingEffect::WaveRight => 0x06,
    };
    pkt[5] = speed.clamp(1, 4);
    pkt[6] = 0x01;
    pkt[7] = base_color.r;
    pkt[8] = base_color.g;
    pkt[9] = base_color.b;
    pkt
}

/// Builds a 960-byte Spectrum per-key software frame (`0x07, 0xA1, 0xC0, 0x03`).
pub fn build_spectrum_custom_frame(colors: &[RgbColor], brightness_pct: u8) -> [u8; SPECTRUM_REPORT_LEN] {
    let mut pkt = [0u8; SPECTRUM_REPORT_LEN];
    pkt[0] = 0x07;
    pkt[1] = 0xA1;
    pkt[2] = 0xC0;
    pkt[3] = 0x03;
    let max_entries = (SPECTRUM_REPORT_LEN - 4) / 4;
    for (i, color) in colors.iter().take(max_entries).enumerate() {
        let s = color.scaled(brightness_pct);
        let base = 4 + i * 4;
        pkt[base] = (i & 0xFF) as u8;
        pkt[base + 1] = s.r;
        pkt[base + 2] = s.g;
        pkt[base + 3] = s.b;
    }
    pkt
}

/// Builds a standard USB HID HUTRR84 `LampArrayControlReport` (`Report ID 0x06`).
/// `autonomous = false` yields lighting control to Kestrel; `autonomous = true` restores firmware mode.
pub fn build_lamparray_control_report(autonomous: bool) -> [u8; 2] {
    [0x06, if autonomous { 0x01 } else { 0x00 }]
}

/// Builds a standard USB HID HUTRR84 `LampRangeUpdateReport` (`Report ID 0x05`) for continuous blocks.
pub fn build_lamparray_range_update_report(
    start_id: u16,
    end_id: u16,
    color: RgbColor,
    intensity: u8,
) -> [u8; 10] {
    let [s_lo, s_hi] = start_id.to_le_bytes();
    let [e_lo, e_hi] = end_id.to_le_bytes();
    [0x05, 0x01, s_lo, s_hi, e_lo, e_hi, color.r, color.g, color.b, intensity]
}

/// Builds batched standard USB HID HUTRR84 `LampMultiUpdateReport` packets (`Report ID 0x04`),
/// 8 lamps per report, setting `LampUpdateComplete (0x01)` on the final packet.
pub fn build_lamparray_multi_update_reports(
    colors: &[RgbColor],
) -> Vec<[u8; LAMPARRAY_MULTI_REPORT_LEN]> {
    let total_chunks = colors.len().div_ceil(LAMPARRAY_MULTI_MAX_LAMPS);
    let mut reports = Vec::with_capacity(total_chunks);
    for (chunk_idx, chunk) in colors.chunks(LAMPARRAY_MULTI_MAX_LAMPS).enumerate() {
        let mut pkt = [0u8; LAMPARRAY_MULTI_REPORT_LEN];
        pkt[0] = 0x04;
        pkt[1] = chunk.len() as u8;
        pkt[2] = if chunk_idx + 1 == total_chunks { 0x01 } else { 0x00 };
        let base_lamp_id = (chunk_idx * LAMPARRAY_MULTI_MAX_LAMPS) as u16;
        for (slot, &c) in chunk.iter().enumerate() {
            let [id_lo, id_hi] = (base_lamp_id + slot as u16).to_le_bytes();
            let off = 3 + slot * 6;
            pkt[off] = id_lo;
            pkt[off + 1] = id_hi;
            pkt[off + 2] = c.r;
            pkt[off + 3] = c.g;
            pkt[off + 4] = c.b;
            pkt[off + 5] = if c == RgbColor::BLACK { 0x00 } else { 0xFF };
        }
        reports.push(pkt);
    }
    reports
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_zone_packet_matches_verified_33_byte_spec() {
        let state = LightingState {
            effect: LightingEffect::Smooth,
            brightness: 50,
            speed: 3,
            zones: [
                RgbColor::new(200, 100, 0),
                RgbColor::new(0, 100, 200),
                RgbColor::new(100, 100, 100),
                RgbColor::new(255, 0, 0),
            ],
            ..Default::default()
        };
        let pkt = build_four_zone_report(&state);
        assert_eq!(pkt.len(), 33);
        assert_eq!(pkt[0], 0xCC);
        assert_eq!(pkt[1], 0x16);
        assert_eq!(pkt[2], 0x04); // Smooth = 0x04
        assert_eq!(pkt[3], 3);
        assert_eq!(pkt[4], 0x02); // High locked for smooth RGB scaling
        assert_eq!(&pkt[5..8], &[100, 50, 0]);
        assert_eq!(&pkt[14..17], &[128, 0, 0]);
    }

    #[test]
    fn four_zone_zero_brightness_triggers_true_blackout() {
        let state = LightingState {
            effect: LightingEffect::Static,
            brightness: 0,
            ..Default::default()
        };
        let pkt = build_four_zone_report(&state);
        assert_eq!(pkt[2], 0x00);
        assert_eq!(pkt[4], 0x00);
    }

    #[test]
    fn four_zone_wave_directions_and_opcode_06() {
        let right = LightingState {
            effect: LightingEffect::WaveRight,
            brightness: 100,
            ..Default::default()
        };
        let pkt_r = build_four_zone_report(&right);
        assert_eq!(pkt_r[2], 0x06);
        assert_eq!(pkt_r[18], 0x01);

        let left = LightingState {
            effect: LightingEffect::WaveLeft,
            brightness: 100,
            ..Default::default()
        };
        let pkt_l = build_four_zone_report(&left);
        assert_eq!(pkt_l[2], 0x06);
        assert_eq!(pkt_l[19], 0x01);
    }

    #[test]
    fn spectrum_packet_matches_960_byte_header() {
        let pkt = build_spectrum_brightness_report(100);
        assert_eq!(pkt.len(), 960);
        assert_eq!(&pkt[0..4], &[0x07, 0xCE, 0xC0, 0x03]);
        assert_eq!(pkt[4], 9);
    }

    #[test]
    fn lamparray_multi_update_batches_24_lamps_with_final_complete_flag() {
        let colors = vec![RgbColor::new(0x10, 0x80, 0xFF); 24];
        let pkts = build_lamparray_multi_update_reports(&colors);
        assert_eq!(pkts.len(), 3);
        assert_eq!(pkts[0][0], 0x04);
        assert_eq!(pkts[0][1], 8);
        assert_eq!(pkts[0][2], 0x00);
        assert_eq!(pkts[2][2], 0x01); // LampUpdateComplete on final packet
        // Lamp ID 16 starts packet 2
        assert_eq!(u16::from_le_bytes([pkts[2][3], pkts[2][4]]), 16);
        assert_eq!(&pkts[2][5..9], &[0x10, 0x80, 0xFF, 0xFF]);

        // Pure black lamps set intensity byte to 0x00 so LEDs physically turn off
        let black = vec![RgbColor::BLACK; 8];
        let bpkts = build_lamparray_multi_update_reports(&black);
        assert_eq!(&bpkts[0][5..9], &[0x00, 0x00, 0x00, 0x00]);
    }
}
