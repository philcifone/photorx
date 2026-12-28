//! Gray Mix: a color photo into black and white, with a say in how light
//! each color comes out, as a filter on the lens or the film itself has.
//!
//! A gray's light is the pixel's own (Rec. 709 weights, in linear light),
//! times a factor for its color: the curve runs once round the hues of
//! OKLCh, as Hue EQ's do, up to 2.5 stops lighter or darker. The factor
//! grows with how colorful the pixel is, nearly in proportion, which is how
//! real filters measure (Kodak's Wratten tables, on reflectances built for
//! each color), so grays never move and pale colors move a little.
//!
//! Untouched, it still turns the photo gray: that is what it is added for.

use crate::hue::{Periodic, lookup, oklab, to_srgb};
use crate::light::to_linear;
use crate::{Across, CurveInfo, Prepared, Sample, ToolInfo};

pub static GRAY_MIX: ToolInfo = ToolInfo {
    id: "graymix",
    version: 1,
    name: "Gray Mix",
    group: "color",
    summary: "Turns a color photo gray, and sets how light each color comes out.",
    details: "The curve runs across every color, with a dot for each of seven: up makes that color \
              a lighter gray, down a darker one. Grays never move, and pale colors move less than \
              strong ones. The keys are filters and films: each moves the dots to where that filter \
              or film would put them, by its published curves. Ortho is film that does not see red. \
              IR imitates infrared film: leaves glow and skies go dark, but a photo holds no real \
              infrared.",
    params: &[],
    choices: &[],
    texts: &[],
    curves: &[CurveInfo {
        name: "colors",
        across: Across::Hue,
        help: "each color a lighter gray (up) or a darker one (down)",
    }],
};

/// The most a color moves, in stops, at the top or bottom of the curve.
const SPAN: f64 = 2.5;
/// Below this chroma a pixel is gray and does not move (as Hue EQ's floor).
const FLOOR: f32 = 0.002;
/// This much more chroma moves by all the curve says.
const FULL: f32 = 0.15;
/// Entries in the table round the hues.
const BINS: usize = 1024;

/// How much of the curve a pixel of chroma `c` gets: nearly in proportion,
/// easing off at `FULL`.
fn weight(c: f32) -> f32 {
    let x = ((c - FLOOR) / FULL).clamp(0.0, 1.0);
    x * (3.0 - x * x) / 2.0
}

/// Gray Mix, ready to run: the stops each hue moves.
#[derive(Debug, Clone)]
pub struct GrayMix {
    stops: Vec<f32>,
}

/// Gray Mix from its curve (curve units both ways).
pub(crate) fn gray_mix(curve: &[(f64, f64)]) -> Prepared {
    let f = Periodic::new(curve);
    Prepared::GrayMix(Box::new(GrayMix {
        stops: (0..BINS)
            .map(|i| {
                let y = f.at(i as f64 * 255.0 / BINS as f64);
                (((y - 128.0) / 127.0).clamp(-1.0, 1.0) * SPAN) as f32
            })
            .collect(),
    }))
}

impl GrayMix {
    /// The gray's light of a pixel in linear light.
    fn gray(&self, rgb: [f32; 3]) -> f32 {
        let y = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        let [_, a, b] = oklab(rgb);
        let w = weight(a.hypot(b));
        if w == 0.0 {
            return y;
        }
        let turn = b.atan2(a).to_degrees().rem_euclid(360.0) / 360.0;
        y * (lookup(&self.stops, turn * BINS as f32) * w).exp2()
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        let max = S::MAX as f32;
        let linear: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
            .collect();
        crate::bands(rgb, |band| {
            for px in band.chunks_exact_mut(3) {
                // A gray already: its value is kept exactly.
                if px[0].index() == px[1].index() && px[1].index() == px[2].index() {
                    continue;
                }
                let y = self.gray([0, 1, 2].map(|c| linear[px[c].index()]));
                px.fill(S::put(to_srgb(y.clamp(0.0, 1.0)) * max));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: [(f64, f64); 2] = [(0.0, 128.0), (255.0, 128.0)];

    fn run(rgb: [u16; 3], curve: &[(f64, f64)]) -> u16 {
        let Prepared::GrayMix(m) = gray_mix(curve) else {
            unreachable!()
        };
        let mut px = rgb;
        m.apply(&mut px);
        assert!(px[0] == px[1] && px[1] == px[2], "{px:?}");
        px[0]
    }

    /// Linear light of a 16-bit value.
    fn light(v: u16) -> f64 {
        to_linear(v as f64 / 65535.0)
    }

    #[test]
    fn untouched_it_gives_each_color_its_own_light() {
        let rgb = [40000u16, 22000, 9000];
        let y = 0.2126 * light(rgb[0]) + 0.7152 * light(rgb[1]) + 0.0722 * light(rgb[2]);
        assert!((light(run(rgb, &FLAT)) - y).abs() < 1e-4);
    }

    #[test]
    fn grays_never_move_whatever_the_curve() {
        let up = [(0.0, 255.0), (255.0, 255.0)];
        for v in [0u16, 700, 30000, 65535] {
            assert_eq!(run([v; 3], &up), v);
        }
        // A scan's faint cast barely does (chroma about 0.008): under a
        // fifth of a stop, with the curve at its very top.
        let (a, b) = (
            run([30600, 30000, 29300], &up),
            run([30600, 30000, 29300], &FLAT),
        );
        assert!((light(a) / light(b)).log2() < 0.2);
    }

    #[test]
    fn a_dot_moves_its_own_color_and_not_the_others() {
        // Blues (253 degrees, 179 across) down to the bottom.
        let blues = [(138.0, 128.0), (179.0, 1.0), (221.0, 128.0)];
        let sky = [16000u16, 30000, 52000];
        let wall = [48000u16, 26000, 14000];
        let stops = (light(run(sky, &blues)) / light(run(sky, &FLAT))).log2();
        assert!((-2.5..-1.5).contains(&stops), "{stops}");
        assert_eq!(run(wall, &blues), run(wall, &FLAT));
    }
}
