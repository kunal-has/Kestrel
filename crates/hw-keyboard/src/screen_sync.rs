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
}

impl Default for ScreenSyncConfig {
    fn default() -> Self {
        Self {
            vibrance: 1.5,
            smoothness_ms: 100,
            ignore_black_bars: true,
            area: CaptureArea::FullScreen,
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
                    raw_cols: [LinearRgb::new(0.08, 0.12, 0.20); 4],
                    smoothed_cols: [LinearRgb::new(0.08, 0.12, 0.20); 4],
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
            let next = g.smoothed_cols[i].lerp(g.raw_cols[i], alpha);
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

    let vib = cfg.vibrance.clamp(1.0, 2.0);
    let mut srgb_out = [RgbColor::BLACK; 4];
    let mut lin_out = [LinearRgb::BLACK; 4];

    // 4 equal horizontal zones: 0..16, 16..32, 32..48, 48..64
    for z in 0..4 {
        let x0 = z * 16;
        let x1 = x0 + 16;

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
                let w = (s * s + 0.10) * v.clamp(0.05, 1.0);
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

        let srgb = if w_sum <= 1e-5 {
            RgbColor::new(12, 16, 24)
        } else {
            let avg_sat = (sat_sum / w_sum).clamp(0.0, 1.0);
            let avg_val = (val_sum / w_sum).clamp(0.0, 1.0);
            if avg_sat < 0.09 {
                // Keep genuinely neutral white/gray/dark scenes accurate.
                RgbColor::new(
                    ((rgb_sum[0] / w_sum).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((rgb_sum[1] / w_sum).clamp(0.0, 1.0) * 255.0).round() as u8,
                    ((rgb_sum[2] / w_sum).clamp(0.0, 1.0) * 255.0).round() as u8,
                )
            } else {
                let hue = sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0);
                let boosted_sat = (1.0 - (1.0 - avg_sat).powf(vib)).clamp(0.0, 1.0);
                RgbColor::from_hsv(hue, boosted_sat, avg_val.max(0.08))
            }
        };
        srgb_out[z] = srgb;
        lin_out[z] = LinearRgb::from_srgb(srgb);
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
        let (srgb, _) = extract_vibrant_four_zones(&grid, 1.5);
        assert!(srgb[0].r > 180 && srgb[0].g < 80);
        // Neutral zone stays neutral white
        assert!((srgb[1].r as i16 - srgb[1].b as i16).abs() < 15);
        // Blue dominates Zone 2 despite gray pixels
        assert!(srgb[2].b > srgb[2].r + 50);
        assert!(srgb[3].g > 170);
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
        };
        let (srgb, _) = extract_vibrant_four_zones_ex(&grid, &cfg);
        for c in &srgb {
            assert!(c.r > 180 && c.b < 80);
        }
    }
}
