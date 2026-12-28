//! Print: a black and white print's two controls, in a darkroom's words.
//!
//! **Zones** are Ansel Adams' eleven, 0 (black) to X (paper white), here
//! equal steps of CIE lightness (L*), so V is middle gray (18% of the
//! light) and each looks as far from the next. The curve lifts or lowers
//! each by up to 2 zones. Whole areas move together, on the same edge-aware
//! map of areas as Zone EQ's (`zones::area_map`), so the texture inside one
//! is kept. Zone EQ counts zones another way, in stops of light, which
//! gives the shadows far more of its curve.
//!
//! **Grade** is the paper's contrast, 0 (soft) to 5 (hard), and 2 changes
//! nothing. How much harder each is than grade 2 comes from the exposure
//! ranges Ilford publishes for its Multigrade IV RC paper (ISO R 160, 130,
//! 110, 90, 60 and 40 for grades 0 to 5). Harder than 2 is an S-curve about
//! zone V, black and white kept; softer draws every tone toward V, so black
//! turns gray, as a soft paper prints a thin negative.
//!
//! Zones first, then grade: a dot stands for what reaches the step. Red,
//! green and blue are moved by the same factor, so a color keeps its hue
//! and a gray stays gray.

use crate::hue::{Tone, lightness, lookup_along, to_srgb};
use crate::light::to_linear;
use crate::zones::area_map;
use crate::{Across, CurveInfo, ParamInfo, Prepared, Sample, ToolInfo};

pub static PRINT: ToolInfo = ToolInfo {
    id: "print",
    version: 1,
    name: "Print",
    group: "light",
    summary: "Contrast by paper grade, and each zone lighter or darker.",
    details: "Grade is the paper's contrast, from 0 (soft) to 5 (hard); 2 changes nothing. The \
              curve holds the eleven zones, 0 (black) to X (paper white), with V as middle gray: \
              up lightens a zone, down darkens it, by up to 2 zones. Whole areas move together, \
              so the texture inside them is kept. The zones come first, then the grade.",
    params: &[ParamInfo {
        name: "grade",
        int: false,
        min: 0.0,
        max: 5.0,
        default: 2.0,
        help: "the paper's contrast: 0 is soft, 2 changes nothing, 5 is hard",
    }],
    choices: &[],
    texts: &[],
    curves: &[CurveInfo {
        name: "zones",
        across: Across::Lightness,
        help: "across, the zones from black (0) to paper white (X); up lightens a zone, down darkens it",
    }],
};

/// The most a zone moves at the top or bottom of the curve, in lightness (0
/// to 1): 2 zones.
const SPAN: f64 = 0.2;
/// How far the map of areas smooths, as a share of the long side: Zone EQ's
/// Size at its default.
const REACH: f64 = 0.0328;
/// What counts as a border in the map, in lightness: most of a zone.
const EDGE: f32 = 0.07;
/// Entries in the tables along the lightness.
const BINS: usize = 4096;
/// The exposure range (ISO R) of each whole grade, 0 to 5.
const ISO_R: [f64; 6] = [160.0, 130.0, 110.0, 90.0, 60.0, 40.0];

/// Print, ready to run.
#[derive(Debug, Clone)]
pub struct Print {
    /// How far each place along the lightness moves, `BINS + 1` of them.
    shift: Vec<f32>,
    /// The lightness the paper gives for each lightness, likewise.
    paper: Vec<f32>,
    zones_flat: bool,
    grade_flat: bool,
}

/// How much more contrast a grade has than grade 2, between whole grades in
/// even steps of its logarithm.
fn contrast(grade: f64) -> f64 {
    let ratio = |g: usize| (ISO_R[2] / ISO_R[g]).log2();
    let g = grade.clamp(0.0, 5.0);
    let i = (g as usize).min(4);
    (ratio(i) + (ratio(i + 1) - ratio(i)) * (g - i as f64)).exp2()
}

/// A lightness through paper of contrast `n`.
fn through(l: f64, n: f64) -> f64 {
    if n <= 1.0 {
        0.5 + (l - 0.5) * n
    } else if l < 0.5 {
        0.5 * (2.0 * l).powf(n)
    } else {
        1.0 - 0.5 * (2.0 * (1.0 - l)).powf(n)
    }
}

/// Print from its curve (curve units both ways) and grade.
pub(crate) fn print(curve: &[(f64, f64)], grade: f64) -> Prepared {
    let line = Tone::new(curve);
    let n = contrast(grade);
    let along = |f: &dyn Fn(f64) -> f64| -> Vec<f32> {
        (0..=BINS)
            .map(|i| f(i as f64 / BINS as f64) as f32)
            .collect()
    };
    Prepared::Print(Box::new(Print {
        shift: along(&|l| ((line.at(l * 255.0) - 128.0) / 127.0).clamp(-1.0, 1.0) * SPAN),
        paper: along(&|l| through(l, n)),
        zones_flat: curve.iter().all(|&(_, y)| y == 128.0),
        grade_flat: grade == 2.0,
    }))
}

/// Linear light's brightness (Rec. 709 weights).
fn light_of([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The brightness in linear light of a CIE lightness.
fn from_lightness(l: f32) -> f32 {
    if l > 0.08 {
        ((l + 0.16) / 1.16).powi(3)
    } else {
        l / 9.032_963
    }
}

/// The map of areas of an 8-bit picture as Print sees them: each pixel's
/// lightness, 0 to 1 (a tenth is a zone). For the page's map view, the
/// photo's zones behind the curve, and the pipette.
pub fn print_map(rgb: &[u8], w: usize, h: usize) -> Vec<f32> {
    if w == 0 || h == 0 {
        return Vec::new();
    }
    let mut map = area_map(rgb, w, h, REACH, EDGE, |p| lightness(light_of(p))).0;
    for v in &mut map {
        *v = v.clamp(0.0, 1.0);
    }
    map
}

impl Print {
    pub(crate) fn is_identity(&self) -> bool {
        self.zones_flat && self.grade_flat
    }

    /// The grade alone needs no map: each pixel is its own.
    pub(crate) fn is_pixelwise(&self) -> bool {
        self.zones_flat
    }

    /// One pixel in linear light, in an area of lightness `area`; None where
    /// nothing changes, so its value is kept exactly.
    fn pixel(&self, rgb: [f32; 3], area: f32) -> Option<[f32; 3]> {
        let shift = if self.zones_flat {
            0.0
        } else {
            lookup_along(&self.shift, area.clamp(0.0, 1.0) * BINS as f32)
        };
        if shift == 0.0 && self.grade_flat {
            return None;
        }
        let y = light_of(rgb);
        let mut l = (lightness(y) + shift).clamp(0.0, 1.0);
        if !self.grade_flat {
            l = lookup_along(&self.paper, l * BINS as f32);
        }
        let to = from_lightness(l);
        // The same factor on all three. A pixel too dark to have a factor
        // (a black that is lifted) turns to gray instead.
        const DARK: f32 = 1e-4;
        let (by, add) = (to / (y + DARK), to * DARK / (y + DARK));
        Some(rgb.map(|c| c * by + add))
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], w: usize, h: usize) {
        if self.is_identity() || w == 0 || h == 0 {
            return;
        }
        let max = S::MAX as f32;
        let put = |px: &mut [S], out: [f32; 3]| {
            for (v, c) in px.iter_mut().zip(out) {
                *v = S::put(to_srgb(c.clamp(0.0, 1.0)) * max);
            }
        };
        if self.zones_flat {
            let linear: Vec<f32> = (0..=S::MAX)
                .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
                .collect();
            crate::bands(rgb, |band| {
                for px in band.chunks_exact_mut(3) {
                    let light = [0, 1, 2].map(|c| linear[px[c].index()]);
                    if let Some(out) = self.pixel(light, 0.0) {
                        put(px, out);
                    }
                }
            });
            return;
        }
        let (map, lin) = area_map(rgb, w, h, REACH, EDGE, |p| lightness(light_of(p)));
        crate::rows(rgb, w * 3, |y, row| {
            let at = y * w;
            for ((px, &area), &light) in row
                .chunks_exact_mut(3)
                .zip(&map[at..at + w])
                .zip(&lin[at..at + w])
            {
                if let Some(out) = self.pixel(light, area) {
                    put(px, out);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: [(f64, f64); 2] = [(0.0, 128.0), (255.0, 128.0)];

    /// The eleven dots with zone `z` moved to `y`.
    fn dots(z: usize, y: f64) -> Vec<(f64, f64)> {
        (0..=10)
            .map(|i| ((i as f64 * 25.5).round(), if i == z { y } else { 128.0 }))
            .collect()
    }

    /// The 16-bit gray of a lightness.
    fn gray(l: f32) -> u16 {
        u16::put(to_srgb(from_lightness(l)) * 65535.0)
    }

    fn l_of(v: u16) -> f32 {
        lightness(to_linear(v as f64 / 65535.0) as f32)
    }

    fn run<S: Sample>(rgb: &mut [S], w: usize, h: usize, curve: &[(f64, f64)], grade: f64) {
        let Prepared::Print(p) = print(curve, grade) else {
            unreachable!()
        };
        p.apply(rgb, w, h);
    }

    #[test]
    fn zone_five_is_middle_gray() {
        assert!((from_lightness(0.5) - 0.184).abs() < 0.001);
        for l in [0.0, 0.05, 0.3, 0.8, 1.0] {
            assert!((lightness(from_lightness(l)) - l).abs() < 1e-5);
        }
    }

    #[test]
    fn a_zone_lifted_by_one_moves_only_its_own_area() {
        // The left half in zone III, the right in zone VII.
        let (w, h) = (200, 40);
        let mut px: Vec<u16> = (0..w * h)
            .flat_map(|i| [gray(if i % w < w / 2 { 0.3 } else { 0.7 }); 3])
            .collect();
        let before = px.clone();
        run(&mut px, w, h, &dots(3, 191.5), 2.0);
        let (left, right) = (3 * (20 * w + 30), 3 * (20 * w + 170));
        assert!((l_of(px[left]) - 0.4).abs() < 0.004, "{}", l_of(px[left]));
        assert_eq!(px[right], before[right]);
    }

    #[test]
    fn texture_in_a_lifted_zone_is_kept() {
        let (w, h) = (160, 60);
        let l = |i: usize| 0.3 + 0.02 * (((i % w) + (i / w)) as f32 * 0.9).sin();
        let mut px: Vec<u16> = (0..w * h).flat_map(|i| [gray(l(i)); 3]).collect();
        run(&mut px, w, h, &dots(3, 191.5), 2.0);
        let mid: Vec<f32> = (20..40)
            .flat_map(|y| (40..120).map(move |x| (y, x)))
            .map(|(y, x)| l_of(px[3 * (y * w + x)]))
            .collect();
        let range =
            mid.iter().cloned().fold(0.0, f32::max) - mid.iter().cloned().fold(1.0, f32::min);
        assert!((0.034..=0.046).contains(&range), "{range}");
    }

    #[test]
    fn grades_turn_about_middle_gray_and_follow_the_paper() {
        assert_eq!(contrast(2.0), 1.0);
        assert!((contrast(5.0) - 2.75).abs() < 1e-9);
        assert!((contrast(0.0) - 0.6875).abs() < 1e-9);
        let out = |l: f32, grade: f64| {
            let mut px = [gray(l); 3];
            run(&mut px, 1, 1, &FLAT, grade);
            l_of(px[0])
        };
        for grade in [0.0, 1.5, 3.0, 5.0] {
            assert!((out(0.5, grade) - 0.5).abs() < 0.001, "{grade}");
        }
        // Harder keeps black and white; softer lets black go gray.
        assert_eq!((out(0.0, 4.0), out(1.0, 4.0)), (0.0, 1.0));
        assert!(out(0.3, 4.0) < 0.25 && out(0.7, 4.0) > 0.75);
        assert!((out(0.0, 0.0) - 0.156).abs() < 0.002);
        // Never out of order.
        for grade in [0.0, 2.5, 5.0] {
            let v: Vec<f32> = (0..=50).map(|i| out(i as f32 / 50.0, grade)).collect();
            assert!(v.windows(2).all(|p| p[0] <= p[1]), "{grade}");
        }
    }

    #[test]
    fn grays_stay_gray_and_a_color_keeps_its_hue() {
        let mut px: Vec<u16> = (0..=255u16).flat_map(|v| [v * 257; 3]).collect();
        run(&mut px, 256, 1, &dots(2, 220.0), 3.5);
        assert!(px.chunks_exact(3).all(|p| p[0] == p[1] && p[1] == p[2]));
        let mut px = [30000u16, 20000, 12000];
        let ratio = |p: &[u16; 3]| {
            let l = p.map(|v| to_linear(v as f64 / 65535.0));
            (l[0] / l[1], l[1] / l[2])
        };
        let a = ratio(&px);
        run(&mut px, 1, 1, &FLAT, 3.0);
        let b = ratio(&px);
        assert!((a.0 / b.0 - 1.0).abs() < 0.01 && (a.1 / b.1 - 1.0).abs() < 0.01);
    }
}
