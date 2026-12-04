//! The fast half of developing, and its settings: from the kept sensor
//! data to a finished 16-bit sRGB picture. It runs every time a setting
//! moves, at the size being drawn.
//!
//! Per pixel, in order:
//!
//! 1. **White balance**, as a ratio to the camera's own (1 for "as shot").
//! 2. **Clipped highlights made neutral.** Where a channel reached the
//!    sensor's white, its true value is unknown; left alone, the channels
//!    the white balance amplified would tint white skies pink. Near the
//!    clip point each channel is eased toward the level all three share.
//! 3. **Camera color to sRGB** (the camera's color matrix), with the look's
//!    saturation; negatives (out of sRGB's range) to zero.
//! 4. **Exposure**, a gain of `2^(baseline + exposure)` in linear light.
//! 5. **The tone curve** (`curve.rs`): roll-off, sRGB curve, contrast,
//!    highlights.
//!
//! Rows are independent and use only basic float operations, so the
//! result is the same on any number of threads and on any machine.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::{Curve, Shape};
use crate::sensor::{SCALE, Sensor};
use crate::{Error, Picture, Result, math};

/// The version of the developing itself (curve, highlight handling,
/// demosaicing). A setlist records it, so a raw renders the same next
/// time even after photoRx's default look changes: a new look is a new
/// version, and older versions stay available.
pub const VERSION: u32 = 1;

/// A raw's development settings: photoRx's `[develop]` table (D-60).
///
/// ```toml
/// [develop]
/// version = 1
/// exposure = 0.7   # stops
/// highlights = 60  # 0 to 100
/// ```
///
/// Zeros are left out when written; everything missing reads as zero, so
/// an empty table is the raw as shot.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Develop {
    /// Which developing this was made with (`VERSION`).
    #[serde(default = "first")]
    pub version: u32,
    /// Stops, -5 to 5: each one doubles or halves the light.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub exposure: f64,
    /// 0 to 100: how far the bright tones are pulled down, bringing back
    /// detail just below white.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub highlights: f64,
}

fn first() -> u32 {
    1
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Default for Develop {
    fn default() -> Develop {
        Develop {
            version: VERSION,
            exposure: 0.0,
            highlights: 0.0,
        }
    }
}

impl Develop {
    /// Whether these are the raw as shot (nothing to record but the
    /// version).
    pub fn is_as_shot(&self) -> bool {
        self.exposure == 0.0 && self.highlights == 0.0
    }

    /// Refuse settings out of range or from a newer developing.
    pub fn check(&self) -> Result<()> {
        if self.version == 0 || self.version > VERSION {
            return Err(Error(format!(
                "developed with version {} of rx-raw's developing; this build knows up to {VERSION}",
                self.version
            )));
        }
        if !(-5.0..=5.0).contains(&self.exposure) {
            return Err(Error("exposure is -5 to 5 stops".into()));
        }
        if !(0.0..=100.0).contains(&self.highlights) {
            return Err(Error("highlights is 0 to 100".into()));
        }
        Ok(())
    }
}

/// The look's fixed numbers, per developing version. Exposed only so a
/// comparison of candidate looks can be rendered before one is chosen.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Stops added to every raw before the user's exposure: raw data is
    /// darker than a finished picture, as cameras leave room above it for
    /// highlights.
    pub baseline: f64,
    /// Color strength in linear light, 1 unchanged: a camera's color matrix
    /// alone gives accurate but muted color next to the camera's own JPEG.
    pub saturation: f32,
    pub shape: Shape,
}

/// Version 1's look.
pub const LOOK_1: Look = Look {
    baseline: 1.0,
    saturation: 1.0,
    shape: Shape {
        knee: 0.6,
        contrast: 0.35,
    },
};

impl Sensor {
    /// Develop the kept sensor data with `settings`, at full size or, given
    /// `min_side`, scaled down by the largest whole factor that keeps the
    /// longer side at least that long (averaging blocks of pixels, which
    /// is fast and clean); an app shrinks the rest of the way itself if it
    /// needs an exact size.
    pub fn render(&self, settings: &Develop, min_side: Option<usize>) -> Result<Picture> {
        settings.check()?;
        Ok(self.render_look(settings, min_side, LOOK_1))
    }

    /// `render` with a look of one's choosing (look comparisons only).
    #[doc(hidden)]
    pub fn render_look(&self, settings: &Develop, min_side: Option<usize>, look: Look) -> Picture {
        let long = self.width.max(self.height);
        let f = match min_side {
            Some(m) if m > 0 => (long / m).max(1),
            _ => 1,
        };
        let (w, h) = (self.width.div_ceil(f), self.height.div_ceil(f));
        let gain = math::pow(2.0, look.baseline + settings.exposure) as f32;
        // Sensor white, neutral, after the color matrix is 1; after the gain
        // it is `gain`.
        let curve = Curve::new(look.shape, gain as f64, settings.highlights / 100.0);
        let clip = self.as_shot;
        let m = self.to_srgb;
        let mut samples = vec![0u16; w * h * 3];
        samples
            .par_chunks_exact_mut(w * 3)
            .enumerate()
            .for_each(|(oy, row)| {
                let (y0, y1) = (oy * f, ((oy + 1) * f).min(self.height));
                for ox in 0..w {
                    let (x0, x1) = (ox * f, ((ox + 1) * f).min(self.width));
                    // The block's average, in linear light.
                    let mut v = [0f32; 3];
                    for y in y0..y1 {
                        let line = &self.data[(y * self.width + x0) * 3..(y * self.width + x1) * 3];
                        for p in line.chunks_exact(3) {
                            v[0] += p[0] as f32;
                            v[1] += p[1] as f32;
                            v[2] += p[2] as f32;
                        }
                    }
                    let n = ((y1 - y0) * (x1 - x0)) as f32 * SCALE;
                    let v = [v[0] / n, v[1] / n, v[2] / n];
                    // 2. How close the most-filled channel is to its clip
                    // point; from 90% on, ease every channel toward the
                    // level all three reach (1, the least amplified one's).
                    let full = (v[0] / clip[0]).max(v[1] / clip[1]).max(v[2] / clip[2]);
                    let k = math::smoothstep(0.9, 1.0, full);
                    let v = if k > 0.0 {
                        [
                            v[0] + k * (v[0].min(1.0) - v[0]),
                            v[1] + k * (v[1].min(1.0) - v[1]),
                            v[2] + k * (v[2].min(1.0) - v[2]),
                        ]
                    } else {
                        v
                    };
                    // 3: camera color to linear sRGB, saturation around
                    // the pixel's luminance (Rec. 709 weights).
                    let mut lin = [0f32; 3];
                    for c in 0..3 {
                        lin[c] = m[c][0] * v[0] + m[c][1] * v[1] + m[c][2] * v[2];
                    }
                    if look.saturation != 1.0 {
                        let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                        for l in &mut lin {
                            *l = y + look.saturation * (*l - y);
                        }
                    }
                    // 4, 5.
                    for c in 0..3 {
                        let out = curve.at(lin[c].max(0.0) * gain);
                        row[ox * 3 + c] = (out * 65535.0 + 0.5) as u16;
                    }
                }
            });
        Picture {
            width: w,
            height: h,
            samples,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sensor of one color everywhere (camera RGB, 1.0 = sensor white).
    fn flat(w: usize, h: usize, rgb: [f32; 3], as_shot: [f32; 3]) -> Sensor {
        let px = rgb.map(|v| (v * SCALE) as u16);
        Sensor::from_parts(w, h, px.repeat(w * h), as_shot)
    }

    #[test]
    fn grey_stays_grey_and_brighter_is_brighter() {
        let s = flat(4, 4, [0.1, 0.1, 0.1], [1.0; 3]);
        let p = s.render(&Develop::default(), None).unwrap();
        let px = &p.samples[..3];
        assert!(px[0] == px[1] && px[1] == px[2], "{px:?}");
        let up = Develop {
            exposure: 1.0,
            ..Develop::default()
        };
        assert!(s.render(&up, None).unwrap().samples[0] > px[0]);
    }

    #[test]
    fn clipped_highlights_are_white_not_pink() {
        // A white balance that doubles red and blue; every channel clipped.
        let s = flat(2, 2, [2.0, 1.0, 2.0], [2.0, 1.0, 2.0]);
        let p = s.render(&Develop::default(), None).unwrap();
        assert_eq!(&p.samples[..3], &[65535, 65535, 65535]);
    }

    #[test]
    fn scaled_down_by_whole_blocks() {
        let s = flat(10, 7, [0.2, 0.2, 0.2], [1.0; 3]);
        let p = s.render(&Develop::default(), Some(4)).unwrap();
        assert_eq!((p.width, p.height), (5, 4), "a factor of 2: at least 4");
        let full = s.render(&Develop::default(), None).unwrap();
        assert_eq!(p.samples[0], full.samples[0], "averages of one color");
    }

    #[test]
    fn settings_read_and_write_as_a_table() {
        let d: Develop = toml::from_str("exposure = 0.7\nhighlights = 60\n").unwrap();
        assert_eq!(d.version, 1);
        assert_eq!(
            toml::to_string(&d).unwrap(),
            "version = 1\nexposure = 0.7\nhighlights = 60.0\n"
        );
        let empty: Develop = toml::from_str("").unwrap();
        assert!(empty.is_as_shot());
        assert!(toml::from_str::<Develop>("contrast = 2").is_err());
        let newer = Develop {
            version: VERSION + 1,
            ..Develop::default()
        };
        assert!(newer.check().is_err());
    }
}
