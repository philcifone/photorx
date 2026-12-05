//! Rebuilt highlights (D-67, the raw setting `rebuild_highlights`).
//!
//! Where a channel reached the sensor's white, its true value is unknown.
//! Without this setting, `develop.rs` eases every channel of such a pixel
//! toward the level all three share, which is safe (never pink) but
//! throws away what the other channels still saw: a cloud whose green
//! clipped turns flat white although its red and blue, amplified less,
//! still hold its shape.
//!
//! Rebuilding estimates each clipped channel from the two that did not
//! clip, after darktable's "inpaint opposed" (Hanno Schwalm, 2022), with
//! one change: darktable adds a difference, photoRx multiplies by a
//! ratio, since the same color, brighter, keeps its proportions (skin in
//! sun, clipped in green, is still the warm its edges show).
//!
//! What it can and cannot bring back: the tone curve works channel by
//! channel, so a channel past the sensor's white is past display white
//! too unless the top is raised over it. Rebuilding helps most where
//! green, the channel a white balance amplifies least, clipped first:
//! clouds, skin, bright walls, near-neutral or warm. A deep color
//! clipped in its strongest channel (a red flower) stays as saturated as
//! the screen allows either way.
//!
//! 1. **The color at the edges.** Along the edge of every clipped area,
//!    in pixels that did not clip at all, compare each channel with the
//!    mean of the other two: one ratio per channel for the whole photo
//!    (their sums' ratio, so no one dark pixel can throw it).
//! 2. **Each clipped channel** becomes the mean of the other two times
//!    that ratio, never less than what the sensor recorded, eased in from
//!    90% of its clip point so there is no edge.
//! 3. **Where all three clipped** there is nothing left to rebuild from:
//!    the pixel goes neutral at its brightest rebuilt channel's level,
//!    white, as before, and at least as bright as what was rebuilt
//!    around it (its channels are all at their highest there).
//! 4. **Room above white.** Rebuilt values can be brighter than the
//!    sensor's white. The tone curve's top is raised to the photo's
//!    brightest rebuilt level (its 99.5th percentile, at most a stop up),
//!    so that detail reaches the picture and minus Highlights can pull it
//!    down further; a photo with little clipped keeps its tone.
//!
//! Steps 1 and 4 are measured on a fixed grid over the whole sensor, not
//! at the size being drawn, so the preview and the export agree. Sums are
//! made per row and added in order, so the result is the same on any
//! number of threads.

use rayon::prelude::*;

use crate::math;
use crate::sensor::{SCALE, Sensor};

/// A channel at this share of its clip point or more counts as clipped.
const CLIPPED: f32 = 0.99;
/// From this share of its clip point on, a channel is eased toward its
/// rebuilt value (all the way at `CLIPPED`).
const EASE_FROM: f32 = 0.9;
/// The grid's long side for measuring (about a megapixel at 3:2).
const GRID_LONG: usize = 1200;
/// Which share of the grid's pixels may sit above the raised top.
const TOP_SHARE: f64 = 0.995;
/// The most the top is raised: one stop.
const TOP_MAX: f32 = 2.0;

/// What a render needs to rebuild: per-channel ratios and the raised top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Rebuild {
    /// Each channel against the mean of the other two, at the edges.
    ratio: [f32; 3],
    /// The tone curve's white, as a multiple of the sensor's (1 or more).
    pub(crate) top: f32,
}

/// The mean of the two channels other than `c`.
fn opposed(v: [f32; 3], c: usize) -> f32 {
    let (a, b) = ((c + 1) % 3, (c + 2) % 3);
    (v[a] + v[b]) * 0.5
}

impl Rebuild {
    /// Measure a photo for rebuilding, with the white balance's channel
    /// multipliers (`ratio` against the kept data, `clip` the level each
    /// channel clips at).
    pub(crate) fn measure(sensor: &Sensor, ratio: [f32; 3], clip: [f32; 3]) -> Rebuild {
        let (w, h) = (sensor.width, sensor.height);
        let step = w.max(h).div_ceil(GRID_LONG).max(1);
        let (gw, gh) = (w.div_ceil(step), h.div_ceil(step));
        // The grid: one sensor pixel every `step`, white balanced.
        let grid: Vec<[f32; 3]> = (0..gh)
            .into_par_iter()
            .flat_map_iter(|gy| {
                let y = gy * step;
                (0..gw).map(move |gx| {
                    let i = (y * w + gx * step) * 3;
                    let p = &sensor.data[i..i + 3];
                    [0, 1, 2].map(|c| p[c] as f32 / SCALE * ratio[c])
                })
            })
            .collect();
        let clipped = |v: [f32; 3], c: usize| v[c] >= CLIPPED * clip[c];
        let none_clipped = |v: [f32; 3]| (0..3).all(|c| !clipped(v, c));

        // 1. The ratios along the clipped areas' edges: each channel's sum
        // and the sum of the means opposite it.
        let rows: Vec<([f64; 3], [f64; 3])> = (0..gh)
            .into_par_iter()
            .map(|gy| {
                let (mut sum, mut opp) = ([0f64; 3], [0f64; 3]);
                for gx in 0..gw {
                    let v = grid[gy * gw + gx];
                    if !none_clipped(v) {
                        continue;
                    }
                    let (y0, y1) = (gy.saturating_sub(1), (gy + 1).min(gh - 1));
                    let (x0, x1) = (gx.saturating_sub(1), (gx + 1).min(gw - 1));
                    for c in 0..3 {
                        let edge =
                            (y0..=y1).any(|ny| (x0..=x1).any(|nx| clipped(grid[ny * gw + nx], c)));
                        if edge {
                            sum[c] += v[c] as f64;
                            opp[c] += opposed(v, c) as f64;
                        }
                    }
                }
                (sum, opp)
            })
            .collect();
        let (mut sum, mut opp) = ([0f64; 3], [0f64; 3]);
        for (s, o) in rows {
            for c in 0..3 {
                sum[c] += s[c];
                opp[c] += o[c];
            }
        }
        // No edges (nothing clipped, or all of it): neutral, 1.
        let ratio = [0, 1, 2].map(|c| {
            if opp[c] > 0.0 {
                (sum[c] / opp[c]) as f32
            } else {
                1.0
            }
        });

        // 4. The raised top: the rebuilt grid's brightest levels.
        let mut r = Rebuild { ratio, top: 1.0 };
        let mut levels: Vec<f32> = grid
            .par_iter()
            .map(|&v| {
                let p = r.pixel(v, clip);
                p[0].max(p[1]).max(p[2])
            })
            .collect();
        if !levels.is_empty() {
            let k = ((levels.len() - 1) as f64 * TOP_SHARE) as usize;
            let (_, &mut at, _) = levels.select_nth_unstable_by(k, f32::total_cmp);
            r.top = at.clamp(1.0, TOP_MAX);
        }
        r
    }

    /// One pixel, white balanced (see the module comment, steps 2 and 3).
    pub(crate) fn pixel(&self, v: [f32; 3], clip: [f32; 3]) -> [f32; 3] {
        let share = [0, 1, 2].map(|c| v[c] / clip[c]);
        // A bound on what is made up: a stop over the highest clip point,
        // well past the most the top is raised.
        let most = clip[0].max(clip[1]).max(clip[2]) * TOP_MAX;
        let mut out = v;
        for c in 0..3 {
            let k = math::smoothstep(EASE_FROM, CLIPPED, share[c]);
            if k > 0.0 {
                let rebuilt = (opposed(v, c) * self.ratio[c]).min(most).max(v[c]);
                out[c] = v[c] + k * (rebuilt - v[c]);
            }
        }
        let all = math::smoothstep(EASE_FROM, CLIPPED, share[0].min(share[1]).min(share[2]));
        if all > 0.0 {
            let n = out[0].max(out[1]).max(out[2]);
            out = out.map(|x| x + all * (n - x));
        }
        out
    }
}
