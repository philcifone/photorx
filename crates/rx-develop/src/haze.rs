//! Dehaze (D-67; Phil, 2026-12-05, option C): the same engine as a step
//! for any photo and in the Raw bar, where rx-raw runs it in linear light
//! before its tone curve.
//!
//! Haze is light scattered toward the camera: a scene seen through it is
//! the scene dimmed, plus the haze's own color, more so the farther away
//! (`seen = scene * t + haze * (1 - t)`, `t` how much of the scene gets
//! through). Dehazing works the scene back out, after He, Sun and Tang's
//! **dark channel prior** (2009):
//!
//! 1. **The dark channel.** In a clear photo, almost every patch has some
//!    pixel dark in at least one channel (a shadow, a deep color). Haze
//!    lifts those darks, so each pixel's lowest channel, at its darkest
//!    over a patch around it, says how much haze is there.
//! 2. **The haze's color** is the mean of the photo's haziest pixels
//!    (the top thousandth of the dark channel): usually sky near the
//!    horizon.
//! 3. **The haze map** is the dark channel of the photo divided by the
//!    haze's color, a little kept (`KEEP`) so distance still reads.
//! 4. **Refined** with a guided filter guided by the photo's brightness, so
//!    the map follows edges (a tree against the sky) instead of the
//!    patches' blocks.
//! 5. **Undone** in each pixel: `scene = (seen - haze) / t + haze`, `t` no
//!    lower than `T_MIN`, so the haziest parts are not blown out. Minus
//!    adds haze instead, more where there was some already.
//!
//! The map is measured on a small copy of the whole picture (`GRID_LONG`
//! on its long side) and its guided filter's coefficients are read back at
//! each pixel with that pixel's own brightness, so a preview, a zoomed
//! patch and the export agree and edges stay sharp at any size.

use crate::detail::box_mean;
use crate::hue::to_srgb;
use crate::light::to_linear;
use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static DEHAZE: ToolInfo = ToolInfo {
    id: "dehaze",
    version: 1,
    name: "Dehaze",
    group: "light",
    summary: "Cut through haze, or add it.",
    details: "Works out how much haze lies over each part of the photo, and its color, from \
              how far its darkest tones are lifted (the dark channel prior), then takes it \
              away: distant hills and skies regain contrast and color. Minus adds haze, \
              more where there was some. Raws have the same in the Raw bar.",
    params: &[ParamInfo {
        name: "amount",
        int: true,
        min: -100.0,
        max: 100.0,
        default: 0.0,
        help: "how much haze is taken away, or with a minus added",
    }],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// The measuring copy's long side, in pixels.
pub const GRID_LONG: usize = 600;
/// The dark channel's patch: its reach as a share of the long side.
const PATCH: f64 = 0.02;
/// The refining guided filter's reach, as a share of the long side.
const REFINE: f64 = 0.05;
/// The refining filter's edge threshold, on brightness (0 to 1).
const REFINE_EDGE: f32 = 0.03;
/// How much of the measured haze counts (He's omega): a little is kept,
/// so far things still look far.
const KEEP: f32 = 0.95;
/// The least light let through: the haziest parts are not blown out.
const T_MIN: f32 = 0.1;
/// The share of pixels, haziest first, the haze's color is taken from.
const HAZIEST: f64 = 0.001;
/// How much haze minus 100 adds: over the clearest parts, and over the
/// haziest.
const VEIL_CLEAR: f32 = 0.2;
const VEIL_HAZY: f32 = 0.6;

/// Dehaze measured for one picture, ready to run on its pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Haze {
    /// The haze's color, linear.
    light: [f32; 3],
    /// -1 to 1.
    amount: f32,
    /// The measuring grid's size, and each cell's size as shares of the
    /// picture (across, down).
    gw: usize,
    gh: usize,
    cell: (f32, f32),
    /// The refining filter's coefficients on the grid: the haze at a pixel
    /// is `a * brightness + b`.
    a: Vec<f32>,
    b: Vec<f32>,
}

/// The brightness of a color (Rec. 709 weights).
fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The darkest value within `r` of each place (a square), in two passes.
fn erode(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut rows = vec![0.0f32; v.len()];
    for y in 0..h {
        for x in 0..w {
            let (x0, x1) = (x.saturating_sub(r), (x + r).min(w - 1));
            rows[y * w + x] = v[y * w + x0..=y * w + x1]
                .iter()
                .copied()
                .fold(f32::MAX, f32::min);
        }
    }
    let mut out = vec![0.0f32; v.len()];
    for y in 0..h {
        let (y0, y1) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            out[y * w + x] = (y0..=y1)
                .map(|yy| rows[yy * w + x])
                .fold(f32::MAX, f32::min);
        }
    }
    out
}

/// A value of a grid at a fractional place, bilinear, held at the edges.
fn bilinear(v: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let top = v[y0 * w + x0] * (1.0 - fx) + v[y0 * w + x1] * fx;
    let bottom = v[y1 * w + x0] * (1.0 - fx) + v[y1 * w + x1] * fx;
    top * (1.0 - fy) + bottom * fy
}

impl Haze {
    /// Measure a picture from its grid: linear RGB, `gw` x `gh`, each cell
    /// `cell` of the picture (shares across and down). `amount` is -100 to
    /// 100; None when it is 0 or there is nothing to measure.
    pub fn measure(
        grid: &[[f32; 3]],
        gw: usize,
        gh: usize,
        cell: (f32, f32),
        amount: f64,
    ) -> Option<Haze> {
        let n = gw * gh;
        if amount == 0.0 || n == 0 || grid.len() != n {
            return None;
        }
        let long = gw.max(gh) as f64;
        let patch = ((PATCH * long).round() as usize).max(1);
        // 1, 2. The dark channel, and the haze's color from its haziest.
        let lowest: Vec<f32> = grid
            .iter()
            .map(|p| p[0].min(p[1]).min(p[2]).max(0.0))
            .collect();
        let dark = erode(&lowest, gw, gh, patch);
        let mut order: Vec<f32> = dark.clone();
        let k = n - ((n as f64 * HAZIEST).ceil() as usize).clamp(1, n);
        let (_, &mut threshold, _) = order.select_nth_unstable_by(k, f32::total_cmp);
        let (mut sum, mut count) = ([0f64; 3], 0usize);
        for (p, &d) in grid.iter().zip(&dark) {
            if d >= threshold {
                for c in 0..3 {
                    sum[c] += p[c] as f64;
                }
                count += 1;
            }
        }
        let light = [0, 1, 2].map(|c| ((sum[c] / count.max(1) as f64) as f32).max(1e-4));
        // 3. The haze map: the dark channel of the picture over the haze.
        let norm: Vec<[f32; 3]> = grid
            .iter()
            .map(|p| [0, 1, 2].map(|c| p[c] / light[c]))
            .collect();
        let lowest: Vec<f32> = norm
            .iter()
            .map(|p| p[0].min(p[1]).min(p[2]).clamp(0.0, 1.0))
            .collect();
        let haze: Vec<f32> = erode(&lowest, gw, gh, patch)
            .iter()
            .map(|d| KEEP * d)
            .collect();
        // 4. The guided filter's coefficients, guided by brightness (over
        // the haze's): in each window the haze as a * guide + b.
        let guide: Vec<f32> = norm.iter().map(|&p| luma(p)).collect();
        let reach = ((REFINE * long).round() as usize).max(1);
        let mut mg = guide.clone();
        let mut mh = haze.clone();
        let mut gg: Vec<f32> = guide.iter().map(|v| v * v).collect();
        let mut gh_: Vec<f32> = guide.iter().zip(&haze).map(|(g, h)| g * h).collect();
        box_mean(&mut mg, gw, gh, reach);
        box_mean(&mut mh, gw, gh, reach);
        box_mean(&mut gg, gw, gh, reach);
        box_mean(&mut gh_, gw, gh, reach);
        let eps = REFINE_EDGE * REFINE_EDGE;
        let (mut a, mut b): (Vec<f32>, Vec<f32>) = (0..n)
            .map(|i| {
                let var = (gg[i] - mg[i] * mg[i]).max(0.0);
                let a = (gh_[i] - mg[i] * mh[i]) / (var + eps);
                (a, mh[i] - a * mg[i])
            })
            .unzip();
        box_mean(&mut a, gw, gh, reach);
        box_mean(&mut b, gw, gh, reach);
        Some(Haze {
            light,
            amount: (amount / 100.0).clamp(-1.0, 1.0) as f32,
            gw,
            gh,
            cell,
            a,
            b,
        })
    }

    /// One pixel in linear light, at `at` (shares of the picture across
    /// and down, its center).
    pub fn pixel(&self, rgb: [f32; 3], at: (f32, f32)) -> [f32; 3] {
        let gx = at.0 / self.cell.0 - 0.5;
        let gy = at.1 / self.cell.1 - 0.5;
        let g = luma([0, 1, 2].map(|c| rgb[c] / self.light[c]));
        let haze = (bilinear(&self.a, self.gw, self.gh, gx, gy) * g
            + bilinear(&self.b, self.gw, self.gh, gx, gy))
        .clamp(0.0, KEEP);
        let l = self.light;
        if self.amount > 0.0 {
            // 5. Undone: what got through, scaled back up.
            let t = (1.0 - self.amount * haze).max(T_MIN);
            [0, 1, 2].map(|c| (rgb[c] - l[c]) / t + l[c])
        } else {
            let veil = -self.amount * (VEIL_CLEAR + (VEIL_HAZY - VEIL_CLEAR) * haze / KEEP);
            [0, 1, 2].map(|c| rgb[c] + (l[c] - rgb[c]) * veil)
        }
    }
}

/// A finished picture's grid for measuring: linear light, each cell the
/// mean of a square block, the long side at most `GRID_LONG`. With the
/// block's size in pixels.
fn linear_grid<S: Sample>(
    rgb: &[S],
    w: usize,
    h: usize,
    linear: &[f32],
) -> (Vec<[f32; 3]>, usize, usize, usize) {
    let s = w.max(h).div_ceil(GRID_LONG).max(1);
    let (gw, gh) = (w.div_ceil(s), h.div_ceil(s));
    let mut sum = vec![[0f32; 3]; gw * gh];
    let mut count = vec![0u32; gw * gh];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 3;
            let g = (y / s) * gw + x / s;
            for c in 0..3 {
                sum[g][c] += linear[rgb[i + c].index()];
            }
            count[g] += 1;
        }
    }
    let grid = sum
        .iter()
        .zip(&count)
        .map(|(p, &n)| p.map(|v| v / n as f32))
        .collect();
    (grid, gw, gh, s)
}

/// The Dehaze step, ready to run: the amount, -100 to 100.
pub(crate) fn dehaze(amount: f64) -> Prepared {
    Prepared::Dehaze { amount }
}

/// Run the step on a finished RGB picture (values as stored are sRGB).
pub(crate) fn apply<S: Sample>(rgb: &mut [S], w: usize, h: usize, amount: f64) {
    if amount == 0.0 || w == 0 || h == 0 {
        return;
    }
    let max = S::MAX as f32;
    let linear: Vec<f32> = (0..=S::MAX)
        .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
        .collect();
    let (grid, gw, gh, s) = linear_grid(rgb, w, h, &linear);
    let cell = (s as f32 / w as f32, s as f32 / h as f32);
    let Some(haze) = Haze::measure(&grid, gw, gh, cell, amount) else {
        return;
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let rows = h.div_ceil(threads).max(16);
    let (haze, linear) = (&haze, &linear);
    std::thread::scope(|sc| {
        for (band, chunk) in rgb.chunks_mut(rows * w * 3).enumerate() {
            sc.spawn(move || {
                for (i, px) in chunk.chunks_exact_mut(3).enumerate() {
                    let (x, y) = (i % w, band * rows + i / w);
                    let at = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                    let lin = [
                        linear[px[0].index()],
                        linear[px[1].index()],
                        linear[px[2].index()],
                    ];
                    let out = haze.pixel(lin, at);
                    for (v, o) in px.iter_mut().zip(out) {
                        *v = S::put(to_srgb(o.clamp(0.0, 1.0)) * max);
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scene: dark and colorful (low dark channel) in the left half, a
    /// gray "sky" in the top rows; hazed by `t` toward a bluish haze on
    /// the right half (farther), clear on the left. Linear, as a grid.
    fn hazy(w: usize, h: usize) -> (Vec<[f32; 3]>, [f32; 3]) {
        let haze = [0.8, 0.85, 0.95];
        let grid = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if y < h / 6 {
                    return haze;
                }
                // Texture: a dark green and a brown, alternating in
                // squares of a share of the picture, so any size agrees.
                let k = (w / 80).max(1);
                let scene = if (x / k + y / k).is_multiple_of(2) {
                    [0.05, 0.2, 0.04]
                } else {
                    [0.25, 0.12, 0.05]
                };
                let t = if x < w / 2 { 1.0 } else { 0.4 };
                [0, 1, 2].map(|c| scene[c] * t + haze[c] * (1.0 - t))
            })
            .collect();
        (grid, haze)
    }

    fn contrast(v: &[[f32; 3]], w: usize, x0: usize, x1: usize, y0: usize, y1: usize) -> f32 {
        let mut vals = vec![];
        for y in y0..y1 {
            for x in x0..x1 {
                vals.push(luma(v[y * w + x]));
            }
        }
        let lo = vals.iter().copied().fold(f32::MAX, f32::min);
        let hi = vals.iter().copied().fold(f32::MIN, f32::max);
        hi - lo
    }

    fn run(grid: &[[f32; 3]], w: usize, h: usize, amount: f64) -> Vec<[f32; 3]> {
        let cell = (1.0 / w as f32, 1.0 / h as f32);
        let haze = Haze::measure(grid, w, h, cell, amount).unwrap();
        grid.iter()
            .enumerate()
            .map(|(i, &p)| {
                let at = (
                    ((i % w) as f32 + 0.5) / w as f32,
                    ((i / w) as f32 + 0.5) / h as f32,
                );
                haze.pixel(p, at)
            })
            .collect()
    }

    #[test]
    fn finds_the_haze_color() {
        let (w, h) = (240, 160);
        let (grid, color) = hazy(w, h);
        let haze = Haze::measure(&grid, w, h, (1.0 / w as f32, 1.0 / h as f32), 50.0).unwrap();
        for (found, made) in haze.light.iter().zip(color) {
            assert!((found - made).abs() < 0.02, "{:?}", haze.light);
        }
    }

    #[test]
    fn restores_contrast_where_hazy_and_leaves_the_clear_side_nearly_alone() {
        let (w, h) = (240, 160);
        let (grid, _) = hazy(w, h);
        let out = run(&grid, w, h, 100.0);
        let rows = (h / 3, h - 10);
        let far0 = contrast(&grid, w, w / 2 + 20, w - 10, rows.0, rows.1);
        let far1 = contrast(&out, w, w / 2 + 20, w - 10, rows.0, rows.1);
        assert!(far1 > far0 * 1.8, "hazy side: {far0} -> {far1}");
        let near0 = contrast(&grid, w, 10, w / 2 - 20, rows.0, rows.1);
        let near1 = contrast(&out, w, 10, w / 2 - 20, rows.0, rows.1);
        assert!(
            (near1 / near0 - 1.0).abs() < 0.25,
            "clear side: {near0} -> {near1}"
        );
    }

    #[test]
    fn minus_adds_haze() {
        let (w, h) = (240, 160);
        let (grid, _) = hazy(w, h);
        let out = run(&grid, w, h, -100.0);
        let rows = (h / 3, h - 10);
        let near0 = contrast(&grid, w, 10, w / 2 - 20, rows.0, rows.1);
        let near1 = contrast(&out, w, 10, w / 2 - 20, rows.0, rows.1);
        assert!(near1 < near0 * 0.85, "{near0} -> {near1}");
        assert!(Haze::measure(&grid, w, h, (0.01, 0.01), 0.0).is_none());
    }

    #[test]
    fn the_step_runs_on_8_bit_pictures_and_a_preview_agrees_with_the_full_size() {
        // The hazy scene in sRGB at two sizes; the far side's contrast
        // rises alike.
        let to8 = |grid: &[[f32; 3]]| -> Vec<u8> {
            grid.iter()
                .flat_map(|p| p.map(|v| (to_srgb(v.clamp(0.0, 1.0)) * 255.0).round() as u8))
                .collect()
        };
        let lift = |w: usize, h: usize| {
            let (grid, _) = hazy(w, h);
            let mut px = to8(&grid);
            let before: Vec<[f32; 3]> = px
                .chunks_exact(3)
                .map(|p| {
                    [
                        p[0] as f32 / 255.0,
                        p[1] as f32 / 255.0,
                        p[2] as f32 / 255.0,
                    ]
                })
                .collect();
            apply(&mut px, w, h, 80.0);
            let after: Vec<[f32; 3]> = px
                .chunks_exact(3)
                .map(|p| {
                    [
                        p[0] as f32 / 255.0,
                        p[1] as f32 / 255.0,
                        p[2] as f32 / 255.0,
                    ]
                })
                .collect();
            let r = (h / 3, h - h / 16);
            contrast(&after, w, w / 2 + w / 12, w - w / 24, r.0, r.1)
                / contrast(&before, w, w / 2 + w / 12, w - w / 24, r.0, r.1)
        };
        let (small, big) = (lift(480, 320), lift(1440, 960));
        assert!(small > 1.3, "{small}");
        assert!((small - big).abs() / big < 0.2, "{small} vs {big}");
    }
}
