//! Hue EQ and Neutrals EQ (D-67), two steps on one engine.
//!
//! **Hue EQ** (named Hue curves while 0.10.0 was being built): change one color at
//! a time, by curves drawn across the hue circle. Three curves, each flat
//! along the middle (no change):
//!
//! - **hue**: up turns a color one way around the circle, down the other,
//!   up to 60 degrees (greens toward yellow, or toward cyan);
//! - **saturation**: up is more colorful (to twice), down less (to gray);
//! - **brightness**: up is lighter, down darker (by half either way), the
//!   hue and colorfulness kept.
//!
//! Across, a curve runs once round the hue circle of OKLCh (OKLab in polar
//! form; Ottosson, 2020), a perceptual color space: equal steps look about
//! equal, and changing brightness or colorfulness does not tilt the hue,
//! as HSL's do (its "lightness" treats blue and yellow very differently).
//! The text is the Curves step's (`IN:OUT/...`, 0 to 255): across, 0 to
//! 255 is the full circle, 0 degrees (a pinkish red) at both ends; up, 128
//! is no change. The two ends are the same color, so the curve wraps: a
//! point at 255 counts as one at 0, and the line runs smoothly from the
//! last point round to the first.
//!
//! **Grays never move** on those three: each change is scaled by how
//! colorful the pixel is, fading out below a low chroma, so whites, blacks
//! and grays stay put, and a gray's noise is not given a color.
//!
//! **Neutrals EQ** is the other way round (Phil, 2026-12-05, the brief's
//! proposal; a tab of Hue EQ until Phil made it a step of its own the same
//! day, since it works and feels unlike the hue tabs): two curves along the
//! brightness, black at the left and
//! white at the right, that tint only grays and near-grays, fading out as
//! a pixel grows colorful. **Temperature** warms them (up, toward amber)
//! or cools them (down, toward blue); **tint** turns them magenta (up) or
//! green (down). Cool shadows and warm highlights, a cast taken out of the
//! whites alone, a faded green in the blacks: Selective Color's Whites,
//! Neutrals and Blacks, smooth across every brightness. These two do not
//! wrap, and run with the Curves step's own (Fritsch-Carlson) line.
//!
//! The values are taken as sRGB (the sRGB curve undone, then OKLab); a
//! photo in a wider space is read as if it were sRGB, which tilts the
//! hues a little but changes nothing where the curves are flat. A color
//! pushed past what sRGB can show is clipped.

use crate::light::to_linear;
use crate::{Across, CurveInfo, Prepared, Sample, ToolInfo};

pub static HUE_EQ: ToolInfo = ToolInfo {
    id: "hueeq",
    version: 1,
    name: "Hue EQ",
    group: "color",
    summary: "Change one color at a time: its hue, how colorful, how light.",
    details: "Three curves across every hue, red through yellow, green, cyan, blue, magenta and \
              back to red. Raise or lower a curve where a color sits to turn that color toward \
              its neighbors, make it more or less colorful, or lighter or darker; grays, whites \
              and blacks never change. Colors are measured in OKLCh, a perceptual color space, \
              so a change of brightness keeps the hue. Each curve is written as `IN:OUT` points \
              from 0 to 255, joined by `/`; up, 128 is no change.",
    params: &[],
    choices: &[],
    texts: &[],
    curves: &[
        CurveInfo {
            name: "hue",
            across: Across::Hue,
            help: "turn each color toward its neighbors, up to 60 degrees",
        },
        CurveInfo {
            name: "saturation",
            across: Across::Hue,
            help: "each color more colorful (up) or less (down)",
        },
        CurveInfo {
            name: "brightness",
            across: Across::Hue,
            help: "each color lighter (up) or darker (down)",
        },
    ],
};

pub static NEUTRALS_EQ: ToolInfo = ToolInfo {
    id: "neutralseq",
    version: 1,
    name: "Neutrals EQ",
    group: "color",
    summary: "Tint the grays by how bright they are: cool shadows, warm highlights.",
    details: "Split toning for the colorless parts of a photo. Two curves run from black at \
              the left to white at the right: Temperature warms the grays at that brightness \
              (up, toward amber) or cools them (down, toward blue), and Tint turns them magenta \
              (up) or green (down). Cool the shadows and warm the highlights, take a cast out of \
              the whites alone, or give the blacks a faded green. Only grays and near-grays are \
              tinted, less as a pixel grows colorful, so skin, skies and foliage keep their \
              color; to change colors themselves, use Hue EQ. Each curve is written as `IN:OUT` \
              points from 0 to 255, joined by `/`; up, 128 is no change.",
    params: &[],
    choices: &[],
    texts: &[],
    curves: &[
        CurveInfo {
            name: "temperature",
            across: Across::Brightness,
            help: "grays warmer (up) or cooler (down), by how bright they are",
        },
        CurveInfo {
            name: "tint",
            across: Across::Brightness,
            help: "grays more magenta (up) or green (down), by how bright they are",
        },
    ],
};

/// The hue turn at the top of the box, in degrees.
const HUE_SPAN: f32 = 60.0;
/// The brightness change at the top or bottom, as a share of the light.
const BRIGHT_SPAN: f32 = 0.5;
/// The chroma (OKLab) from which a color changes fully; below it the
/// change fades out to nothing at gray. Skin is about 0.05 to 0.08, pure
/// sRGB red about 0.26.
const CHROMA_FULL: f32 = 0.04;
/// Below this chroma a pixel is gray to the hue curves: a gray's computed
/// chroma is a rounding error away from 0, and its hue is noise. Far below
/// what an eye can tell from gray.
const CHROMA_FLOOR: f32 = 0.002;

/// How much the hue curves move a pixel of chroma `c`: 0 up to the floor,
/// rising smoothly to 1 at `CHROMA_FULL`.
fn color_weight(c: f32) -> f32 {
    smoothstep((c - CHROMA_FLOOR) / (CHROMA_FULL - CHROMA_FLOOR))
}

/// How much Neutrals EQ's curves tint a pixel of chroma `c`: 1 at gray,
/// falling smoothly to 0 at `NEUTRAL_REACH`.
fn gray_weight(c: f32) -> f32 {
    1.0 - smoothstep(c / NEUTRAL_REACH)
}
/// The chroma (OKLab) by which a pixel counts as a color, not a gray: the
/// Neutrals tint fades out on the way, and is gone from here up.
const NEUTRAL_REACH: f32 = 0.1;
/// How far Neutrals EQ's curves tint at the top or bottom, in OKLab chroma.
const TINT_SPAN: f32 = 0.06;
/// Warm (amber, 65 degrees round OKLCh) and magenta (330 degrees), as
/// directions in OKLab's a and b; cool and green are their opposites.
fn warm() -> [f32; 2] {
    let h = 65f32.to_radians();
    [h.cos(), h.sin()]
}
fn magenta() -> [f32; 2] {
    let h = 330f32.to_radians();
    [h.cos(), h.sin()]
}
/// Entries in each curve's table, once round the circle or along the
/// brightness.
const BINS: usize = 1024;

/// The three curves as tables round the hue circle, ready to run.
#[derive(Debug, Clone)]
pub struct HueCurves {
    /// The hue turn in degrees.
    hue: Vec<f32>,
    /// The chroma's factor less 1 (0 is no change).
    saturation: Vec<f32>,
    /// The brightness's factor less 1.
    brightness: Vec<f32>,
    /// The grays' tint along their brightness, black to white, in OKLab
    /// chroma: warm (minus is cool), and magenta (minus is green).
    temperature: Vec<f32>,
    tint: Vec<f32>,
    /// The hue curves all flat, and Neutrals EQ's.
    colors_flat: bool,
    neutrals_flat: bool,
}

/// Hue EQ, ready to run, from its three curves' points (as `crate::curve`
/// reads them).
pub(crate) fn hue_eq(curves: &[Vec<(f64, f64)>]) -> Prepared {
    both(Some(&curves[..3]), None)
}

/// Neutrals EQ, ready to run, from its two curves' points.
pub(crate) fn neutrals_eq(curves: &[Vec<(f64, f64)>]) -> Prepared {
    both(None, Some(&curves[..2]))
}

/// The one engine with the hue curves, Neutrals EQ's curves, or both. A
/// side left out is flat, and its tables empty (never looked up).
fn both(colors: Option<&[Vec<(f64, f64)>]>, grays: Option<&[Vec<(f64, f64)>]>) -> Prepared {
    // Round the circle, the last entry just short of where the first is.
    let table = |pts: &[(f64, f64)], scale: f32| -> Vec<f32> {
        let f = Periodic::new(pts);
        (0..BINS)
            .map(|i| (f.at(i as f64 * 255.0 / BINS as f64) as f32 - 128.0) / 128.0 * scale)
            .collect()
    };
    // Along the brightness, from black (the first entry) to white (the last).
    let along = |pts: &[(f64, f64)]| -> Vec<f32> {
        let f = Tone::new(pts);
        (0..BINS)
            .map(|i| {
                (f.at(i as f64 * 255.0 / (BINS - 1) as f64) as f32 - 128.0) / 128.0 * TINT_SPAN
            })
            .collect()
    };
    let flat = |c: &[Vec<(f64, f64)>]| c.iter().all(|c| c.iter().all(|&(_, y)| y == 128.0));
    let colors = colors.filter(|c| !flat(c));
    let grays = grays.filter(|c| !flat(c));
    Prepared::Hue(Box::new(HueCurves {
        hue: colors.map_or(vec![], |c| table(&c[0], HUE_SPAN)),
        saturation: colors.map_or(vec![], |c| table(&c[1], 1.0)),
        brightness: colors.map_or(vec![], |c| table(&c[2], BRIGHT_SPAN)),
        temperature: grays.map_or(vec![], |c| along(&c[0])),
        tint: grays.map_or(vec![], |c| along(&c[1])),
        colors_flat: colors.is_none(),
        neutrals_flat: grays.is_none(),
    }))
}

impl HueCurves {
    pub(crate) fn is_identity(&self) -> bool {
        self.colors_flat && self.neutrals_flat
    }

    /// Run on an RGB picture, a band of rows per processor (each pixel is
    /// its own, so the bands cannot disagree).
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        if self.is_identity() {
            return;
        }
        let max = S::MAX as f32;
        // The sRGB curve undone, one entry per stored value.
        let linear: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
            .collect();
        crate::bands(rgb, |band| {
            for px in band.chunks_exact_mut(3) {
                let rgb_lin = [
                    linear[px[0].index()],
                    linear[px[1].index()],
                    linear[px[2].index()],
                ];
                if let Some(out) = self.pixel(rgb_lin) {
                    for (v, o) in px.iter_mut().zip(out) {
                        *v = S::put(to_srgb(o.clamp(0.0, 1.0)) * max);
                    }
                }
            }
        });
    }

    /// One pixel in linear light, or None where nothing changes (where
    /// every curve that reaches it is flat), so those keep their values
    /// exactly.
    fn pixel(&self, [r, g, b]: [f32; 3]) -> Option<[f32; 3]> {
        let [l, a, bb] = oklab([r, g, b]);
        let c = a.hypot(bb);
        let mut out = [l, a, bb];
        let mut changed = false;
        // Colors, by their hue, the change scaled by how colorful.
        let w = color_weight(c);
        if w > 0.0 && !self.colors_flat {
            let deg = bb.atan2(a).to_degrees().rem_euclid(360.0);
            let at = deg / 360.0 * BINS as f32;
            let turn = lookup(&self.hue, at) * w;
            let sat = 1.0 + lookup(&self.saturation, at) * w;
            let bright = 1.0 + lookup(&self.brightness, at) * w;
            if turn != 0.0 || sat != 1.0 || bright != 1.0 {
                let h = (deg + turn).to_radians();
                let c = c * sat;
                out = [l * bright, c * h.cos(), c * h.sin()];
                changed = true;
            }
        }
        // Grays, by their brightness, the tint scaled by how gray.
        let n = gray_weight(c);
        if n > 0.0 && !self.neutrals_flat {
            let at = l.clamp(0.0, 1.0) * (BINS - 1) as f32;
            let t = lookup_along(&self.temperature, at) * n;
            let m = lookup_along(&self.tint, at) * n;
            if t != 0.0 || m != 0.0 {
                let (w, g) = (warm(), magenta());
                out[1] += t * w[0] + m * g[0];
                out[2] += t * w[1] + m * g[1];
                changed = true;
            }
        }
        changed.then(|| linear_srgb(out))
    }
}

/// A table round the circle at a fractional place, between its entries.
pub(crate) fn lookup(t: &[f32], at: f32) -> f32 {
    let i = at.floor();
    let f = at - i;
    let i = (i as usize) % t.len();
    let j = (i + 1) % t.len();
    t[i] + (t[j] - t[i]) * f
}

/// A table along the brightness at a fractional place, held at the ends.
pub(crate) fn lookup_along(t: &[f32], at: f32) -> f32 {
    let i = (at.floor() as usize).min(t.len() - 1);
    let j = (i + 1).min(t.len() - 1);
    t[i] + (t[j] - t[i]) * (at - i as f32)
}

/// 0 at 0, 1 from 1 up, smooth between.
pub(crate) fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Linear light to sRGB's curve, both 0 to 1.
pub(crate) fn to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// CIE lightness, 0 to 1, of a brightness in linear light.
pub fn lightness(y: f32) -> f32 {
    if y > 0.008_856_452 {
        1.16 * y.cbrt() - 0.16
    } else {
        9.032_963 * y
    }
}

/// Linear sRGB to OKLab (Ottosson's matrices).
pub(crate) fn oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// OKLab back to linear sRGB (which may fall outside 0 to 1).
pub(crate) fn linear_srgb([l, a, b]: [f32; 3]) -> [f32; 3] {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// Where a color sits on Hue EQ's and Neutrals EQ's curves (D-67), for picking
/// it on the photo and showing the photo's colors behind the curves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Across the hue curves: 0 to 255, once round the circle.
    pub hue: f64,
    /// Across Neutrals EQ's curves: 0 (black) to 255 (white).
    pub brightness: f64,
    /// How much the hue curves move it (0 for a gray, 1 for a color).
    pub color: f64,
    /// How much Neutrals EQ's curves tint it (1 for a gray, 0 for a color).
    pub gray: f64,
}

/// Where an 8-bit sRGB color sits (see [`Place`]).
pub fn place(rgb: [u8; 3]) -> Place {
    let [l, a, b] = oklab(rgb.map(|v| to_linear(v as f64 / 255.0) as f32));
    let c = a.hypot(b);
    Place {
        hue: (b.atan2(a).to_degrees().rem_euclid(360.0) / 360.0 * 255.0) as f64,
        brightness: (l.clamp(0.0, 1.0) * 255.0) as f64,
        color: color_weight(c) as f64,
        gray: gray_weight(c) as f64,
    }
}

/// The photo's colors as Hue EQ and Neutrals EQ see them, `bins` places
/// each way: how much color sits at each place round the hue circle (each
/// pixel counted by how much the hue curves would move it), and how much
/// gray at each brightness (counted by how much Neutrals EQ would tint it).
/// From an 8-bit sRGB picture (a preview is plenty).
pub fn spread(rgb: &[u8], bins: usize) -> (Vec<f64>, Vec<f64>) {
    let bins = bins.max(1);
    let linear: Vec<f32> = (0..256)
        .map(|i| to_linear(i as f64 / 255.0) as f32)
        .collect();
    let (mut hues, mut grays) = (vec![0.0; bins], vec![0.0; bins]);
    for px in rgb.chunks_exact(3) {
        let [l, a, b] = oklab([
            linear[px[0] as usize],
            linear[px[1] as usize],
            linear[px[2] as usize],
        ]);
        let c = a.hypot(b);
        let color = color_weight(c);
        if color > 0.0 {
            let h = b.atan2(a).to_degrees().rem_euclid(360.0) / 360.0;
            hues[((h * bins as f32) as usize).min(bins - 1)] += color as f64;
        }
        let gray = gray_weight(c);
        if gray > 0.0 {
            let at = (l.clamp(0.0, 1.0) * bins as f32) as usize;
            grays[at.min(bins - 1)] += gray as f64;
        }
    }
    (hues, grays)
}

/// The most chroma (OKLab) a gray photo has: a scan of black and white film
/// kept as RGB, with the scanner's faint cast, measures up to 0.013; the
/// palest color photos (fog) start at about 0.024.
const GRAY_PHOTO: f32 = 0.016;

/// Whether a photo is gray: a black and white one, or as good as. From an
/// 8-bit sRGB picture (a preview is plenty), averaged down to about 256
/// pixels across, since noise has color and is not one. 99 in 100 places
/// must be gray; near black and white they are not asked. A toned photo
/// counts as color.
pub fn is_gray(rgb: &[u8], w: usize, h: usize) -> bool {
    let side = (w.max(h) / 256).max(1);
    let linear: Vec<f32> = (0..256)
        .map(|i| to_linear(i as f64 / 255.0) as f32)
        .collect();
    let (mut asked, mut colored) = (0usize, 0usize);
    for top in (0..h).step_by(side) {
        for left in (0..w).step_by(side) {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for y in top..(top + side).min(h) {
                for px in
                    rgb[(y * w + left) * 3..(y * w + (left + side).min(w)) * 3].chunks_exact(3)
                {
                    for c in 0..3 {
                        sum[c] += linear[px[c] as usize];
                    }
                    n += 1.0;
                }
            }
            let [l, a, b] = oklab(sum.map(|v| v / n));
            if (0.12..0.99).contains(&l) {
                asked += 1;
                colored += (a.hypot(b) > GRAY_PHOTO) as usize;
            }
        }
    }
    asked > 0 && colored * 100 <= asked
}

/// A smooth curve through points that wraps round: x from 0 to 255, where
/// 255 is 0 again.
///
/// The tangents are Steffen's (1990): each point's slope is set from its
/// two neighbors alone, zero at a peak or a dip, and never so steep that
/// the line overshoots a point. Being local, it wraps exactly: the first
/// point's neighbors are the last and the second, as any other's. (The
/// Curves step's Fritsch-Carlson tangents are adjusted interval by
/// interval, in order, which has no clean way round a circle.)
pub(crate) struct Periodic {
    /// The points in order, x in 0..255, each with its slope.
    pts: Vec<(f64, f64, f64)>,
}

impl Periodic {
    pub(crate) fn new(points: &[(f64, f64)]) -> Self {
        // A point at 255 is the one at 0, unless 0 has one already.
        let has_zero = points.iter().any(|p| p.0 == 0.0);
        let mut p: Vec<(f64, f64)> = points
            .iter()
            .filter_map(|&(x, y)| match x {
                255.0 if has_zero => None,
                255.0 => Some((0.0, y)),
                _ => Some((x, y)),
            })
            .collect();
        p.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = p.len();
        let pts = (0..n)
            .map(|i| {
                if n < 2 {
                    return (p[i].0, p[i].1, 0.0);
                }
                let (prev, next) = (p[(i + n - 1) % n], p[(i + 1) % n]);
                // The neighbors' places, round the circle.
                let hp = (p[i].0 - prev.0).rem_euclid(255.0);
                let hn = (next.0 - p[i].0).rem_euclid(255.0);
                let (hp, hn) = (
                    if hp == 0.0 { 255.0 } else { hp },
                    if hn == 0.0 { 255.0 } else { hn },
                );
                let dp = (p[i].1 - prev.1) / hp;
                let dn = (next.1 - p[i].1) / hn;
                let m = if dp * dn <= 0.0 {
                    0.0
                } else {
                    let mid = (dp * hn + dn * hp) / (hp + hn);
                    2.0 * dp.signum() * dp.abs().min(dn.abs()).min(0.5 * mid.abs())
                };
                (p[i].0, p[i].1, m)
            })
            .collect();
        Self { pts }
    }

    /// The curve at `x` (any value; it wraps).
    pub(crate) fn at(&self, x: f64) -> f64 {
        let p = &self.pts;
        let n = p.len();
        if n == 0 {
            return 128.0;
        }
        if n == 1 {
            return p[0].1;
        }
        let mut x = x.rem_euclid(255.0);
        if x < p[0].0 {
            x += 255.0;
        }
        // The point at or before x; after the last, the stretch to the first.
        let k = p.iter().rposition(|q| q.0 <= x).unwrap_or(n - 1);
        let (x0, y0, m0) = p[k];
        let (x1, y1, m1) = if k + 1 < n {
            p[k + 1]
        } else {
            (p[0].0 + 255.0, p[0].1, p[0].2)
        };
        let h = x1 - x0;
        let t = (x - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * y0
            + (t3 - 2.0 * t2 + t) * h * m0
            + (-2.0 * t3 + 3.0 * t2) * y1
            + (t3 - t2) * h * m1
    }
}

/// A smooth curve through points from left to right, flat beyond the
/// ends: the Curves step's (glitchRx's `curves.rs`, Fritsch-Carlson), so
/// the page draws Neutrals EQ's curves with the same line as Curves.
pub(crate) struct Tone {
    pts: Vec<(f64, f64)>,
    m: Vec<f64>,
}

impl Tone {
    pub(crate) fn new(points: &[(f64, f64)]) -> Self {
        let p = points.to_vec();
        let n = p.len();
        let d: Vec<f64> = p
            .windows(2)
            .map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0))
            .collect();
        let mut m = vec![0.0; n];
        if n >= 2 {
            m[0] = d[0];
            m[n - 1] = d[n - 2];
            for k in 1..n - 1 {
                m[k] = if d[k - 1] * d[k] > 0.0 {
                    (d[k - 1] + d[k]) / 2.0
                } else {
                    0.0
                };
            }
            for k in 0..n - 1 {
                if d[k] == 0.0 {
                    m[k] = 0.0;
                    m[k + 1] = 0.0;
                    continue;
                }
                let (a, b) = (m[k] / d[k], m[k + 1] / d[k]);
                let s = a * a + b * b;
                if s > 9.0 {
                    let t = 3.0 / s.sqrt();
                    m[k] = t * a * d[k];
                    m[k + 1] = t * b * d[k];
                }
            }
        }
        Self { pts: p, m }
    }

    pub(crate) fn at(&self, x: f64) -> f64 {
        let (p, m) = (&self.pts, &self.m);
        let n = p.len();
        if x <= p[0].0 {
            return p[0].1;
        }
        if x >= p[n - 1].0 {
            return p[n - 1].1;
        }
        let k = p.iter().rposition(|q| q.0 <= x).unwrap_or(0);
        let ((x0, y0), (x1, y1)) = (p[k], p[k + 1]);
        let h = x1 - x0;
        let t = (x - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * y0
            + (t3 - 2.0 * t2 + t) * h * m[k]
            + (-2.0 * t3 + 3.0 * t2) * y1
            + (t3 - t2) * h * m[k + 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curves(hue: &[(f64, f64)], sat: &[(f64, f64)], bright: &[(f64, f64)]) -> HueCurves {
        all(hue, sat, bright, FLAT, FLAT)
    }

    fn all(
        hue: &[(f64, f64)],
        sat: &[(f64, f64)],
        bright: &[(f64, f64)],
        temperature: &[(f64, f64)],
        tint: &[(f64, f64)],
    ) -> HueCurves {
        let c = [hue, sat, bright, temperature, tint].map(|c| c.to_vec());
        match both(Some(&c[..3]), Some(&c[3..])) {
            Prepared::Hue(h) => *h,
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_scan_s_faint_cast_is_gray_and_a_foggy_photo_is_not() {
        let photo = |tint: [f64; 3]| -> Vec<u8> {
            (0..64 * 48)
                .flat_map(|i| {
                    let v = 40.0 + (i % 64) as f64 * 3.0;
                    tint.map(|t| (v * t).round() as u8)
                })
                .collect()
        };
        assert!(is_gray(&photo([1.0; 3]), 64, 48));
        assert!(is_gray(&photo([1.02, 1.0, 0.98]), 64, 48));
        assert!(!is_gray(&photo([0.95, 1.0, 1.08]), 64, 48));
        // A small red thing in a gray photo is a color photo.
        let mut red = photo([1.0; 3]);
        for px in red[..64 * 3].chunks_exact_mut(3) {
            px.copy_from_slice(&[200, 40, 30]);
        }
        assert!(!is_gray(&red, 64, 48));
        // Noise with color in it is still a gray photo.
        let mut noisy = vec![0u8; 1024 * 768 * 3];
        for (i, v) in noisy.iter_mut().enumerate() {
            *v = 120 + ((i * 7919 + i / 3 * 104_729) % 13) as u8;
        }
        assert!(is_gray(&noisy, 1024, 768));
        // Nothing but black says nothing.
        assert!(!is_gray(&[0; 300], 10, 10));
    }

    #[test]
    fn neutrals_tint_grays_by_brightness_and_spare_colors() {
        // Cool shadows, warm highlights, the middle left alone.
        let split = [(0.0, 60.0), (128.0, 128.0), (255.0, 200.0)];
        let h = all(FLAT, FLAT, FLAT, &split, FLAT);
        let light = run(&h, [210, 210, 210]);
        assert!(light[0] > light[2] + 8, "warm highlights: {light:?}");
        let dark = run(&h, [40, 40, 40]);
        assert!(dark[2] > dark[0] + 4, "cool shadows: {dark:?}");
        // A strong color is untouched, a gray at the middle near enough.
        assert_eq!(run(&h, [200, 40, 30]), [200, 40, 30]);
        let mid = run(&h, [99, 99, 99]);
        assert!(mid.iter().all(|&v| v.abs_diff(99) <= 1), "{mid:?}");
        // Tint up is magenta: red and blue above green.
        let h = all(FLAT, FLAT, FLAT, FLAT, &[(0.0, 255.0), (255.0, 255.0)]);
        let m = run(&h, [128, 128, 128]);
        assert!(m[0] > m[1] && m[2] > m[1], "{m:?}");
        assert!(!h.is_identity());
    }

    const FLAT: &[(f64, f64)] = &[(0.0, 128.0), (255.0, 128.0)];

    /// The hue of an sRGB color, in degrees round OKLCh, and its chroma.
    fn lch(px: [u8; 3]) -> (f32, f32) {
        let lin = px.map(|v| to_linear(v as f64 / 255.0) as f32);
        let [_, a, b] = oklab(lin);
        (b.atan2(a).to_degrees().rem_euclid(360.0), a.hypot(b))
    }

    fn run(h: &HueCurves, px: [u8; 3]) -> [u8; 3] {
        let mut v = px.to_vec();
        h.apply(&mut v);
        [v[0], v[1], v[2]]
    }

    #[test]
    fn oklab_round_trips_and_knows_its_hues() {
        for px in [
            [200u8, 40, 30],
            [30, 160, 60],
            [40, 60, 210],
            [128, 128, 128],
        ] {
            let lin = px.map(|v| to_linear(v as f64 / 255.0) as f32);
            let back = linear_srgb(oklab(lin)).map(|v| (to_srgb(v) * 255.0).round() as u8);
            assert_eq!(back, px);
        }
        // Red, yellow, green and blue sit where OKLCh puts them.
        let near = |px, deg: f32| (lch(px).0 - deg).abs() < 3.0;
        assert!(near([255, 0, 0], 29.2));
        assert!(near([255, 255, 0], 110.0));
        assert!(near([0, 255, 0], 142.5));
        assert!(near([0, 0, 255], 264.1));
    }

    #[test]
    fn the_curve_wraps_smoothly() {
        // One point lifted near the right end: the line rises toward it
        // from both sides of the seam, and meets itself there.
        let f = Periodic::new(&[(0.0, 128.0), (40.0, 128.0), (230.0, 200.0), (255.0, 128.0)]);
        assert_eq!(f.at(230.0), 200.0);
        assert!((f.at(0.0) - f.at(254.999)).abs() < 0.01);
        // No overshoot: never past the points' own range.
        for i in 0..2550 {
            let y = f.at(i as f64 / 10.0);
            assert!((127.99..=200.01).contains(&y), "{y} at {}", i as f64 / 10.0);
        }
        // A point at 255 alone stands for 0.
        let g = Periodic::new(&[(60.0, 100.0), (255.0, 150.0)]);
        assert_eq!(g.at(0.0), 150.0);
        // Flat stays flat.
        assert!((0..255).all(|x| Periodic::new(FLAT).at(x as f64) == 128.0));
    }

    #[test]
    fn places_and_spread_follow_the_weights() {
        let blue = place([40, 70, 200]);
        assert!((blue.hue - 264.0 / 360.0 * 255.0).abs() < 4.0, "{blue:?}");
        assert_eq!((blue.color, blue.gray), (1.0, 0.0));
        let gray = place([128, 128, 128]);
        assert_eq!((gray.color, gray.gray), (0.0, 1.0));
        assert!((gray.brightness - 0.6 * 255.0).abs() < 3.0, "{gray:?}");
        // Two blue pixels, one gray: the blues pile up at their hue, the
        // gray at its brightness, and neither counts in the other.
        let pic = [40u8, 70, 200, 40, 70, 200, 128, 128, 128];
        let (hues, grays) = spread(&pic, 64);
        assert_eq!(hues.iter().sum::<f64>(), 2.0);
        assert_eq!(hues[(blue.hue / 255.0 * 64.0) as usize], 2.0);
        assert_eq!(grays.iter().sum::<f64>(), 1.0);
    }

    #[test]
    fn grays_never_move() {
        let h = curves(
            &[(0.0, 255.0), (255.0, 255.0)],
            &[(0.0, 255.0), (255.0, 255.0)],
            &[(0.0, 0.0), (255.0, 0.0)],
        );
        for v in [0u8, 1, 30, 128, 200, 254, 255] {
            assert_eq!(run(&h, [v, v, v]), [v, v, v]);
        }
    }

    #[test]
    fn each_curve_changes_its_own_colors_only() {
        // Blue sits at about 264 degrees, 188 across; green at 142, 101.
        let blue = [40u8, 70, 200];
        let green = [60u8, 150, 70];
        let bump = |y: f64| [(0.0, 128.0), (150.0, 128.0), (188.0, y), (225.0, 128.0)];
        // Saturation down on the blues: the blue grays, the green does not.
        let h = curves(FLAT, &bump(0.0), FLAT);
        let out = run(&h, blue);
        assert!(lch(out).1 < lch(blue).1 * 0.2, "{out:?}");
        assert_eq!(run(&h, green), green);
        // Brightness down on the blues: darker, the hue kept.
        let h = curves(FLAT, FLAT, &bump(0.0));
        let out = run(&h, blue);
        assert!(
            out.iter().map(|&v| v as u32).sum::<u32>()
                < blue.iter().map(|&v| v as u32).sum::<u32>()
        );
        assert!((lch(out).0 - lch(blue).0).abs() < 3.0);
        // Hue up on the blues: turned toward purple by about 60 degrees.
        let h = curves(&bump(255.0), FLAT, FLAT);
        let turned = lch(run(&h, blue)).0 - lch(blue).0;
        assert!((50.0..65.0).contains(&turned), "{turned}");
    }

    #[test]
    fn flat_curves_change_nothing_and_16_bits_agree() {
        let h = all(FLAT, FLAT, FLAT, FLAT, FLAT);
        assert!(h.is_identity());
        let lift = [(0.0, 128.0), (100.0, 200.0), (255.0, 128.0)];
        let h = curves(FLAT, &lift, &lift);
        let px8: Vec<u8> = (0..300u32)
            .flat_map(|i| {
                [
                    (i * 7 % 256) as u8,
                    (i * 13 % 256) as u8,
                    (i * 29 % 256) as u8,
                ]
            })
            .collect();
        let px16: Vec<u16> = px8.iter().map(|&v| v as u16 * 257).collect();
        let (mut a, mut b) = (px8.clone(), px16.clone());
        h.apply(&mut a);
        h.apply(&mut b);
        for (x, y) in a.iter().zip(&b) {
            let back = (*y as f64 / 257.0).round() as i32;
            assert!((back - *x as i32).abs() <= 1, "{x} vs {y}");
        }
    }
}
