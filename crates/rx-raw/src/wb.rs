//! White balance as temperature and tint, the way photographers set it,
//! and the camera's channel multipliers it stands for.
//!
//! A light's color is a point near the Planckian locus, the curve the
//! colors of glowing hot bodies trace from orange (2000 K) to blue
//! (15000 K). **Temperature** picks the point on the curve; **tint** moves
//! off it, toward green (negative) or magenta (positive).
//!
//! The camera's color matrix (XYZ to camera RGB, from the raw or rawler's
//! tables) says how the sensor sees that light: the light, seen by the
//! camera, is `c = M * XYZ`, and the multipliers that make it neutral are
//! `1 / c`. That is how the DNG specification derives white balance from
//! "AsShotNeutral", run both ways here:
//!
//! - `multipliers(T, tint)`: the sliders to the channel multipliers;
//! - `temperature_of(multipliers)`: the camera's own multipliers, or a
//!   spot the user says is grey, back to slider values.
//!
//! One matrix serves every light (the camera's daylight one). Raws that
//! carry two (DNG's dual illuminant) interpolate between them for
//! accuracy far from daylight; that can come in a later developing
//! version without changing the settings.
//!
//! Only basic float operations and `sqrt` (exactly rounded by IEEE 754),
//! so the numbers are the same on every machine.

/// The slider ranges, in kelvin and tint units.
pub const TEMPERATURE: (f64, f64) = (2000.0, 15000.0);
pub const TINT: (f64, f64) = (-100.0, 100.0);

/// One tint unit as a distance from the locus in CIE 1960 (u, v): 100
/// is 0.05, a strong cast (fluorescent tubes sit around 0.01 to 0.02).
const TINT_STEP: f64 = 0.0005;

/// A 3x3 matrix, rows.
pub type Matrix = [[f64; 3]; 3];

/// The point on the Planckian locus for a temperature, as CIE 1931 (x, y):
/// Kim et al.'s cubic fit (2002), good to well under a just-noticeable
/// difference from 1667 K to 25000 K.
fn locus_xy(t: f64) -> (f64, f64) {
    let t = t.clamp(1667.0, 25000.0);
    let (t2, t3) = (t * t, t * t * t);
    let x = if t <= 4000.0 {
        -0.2661239e9 / t3 - 0.2343589e6 / t2 + 0.8776956e3 / t + 0.179910
    } else {
        -3.0258469e9 / t3 + 2.1070379e6 / t2 + 0.2226347e3 / t + 0.240390
    };
    let (x2, x3) = (x * x, x * x * x);
    let y = if t <= 2222.0 {
        -1.1063814 * x3 - 1.34811020 * x2 + 2.18555832 * x - 0.20219683
    } else if t <= 4000.0 {
        -0.9549476 * x3 - 1.37418593 * x2 + 2.09137015 * x - 0.16748867
    } else {
        3.0817580 * x3 - 5.87338670 * x2 + 3.75112997 * x - 0.37001483
    };
    (x, y)
}

/// CIE 1931 (x, y) to CIE 1960 (u, v), and back.
fn xy_to_uv(x: f64, y: f64) -> (f64, f64) {
    let d = -2.0 * x + 12.0 * y + 3.0;
    (4.0 * x / d, 6.0 * y / d)
}

fn uv_to_xy(u: f64, v: f64) -> (f64, f64) {
    let d = 2.0 * u - 8.0 * v + 4.0;
    (3.0 * u / d, 2.0 * v / d)
}

/// The locus at `t` in (u, v), and the unit normal there pointing toward
/// green (higher v).
fn locus_uv(t: f64) -> ((f64, f64), (f64, f64)) {
    let (x, y) = locus_xy(t);
    let p = xy_to_uv(x, y);
    // The direction along the curve, by a small step either side.
    let (xa, ya) = locus_xy(t - 10.0);
    let (xb, yb) = locus_xy(t + 10.0);
    let (a, b) = (xy_to_uv(xa, ya), xy_to_uv(xb, yb));
    let (du, dv) = (b.0 - a.0, b.1 - a.1);
    let len = (du * du + dv * dv).sqrt().max(1e-12);
    let mut n = (-dv / len, du / len);
    if n.1 < 0.0 {
        n = (-n.0, -n.1);
    }
    (p, n)
}

/// The light's chromaticity for a temperature and tint, as XYZ with Y = 1.
fn light_xyz(t: f64, tint: f64) -> [f64; 3] {
    let (p, n) = locus_uv(t);
    // Magenta (positive tint) is below the locus, away from green.
    let off = -tint * TINT_STEP;
    let (x, y) = uv_to_xy(p.0 + off * n.0, p.1 + off * n.1);
    [x / y, 1.0, (1.0 - x - y) / y]
}

fn apply(m: &Matrix, v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// The inverse of a 3x3 matrix, if it has one.
pub fn invert(m: &Matrix) -> Option<Matrix> {
    let c = |r: usize, k: usize| {
        let (r0, r1) = ((r + 1) % 3, (r + 2) % 3);
        let (k0, k1) = ((k + 1) % 3, (k + 2) % 3);
        m[r0][k0] * m[r1][k1] - m[r0][k1] * m[r1][k0]
    };
    let det = m[0][0] * c(0, 0) + m[0][1] * c(0, 1) + m[0][2] * c(0, 2);
    if det.abs() < 1e-12 {
        return None;
    }
    // The adjugate is the cofactors transposed.
    let mut out = [[0.0; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (k, v) in row.iter_mut().enumerate() {
            *v = c(k, r) / det;
        }
    }
    Some(out)
}

/// Multipliers scaled so the smallest is 1, as the camera's are kept.
fn least_one(m: [f64; 3]) -> [f64; 3] {
    let least = m[0].min(m[1]).min(m[2]);
    [m[0] / least, m[1] / least, m[2] / least]
}

/// The camera's channel multipliers that make a light of this temperature
/// and tint neutral, the smallest 1. `xyz_to_cam` is the camera's color
/// matrix. None if the camera would see the light as having no red, green
/// or blue at all (a broken matrix).
pub fn multipliers(xyz_to_cam: &Matrix, t: f64, tint: f64) -> Option<[f64; 3]> {
    let c = apply(xyz_to_cam, light_xyz(t, tint));
    if !c.iter().all(|v| *v > 1e-9) {
        return None;
    }
    Some(least_one([1.0 / c[0], 1.0 / c[1], 1.0 / c[2]]))
}

/// The temperature and tint whose light these multipliers make neutral:
/// the closest point on the locus (searched by mired, the scale on which
/// equal steps look equal), and the distance from it. Clamped to the
/// slider ranges. `cam_to_xyz` is the inverse of the color matrix.
pub fn temperature_of(cam_to_xyz: &Matrix, multipliers: [f64; 3]) -> Option<(f64, f64)> {
    if !multipliers.iter().all(|v| *v > 0.0) {
        return None;
    }
    let c = [
        1.0 / multipliers[0],
        1.0 / multipliers[1],
        1.0 / multipliers[2],
    ];
    let xyz = apply(cam_to_xyz, c);
    let sum = xyz[0] + xyz[1] + xyz[2];
    if !(sum > 0.0 && xyz[1] > 0.0) {
        return None;
    }
    let target = xy_to_uv(xyz[0] / sum, xyz[1] / sum);
    let dist = |mired: f64| {
        let (p, _) = locus_uv(1e6 / mired);
        let (du, dv) = (target.0 - p.0, target.1 - p.1);
        du * du + dv * dv
    };
    // A coarse scan, then golden-section narrowing around the best.
    let (lo, hi) = (1e6 / TEMPERATURE.1, 1e6 / TEMPERATURE.0);
    let steps = 200;
    let mut best = lo;
    for i in 0..=steps {
        let m = lo + (hi - lo) * i as f64 / steps as f64;
        if dist(m) < dist(best) {
            best = m;
        }
    }
    let span = (hi - lo) / steps as f64;
    let (mut a, mut b) = ((best - span).max(lo), (best + span).min(hi));
    let g = 0.618_033_988_749_894_8;
    for _ in 0..60 {
        let (m1, m2) = (b - g * (b - a), a + g * (b - a));
        if dist(m1) < dist(m2) {
            b = m2;
        } else {
            a = m1;
        }
    }
    let t = 1e6 / ((a + b) / 2.0);
    let (p, n) = locus_uv(t);
    let duv = (target.0 - p.0) * n.0 + (target.1 - p.1) * n.1;
    let tint = (-duv / TINT_STEP).clamp(TINT.0, TINT.1);
    Some((t.clamp(TEMPERATURE.0, TEMPERATURE.1), tint))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plausible camera matrix (XYZ to camera; an X100V's, from Adobe's
    /// tables, as rawler has it).
    const CAM: Matrix = [
        [1.3426, -0.6334, -0.1177],
        [-0.4244, 1.2136, 0.2371],
        [-0.0580, 0.1303, 0.5980],
    ];

    #[test]
    fn the_locus_is_where_it_should_be() {
        // D65 is 6504 K and slightly above the locus; the locus at 6500 K
        // is close to it.
        let (x, y) = locus_xy(6500.0);
        assert!(
            (x - 0.3135).abs() < 0.002 && (y - 0.3237).abs() < 0.003,
            "{x} {y}"
        );
        // Tungsten, about 2856 K: Illuminant A (0.4476, 0.4074).
        let (x, y) = locus_xy(2856.0);
        assert!(
            (x - 0.4476).abs() < 0.002 && (y - 0.4074).abs() < 0.002,
            "{x} {y}"
        );
    }

    #[test]
    fn temperature_and_tint_survive_the_round_trip() {
        let inv = invert(&CAM).unwrap();
        for (t, tint) in [
            (5500.0, 0.0),
            (3200.0, 10.0),
            (8000.0, -25.0),
            (2500.0, 40.0),
        ] {
            let m = multipliers(&CAM, t, tint).unwrap();
            let (t2, tint2) = temperature_of(&inv, m).unwrap();
            assert!((t2 - t).abs() / t < 0.002, "{t} -> {t2}");
            assert!((tint2 - tint).abs() < 0.2, "{tint} -> {tint2}");
        }
    }

    #[test]
    fn warmer_light_needs_more_blue_and_magenta_needs_more_green() {
        let a = multipliers(&CAM, 3000.0, 0.0).unwrap();
        let b = multipliers(&CAM, 7000.0, 0.0).unwrap();
        // Blue relative to red: a warm light has little blue to boost.
        assert!(a[2] / a[0] > b[2] / b[0]);
        let m = multipliers(&CAM, 5500.0, 50.0).unwrap();
        let g = multipliers(&CAM, 5500.0, -50.0).unwrap();
        assert!(m[1] / m[0] > g[1] / g[0]);
    }

    #[test]
    fn the_inverse_inverts() {
        let inv = invert(&CAM).unwrap();
        let v = apply(&inv, apply(&CAM, [0.3, 0.5, 0.2]));
        assert!((v[0] - 0.3).abs() < 1e-9 && (v[1] - 0.5).abs() < 1e-9);
        assert!(invert(&[[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 0.0, 1.0]]).is_none());
    }
}
