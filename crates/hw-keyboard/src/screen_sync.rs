//! Rock-solid Win32 GDI Screen Sync engine (zero DXGI adapter mismatch bugs, zero black frames):
//! - Allocates ONE reusable `64 × 36` top-down 32-bit `CreateDIBSection` (`biHeight = -36`, `BI_RGB`)
//!   + compatible memory DC once on thread start, released cleanly on drop/exit.
//! - Captures at ~25 FPS (`40ms`) via `GetDC(None)` + `GetSystemMetrics(SM_CXSCREEN/SM_CYSCREEN)`
//!   + `SetStretchBltMode(COLORONCOLOR)` + `StretchBlt(..., SRCCOPY)` + immediate `ReleaseDC`.
//! - Exact BGRA byte order: `r = px[2]`, `g = px[1]`, `b = px[0]`.
//! - Skips top/bottom black letterbox rows (avg row luminance `< 0.04`).
//! - Splits `64` columns into 4 equal zones (`0..16`, `16..32`, `32..48`, `48..64`).
//! - Vibrant weighting: `(s * s + 0.10) * v.clamp(0.05, 1.0)` with circular hue mean, preserving
//!   genuinely white/neutral scenes cleanly.
//! - HSV `Vibrance` boost (`1.0–2.0x`, default `1.5x`) + exponential `Smoothness` (`50–250ms`, default `100ms`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use hw_core::{CaptureArea, RgbColor};
use parking_lot::Mutex;

use crate::canvas::LinearRgb;

pub const GRID_W: usize = 64;
pub const GRID_H: usize = 36;

#[derive(Debug, Clone, Copy)]
pub struct ScreenSyncConfig {
    pub vibrance: f32,
    pub smoothness_ms: u16,
    pub ignore_black_bars: bool,
    pub area: CaptureArea,
    /// Zones with brightness at or below this threshold (`0.0..=0.25`) turn completely off (`#000000`).
    pub black_threshold: f32,
    /// Per-channel LED perceptual gamma (`1.0..=3.0`) matching PWM LEDs to sRGB monitors.
    pub gamma: f32,
    /// Per-channel color correction gains (`0.40..=1.20`).
    pub red_gain: f32,
    pub green_gain: f32,
    pub blue_gain: f32,
    /// Color temperature shift (`-1.0` cool .. `0.0` neutral .. `+1.0` warm).
    pub temperature: f32,
}

impl Default for ScreenSyncConfig {
    fn default() -> Self {
        Self {
            vibrance: 1.5,
            smoothness_ms: 100,
            ignore_black_bars: true,
            area: CaptureArea::FullScreen,
            black_threshold: 0.08,
            gamma: 1.8,
            red_gain: 1.0,
            green_gain: 0.90,
            blue_gain: 0.82,
            temperature: 0.0,
        }
    }
}

struct ScreenShared {
    config: ScreenSyncConfig,
    raw_cols: [LinearRgb; 4],
    smoothed_cols: [LinearRgb; 4],
    latest_sample_srgb: Option<[RgbColor; 4]>,
    running: AtomicBool,
}

struct ScreenSharedWrap {
    data: Mutex<ScreenShared>,
    active: AtomicBool,
    started: AtomicBool,
}

pub struct ScreenSyncEngine {
    shared: Arc<ScreenSharedWrap>,
}

impl ScreenSyncEngine {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(ScreenSharedWrap {
                data: Mutex::new(ScreenShared {
                    config: ScreenSyncConfig::default(),
                    raw_cols: [LinearRgb::BLACK; 4],
                    smoothed_cols: [LinearRgb::BLACK; 4],
                    latest_sample_srgb: None,
                    running: AtomicBool::new(true),
                }),
                active: AtomicBool::new(false),
                started: AtomicBool::new(false),
            }),
        }
    }

    pub fn ensure_started(&self) {
        if self.shared.started.swap(true, Ordering::SeqCst) {
            return;
        }
        #[cfg(windows)]
        spawn_gdi_capture_thread(Arc::clone(&self.shared));
    }

    pub fn set_active(&self, active: bool) {
        self.shared.active.store(active, Ordering::SeqCst);
    }

    pub fn step(&self, dt: f32, cfg: ScreenSyncConfig) -> [LinearRgb; 4] {
        let mut g = self.shared.data.lock();
        g.config = cfg;

        let tau = (cfg.smoothness_ms.clamp(50, 250) as f32) / 1000.0;
        let alpha = (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0);
        let mut out = [LinearRgb::BLACK; 4];

        for (i, slot) in out.iter_mut().enumerate() {
            let target = g.raw_cols[i];
            let mut next = g.smoothed_cols[i].lerp(target, alpha);
            // Snap cleanly to true zero when fading into black so LEDs turn completely off.
            if target == LinearRgb::BLACK && next.r.max(next.g).max(next.b) < 0.0025 {
                next = LinearRgb::BLACK;
            }
            g.smoothed_cols[i] = next;
            *slot = next;
        }
        out
    }

    pub fn latest_sample_srgb(&self) -> Option<[RgbColor; 4]> {
        self.shared.data.lock().latest_sample_srgb
    }
}

impl Default for ScreenSyncEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ScreenSyncEngine {
    fn drop(&mut self) {
        self.shared.data.lock().running.store(false, Ordering::SeqCst);
    }
}

/// Extracts 4 vibrant automatic zone colors from a `64 × 36` top-down sRGB frame
/// with full capture area and black-bar filtering options.
pub fn extract_vibrant_four_zones_ex(
    grid: &[RgbColor; GRID_W * GRID_H],
    cfg: &ScreenSyncConfig,
) -> ([RgbColor; 4], [LinearRgb; 4]) {
    let lum = |c: RgbColor| -> f32 {
        (0.2126 * c.r as f32 + 0.7152 * c.g as f32 + 0.0722 * c.b as f32) / 255.0
    };

    let mut y0 = 0usize;
    let mut y1 = GRID_H;
    if cfg.ignore_black_bars {
        // Ignore top/bottom black letterbox rows where avg row luminance < 0.04.
        while y0 + 6 < y1 {
            let avg: f32 =
                (0..GRID_W).map(|x| lum(grid[y0 * GRID_W + x])).sum::<f32>() / GRID_W as f32;
            if avg < 0.04 {
                y0 += 1;
            } else {
                break;
            }
        }
        while y1 > y0 + 6 {
            let avg: f32 = (0..GRID_W)
                .map(|x| lum(grid[(y1 - 1) * GRID_W + x]))
                .sum::<f32>()
                / GRID_W as f32;
            if avg < 0.04 {
                y1 -= 1;
            } else {
                break;
            }
        }
    }

    let h = y1.saturating_sub(y0);
    match cfg.area {
        CaptureArea::FullScreen => {}
        CaptureArea::BottomEdge => {
            let keep = ((h as f32 * 0.30).round() as usize).max(6).min(h);
            y0 = y1.saturating_sub(keep);
        }
        CaptureArea::CinemaCrop => {
            let crop = (h as f32 * 0.12).round() as usize;
            if y0 + crop + 6 <= y1.saturating_sub(crop) {
                y0 += crop;
                y1 -= crop;
            }
        }
    }

    let vib = cfg.vibrance.clamp(0.5, 2.5);
    let black_th = cfg.black_threshold.clamp(0.0, 0.25);
    let gamma = cfg.gamma.clamp(1.0, 3.0);
    let temp = cfg.temperature.clamp(-1.0, 1.0);
    let (temp_r, temp_g, temp_b) = if temp >= 0.0 {
        (1.0 + 0.10 * temp, 1.0 - 0.07 * temp, 1.0 - 0.26 * temp)
    } else {
        let cool = -temp;
        (1.0 - 0.24 * cool, 1.0 - 0.05 * cool, 1.0 + 0.10 * cool)
    };
    let r_gain = (cfg.red_gain.clamp(0.40, 1.20) * temp_r).clamp(0.20, 1.35);
    let g_gain = (cfg.green_gain.clamp(0.40, 1.20) * temp_g).clamp(0.20, 1.35);
    let b_gain = (cfg.blue_gain.clamp(0.40, 1.20) * temp_b).clamp(0.20, 1.35);

    let mut srgb_out = [RgbColor::BLACK; 4];
    let mut lin_out = [LinearRgb::BLACK; 4];

    // 4 equal horizontal zones: 0..16, 16..32, 32..48, 48..64
    for z in 0..4 {
        let x0 = z * 16;
        let x1 = x0 + 16;

        let mut px_count = 0.0f32;
        let mut mean_val_sum = 0.0f32;
        let mut mean_lum_sum = 0.0f32;
        let mut active_px = 0.0f32;
        let mut w_sum = 0.0f32;
        let mut cos_sum = 0.0f32;
        let mut sin_sum = 0.0f32;
        let mut sat_sum = 0.0f32;
        let mut val_sum = 0.0f32;
        let mut rgb_sum = [0.0f32; 3];

        for y in y0..y1 {
            for x in x0..x1 {
                let c = grid[y * GRID_W + x];
                let (h, s, v) = c.to_hsv();
                px_count += 1.0;
                mean_val_sum += v;
                mean_lum_sum += lum(c);
                if v > black_th {
                    active_px += 1.0;
                }
                // Weight by chroma & squared brightness so pure black pixels don't skew hue,
                // while overall zone darkness is tracked accurately via mean_val / mean_lum.
                let w = (s * s + 0.08) * (v * v);
                if w > 1e-6 {
                    let hr = h.to_radians();
                    cos_sum += hr.cos() * w * s;
                    sin_sum += hr.sin() * w * s;
                    sat_sum += s * w;
                    val_sum += v * w;
                    rgb_sum[0] += (c.r as f32 / 255.0) * w;
                    rgb_sum[1] += (c.g as f32 / 255.0) * w;
                    rgb_sum[2] += (c.b as f32 / 255.0) * w;
                    w_sum += w;
                }
            }
        }

        let mean_val = if px_count > 0.0 {
            mean_val_sum / px_count
        } else {
            0.0
        };
        let mean_lum = if px_count > 0.0 {
            mean_lum_sum / px_count
        } else {
            0.0
        };
        let active_frac = if px_count > 0.0 {
            active_px / px_count
        } else {
            0.0
        };

        // True black cutoff: dark/black screen regions turn the keyboard LEDs completely OFF.
        let effective_val = if w_sum <= 1e-5 {
            0.0
        } else {
            let weighted_val = (val_sum / w_sum).clamp(0.0, 1.0);
            // Blend zone average brightness with vibrant-weighted brightness scaled by active area
            // so a 95% black screen with a tiny taskbar icon stays dark/off, while colorful scenes pop.
            let coverage = active_frac.sqrt().clamp(0.0, 1.0);
            (mean_val * 0.55 + weighted_val * coverage * 0.45).clamp(0.0, 1.0)
        };

        let srgb = if w_sum <= 1e-5
            || (effective_val <= black_th && mean_lum <= black_th * 1.1)
            || active_frac < 0.015
        {
            RgbColor::BLACK
        } else {
            // Smoothly remap [black_th .. 1.0] -> [0.0 .. 1.0] so transitions out of black never jump.
            let remapped_val = if black_th > 1e-4 {
                ((effective_val - black_th) / (1.0 - black_th)).clamp(0.0, 1.0)
            } else {
                effective_val
            };
            let avg_sat = (sat_sum / w_sum).clamp(0.0, 1.0);
            let base = if avg_sat < 0.08 {
                // Keep genuinely neutral white/gray scenes accurate without hue drift.
                let r_n = (rgb_sum[0] / w_sum).clamp(0.0, 1.0);
                let g_n = (rgb_sum[1] / w_sum).clamp(0.0, 1.0);
                let b_n = (rgb_sum[2] / w_sum).clamp(0.0, 1.0);
                let cur_v = r_n.max(g_n).max(b_n).max(1e-4);
                let k = remapped_val / cur_v;
                [
                    (r_n * k).clamp(0.0, 1.0),
                    (g_n * k).clamp(0.0, 1.0),
                    (b_n * k).clamp(0.0, 1.0),
                ]
            } else {
                let hue = sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0);
                let boosted_sat = if vib >= 1.0 {
                    (1.0 - (1.0 - avg_sat).powf(vib)).clamp(0.0, 1.0)
                } else {
                    (avg_sat * vib).clamp(0.0, 1.0)
                };
                let c = RgbColor::from_hsv(hue, boosted_sat, remapped_val);
                [c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0]
            };

            // Per-channel LED gamma + RGB white-balance / temperature correction so PWM keyboard
            // LEDs match sRGB monitor colors (deep oranges, true whites, crisp blacks).
            let cr = (base[0].powf(gamma) * r_gain).clamp(0.0, 1.0);
            let cg = (base[1].powf(gamma) * g_gain).clamp(0.0, 1.0);
            let cb = (base[2].powf(gamma) * b_gain).clamp(0.0, 1.0);

            if cr.max(cg).max(cb) < 0.004 {
                RgbColor::BLACK
            } else {
                RgbColor::new(
                    (cr * 255.0).round().clamp(0.0, 255.0) as u8,
                    (cg * 255.0).round().clamp(0.0, 255.0) as u8,
                    (cb * 255.0).round().clamp(0.0, 255.0) as u8,
                )
            }
        };
        srgb_out[z] = srgb;
        lin_out[z] = if srgb == RgbColor::BLACK {
            LinearRgb::BLACK
        } else {
            LinearRgb::from_srgb(srgb)
        };
    }

    (srgb_out, lin_out)
}

/// Convenience wrapper matching default FullScreen + Ignore Black Bars extraction.
pub fn extract_vibrant_four_zones(
    grid: &[RgbColor; GRID_W * GRID_H],
    vibrance: f32,
) -> ([RgbColor; 4], [LinearRgb; 4]) {
    extract_vibrant_four_zones_ex(
        grid,
        &ScreenSyncConfig {
            vibrance,
            ..Default::default()
        },
    )
}

#[cfg(windows)]
fn spawn_gdi_capture_thread(shared: Arc<ScreenSharedWrap>) {
    use std::time::{Duration, Instant};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        COLORONCOLOR, DIB_RGB_COLORS, SRCCOPY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    let _ = std::thread::Builder::new()
        .name("kestrel-gdi-screen-sync".to_string())
        .spawn(move || unsafe {
            let init_dc = GetDC(None);
            if init_dc.is_invalid() {
                return;
            }
            let mem_dc = CreateCompatibleDC(Some(init_dc));
            let _ = ReleaseDC(None, init_dc);
            if mem_dc.is_invalid() {
                return;
            }

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: GRID_W as i32,
                    biHeight: -(GRID_H as i32), // Top-down 32-bit DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let Ok(dib) = CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                let _ = DeleteDC(mem_dc);
                return;
            };
            if bits.is_null() {
                let _ = DeleteObject(dib.into());
                let _ = DeleteDC(mem_dc);
                return;
            }
            let old_obj = SelectObject(mem_dc, dib.into());
            let _ = SetStretchBltMode(mem_dc, COLORONCOLOR);

            let mut grid = [RgbColor::BLACK; GRID_W * GRID_H];

            while shared.data.lock().running.load(Ordering::Relaxed) {
                if !shared.active.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
                let tick_start = Instant::now();
                let screen_w = GetSystemMetrics(SM_CXSCREEN);
                let screen_h = GetSystemMetrics(SM_CYSCREEN);

                if screen_w > 0 && screen_h > 0 {
                    let screen_dc = GetDC(None);
                    if !screen_dc.is_invalid() {
                        let ok = StretchBlt(
                            mem_dc,
                            0,
                            0,
                            GRID_W as i32,
                            GRID_H as i32,
                            Some(screen_dc),
                            0,
                            0,
                            screen_w,
                            screen_h,
                            SRCCOPY,
                        )
                        .as_bool();
                        let _ = ReleaseDC(None, screen_dc);

                        if ok {
                            // Windows 32-bit DIB pixel layout is [B, G, R, X].
                            let buf =
                                std::slice::from_raw_parts(bits.cast::<u8>(), GRID_W * GRID_H * 4);
                            for i in 0..(GRID_W * GRID_H) {
                                let px = &buf[i * 4..i * 4 + 4];
                                grid[i] = RgbColor::new(px[2], px[1], px[0]);
                            }
                            let cfg = shared.data.lock().config;
                            let (srgb_zones, lin_zones) =
                                extract_vibrant_four_zones_ex(&grid, &cfg);
                            let mut g = shared.data.lock();
                            g.raw_cols = lin_zones;
                            g.latest_sample_srgb = Some(srgb_zones);
                        }
                    }
                }

                let spent = tick_start.elapsed();
                let budget = Duration::from_millis(40); // 25 FPS
                if spent < budget {
                    std::thread::sleep(budget - spent);
                }
            }

            let _ = SelectObject(mem_dc, old_obj);
            let _ = DeleteObject(dib.into());
            let _ = DeleteDC(mem_dc);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdi_extractor_skips_black_bars_and_boosts_vibrant_zones() {
        let mut grid = [RgbColor::new(0, 0, 0); GRID_W * GRID_H];
        // Active middle rows: Zone 0 bright red, Zone 1 neutral white, Zone 2 blue+gray, Zone 3 green
        for y in 6..(GRID_H - 6) {
            for x in 0..GRID_W {
                grid[y * GRID_W + x] = match x / 16 {
                    0 => RgbColor::new(230, 30, 30),
                    1 => RgbColor::new(220, 220, 220),
                    2 => {
                        if x % 2 == 0 {
                            RgbColor::new(30, 120, 255)
                        } else {
                            RgbColor::new(110, 110, 115)
                        }
                    }
                    _ => RgbColor::new(30, 210, 70),
                };
            }
        }
        let cfg = ScreenSyncConfig {
            vibrance: 1.5,
            red_gain: 1.0,
            green_gain: 1.0,
            blue_gain: 1.0,
            gamma: 1.4,
            ..Default::default()
        };
        let (srgb, _) = extract_vibrant_four_zones_ex(&grid, &cfg);
        assert!(srgb[0].r > 150 && srgb[0].g < 40);
        // Neutral zone stays neutral white
        assert!((srgb[1].r as i16 - srgb[1].b as i16).abs() < 15);
        // Blue dominates Zone 2 despite gray pixels
        assert!(srgb[2].b > srgb[2].r + 40);
        assert!(srgb[3].g > 130);
    }

    #[test]
    fn pure_black_and_near_black_screen_turns_leds_completely_off() {
        let black_grid = [RgbColor::BLACK; GRID_W * GRID_H];
        let (srgb, lin) = extract_vibrant_four_zones(&black_grid, 1.5);
        assert_eq!(srgb, [RgbColor::BLACK; 4]);
        assert_eq!(lin, [LinearRgb::BLACK; 4]);

        // Near-black dark cinema compression noise (RGB 12, 12, 14) should also turn completely off.
        let near_black = [RgbColor::new(12, 12, 14); GRID_W * GRID_H];
        let (srgb2, _) = extract_vibrant_four_zones(&near_black, 1.5);
        assert_eq!(srgb2, [RgbColor::BLACK; 4]);
    }

    #[test]
    fn led_gamma_and_rgb_gains_keep_orange_rich_not_yellow() {
        let orange_grid = [RgbColor::new(255, 128, 0); GRID_W * GRID_H];
        let (srgb, _) = extract_vibrant_four_zones(&orange_grid, 1.5);
        // Red stays near max while green is gamma-curved + tamed so PWM LED looks rich orange.
        assert!(srgb[0].r > 230, "expected strong red, got {:?}", srgb[0]);
        assert!(
            srgb[0].g < 90 && srgb[0].g > 25,
            "expected rich orange green channel, got {:?}",
            srgb[0]
        );
        assert_eq!(srgb[0].b, 0);
    }

    #[test]
    fn bottom_edge_area_samples_lower_rows() {
        let mut grid = [RgbColor::new(20, 40, 220); GRID_W * GRID_H];
        // Bottom 30% is bright red while top 70% is blue
        for y in (GRID_H - 10)..GRID_H {
            for x in 0..GRID_W {
                grid[y * GRID_W + x] = RgbColor::new(235, 30, 30);
            }
        }
        let cfg = ScreenSyncConfig {
            vibrance: 1.5,
            smoothness_ms: 100,
            ignore_black_bars: true,
            area: CaptureArea::BottomEdge,
            ..Default::default()
        };
        let (srgb, _) = extract_vibrant_four_zones_ex(&grid, &cfg);
        for c in &srgb {
            assert!(c.r > 150 && c.b < 40);
        }
    }
}
