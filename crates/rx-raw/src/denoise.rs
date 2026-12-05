//! Raw noise reduction (D-67): the raw settings `noise` (luminance) and
//! `color_noise`, each 0 to 100, on the white-balanced camera RGB before
//! anything else is done to it, at the size being drawn.
//!
//! How, in order:
//!
//! 1. **Evening out the noise.** A sensor's noise grows with the light
//!    (shot noise: its spread goes as the square root of the signal). A
//!    square root of each channel makes it about the same everywhere, so
//!    one threshold fits shadows and highlights alike (a variance-
//!    stabilizing transform; Anscombe's, without its constants).
//! 2. **Brightness and color apart.** The three channels become one
//!    brightness and two color differences (`L = (R + 2G + B) / 4`,
//!    `(R - B) / 2`, `(R - 2G + B) / 4`, exactly reversible), so color
//!    blotches can be cleaned harder than brightness grain.
//! 3. **Fine to coarse.** Each is split by the "a trous" wavelet (with
//!    holes): repeated blurs with the B3 spline `[1 4 6 4 1] / 16`, each
//!    twice as wide as the last; the differences between successive blurs
//!    are the detail at 1, 2, 4, 8 and 16 pixels.
//! 4. **Shrinking the detail.** Each detail value is moved toward zero by
//!    a threshold (soft thresholding): noise, small, mostly vanishes; an
//!    edge, large, loses only the threshold. The threshold is the noise's
//!    own spread at that level times the setting, so nothing is tuned per
//!    camera: brightness noise is measured on the finest level (its median
//!    size, robust to edges) and scaled to the others by how white noise
//!    passes through the blurs; color noise, which comes in blotches, is
//!    measured on every level.
//! 5. **Back** through 3, 2 and 1.
//! 6. **The average put back.** Smoothing under a square root lowers the
//!    average once squared back (the square of a mean is less than the
//!    mean of squares, by the variance taken away), most visibly as dark,
//!    noisy areas going darker and shifting in color. Since the square
//!    root evened the noise out, that loss is about the same everywhere:
//!    measured per channel on the sample tiles and added back.
//!
//! The noise is measured on sample tiles of the picture at the size being
//! drawn: a preview, whose pixels average several of the sensor's, holds
//! less noise, and is cleaned less, as the eye would see it. The picture
//! is done in tiles with a margin wider than the coarsest blur reaches,
//! so a 26 MP raw never needs a second full-size copy in floating point,
//! and every tile comes out the same on any number of threads.

use rayon::prelude::*;

/// Detail levels: 1, 2, 4, 8 and 16 pixels.
const LEVELS: usize = 5;
/// A tile's side, without its margin.
pub(crate) const TILE: usize = 256;
/// How far the coarsest blur reaches: 2 x (1 + 2 + 4 + 8 + 16) = 62.
const MARGIN: usize = 64;
/// Added under the square root: the sensor's floor of read noise, so the
/// darkest values do not get an infinite slope.
const FLOOR: f32 = 1e-3;
/// How white noise of spread 1 comes through each level of the B3 a trous
/// split (Starck and Murtagh's table).
const WHITE: [f32; LEVELS] = [0.890, 0.200, 0.086, 0.041, 0.020];
/// Thresholds at full strength, in units of the noise's spread: at 50,
/// brightness is shrunk by its noise's spread once, which keeps fine
/// texture; color, which carries less of a picture's detail, harder.
const LUMA_FULL: f32 = 2.0;
const CHROMA_FULL: f32 = 4.0;
/// The most sample tiles measured, across and down.
const SAMPLES: usize = 4;
/// The median of the absolute value of normal noise, as a share of its
/// spread.
const MAD: f32 = 0.6745;

/// Thresholds for one render: per level, for brightness and the two color
/// differences.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Denoise {
    t: [[f32; LEVELS]; 3],
    /// Added back to each channel, in linear light (step 6).
    lift: [f32; 3],
}

/// Step 1 and 2: white-balanced camera RGB to the even-noise brightness
/// and color differences.
fn split(v: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = v.map(|x| (x.max(0.0) + FLOOR).sqrt());
    [
        (r + 2.0 * g + b) * 0.25,
        (r - b) * 0.5,
        (r - 2.0 * g + b) * 0.25,
    ]
}

/// Steps 2 and 1 backward.
fn join(s: [f32; 3]) -> [f32; 3] {
    let [l, c1, c2] = s;
    [l + c1 + c2, l - c2, l - c1 + c2].map(|y| y.max(0.0) * y.max(0.0) - FLOOR)
}

/// One blur of a channel at the given spacing, across then down, the
/// buffer's edges repeated.
fn blur(src: &[f32], dst: &mut [f32], tmp: &mut [f32], w: usize, h: usize, gap: usize) {
    const K: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let at = |i: isize, n: usize| i.clamp(0, n as isize - 1) as usize;
    let gap = gap as isize;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        for x in 0..w {
            let mut s = 0.0;
            for (k, wk) in K.iter().enumerate() {
                s += wk * row[at(x as isize + (k as isize - 2) * gap, w)];
            }
            tmp[y * w + x] = s;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (k, wk) in K.iter().enumerate() {
                s += wk * tmp[at(y as isize + (k as isize - 2) * gap, h) * w + x];
            }
            dst[y * w + x] = s;
        }
    }
}

/// A channel's detail at each level (`levels[l]`) and what is left
/// (the coarsest blur), from `c`, which is consumed.
fn decompose(mut c: Vec<f32>, w: usize, h: usize) -> ([Vec<f32>; LEVELS], Vec<f32>) {
    let mut next = vec![0.0; w * h];
    let mut tmp = vec![0.0; w * h];
    let levels = std::array::from_fn(|l| {
        blur(&c, &mut next, &mut tmp, w, h, 1 << l);
        let d: Vec<f32> = c.iter().zip(&next).map(|(a, b)| a - b).collect();
        std::mem::swap(&mut c, &mut next);
        d
    });
    (levels, c)
}

/// The median of the absolute values (destroys the order of `v`).
fn median_abs(mut v: Vec<f32>) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    for x in &mut v {
        *x = x.abs();
    }
    let k = v.len() / 2;
    *v.select_nth_unstable_by(k, f32::total_cmp).1
}

impl Denoise {
    /// Measure the noise of a `w` x `h` picture, whose white-balanced
    /// camera RGB `px` gives at any (x, y) inside it, and set the
    /// thresholds for the settings (0 to 1 each). None if both are 0.
    pub(crate) fn measure<F>(px: &F, w: usize, h: usize, luma: f32, chroma: f32) -> Option<Denoise>
    where
        F: Fn(usize, usize) -> [f32; 3] + Sync,
    {
        if luma <= 0.0 && chroma <= 0.0 {
            return None;
        }
        // Sample tiles spread evenly over the picture, in a fixed order.
        let (sw, sh) = (TILE.min(w), TILE.min(h));
        let across = SAMPLES.min(w.div_ceil(TILE));
        let down = SAMPLES.min(h.div_ceil(TILE));
        let spot = |i: usize, n: usize, size: usize, room: usize| {
            if n <= 1 {
                (room - size) / 2
            } else {
                i * (room - size) / (n - 1)
            }
        };
        let tiles: Vec<[Vec<Vec<f32>>; 3]> = (0..across * down)
            .into_par_iter()
            .map(|k| {
                let (x0, y0) = (
                    spot(k % across, across, sw, w),
                    spot(k / across, down, sh, h),
                );
                let mut ch = [vec![0.0; sw * sh], vec![0.0; sw * sh], vec![0.0; sw * sh]];
                for y in 0..sh {
                    for x in 0..sw {
                        let s = split(px(x0 + x, y0 + y));
                        for c in 0..3 {
                            ch[c][y * sw + x] = s[c];
                        }
                    }
                }
                ch.map(|c| {
                    let (levels, _) = decompose(c, sw, sh);
                    // Leave out the tile's edges, where the blurs repeat it.
                    levels
                        .into_iter()
                        .enumerate()
                        .map(|(l, d)| {
                            let m = (2usize << l).min(sw / 4).min(sh / 4);
                            (m..sh - m)
                                .flat_map(|y| d[y * sw + m..y * sw + sw - m].to_vec())
                                .collect()
                        })
                        .collect()
                })
            })
            .collect();
        let spread = |c: usize, l: usize| {
            let all: Vec<f32> = tiles.iter().flat_map(|t| t[c][l].iter().copied()).collect();
            median_abs(all) / MAD
        };
        let luma0 = spread(0, 0) / WHITE[0];
        let mut t = [[0.0; LEVELS]; 3];
        for l in 0..LEVELS {
            t[0][l] = LUMA_FULL * luma * luma0 * WHITE[l];
            for (c, tc) in t.iter_mut().enumerate().skip(1) {
                tc[l] = CHROMA_FULL * chroma * spread(c, l);
            }
        }
        // 6. What cleaning takes from each channel's average, on the same
        // sample tiles, summed in a fixed order.
        let mut d = Denoise { t, lift: [0.0; 3] };
        let lost: Vec<([f64; 3], usize)> = (0..across * down)
            .into_par_iter()
            .map(|k| {
                let (x0, y0) = (
                    spot(k % across, across, sw, w),
                    spot(k / across, down, sh, h),
                );
                let out = d.tile(px, (w, h), (x0, y0), (sw, sh));
                let mut sum = [0f64; 3];
                for (i, o) in out.iter().enumerate() {
                    let v = px(x0 + i % sw, y0 + i / sw);
                    for c in 0..3 {
                        sum[c] += (v[c].max(0.0) - o[c]) as f64;
                    }
                }
                (sum, out.len())
            })
            .collect();
        let (mut sum, mut n) = ([0f64; 3], 0);
        for (s, k) in lost {
            for c in 0..3 {
                sum[c] += s[c];
            }
            n += k;
        }
        d.lift = sum.map(|s| (s / n.max(1) as f64) as f32);
        Some(d)
    }

    /// The tile at `at` (its top left), `size` (at most `TILE` each way),
    /// of a picture `whole` in size, cleaned: its white-balanced camera
    /// RGB, rows in order.
    pub(crate) fn tile<F>(
        &self,
        px: &F,
        whole: (usize, usize),
        at: (usize, usize),
        size: (usize, usize),
    ) -> Vec<[f32; 3]>
    where
        F: Fn(usize, usize) -> [f32; 3],
    {
        let ((w, h), (x0, y0), (tw, th)) = (whole, at, size);
        // The tile and its margin, the picture's edges repeated beyond it.
        let (mx0, my0) = (x0.saturating_sub(MARGIN), y0.saturating_sub(MARGIN));
        let (mx1, my1) = ((x0 + tw + MARGIN).min(w), (y0 + th + MARGIN).min(h));
        let (bw, bh) = (mx1 - mx0, my1 - my0);
        let mut ch = [vec![0.0; bw * bh], vec![0.0; bw * bh], vec![0.0; bw * bh]];
        for y in 0..bh {
            for x in 0..bw {
                let s = split(px(mx0 + x, my0 + y));
                for c in 0..3 {
                    ch[c][y * bw + x] = s[c];
                }
            }
        }
        // 3 to 5, per channel; a channel with nothing to shrink is left as
        // it is.
        let ch = ch.into_iter().enumerate().map(|(c, v)| {
            if self.t[c].iter().all(|&t| t <= 0.0) {
                return v;
            }
            let (levels, mut out) = decompose(v, bw, bh);
            for (l, d) in levels.iter().enumerate() {
                let t = self.t[c][l];
                for (o, &x) in out.iter_mut().zip(d) {
                    *o += x.signum() * (x.abs() - t).max(0.0);
                }
            }
            out
        });
        let ch: Vec<Vec<f32>> = ch.collect();
        let (ox, oy) = (x0 - mx0, y0 - my0);
        let mut res = Vec::with_capacity(tw * th);
        for y in 0..th {
            for x in 0..tw {
                let i = (oy + y) * bw + ox + x;
                let v = join([ch[0][i], ch[1][i], ch[2][i]]);
                res.push([0, 1, 2].map(|c| v[c] + self.lift[c]));
            }
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_and_join_are_exact_reverses() {
        for v in [[0.0, 0.0, 0.0], [0.2, 0.5, 0.9], [1.6, 1.0, 1.2]] {
            let back = join(split(v));
            for c in 0..3 {
                assert!((back[c] - v[c]).abs() < 1e-5, "{v:?} {back:?}");
            }
        }
    }

    /// A picture of a gray step (dark left, light right) with noise from
    /// a fixed generator.
    fn noisy(w: usize, h: usize, spread: f32) -> Vec<[f32; 3]> {
        let mut seed = 12345u32;
        let mut noise = move || {
            // xorshift, then a sum of four for a rough bell curve.
            let mut s = 0.0;
            for _ in 0..4 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                s += seed as f32 / u32::MAX as f32 - 0.5;
            }
            s * spread * 1.73
        };
        (0..w * h)
            .map(|i| {
                let base = if i % w < w / 2 { 0.1 } else { 0.5 };
                [base + noise(), base + noise(), base + noise()]
            })
            .collect()
    }

    fn spread_of(v: &[[f32; 3]], w: usize, x0: usize, x1: usize) -> f32 {
        let vals: Vec<f32> = v
            .iter()
            .enumerate()
            .filter(|(i, _)| (x0..x1).contains(&(i % w)))
            .map(|(_, p)| p[1])
            .collect();
        let mean = vals.iter().sum::<f32>() / vals.len() as f32;
        (vals.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / vals.len() as f32).sqrt()
    }

    #[test]
    fn noise_shrinks_and_the_edge_stays() {
        let (w, h) = (300, 200);
        let pic = noisy(w, h, 0.02);
        let px = |x: usize, y: usize| pic[y * w + x];
        assert!(Denoise::measure(&px, w, h, 0.0, 0.0).is_none());
        let d = Denoise::measure(&px, w, h, 1.0, 1.0).unwrap();
        // The whole picture in tiles, as the render does it.
        let mut out = vec![[0.0; 3]; w * h];
        for y0 in (0..h).step_by(TILE) {
            for x0 in (0..w).step_by(TILE) {
                let (tw, th) = (TILE.min(w - x0), TILE.min(h - y0));
                let t = d.tile(&px, (w, h), (x0, y0), (tw, th));
                for y in 0..th {
                    for x in 0..tw {
                        out[(y0 + y) * w + x0 + x] = t[y * tw + x];
                    }
                }
            }
        }
        // The average kept, dark side and light (step 6).
        let avg = |v: &[[f32; 3]], x0: usize, x1: usize| {
            let k: Vec<f32> = v
                .iter()
                .enumerate()
                .filter(|(i, _)| (x0..x1).contains(&(i % w)))
                .map(|(_, p)| p[1])
                .collect();
            k.iter().sum::<f32>() / k.len() as f32
        };
        assert!((avg(&out, 20, 130) - avg(&pic, 20, 130)).abs() < 0.003);
        assert!((avg(&out, 180, 290) - avg(&pic, 180, 290)).abs() < 0.003);
        // The flat parts, away from the edge: much less noise.
        let before = spread_of(&pic, w, 180, 290);
        let after = spread_of(&out, w, 180, 290);
        assert!(after < before * 0.5, "{before} -> {after}");
        // The step between them is still a step.
        let mean = |x: usize| (0..h).map(|y| out[y * w + x][1]).sum::<f32>() / h as f32;
        assert!((mean(140) - 0.1).abs() < 0.02 && (mean(160) - 0.5).abs() < 0.03);
        assert!(
            mean(152) - mean(147) > 0.3,
            "edge kept: {} {}",
            mean(147),
            mean(152)
        );
    }

    #[test]
    fn a_tile_is_the_same_whatever_is_beside_it() {
        // Tiles are computed alone: the one at (256, 0) from a picture
        // must match itself computed again (no state between tiles), and
        // a clean picture comes through unchanged.
        let (w, h) = (300, 100);
        let clean: Vec<[f32; 3]> = (0..w * h)
            .map(|i| [0.3, 0.3 + (i % w) as f32 * 1e-4, 0.25])
            .collect();
        let px = |x: usize, y: usize| clean[y * w + x];
        let d = Denoise {
            t: [[0.001; LEVELS]; 3],
            lift: [0.0; 3],
        };
        let a = d.tile(&px, (w, h), (256, 0), (44, 100));
        assert_eq!(a, d.tile(&px, (w, h), (256, 0), (44, 100)));
        for (i, p) in a.iter().enumerate() {
            let q = clean[(i / 44) * w + 256 + i % 44];
            assert!((p[1] - q[1]).abs() < 2e-3, "{p:?} {q:?}");
        }
    }
}
