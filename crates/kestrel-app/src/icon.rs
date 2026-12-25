//! Generates the crisp geometric monochrome Kestrel emblem icon for window/tray use.

pub fn render_kestrel_rgba(size: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32 + 0.5) / s;
            let fy = (y as f32 + 0.5) / s;

            // Rounded obsidian square tile.
            let rx = (fx - 0.5).abs() - 0.36;
            let ry = (fy - 0.5).abs() - 0.36;
            let outside = (rx.max(0.0).powi(2) + ry.max(0.0).powi(2)).sqrt() + rx.max(ry).min(0.0);
            let corner_r = 0.12;
            let sdf_tile = outside - corner_r;

            let idx = ((y * size + x) * 4) as usize;
            if sdf_tile > 0.02 {
                buf[idx + 3] = 0;
                continue;
            }

            // Base obsidian fill #0D0F13
            let mut r = 13.0f32;
            let mut g = 15.0f32;
            let mut b = 19.0f32;
            let a = ((0.02 - sdf_tile) / 0.04).clamp(0.0, 1.0) * 255.0;

            // Subtle hairline outer border.
            if sdf_tile > -0.042 && sdf_tile <= 0.0 {
                r = 68.0;
                g = 72.0;
                b = 82.0;
            }

            // Geometric angular "K" / kestrel wing chevron mark in brushed silver #F4F4F5.
            let stroke = 0.055;
            let on_stem =
                (fx - 0.31).abs() < stroke * 0.85 && (0.24..=0.76).contains(&fy);

            // Upper wing diagonal: (0.33, 0.50) -> (0.71, 0.25)
            let d_up = point_seg_dist(fx, fy, 0.33, 0.50, 0.71, 0.25);
            // Lower wing diagonal: (0.37, 0.48) -> (0.72, 0.75)
            let d_dn = point_seg_dist(fx, fy, 0.37, 0.48, 0.72, 0.75);
            // Small precision accent dot (bottom-left of wing).
            let dot = ((fx - 0.70).powi(2) + (fy - 0.50).powi(2)).sqrt();

            if on_stem || d_up < stroke * 0.78 || d_dn < stroke * 0.78 {
                r = 244.0;
                g = 244.0;
                b = 245.0;
            } else if dot < 0.048 {
                r = 59.0;
                g = 130.0;
                b = 246.0;
            }

            buf[idx] = r as u8;
            buf[idx + 1] = g as u8;
            buf[idx + 2] = b as u8;
            buf[idx + 3] = a as u8;
        }
    }

    buf
}

fn point_seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len2 = abx * abx + aby * aby;
    if len2 <= 1e-6 {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / len2).clamp(0.0, 1.0);
    let cx = ax + abx * t;
    let cy = ay + aby * t;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
