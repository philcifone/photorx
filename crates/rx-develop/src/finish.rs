//! Vignette and Grain (photoRx 0.13.0, `docs/briefs/export-and-corrections.md`):
//! two finishing steps, a darkening (or lightening) toward the edges and a
//! film-like grain.
//!
//! **Vignette** is worked out in linear light, so darkening the corners
//! dims their light as a lens would, without graying the colors. Its shape
//! is a superellipse around the centre: the "p-norm" distance
//! `(|u|^p + |v|^p)^(1/p)`, a circle at p = 2 and ever squarer as p grows,
//! with `u` and `v` running from -1 to 1 across the area. By default the
//! area is the whole picture; an app that crops after the steps (photoRx's
//! frame) passes the crop with [`Vignette::within`], so the vignette
//! frames what is kept, as other apps' "post-crop" vignette does.
//!
//! **Grain** is value noise: random numbers on a lattice, blended smoothly
//! between lattice points, two octaves (the second, finer, is Roughness).
//! The lattice is laid out in the photo's own pixels and seeded with a
//! fixed number, so the grain is the same at every render, and a preview
//! (a smaller raster) shows the same grain as the export, only averaged:
//! where a lattice cell is smaller than a preview pixel its strength is
//! scaled down, as averaging that many pixels would.

use crate::light::{to_linear, to_srgb};
use crate::{ChoiceInfo, ParamInfo, Prepared, Sample, TextInfo, ToolInfo};

const NO_CHOICES: &[ChoiceInfo] = &[];
const NO_TEXTS: &[TextInfo] = &[];

pub static VIGNETTE: ToolInfo = ToolInfo {
    id: "vignette",
    version: 1,
    name: "Vignette",
    group: "light",
    summary: "Darken or lighten toward the edges.",
    details: "Draws the eye in by darkening the edges (below zero), or lightens them for a \
              brighter, airier frame (above zero). It frames the crop, not the whole photo. \
              Midpoint sets how far in it reaches, Roundness its shape (a circle at 100, the \
              photo's own shape at 0, squarer below), Feather how softly it fades.",
    params: &[
        ParamInfo {
            name: "amount",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "below zero darker edges, above lighter",
        },
        ParamInfo {
            name: "midpoint",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 50.0,
            help: "how far in from the edges it reaches; lower reaches further",
        },
        ParamInfo {
            name: "roundness",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "100 a circle, 0 the photo's shape, below zero squarer",
        },
        ParamInfo {
            name: "feather",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 50.0,
            help: "how softly it fades",
        },
    ],
    choices: NO_CHOICES,
    texts: NO_TEXTS,
    curves: &[],
};

pub static GRAIN: ToolInfo = ToolInfo {
    id: "grain",
    version: 1,
    name: "Grain",
    group: "pixel",
    summary: "Film grain.",
    details: "Adds a fine, even grain, strongest in the midtones as film's is, and the same \
              wherever and whenever the photo is rendered. Size is the grain's size, Roughness \
              how uneven it is. Judge it zoomed to 100%: smaller views show it averaged, as a \
              print or a screen at that size would.",
    params: &[
        ParamInfo {
            name: "amount",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 0.0,
            help: "how strong the grain is",
        },
        ParamInfo {
            name: "size",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 25.0,
            help: "how large each grain is",
        },
        ParamInfo {
            name: "roughness",
            int: true,
            min: 0.0,
            max: 100.0,
            default: 50.0,
            help: "how uneven the grain is",
        },
    ],
    choices: NO_CHOICES,
    texts: NO_TEXTS,
    curves: &[],
};

/// Every row of a picture `width` wide, in parallel bands of whole rows:
/// `f(y, row)`. Small pictures run on this thread.
pub(crate) fn rows<S: Sample>(rgb: &mut [S], width: usize, f: impl Fn(usize, &mut [S]) + Sync) {
    let stride = width * 3;
    if stride == 0 {
        return;
    }
    let height = rgb.len() / stride;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let per_rows = height
        .div_ceil(threads)
        .max((1 << 16) / width.max(1))
        .max(1);
    if per_rows >= height {
        for (y, row) in rgb.chunks_exact_mut(stride).enumerate() {
            f(y, row);
        }
        return;
    }
    std::thread::scope(|s| {
        for (b, band) in rgb.chunks_mut(per_rows * stride).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, row) in band.chunks_exact_mut(stride).enumerate() {
                    f(b * per_rows + i, row);
                }
            });
        }
    });
}

/// Linear light for each stored value of a sample type: a table, as the
/// sRGB curve is too slow to work out per sample.
fn linear_table<S: Sample>() -> Vec<f32> {
    let max = S::MAX as f64;
    (0..=S::MAX)
        .map(|i| to_linear(i as f64 / max) as f32)
        .collect()
}

/// A vignette, ready to run.
#[derive(Debug, Clone, PartialEq)]
pub struct Vignette {
    /// -1 (black edges) to 1 (much lighter).
    amount: f64,
    midpoint: f64,
    roundness: f64,
    feather: f64,
    /// The area it frames, as shares of the picture: x, y, width, height.
    area: (f64, f64, f64, f64),
}

pub(crate) fn vignette(amount: f64, midpoint: f64, roundness: f64, feather: f64) -> Prepared {
    Prepared::Vignette(Vignette {
        amount: amount / 100.0,
        midpoint: midpoint / 100.0,
        roundness: roundness / 100.0,
        feather: feather / 100.0,
        area: (0.0, 0.0, 1.0, 1.0),
    })
}

/// Smoothstep: 0 below `a`, 1 above `b`, an S between.
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Vignette {
    /// Frame `area` (x, y, width, height, as shares of the picture) rather
    /// than the whole picture: the crop, when it is applied after.
    pub fn within(&mut self, area: (f64, f64, f64, f64)) {
        if area.2 > 0.0 && area.3 > 0.0 {
            self.area = area;
        }
    }

    pub fn is_identity(&self) -> bool {
        self.amount == 0.0
    }

    /// How far toward the edge `(x, y)` is: 0 inside, 1 at and past the
    /// falloff's end. Pixel centres, in a `w` x `h` picture.
    fn weight(&self, x: f64, y: f64, w: f64, h: f64) -> f64 {
        let (ax, ay, aw, ah) = self.area;
        let (cx, cy) = ((ax + aw / 2.0) * w, (ay + ah / 2.0) * h);
        let (hw, hh) = ((aw * w / 2.0).max(1.0), (ah * h / 2.0).max(1.0));
        // Round: both half-sizes moved toward their geometric mean, so at
        // 100 the shape is a circle of the area's own size.
        let r = self.roundness.max(0.0);
        let m = (hw * hh).sqrt();
        let u = (x - cx) / (hw + (m - hw) * r);
        let v = (y - cy) / (hh + (m - hh) * r);
        // Squarer below zero: a higher power.
        let p = 2.0 + (-self.roundness).max(0.0) * 6.0;
        let d = (u.abs().powf(p) + v.abs().powf(p)).powf(1.0 / p);
        // The midpoint (0 to 1) moves where the fade starts, from the
        // centre out to just inside the edge; the feather sets its width.
        let start = 0.15 + 0.8 * self.midpoint;
        let width = 0.08 + 1.1 * self.feather;
        smooth(start - width / 2.0, start + width / 2.0, d)
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], width: usize, height: usize) {
        self.apply_at(rgb, width, (0, 0), (width, height));
    }

    /// On a part of a picture `full` in size, its corner at `at`: each
    /// pixel weighed by where it sits in the whole, so the part comes out
    /// as the same part of the whole would.
    pub(crate) fn apply_at<S: Sample>(
        &self,
        rgb: &mut [S],
        width: usize,
        at: (usize, usize),
        full: (usize, usize),
    ) {
        let lin = linear_table::<S>();
        let max = S::MAX as f64;
        let (w, h) = (full.0 as f64, full.1 as f64);
        let (ox, oy) = (at.0 as f64, at.1 as f64);
        rows(rgb, width, |y, row| {
            for (x, px) in row.chunks_exact_mut(3).enumerate() {
                let t = self.weight(ox + x as f64 + 0.5, oy + y as f64 + 0.5, w, h);
                if t <= 0.0 {
                    continue;
                }
                let k = self.amount * t;
                for c in px.iter_mut() {
                    let l = lin[c.index()] as f64;
                    // Darker: the light scaled down, to black at -100.
                    // Lighter: moved toward white, three quarters of the
                    // way at 100.
                    let out = if k < 0.0 {
                        l * (1.0 + k)
                    } else {
                        l + (1.0 - l) * k * 0.75
                    };
                    *c = S::put64(to_srgb(out) * max);
                }
            }
        });
    }
}

/// A grain, ready to run.
#[derive(Debug, Clone, PartialEq)]
pub struct Grain {
    amount: f64,
    size: f64,
    roughness: f64,
}

pub(crate) fn grain(amount: f64, size: f64, roughness: f64) -> Prepared {
    Prepared::Grain(Grain {
        amount: amount / 100.0,
        size: size / 100.0,
        roughness: roughness / 100.0,
    })
}

/// A random number from -1 to 1 for a lattice point: a fixed integer hash
/// (a "squirrel" style mix of multiplies and shifts), so the same point
/// always gives the same number, on every machine.
fn hash(ix: i64, iy: i64, octave: u32) -> f64 {
    let mut n = (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ u64::from(octave).wrapping_mul(0x1656_67B1_9E37_79F9);
    n ^= n >> 33;
    n = n.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    n ^= n >> 33;
    n = n.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    n ^= n >> 33;
    (n >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// Value noise at `(x, y)` in lattice units: the four lattice points
/// around it, blended with a smooth curve so no grid shows.
fn noise(x: f64, y: f64, octave: u32) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (x0 as i64, y0 as i64);
    let a = hash(ix, iy, octave);
    let b = hash(ix + 1, iy, octave);
    let c = hash(ix, iy + 1, octave);
    let d = hash(ix + 1, iy + 1, octave);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

impl Grain {
    pub fn is_identity(&self) -> bool {
        self.amount == 0.0
    }

    /// `scale`: this raster's size beside the photo's (a preview is
    /// smaller); `full`: the photo's long side, in its own pixels.
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], width: usize, scale: f64, full: f64) {
        self.apply_at(rgb, width, (0, 0), scale, full);
    }

    /// On a part of the picture, its corner at `at` (in this raster's
    /// pixels): the grain is fixed to the photo's own pixels, so the part
    /// gets the same grains the whole would have there.
    pub(crate) fn apply_at<S: Sample>(
        &self,
        rgb: &mut [S],
        width: usize,
        at: (usize, usize),
        scale: f64,
        full: f64,
    ) {
        let scale = scale.max(1e-6);
        let (ox, oy) = (at.0 as f64, at.1 as f64);
        // A grain's size in the photo's pixels: from about one pixel to
        // five, for a 6000-pixel photo, and in proportion for others.
        let cell = (1.0 + self.size * 4.0) * (full / 6000.0).max(0.25);
        // Smaller than a pixel of this raster: averaged away in part.
        let seen = (cell * scale).min(1.0);
        let strength = self.amount * 0.16 * seen;
        let rough = self.roughness;
        let max = S::MAX as f64;
        rows(rgb, width, |y, row| {
            // Where this pixel's centre falls in the photo's own pixels.
            let py = (oy + y as f64 + 0.5) / scale / cell;
            for (x, px) in row.chunks_exact_mut(3).enumerate() {
                let pxx = (ox + x as f64 + 0.5) / scale / cell;
                // The grain itself: two octaves, the finer one for texture.
                let g = noise(pxx, py, 0) * 0.85 + noise(pxx * 2.3, py * 2.3, 1) * 0.35;
                // Roughness is unevenness: harder grains (the curve
                // `|g|^(1 - r/2)` lifts the small ones toward the large),
                // gathered into clumps (a slow noise about eight grains
                // across raising and lowering it). At 0 the grain is even.
                let hard = g.signum() * g.abs().powf(1.0 - rough * 0.5);
                let clump = (1.0 + rough * 1.3 * noise(pxx * 0.12, py * 0.12, 2)).max(0.0);
                let n = hard * clump;
                // Strongest in the midtones, as film's: 4 L (1 - L).
                let l = (px[0].get() as f64 * 0.2126
                    + px[1].get() as f64 * 0.7152
                    + px[2].get() as f64 * 0.0722)
                    / max;
                let d = strength * n * (4.0 * l * (1.0 - l)).max(0.15) * max;
                for c in px.iter_mut() {
                    *c = S::put64(c.get() as f64 + d);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much the grain's strength varies from patch to patch: the
    /// spread of the 8 x 8 blocks' own spreads.
    fn unevenness(roughness: f64) -> f64 {
        let (w, h) = (256, 256);
        let mut px = gray(w, h, 128);
        let Prepared::Grain(g) = grain(100.0, 0.0, roughness) else {
            unreachable!()
        };
        g.apply(&mut px, w, 1.0, 6000.0);
        let mut spreads = Vec::new();
        for by in (0..h).step_by(8) {
            for bx in (0..w).step_by(8) {
                let v: Vec<f64> = (0..64)
                    .map(|i| px[((by + i / 8) * w + bx + i % 8) * 3] as f64)
                    .collect();
                let m = v.iter().sum::<f64>() / 64.0;
                spreads.push((v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 64.0).sqrt());
            }
        }
        let m = spreads.iter().sum::<f64>() / spreads.len() as f64;
        (spreads.iter().map(|x| (x - m).powi(2)).sum::<f64>() / spreads.len() as f64).sqrt() / m
    }

    #[test]
    fn rougher_grain_is_more_uneven() {
        let (even, rough) = (unevenness(0.0), unevenness(100.0));
        assert!(rough > even * 1.5, "even {even}, rough {rough}");
    }

    fn gray(w: usize, h: usize, v: u8) -> Vec<u8> {
        vec![v; w * h * 3]
    }

    #[test]
    fn a_dark_vignette_darkens_the_corners_not_the_centre() {
        let (w, h) = (90, 60);
        let mut px = gray(w, h, 180);
        let Prepared::Vignette(v) = vignette(-80.0, 50.0, 0.0, 50.0) else {
            unreachable!()
        };
        v.apply(&mut px, w, h);
        let at = |x: usize, y: usize| px[(y * w + x) * 3];
        assert_eq!(at(45, 30), 180, "the centre is untouched");
        assert!(at(0, 0) < 90, "corner {}", at(0, 0));
        // Gray stays gray.
        assert_eq!(px[0], px[1]);
        assert_eq!(px[1], px[2]);
    }

    #[test]
    fn a_light_vignette_lightens_and_follows_its_area() {
        let (w, h) = (100, 100);
        let mut px = gray(w, h, 60);
        let Prepared::Vignette(mut v) = vignette(60.0, 30.0, 100.0, 20.0) else {
            unreachable!()
        };
        // The left half only: its centre is at x 25.
        v.within((0.0, 0.0, 0.5, 1.0));
        v.apply(&mut px, w, h);
        let at = |x: usize, y: usize| px[(y * w + x) * 3];
        assert_eq!(at(25, 50), 60);
        assert!(at(75, 50) > 120, "outside the area {}", at(75, 50));
    }

    #[test]
    fn grain_is_the_same_every_time_and_centred_on_no_change() {
        let (w, h) = (128, 96);
        let Prepared::Grain(g) = grain(70.0, 30.0, 50.0) else {
            unreachable!()
        };
        let mut a = gray(w, h, 128);
        let mut b = gray(w, h, 128);
        g.apply(&mut a, w, 1.0, 128.0);
        g.apply(&mut b, w, 1.0, 128.0);
        assert_eq!(a, b);
        assert!(a.iter().any(|&v| v != 128));
        let mean = a.iter().map(|&v| v as f64).sum::<f64>() / a.len() as f64;
        assert!((mean - 128.0).abs() < 3.0, "mean {mean}");
        // Monochrome: the three channels move together.
        assert!(a.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));
    }

    #[test]
    fn a_preview_shows_the_grain_weaker_where_it_is_finer_than_a_pixel() {
        let Prepared::Grain(g) = grain(100.0, 0.0, 0.0) else {
            unreachable!()
        };
        let spread = |scale: f64| {
            let (w, h) = (200, 200);
            let mut px = gray(w, h, 128);
            g.apply(&mut px, w, scale, 6000.0);
            px.iter().map(|&v| (v as f64 - 128.0).abs()).sum::<f64>() / px.len() as f64
        };
        assert!(spread(0.2) < spread(1.0) * 0.4);
    }
}
