//! Local contrast (D-67; Phil's "clarity"): contrast between neighboring
//! areas, without the halos a plain blur leaves.
//!
//! The brightness is split in two with a guided filter (He, Sun and Tang,
//! 2010, the same as noise reduction in `detail.rs`) guiding itself: a
//! smooth **base** that follows the broad light but stops at strong edges,
//! and the **detail**, the brightness minus the base. The detail is turned
//! up (or down) and the two are put back together. A plain blur would
//! bleed across a bright edge, leaving a glow in the detail that turns
//! into a halo when boosted; the guided filter's base keeps the edge, so
//! the detail beside it holds no glow.
//!
//! **Size** sets the filter's reach as a share of the picture's long side,
//! so a preview and the export look alike: small brings out texture, large
//! brings out structure. Large reaches would be slow at full resolution,
//! so the base is worked out on a smaller copy (the "fast guided filter",
//! He and Sun, 2015): the filter's coefficients vary slowly, so they are
//! found at a reduced size and enlarged smoothly before being applied to
//! the full picture. The cost is the same at any Size.
//!
//! **Midtones only** spares the darkest and brightest tones: the boost
//! fades toward black and white along a parabola, to nothing at 100, so
//! skies do not go gray and shadows do not go muddy.
//!
//! It works on brightness (Rec. 709 weights of the values as stored, which
//! are near how light looks), adding the same change to red, green and
//! blue, as sharpening does, so colors keep their hue.

use crate::detail::box_mean;
use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static LOCAL_CONTRAST: ToolInfo = ToolInfo {
    id: "localcontrast",
    version: 1,
    name: "Local contrast",
    group: "light",
    summary: "Bring out texture and shape, without halos.",
    details: "Raises (or lowers) the contrast between neighboring areas rather than across the \
              whole picture: what other apps call clarity. Size sets how big the areas are, \
              from fine texture to large shapes, as a share of the picture, so the preview \
              shows what the export will. Midtones only spares the darkest and brightest \
              tones. An edge-aware blur keeps strong edges free of halos. Negative amounts \
              soften, for a gentle glow.",
    params: &[
        ParamInfo {
            name: "amount",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "how much the local contrast is raised, or with a minus lowered",
        },
        ParamInfo {
            name: "size",
            int: true,
            min: 1.0,
            max: 100.0,
            default: 40.0,
            help: "how large the areas are: small for texture, large for shapes",
        },
        ParamInfo {
            name: "midtones",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 50.0,
            help: "how much the darkest and brightest tones are spared",
        },
    ],
    curves: &[],
};

/// The reach at Size 1 and at Size 100, as shares of the long side.
const REACH_MIN: f64 = 0.002;
const REACH_MAX: f64 = 0.05;
/// What counts as an edge to keep: brightness steps well above this (on 0
/// to 1) pass through the base; smaller variation is smoothed into it.
const EDGE: f32 = 0.05;
/// The detail's gain at amount 100 (1 + this); at -100 it is gone.
/// Raised from 1.5 for Phil (2026-12-05: "a bit more extreme").
const BOOST: f32 = 3.0;
/// The reach on the reduced copy, in its pixels: enough for a smooth base.
const SMALL_REACH: f64 = 4.0;

/// Size (1 to 100) as a share of the long side.
fn local_reach(size: f64) -> f64 {
    REACH_MIN + (REACH_MAX - REACH_MIN) * (size - 1.0) / 99.0
}

/// Local contrast, ready to run.
pub(crate) fn local_contrast(amount: f64, size: f64, midtones: f64) -> Prepared {
    Prepared::Local {
        amount: amount / 100.0,
        reach: local_reach(size),
        midtones: midtones / 100.0,
    }
}

/// Run it on an RGB picture (see the module documentation). `reach` is a
/// share of the long side.
pub(crate) fn apply<S: Sample>(
    rgb: &mut [S],
    w: usize,
    h: usize,
    amount: f64,
    reach: f64,
    midtones: f64,
) {
    if w == 0 || h == 0 || amount == 0.0 {
        return;
    }
    let max = S::MAX as f32;
    let luma: Vec<f32> = rgb
        .chunks_exact(3)
        .map(|p| (0.2126 * p[0].get() + 0.7152 * p[1].get() + 0.0722 * p[2].get()) / max)
        .collect();
    let radius = (reach * w.max(h) as f64).max(1.0);
    let base = base_layer(&luma, w, h, radius, EDGE);
    let gain = amount as f32 * if amount > 0.0 { BOOST } else { 1.0 };
    let m = midtones as f32;
    for ((p, &y), &b) in rgb.chunks_exact_mut(3).zip(&luma).zip(&base) {
        // 1 in the middle, falling to 1 - m at black and white.
        let t = 2.0 * b.clamp(0.0, 1.0) - 1.0;
        let weight = 1.0 - m * t * t;
        let d = (y - b) * gain * weight * max;
        for v in p {
            *v = S::put(v.get() + d);
        }
    }
}

/// The smooth base of `luma` (0 to 1), reaching `radius` pixels: a
/// self-guided filter worked out on a copy reduced so its reach is a few
/// pixels, its coefficients enlarged back and applied at full size.
///
/// `edge`: what counts as an edge to keep, on the values' own scale
/// (Local contrast's `EDGE`; Zone EQ's map has its own).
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
    /// both sides a soft ripple (texture) of the given size.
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

    fn run(rgb: &mut [u8], w: usize, h: usize, amount: f64, size: f64, midtones: f64) {
        if let Prepared::Local {
            amount,
            reach,
            midtones,
        } = local_contrast(amount, size, midtones)
        {
            apply(rgb, w, h, amount, reach, midtones);
        }
    }

    #[test]
    fn raises_texture_and_leaves_no_halo_at_the_edge() {
        let (w, h) = (400, 40);
        let before = step_with_ripple(w, h, 24);
        let mut after = before.clone();
        run(&mut after, w, h, 100.0, 30.0, 0.0);
        // The ripple away from the edge is stronger...
        assert!(range(&after, w, 40, 120) > range(&before, w, 40, 120) + 6);
        // ...but right beside the edge, the flat sides do not overshoot:
        // no dark rim below the dark side's own ripple, no bright rim
        // above the light side's.
        let lowest = |rgb: &[u8], x0, x1| {
            rgb.chunks_exact(3)
                .enumerate()
                .filter(|(i, _)| (x0..x1).contains(&(i % w)))
                .map(|(_, p)| p[0] as i32)
                .min()
                .unwrap()
        };
        let halo = |rgb: &[u8]| lowest(rgb, 40, 120) - lowest(rgb, w / 2 - 12, w / 2);
        // The same boost with a plain (box) blur for the base, as the
        // usual clarity slider does, for comparison.
        let mut plain = before.clone();
        let luma: Vec<f32> = plain.chunks_exact(3).map(|p| p[0] as f32 / 255.0).collect();
        let mut blur = luma.clone();
        let radius = (local_reach(30.0) * w as f64).round() as usize;
        box_mean(&mut blur, w, h, radius);
        for ((p, &y), &b) in plain.chunks_exact_mut(3).zip(&luma).zip(&blur) {
            let v = ((y + (y - b) * BOOST) * 255.0).round().clamp(0.0, 255.0) as u8;
            p.fill(v);
        }
        let (ours, theirs) = (halo(&after), halo(&plain));
        eprintln!("halo beside the edge: ours {ours}, a plain blur {theirs} (of 255)");
        assert!(theirs > 20, "the plain blur's halo: {theirs}");
        assert!(
            ours * 4 <= theirs && ours <= 5,
            "halo: ours {ours}, a plain blur's {theirs}"
        );
    }

    #[test]
    fn negative_softens_and_zero_changes_nothing() {
        let (w, h) = (200, 20);
        let before = step_with_ripple(w, h, 16);
        let mut soft = before.clone();
        run(&mut soft, w, h, -100.0, 30.0, 0.0);
        assert!(range(&soft, w, 20, 80) < range(&before, w, 20, 80) - 6);
        let mut same = before.clone();
        run(&mut same, w, h, 0.0, 30.0, 50.0);
        assert_eq!(same, before);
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
        let (mut all, mut mid) = (bright.clone(), bright.clone());
        run(&mut all, w, h, 100.0, 30.0, 0.0);
        run(&mut mid, w, h, 100.0, 30.0, 100.0);
        assert!(range(&mid, w, 20, 180) < range(&all, w, 20, 180));
    }

    #[test]
    fn a_preview_and_the_full_size_agree() {
        // Size is a share of the picture: half the size, the same look.
        let big = step_with_ripple(400, 40, 32);
        let small: Vec<u8> = (0..200 * 20)
            .flat_map(|i| {
                let (x, y) = (i % 200, i / 200);
                let j = (y * 2 * 400 + x * 2) * 3;
                [big[j], big[j + 1], big[j + 2]]
            })
            .collect();
        let (mut b, mut s) = (big.clone(), small.clone());
        run(&mut b, 400, 40, 80.0, 40.0, 0.0);
        run(&mut s, 200, 20, 80.0, 40.0, 0.0);
        let rb = range(&b, 400, 40, 160) as f64;
        let rs = range(&s, 200, 20, 80) as f64;
        assert!((rb - rs).abs() / rb < 0.25, "{rb} vs {rs}");
    }
}
