//! Detail EQ (D-67; Phil's pick of 2026-12-05, option B, replacing the
//! Local contrast slider before it shipped; darktable's contrast
//! equalizer): raise or lower contrast by the size of detail, from large
//! shapes to fine texture, along a curve.
//!
//! **The split.** The brightness is taken apart into **levels** of
//! detail, each twice the size of the one before, by edge-avoiding à
//! trous wavelets (Hanika, Dammertz and Lensch, 2011; darktable's
//! contrast equalizer uses them): each level smooths the last with a 5 x
//! 5 spline whose taps are twice as far apart each time, weighting every
//! neighbor by how alike it is, so nothing is smoothed across a strong
//! edge. A level's detail is what that smoothing removed. A plain blur
//! would bleed across a bright edge, leaving a glow in the detail that
//! turns into a halo when boosted; these levels hold no glow.
//!
//! **The curve** runs across the size of detail, the largest at the left
//! and the finest at the right (as an audio EQ runs bass to treble, and
//! as darktable draws it), 7 doublings from about a twelve-hundredth of
//! the picture's long side (`FINEST`) to about a tenth. The middle (128)
//! leaves a size as it is; the top makes it four times as strong; the
//! bottom removes it, which softens (skin, haze). Each level takes the
//! curve's height at its own size, beyond the ends the end's.
//!
//! **Sizes are shares of the picture**, so a preview and the export look
//! alike: a level of 8 pixels on the preview is a level of 24 on a photo
//! three times as wide, and both take the curve's height at the same
//! place. The finest sizes, a pixel or two on a preview, show fully only
//! zoomed in. Levels past the last one the curve moves are not worked out.
//!
//! **Midtones only** spares the darkest and brightest tones: the change
//! fades toward black and white along a parabola, to nothing at 100, so
//! skies do not go gray and shadows do not go muddy.
//!
//! It works on brightness (Rec. 709 weights of the values as stored, which
//! are near how light looks), adding the same change to red, green and
//! blue, as sharpening does, so colors keep their hue.
//!
//! This file also holds the guided filter (`base_layer`), the edge-aware
//! blur Zone EQ's map uses: one reach, so its cost matters more there
//! than the slight bleed past a strong edge that a boosted level would
//! show as a halo.

use crate::detail::box_mean;
use crate::hue::Tone;
use crate::{Across, CurveInfo, ParamInfo, Prepared, Sample, ToolInfo};

pub static DETAIL_EQ: ToolInfo = ToolInfo {
    id: "detaileq",
    version: 1,
    name: "Detail EQ",
    group: "light",
    summary: "Raise or lower contrast by the size of detail, without halos.",
    details: "A curve across the size of detail, large shapes at the left and fine texture \
              at the right: up brings that size out (what other apps call clarity, or \
              texture), down softens it. Sizes are shares of the picture, so the preview \
              shows what the export will, though the finest show fully only zoomed in. \
              Midtones only spares the darkest and brightest tones. An edge-aware blur \
              keeps strong edges free of halos. darktable's contrast equalizer.",
    params: &[ParamInfo {
        name: "midtones",
        int: true,
        min: 0.0,
        max: 100.0,
        default: 50.0,
        help: "how much the darkest and brightest tones are spared",
    }],
    choices: &[],
    texts: &[],
    curves: &[CurveInfo {
        name: "detail",
        across: Across::Detail,
        help: "across, the size of detail from large shapes to fine texture; up brings it out, down softens it",
    }],
};

/// Places across the curve, in doublings of size: from `FINEST` at the
/// right to `FINEST * 2^SPAN_DOUBLINGS` at the left.
pub const SPAN_DOUBLINGS: f64 = 7.0;
/// The finest size on the curve, as a share of the long side (about 5 px
/// of a 6000 px photo); the largest is 2^7 times it (about 600 px).
pub const FINEST: f64 = 0.0008;
/// How alike two neighbors must be to be smoothed together, in brightness
/// (0 to 1): a step well above this is an edge, and nothing crosses it.
const EDGE: f32 = 0.05;
/// A level's gain at the top of the curve (1 + this); at the bottom it is
/// gone. Local contrast's full strength (Phil, 2026-12-05: "a bit more
/// extreme").
const BOOST: f32 = 3.0;

/// The size of detail in à trous level `j` (0 the finest), in pixels: the
/// level holds what lies between `2^j` and `2^(j+1)` pixels across.
fn level_px(j: usize) -> f64 {
    (2u64 << j) as f64
}

/// Where a size (a share of the long side) sits across the curve, 0 (the
/// largest) to 255 (the finest); beyond the ends it holds them.
fn place_of(share: f64) -> f64 {
    let doublings = (share / FINEST).log2();
    (255.0 * (1.0 - doublings / SPAN_DOUBLINGS)).clamp(0.0, 255.0)
}

/// The curve's height as a level's gain: 1 at the middle, 1 + `BOOST` at
/// the top, 0 at the bottom.
fn gain_of(y: f64) -> f32 {
    let d = if y >= 128.0 {
        (y - 128.0) / 127.0
    } else {
        (y - 128.0) / 128.0
    };
    let d = d.clamp(-1.0, 1.0) as f32;
    if d > 0.0 { 1.0 + d * BOOST } else { 1.0 + d }
}

/// Detail EQ, ready to run.
#[derive(Debug, Clone)]
pub struct DetailEq {
    /// The curve, as given (curve units).
    curve: Vec<(f64, f64)>,
    /// 0 to 1.
    midtones: f32,
}

/// Detail EQ from its curve (curve units both ways) and Midtones (0 to
/// 100).
pub(crate) fn detail_eq(curve: &[(f64, f64)], midtones: f64) -> Prepared {
    Prepared::DetailEq(Box::new(DetailEq {
        curve: curve.to_vec(),
        midtones: (midtones / 100.0) as f32,
    }))
}

impl DetailEq {
    pub(crate) fn is_identity(&self) -> bool {
        self.curve.iter().all(|&(_, y)| y == 128.0)
    }

    /// Each à trous level's gain for a picture whose long side is `long`
    /// pixels, the finest first: the curve's height at that level's size.
    /// Levels stop past the curve's largest size.
    fn gains(&self, long: usize) -> Vec<f32> {
        let tone = Tone::new(&self.curve);
        let largest = FINEST * 2f64.powf(SPAN_DOUBLINGS) * long as f64;
        (0..)
            .take_while(|&j| level_px(j) / 2.0 <= largest && level_px(j) <= long as f64)
            .map(|j| gain_of(tone.at(place_of(level_px(j) / long as f64))))
            .collect()
    }

    /// Run it on an RGB picture (see the module documentation).
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], w: usize, h: usize) {
        self.apply_sized(rgb, w, h, w.max(h));
    }

    /// How far the levels the curve moves reach, for a picture `long` on
    /// its long side: each à trous step reads 2 steps either way, and
    /// each level smooths the last.
    pub(crate) fn reach(&self, long: usize) -> usize {
        match self.gains(long).iter().rposition(|&g| g != 1.0) {
            Some(last) => 2 * ((2usize << last) - 1),
            None => 0,
        }
    }

    /// As `apply`, its levels sized for a picture `long` on its long side
    /// (a part of a larger picture runs with the whole one's).
    pub(crate) fn apply_sized<S: Sample>(&self, rgb: &mut [S], w: usize, h: usize, long: usize) {
        if w == 0 || h == 0 || self.is_identity() {
            return;
        }
        let gains = self.gains(long);
        // The coarsest level the curve moves: none past it is needed.
        let Some(last) = gains.iter().rposition(|&g| g != 1.0) else {
            return;
        };
        let max = S::MAX as f32;
        let mut fine: Vec<f32> = rgb
            .chunks_exact(3)
            .map(|p| (0.2126 * p[0].get() + 0.7152 * p[1].get() + 0.0722 * p[2].get()) / max)
            .collect();
        let mut change = vec![0.0f32; fine.len()];
        let m = self.midtones;
        for (j, &gain) in gains.iter().enumerate().take(last + 1) {
            let coarse = eaw_smooth(&fine, w, h, 1 << j);
            let g = gain - 1.0;
            if g != 0.0 {
                for ((c, &y), &b) in change.iter_mut().zip(&fine).zip(&coarse) {
                    // 1 in the middle, falling to 1 - m at black and white.
                    let t = 2.0 * b.clamp(0.0, 1.0) - 1.0;
                    *c += (y - b) * g * (1.0 - m * t * t);
                }
            }
            fine = coarse;
        }
        for (p, &c) in rgb.chunks_exact_mut(3).zip(&change) {
            let d = c * max;
            for v in p {
                *v = S::put(v.get() + d);
            }
        }
    }
}

/// One edge-avoiding à trous step (Hanika, Dammertz and Lensch, 2011, as
/// darktable's contrast equalizer): each pixel becomes a weighted mean of
/// 5 x 5 neighbors `step` pixels apart, the B3 spline's weights (1 4 6 4
/// 1, over 16, each way) times how alike each neighbor is to the pixel,
/// `exp(-(difference / EDGE)^2)`. Neighbors across a strong edge weigh
/// next to nothing, so a level's smooth part never bleeds across one and
/// its detail holds no glow to become a halo. Rows run on the threads.
fn eaw_smooth(c: &[f32], w: usize, h: usize, step: usize) -> Vec<f32> {
    const B3: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    // exp(-x) from a table, x = (difference / EDGE)^2, 0 past CUT: an
    // `exp` per neighbor was most of the cost. 64 entries a unit, read
    // linearly between, is well within a thousandth of the true weight.
    const CUT: f32 = 16.0;
    const PER: f32 = 64.0;
    let table: Vec<f32> = (0..=(CUT * PER) as usize + 1)
        .map(|i| (-(i as f32) / PER).exp())
        .collect();
    let weight_of = |d: f32| -> f32 {
        let x = d * d * (PER / (EDGE * EDGE));
        if x >= CUT * PER {
            return 0.0;
        }
        let i = x as usize;
        let f = x - i as f32;
        table[i] + (table[i + 1] - table[i]) * f
    };
    let weight_of = &weight_of;
    let mut out = vec![0.0f32; w * h];
    // Neighbor places, clamped at the borders, for each offset -2..=2.
    let at = |i: usize, o: isize, n: usize| -> usize {
        (i as isize + o * step as isize).clamp(0, n as isize - 1) as usize
    };
    // Each column's five neighbor columns, worked out once.
    let cols: Vec<[usize; 5]> = (0..w)
        .map(|x| [-2, -1, 0, 1, 2].map(|o| at(x, o, w)))
        .collect();
    let cols = &cols;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let rows = h.div_ceil(threads).max(16);
    std::thread::scope(|s| {
        for (band, chunk) in out.chunks_mut(rows * w).enumerate() {
            s.spawn(move || {
                for (r, row) in chunk.chunks_mut(w).enumerate() {
                    let y = band * rows + r;
                    let ys = [-2, -1, 0, 1, 2].map(|o| at(y, o, h) * w);
                    for (x, o) in row.iter_mut().enumerate() {
                        let xs = &cols[x];
                        let me = c[y * w + x];
                        let (mut sum, mut weight) = (0.0f32, 0.0f32);
                        for (ky, &yo) in ys.iter().enumerate() {
                            for (kx, &xo) in xs.iter().enumerate() {
                                let v = c[yo + xo];
                                let d = v - me;
                                let wt = B3[ky] * B3[kx] * weight_of(d);
                                sum += wt * v;
                                weight += wt;
                            }
                        }
                        // The pixel's own weight is never 0, so neither is
                        // the sum of weights.
                        *o = sum / weight;
                    }
                }
            });
        }
    });
    out
}

/// The guided filter's reach on its reduced copy, in its pixels: enough
/// for a smooth base.
const SMALL_REACH: f64 = 4.0;

/// The smooth base of `luma` (0 to 1), reaching `radius` pixels: a
/// self-guided filter worked out on a copy reduced so its reach is a few
/// pixels, its coefficients enlarged back and applied at full size.
///
/// `edge`: what counts as an edge to keep, on the values' own scale
/// (Zone EQ's map gives its own).
pub(crate) fn base_layer(luma: &[f32], w: usize, h: usize, radius: f64, edge: f32) -> Vec<f32> {
    let s = ((radius / SMALL_REACH).floor() as usize).max(1);
    let (sw, sh) = (w.div_ceil(s), h.div_ceil(s));
    let reach = ((radius / s as f64).round() as usize).max(1);
    // The reduced copy: each small pixel the mean of its s x s block.
    let mut small = vec![0.0f32; sw * sh];
    let mut count = vec![0u32; sw * sh];
    for y in 0..h {
        let row = (y / s) * sw;
        for x in 0..w {
            small[row + x / s] += luma[y * w + x];
            count[row + x / s] += 1;
        }
    }
    for (v, n) in small.iter_mut().zip(&count) {
        *v /= *n as f32;
    }
    // The guided filter's coefficients on it: in each window the picture
    // as a * itself + b, a near 1 where the window holds an edge (its
    // variance well above EDGE squared), near 0 where it is flat.
    let mut mean = small.clone();
    let mut sq: Vec<f32> = small.iter().map(|v| v * v).collect();
    box_mean(&mut mean, sw, sh, reach);
    box_mean(&mut sq, sw, sh, reach);
    let eps = edge * edge;
    let (mut a, mut b): (Vec<f32>, Vec<f32>) = mean
        .iter()
        .zip(&sq)
        .map(|(&m, &q)| {
            let var = (q - m * m).max(0.0);
            let a = var / (var + eps);
            (a, m - a * m)
        })
        .unzip();
    box_mean(&mut a, sw, sh, reach);
    box_mean(&mut b, sw, sh, reach);
    // Enlarged smoothly (bilinear, sample centers aligned) and applied.
    let mut out = vec![0.0f32; w * h];
    let at = |v: &[f32], x: f32, y: f32| -> f32 {
        let x = x.clamp(0.0, (sw - 1) as f32);
        let y = y.clamp(0.0, (sh - 1) as f32);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let top = v[y0 * sw + x0] * (1.0 - fx) + v[y0 * sw + x1] * fx;
        let bottom = v[y1 * sw + x0] * (1.0 - fx) + v[y1 * sw + x1] * fx;
        top * (1.0 - fy) + bottom * fy
    };
    let sf = s as f32;
    for y in 0..h {
        let sy = (y as f32 + 0.5) / sf - 0.5;
        for x in 0..w {
            let sx = (x as f32 + 0.5) / sf - 0.5;
            let i = y * w + x;
            out[i] = at(&a, sx, sy) * luma[i] + at(&b, sx, sy);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gray picture: a hard step from dark to light in the middle, and on
    /// both sides a soft ripple (texture) of the given period.
    fn step_with_ripple(w: usize, h: usize, period: usize) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let base = if x < w / 2 { 70.0 } else { 180.0 };
                let ripple = 8.0 * ((x + y) as f64 * std::f64::consts::TAU / period as f64).sin();
                let v = (base + ripple).round() as u8;
                [v, v, v]
            })
            .collect()
    }

    fn range(rgb: &[u8], w: usize, x0: usize, x1: usize) -> i32 {
        let vals: Vec<i32> = rgb
            .chunks_exact(3)
            .enumerate()
            .filter(|(i, _)| (x0..x1).contains(&(i % w)))
            .map(|(_, p)| p[0] as i32)
            .collect();
        vals.iter().max().unwrap() - vals.iter().min().unwrap()
    }

    fn run(rgb: &mut [u8], w: usize, h: usize, curve: &[(f64, f64)], midtones: f64) {
        if let Prepared::DetailEq(d) = detail_eq(curve, midtones) {
            d.apply(rgb, w, h);
        }
    }

    /// Every level up to the top (or down to the bottom), with `y`.
    fn all(y: f64) -> [(f64, f64); 2] {
        [(0.0, y), (255.0, y)]
    }

    #[test]
    fn sizes_sit_across_the_curve_largest_first() {
        assert_eq!(place_of(FINEST), 255.0);
        assert!(place_of(FINEST * 2f64.powf(SPAN_DOUBLINGS)).abs() < 1e-9);
        assert_eq!(place_of(FINEST / 4.0), 255.0);
        assert_eq!(gain_of(128.0), 1.0);
        assert_eq!(gain_of(255.0), 1.0 + BOOST);
        assert_eq!(gain_of(0.0), 0.0);
        // A 6000 px photo has levels from 2 px to 1024 (past 614, the
        // largest size, one more to cover it); a 2048 px preview to 256.
        let d = DetailEq {
            curve: vec![(0.0, 200.0), (255.0, 60.0)],
            midtones: 0.0,
        };
        assert_eq!(d.gains(6000).len(), 10);
        assert_eq!(d.gains(2048).len(), 8);
        // The finest levels hold the curve's fine end; the largest its
        // large end.
        let g = d.gains(6000);
        assert_eq!(g[0], gain_of(60.0));
        assert_eq!(g[9], gain_of(200.0));
    }

    #[test]
    fn raises_texture_and_leaves_no_halo_at_the_edge() {
        let (w, h) = (400, 40);
        let before = step_with_ripple(w, h, 24);
        let mut after = before.clone();
        run(&mut after, w, h, &all(200.0), 0.0);
        // The ripple away from the edge is stronger...
        assert!(range(&after, w, 40, 120) > range(&before, w, 40, 120) + 6);
        // ...but right beside the edge, the flat sides do not overshoot:
        // no dark rim below the dark side's own ripple.
        let lowest = |rgb: &[u8], x0, x1| {
            rgb.chunks_exact(3)
                .enumerate()
                .filter(|(i, _)| (x0..x1).contains(&(i % w)))
                .map(|(_, p)| p[0] as i32)
                .min()
                .unwrap()
        };
        let halo = lowest(&after, 40, 120) - lowest(&after, w / 2 - 12, w / 2);
        assert!(halo <= 5, "halo beside the edge: {halo}");
    }

    #[test]
    fn each_size_moves_on_its_own() {
        // A fine ripple (period 4) and a broad one (period 80) together.
        let (w, h) = (640, 16);
        let two: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let x = (i % w) as f64;
                let v = 128.0
                    + 10.0 * (x * std::f64::consts::TAU / 4.0).sin()
                    + 20.0 * (x * std::f64::consts::TAU / 80.0).sin();
                let v = v.round() as u8;
                [v, v, v]
            })
            .collect();
        // How strong each ripple is: the fine one as the mean step between
        // neighbors, the broad one as the range of 4-pixel means.
        let fine = |rgb: &[u8]| {
            let v: Vec<f64> = rgb.chunks_exact(3).take(w).map(|p| p[0] as f64).collect();
            v.windows(2).map(|p| (p[1] - p[0]).abs()).sum::<f64>() / (w - 1) as f64
        };
        let broad = |rgb: &[u8]| {
            let v: Vec<f64> = rgb
                .chunks_exact(3)
                .take(w)
                .collect::<Vec<_>>()
                .chunks(4)
                .map(|c| c.iter().map(|p| p[0] as f64).sum::<f64>() / 4.0)
                .collect();
            let (lo, hi) = v
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            hi - lo
        };
        // Only the fine end up: the fine ripple grows, the broad one stays.
        // On a picture 640 px across, 2 and 4 px sit at 183 and 146 across
        // the curve (sizes are shares of the picture).
        let mut f = two.clone();
        run(
            &mut f,
            w,
            h,
            &[(0.0, 128.0), (100.0, 128.0), (146.0, 230.0), (255.0, 230.0)],
            0.0,
        );
        assert!(
            fine(&f) > fine(&two) * 1.3,
            "fine: {} -> {}",
            fine(&two),
            fine(&f)
        );
        assert!(
            (broad(&f) - broad(&two)).abs() < 4.0,
            "broad: {} -> {}",
            broad(&two),
            broad(&f)
        );
        // Only the large end down: the broad ripple shrinks, the fine stays.
        let mut b = two.clone();
        run(
            &mut b,
            w,
            h,
            &[(0.0, 0.0), (110.0, 128.0), (255.0, 128.0)],
            0.0,
        );
        assert!(
            broad(&b) < broad(&two) * 0.8,
            "broad: {} -> {}",
            broad(&two),
            broad(&b)
        );
        assert!(
            (fine(&b) - fine(&two)).abs() / fine(&two) < 0.15,
            "fine: {} -> {}",
            fine(&two),
            fine(&b)
        );
    }

    #[test]
    fn down_softens_and_flat_changes_nothing() {
        let (w, h) = (200, 20);
        let before = step_with_ripple(w, h, 16);
        let mut soft = before.clone();
        run(&mut soft, w, h, &all(0.0), 0.0);
        assert!(range(&soft, w, 20, 80) < range(&before, w, 20, 80) - 6);
        let mut same = before.clone();
        run(&mut same, w, h, &all(128.0), 50.0);
        assert_eq!(same, before);
        assert!(detail_eq(&all(128.0), 50.0).is_identity());
    }

    #[test]
    fn midtones_spare_the_ends() {
        // A ripple near white: with midtones at 100 it barely changes.
        let (w, h) = (200, 20);
        let bright: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let v = (245.0 + 6.0 * ((i % w) as f64 * 0.5).sin()).round() as u8;
                [v, v, v]
            })
            .collect();
        let (mut every, mut mid) = (bright.clone(), bright.clone());
        run(&mut every, w, h, &all(200.0), 0.0);
        run(&mut mid, w, h, &all(200.0), 100.0);
        assert!(range(&mid, w, 20, 180) < range(&every, w, 20, 180));
    }

    #[test]
    fn a_preview_and_the_full_size_agree() {
        // Sizes are shares of the picture: half the size, the same look.
        let big = step_with_ripple(800, 40, 64);
        let small: Vec<u8> = (0..400 * 20)
            .flat_map(|i| {
                let (x, y) = (i % 400, i / 400);
                let j = (y * 2 * 800 + x * 2) * 3;
                [big[j], big[j + 1], big[j + 2]]
            })
            .collect();
        let (mut b, mut s) = (big.clone(), small.clone());
        let curve = [(0.0, 128.0), (100.0, 210.0), (180.0, 128.0), (255.0, 128.0)];
        run(&mut b, 800, 40, &curve, 0.0);
        run(&mut s, 400, 20, &curve, 0.0);
        let rb = range(&b, 800, 40, 320) as f64;
        let rs = range(&s, 400, 20, 160) as f64;
        assert!((rb - rs).abs() / rb < 0.25, "{rb} vs {rs}");
    }
}
