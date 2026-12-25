//! High-resolution `24 × 6` linear floating-point RGB canvas (`[0.0..=1.0]`),
//! Gaussian overlapping 4-zone downsampling, perceptual Gamma 2.2 encoding with
//! smooth low-end toe, HSV saturation boost, and deterministic 2D noise.

use hw_core::RgbColor;

pub const CANVAS_W: usize = 24;
pub const CANVAS_H: usize = 6;
pub const CANVAS_LEN: usize = CANVAS_W * CANVAS_H;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LinearRgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl LinearRgb {
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };

    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn from_srgb(c: RgbColor) -> Self {
        Self {
            r: srgb_to_linear(c.r),
            g: srgb_to_linear(c.g),
            b: srgb_to_linear(c.b),
        }
    }

    /// Encodes linear `f32` back to sRGB `[0..=255]` **EXACTLY ONCE** (no double gamma!),
    /// applies a single calibrated curve (`powf(gamma)`) on master brightness only,
    /// and applies per-channel LED white-balance calibration (`0.50..=1.00`).
    pub fn to_led_rgb(self, brightness: f32, gamma: f32, cal: hw_core::LedCalibration) -> RgbColor {
        let cal = cal.clamped();
        let br_curve = brightness.clamp(0.0, 1.0).powf(gamma.clamp(1.0, 2.8));
        if br_curve <= 0.0005 {
            return RgbColor::BLACK;
        }
        let encode = |v: f32, gain: f32| -> u8 {
            let srgb = v.clamp(0.0, 1.0).powf(1.0 / 2.2);
            let out = (srgb * br_curve * gain).clamp(0.0, 1.0);
            (out * 255.0).round().clamp(0.0, 255.0) as u8
        };
        RgbColor::new(
            encode(self.r, cal.r_gain),
            encode(self.g, cal.g_gain),
            encode(self.b, cal.b_gain),
        )
    }

    /// Clean uncalibrated sRGB preview matching the on-screen 24-bit color picker.
    pub fn to_srgb_preview(self, brightness: f32) -> RgbColor {
        let br = brightness.clamp(0.0, 1.0);
        let encode = |v: f32| -> u8 {
            let srgb = v.clamp(0.0, 1.0).powf(1.0 / 2.2);
            (srgb * br * 255.0).round().clamp(0.0, 255.0) as u8
        };
        RgbColor::new(encode(self.r), encode(self.g), encode(self.b))
    }

    pub fn scale(self, k: f32) -> Self {
        Self {
            r: self.r * k,
            g: self.g * k,
            b: self.b * k,
        }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * k,
            g: self.g + (other.g - self.g) * k,
            b: self.b + (other.b - self.b) * k,
        }
    }

    /// Screen blend (smooth bright overlay without harsh clipping).
    pub fn screen(self, overlay: Self, alpha: f32) -> Self {
        let a = alpha.clamp(0.0, 1.0);
        let sr = 1.0 - (1.0 - self.r.clamp(0.0, 1.0)) * (1.0 - (overlay.r * a).clamp(0.0, 1.0));
        let sg = 1.0 - (1.0 - self.g.clamp(0.0, 1.0)) * (1.0 - (overlay.g * a).clamp(0.0, 1.0));
        let sb = 1.0 - (1.0 - self.b.clamp(0.0, 1.0)) * (1.0 - (overlay.b * a).clamp(0.0, 1.0));
        Self::new(sr, sg, sb)
    }

    /// Clamped additive blend for reactive ripples & highlights.
    pub fn add_clamped(self, overlay: Self) -> Self {
        Self::new(
            (self.r + overlay.r).clamp(0.0, 1.0),
            (self.g + overlay.g).clamp(0.0, 1.0),
            (self.b + overlay.b).clamp(0.0, 1.0),
        )
    }

    pub fn boost_saturation(self, factor: f32) -> Self {
        let lum = self.luminance();
        Self::new(
            (lum + (self.r - lum) * factor).clamp(0.0, 1.0),
            (lum + (self.g - lum) * factor).clamp(0.0, 1.0),
            (lum + (self.b - lum) * factor).clamp(0.0, 1.0),
        )
    }

    pub fn luminance(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }
}

fn srgb_to_linear(v: u8) -> f32 {
    (v as f32 / 255.0).clamp(0.0, 1.0).powf(2.2)
}

#[derive(Clone)]
pub struct LightingCanvas {
    pub pixels: [LinearRgb; CANVAS_LEN],
}

impl Default for LightingCanvas {
    fn default() -> Self {
        Self {
            pixels: [LinearRgb::BLACK; CANVAS_LEN],
        }
    }
}

impl LightingCanvas {
    pub fn clear(&mut self, color: LinearRgb) {
        self.pixels.fill(color);
    }

    pub fn set(&mut self, x: usize, y: usize, color: LinearRgb) {
        if x < CANVAS_W && y < CANVAS_H {
            self.pixels[y * CANVAS_W + x] = color;
        }
    }

    pub fn get(&self, x: usize, y: usize) -> LinearRgb {
        self.pixels[y.min(CANVAS_H - 1) * CANVAS_W + x.min(CANVAS_W - 1)]
    }

    /// Samples normalized `(x: 0..1, y: 0..1)` coordinate smoothly using bilinear interpolation.
    pub fn sample(&self, nx: f32, ny: f32) -> LinearRgb {
        let fx = nx.clamp(0.0, 1.0) * (CANVAS_W - 1) as f32;
        let fy = ny.clamp(0.0, 1.0) * (CANVAS_H - 1) as f32;
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(CANVAS_W - 1);
        let y1 = (y0 + 1).min(CANVAS_H - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let top = self.get(x0, y0).lerp(self.get(x1, y0), tx);
        let bot = self.get(x0, y1).lerp(self.get(x1, y1), tx);
        top.lerp(bot, ty)
    }

    /// Smoothly blends `other` onto `self` with factor `t`.
    pub fn lerp_from(&mut self, other: &Self, t: f32) {
        let k = t.clamp(0.0, 1.0);
        for (dst, src) in self.pixels.iter_mut().zip(other.pixels.iter()) {
            *dst = dst.lerp(*src, k);
        }
    }

    /// Overlapping Gaussian box filter downsampling `24 × 6` into 4 smooth horizontal zones
    /// so waves, ripples, comets, and aurora glide organically across zone boundaries.
    pub fn downsample_four_zones_gaussian(
        &self,
        brightness: f32,
        gamma: f32,
        cal: hw_core::LedCalibration,
        sigma: f32,
    ) -> [RgbColor; 4] {
        let mut out = [RgbColor::BLACK; 4];
        let sigma = sigma.clamp(0.5, 6.0);
        let two_sigma2 = 2.0 * sigma * sigma;

        for (z, slot) in out.iter_mut().enumerate() {
            let center = (z as f32 + 0.5) * (CANVAS_W as f32 / 4.0) - 0.5;
            let mut sum_r = 0.0f32;
            let mut sum_g = 0.0f32;
            let mut sum_b = 0.0f32;
            let mut w_sum = 0.0f32;

            for x in 0..CANVAS_W {
                let d = x as f32 - center;
                let wx = (-d * d / two_sigma2).exp();
                if wx < 0.01 {
                    continue;
                }
                for y in 0..CANVAS_H {
                    let p = self.pixels[y * CANVAS_W + x];
                    sum_r += p.r * wx;
                    sum_g += p.g * wx;
                    sum_b += p.b * wx;
                    w_sum += wx;
                }
            }
            let inv = if w_sum > 0.0 { 1.0 / w_sum } else { 0.0 };
            *slot = LinearRgb::new(sum_r * inv, sum_g * inv, sum_b * inv).to_led_rgb(
                brightness,
                gamma,
                cal,
            );
        }
        out
    }

    /// Returns 24 averaged column RGB colors for the live wireframe visualizer strip.
    pub fn column_strip_24(&self, brightness: f32) -> Vec<RgbColor> {
        let mut out = Vec::with_capacity(CANVAS_W);
        for x in 0..CANVAS_W {
            let mut sr = 0.0f32;
            let mut sg = 0.0f32;
            let mut sb = 0.0f32;
            for y in 0..CANVAS_H {
                let p = self.pixels[y * CANVAS_W + x];
                sr += p.r;
                sg += p.g;
                sb += p.b;
            }
            let inv = 1.0 / CANVAS_H as f32;
            out.push(LinearRgb::new(sr * inv, sg * inv, sb * inv).to_srgb_preview(brightness));
        }
        out
    }

    /// Returns 24 calibrated column RGB colors for 24-Zone LampArray HID streaming.
    pub fn column_strip_24_led(
        &self,
        brightness: f32,
        gamma: f32,
        cal: hw_core::LedCalibration,
    ) -> Vec<RgbColor> {
        let mut out = Vec::with_capacity(CANVAS_W);
        for x in 0..CANVAS_W {
            let mut sr = 0.0f32;
            let mut sg = 0.0f32;
            let mut sb = 0.0f32;
            for y in 0..CANVAS_H {
                let p = self.pixels[y * CANVAS_W + x];
                sr += p.r;
                sg += p.g;
                sb += p.b;
            }
            let inv = 1.0 / CANVAS_H as f32;
            out.push(
                LinearRgb::new(sr * inv, sg * inv, sb * inv).to_led_rgb(brightness, gamma, cal),
            );
        }
        out
    }
}

pub fn sample_palette(palette: &[LinearRgb], u: f32) -> LinearRgb {
    if palette.is_empty() {
        return LinearRgb::new(0.9, 0.85, 0.78);
    }
    if palette.len() == 1 {
        return palette[0];
    }
    let pos = u.rem_euclid(1.0) * palette.len() as f32;
    let i0 = (pos.floor() as usize) % palette.len();
    let i1 = (i0 + 1) % palette.len();
    palette[i0].lerp(palette[i1], pos - pos.floor())
}

pub fn sample_palette_clamped(palette: &[LinearRgb], t: f32) -> LinearRgb {
    if palette.is_empty() {
        return LinearRgb::new(0.9, 0.85, 0.78);
    }
    if palette.len() == 1 {
        return palette[0];
    }
    let pos = t.clamp(0.0, 1.0) * (palette.len() - 1) as f32;
    let i0 = pos.floor() as usize;
    let i1 = (i0 + 1).min(palette.len() - 1);
    palette[i0].lerp(palette[i1], pos - i0 as f32)
}

/// Shortest-arc HSV interpolation between two 24-bit sRGB colors — preserves full
/// chroma/saturation across opposite hues (zero muddy gray midpoints!).
pub fn lerp_vivid_srgb(a: RgbColor, b: RgbColor, t: f32) -> RgbColor {
    let k = t.clamp(0.0, 1.0);
    let (h0, s0, v0) = a.to_hsv();
    let (h1, s1, v1) = b.to_hsv();
    let h = if s0 < 0.04 {
        h1
    } else if s1 < 0.04 {
        h0
    } else {
        let mut dh = h1 - h0;
        if dh > 180.0 {
            dh -= 360.0;
        } else if dh < -180.0 {
            dh += 360.0;
        }
        (h0 + dh * k).rem_euclid(360.0)
    };
    let s = s0 + (s1 - s0) * k;
    let v = v0 + (v1 - v0) * k;
    RgbColor::from_hsv(h, s, v)
}

/// Cyclic vivid palette sampling in shortest-arc HSV space, returned in LinearRgb for compositing.
pub fn sample_palette_vivid(palette: &[RgbColor], u: f32) -> LinearRgb {
    if palette.is_empty() {
        return LinearRgb::from_srgb(RgbColor::new(0xD8, 0xF3, 0xFF));
    }
    if palette.len() == 1 {
        return LinearRgb::from_srgb(palette[0]);
    }
    let pos = u.rem_euclid(1.0) * palette.len() as f32;
    let i0 = (pos.floor() as usize) % palette.len();
    let i1 = (i0 + 1) % palette.len();
    LinearRgb::from_srgb(lerp_vivid_srgb(palette[i0], palette[i1], pos - pos.floor()))
}

/// Clamped vivid palette sampling in shortest-arc HSV space, returned in LinearRgb for compositing.
pub fn sample_palette_vivid_clamped(palette: &[RgbColor], t: f32) -> LinearRgb {
    if palette.is_empty() {
        return LinearRgb::from_srgb(RgbColor::new(0xD8, 0xF3, 0xFF));
    }
    if palette.len() == 1 {
        return LinearRgb::from_srgb(palette[0]);
    }
    let pos = t.clamp(0.0, 1.0) * (palette.len() - 1) as f32;
    let i0 = pos.floor() as usize;
    let i1 = (i0 + 1).min(palette.len() - 1);
    LinearRgb::from_srgb(lerp_vivid_srgb(palette[i0], palette[i1], pos - i0 as f32))
}

/// Helper converting `(hue: 0..360, sat: 0..1, val: 0..1)` directly to `LinearRgb`.
pub fn hsv_to_linear(hue: f32, sat: f32, val: f32) -> LinearRgb {
    LinearRgb::from_srgb(RgbColor::from_hsv(hue, sat, val))
}

/// Smooth 2D value noise (ideal for organic calm Aurora Drift).
pub fn smooth_noise_2d(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - x.floor();
    let yf = y - y.floor();
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);

    let hash = |ix: i32, iy: i32| -> f32 {
        let mut n = ix.wrapping_mul(374_761_393).wrapping_add(iy.wrapping_mul(668_265_263));
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) as u32 as f32) / (u32::MAX as f32)
    };

    let aa = hash(xi, yi);
    let ba = hash(xi + 1, yi);
    let ab = hash(xi, yi + 1);
    let bb = hash(xi + 1, yi + 1);

    let x1 = aa + (ba - aa) * u;
    let x2 = ab + (bb - ab) * u;
    x1 + (x2 - x1) * v
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaussian_downsample_blends_smoothly_across_zones() {
        let mut c = LightingCanvas::default();
        for y in 0..CANVAS_H {
            c.set(6, y, LinearRgb::new(1.0, 0.0, 0.0));
        }
        let z =
            c.downsample_four_zones_gaussian(1.0, 1.8, hw_core::LedCalibration::default(), 3.2);
        // Overlapping Gaussian spills smoothly into both neighboring zones (0 and 1).
        assert!(z[0].r > 0 && z[1].r > 0);
        assert!(z[3].r < z[1].r);
    }

    #[test]
    fn single_gamma_roundtrip_preserves_24bit_colors() {
        let samples = [
            RgbColor::new(255, 0, 0),
            RgbColor::new(245, 158, 11),
            RgbColor::new(59, 130, 246),
            RgbColor::new(128, 128, 128),
            RgbColor::new(255, 255, 255),
        ];
        let cal = hw_core::LedCalibration::default();
        for s in samples {
            let out = LinearRgb::from_srgb(s).to_led_rgb(1.0, 1.8, cal);
            assert!((out.r as i16 - s.r as i16).abs() <= 1);
            assert!((out.g as i16 - s.g as i16).abs() <= 1);
            assert!((out.b as i16 - s.b as i16).abs() <= 1);
        }
    }
}
