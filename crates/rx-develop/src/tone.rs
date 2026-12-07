//! Highlights, shadows, white and black point: four bends of a tone
//! curve on display values (0 black to 1 white, after the sRGB curve).
//!
//! They were written for the raw developer (rx-raw's tone curve, steps 4
//! to 7) and live here so the **Lighting** step (photoRx D-78) runs the
//! very same math on any photo, a JPEG included: a raw looks the same
//! whichever of the two you use. Each takes a strength from -1 to 1, plus
//! brighter and minus darker, and leaves the curve rising everywhere
//! (brighter in, brighter out), which the tests below hold to.

use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static LIGHTING: ToolInfo = ToolInfo {
    id: "lighting",
    version: 1,
    name: "Lighting",
    group: "light",
    summary: "Bring back or lift the highlights and shadows, and set the white and black point.",
    details: "The same four as the Raw toolbox's, so a raw looks the same with either. Highlights \
              and shadows bend the tones above and below the middle and leave black, white and \
              the middle alone; white and black point move the ends themselves. Each works on \
              red, green and blue alike, as a curve does.",
    params: &[
        ParamInfo {
            name: "highlights",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "the bright tones: down brings detail back, up brightens them",
        },
        ParamInfo {
            name: "shadows",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "the dark tones: up opens them, down deepens them",
        },
        ParamInfo {
            name: "whites",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "up clips the brightest tones sooner, down holds white back",
        },
        ParamInfo {
            name: "blacks",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "down deepens the darkest tones, up fades black to gray",
        },
    ],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// The step's four strengths, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lighting {
    pub highlights: f64,
    pub shadows: f64,
    pub whites: f64,
    pub blacks: f64,
}

/// The step from its settings (-100 to 100 each).
pub(crate) fn lighting(highlights: f64, shadows: f64, whites: f64, blacks: f64) -> Prepared {
    Prepared::Lighting(Lighting {
        highlights: highlights / 100.0,
        shadows: shadows / 100.0,
        whites: whites / 100.0,
        blacks: blacks / 100.0,
    })
}

impl Lighting {
    /// The bends in the raw developer's order: highlights, shadows, then
    /// the ends.
    pub fn at(&self, e: f64) -> f64 {
        let e = shadows(highlights(e, self.highlights), self.shadows);
        move_blacks(move_whites(e, self.whites), self.blacks).clamp(0.0, 1.0)
    }

    pub fn is_identity(&self) -> bool {
        self.highlights == 0.0 && self.shadows == 0.0 && self.whites == 0.0 && self.blacks == 0.0
    }

    /// One table for the picture's depth, read for every sample: 256
    /// entries at 8 bits, 65,536 at 16.
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        let max = S::MAX as f64;
        let table: Vec<S> = (0..=S::MAX)
            .map(|i| S::put64(self.at(i as f64 / max) * max))
            .collect();
        for v in rgb.iter_mut() {
            *v = table[v.index()];
        }
    }
}

// ---- The four bends (moved from rx-raw's curve.rs) ----

/// How far white and black point move the end they work on, at full
/// strength.
const END_REACH: f64 = 0.25;

/// How strong recovery and lifting are at full: `A` below. The slope stays
/// positive while `A < 1.5`.
const OPEN: f64 = 1.2;
/// How strong brightening the highlights and deepening the shadows are at
/// full: `B` below. The slope stays positive while `B < 2.6`.
const CROWD: f64 = 2.4;

/// Step 4, `u` running 0 to 1 from the middle to white. Down (recovery,
/// version 1's Highlights): `e + A h u^2 (1 - u)`, at most about 0.18
/// taken at 83%. Up: `e + B h u^2 (1 - u)^2`, flat where it meets the
/// middle and white, at most about 0.15 added at 75%.
pub fn highlights(e: f64, h: f64) -> f64 {
    if h == 0.0 || e <= 0.5 {
        return e;
    }
    let u = ((e - 0.5) * 2.0).min(1.0);
    if h < 0.0 {
        e + OPEN * h * u * u * (1.0 - u)
    } else {
        e + CROWD * h * u * u * (1.0 - u) * (1.0 - u)
    }
}

/// Step 5, `u` running 0 to 1 from black to the middle: highlights'
/// mirror. Up (version 1's Shadows): `e + A s u (1 - u)^2`, at most about
/// 0.18 added at 17%. Down: `e + B s u^2 (1 - u)^2`, at most about 0.15
/// taken at 25%.
pub fn shadows(e: f64, s: f64) -> f64 {
    if s == 0.0 || e >= 0.5 || e <= 0.0 {
        return e;
    }
    let u = e * 2.0;
    if s > 0.0 {
        e + OPEN * s * u * (1.0 - u) * (1.0 - u)
    } else {
        e + CROWD * s * u * u * (1.0 - u) * (1.0 - u)
    }
}

/// Step 6: `e + R w u^2` above the middle, `u` running 0 to 1 from the
/// middle to white. Its slope, `1 + 4 R w u`, stays at or above 0 for
/// `w >= -1`, so the curve never turns back; at `w = -1` it is flat just
/// at white.
pub fn move_whites(e: f64, w: f64) -> f64 {
    if w == 0.0 || e <= 0.5 {
        return e;
    }
    let u = ((e - 0.5) * 2.0).min(1.0);
    e + END_REACH * w * u * u
}

/// Step 7: `e + R b u^2` below the middle, `u` running 1 at black to 0 at
/// the middle: whites' mirror, with the same slope argument for `b <= 1`.
pub fn move_blacks(e: f64, b: f64) -> f64 {
    if b == 0.0 || e >= 0.5 {
        return e;
    }
    let u = (1.0 - e * 2.0).min(1.0);
    e + END_REACH * b * u * u
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_keeps_the_curve_rising_and_the_ends_in_range() {
        for s in [-1.0, -0.5, 0.5, 1.0] {
            for l in [
                Lighting {
                    highlights: s,
                    shadows: 0.0,
                    whites: 0.0,
                    blacks: 0.0,
                },
                Lighting {
                    highlights: 0.0,
                    shadows: s,
                    whites: 0.0,
                    blacks: 0.0,
                },
                Lighting {
                    highlights: 0.0,
                    shadows: 0.0,
                    whites: s,
                    blacks: 0.0,
                },
                Lighting {
                    highlights: 0.0,
                    shadows: 0.0,
                    whites: 0.0,
                    blacks: s,
                },
                Lighting {
                    highlights: s,
                    shadows: -s,
                    whites: s,
                    blacks: -s,
                },
            ] {
                let mut last = -1.0;
                for i in 0..=1000 {
                    let v = l.at(i as f64 / 1000.0);
                    assert!(v >= last && (0.0..=1.0).contains(&v), "{l:?} at {i}");
                    last = v;
                }
            }
        }
    }

    #[test]
    fn highlights_and_shadows_keep_black_white_and_the_middle() {
        let l = Lighting {
            highlights: -0.6,
            shadows: 0.6,
            whites: 0.0,
            blacks: 0.0,
        };
        assert_eq!(l.at(0.0), 0.0);
        assert_eq!(l.at(0.5), 0.5);
        assert!((l.at(1.0) - 1.0).abs() < 1e-12);
        assert!(l.at(0.83) < 0.83, "recovery darkens the bright tones");
        assert!(l.at(0.17) > 0.17, "lifting opens the dark tones");
    }

    #[test]
    fn the_step_changes_nothing_at_zero_and_runs_at_both_depths() {
        let mut p = crate::prepare("lighting", &Default::default()).unwrap();
        assert!(p.is_identity());
        let mut px: Vec<u16> = vec![0, 30_000, 65_535];
        p.apply(&mut px, 1, 1, 1.0);
        assert_eq!(px, [0, 30_000, 65_535]);
        let given = [("blacks".to_string(), "100".to_string())].into();
        p = crate::prepare("lighting", &given).unwrap();
        let mut px: Vec<u8> = vec![0, 128, 255];
        p.apply(&mut px, 1, 1, 1.0);
        assert!(px[0] > 50, "black faded to gray: {px:?}");
        assert_eq!(px[2], 255);
    }
}
