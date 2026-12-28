//! Toning: a color for the shadows and one for the highlights, as a toning
//! bath or a paper's own tint gives a black and white print.
//!
//! Each color is a hue round OKLCh and a strength (100 is a chroma of 0.1).
//! They cross over smoothly along the lightness (CIE L*), half and half at
//! middle gray; **balance** moves that point, up giving the highlights'
//! color more of the picture. Both fade out toward pure black and toward
//! white, which a toner leaves alone: there is no silver in paper white. The
//! lightness (OKLab's) is kept, so a print does not get darker for being
//! toned.
//!
//! **Paper** is what the white is: its color multiplies the light, as ink on
//! a tinted sheet. In CIE Lab, warm is b* 4 and cream b* 9.
//!
//! The color is added to what is there, so it tints a color photo as well.
//! `web/src/editor/lib/toners.ts` holds the same sums for the toner keys'
//! little prints: change both (their tests share the values).

use crate::hue::{lightness, linear_srgb, oklab, smoothstep, to_srgb};
use crate::light::to_linear;
use crate::{ChoiceInfo, ParamInfo, Prepared, Sample, ToolInfo};

pub static TONING: ToolInfo = ToolInfo {
    id: "toning",
    version: 1,
    name: "Toning",
    group: "color",
    summary: "A color for the shadows, one for the highlights, and the paper's tint.",
    details: "Shadows and Highlights each have a hue and a strength; at 0 they add nothing. They \
              meet at middle gray, and Balance moves that point. Pure black and paper white stay \
              clean. Paper tints the whole print, its whites most of all.",
    params: &[
        ParamInfo {
            name: "shadow_hue",
            int: true,
            min: 0.0,
            max: 360.0,
            default: 30.0,
            help: "the shadows' color, in degrees round the hues",
        },
        ParamInfo {
            name: "shadow_strength",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 0.0,
            help: "how much color the shadows get",
        },
        ParamInfo {
            name: "highlight_hue",
            int: true,
            min: 0.0,
            max: 360.0,
            default: 70.0,
            help: "the highlights' color, in degrees round the hues",
        },
        ParamInfo {
            name: "highlight_strength",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 0.0,
            help: "how much color the highlights get",
        },
        ParamInfo {
            name: "balance",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "up gives the highlights' color more of the picture, down the shadows'",
        },
    ],
    choices: &[ChoiceInfo {
        name: "paper",
        choices: &["white", "warm", "cream"],
        help: "the color of the paper's white",
    }],
    texts: &[],
    curves: &[],
};

/// The chroma of strength 100.
const FULL: f64 = 0.1;

/// Toning, ready to run.
#[derive(Debug, Clone, Copy)]
pub struct Toning {
    /// Each color in OKLab's a and b.
    shadows: [f32; 2],
    highlights: [f32; 2],
    /// How far the crossing moves, in lightness.
    balance: f32,
    /// The paper's color in linear light, the brightest channel 1.
    paper: [f32; 3],
}

/// Toning from its settings, in the tool's order, and its paper.
pub(crate) fn toning(v: &[f64], paper: &str) -> Prepared {
    let color = |hue: f64, strength: f64| {
        let (h, c) = (hue.to_radians(), strength / 100.0 * FULL);
        [(c * h.cos()) as f32, (c * h.sin()) as f32]
    };
    Prepared::Toning(Toning {
        shadows: color(v[0], v[1]),
        highlights: color(v[2], v[3]),
        balance: (v[4] * 0.004) as f32,
        paper: match paper {
            "warm" => [1.0, 0.9591, 0.8969],
            "cream" => [1.0, 0.9146, 0.7827],
            _ => [1.0; 3],
        },
    })
}

impl Toning {
    fn is_toned(&self) -> bool {
        self.shadows != [0.0; 2] || self.highlights != [0.0; 2]
    }

    pub(crate) fn is_identity(&self) -> bool {
        !self.is_toned() && self.paper == [1.0; 3]
    }

    /// One pixel in linear light.
    fn pixel(&self, rgb: [f32; 3]) -> [f32; 3] {
        let mut out = rgb;
        if self.is_toned() {
            let [r, g, b] = rgb;
            let o = lightness(0.2126 * r + 0.7152 * g + 0.0722 * b);
            let high = smoothstep(o + self.balance);
            let fade = smoothstep(o / 0.16) * (1.0 - smoothstep((o - 0.86) / 0.14));
            let [l, a, bb] = oklab(rgb);
            let add =
                |i: usize| fade * (self.shadows[i] + (self.highlights[i] - self.shadows[i]) * high);
            out = linear_srgb([l, a + add(0), bb + add(1)]);
        }
        std::array::from_fn(|c| out[c].clamp(0.0, 1.0) * self.paper[c])
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        if self.is_identity() {
            return;
        }
        let max = S::MAX as f32;
        let linear: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
            .collect();
        crate::bands(rgb, |band| {
            for px in band.chunks_exact_mut(3) {
                let out = self.pixel([0, 1, 2].map(|c| linear[px[c].index()]));
                for (v, c) in px.iter_mut().zip(out) {
                    *v = S::put(to_srgb(c) * max);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(rgb: [u8; 3], v: &[f64; 5], paper: &str) -> [u8; 3] {
        let Prepared::Toning(t) = toning(v, paper) else {
            unreachable!()
        };
        let mut px = rgb;
        t.apply(&mut px);
        px
    }

    const SEPIA: [f64; 5] = [46.0, 54.0, 62.0, 35.0, 0.0];

    #[test]
    fn black_and_white_stay_clean_and_the_lightness_holds() {
        assert_eq!(run([0; 3], &SEPIA, "white"), [0; 3]);
        assert_eq!(run([255; 3], &SEPIA, "white"), [255; 3]);
        for v in [60u8, 120, 190] {
            let l = |p: [u8; 3]| oklab(p.map(|c| to_linear(c as f64 / 255.0) as f32));
            let out = l(run([v; 3], &SEPIA, "white"));
            assert!((out[0] - l([v; 3])[0]).abs() < 0.006, "{v}");
            assert!(out[2] > 0.015, "{v} turned brown");
        }
    }

    #[test]
    fn each_end_has_its_own_color_and_balance_moves_the_crossing() {
        // Blue shadows, amber highlights.
        let split = |balance| [260.0, 60.0, 70.0, 60.0, balance];
        let blue = |p: [u8; 3]| p[2] as i32 - p[0] as i32;
        assert!(blue(run([60; 3], &split(0.0), "white")) > 15);
        assert!(blue(run([190; 3], &split(0.0), "white")) < -15);
        let mid = |b| blue(run([119; 3], &split(b), "white"));
        assert!(mid(-60.0) > mid(0.0) && mid(0.0) > mid(60.0));
    }

    #[test]
    fn paper_tints_white_most_and_leaves_black() {
        let none = [30.0, 0.0, 70.0, 0.0, 0.0];
        assert_eq!(run([0; 3], &none, "cream"), [0; 3]);
        let w = run([255; 3], &none, "cream");
        assert!(w[0] == 255 && w[1] < 250 && w[2] < w[1]);
        assert_eq!(run([255; 3], &none, "white"), [255; 3]);
    }

    /// The same values as `toners.test.ts`: the keys' little prints and the
    /// step must not drift apart.
    #[test]
    fn the_page_s_copy_agrees() {
        for (v, paper, want) in [
            (60, "white", [82, 52, 36]),
            (120, "white", [142, 113, 96]),
            (200, "cream", [219, 188, 158]),
        ] {
            assert_eq!(run([v; 3], &SEPIA, paper), want, "{v} {paper}");
        }
    }
}
