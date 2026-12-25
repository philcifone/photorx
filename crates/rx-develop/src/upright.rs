//! Guided upright (photoRx 0.13.0, `docs/briefs/export-and-corrections.md`):
//! from lines drawn along edges that should be vertical or horizontal,
//! the turn and the two tilts of the frame that make them so.
//!
//! The frame's matrix comes from the caller (`matrix`), so the answer is
//! worked out against exactly the warp that will render. The search is
//! Nelder-Mead (the "downhill simplex"): three numbers, a smooth cost, no
//! derivatives needed. Each line costs its angle off vertical or
//! horizontal, squared, in degrees; a faint pull towards where the dials
//! were settles what the lines leave open.
//!
//! Lines of one kind never need the other kind's tilt: vertical lines alone
//! leave the sideways tilt as it is, horizontal ones the up-down tilt. Left
//! free, it makes up what a dial at its end cannot do, and skews the photo.

use crate::geometry::Mat;

/// A line as two points, `(x1, y1, x2, y2)`.
pub type Line = (f64, f64, f64, f64);

/// The frame's settings, as the dials show them: the turn in degrees
/// (-45 to 45), the tilts in percent (-100 to 100).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub angle: f64,
    pub vertical: f64,
    pub horizontal: f64,
}

impl Frame {
    fn to_array(self) -> [f64; 3] {
        [self.angle, self.vertical, self.horizontal]
    }

    fn from_array(v: [f64; 3]) -> Frame {
        Frame {
            angle: v[0],
            vertical: v[1],
            horizontal: v[2],
        }
    }
}

/// The settings' ranges.
const LIMITS: [f64; 3] = [45.0, 100.0, 100.0];

/// Where `m` takes `(x, y)`; None at infinity.
fn map(m: &Mat, x: f64, y: f64) -> Option<(f64, f64)> {
    let w = m[2][0] * x + m[2][1] * y + m[2][2];
    (w.abs() > 1e-12).then(|| {
        (
            (m[0][0] * x + m[0][1] * y + m[0][2]) / w,
            (m[1][0] * x + m[1][1] * y + m[1][2]) / w,
        )
    })
}

/// How far a segment is from vertical (or horizontal), in degrees.
fn off(d: (f64, f64), vertical: bool) -> f64 {
    let (across, along) = if vertical { (d.0, d.1) } else { (d.1, d.0) };
    // atan of across over along reads the same whichever way the line was
    // drawn; a point (0 / 0) costs nothing.
    let t = (across / along).atan().to_degrees();
    if t.is_nan() { 0.0 } else { t }
}

/// The frame that makes `lines` vertical or horizontal.
///
/// - `lines` are in the photo's pixels (before the frame), each marked
///   vertical (true) or horizontal (false).
/// - `matrix(frame)` is the frame's matrix from photo pixels to result
///   pixels, None when it has none.
/// - `from` is where the dials are now: the search starts there, and what
///   the lines leave open stays there.
pub fn upright(
    lines: &[(Line, bool)],
    matrix: impl Fn(Frame) -> Option<Mat>,
    from: Frame,
) -> Frame {
    if lines.is_empty() {
        return from;
    }
    let start = from.to_array();
    let has = |kind: bool| lines.iter().any(|&(_, vertical)| vertical == kind);
    let free = [true, has(true), has(false)];
    let held = |v: [f64; 3]| [0, 1, 2].map(|i| if free[i] { v[i] } else { start[i] });
    let cost = |v: [f64; 3]| -> f64 {
        let v = held(v);
        // Outside the dials' ranges: no.
        if v.iter().zip(LIMITS).any(|(x, l)| x.abs() > l) {
            return f64::INFINITY;
        }
        let Some(m) = matrix(Frame::from_array(v)) else {
            return f64::INFINITY;
        };
        let mut sum = 0.0;
        for &((x1, y1, x2, y2), vertical) in lines {
            let (Some(a), Some(b)) = (map(&m, x1, y1), map(&m, x2, y2)) else {
                return f64::INFINITY;
            };
            sum += off((b.0 - a.0, b.1 - a.1), vertical).powi(2);
        }
        // The faint pull to where the dials were, per a share of the range.
        let pull: f64 = (0..3)
            .map(|i| ((v[i] - start[i]) / LIMITS[i]).powi(2))
            .sum();
        sum + 1e-3 * pull
    };
    let best = held(nelder_mead(cost, start, [2.0, 8.0, 8.0], 400));
    // To the dials' steps: a tenth of a degree, whole percents.
    Frame {
        angle: (best[0] * 10.0).round() / 10.0,
        vertical: best[1].round(),
        horizontal: best[2].round(),
    }
}

/// Minimise `f` from `start`, the first simplex `step` away along each
/// axis, for at most `iterations` steps (the standard reflect, expand,
/// contract, shrink rules).
fn nelder_mead(
    f: impl Fn([f64; 3]) -> f64,
    start: [f64; 3],
    step: [f64; 3],
    iterations: usize,
) -> [f64; 3] {
    let mut pts: Vec<([f64; 3], f64)> = (0..4)
        .map(|i| {
            let mut p = start;
            if i > 0 {
                p[i - 1] += step[i - 1];
            }
            (p, f(p))
        })
        .collect();
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    for _ in 0..iterations {
        pts.sort_by(|a, b| a.1.total_cmp(&b.1));
        if (pts[3].1 - pts[0].1).abs() < 1e-10 && pts[0].1.is_finite() {
            break;
        }
        let centroid = [0, 1, 2].map(|k| (pts[0].0[k] + pts[1].0[k] + pts[2].0[k]) / 3.0);
        let worst = pts[3];
        let reflected = lerp(centroid, worst.0, -1.0);
        let fr = f(reflected);
        if fr < pts[0].1 {
            let expanded = lerp(centroid, worst.0, -2.0);
            let fe = f(expanded);
            pts[3] = if fe < fr {
                (expanded, fe)
            } else {
                (reflected, fr)
            };
        } else if fr < pts[2].1 {
            pts[3] = (reflected, fr);
        } else {
            let contracted = lerp(centroid, worst.0, 0.5);
            let fc = f(contracted);
            if fc < worst.1 {
                pts[3] = (contracted, fc);
            } else {
                let best = pts[0].0;
                for p in pts.iter_mut().skip(1) {
                    p.0 = lerp(best, p.0, 0.5);
                    p.1 = f(p.0);
                }
            }
        }
    }
    pts.sort_by(|a, b| a.1.total_cmp(&b.1));
    pts[0].0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Warp, invert};

    const W: usize = 3000;
    const H: usize = 2000;

    /// One warp with the frame's settings (as the tools take them).
    fn matrix(f: Frame) -> Option<Mat> {
        let w = Warp {
            angle: f.angle,
            vertical: f.vertical / 100.0,
            horizontal: f.horizontal / 100.0,
        };
        invert(&w.sampling(W, H))
    }

    /// Lines that are vertical (or horizontal) in the result of `truth`,
    /// as they lie in the photo.
    fn lines_for(truth: Frame, vertical: &[f64], horizontal: &[f64]) -> Vec<(Line, bool)> {
        let back = Warp {
            angle: truth.angle,
            vertical: truth.vertical / 100.0,
            horizontal: truth.horizontal / 100.0,
        }
        .sampling(W, H);
        let to_photo = |x: f64, y: f64| map(&back, x, y).unwrap();
        let mut out = Vec::new();
        for &x in vertical {
            let (a, b) = (to_photo(x, 300.0), to_photo(x, 1700.0));
            out.push(((a.0, a.1, b.0, b.1), true));
        }
        for &y in horizontal {
            let (a, b) = (to_photo(400.0, y), to_photo(2600.0, y));
            out.push(((a.0, a.1, b.0, b.1), false));
        }
        out
    }

    const LEVEL: Frame = Frame {
        angle: 0.0,
        vertical: 0.0,
        horizontal: 0.0,
    };

    #[test]
    fn lines_of_one_kind_leave_the_other_tilt_alone() {
        // Walls that lean more than the strongest tilt can stand up, off to
        // one side: the sideways tilt does not make up the rest.
        for lean in [150.0, 300.0, 700.0] {
            let walls = [
                ((900.0 + lean, 300.0, 900.0, 1700.0), true),
                ((2700.0 - lean, 300.0, 2700.0, 1700.0), true),
            ];
            let from = Frame {
                horizontal: 12.0,
                ..LEVEL
            };
            let f = upright(&walls, matrix, from);
            assert_eq!(f.horizontal, 12.0, "{lean}: {f:?}");
            assert!(f.vertical > 50.0, "{lean}: {f:?}");
            // The same lying down: floors and roofs that run together.
            let floors = [
                ((400.0, 500.0 + lean, 2600.0, 500.0), false),
                ((400.0, 1700.0 - lean, 2600.0, 1700.0), false),
            ];
            let from = Frame {
                vertical: -7.0,
                ..LEVEL
            };
            let f = upright(&floors, matrix, from);
            assert_eq!(f.vertical, -7.0, "{lean}: {f:?}");
        }
    }

    #[test]
    fn two_verticals_find_the_turn_and_the_tilt() {
        let truth = Frame {
            angle: 3.0,
            vertical: 20.0,
            horizontal: 0.0,
        };
        let found = upright(&lines_for(truth, &[500.0, 2500.0], &[]), matrix, LEVEL);
        assert!((found.angle - 3.0).abs() <= 0.2, "{found:?}");
        assert!((found.vertical - 20.0).abs() <= 1.0, "{found:?}");
        assert!(found.horizontal.abs() <= 1.0, "{found:?}");
    }

    #[test]
    fn verticals_and_horizontals_find_all_three() {
        let truth = Frame {
            angle: -2.0,
            vertical: -15.0,
            horizontal: 25.0,
        };
        let found = upright(
            &lines_for(truth, &[600.0, 2400.0], &[400.0, 1600.0]),
            matrix,
            LEVEL,
        );
        assert!((found.angle + 2.0).abs() <= 0.3, "{found:?}");
        assert!((found.vertical + 15.0).abs() <= 2.0, "{found:?}");
        assert!((found.horizontal - 25.0).abs() <= 2.0, "{found:?}");
    }

    #[test]
    fn no_lines_leave_the_dials() {
        let from = Frame {
            angle: 1.5,
            vertical: 10.0,
            horizontal: -5.0,
        };
        assert_eq!(upright(&[], matrix, from), from);
    }
}
