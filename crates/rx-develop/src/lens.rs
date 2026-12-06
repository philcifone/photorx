//! Lens corrections (photoRx 0.13.0, `docs/briefs/export-and-corrections.md`):
//! distortion, vignetting (the darkening a lens adds toward the corners) and
//! color fringes (lateral chromatic aberration: red and blue focused at
//! slightly different sizes from green, so edges grow colored seams toward
//! the corners).
//!
//! All three are **radial**: they depend only on how far a point is from
//! the centre. A [`LensProfile`] holds them as values at a few radii
//! ("knots", as shares of the half-diagonal, so 1 is a corner), joined by
//! straight lines between, for each plane:
//!
//! - `warp`: for a pixel at radius `r` of the corrected picture, the radius
//!   to read it from is `r * warp(r)`. Below 1 the corners are pulled in
//!   from nearer the centre (straightening barrel distortion), above 1 from
//!   further out. Red and blue have their own warp, so a fringe closes.
//! - `light`: the share of light the lens let through at `r` (1 none lost);
//!   the picture is divided by it, in linear light.
//!
//! A profile comes from the file, where the camera maker stored one
//! ([`LensProfile::fujifilm`], [`LensProfile::dng_opcodes`]; photoRx reads
//! the tags), and the Lens step's own settings add a correction by hand on
//! top. Reading positions are resampled with Catmull-Rom (bicubic), each
//! plane at its own position.

use crate::light::{to_linear, to_srgb};
use crate::{ChoiceInfo, ParamInfo, Prepared, Sample, TextInfo, ToolInfo};

pub static LENS: ToolInfo = ToolInfo {
    id: "lens",
    version: 1,
    name: "Lens",
    group: "pixel",
    summary: "Correct distortion, dark corners and color fringes.",
    details: "From the camera uses the correction the camera maker stored in the file \
              (Fujifilm raws, and DNGs that carry one); the sliders correct by hand, on top. \
              Distortion straightens lines that bow out (above zero) or in (below zero). \
              Vignetting brightens the corners a lens darkened. Red / cyan fringe and Blue / yellow \
              fringe close the colored seams along edges toward the corners. Put it first in the list.",
    params: &[
        ParamInfo {
            name: "distortion",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "above zero straightens lines that bow out (barrel), below those that bow in",
        },
        ParamInfo {
            name: "vignetting",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "above zero brightens dark corners, below darkens them",
        },
        ParamInfo {
            name: "red_cyan",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "closes red or cyan seams along edges",
        },
        ParamInfo {
            name: "blue_yellow",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "closes blue or yellow seams along edges",
        },
    ],
    choices: &[ChoiceInfo {
        name: "camera",
        choices: &["on", "off"],
        help: "the correction the camera stored in the file, where there is one",
    }],
    // The file's correction as the app read it, kept with the step so an
    // edit renders the same wherever it goes (an export, a project).
    texts: &[TextInfo {
        name: "profile",
        kind: "hidden",
        max: 4096,
        help: "the correction read from the file",
    }],
    curves: &[],
};

/// A lens's corrections across the frame. See the module documentation.
#[derive(Debug, Clone, PartialEq)]
pub struct LensProfile {
    /// Radii, as shares of the half-diagonal, rising.
    pub knots: Vec<f64>,
    /// For red, green and blue: the reading radius over the radius.
    pub warp: [Vec<f64>; 3],
    /// The share of light let through.
    pub light: Vec<f64>,
}

/// The value at `r` along knots and values joined by straight lines, flat
/// beyond the ends.
fn along(knots: &[f64], values: &[f64], r: f64) -> f64 {
    match knots.iter().position(|&k| k >= r) {
        None => *values.last().unwrap_or(&1.0),
        Some(0) => values[0],
        Some(i) => {
            let t = (r - knots[i - 1]) / (knots[i] - knots[i - 1]).max(1e-12);
            values[i - 1] + (values[i] - values[i - 1]) * t
        }
    }
}

impl LensProfile {
    /// Fujifilm's three tags (GeometricDistortionParams,
    /// ChromaticAberrationParams, VignettingParams), as their numbers: each
    /// starts with a value of its own and nine knots; distortion follows
    /// with nine percentages (of the radius), the fringes with nine red then
    /// nine blue scales (offsets from 1), the vignetting with nine
    /// percentages of light. This is how darktable reads them (its lens
    /// module's embedded metadata). None when they are not that shape.
    pub fn fujifilm(
        distortion: &[f64],
        fringes: &[f64],
        vignetting: &[f64],
    ) -> Option<LensProfile> {
        const N: usize = 9;
        if distortion.len() < 1 + 2 * N || vignetting.len() < 1 + 2 * N || fringes.len() < 1 + 3 * N
        {
            return None;
        }
        let knots: Vec<f64> = distortion[1..=N].to_vec();
        if knots.windows(2).any(|k| k[1] <= k[0]) || knots.iter().any(|k| !k.is_finite()) {
            return None;
        }
        let green: Vec<f64> = distortion[1 + N..1 + 2 * N]
            .iter()
            .map(|d| 1.0 + d / 100.0)
            .collect();
        let red: Vec<f64> = (0..N)
            .map(|i| green[i] * (1.0 + fringes[1 + N + i]))
            .collect();
        let blue: Vec<f64> = (0..N)
            .map(|i| green[i] * (1.0 + fringes[1 + 2 * N + i]))
            .collect();
        let light: Vec<f64> = vignetting[1 + N..1 + 2 * N]
            .iter()
            .map(|v| (v / 100.0).clamp(0.05, 2.0))
            .collect();
        Some(LensProfile {
            knots,
            warp: [red, green, blue],
            light,
        })
    }

    /// A DNG's OpcodeList3 (the opcodes run on the finished picture): its
    /// WarpRectilinear (opcode 1: per plane, a radial polynomial `kr0 + kr1
    /// r^2 + kr2 r^4 + kr3 r^6` giving the reading radius over the radius)
    /// and FixVignetteRadial (opcode 3: a gain `1 + k0 r^2 + ... + k4
    /// r^10`), with `r` a share of the distance from the centre to the
    /// furthest corner. Sampled at knots, as other profiles are; the
    /// centre's small offsets and the tangential terms are left out. None
    /// without either opcode.
    pub fn dng_opcodes(list: &[u8]) -> Option<LensProfile> {
        let be32 = |at: usize| {
            list.get(at..at + 4)
                .map(|b| u32::from_be_bytes(b.try_into().unwrap()))
        };
        let f64at = |at: usize| {
            list.get(at..at + 8)
                .map(|b| f64::from_be_bytes(b.try_into().unwrap()))
        };
        let count = be32(0)? as usize;
        let mut at = 4;
        let mut warp: Option<[[f64; 4]; 3]> = None;
        let mut gain: Option<[f64; 5]> = None;
        for _ in 0..count.min(64) {
            let (id, size) = (be32(at)?, be32(at + 12)? as usize);
            let body = at + 16;
            match id {
                1 => {
                    let planes = be32(body)? as usize;
                    if planes == 0 || planes > 4 {
                        return None;
                    }
                    let mut k = [[0.0; 4]; 3];
                    for (c, plane) in k.iter_mut().enumerate() {
                        // One set for all planes, or one each.
                        let p = if planes == 1 { 0 } else { c.min(planes - 1) };
                        let base = body + 4 + p * 6 * 8;
                        for (j, v) in plane.iter_mut().enumerate() {
                            *v = f64at(base + j * 8)?;
                        }
                    }
                    warp = Some(k);
                }
                3 => {
                    let mut k = [0.0; 5];
                    for (j, v) in k.iter_mut().enumerate() {
                        *v = f64at(body + j * 8)?;
                    }
                    gain = Some(k);
                }
                _ => {}
            }
            at = body + size;
        }
        if warp.is_none() && gain.is_none() {
            return None;
        }
        let knots: Vec<f64> = (0..=24).map(|i| i as f64 * 0.05).collect();
        let poly = |k: &[f64; 4], r: f64| {
            let r2 = r * r;
            k[0] + k[1] * r2 + k[2] * r2 * r2 + k[3] * r2 * r2 * r2
        };
        let plane = |c: usize| -> Vec<f64> {
            match &warp {
                Some(k) => knots.iter().map(|&r| poly(&k[c], r)).collect(),
                None => vec![1.0; knots.len()],
            }
        };
        let light = match gain {
            Some(k) => knots
                .iter()
                .map(|&r| {
                    let r2 = r * r;
                    let g = 1.0
                        + k[0] * r2
                        + k[1] * r2.powi(2)
                        + k[2] * r2.powi(3)
                        + k[3] * r2.powi(4)
                        + k[4] * r2.powi(5);
                    (1.0 / g.max(0.05)).clamp(0.05, 2.0)
                })
                .collect(),
            None => vec![1.0; knots.len()],
        };
        Some(LensProfile {
            warp: [plane(0), plane(1), plane(2)],
            knots,
            light,
        })
    }

    fn is_identity(&self) -> bool {
        self.light.iter().all(|&v| v == 1.0) && self.warp.iter().flatten().all(|&v| v == 1.0)
    }

    /// As text for the step's `profile` setting: five lists of numbers
    /// (knots, red, green, blue, light), each joined by commas, joined by
    /// semicolons.
    pub fn to_text(&self) -> String {
        let list = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{x:.6}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        [
            &self.knots,
            &self.warp[0],
            &self.warp[1],
            &self.warp[2],
            &self.light,
        ]
        .map(|v| list(v))
        .join(";")
    }

    /// Read [`LensProfile::to_text`]'s text back; None when it is not that
    /// shape (lists of the same length, knots rising, sane values).
    pub fn from_text(text: &str) -> Option<LensProfile> {
        let lists: Vec<Vec<f64>> = text
            .split(';')
            .map(|l| {
                l.split(',')
                    .map(|x| x.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
                    .collect()
            })
            .collect::<Option<_>>()?;
        let [knots, r, g, b, light]: [Vec<f64>; 5] = lists.try_into().ok()?;
        let n = knots.len();
        let sane =
            |v: &[f64], lo: f64, hi: f64| v.len() == n && v.iter().all(|x| (lo..=hi).contains(x));
        if !(2..=64).contains(&n)
            || knots.windows(2).any(|k| k[1] <= k[0])
            || !sane(&r, 0.5, 1.5)
            || !sane(&g, 0.5, 1.5)
            || !sane(&b, 0.5, 1.5)
            || !sane(&light, 0.05, 2.0)
        {
            return None;
        }
        Some(LensProfile {
            knots,
            warp: [r, g, b],
            light,
        })
    }
}

/// The Lens step, ready to run.
#[derive(Debug, Clone, PartialEq)]
pub struct Lens {
    /// Whether to use the file's correction.
    pub camera: bool,
    /// The file's correction, given by the app ([`Lens::with_profile`]).
    profile: Option<LensProfile>,
    /// By hand, as -1 to 1.
    distortion: f64,
    vignetting: f64,
    red: f64,
    blue: f64,
}

pub(crate) fn lens(
    camera: bool,
    distortion: f64,
    vignetting: f64,
    red: f64,
    blue: f64,
) -> Prepared {
    Prepared::Lens(Box::new(Lens {
        camera,
        profile: None,
        distortion: distortion / 100.0,
        vignetting: vignetting / 100.0,
        red: red / 100.0,
        blue: blue / 100.0,
    }))
}

/// How far the strongest hand distortion moves a corner: 15 % of its
/// radius.
const MAX_DISTORTION: f64 = 0.15;
/// The strongest hand fringe: 0.25 % of the radius, about 8 pixels at the
/// corner of a 24 MP photo.
const MAX_FRINGE: f64 = 0.0025;

impl Lens {
    /// Give the file's correction (when the step uses it): photoRx reads
    /// it from the photo.
    pub fn with_profile(&mut self, profile: Option<LensProfile>) {
        self.profile = if self.camera { profile } else { None };
    }

    pub fn is_identity(&self) -> bool {
        self.distortion == 0.0
            && self.vignetting == 0.0
            && self.red == 0.0
            && self.blue == 0.0
            && self.profile.as_ref().is_none_or(LensProfile::is_identity)
    }

    /// The reading radius over the radius at `r`, for plane `c`, before the
    /// fit to the frame.
    fn warp(&self, c: usize, r: f64) -> f64 {
        let camera = self
            .profile
            .as_ref()
            .map_or(1.0, |p| along(&p.knots, &p.warp[c], r));
        // Barrel corrected (above zero): the corners read from nearer in.
        let hand = 1.0 - self.distortion * MAX_DISTORTION * r * r;
        let fringe = match c {
            0 => 1.0 + self.red * MAX_FRINGE,
            2 => 1.0 + self.blue * MAX_FRINGE,
            _ => 1.0,
        };
        camera * hand * fringe
    }

    /// The light gain at `r` (multiplied, in linear light).
    fn gain(&self, r: f64) -> f64 {
        let camera = self
            .profile
            .as_ref()
            .map_or(1.0, |p| 1.0 / along(&p.knots, &p.light, r).max(0.05));
        camera * (1.0 + self.vignetting * r * r).max(0.0)
    }

    /// Whether any plane is moved (otherwise only the light changes).
    fn moves(&self) -> bool {
        self.distortion != 0.0
            || self.red != 0.0
            || self.blue != 0.0
            || self
                .profile
                .as_ref()
                .is_some_and(|p| p.warp.iter().flatten().any(|&v| v != 1.0))
    }

    /// The enlargement that keeps the frame filled: if any plane reads from
    /// beyond the picture at the edge of the frame, every reading radius is
    /// shrunk until none does.
    fn fit(&self, w: f64, h: f64) -> f64 {
        let diag = (w * w + h * h).sqrt() / 2.0;
        let mut worst: f64 = 1.0;
        // Along the frame's edges: how far out each point reads, against
        // how far the picture reaches in that direction.
        for i in 0..=64 {
            let t = i as f64 / 64.0;
            for (x, y) in [(t * w / 2.0, h / 2.0), (w / 2.0, t * h / 2.0)] {
                let r = (x * x + y * y).sqrt() / diag;
                for c in 0..3 {
                    let k = self.warp(c, r);
                    // Reading (x k, y k): inside while both stay in half the
                    // frame's width and height.
                    worst = worst.max(k);
                }
            }
        }
        1.0 / worst
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], width: usize, height: usize) {
        if self.is_identity() {
            return;
        }
        let (w, h) = (width as f64, height as f64);
        let (cx, cy) = (w / 2.0, h / 2.0);
        let diag = (w * w + h * h).sqrt() / 2.0;
        let max = S::MAX as f64;
        let lin: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / max) as f32)
            .collect();
        let fit = if self.moves() { self.fit(w, h) } else { 1.0 };
        let src = if self.moves() {
            rgb.to_vec()
        } else {
            Vec::new()
        };
        crate::finish::rows(rgb, width, |y, row| {
            let dy = y as f64 + 0.5 - cy;
            for (x, px) in row.chunks_exact_mut(3).enumerate() {
                let dx = x as f64 + 0.5 - cx;
                let r = (dx * dx + dy * dy).sqrt() / diag;
                if !src.is_empty() {
                    for (c, v) in px.iter_mut().enumerate() {
                        let k = self.warp(c, r) * fit;
                        // Pixel units with 0 at the first pixel's centre.
                        *v = S::put64(sample(
                            &src,
                            width,
                            height,
                            c,
                            cx + dx * k - 0.5,
                            cy + dy * k - 0.5,
                        ));
                    }
                }
                let g = self.gain(r * fit);
                if g != 1.0 {
                    for v in px.iter_mut() {
                        let l = lin[v.index()] as f64 * g;
                        *v = S::put64(to_srgb(l.min(1.0)) * max);
                    }
                }
            }
        });
    }
}

/// One plane's value at `(x, y)` by Catmull-Rom, the edges extended.
fn sample<S: Sample>(src: &[S], w: usize, h: usize, c: usize, x: f64, y: f64) -> f64 {
    let weights = |f: f64| {
        let (f2, f3) = (f * f, f * f * f);
        [
            0.5 * (-f3 + 2.0 * f2 - f),
            0.5 * (3.0 * f3 - 5.0 * f2 + 2.0),
            0.5 * (-3.0 * f3 + 4.0 * f2 + f),
            0.5 * (f3 - f2),
        ]
    };
    let (x0, y0) = (x.floor(), y.floor());
    let (wx, wy) = (weights(x - x0), weights(y - y0));
    let clamp = |v: f64, n: usize| (v.max(0.0) as usize).min(n - 1);
    let mut acc = 0.0;
    for (j, wyj) in wy.iter().enumerate() {
        let sy = clamp(y0 + j as f64 - 1.0, h);
        for (i, wxi) in wx.iter().enumerate() {
            let sx = clamp(x0 + i as f64 - 1.0, w);
            acc += wxi * wyj * src[(sy * w + sx) * 3 + c].get() as f64;
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prepared(camera: bool, d: f64, v: f64, r: f64, b: f64) -> Lens {
        match lens(camera, d, v, r, b) {
            Prepared::Lens(l) => *l,
            _ => unreachable!(),
        }
    }

    #[test]
    fn fujifilm_params_read_as_darktable_reads_them() {
        // The X100V fixture's numbers (exiftool), shortened to the shape.
        let knots = [
            0.3535, 0.5, 0.6127, 0.7070, 0.7908, 0.8662, 0.9352, 1.0, 1.0606,
        ];
        let mut dist = vec![416.5];
        dist.extend(knots);
        dist.extend([0.0; 9]);
        let mut ca = vec![416.5];
        ca.extend(knots);
        ca.extend([0.0007; 9]);
        ca.extend([-0.0004; 9]);
        ca.push(416.5);
        let mut vig = vec![416.5];
        vig.extend(knots);
        vig.extend([95.7, 91.8, 87.9, 84.7, 81.2, 78.0, 74.9, 72.2, 69.6]);
        let p = LensProfile::fujifilm(&dist, &ca, &vig).unwrap();
        assert!((along(&p.knots, &p.light, 1.0) - 0.722).abs() < 1e-9);
        assert!((along(&p.knots, &p.warp[0], 0.5) - 1.0007).abs() < 1e-9);
        assert_eq!(along(&p.knots, &p.warp[1], 0.5), 1.0);
        // Short or out of order: none.
        assert!(LensProfile::fujifilm(&dist[..5], &ca, &vig).is_none());
    }

    #[test]
    fn dng_warp_rectilinear_is_sampled_from_its_polynomial() {
        // One opcode, WarpRectilinear, one plane: kr0 1, kr1 -0.1.
        let mut b = Vec::new();
        b.extend(1u32.to_be_bytes()); // count
        b.extend(1u32.to_be_bytes()); // id
        b.extend(0x0103_0000u32.to_be_bytes()); // version
        b.extend(1u32.to_be_bytes()); // flags
        b.extend((4 + 6 * 8 + 16u32).to_be_bytes()); // size
        b.extend(1u32.to_be_bytes()); // planes
        for v in [1.0f64, -0.1, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5] {
            b.extend(v.to_be_bytes());
        }
        let p = LensProfile::dng_opcodes(&b).unwrap();
        assert!((along(&p.knots, &p.warp[1], 1.0) - 0.9).abs() < 1e-9);
        assert!((along(&p.knots, &p.warp[0], 0.5) - 0.975).abs() < 1e-9);
        assert!(p.light.iter().all(|&v| v == 1.0));
        assert!(LensProfile::dng_opcodes(&[0, 0, 0, 0]).is_none());
    }

    #[test]
    fn vignetting_brightens_the_corners_only() {
        let (w, h) = (60, 40);
        let mut px = vec![100u8; w * h * 3];
        prepared(false, 0.0, 80.0, 0.0, 0.0).apply(&mut px, w, h);
        let at = |x: usize, y: usize| px[(y * w + x) * 3];
        assert!((at(30, 20) as i32 - 100).abs() <= 1);
        assert!(at(0, 0) > 125, "corner {}", at(0, 0));
    }

    #[test]
    fn a_fringe_moves_red_and_leaves_green_and_the_centre() {
        // A vertical white line near the right edge on black.
        let (w, h) = (200, 20);
        let mut px = vec![0u8; w * h * 3];
        for y in 0..h {
            for c in 0..3 {
                px[(y * w + 180) * 3 + c] = 255;
            }
        }
        let before = px.clone();
        prepared(false, 0.0, 0.0, 100.0, 0.0).apply(&mut px, w, h);
        let row = 10 * w * 3;
        let red: Vec<u8> = (0..w).map(|x| px[row + x * 3]).collect();
        let green: Vec<u8> = (0..w).map(|x| px[row + x * 3 + 1]).collect();
        let orig: Vec<u8> = (0..w).map(|x| before[row + x * 3 + 1]).collect();
        assert_ne!(red, green, "red moved");
        // Green moves only by the fit, which is the same for all planes.
        let peak = |v: &[u8]| v.iter().enumerate().max_by_key(|p| p.1).unwrap().0;
        assert!(peak(&red) < peak(&green) || peak(&red) == peak(&green));
        assert!(peak(&green).abs_diff(peak(&orig)) <= 1);
    }

    #[test]
    fn the_frame_stays_filled_whichever_way_it_bends() {
        for d in [-100.0, 100.0] {
            let (w, h) = (90, 60);
            let mut px = vec![200u8; w * h * 3];
            prepared(false, d, 0.0, 0.0, 0.0).apply(&mut px, w, h);
            // No dark edge: every pixel still reads the gray.
            assert!(px.iter().all(|&v| v >= 198), "{d}");
        }
    }

    #[test]
    fn a_profile_survives_its_text_and_bad_text_is_refused() {
        let p = LensProfile {
            knots: vec![0.0, 0.5, 1.0],
            warp: [
                vec![1.0, 1.001, 1.002],
                vec![1.0; 3],
                vec![1.0, 0.999, 0.998],
            ],
            light: vec![1.0, 0.9, 0.7],
        };
        assert_eq!(LensProfile::from_text(&p.to_text()), Some(p));
        for bad in [
            "",
            "1,2;3",
            "0,1;1,1;1,1;1,1;1",
            "1,0;1,1;1,1;1,1;1,1",
            "0,1;9,9;1,1;1,1;1,1",
        ] {
            assert!(LensProfile::from_text(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn camera_off_ignores_the_profile() {
        let mut l = prepared(false, 0.0, 0.0, 0.0, 0.0);
        l.with_profile(Some(LensProfile {
            knots: vec![0.0, 1.0],
            warp: [vec![1.0, 1.0], vec![1.0, 1.0], vec![1.0, 1.0]],
            light: vec![1.0, 0.5],
        }));
        assert!(l.is_identity());
    }
}
