//! Vibrance and Saturation (D-67; Phil, 2026-12-05, option C): the same
//! engine as a step for any photo and in the Raw bar, where rx-raw runs it
//! in linear light before its tone curve.
//!
//! Both work in OKLab, so lightness and hue stay put and only colorfulness
//! (chroma) moves.
//!
//! - **Saturation** scales every color's chroma by the same factor: up to
//!   twice at 100, none at -100 (black and white).
//! - **Vibrance** scales muted colors most and leaves strong ones nearly
//!   alone (the boost falls to nothing at a chroma of `STRONG`), and it
//!   holds skin hues back (oranges, about 30 to 90 degrees of OKLCh hue),
//!   so faces do not go orange. Minus mutes the muted colors first.
//!
//! **Out of range.** A color pushed past what the picture can hold (a
//! channel below 0, or above white when there is one) is eased back along
//! its own chroma until it fits, rather than clipped channel by channel,
//! which would shift its hue. A color already out of range is left out of
//! range by no more than it was.

use crate::hue::{linear_srgb, oklab, to_srgb};
use crate::light::to_linear;
use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static VIBRANCE: ToolInfo = ToolInfo {
    id: "vibrance",
    version: 1,
    name: "Vibrance",
    group: "color",
    summary: "More or less color, muted colors first.",
    details: "Vibrance boosts muted colors most and leaves strong ones nearly alone, and holds \
              skin tones back, so it looks natural; minus mutes the muted colors first. \
              Saturation moves every color alike: up to twice as colorful, or at -100 black \
              and white. Lightness and hue stay put. Raws have the same two in the Raw bar.",
    params: &[
        ParamInfo {
            name: "vibrance",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "more color in muted colors, sparing strong colors and skin; minus mutes them",
        },
        ParamInfo {
            name: "saturation",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "more or less color everywhere alike; -100 is black and white",
        },
    ],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// The chroma from which Vibrance no longer boosts (OKLab; sRGB's most
/// colorful reds and blues reach about 0.25 to 0.3).
const STRONG: f32 = 0.2;
/// The most Vibrance multiplies a gray-ish color's chroma by, at 100.
const VIBRANCE_MOST: f32 = 2.0;
/// How much of Vibrance skin hues keep, at the middle of their range.
const SKIN_KEEP: f32 = 0.4;
/// Skin hues in OKLCh degrees: the middle and how far either side.
const SKIN_HUE: f32 = 60.0;
const SKIN_HALF: f32 = 30.0;

/// Vibrance and Saturation, ready to run on linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vibrance {
    /// -1 to 1 each.
    vibrance: f32,
    saturation: f32,
}

impl Vibrance {
    /// From the settings, -100 to 100 each; None when both are 0.
    pub fn new(vibrance: f64, saturation: f64) -> Option<Vibrance> {
        (vibrance != 0.0 || saturation != 0.0).then_some(Vibrance {
            vibrance: (vibrance / 100.0).clamp(-1.0, 1.0) as f32,
            saturation: (saturation / 100.0).clamp(-1.0, 1.0) as f32,
        })
    }

    /// The factor on a color's chroma `c` at OKLCh hue `deg`.
    fn factor(&self, c: f32, deg: f32) -> f32 {
        let sat = 1.0 + self.saturation;
        // How muted: 1 for gray, 0 from STRONG on, eased.
        let muted = (1.0 - c / STRONG).clamp(0.0, 1.0);
        let muted = muted * muted;
        let v = if self.vibrance > 0.0 {
            // Skin hues keep less of a boost, most at their middle.
            let off = ((deg - SKIN_HUE + 180.0).rem_euclid(360.0) - 180.0).abs();
            let skin = (1.0 - off / SKIN_HALF).clamp(0.0, 1.0);
            let skin = skin * skin * (3.0 - 2.0 * skin);
            1.0 + self.vibrance * (VIBRANCE_MOST - 1.0) * muted * (1.0 - skin * (1.0 - SKIN_KEEP))
        } else {
            1.0 + self.vibrance * muted
        };
        sat * v
    }

    /// One pixel in linear light. `ceiling` is white where the picture
    /// has one (a finished picture, 1), none before a tone curve, where
    /// values past 1 are highlights still to be rolled off.
    pub fn pixel(&self, rgb: [f32; 3], ceiling: Option<f32>) -> [f32; 3] {
        let [l, a, b] = oklab(rgb);
        let c = a.hypot(b);
        if c < 1e-7 {
            return rgb;
        }
        let deg = b.atan2(a).to_degrees().rem_euclid(360.0);
        let k = self.factor(c, deg);
        if k == 1.0 {
            return rgb;
        }
        let at = |k: f32| linear_srgb([l, a * k, b * k]);
        let out = at(k);
        // What may not be crossed: the lower of 0 and the color's own
        // lowest channel, and the higher of the ceiling and its highest.
        let floor = rgb.iter().copied().fold(0.0f32, f32::min);
        let top = ceiling.map(|t| rgb.iter().copied().fold(t, f32::max));
        let fits = |v: [f32; 3]| {
            v.iter().all(|&x| x >= floor - 1e-6)
                && top.is_none_or(|t| v.iter().all(|&x| x <= t + 1e-6))
        };
        if k < 1.0 || fits(out) {
            return out;
        }
        // Eased back: the largest factor between 1 and k that fits, by
        // halving the interval (eight times is well under a level).
        let (mut lo, mut hi) = (1.0f32, k);
        for _ in 0..8 {
            let mid = (lo + hi) * 0.5;
            if fits(at(mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        at(lo)
    }

    /// Run it on a finished RGB picture: values as stored are sRGB.
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        let max = S::MAX as f32;
        let linear: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
            .collect();
        crate::bands(rgb, |band| {
            for px in band.chunks_exact_mut(3) {
                let lin = [
                    linear[px[0].index()],
                    linear[px[1].index()],
                    linear[px[2].index()],
                ];
                let out = self.pixel(lin, Some(1.0));
                for (v, o) in px.iter_mut().zip(out) {
                    *v = S::put(to_srgb(o.clamp(0.0, 1.0)) * max);
                }
            }
        });
    }
}

/// The Vibrance step, ready to run (None changes nothing).
pub(crate) fn vibrance(vibrance: f64, saturation: f64) -> Prepared {
    Prepared::Vibrance(Vibrance::new(vibrance, saturation))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chroma(rgb: [f32; 3]) -> f32 {
        let [_, a, b] = oklab(rgb);
        a.hypot(b)
    }

    fn hue(rgb: [f32; 3]) -> f32 {
        let [_, a, b] = oklab(rgb);
        b.atan2(a).to_degrees()
    }

    // A muted blue, a strong red, a skin tone and a gray, in linear light.
    const MUTED: [f32; 3] = [0.18, 0.2, 0.26];
    const STRONG_RED: [f32; 3] = [0.8, 0.02, 0.02];
    const SKIN: [f32; 3] = [0.55, 0.32, 0.22];
    const GRAY: [f32; 3] = [0.3, 0.3, 0.3];

    #[test]
    fn vibrance_lifts_muted_colors_more_than_strong_ones_and_spares_skin() {
        let v = Vibrance::new(100.0, 0.0).unwrap();
        let gain = |rgb| chroma(v.pixel(rgb, Some(1.0))) / chroma(rgb);
        assert!(gain(MUTED) > 1.5, "muted {}", gain(MUTED));
        assert!(gain(STRONG_RED) < 1.05, "strong {}", gain(STRONG_RED));
        // A blue of the skin tone's chroma gets more than the skin tone.
        let skin_chroma = chroma(SKIN);
        let [l, _, _] = oklab(SKIN);
        let blue = linear_srgb([l, -0.3 * skin_chroma, -0.954 * skin_chroma]);
        assert!(
            gain(SKIN) < gain(blue) - 0.15,
            "skin {} blue {}",
            gain(SKIN),
            gain(blue)
        );
    }

    #[test]
    fn hue_and_lightness_hold() {
        let v = Vibrance::new(60.0, 40.0).unwrap();
        for c in [MUTED, SKIN] {
            let out = v.pixel(c, Some(1.0));
            assert!((hue(out) - hue(c)).abs() < 0.5, "{c:?}");
            assert!((oklab(out)[0] - oklab(c)[0]).abs() < 1e-3);
        }
        // Grays have no color to change.
        assert_eq!(v.pixel(GRAY, Some(1.0)), GRAY);
    }

    #[test]
    fn saturation_minus_100_is_black_and_white() {
        let v = Vibrance::new(0.0, -100.0).unwrap();
        let out = v.pixel(SKIN, Some(1.0));
        assert!(chroma(out) < 1e-4);
        assert!(Vibrance::new(0.0, 0.0).is_none());
    }

    #[test]
    fn a_color_pushed_past_the_gamut_is_eased_back_not_clipped() {
        let v = Vibrance::new(0.0, 100.0).unwrap();
        let out = v.pixel(STRONG_RED, Some(1.0));
        // In range, more colorful than before, and the same hue.
        assert!(
            out.iter().all(|&x| (-1e-5..=1.0 + 1e-5).contains(&x)),
            "{out:?}"
        );
        assert!(chroma(out) > chroma(STRONG_RED));
        assert!((hue(out) - hue(STRONG_RED)).abs() < 0.5);
        // Before a tone curve (no ceiling), only below 0 counts.
        let bright = [2.0, 0.6, 0.5];
        let out = v.pixel(bright, None);
        assert!(out.iter().all(|&x| x >= -1e-5) && out[0] > 2.0, "{out:?}");
    }

    #[test]
    fn the_step_runs_on_8_bit_pictures() {
        let mut px: Vec<u8> = vec![120, 128, 150, 128, 128, 128];
        let before = px.clone();
        Vibrance::new(80.0, 0.0).unwrap().apply(&mut px);
        // The bluish one is bluer; the gray is untouched.
        assert!(px[2] as i32 - px[0] as i32 > before[2] as i32 - before[0] as i32);
        assert_eq!(&px[3..], &before[3..]);
    }
}
