//! Straighten and perspective: turning the picture, and tilting it as if
//! the camera had pointed differently (SPEC 15.2, D-56). Two tools (Phil,
//! 2026-12-04), one warp underneath: each step is a `Warp` with the other
//! tool's settings at zero.
//!
//! **One warp for all three settings.** Turning the picture (straighten) and
//! tilting it up, down or sideways (perspective) are each a rotation of
//! the camera, and a rotation seen through a lens is a *homography*: a
//! 3 x 3 matrix that maps each point of the photo to a point of the new
//! picture, straight lines staying straight. The matrix is `K R K^-1`,
//! where `K` is the lens (a focal length, here the photo's long side,
//! about a 36 mm lens on full frame) and `R` the rotation. Each pixel of
//! the result is looked up through the inverse matrix and read with a
//! bicubic (Catmull-Rom) filter, which keeps fine detail sharper than
//! averaging the four nearest pixels would.
//!
//! **The size stays.** A turned or tilted photo no longer fills its
//! rectangle, so the result is enlarged just enough that its frame (the
//! photo's own width and height) lies inside the moved photo: no empty
//! corners, and the same shape and pixel count as before, as Lightroom's
//! straighten keeps the crop's shape. Keeping the size means masks,
//! placement and the crop, which glitchRx measures against the picture,
//! all still fit (glitchRx D-2). The cost is that the result is enlarged
//! a little: about 5 % for a 2 degree turn of a 3:2 photo.
//!
//! Settings are angles, not pixels, so a preview and the export agree.
//!
//! The matrix is worked out with basic operations alone (`sin_cos`), so a
//! picture comes out the same to the byte on every machine.

use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static STRAIGHTEN: ToolInfo = ToolInfo {
    id: "straighten",
    version: 1,
    name: "Straighten",
    group: "geometry",
    summary: "Level a horizon.",
    details: "Angle turns the photo, clockwise above zero. The photo is enlarged just enough \
              to leave no empty corners, so it keeps its shape and size.",
    params: &[ParamInfo {
        name: "angle",
        int: false,
        min: -45.0,
        max: 45.0,
        default: 0.0,
        help: "the turn, in degrees, clockwise above zero",
    }],
    choices: &[],
    texts: &[],
    curves: &[],
};

pub static PERSPECTIVE: ToolInfo = ToolInfo {
    id: "perspective",
    version: 1,
    name: "Perspective",
    group: "geometry",
    summary: "Stand up walls that lean.",
    details: "Vertical tilts the photo as if the camera had pointed up or down: above zero \
              the top widens, which stands up walls that lean in when shot from below. \
              Horizontal does the same from side to side. The photo is enlarged just enough to \
              leave no empty corners, so it keeps its shape and size.",
    params: &[
        ParamInfo {
            name: "vertical",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "tilt up or down; above zero the top widens",
        },
        ParamInfo {
            name: "horizontal",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "tilt sideways; above zero the right side widens",
        },
    ],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// Straighten, ready to run.
pub(crate) fn straighten(angle: f64) -> Prepared {
    Prepared::Warp(Warp {
        angle,
        vertical: 0.0,
        horizontal: 0.0,
    })
}

/// Perspective, ready to run: tilts as the tool lists them, in percent.
pub(crate) fn perspective(vertical: f64, horizontal: f64) -> Prepared {
    Prepared::Warp(Warp {
        angle: 0.0,
        vertical: vertical / 100.0,
        horizontal: horizontal / 100.0,
    })
}

/// The strongest tilt, at a setting of 1 (or -1): the camera pointed 30
/// degrees up, down or sideways.
const MAX_TILT: f64 = 30.0;

/// A warp, ready to run on a picture of any size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warp {
    /// Clockwise turn, in degrees.
    pub angle: f64,
    /// Up-down tilt, -1 to 1: above 0 the top comes forward and widens
    /// (straightening walls that lean in when shot from below).
    pub vertical: f64,
    /// Side to side, -1 to 1: above 0 the right side comes forward.
    pub horizontal: f64,
}

/// The sine and cosine of an angle in degrees, from basic operations only.
/// The platform's own can differ in the last digit from one machine to
/// another; these do not. As glitchRx's `sin_turns` (its `dsp.rs`), with a
/// series for the cosine too, which is exactly 1 at 0: a setting left alone
/// leaves the matrix alone.
///
/// Worked in turns, where taking off whole circles loses nothing, then
/// folded into a quarter circle, where the series are good to about 1e-16.
fn sin_cos(deg: f64) -> (f64, f64) {
    let t = deg / 360.0;
    let r = t - t.round(); // -0.5 ..= 0.5
    // Past a quarter: sin(x) = sin(pi - x), cos(x) = -cos(pi - x).
    let (a, side) = if r.abs() > 0.25 {
        (0.5 - r.abs(), -1.0)
    } else {
        (r.abs(), 1.0)
    };
    let x = a * std::f64::consts::TAU; // 0 ..= pi/2
    let x2 = x * x;
    // Horner form, innermost first: x - x^3/3! + ... - x^19/19!, and
    // 1 - x^2/2! + ... + x^20/20!.
    let (mut sin, mut cos) = (0.0, 0.0);
    for k in (1..=10).rev() {
        let n = (2 * k) as f64;
        if k < 10 {
            sin = (1.0 - sin) * x2 / ((n + 1.0) * n);
        }
        cos = (1.0 - cos) * x2 / (n * (n - 1.0));
    }
    let sin = x * (1.0 - sin);
    (if r < 0.0 { -sin } else { sin }, side * (1.0 - cos))
}

/// A 3 x 3 matrix, rows first.
pub type Mat = [[f64; 3]; 3];

/// The matrix that changes nothing.
pub const IDENTITY: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The product `a * b`: applied to a point, `b` acts first.
pub fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

/// The inverse, by the adjugate over the determinant; None when there is
/// none (a matrix that flattens the picture).
pub fn invert(m: &Mat) -> Option<Mat> {
    let c =
        |r0: usize, r1: usize, c0: usize, c1: usize| m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
    let adj = [
        [c(1, 2, 1, 2), -c(0, 2, 1, 2), c(0, 1, 1, 2)],
        [-c(1, 2, 0, 2), c(0, 2, 0, 2), -c(0, 1, 0, 2)],
        [c(1, 2, 0, 1), -c(0, 2, 0, 1), c(0, 1, 0, 1)],
    ];
    let det = m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0];
    if det.abs() < 1e-12 {
        return None;
    }
    Some(adj.map(|row| row.map(|v| v / det)))
}

fn transpose(a: &Mat) -> Mat {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in a.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            m[j][i] = *v;
        }
    }
    m
}

/// A camera rotation `r` as seen through a lens of focal length `f`
/// pixels, in pixels from the picture's centre: `K r K^-1`.
fn through_lens(r: &Mat, f: f64) -> Mat {
    let k = [[f, 0.0, 0.0], [0.0, f, 0.0], [0.0, 0.0, 1.0]];
    let k_inv = [[1.0 / f, 0.0, 0.0], [0.0, 1.0 / f, 0.0], [0.0, 0.0, 1.0]];
    mul(&k, &mul(r, &k_inv))
}

/// Where the matrix takes the point `(x, y)` (the projective divide).
fn map(m: &Mat, x: f64, y: f64) -> (f64, f64) {
    let w = m[2][0] * x + m[2][1] * y + m[2][2];
    (
        (m[0][0] * x + m[0][1] * y + m[0][2]) / w,
        (m[1][0] * x + m[1][1] * y + m[1][2]) / w,
    )
}

impl Warp {
    /// Whether the warp changes nothing.
    pub fn is_identity(&self) -> bool {
        self.angle == 0.0 && self.vertical == 0.0 && self.horizontal == 0.0
    }

    /// The camera's rotation: tilt up or down, then sideways, then the turn.
    fn rotation(&self) -> Mat {
        let (sv, cv) = sin_cos(self.vertical * MAX_TILT);
        let (sh, ch) = sin_cos(self.horizontal * MAX_TILT);
        let (sa, ca) = sin_cos(self.angle);
        // About the x axis (rows are y, down), the y axis, and the view.
        let rx = [[1.0, 0.0, 0.0], [0.0, cv, -sv], [0.0, sv, cv]];
        let ry = [[ch, 0.0, sh], [0.0, 1.0, 0.0], [-sh, 0.0, ch]];
        let rz = [[ca, -sa, 0.0], [sa, ca, 0.0], [0.0, 0.0, 1.0]];
        mul(&rz, &mul(&ry, &rx))
    }

    /// The matrix from a result pixel to the photo pixel it is read from,
    /// both in pixels from the top left, for a `w` x `h` picture: the
    /// result frame centred on where the photo's centre lands, shrunk
    /// (that is, the photo enlarged) until it lies inside the moved photo.
    pub fn sampling(&self, w: usize, h: usize) -> Mat {
        let (w, h) = (w as f64, h as f64);
        let f = w.max(h);
        let r = self.rotation();
        // A rotation's inverse is its transpose.
        let (fwd, inv) = (through_lens(&r, f), through_lens(&transpose(&r), f));

        // The photo's corners, moved, clockwise from the top left.
        let (hw, hh) = (w / 2.0, h / 2.0);
        let quad = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| map(&fwd, x, y));
        let centre = map(&fwd, 0.0, 0.0);
        let t = fit(&quad, centre, hw, hh);

        // Result pixel (column, row) -> from the centre, shrunk by t,
        // around the moved centre -> back through the inverse -> photo
        // pixel. As one matrix: translate, scale, translate, inverse,
        // translate.
        let to_centre = [
            [t, 0.0, -t * hw + centre.0],
            [0.0, t, -t * hh + centre.1],
            [0.0, 0.0, 1.0],
        ];
        let from_centre = [[1.0, 0.0, hw], [0.0, 1.0, hh], [0.0, 0.0, 1.0]];
        mul(&from_centre, &mul(&inv, &to_centre))
    }

    /// The part of a `full` picture that the part `out` of the warped one
    /// reads from: its corners mapped back (a straight edge stays straight
    /// through the matrix), with the bicubic's taps around them.
    pub fn source_rect(&self, out: crate::Rect, full: (usize, usize)) -> crate::Rect {
        let (w, h) = full;
        if self.is_identity() || w < 2 || h < 2 {
            return out;
        }
        let m = self.sampling(w, h);
        let (x0, y0, ow, oh) = out;
        let corners = [
            (x0 as f64 + 0.5, y0 as f64 + 0.5),
            ((x0 + ow) as f64 - 0.5, y0 as f64 + 0.5),
            (x0 as f64 + 0.5, (y0 + oh) as f64 - 0.5),
            ((x0 + ow) as f64 - 0.5, (y0 + oh) as f64 - 0.5),
        ]
        .map(|(x, y)| map(&m, x, y));
        let lo = |v: f64| ((v - 0.5).floor() - 2.0).max(0.0) as usize;
        let hi = |v: f64, n: usize| (((v - 0.5).floor() + 3.0).max(0.0) as usize).min(n);
        let sx0 = lo(corners.iter().map(|c| c.0).fold(f64::MAX, f64::min)).min(w - 1);
        let sy0 = lo(corners.iter().map(|c| c.1).fold(f64::MAX, f64::min)).min(h - 1);
        let sx1 = hi(corners.iter().map(|c| c.0).fold(f64::MIN, f64::max), w).max(sx0 + 1);
        let sy1 = hi(corners.iter().map(|c| c.1).fold(f64::MIN, f64::max), h).max(sy0 + 1);
        (sx0, sy0, sx1 - sx0, sy1 - sy0)
    }

    /// The part `out` of the warped picture, from `src`, the part `from`
    /// of the `full` picture before (at least `source_rect(out, full)`).
    /// The same pixels as warping the whole and cutting `out` from it.
    pub fn apply_part<S: Sample>(
        &self,
        src: &[S],
        from: crate::Rect,
        out: crate::Rect,
        full: (usize, usize),
    ) -> Vec<S> {
        let (w, h) = full;
        let (fx, fy, fw, _) = from;
        let (x0, y0, ow, oh) = out;
        if self.is_identity() || w < 2 || h < 2 {
            // Nothing moves: the part as it is.
            let mut v = Vec::with_capacity(ow * oh * 3);
            for y in y0..y0 + oh {
                let row = ((y - fy) * fw + (x0 - fx)) * 3;
                v.extend_from_slice(&src[row..row + ow * 3]);
            }
            return v;
        }
        let m = self.sampling(w, h);
        let mut res = vec![S::put(0.0); ow * oh * 3];
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let rows_each = oh.div_ceil(threads).max(1);
        std::thread::scope(|s| {
            for (band, rows) in res.chunks_mut(rows_each * ow * 3).enumerate() {
                s.spawn(move || {
                    for (r, row) in rows.chunks_exact_mut(ow * 3).enumerate() {
                        let y = (y0 + band * rows_each + r) as f64 + 0.5;
                        for (x, px) in row.chunks_exact_mut(3).enumerate() {
                            let (sx, sy) = map(&m, (x0 + x) as f64 + 0.5, y);
                            bicubic_in(src, from, (w, h), sx - 0.5, sy - 0.5, px);
                        }
                    }
                });
            }
        });
        res
    }

    /// Warp an RGB picture in place (see the module documentation).
    pub fn apply<S: Sample>(&self, rgb: &mut [S], w: usize, h: usize) {
        if self.is_identity() || w < 2 || h < 2 {
            return;
        }
        let m = self.sampling(w, h);
        let src = rgb.to_vec();
        // Rows are independent: split them among the machine's cores. The
        // result is the same however they are split.
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let rows_each = h.div_ceil(threads).max(1);
        std::thread::scope(|s| {
            for (band, out) in rgb.chunks_mut(rows_each * w * 3).enumerate() {
                let src = &src;
                s.spawn(move || {
                    for (r, row) in out.chunks_exact_mut(w * 3).enumerate() {
                        let y = (band * rows_each + r) as f64 + 0.5;
                        for (x, px) in row.chunks_exact_mut(3).enumerate() {
                            // Pixel centres: (0.5, 0.5) is the first.
                            let (sx, sy) = map(&m, x as f64 + 0.5, y);
                            bicubic(src, w, h, sx - 0.5, sy - 0.5, px);
                        }
                    }
                });
            }
        });
    }
}

/// The largest share `t` (at most 1) of the half-frame `hw` x `hh` that,
/// centred on `centre`, lies inside the convex `quad`. A rectangle lies
/// inside a convex shape when its corners do, so each corner is pushed
/// out from the centre until it meets the first edge.
fn fit(quad: &[(f64, f64); 4], centre: (f64, f64), hw: f64, hh: f64) -> f64 {
    let mut t: f64 = 1.0;
    for i in 0..4 {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        // The edge's outward normal: the side away from the centre.
        let mut n = (b.1 - a.1, a.0 - b.0);
        let mut d = n.0 * a.0 + n.1 * a.1;
        if n.0 * centre.0 + n.1 * centre.1 > d {
            n = (-n.0, -n.1);
            d = -d;
        }
        let room = d - (n.0 * centre.0 + n.1 * centre.1);
        for (cx, cy) in [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)] {
            let reach = n.0 * cx + n.1 * cy;
            if reach > 0.0 {
                t = t.min(room / reach);
            }
        }
    }
    t.max(1e-3)
}

/// Catmull-Rom weights for a point `f` (0 to 1) past the second of four
/// samples.
fn weights(f: f64) -> [f64; 4] {
    let (f2, f3) = (f * f, f * f * f);
    [
        0.5 * (-f3 + 2.0 * f2 - f),
        0.5 * (3.0 * f3 - 5.0 * f2 + 2.0),
        0.5 * (-3.0 * f3 + 4.0 * f2 + f),
        0.5 * (f3 - f2),
    ]
}

/// The colour at `(x, y)` in pixel units (0 is the first pixel's centre),
/// from the 4 x 4 pixels around it, the edges extended.
fn bicubic<S: Sample>(src: &[S], w: usize, h: usize, x: f64, y: f64, out: &mut [S]) {
    bicubic_in(src, (0, 0, w, h), (w, h), x, y, out);
}

/// As `bicubic`, from `src` holding only the part `from` of a `full`
/// picture: taps are clamped to the whole picture's edges, then read from
/// the part.
fn bicubic_in<S: Sample>(
    src: &[S],
    from: crate::Rect,
    full: (usize, usize),
    x: f64,
    y: f64,
    out: &mut [S],
) {
    let (fx, fy, fw, fh) = from;
    let (w, h) = full;
    let (x0, y0) = (x.floor(), y.floor());
    let (wx, wy) = (weights(x - x0), weights(y - y0));
    let clamp = |v: f64, n: usize| (v.max(0.0) as usize).min(n - 1);
    let mut acc = [0.0f64; 3];
    for (j, wyj) in wy.iter().enumerate() {
        let sy = clamp(y0 + j as f64 - 1.0, h).clamp(fy, fy + fh - 1);
        let row = (sy - fy) * fw;
        for (i, wxi) in wx.iter().enumerate() {
            let sx = clamp(x0 + i as f64 - 1.0, w).clamp(fx, fx + fw - 1);
            let p = (row + sx - fx) * 3;
            let wt = wxi * wyj;
            for c in 0..3 {
                acc[c] += wt * src[p + c].get() as f64;
            }
        }
    }
    for (o, a) in out.iter_mut().zip(acc) {
        *o = S::put64(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gray picture with a dark line through its centre at `deg` degrees
    /// clockwise from level.
    fn tilted_line(w: usize, h: usize, deg: f64) -> Vec<u8> {
        let (s, c) = sin_cos(deg);
        (0..w * h)
            .flat_map(|i| {
                let x = (i % w) as f64 + 0.5 - w as f64 / 2.0;
                let y = (i / w) as f64 + 0.5 - h as f64 / 2.0;
                // Distance from the line through the centre along (c, s).
                let v = if (x * s - y * c).abs() < 1.5 { 30 } else { 200 };
                [v, v, v]
            })
            .collect()
    }

    /// The row of the darkest pixel in a column.
    fn darkest_row(rgb: &[u8], w: usize, h: usize, x: usize) -> usize {
        (0..h).min_by_key(|&y| rgb[(y * w + x) * 3]).unwrap()
    }

    #[test]
    fn sine_and_cosine_are_right_and_the_same_everywhere() {
        // Against the platform's, which is good to its last digit or so.
        for i in -40_000..=40_000 {
            let deg = i as f64 / 100.0;
            let (s, c) = sin_cos(deg);
            let (ps, pc) = deg.to_radians().sin_cos();
            assert!((s - ps).abs() < 2e-15 && (c - pc).abs() < 2e-15, "{deg}");
        }
        // Nothing set is exactly nothing.
        assert_eq!(sin_cos(0.0), (0.0, 1.0));
        // To the bit, as any machine must give it.
        let bits = |deg: f64| {
            let (s, c) = sin_cos(deg);
            (s.to_bits(), c.to_bits())
        };
        assert_eq!(bits(2.5), (0x3fa6_5547_c469_4e11, 0x3fef_f833_f9da_45f7));
        assert_eq!(bits(-30.0), (0xbfdf_ffff_ffff_ffff, 0x3feb_b67a_e858_4cab));
        assert_eq!(bits(45.0), (0x3fe6_a09e_667f_3bcc, 0x3fe6_a09e_667f_3bcd));
    }

    #[test]
    fn a_matrix_times_its_inverse_is_the_identity() {
        let m = Warp {
            angle: 7.0,
            vertical: 0.4,
            horizontal: -0.2,
        }
        .sampling(600, 400);
        let p = mul(&m, &invert(&m).unwrap());
        for (i, row) in p.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                let want = if i == j { 1.0 } else { 0.0 };
                assert!((v / p[2][2] - want).abs() < 1e-9, "{i},{j}: {v}");
            }
        }
    }

    #[test]
    fn nothing_set_changes_nothing() {
        let w = Warp {
            angle: 0.0,
            vertical: 0.0,
            horizontal: 0.0,
        };
        let mut rgb = tilted_line(30, 20, 10.0);
        let before = rgb.clone();
        w.apply(&mut rgb, 30, 20);
        assert_eq!(rgb, before);
        // And the matrix itself is the identity: no enlarging at all.
        let m = w.sampling(30, 20);
        assert_eq!(map(&m, 3.5, 7.5), (3.5, 7.5));
    }

    #[test]
    fn turning_back_levels_a_tilted_line() {
        let (w, h) = (120, 80);
        // A line 6 degrees clockwise: its ends are 12 rows apart.
        let mut rgb = tilted_line(w, h, 6.0);
        let lean =
            |rgb: &[u8]| darkest_row(rgb, w, h, w - 15) as i32 - darkest_row(rgb, w, h, 15) as i32;
        assert!(lean(&rgb) >= 9, "{}", lean(&rgb));
        Warp {
            angle: -6.0,
            vertical: 0.0,
            horizontal: 0.0,
        }
        .apply(&mut rgb, w, h);
        assert!(lean(&rgb).abs() <= 1, "{}", lean(&rgb));
    }

    #[test]
    fn the_frame_always_lies_inside_the_moved_photo() {
        // Every corner of the result reads from inside the photo, for
        // turns and tilts alike, landscape and portrait.
        for (w, h) in [(300, 200), (200, 300)] {
            for (angle, vertical, horizontal) in [
                (2.0, 0.0, 0.0),
                (-45.0, 0.0, 0.0),
                (0.0, 1.0, 0.0),
                (0.0, -0.6, 0.4),
                (10.0, 0.5, -1.0),
            ] {
                let m = Warp {
                    angle,
                    vertical,
                    horizontal,
                }
                .sampling(w, h);
                for (x, y) in [
                    (0.0, 0.0),
                    (w as f64, 0.0),
                    (w as f64, h as f64),
                    (0.0, h as f64),
                ] {
                    let (sx, sy) = map(&m, x, y);
                    let inside = (-1e-6..=w as f64 + 1e-6).contains(&sx)
                        && (-1e-6..=h as f64 + 1e-6).contains(&sy);
                    assert!(inside, "{angle} {vertical} {horizontal}: ({sx}, {sy})");
                }
            }
        }
    }

    #[test]
    fn tilting_up_widens_the_top() {
        // Above 0, the top comes forward: a column near the left edge at
        // the top reads from further in than the same column at the foot.
        let (w, h) = (300, 200);
        let m = Warp {
            angle: 0.0,
            vertical: 0.5,
            horizontal: 0.0,
        }
        .sampling(w, h);
        let (top, _) = map(&m, 10.0, 5.0);
        let (foot, _) = map(&m, 10.0, 195.0);
        assert!(top > foot + 5.0, "{top} {foot}");
    }

    #[test]
    fn two_degrees_enlarges_a_little() {
        // About 5 % for a 3:2 photo, as the module documentation says.
        let (w, h) = (3000, 2000);
        let m = Warp {
            angle: 2.0,
            vertical: 0.0,
            horizontal: 0.0,
        }
        .sampling(w, h);
        let (a, _) = map(&m, 0.0, 1000.0);
        let (b, _) = map(&m, 3000.0, 1000.0);
        let enlarged = 3000.0 / (b - a);
        assert!((1.03..1.07).contains(&enlarged), "{enlarged}");
    }

    #[test]
    fn catmull_rom_weights_add_to_one_and_hit_the_samples() {
        for f in [0.0, 0.25, 0.5, 0.9] {
            let s: f64 = weights(f).iter().sum();
            assert!((s - 1.0).abs() < 1e-12);
        }
        assert_eq!(weights(0.0), [0.0, 1.0, 0.0, 0.0]);
    }
}
