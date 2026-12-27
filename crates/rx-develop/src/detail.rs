//! Sharpening and noise reduction: one tool (SPEC 15.2),
//! set together because each works against the other.
//!
//! - **Noise** is a guided filter (He, Sun and Tang, 2010) with each
//!   channel guiding itself: in a small window it fits the picture as a
//!   straight-line function of itself. Where the window is flat (grain on
//!   a wall), the fit is nearly a constant, so the grain is averaged away;
//!   where it holds an edge, the variance is far above the grain's and the
//!   fit passes the edge through untouched. It costs the same at any
//!   window size, being made of box averages (running sums).
//! - **Sharpen** is an unsharp mask on brightness only: the brightness
//!   minus a Gaussian blur of it is the fine detail, and that, times the
//!   amount, is added to all three channels alike, so edges gain contrast
//!   without colored fringes.
//!
//! - **Color noise** is the same guided filter on color alone, in a wider
//!   window, as color blotches are bigger than grain: red and blue less the
//!   brightness are smoothed, and green is what keeps the brightness.
//!
//! Color noise runs first, then noise, so sharpening does not bring either
//! back up.

use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static SHARPEN: ToolInfo = ToolInfo {
    id: "sharpen",
    version: 1,
    name: "Sharpen and noise",
    group: "pixel",
    summary: "Bring out fine detail, and smooth away grain and color specks.",
    details: "Sharpen raises the contrast of fine detail at the size set by radius, on brightness \
              only, so edges do not pick up colored fringes. Noise smooths grain while sparing \
              edges, and Color noise evens out specks of wrong color, leaving the brightness alone; \
              they run first, so the sharpening does not bring them back. All are set \
              in the photo's own pixels: a preview, being smaller, shows them as the export will \
              look at that size. Zoom in to judge them.",
    params: &[
        ParamInfo {
            name: "sharpen",
            int: true,
            min: 0.0,
            max: 200.0,
            default: 0.0,
            help: "how strongly fine detail is brought out, in percent",
        },
        ParamInfo {
            name: "radius",
            int: false,
            min: 0.5,
            max: 3.0,
            default: 1.0,
            help: "the size of the detail sharpened, in the photo's pixels",
        },
        ParamInfo {
            name: "noise",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 0.0,
            help: "how much grain is smoothed away; edges are spared",
        },
        // Added in 0.19.0. The page leaves out a setting at its default, so
        // only a step that uses it is refused by an older photoRx.
        ParamInfo {
            name: "color_noise",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 0.0,
            help: "how much specks and blotches of color are evened out; brightness stays",
        },
    ],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// The guided filter's window reach, in the photo's pixels.
const NOISE_REACH: f64 = 2.0;
/// The grain (as a share of full scale) that noise 100 smooths away.
const NOISE_LEVEL: f64 = 0.06;
/// The color filter's window reach, in the photo's pixels, and the color
/// noise (as a share of full scale) that 100 smooths away.
const COLOR_REACH: f64 = 6.0;
const COLOR_LEVEL: f64 = 0.1;

/// Sharpen and noise, ready to run.
pub(crate) fn sharpen(amount: f64, radius: f64, noise: f64, color: f64) -> Prepared {
    Prepared::Detail {
        amount: amount / 100.0,
        radius,
        noise: noise / 100.0,
        color: color / 100.0,
    }
}

/// How far sharpen and noise reach, in the picture's pixels (see
/// `Reach`): the noise's guided filter takes two box means, then the
/// sharpening's Gaussian.
pub(crate) fn reach(scale: f64, amount: f64, radius: f64, noise: f64, color: f64) -> usize {
    let mut r = 0;
    if color > 0.0 {
        r += 2 * ((COLOR_REACH * scale).round() as usize).max(1);
    }
    if noise > 0.0 {
        r += 2 * ((NOISE_REACH * scale).round() as usize).max(1);
    }
    let sigma = radius * scale;
    if amount > 0.0 && sigma >= 0.25 {
        r += (3.0 * sigma).ceil() as usize;
    }
    r
}

/// Run sharpen and noise on an RGB picture (see the module documentation).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply<S: Sample>(
    rgb: &mut [S],
    w: usize,
    h: usize,
    scale: f64,
    amount: f64,
    radius: f64,
    noise: f64,
    color: f64,
) {
    if w == 0 || h == 0 {
        return;
    }
    if color > 0.0 {
        let reach = ((COLOR_REACH * scale).round() as usize).max(1);
        denoise_color(rgb, w, h, reach, ((color * COLOR_LEVEL) as f32).powi(2));
    }
    if noise > 0.0 {
        let reach = ((NOISE_REACH * scale).round() as usize).max(1);
        let eps = ((noise * NOISE_LEVEL) as f32).powi(2);
        for c in 0..3 {
            denoise_channel(rgb, w, h, c, reach, eps);
        }
    }
    if amount > 0.0 {
        unsharp(rgb, w, h, radius * scale, amount as f32);
    }
}

/// One channel through a self-guided filter, in place.
fn denoise_channel<S: Sample>(rgb: &mut [S], w: usize, h: usize, c: usize, reach: usize, eps: f32) {
    let max = S::MAX as f32;
    let mut v: Vec<f32> = (0..w * h).map(|i| rgb[i * 3 + c].get() / max).collect();
    self_guided(&mut v, w, h, reach, eps);
    for (p, v) in rgb.chunks_exact_mut(3).zip(v) {
        p[c] = S::put(v * max);
    }
}

/// Brightness, by Rec. 709's weights.
fn luma(p: [f32; 3]) -> f32 {
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}

/// Color through a self-guided filter, the brightness kept: red and blue
/// less the brightness are filtered, side by side, and green follows.
fn denoise_color<S: Sample>(rgb: &mut [S], w: usize, h: usize, reach: usize, eps: f32) {
    let max = S::MAX as f32;
    let apart = |c: usize| -> Vec<f32> {
        rgb.chunks_exact(3)
            .map(|p| {
                let p = [p[0].get() / max, p[1].get() / max, p[2].get() / max];
                p[c] - luma(p)
            })
            .collect()
    };
    let (mut red, mut blue) = (apart(0), apart(2));
    std::thread::scope(|s| {
        s.spawn(|| self_guided(&mut red, w, h, reach, eps));
        self_guided(&mut blue, w, h, reach, eps);
    });
    for ((p, r), b) in rgb.chunks_exact_mut(3).zip(red).zip(blue) {
        let y = luma([p[0].get() / max, p[1].get() / max, p[2].get() / max]);
        let g = -(0.2126 * r + 0.0722 * b) / 0.7152;
        for (v, d) in p.iter_mut().zip([r, g, b]) {
            *v = S::put((y + d) * max);
        }
    }
}

/// Values through a guided filter that guides itself, in place.
fn self_guided(v: &mut [f32], w: usize, h: usize, reach: usize, eps: f32) {
    // The window means of the values and of their squares...
    let mut mean = v.to_vec();
    let mut sq: Vec<f32> = mean.iter().map(|v| v * v).collect();
    box_mean(&mut mean, w, h, reach);
    box_mean(&mut sq, w, h, reach);
    // ...give each window's line, a * value + b (a in `mean`, b in `sq`)...
    for (m, s) in mean.iter_mut().zip(sq.iter_mut()) {
        let var = (*s - *m * *m).max(0.0);
        let a = var / (var + eps);
        *s = *m - a * *m;
        *m = a;
    }
    // ...and each pixel takes the average of the lines through it.
    box_mean(&mut mean, w, h, reach);
    box_mean(&mut sq, w, h, reach);
    for ((v, a), b) in v.iter_mut().zip(mean).zip(sq) {
        *v = a * *v + b;
    }
}

/// Unsharp mask on brightness (Rec. 709 weights), in place.
fn unsharp<S: Sample>(rgb: &mut [S], w: usize, h: usize, sigma: f64, amount: f32) {
    let luma: Vec<f32> = rgb
        .chunks_exact(3)
        .map(|p| 0.2126 * p[0].get() + 0.7152 * p[1].get() + 0.0722 * p[2].get())
        .collect();
    let mut blur = luma.clone();
    gaussian(&mut blur, w, h, sigma);
    for ((p, &y), &b) in rgb.chunks_exact_mut(3).zip(&luma).zip(&blur) {
        let d = amount * (y - b);
        for v in p {
            *v = S::put(v.get() + d);
        }
    }
}

/// Every value replaced by the mean of the (2 * reach + 1)-square around
/// it, the edges extended: along each row by a running sum, then down the
/// columns by adding up the rows around (the reach is small).
/// Up to this reach, a box mean adds each pixel's neighbours directly
/// rather than keeping a running sum along the row.
const DIRECT: usize = 8;

pub(crate) fn box_mean(buf: &mut [f32], w: usize, h: usize, reach: usize) {
    let n = (2 * reach + 1) as f32;
    let mut line = vec![0.0; w];
    for row in buf.chunks_exact_mut(w) {
        line.copy_from_slice(row);
        let at = |i: isize| line[i.clamp(0, w as isize - 1) as usize];
        let r = reach as isize;
        if reach <= DIRECT {
            // Each pixel's own sum, in the same order wherever the row
            // starts, so a part of a picture run alone (the zoomed view)
            // rounds exactly as the whole does.
            for (i, out) in row.iter_mut().enumerate() {
                let i = i as isize;
                *out = (i - r..=i + r).map(at).sum::<f32>() / n;
            }
            continue;
        }
        let mut sum: f32 = (-r..=r).map(at).sum();
        for (i, out) in row.iter_mut().enumerate() {
            *out = sum / n;
            let i = i as isize;
            sum += at(i + r + 1) - at(i - r);
        }
    }
    // Columns a whole row at a time, so memory is read in order.
    columns(buf, w, h, reach, |rows, out| {
        out.fill(0.0);
        for r in rows {
            for (o, v) in out.iter_mut().zip(r.iter()) {
                *o += v;
            }
        }
        out.iter_mut().for_each(|o| *o /= n);
    });
}

/// Run `f` for each row with the rows around it (`reach` either side, the
/// edges extended), as they were before this pass, writing the row's new
/// values. Rows already written are kept aside in a ring of `reach + 1`
/// rows, so the pass needs no second picture.
fn columns(
    buf: &mut [f32],
    w: usize,
    h: usize,
    reach: usize,
    mut f: impl FnMut(&[&[f32]], &mut [f32]),
) {
    let slots = reach + 1;
    let mut ring = vec![0.0; slots * w];
    let mut out = vec![0.0; w];
    for y in 0..h {
        ring[(y % slots) * w..][..w].copy_from_slice(&buf[y * w..][..w]);
        {
            let rows: Vec<&[f32]> = (y as isize - reach as isize..=(y + reach) as isize)
                .map(|k| {
                    let k = k.clamp(0, h as isize - 1) as usize;
                    if k <= y {
                        // Written already (or about to be): the saved copy.
                        &ring[(k % slots) * w..][..w]
                    } else {
                        &buf[k * w..][..w]
                    }
                })
                .collect();
            f(&rows, &mut out);
        }
        buf[y * w..][..w].copy_from_slice(&out);
    }
}

/// A Gaussian blur of `sigma` pixels, rows then columns, the edges
/// extended. Below a quarter of a pixel it changes nothing worth the time.
fn gaussian(buf: &mut [f32], w: usize, h: usize, sigma: f64) {
    if sigma < 0.25 {
        return;
    }
    let reach = (3.0 * sigma).ceil() as usize;
    let mut kernel: Vec<f32> = (-(reach as isize)..=reach as isize)
        .map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32)
        .collect();
    let total: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= total);
    let mut line = vec![0.0; w];
    for row in buf.chunks_exact_mut(w) {
        line.copy_from_slice(row);
        for (i, out) in row.iter_mut().enumerate() {
            let at = |k: usize| line[(i + k).saturating_sub(reach).min(w - 1)];
            *out = kernel.iter().enumerate().map(|(k, wt)| wt * at(k)).sum();
        }
    }
    columns(buf, w, h, reach, |rows, out| {
        out.fill(0.0);
        for (r, wt) in rows.iter().zip(&kernel) {
            for (o, v) in out.iter_mut().zip(r.iter()) {
                *o += wt * v;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gray picture `w` wide: a step from dark to light in the middle,
    /// with a little grain (a fixed pattern) everywhere.
    fn step_with_grain(w: usize, h: usize) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let base = if x < w / 2 { 80 } else { 170 };
                let grain = [0i32, 6, -5, 3, -6, 4, -3, 5][(x * 3 + y * 5) % 8];
                let v = (base + grain) as u8;
                [v, v, v]
            })
            .collect()
    }

    fn spread(rgb: &[u8], w: usize, x0: usize, x1: usize) -> i32 {
        let vals: Vec<i32> = rgb
            .chunks_exact(3)
            .enumerate()
            .filter(|(i, _)| (x0..x1).contains(&(i % w)))
            .map(|(_, p)| p[0] as i32)
            .collect();
        vals.iter().max().unwrap() - vals.iter().min().unwrap()
    }

    #[test]
    fn noise_smooths_grain_but_keeps_the_edge() {
        let (w, h) = (40, 20);
        let mut rgb = step_with_grain(w, h);
        let before = spread(&rgb, w, 2, 15);
        sharpen(0.0, 1.0, 100.0, 0.0).apply(&mut rgb, w, h, 1.0);
        assert!(spread(&rgb, w, 2, 15) * 2 < before, "grain stays");
        // Either side of the edge stays far apart.
        let at = |x: usize| rgb[(10 * w + x) * 3] as i32;
        assert!(
            at(w / 2 + 3) - at(w / 2 - 4) > 70,
            "{} {}",
            at(w / 2 - 4),
            at(w / 2 + 3)
        );
    }

    #[test]
    fn color_noise_evens_out_specks_and_keeps_brightness_and_color_edges() {
        let (w, h) = (60, 30);
        // Red beside blue, equally bright, with specks of color on both.
        let was: Vec<u16> = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let (r, b) = if x < w / 2 { (0.2, -0.1) } else { (-0.15, 0.4) };
                let speck = [0.0f32, 0.03, -0.03, 0.02, -0.02, 0.03, -0.03][(x * 3 + y * 5) % 7];
                let (r, b) = (r + speck, b - speck);
                let g = -(0.2126 * r + 0.0722 * b) / 0.7152;
                [r, g, b].map(|d| ((0.5 + d) * 65535.0) as u16)
            })
            .collect();
        let mut rgb = was.clone();
        sharpen(0.0, 1.0, 0.0, 100.0).apply(&mut rgb, w, h, 1.0);
        let red = |rgb: &[u16], x: usize| rgb[(10 * w + x) * 3] as i32;
        let wide = |rgb: &[u16]| {
            let v: Vec<i32> = (8..20).map(|x| red(rgb, x)).collect();
            v.iter().max().unwrap() - v.iter().min().unwrap()
        };
        assert!(wide(&rgb) * 3 < wide(&was), "{} {}", wide(&rgb), wide(&was));
        assert!(red(&rgb, w / 2 - 2) - red(&rgb, w / 2 + 1) > 15_000);
        for (a, b) in was.chunks_exact(3).zip(rgb.chunks_exact(3)) {
            let y = |p: &[u16]| luma([p[0] as f32, p[1] as f32, p[2] as f32]);
            assert!((y(a) - y(b)).abs() < 3.0);
        }
    }

    #[test]
    fn sharpening_steepens_an_edge_and_leaves_flat_gray_alone() {
        let (w, h) = (20, 4);
        let mut rgb: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let v = if i % w < w / 2 { 100 } else { 150 };
                [v, v, v]
            })
            .collect();
        sharpen(100.0, 1.0, 0.0, 0.0).apply(&mut rgb, w, h, 1.0);
        let at = |x: usize| rgb[(w + x) * 3];
        // Undershoot on the dark side, overshoot on the light side...
        assert!(
            at(w / 2 - 1) < 100 && at(w / 2) > 150,
            "{} {}",
            at(w / 2 - 1),
            at(w / 2)
        );
        // ...and far from the edge, nothing.
        assert_eq!((at(1), at(w - 2)), (100, 150));
        // Gray stays gray: brightness only, no color.
        assert!(rgb.chunks_exact(3).all(|p| p[0] == p[1] && p[1] == p[2]));
    }

    #[test]
    fn box_mean_averages_with_extended_edges() {
        let mut b = vec![0.0, 0.0, 3.0, 0.0, 0.0];
        box_mean(&mut b, 5, 1, 1);
        assert_eq!(b, [0.0, 1.0, 1.0, 1.0, 0.0]);
    }
}
