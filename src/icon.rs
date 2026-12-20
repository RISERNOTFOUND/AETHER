//! Procedurally drawn AETHER application icon (no image assets or extra dependencies).

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Signed distance from `p` to a regular hexagon (pointy top) with the given apothem.
fn hex_distance(px: f32, py: f32, apothem: f32) -> f32 {
    let mut d = f32::MIN;
    for i in 0..6 {
        let a = std::f32::consts::FRAC_PI_3 * i as f32 + std::f32::consts::FRAC_PI_6;
        d = d.max(px * a.cos() + py * a.sin() - apothem);
    }
    d
}

fn seg_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((px - (ax + t * dx)).powi(2) + (py - (ay + t * dy)).powi(2)).sqrt()
}

/// RGBA pixels of a `size`x`size` icon: a blue-to-cyan hexagon outline around an inner mark.
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) / s * 2.0 - 1.0;
            let py = (y as f32 + 0.5) / s * 2.0 - 1.0;
            let aa = 1.5 / s;
            let ring = 1.0 - smooth(0.085 - aa, 0.085 + aa, hex_distance(px, py, 0.82).abs());
            // inner "A" mark: two legs meeting at an apex, plus a centre dot
            let leg_l = seg_distance(px, py, 0.0, -0.40, -0.36, 0.36);
            let leg_r = seg_distance(px, py, 0.0, -0.40, 0.36, 0.36);
            let a_mark = 1.0 - smooth(0.07 - aa, 0.07 + aa, leg_l.min(leg_r));
            let dot = 1.0 - smooth(0.09 - aa, 0.09 + aa, (px * px + (py - 0.12).powi(2)).sqrt());
            let cover = ring.max(a_mark).max(dot);
            let t = ((px + py) * 0.5 + 0.5).clamp(0.0, 1.0);
            let (r, g, b) = (
                59.0 + (34.0 - 59.0) * t,
                130.0 + (211.0 - 130.0) * t,
                246.0 + (238.0 - 246.0) * t,
            );
            let i = ((y * size + x) * 4) as usize;
            out[i] = r as u8;
            out[i + 1] = g as u8;
            out[i + 2] = b as u8;
            out[i + 3] = (cover * 255.0) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_expected_shape() {
        let px = app_icon_rgba(64);
        assert_eq!(px.len(), 64 * 64 * 4);
        let alpha = |x: usize, y: usize| px[(y * 64 + x) * 4 + 3];
        assert_eq!(alpha(0, 0), 0, "corner is transparent");
        assert!(alpha(32, 36) > 200, "centre dot is opaque");
        let opaque = px.chunks(4).filter(|p| p[3] > 128).count();
        assert!(opaque > 200 && opaque < 64 * 64 / 2, "icon is neither empty nor a filled square (opaque={opaque})");
    }
}
