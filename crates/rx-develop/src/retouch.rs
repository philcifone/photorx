//! Retouch: spot healing and cloning (photoRx 0.13.0,
//! `docs/briefs/export-and-corrections.md`).
//!
//! A spot is a circle on the picture and a source circle of the same size
//! elsewhere. **Clone** copies the source as it is. **Heal** copies the
//! source's texture but keeps the spot's own light and color: the result
//! is the source plus a smooth correction that makes it meet the
//! surroundings exactly at the circle's edge. That is the solution of
//! Poisson ("seamless") cloning, and inside a circle it has a closed form:
//! the correction is the harmonic function with the edge's differences as
//! its boundary values, which the Poisson integral gives directly,
//!
//! ```text
//! u(rho, theta) = 1/2pi  integral  (R^2 - rho^2) / (R^2 + rho^2 - 2 R rho cos(theta - phi))  f(phi) dphi
//! ```
//!
//! summed here over points around the edge, so no iterative solve is
//! needed.
//!
//! Spots are stored as text, as shares of the picture, so they keep their
//! place at any size: `h 0.4123 0.5521 0.0210 0.4502 0.5521; c ...` (Heal
//! or Clone; the spot's centre as shares of the width and height; its
//! radius as a share of the long edge; the source's centre), then, when
//! not the defaults, its feather (the soft edge, a share of the radius,
//! default 0.3) and opacity (0 to 1, default 1). They run in order, each
//! on the picture the ones before it left.

use crate::{ParamInfo, Prepared, Sample, TextInfo, ToolInfo};

pub static RETOUCH: ToolInfo = ToolInfo {
    id: "retouch",
    version: 1,
    name: "Retouch",
    group: "pixel",
    summary: "Remove dust and small blemishes.",
    details: "Place spots on the photo: each takes its texture from a source nearby that \
              photoRx picks. Heal blends the source into the spot's own light and color, \
              which hides dust; Clone copies it as it is. Drag a circle to move it, its \
              edge to size it. With the brush, paint along a hair or a wire: the \
              stroke copies a source beside it.",
    params: &[] as &[ParamInfo],
    choices: &[],
    texts: &[TextInfo {
        name: "spots",
        kind: "spots",
        // Room for strokes: a hundred of them at thirty points each.
        max: 131_072,
        help: "the spots, placed on the photo",
    }],
    curves: &[],
};

/// The most spots one step holds.
pub const MAX_SPOTS: usize = 400;
/// The largest radius, as a share of the long edge.
pub const MAX_RADIUS: f64 = 0.25;

/// One spot. Positions are shares of the picture's width and height; the
/// radius is a share of its long edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Spot {
    pub heal: bool,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub sx: f64,
    pub sy: f64,
    /// The soft edge, as a share of the radius.
    pub feather: f64,
    /// How much of the result shows, 0 to 1.
    pub opacity: f64,
    /// A brush stroke's points after the first, which is `(x, y)`; empty for
    /// a round spot. A stroke only clones: every point of it copies from the
    /// same distance away, `(sx - x, sy - y)`.
    pub path: Vec<(f64, f64)>,
}

/// The most points one stroke holds.
pub const MAX_POINTS: usize = 512;

/// A spot's soft edge unless set.
pub const DEFAULT_FEATHER: f64 = 0.3;

/// Read a step's `spots` text. An empty text is no spots.
pub fn read_spots(text: &str) -> Result<Vec<Spot>, String> {
    let mut out = Vec::new();
    for (i, part) in text
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .enumerate()
    {
        let bad = || {
            format!(
                "spot {}: expected h or c and five or seven numbers, or b, seven numbers and points",
                i + 1
            )
        };
        let mut f = part.split_whitespace();
        let (heal, stroke) = match f.next() {
            Some("h") => (true, false),
            Some("c") => (false, false),
            Some("b") => (false, true),
            _ => return Err(bad()),
        };
        let n: Vec<f64> = f
            .map(|v| v.parse::<f64>().map_err(|_| bad()))
            .collect::<Result<_, _>>()?;
        // A stroke's own numbers are a spot's, all seven; its points follow.
        let (n, rest) = if stroke {
            n.split_at_checked(7).ok_or_else(bad)?
        } else {
            (&n[..], &[][..])
        };
        if rest.len() % 2 != 0 || stroke == rest.is_empty() {
            return Err(bad());
        }
        if rest.len() / 2 >= MAX_POINTS {
            return Err(format!("spot {}: at most {MAX_POINTS} points", i + 1));
        }
        let path: Vec<(f64, f64)> = rest.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        // Moved toward an edge, a long stroke may run well past it.
        let near = |v: f64| v.is_finite() && (-1.0..=2.0).contains(&v);
        if !path.iter().all(|&(x, y)| near(x) && near(y)) {
            return Err(format!("spot {}: out of range", i + 1));
        }
        let (x, y, r, sx, sy, feather, opacity) = match *n {
            [x, y, r, sx, sy] => (x, y, r, sx, sy, DEFAULT_FEATHER, 1.0),
            [x, y, r, sx, sy, f, o] => (x, y, r, sx, sy, f, o),
            _ => return Err(bad()),
        };
        if !((0.0..=1.0).contains(&feather) && (0.0..=1.0).contains(&opacity)) {
            return Err(format!("spot {}: feather and opacity run 0 to 1", i + 1));
        }
        let share = |v: f64| v.is_finite() && (-0.5..=1.5).contains(&v);
        if !(share(x)
            && share(y)
            && share(sx)
            && share(sy)
            && r.is_finite()
            && r > 0.0
            && r <= MAX_RADIUS)
        {
            return Err(format!("spot {}: out of range", i + 1));
        }
        out.push(Spot {
            heal,
            x,
            y,
            r,
            sx,
            sy,
            feather,
            opacity,
            path,
        });
    }
    if out.len() > MAX_SPOTS {
        return Err(format!("at most {MAX_SPOTS} spots"));
    }
    Ok(out)
}

/// Spots as the step's text, to four places (a 0.6 pixel step on a 6000
/// pixel photo).
pub fn write_spots(spots: &[Spot]) -> String {
    spots
        .iter()
        .map(|s| {
            let base = format!(
                "{} {:.4} {:.4} {:.4} {:.4} {:.4}",
                match (s.path.is_empty(), s.heal) {
                    (false, _) => "b",
                    (_, true) => "h",
                    _ => "c",
                },
                s.x,
                s.y,
                s.r,
                s.sx,
                s.sy
            );
            // Feather and opacity only when not the defaults.
            if !s.path.is_empty() {
                let points: String = s
                    .path
                    .iter()
                    .map(|(x, y)| format!(" {x:.4} {y:.4}"))
                    .collect();
                format!("{base} {:.2} {:.2}{points}", s.feather, s.opacity)
            } else if s.feather == DEFAULT_FEATHER && s.opacity == 1.0 {
                base
            } else {
                format!("{base} {:.2} {:.2}", s.feather, s.opacity)
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The Retouch step, ready to run.
#[derive(Debug, Clone, PartialEq)]
pub struct Retouch {
    pub spots: Vec<Spot>,
}

pub(crate) fn retouch(text: &str) -> Result<Prepared, String> {
    Ok(Prepared::Retouch(Retouch {
        spots: read_spots(text)?,
    }))
}

/// A pixel position to read, bilinear, one plane, the edges extended.
fn bilinear<S: Sample>(src: &[S], w: usize, h: usize, c: usize, x: f64, y: f64) -> f64 {
    let x = x.clamp(0.0, (w - 1) as f64);
    let y = y.clamp(0.0, (h - 1) as f64);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f64, y - y0 as f64);
    let at = |x: usize, y: usize| src[(y * w + x) * 3 + c].get() as f64;
    let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
    let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
    top * (1.0 - fy) + bottom * fy
}

/// How much of the result shows at `d`, a share of the radius: all of it
/// inside `1 - soft`, fading to none at the edge (smoothstep). A soft
/// edge of 0 is still a pixel or so wide, so no hard seam shows.
fn feather(d: f64, soft: f64, r: f64) -> f64 {
    let soft = soft.max(1.5 / r.max(1.0));
    let t = ((1.0 - d) / soft).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Retouch {
    pub fn is_identity(&self) -> bool {
        self.spots.is_empty()
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], width: usize, height: usize) {
        if width < 2 || height < 2 {
            return;
        }
        let long = width.max(height) as f64;
        for s in &self.spots {
            if !s.path.is_empty() {
                stroke(s, rgb, width, height);
                continue;
            }
            let r = (s.r * long).max(1.0);
            // Pixel units with 0 at the first pixel's centre.
            let (cx, cy) = (s.x * width as f64 - 0.5, s.y * height as f64 - 0.5);
            let (dx, dy) = ((s.sx - s.x) * width as f64, (s.sy - s.y) * height as f64);
            let x0 = (cx - r).floor().max(0.0) as usize;
            let y0 = (cy - r).floor().max(0.0) as usize;
            let x1 = ((cx + r).ceil() as usize).min(width - 1);
            let y1 = ((cy + r).ceil() as usize).min(height - 1);
            if x0 > x1 || y0 > y1 || (cx + r) < 0.0 || (cy + r) < 0.0 {
                continue;
            }
            // The edge's differences, spot minus source, at points around
            // the circle (each the mean of a short radial run, so grain
            // does not ripple in), then smoothed along the circle.
            let n = ((std::f64::consts::TAU * r) as usize).clamp(32, 360);
            let mut edge = vec![[0.0f64; 3]; if s.heal { n } else { 0 }];
            for (k, e) in edge.iter_mut().enumerate() {
                let phi = k as f64 / n as f64 * std::f64::consts::TAU;
                let (cos, sin) = (phi.cos(), phi.sin());
                for (ch, v) in e.iter_mut().enumerate() {
                    let mut sum = 0.0;
                    for dr in [-1.0, 0.0, 1.0] {
                        let (px, py) = (cx + (r + dr) * cos, cy + (r + dr) * sin);
                        sum += bilinear(rgb, width, height, ch, px, py)
                            - bilinear(rgb, width, height, ch, px + dx, py + dy);
                    }
                    *v = sum / 3.0;
                }
            }
            if !edge.is_empty() {
                let half = (n / 24).max(1);
                let raw = edge.clone();
                for (k, e) in edge.iter_mut().enumerate() {
                    let mut acc = [0.0; 3];
                    for j in 0..=2 * half {
                        let v = raw[(k + n + j - half) % n];
                        for c in 0..3 {
                            acc[c] += v[c];
                        }
                    }
                    *e = acc.map(|a| a / (2 * half + 1) as f64);
                }
            }
            let angles: Vec<(f64, f64)> = (0..edge.len())
                .map(|k| {
                    let phi = k as f64 / n as f64 * std::f64::consts::TAU;
                    (phi.cos(), phi.sin())
                })
                .collect();
            // Worked out against the picture as it was before this spot,
            // then written.
            let bw = x1 - x0 + 1;
            let mut out = vec![[0.0f64; 3]; bw * (y1 - y0 + 1)];
            let mut weight = vec![0.0f64; out.len()];
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (ox, oy) = (x as f64 - cx, y as f64 - cy);
                    let rho = (ox * ox + oy * oy).sqrt();
                    let w = feather(rho / r, s.feather, r) * s.opacity;
                    let i = (y - y0) * bw + (x - x0);
                    weight[i] = w;
                    if w <= 0.0 {
                        continue;
                    }
                    let mut v = [0.0; 3];
                    for (c, val) in v.iter_mut().enumerate() {
                        *val = bilinear(rgb, width, height, c, x as f64 + dx, y as f64 + dy);
                    }
                    if s.heal {
                        // The Poisson integral, normalised by its own sum so
                        // the discrete kernel stays a weighted mean.
                        let (r2, rho2) = (r * r, rho * rho);
                        let mut acc = [0.0; 3];
                        let mut total = 0.0;
                        for (k, (c, sn)) in angles.iter().enumerate() {
                            let cos = if rho > 1e-9 {
                                (ox * c + oy * sn) / rho
                            } else {
                                0.0
                            };
                            let p = (r2 - rho2) / (r2 + rho2 - 2.0 * r * rho * cos).max(1e-9);
                            total += p;
                            for ch in 0..3 {
                                acc[ch] += p * edge[k][ch];
                            }
                        }
                        for ch in 0..3 {
                            v[ch] += acc[ch] / total.max(1e-12);
                        }
                    }
                    out[i] = v;
                }
            }
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let i = (y - y0) * bw + (x - x0);
                    let w = weight[i];
                    if w <= 0.0 {
                        continue;
                    }
                    let p = (y * width + x) * 3;
                    for c in 0..3 {
                        let was = rgb[p + c].get() as f64;
                        rgb[p + c] = S::put64(was + (out[i][c] - was) * w);
                    }
                }
            }
        }
    }
}

/// How far `(px, py)` is from the line `a` to `b`, squared.
fn to_line((px, py): (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        (((px - a.0) * dx + (py - a.1) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - a.0 - t * dx).powi(2) + (py - a.1 - t * dy).powi(2)
}

/// Paint one brush stroke: each pixel within `r` of its line takes the one
/// at the stroke's distance. Row by row, so what is held grows with the
/// stroke and not with the box around it, which can be the whole photo.
fn stroke<S: Sample>(s: &Spot, rgb: &mut [S], width: usize, height: usize) {
    let (w, h) = (width as f64, height as f64);
    let r = (s.r * w.max(h)).max(1.0);
    let (dx, dy) = ((s.sx - s.x) * w, (s.sy - s.y) * h);
    let points: Vec<(f64, f64)> = std::iter::once(&(s.x, s.y))
        .chain(&s.path)
        .map(|(x, y)| (x * w - 0.5, y * h - 0.5))
        .collect();
    // Worked out against the picture as it was before the stroke, then
    // written: where the source crosses the stroke, it does not feed back.
    let mut out: Vec<(usize, [f64; 3], f64)> = Vec::new();
    let mut near = vec![f64::INFINITY; width];
    for y in 0..height {
        let fy = y as f64;
        let (mut from, mut to) = (width, 0);
        for l in points.windows(2) {
            let (a, b) = (l[0], l[1]);
            if fy < a.1.min(b.1) - r || fy > a.1.max(b.1) + r {
                continue;
            }
            let x0 = (a.0.min(b.0) - r).ceil().max(0.0) as usize;
            // One past the last; none when the line is left of the photo.
            let x1 = ((a.0.max(b.0) + r).floor() + 1.0).clamp(0.0, w) as usize;
            for (x, d) in near.iter_mut().enumerate().take(x1).skip(x0) {
                *d = d.min(to_line((x as f64, fy), a, b));
            }
            if x0 < x1 {
                (from, to) = (from.min(x0), to.max(x1));
            }
        }
        for (x, d) in near.iter_mut().enumerate().take(to).skip(from) {
            let share = feather(d.sqrt() / r, s.feather, r) * s.opacity;
            *d = f64::INFINITY;
            if share > 0.0 {
                let v = [0, 1, 2].map(|c| bilinear(rgb, width, height, c, x as f64 + dx, fy + dy));
                out.push(((y * width + x) * 3, v, share));
            }
        }
    }
    for (p, v, share) in out {
        for c in 0..3 {
            let was = rgb[p + c].get() as f64;
            rgb[p + c] = S::put64(was + (v[c] - was) * share);
        }
    }
}

/// A source for a brush stroke through `points` with radius `r` (shares, as
/// [`Spot`]): where its first point copies from. Every place along the stroke
/// is asked to look like what is on both sides of it there, so another part
/// of the same wire is never the answer.
pub fn find_stroke_source<S: Sample>(
    rgb: &[S],
    width: usize,
    height: usize,
    points: &[(f64, f64)],
    r: f64,
) -> (f64, f64) {
    let (w, h) = (width as f64, height as f64);
    let rp = (r * w.max(h)).max(1.0);
    let px: Vec<(f64, f64)> = points
        .iter()
        .map(|(x, y)| (x * w - 0.5, y * h - 0.5))
        .collect();
    let Some(&first) = px.first() else {
        return (0.5, 0.5);
    };
    let read = |x: f64, y: f64| [0, 1, 2].map(|c| bilinear(rgb, width, height, c, x, y));
    // Up to 48 places evenly along it, each with its direction.
    let lengths: Vec<f64> = px
        .windows(2)
        .map(|l| (l[1].0 - l[0].0).hypot(l[1].1 - l[0].1))
        .collect();
    let total: f64 = lengths.iter().sum();
    let n = ((total / rp).ceil() as usize).clamp(2, 48);
    let mut places = Vec::with_capacity(n);
    let (mut line, mut before) = (0, 0.0);
    for k in 0..n {
        let at = total * k as f64 / (n - 1) as f64;
        while line + 1 < lengths.len() && before + lengths[line] < at {
            before += lengths[line];
            line += 1;
        }
        let Some(&len) = lengths.get(line).filter(|l| **l > 0.0) else {
            continue;
        };
        let (a, b) = (px[line], px[line + 1]);
        let t = ((at - before) / len).clamp(0.0, 1.0);
        let u = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        // What belongs here: the mean of the two sides, just outside.
        let mut want = [0.0; 3];
        for f in [-1.6, -1.25, 1.25, 1.6] {
            let v = read(x - u.1 * f * rp, y + u.0 * f * rp);
            for c in 0..3 {
                want[c] += v[c] / 4.0;
            }
        }
        places.push(((x, y), u, want));
    }
    let max = S::MAX as f64;
    // Nothing fits: beside the start, on the side with more room.
    let side = if first.0 < w / 2.0 { 3.0 } else { -3.0 };
    let mut best = (f64::INFINITY, (first.0 + side * rp, first.1));
    for dist in [2.2, 3.0, 4.0, 5.5, 8.0] {
        for k in 0..24 {
            let a = k as f64 / 24.0 * std::f64::consts::TAU;
            let (dx, dy) = (a.cos() * dist * rp, a.sin() * dist * rp);
            // The whole source inside the picture.
            let inside = px.iter().all(|(x, y)| {
                x + dx >= rp && y + dy >= rp && x + dx <= w - 1.0 - rp && y + dy <= h - 1.0 - rp
            });
            if !inside {
                continue;
            }
            let mut cost = 0.0;
            for ((x, y), u, want) in &places {
                for f in [-0.6, 0.0, 0.6] {
                    let v = read(x + dx - u.1 * f * rp, y + dy + u.0 * f * rp);
                    for c in 0..3 {
                        cost += (v[c] - want[c]).powi(2);
                    }
                }
            }
            let cost = cost / (places.len().max(1) * 3) as f64 / (max * max) + 0.0004 * dist;
            if cost < best.0 {
                best = (cost, (first.0 + dx, first.1 + dy));
            }
        }
    }
    let (x, y) = best.1;
    ((x + 0.5) / w, (y + 0.5) / h)
}

/// A source for a spot at `(x, y)` with radius `r` (shares, as [`Spot`]):
/// the place nearby whose surroundings best match the spot's, and whose
/// inside is as even as its own surroundings (so a source is not itself a
/// blemish). Looked for on rings around the spot, inside the picture.
pub fn find_source<S: Sample>(
    rgb: &[S],
    width: usize,
    height: usize,
    x: f64,
    y: f64,
    r: f64,
) -> (f64, f64) {
    let long = width.max(height) as f64;
    let rp = (r * long).max(1.0);
    let (cx, cy) = (x * width as f64 - 0.5, y * height as f64 - 0.5);
    // Points on the ring just outside a circle (its surroundings) and on
    // circles inside it.
    let ring: Vec<(f64, f64)> = (0..32)
        .flat_map(|k| {
            let a = k as f64 / 32.0 * std::f64::consts::TAU;
            [1.25, 1.6].map(|f| (a.cos() * f, a.sin() * f))
        })
        .collect();
    let inner: Vec<(f64, f64)> = (0..16)
        .flat_map(|k| {
            let a = k as f64 / 16.0 * std::f64::consts::TAU;
            [0.0, 0.4, 0.8].map(|f| (a.cos() * f, a.sin() * f))
        })
        .collect();
    let read = |px: f64, py: f64, pts: &[(f64, f64)]| -> Vec<[f64; 3]> {
        pts.iter()
            .map(|(u, v)| {
                [0, 1, 2].map(|c| bilinear(rgb, width, height, c, px + u * rp, py + v * rp))
            })
            .collect()
    };
    let around = read(cx, cy, &ring);
    let mean = |v: &[[f64; 3]]| {
        let mut m = [0.0; 3];
        for p in v {
            for c in 0..3 {
                m[c] += p[c] / v.len() as f64;
            }
        }
        m
    };
    let spread = |v: &[[f64; 3]], m: [f64; 3]| {
        v.iter()
            .map(|p| (0..3).map(|c| (p[c] - m[c]).powi(2)).sum::<f64>())
            .sum::<f64>()
            / v.len() as f64
    };
    let around_mean = mean(&around);
    let around_spread = spread(&around, around_mean);
    let max = S::MAX as f64;
    let mut best = (f64::INFINITY, x + 2.5 * r * long / width as f64, y);
    for dist in [2.2, 3.0, 4.0, 5.5] {
        for k in 0..24 {
            let a = k as f64 / 24.0 * std::f64::consts::TAU;
            let (px, py) = (cx + a.cos() * dist * rp, cy + a.sin() * dist * rp);
            // The whole source circle inside the picture.
            if px - rp < 0.0
                || py - rp < 0.0
                || px + rp > (width - 1) as f64
                || py + rp > (height - 1) as f64
            {
                continue;
            }
            let theirs = read(px, py, &ring);
            let mut cost = 0.0;
            for (a, b) in around.iter().zip(&theirs) {
                for c in 0..3 {
                    cost += (a[c] - b[c]).powi(2);
                }
            }
            cost /= around.len() as f64;
            // Its inside should be no busier than the surroundings.
            let inside = read(px, py, &inner);
            let busy = (spread(&inside, mean(&inside)) - around_spread).max(0.0);
            // Nearer is better, slightly.
            let cost = (cost + 2.0 * busy) / (max * max) + 0.0004 * dist;
            if cost < best.0 {
                best = (cost, (px + 0.5) / width as f64, (py + 0.5) / height as f64);
            }
        }
    }
    (best.1, best.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_read_and_write_back() {
        let text = "h 0.4123 0.5521 0.0210 0.4502 0.5521; c 0.1000 0.2000 0.0100 0.1500 0.2000";
        let spots = read_spots(text).unwrap();
        assert_eq!(spots.len(), 2);
        assert!(spots[0].heal && !spots[1].heal);
        assert_eq!(write_spots(&spots), text);
        assert!(read_spots("").unwrap().is_empty());
        // Feather and opacity, written only when not the defaults.
        let soft = "c 0.1000 0.2000 0.0100 0.1500 0.2000 0.60 0.50";
        let s = read_spots(soft).unwrap();
        assert_eq!((s[0].feather, s[0].opacity), (0.6, 0.5));
        assert_eq!(write_spots(&s), soft);
        assert!(read_spots("h 0.1 0.1 0.01 0.2 0.2 2 1").is_err());
        for bad in [
            "x 1 1 1 1 1",
            "h 0.1 0.1 0.01 0.2",
            "h 0.1 0.1 0.9 0.2 0.2",
            "h 9 0 0.01 0 0",
        ] {
            assert!(read_spots(bad).is_err(), "{bad}");
        }
    }

    /// A gradient from left to right with a dark speck, the speck's place.
    fn speck() -> (Vec<u8>, usize, usize, (usize, usize)) {
        let (w, h) = (120, 80);
        let mut px = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let v = (60 + x) as u8;
                px[(y * w + x) * 3..][..3].copy_from_slice(&[v, v, v]);
            }
        }
        for y in 38..43 {
            for x in 58..63 {
                px[(y * w + x) * 3..][..3].copy_from_slice(&[0, 0, 0]);
            }
        }
        (px, w, h, (60, 40))
    }

    #[test]
    fn heal_hides_a_speck_in_the_spots_own_light() {
        let (mut px, w, h, (x, y)) = speck();
        // Source to the right, where the gradient is brighter: heal keeps
        // the spot's own level, clone would not.
        let spot = Spot {
            heal: true,
            x: (x as f64 + 0.5) / w as f64,
            y: (y as f64 + 0.5) / h as f64,
            r: 6.0 / w as f64,
            sx: (x as f64 + 30.5) / w as f64,
            sy: (y as f64 + 0.5) / h as f64,
            feather: DEFAULT_FEATHER,
            opacity: 1.0,
            path: vec![],
        };
        Retouch {
            spots: vec![spot.clone()],
        }
        .apply(&mut px, w, h);
        let at = px[(y * w + x) * 3] as i32;
        assert!((at - (60 + x as i32)).abs() <= 3, "healed to {at}");
        let mut cloned = speck().0;
        Retouch {
            spots: vec![Spot {
                heal: false,
                ..spot
            }],
        }
        .apply(&mut cloned, w, h);
        let at = cloned[(y * w + x) * 3] as i32;
        assert!((at - (90 + x as i32)).abs() <= 3, "cloned to {at}");
    }

    #[test]
    fn the_source_found_avoids_the_speck_and_stays_inside() {
        let (px, w, h, (x, y)) = speck();
        let (fx, fy) = (x as f64 / w as f64, y as f64 / h as f64);
        let r = 5.0 / w as f64;
        let (sx, sy) = find_source(&px, w, h, fx, fy, r);
        assert!((0.0..=1.0).contains(&sx) && (0.0..=1.0).contains(&sy));
        // Away from the speck by more than its size.
        assert!(((sx - fx) * w as f64).hypot((sy - fy) * h as f64) > 10.0);
        // On a left-to-right gradient, the best match is straight up or
        // down: the same brightness.
        assert!(((sx - fx) * w as f64).abs() < 6.0, "{sx} {sy}");
    }

    #[test]
    fn spots_keep_their_place_at_any_size() {
        // The same spot on the picture at two sizes heals the same place.
        for scale in [1usize, 2] {
            let (w, h) = (100 * scale, 60 * scale);
            let mut px = vec![128u8; w * h * 3];
            let s = Spot {
                heal: false,
                x: 0.5,
                y: 0.5,
                r: 0.05,
                sx: 0.2,
                sy: 0.5,
                feather: DEFAULT_FEATHER,
                opacity: 1.0,
                path: vec![],
            };
            // Mark the source darker.
            for y in 0..h {
                for x in 0..w / 3 {
                    px[(y * w + x) * 3] = 20;
                }
            }
            Retouch { spots: vec![s] }.apply(&mut px, w, h);
            assert!(px[(h / 2 * w + w / 2) * 3] < 40, "{scale}");
            assert!(px[(h / 2 * w + w / 2 + 6 * scale) * 3] > 100, "{scale}");
        }
    }

    #[test]
    fn a_stroke_reads_and_writes_back_among_spots() {
        let text = "h 0.4123 0.5521 0.0210 0.4502 0.5521; \
                    b 0.1000 0.2000 0.0040 0.1000 0.2300 0.30 1.00 0.5000 0.2500 0.9000 0.2100; \
                    c 0.1000 0.2000 0.0100 0.1500 0.2000";
        let spots = read_spots(text).unwrap();
        assert_eq!(spots[1].path, [(0.5, 0.25), (0.9, 0.21)]);
        assert!(!spots[1].heal && spots[0].path.is_empty() && spots[2].path.is_empty());
        assert_eq!(write_spots(&spots), text);
        for bad in [
            "b 0.1 0.2 0.01 0.1 0.3 0.3",
            "b 0.1 0.2 0.01 0.1 0.3 0.3 1",
            "b 0.1 0.2 0.01 0.1 0.3 0.3 1 0.5",
            "b 0.1 0.2 0.01 0.1 0.3 0.3 1 0.5 7",
            "b 0.1 0.2 0.01 0.1 0.3 0.3 1 0.5 NaN",
            "c 0.1 0.2 0.01 0.1 0.3 0.3 1 0.5 0.5",
        ] {
            assert!(read_spots(bad).is_err(), "{bad}");
        }
        let long = format!("b 0 0 0.01 0 0.1 0.3 1{}", " 0.5 0.5".repeat(MAX_POINTS));
        assert!(read_spots(&long).is_err());
    }

    /// A sky, brighter downward, with a dark wire sloping across it.
    fn wire() -> (Vec<u8>, usize, usize) {
        let (w, h) = (200, 100);
        let mut px = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let on = (y as f64 - (40.0 + x as f64 * 0.1)).abs() < 1.5;
                let v = if on { 10 } else { 120 + (y / 2) as u8 };
                px[(y * w + x) * 3..][..3].copy_from_slice(&[v, v, v]);
            }
        }
        (px, w, h)
    }

    #[test]
    fn a_stroke_takes_a_wire_out_and_touches_nothing_else() {
        let (mut px, w, h) = wire();
        let was = px.clone();
        // The middles of the pixels on the wire at both ends.
        let at = |x: f64| ((x + 0.5) / w as f64, (40.0 + x * 0.1 + 0.5) / h as f64);
        let points = [at(20.0), at(100.0), at(180.0)];
        let r = 4.0 / w as f64;
        let (sx, sy) = find_stroke_source(&px, w, h, &points, r);
        let spot = Spot {
            heal: false,
            x: points[0].0,
            y: points[0].1,
            r,
            sx,
            sy,
            feather: DEFAULT_FEATHER,
            opacity: 1.0,
            path: points[1..].to_vec(),
        };
        Retouch { spots: vec![spot] }.apply(&mut px, w, h);
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3;
                let d = (y as f64 - (40.0 + x as f64 * 0.1)).abs();
                if d < 1.5 && (25..175).contains(&x) {
                    let sky = 120 + (y / 2) as i32;
                    assert!((px[i] as i32 - sky).abs() < 12, "{x},{y}: {}", px[i]);
                }
                if d > 5.0 || !(15..186).contains(&x) {
                    assert_eq!(px[i], was[i], "{x},{y}");
                }
            }
        }
    }

    #[test]
    fn a_stroke_may_run_off_the_photo() {
        let (mut px, w, h) = wire();
        let text = "b 0.0100 0.5000 0.0200 0.0100 0.2000 0.30 1.00 -0.8000 0.5000 0.5000 1.9000";
        Retouch {
            spots: read_spots(text).unwrap(),
        }
        .apply(&mut px, w, h);
    }
}
