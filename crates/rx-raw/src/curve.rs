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
//! 4. **Highlights** (the raw setting, -100 to 100 from developing
//!    version 2): plus brightens the tones above the middle, minus darkens
//!    them, as every other setting. Down is recovery: most at about 83%
//!    and none at white, which steepens the curve just below white so
//!    detail there comes back. Up brightens most at about 75%, none at the
//!    middle or at white, crowding the bright tones toward white.
//! 5. **Shadows** (the raw setting, -100 to 100): the mirror below the
//!    middle. Up lifts, most at about 17% and none at black or the middle,
//!    opening up dark detail the raw holds; down deepens, most at about
//!    25%.
//!
//!    Each direction is as strong as it can be while the curve never
//!    turns back (brighter in, brighter out); stronger still would need
//!    a local method (a brightness map, as Local contrast uses), not a
//!    single curve.
//! 6. **Whites** (the raw setting, D-67): the top end moved, none at the
//!    middle and most at white, along `u^2`. Up, the brightest tones reach
//!    white sooner (they clip); down, white itself is held back to a light
//!    gray (at -100, about 75%).
//! 7. **Blacks** (the raw setting): the mirror at the bottom end. Down,
//!    the darkest tones reach black sooner (more depth); up, black is
//!    lifted to a faded gray (at 100, about 25%), the film look.
//! 8. **The curve** (the raw setting, D-67): points drawn in the Curves
//!    editor (`points.rs`), last, on the finished values, so it shapes
//!    what the sliders made.
//!
//! The curve is built once per render into a table and read with linear
//! interpolation, so a 26 MP picture costs 78 million table reads rather
//! than as many `pow` calls; the table is built with `math::pow`, so it is
//! the same on every machine.

use crate::math;
use crate::points::Points;
// Steps 4 to 7 live in rx-develop, where the Lighting step (D-78) runs
// the same four on any photo: one copy, so both agree.
use rx_develop::tone::{highlights, move_blacks, move_whites, shadows};

/// The look's fixed numbers. One set is photoRx's default; others exist
/// only to compare looks before one is chosen (`develop::Look`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Where the roll-off starts, in display-linear light (0 to 1).
    pub knee: f64,
    /// The S curve's strength (0 is none, below 1).
    pub contrast: f64,
    /// How deep black is, in display-linear light (0 is off): light well
    /// under this falls away to black, light well over it stays. It is
    /// where the picture's haze of stray light sits. `x^3 / (x^2 + d^2)`,
    /// which never reaches black before the light does, so dark detail is
    /// pressed together rather than cut off, as moving the black point
    /// would.
    pub depth: f64,
}

/// Entries in the table. Linear interpolation between 4097 points is
/// within a fraction of one 16-bit level of the curve itself.
const SIZE: usize = 4097;

/// The raw settings that shape the tone, each -1 to 1, plus brighter and
/// minus darker. All zero is the look alone.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tones {
    pub highlights: f64,
    pub shadows: f64,
    pub whites: f64,
    pub blacks: f64,
    /// The tone curve's points; none (or a diagonal) changes nothing.
    pub curve: Option<Points>,
}

/// A built curve for one render.
pub struct Curve {
    /// The linear value that maps to the last entry.
    top: f32,
    /// Output values, 0 to 1.
    table: Vec<f32>,
}

impl Curve {
    /// The curve for a picture whose sensor white sits at `white` (linear),
    /// shaped by the raw settings' `tones`.
    pub fn new(shape: Shape, white: f64, tones: Tones) -> Curve {
        let top = white.max(1e-6);
        let line = tones.curve.filter(|c| !c.is_identity()).map(|c| c.line());
        let table = (0..SIZE)
            .map(|i| {
                let x = top * i as f64 / (SIZE - 1) as f64;
                let e = tone(shape, white, tones, x);
                line.as_ref().map_or(e, |l| l.at(e)).clamp(0.0, 1.0) as f32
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

/// Step 0, `Shape::depth`: a soft black.
fn deepen(x: f64, depth: f64) -> f64 {
    if depth == 0.0 || x <= 0.0 {
        return x;
    }
    x * (x * x / (x * x + depth * depth))
}

/// The whole curve at one point (see the module comment).
fn tone(shape: Shape, white: f64, t: Tones, x: f64) -> f64 {
    let y = roll_off(deepen(x, shape.depth), white, shape.knee);
    let e = srgb(y);
    let c = shape.contrast;
    let e = e + c * e * (1.0 - e) * (2.0 * e - 1.0);
    let e = shadows(highlights(e, t.highlights), t.shadows);
    move_blacks(move_whites(e, t.whites), t.blacks).clamp(0.0, 1.0)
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

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPE: Shape = Shape {
        knee: 0.7,
        contrast: 0.3,
        depth: 0.0,
    };

    fn tones(highlights: f64, shadows: f64) -> Tones {
        Tones {
            highlights,
            shadows,
            ..Tones::default()
        }
    }

    fn ends(whites: f64, blacks: f64) -> Curve {
        Curve::new(
            SHAPE,
            2.0,
            Tones {
                whites,
                blacks,
                ..Tones::default()
            },
        )
    }

    #[test]
    fn whites_and_blacks_move_the_ends_and_leave_the_middle() {
        let plain = ends(0.0, 0.0);
        let mid = 0.18 * 2.0 / 2.0; // a mid gray, well inside both halves' edges
        // Down: white held back to about 75%; up: black lifted to about 25%.
        assert!((ends(-1.0, 0.0).at(2.0) - 0.75).abs() < 1e-3);
        assert!((ends(0.0, 1.0).at(0.0) - 0.25).abs() < 1e-3);
        // Up: the bright tones clip sooner; down: the dark ones go black sooner.
        assert_eq!(ends(1.0, 0.0).at(1.5), 1.0);
        assert!(plain.at(1.5) < 1.0);
        assert_eq!(ends(0.0, -1.0).at(0.002), 0.0);
        assert!(plain.at(0.002) > 0.0);
        // The ends only: the middle gray stays near where it was.
        let m = plain.at(mid as f32);
        assert!((ends(1.0, 1.0).at(mid as f32) - m).abs() < 0.03, "{m}");
        // And never turning back, at every extreme.
        for (w, b) in [(1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
            let c = ends(w, b);
            let mut last = -1.0;
            for i in 0..=2000 {
                let v = c.at(2.0 * i as f32 / 2000.0);
                assert!(v >= last, "whites {w}, blacks {b}, at {i}");
                last = v;
            }
        }
    }

    #[test]
    fn black_stays_black_and_the_sensor_s_white_is_white() {
        for white in [0.5, 1.0, 2.0, 4.0] {
            let c = Curve::new(SHAPE, white, tones(0.0, 0.0));
            assert_eq!(c.at(0.0), 0.0);
            // A darker picture's white stays grey, as exposure says.
            let expect = if white >= 1.0 {
                1.0
            } else {
                tone(SHAPE, white, Tones::default(), white) as f32
            };
            assert!((c.at(white as f32) - expect).abs() < 1e-4, "{white}");
            assert_eq!(white >= 1.0, expect == 1.0);
            assert_eq!(c.at(100.0), c.at(white as f32), "past white is white");
        }
    }

    #[test]
    fn depth_presses_the_darks_down_without_cutting_them_off() {
        let deep = Curve::new(
            Shape {
                depth: 0.015,
                ..SHAPE
            },
            2.0,
            Tones::default(),
        );
        let plain = Curve::new(SHAPE, 2.0, Tones::default());
        // Far darker in the shadows, the middle gray hardly moved.
        assert!(deep.at(0.006) < plain.at(0.006) * 0.5);
        assert!((deep.at(0.18) - plain.at(0.18)).abs() < 0.01);
        // Brighter in, brighter out, from the darkest step up: no floor.
        let mut last = 0.0;
        for i in 1..=4096 {
            let v = deep.at(2.0 * i as f32 / 4096.0);
            assert!(v > last || v == 1.0, "at {i}: {v} after {last}");
            last = v;
        }
    }

    #[test]
    fn never_turns_back() {
        for (white, h, s) in [
            (1.0, 0.0, 0.0),
            (2.8, 0.0, 0.0),
            (2.8, -1.0, 1.0),
            (2.8, 1.0, -1.0),
            (2.8, 1.0, 1.0),
            (2.8, -1.0, -1.0),
            (6.0, 0.5, -0.5),
        ] {
            let c = Curve::new(SHAPE, white, tones(h, s));
            let mut last = -1.0;
            for i in 0..=4000 {
                let v = c.at(white as f32 * i as f32 / 4000.0);
                assert!(
                    v >= last,
                    "white {white}, highlights {h}, shadows {s}, at {i}"
                );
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
    fn highlights_move_the_bright_tones_only_minus_down_plus_up() {
        let plain = Curve::new(SHAPE, 2.0, tones(0.0, 0.0));
        for (h, darker) in [(-1.0, true), (1.0, false)] {
            let c = Curve::new(SHAPE, 2.0, tones(h, 0.0));
            assert_eq!(plain.at(0.05), c.at(0.05), "shadows untouched");
            // Linear 0.5 is about 76% here, where both directions are strong.
            let moved = c.at(0.5) - plain.at(0.5);
            assert!(
                if darker { moved < -0.05 } else { moved > 0.05 },
                "{h}: {moved}"
            );
            assert_eq!(plain.at(2.0), c.at(2.0), "white stays white");
        }
    }

    #[test]
    fn shadows_move_the_dark_tones_and_leave_black_and_the_middle() {
        let plain = Curve::new(SHAPE, 2.0, tones(0.0, 0.0));
        let dark = 0.02;
        for (s, lighter) in [(1.0, true), (-1.0, false)] {
            let c = Curve::new(SHAPE, 2.0, tones(0.0, s));
            assert_eq!(c.at(0.0), 0.0);
            let moved = c.at(dark) - plain.at(dark);
            assert!(
                if lighter { moved > 0.05 } else { moved < -0.03 },
                "{s}: {moved}"
            );
            assert_eq!(shadows(0.5, s), 0.5);
        }
    }
}
