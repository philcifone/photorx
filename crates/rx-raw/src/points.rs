//! The Raw sensor's tone curve (D-67, option B): points drawn in the
//! Curves step's editor, applied last in the raw's tone (`curve.rs`), in
//! floating point, before anything is rounded to 16 bits.
//!
//! The text is the Curves step's (glitchRx's `curves`): `IN:OUT` pairs
//! from 0 to 255, inputs rising, joined by `/`, at most 16 points; the
//! line through them is the same monotone cubic (Fritsch-Carlson), so the
//! editor draws exactly what is applied. `0:0/255:255` changes nothing.
//!
//! The points live in a fixed array, so the settings stay `Copy` and are
//! written in a `[develop]` table as the same text.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Error;

/// The most points a curve may have (as glitchRx's Curves).
pub const MAX_POINTS: usize = 16;

/// A tone curve's points (see the module comment).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Points {
    len: u8,
    pts: [[u8; 2]; MAX_POINTS],
}

impl Points {
    /// Read `0:0/64:52/192:204/255:255`.
    pub fn parse(text: &str) -> Result<Points, Error> {
        let bad = || {
            Error(format!(
                "curve: IN:OUT points from 0 to 255, inputs rising, joined by /, not `{text}`"
            ))
        };
        let mut p = Points {
            len: 0,
            pts: [[0; 2]; MAX_POINTS],
        };
        for part in text.split('/') {
            let (x, y) = part.split_once(':').ok_or_else(bad)?;
            let x: u8 = x.trim().parse().map_err(|_| bad())?;
            let y: u8 = y.trim().parse().map_err(|_| bad())?;
            let n = p.len as usize;
            if n == MAX_POINTS || (n > 0 && x <= p.pts[n - 1][0]) {
                return Err(bad());
            }
            p.pts[n] = [x, y];
            p.len += 1;
        }
        if p.len < 2 {
            return Err(bad());
        }
        Ok(p)
    }

    pub fn points(&self) -> &[[u8; 2]] {
        &self.pts[..self.len as usize]
    }

    /// Whether it changes nothing: every point on the diagonal, and the
    /// ends at black and white.
    pub fn is_identity(&self) -> bool {
        let p = self.points();
        p.iter().all(|&[x, y]| x == y) && p[0][0] == 0 && p[p.len() - 1][0] == 255
    }

    /// The line through the points, ready to read (`Line::at`).
    pub(crate) fn line(&self) -> Line {
        Line::new(self.points())
    }
}

impl fmt::Display for Points {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, [x, y]) in self.points().iter().enumerate() {
            if i > 0 {
                f.write_str("/")?;
            }
            write!(f, "{x}:{y}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Points {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Points({self})")
    }
}

impl TryFrom<String> for Points {
    type Error = Error;
    fn try_from(s: String) -> Result<Points, Error> {
        Points::parse(&s)
    }
}

impl From<Points> for String {
    fn from(p: Points) -> String {
        p.to_string()
    }
}

/// The monotone cubic through a curve's points, on 0 to 1 each way: the
/// Curves step's own (glitchRx's `curves.rs`), flat beyond the end points.
pub(crate) struct Line {
    p: Vec<(f64, f64)>,
    m: Vec<f64>,
}

impl Line {
    fn new(points: &[[u8; 2]]) -> Line {
        let p: Vec<(f64, f64)> = points
            .iter()
            .map(|&[x, y]| (x as f64 / 255.0, y as f64 / 255.0))
            .collect();
        let n = p.len();
        let d: Vec<f64> = p
            .windows(2)
            .map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0))
            .collect();
        let mut m = vec![0.0; n];
        m[0] = d[0];
        m[n - 1] = d[n - 2];
        for k in 1..n - 1 {
            m[k] = if d[k - 1] * d[k] > 0.0 {
                (d[k - 1] + d[k]) / 2.0
            } else {
                0.0
            };
        }
        for k in 0..n - 1 {
            if d[k] == 0.0 {
                m[k] = 0.0;
                m[k + 1] = 0.0;
                continue;
            }
            let (a, b) = (m[k] / d[k], m[k + 1] / d[k]);
            let s = a * a + b * b;
            if s > 9.0 {
                // sqrt is correctly rounded, so the table is the same on
                // every machine.
                let t = 3.0 / s.sqrt();
                m[k] = t * a * d[k];
                m[k + 1] = t * b * d[k];
            }
        }
        Line { p, m }
    }

    /// The curve at `x`, 0 to 1.
    pub(crate) fn at(&self, x: f64) -> f64 {
        let (p, m) = (&self.p, &self.m);
        let n = p.len();
        if x <= p[0].0 {
            return p[0].1;
        }
        if x >= p[n - 1].0 {
            return p[n - 1].1;
        }
        let k = p.iter().rposition(|q| q.0 <= x).unwrap_or(0);
        let ((x0, y0), (x1, y1)) = (p[k], p[k + 1]);
        let h = x1 - x0;
        let t = (x - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * y0
            + (t3 - 2.0 * t2 + t) * h * m[k]
            + (-2.0 * t3 + 3.0 * t2) * y1
            + (t3 - t2) * h * m[k + 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_writes_and_refuses_as_curves_does() {
        let p = Points::parse("0:0/64:52/192:204/255:255").unwrap();
        assert_eq!(p.to_string(), "0:0/64:52/192:204/255:255");
        assert!(!p.is_identity());
        assert!(Points::parse("0:0/255:255").unwrap().is_identity());
        assert!(!Points::parse("0:20/255:255").unwrap().is_identity());
        for bad in ["", "0:0", "0:0/0:9", "9:0/3:4", "0:0/256:255", "a:b/1:1"] {
            assert!(Points::parse(bad).is_err(), "{bad}");
        }
        let many: Vec<String> = (0..17).map(|i| format!("{}:{}", i * 15, i * 15)).collect();
        assert!(Points::parse(&many.join("/")).is_err());
    }

    #[test]
    fn the_line_passes_through_its_points_without_overshoot() {
        let l = Points::parse("0:0/64:40/192:215/255:255").unwrap().line();
        assert!((l.at(64.0 / 255.0) - 40.0 / 255.0).abs() < 1e-12);
        let mut last = -1.0;
        for i in 0..=1000 {
            let y = l.at(i as f64 / 1000.0);
            assert!(y >= last && (0.0..=1.0).contains(&y));
            last = y;
        }
        // Lifted blacks: flat below the first point.
        let lifted = Points::parse("20:30/255:255").unwrap().line();
        assert_eq!(lifted.at(0.0), 30.0 / 255.0);
    }
}
