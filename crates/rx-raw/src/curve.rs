//! The tone curve: linear light in, a finished sRGB value out (D-60, "a
//! neutral curve of photoRx's own with a highlight roll-off").
//!
//! In order, for each channel:
//!
//! 1. **Roll-off.** Linear light runs from black to the sensor's white,
//!    which after exposure sits at `white` (above 1 when the picture is
//!    brightened). Below the knee nothing changes; above it the rest of
//!    the range is bent smoothly into what is left below display white,
//!    so the sensor's brightest detail ends exactly at white instead of
//!    being cut off. The bend `u (1 + a) / (1 + a u)` meets the straight
//!    part with the same slope, so there is no visible edge.
//! 2. **The sRGB curve**, the standard encoding for screens.
//! 3. **Contrast**, a gentle S around the middle, `e + c e (1 - e)(2e - 1)`,
//!    which keeps black and white where they are and is monotonic for any
//!    `c` below 1.
//! 4. **Highlights** (the raw setting): tones above the middle pulled down,
//!    most at about 83% brightness and none at white, which steepens the
//!    curve just below white so detail there comes back.
//! 5. **Shadows** (the raw setting): the mirror of highlights, tones
//!    below the middle lifted, most at about 17% brightness and none at
//!    black or the middle, opening up dark detail the raw holds.
//!
//! The curve is built once per render into a table and read with linear
//! interpolation, so a 26 MP picture costs 78 million table reads rather
//! than as many `pow` calls; the table is built with `math::pow`, so it is
//! the same on every machine.

use crate::math;

/// The look's fixed numbers. One set is photoRx's default; others exist
/// only to compare looks before one is chosen (`develop::Look`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Where the roll-off starts, in display-linear light (0 to 1).
    pub knee: f64,
    /// The S curve's strength (0 is none, below 1).
    pub contrast: f64,
}

/// Entries in the table. Linear interpolation between 4097 points is
/// within a fraction of one 16-bit level of the curve itself.
const SIZE: usize = 4097;

/// A built curve for one render.
pub struct Curve {
    /// The linear value that maps to the last entry.
    top: f32,
    /// Output values, 0 to 1.
    table: Vec<f32>,
}

impl Curve {
    /// The curve for a picture whose sensor white sits at `white` (linear),
    /// with `highlights` and `shadows` from 0 to 1.
    pub fn new(shape: Shape, white: f64, highlights: f64, shadows: f64) -> Curve {
        let top = white.max(1e-6);
        let table = (0..SIZE)
            .map(|i| {
                let x = top * i as f64 / (SIZE - 1) as f64;
                tone(shape, white, highlights, shadows, x) as f32
            })
            .collect();
        Curve {
            top: top as f32,
            table,
        }
    }

    /// The finished value (0 to 1) for linear light `x`; anything past the
    /// sensor's white is white.
    #[inline]
    pub fn at(&self, x: f32) -> f32 {
        let t = (x / self.top).clamp(0.0, 1.0) * (SIZE - 1) as f32;
        let i = (t as usize).min(SIZE - 2);
        let f = t - i as f32;
        self.table[i] + (self.table[i + 1] - self.table[i]) * f
    }
}

/// The whole curve at one point (see the module comment).
fn tone(shape: Shape, white: f64, highlights: f64, shadows: f64, x: f64) -> f64 {
    let y = roll_off(x, white, shape.knee);
    let e = srgb(y);
    let c = shape.contrast;
    let e = e + c * e * (1.0 - e) * (2.0 * e - 1.0);
    lift_shadows(pull_highlights(e, highlights), shadows).clamp(0.0, 1.0)
}

/// Step 1. `white` maps to 1 when it is above 1; a darker picture (white
/// below 1) is left straight, its white staying grey as exposure says.
fn roll_off(x: f64, white: f64, knee: f64) -> f64 {
    if white <= 1.0 || x <= knee {
        return x.min(1.0);
    }
    let u = ((x - knee) / (white - knee)).min(1.0);
    // Slope at the knee: (1 + a) (1 - knee) / (white - knee) = 1.
    let a = (white - knee) / (1.0 - knee) - 1.0;
    knee + (1.0 - knee) * u * (1.0 + a) / (1.0 + a * u)
}

/// Step 2, the sRGB transfer function (IEC 61966-2-1).
fn srgb(y: f64) -> f64 {
    if y <= 0.003_130_8 {
        12.92 * y
    } else {
        1.055 * math::pow(y, 1.0 / 2.4) - 0.055
    }
}

/// Step 4: `e - A u^2 (1 - u)` above the middle, `u` running 0 to 1 from
/// the middle to white. Its slope stays positive while `A <= 1.5`, so the
/// curve never turns back; at `highlights = 1` the most it takes is about
/// 0.18 at 83%.
fn pull_highlights(e: f64, highlights: f64) -> f64 {
    if highlights <= 0.0 || e <= 0.5 {
        return e;
    }
    let u = ((e - 0.5) * 2.0).min(1.0);
    e - 1.2 * highlights * u * u * (1.0 - u)
}

/// Step 5: `e + A u (1 - u)^2` below the middle, `u` running 0 to 1 from
/// black to the middle: highlights' mirror. Its slope stays positive while
/// `A < 1.5`; at `shadows = 1` the most it adds is about 0.18 at 17%.
fn lift_shadows(e: f64, shadows: f64) -> f64 {
    if shadows <= 0.0 || e >= 0.5 || e <= 0.0 {
        return e;
    }
    let u = e * 2.0;
    e + 1.2 * shadows * u * (1.0 - u) * (1.0 - u)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: Shape = Shape {
        knee: 0.7,
        contrast: 0.3,
    };

    #[test]
    fn black_stays_black_and_the_sensor_s_white_is_white() {
        for white in [0.5, 1.0, 2.0, 4.0] {
            let c = Curve::new(SHAPE, white, 0.0, 0.0);
            assert_eq!(c.at(0.0), 0.0);
            // A darker picture's white stays grey, as exposure says.
            let expect = if white >= 1.0 {
                1.0
            } else {
                tone(SHAPE, white, 0.0, 0.0, white) as f32
            };
            assert!((c.at(white as f32) - expect).abs() < 1e-4, "{white}");
            assert_eq!(white >= 1.0, expect == 1.0);
            assert_eq!(c.at(100.0), c.at(white as f32), "past white is white");
        }
    }

    #[test]
    fn never_turns_back() {
        for (white, h) in [(1.0, 0.0), (2.8, 0.0), (2.8, 1.0), (6.0, 0.5)] {
            let c = Curve::new(SHAPE, white, h, 0.0);
            let mut last = -1.0;
            for i in 0..=2000 {
                let v = c.at(white as f32 * i as f32 / 2000.0);
                assert!(v >= last, "white {white}, highlights {h}, at {i}");
                last = v;
            }
        }
    }

    #[test]
    fn the_roll_off_meets_the_straight_part_smoothly() {
        let (k, w, d) = (0.7, 3.0, 1e-6);
        let below = (roll_off(k, w, k) - roll_off(k - d, w, k)) / d;
        let above = (roll_off(k + d, w, k) - roll_off(k, w, k)) / d;
        assert!((below - above).abs() < 1e-3, "{below} {above}");
        assert!((roll_off(w, w, k) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn highlights_darken_the_bright_tones_only() {
        let (plain, pulled) = (
            Curve::new(SHAPE, 2.0, 0.0, 0.0),
            Curve::new(SHAPE, 2.0, 1.0, 0.0),
        );
        assert_eq!(plain.at(0.05), pulled.at(0.05), "shadows untouched");
        assert!(pulled.at(1.0) < plain.at(1.0) - 0.05);
        assert_eq!(plain.at(2.0), pulled.at(2.0), "white stays white");
    }

    #[test]
    fn shadows_lift_the_dark_tones_and_leave_black_and_the_middle() {
        let (plain, lifted) = (
            Curve::new(SHAPE, 2.0, 0.0, 0.0),
            Curve::new(SHAPE, 2.0, 0.0, 1.0),
        );
        assert_eq!(lifted.at(0.0), 0.0);
        let dark = 0.02;
        assert!(lifted.at(dark) > plain.at(dark) + 0.05);
        // Never turns back: brighter in, brighter out.
        let mut last = -1.0;
        for i in 0..=2000 {
            let v = lifted.at(i as f32 / 1000.0);
            assert!(v >= last, "at {i}");
            last = v;
        }
        assert_eq!(lift_shadows(0.5, 1.0), 0.5);
    }
}
