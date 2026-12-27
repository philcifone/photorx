//! The fast half of developing, and its settings: from the kept sensor
//! data to a finished 16-bit sRGB picture. It runs every time a setting
//! moves, at the size being drawn.
//!
//! Per pixel, in order:
//!
//! 1. **White balance**: the multipliers for the chosen temperature and
//!    tint (`wb.rs`), as a ratio to the camera's own, which the kept data
//!    already has (1 for "as shot").
//! 2. **Clipped highlights made neutral.** Where a channel reached the
//!    sensor's white, its true value is unknown; left alone, the channels
//!    the white balance amplified would tint white skies pink. Near the
//!    clip point each channel is eased toward the level all three share.
//!    Or, with `rebuild_highlights` (D-67), rebuilt from the channels that
//!    did not clip (`rebuild.rs`), the tone curve's top raised to fit.
//! 3. **Camera color to sRGB** (the camera's color matrix), with the look's
//!    saturation; negatives (out of sRGB's range) to zero.
//! 4. **Exposure**, a gain of `2^(baseline + exposure)` in linear light.
//! 5. **The tone curve** (`curve.rs`): roll-off, sRGB curve, contrast,
//!    highlights, shadows.
//!
//! Noise reduction (`denoise.rs`), when set, runs between 1 and 2 on the
//! picture in tiles, since it needs each pixel's neighbors.
//!
//! Rows are independent and use only basic float operations, so the
//! result is the same on any number of threads and on any machine.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::{Curve, Shape, Tones};
use crate::denoise::{Denoise, TILE};
use crate::points::Points;
use crate::rebuild::Rebuild;
use crate::sensor::{SCALE, Sensor};
use crate::{Error, Picture, Result, math};

/// The version of the developing itself (curve, highlight handling,
/// demosaicing). A setlist records it, so a raw renders the same next
/// time even after photoRx's default look changes: a new look is a new
/// version, and older versions stay available.
///
/// Version 2 (D-67, Phil 2026-12-05): Highlights and Shadows run -100 to
/// 100, plus brighter and minus darker, as every other setting. Version
/// 1's Highlights ran 0 to 100 the other way (up pulled the bright tones
/// down) and its Shadows 0 to 100; [`Develop::upgraded`] turns a version
/// 1 table into version 2 with the same picture. The look is the same.
///
/// Version 3: a new look ([`LOOK_3`]), richer and with deeper blacks. The
/// settings mean what they did, but the picture differs, so a version 2
/// table stays version 2 and keeps [`LOOK_1`].
///
/// Version 4: version 3's look, with color noise cleaned unless told not to
/// ([`COLOR_NOISE`]).
pub const VERSION: u32 = 4;

/// How hard color noise is cleaned when an edit does not say, from version 4
/// on. The noise is measured on each raw, so one number suits every ISO.
pub const COLOR_NOISE: f64 = 25.0;

/// A raw's development settings: photoRx's `[develop]` table (D-60).
///
/// ```toml
/// [develop]
/// version = 1
/// temperature = 4800  # kelvin, 2000 to 15000
/// tint = 6            # -100 (green) to 100 (magenta)
/// exposure = 0.7      # stops
/// highlights = -60    # -100 (darker, recovery) to 100 (brighter)
/// shadows = 25        # -100 (deeper) to 100 (lifted)
/// whites = 10          # -100 to 100
/// blacks = -15         # -100 to 100
/// curve = "0:0/64:52/192:204/255:255"  # the Curves step's points
/// rebuild_highlights = true  # clipped channels rebuilt
/// noise = 30           # 0 to 100, grain cleaned
/// color_noise = 40     # 0 to 100, color blotches cleaned; 25 if left out
/// dehaze = 40          # -100 to 100, haze taken away (minus adds it)
/// vibrance = 30        # -100 to 100, muted colors first
/// saturation = -10     # -100 to 100, every color alike
/// sharpen = 40         # 0 to 100, fine detail brought out
/// ```
///
/// Zeros are left out when written (but for color noise's, as its default is
/// 25 from version 4 on), and so is a white balance as shot;
/// everything missing reads as the raw as shot, so an empty table is
/// exactly that.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Develop {
    /// Which developing this was made with (`VERSION`).
    #[serde(default = "first")]
    pub version: u32,
    /// The light's color temperature in kelvin, 2000 to 15000; none for the
    /// camera's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Green (-100) to magenta (100) off the temperature's light; none for
    /// the camera's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<f64>,
    /// Stops, -5 to 5: each one doubles or halves the light.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub exposure: f64,
    /// -100 to 100 (0 to 100 in version 1, which ran the other way):
    /// plus brightens the bright tones, minus pulls them down, bringing
    /// back detail just below white.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub highlights: f64,
    /// -100 to 100 (0 to 100 in version 1): plus lifts the dark tones,
    /// opening up detail in the shadows; minus deepens them.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shadows: f64,
    /// -100 to 100 (D-67), White point in photoRx (Phil, 2026-12-05; the
    /// key stays `whites`): where the brightest tones land; up clips them
    /// sooner, down holds white back to a light gray. The top of the curve
    /// bends, the middle stays put.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub whites: f64,
    /// -100 to 100, Black point in photoRx (the key stays `blacks`): how
    /// deep the darkest tones go; down is a deeper black, up a faded one.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub blacks: f64,
    /// A tone curve (D-67), last in the tone, as the Curves step's text;
    /// none changes nothing (nor does a diagonal, which is left out).
    #[serde(default, skip_serializing_if = "no_curve")]
    pub curve: Option<Points>,
    /// Rebuild clipped channels from the ones that did not clip (D-67,
    /// `rebuild.rs`), rather than easing them to a neutral white.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rebuild_highlights: bool,
    /// 0 to 100 (D-67): how hard brightness noise (grain) is cleaned
    /// (`denoise.rs`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub noise: f64,
    /// 0 to 100: how hard color noise (blotches) is cleaned; none for the
    /// version's own ([`Sensor::color_noise`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_noise: Option<f64>,
    /// -100 to 100 (D-67): haze taken away, or with a minus added
    /// (rx-develop's `Haze`, in linear light before the tone).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub dehaze: f64,
    /// -100 to 100: more color in muted colors, sparing strong ones and
    /// skin (rx-develop's `Vibrance`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub vibrance: f64,
    /// -100 to 100: more or less color everywhere alike.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub saturation: f64,
    /// 0 to 100 (D-67): fine detail brought out, rx-develop's Sharpen at
    /// twice this percent and a radius of one sensor pixel, last of all.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sharpen: f64,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A curve that changes nothing need not be written.
fn no_curve(c: &Option<Points>) -> bool {
    c.is_none_or(|c| c.is_identity())
}

fn first() -> u32 {
    1
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Develop {
    /// The raw as shot, by the current developing (`Default`'s, usable
    /// in a `const`).
    pub const DEFAULT: Develop = Develop {
        version: VERSION,
        temperature: None,
        tint: None,
        exposure: 0.0,
        highlights: 0.0,
        shadows: 0.0,
        whites: 0.0,
        blacks: 0.0,
        curve: None,
        rebuild_highlights: false,
        noise: 0.0,
        color_noise: None,
        dehaze: 0.0,
        vibrance: 0.0,
        saturation: 0.0,
        sharpen: 0.0,
    };
}

impl Default for Develop {
    fn default() -> Develop {
        Develop::DEFAULT
    }
}

impl Develop {
    /// Whether these are the raw as shot (nothing to record but the
    /// version).
    pub fn is_as_shot(&self) -> bool {
        self.exposure == 0.0
            && self.highlights == 0.0
            && self.shadows == 0.0
            && self.whites == 0.0
            && self.blacks == 0.0
            && no_curve(&self.curve)
            && !self.rebuild_highlights
            && self.noise == 0.0
            && self.color_noise.is_none()
            && self.dehaze == 0.0
            && self.vibrance == 0.0
            && self.saturation == 0.0
            && self.sharpen == 0.0
            && self.temperature.is_none()
            && self.tint.is_none()
    }

    /// Version 1's settings in version 2's terms, the picture the same: its
    /// Highlights changes sign (see [`VERSION`]). A version 2 table is left
    /// alone, for version 3 would change its picture.
    pub fn upgraded(mut self) -> Develop {
        if self.version == 1 {
            self.highlights = -self.highlights;
            self.version = 2;
        }
        self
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
        // Version 1's ran from 0 (see VERSION).
        let low = if self.version == 1 { 0.0 } else { -100.0 };
        if !(low..=100.0).contains(&self.highlights) {
            return Err(Error(format!("highlights is {low} to 100")));
        }
        if !(low..=100.0).contains(&self.shadows) {
            return Err(Error(format!("shadows is {low} to 100")));
        }
        if !(-100.0..=100.0).contains(&self.whites) {
            return Err(Error("whites is -100 to 100".into()));
        }
        if !(-100.0..=100.0).contains(&self.blacks) {
            return Err(Error("blacks is -100 to 100".into()));
        }
        if !(0.0..=100.0).contains(&self.noise) {
            return Err(Error("noise is 0 to 100".into()));
        }
        if self
            .color_noise
            .is_some_and(|n| !(0.0..=100.0).contains(&n))
        {
            return Err(Error("color noise is 0 to 100".into()));
        }
        if !(0.0..=100.0).contains(&self.sharpen) {
            return Err(Error("sharpen is 0 to 100".into()));
        }
        for (v, name) in [
            (self.dehaze, "dehaze"),
            (self.vibrance, "vibrance"),
            (self.saturation, "saturation"),
        ] {
            if !(-100.0..=100.0).contains(&v) {
                return Err(Error(format!("{name} is -100 to 100")));
            }
        }
        let (t0, t1) = crate::wb::TEMPERATURE;
        if self.temperature.is_some_and(|t| !(t0..=t1).contains(&t)) {
            return Err(Error(format!("temperature is {t0} to {t1} K")));
        }
        let (n0, n1) = crate::wb::TINT;
        if self.tint.is_some_and(|t| !(n0..=n1).contains(&t)) {
            return Err(Error(format!("tint is {n0} to {n1}")));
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
    /// How far dark tones keep their color's proportions, 0 to 1. A tone
    /// curve run on red, green and blue apart pulls them away from each
    /// other where it is steep, so contrast alone makes dark skin redder.
    /// At 1 the darks are scaled as a whole instead, by what the curve does
    /// to their brightness; the bright tones always run apart, which lets
    /// them fade to white.
    pub hold: f32,
}

/// The look of versions 1 and 2.
pub const LOOK_1: Look = Look {
    baseline: 1.0,
    saturation: 1.0,
    shape: Shape {
        knee: 0.6,
        contrast: 0.35,
        depth: 0.0,
    },
    hold: 0.0,
};

/// The look of versions 3 and 4: more contrast, a soft black that deepens the darkest
/// tones without clipping any, and dark tones that keep their color's
/// proportions.
pub const LOOK_3: Look = Look {
    baseline: 1.0,
    saturation: 1.0,
    shape: Shape {
        knee: 0.6,
        contrast: 0.425,
        depth: 0.0125,
    },
    hold: 1.0,
};

/// The look a developing version was made with.
fn look_of(version: u32) -> Look {
    if version <= 2 { LOOK_1 } else { LOOK_3 }
}

/// No look: a linear DNG photoRx wrote is a finished picture, so its
/// light goes back through the plain sRGB curve and comes out as it went
/// in. The roll-off only matters when exposure is pushed past white.
pub const PLAIN: Look = Look {
    baseline: 0.0,
    saturation: 1.0,
    shape: Shape {
        knee: 0.6,
        contrast: 0.0,
        depth: 0.0,
    },
    hold: 0.0,
};

impl Sensor {
    /// The look `settings` develop this raw with.
    fn look(&self, settings: &Develop) -> Look {
        if self.finished {
            PLAIN
        } else {
            look_of(settings.version)
        }
    }

    /// How hard color noise is cleaned here when an edit made with
    /// developing `version` does not say. A finished picture had it done.
    pub fn color_noise(&self, version: u32) -> f64 {
        if version >= 4 && !self.finished {
            COLOR_NOISE
        } else {
            0.0
        }
    }

    /// Develop the kept sensor data with `settings`, at full size or, given
    /// `min_side`, scaled down by the largest whole factor that keeps the
    /// longer side at least that long (averaging blocks of pixels, which
    /// is fast and clean); an app shrinks the rest of the way itself if it
    /// needs an exact size.
    pub fn render(&self, settings: &Develop, min_side: Option<usize>) -> Result<Picture> {
        settings.check()?;
        Ok(self.render_look(&settings.upgraded(), min_side, self.look(settings)))
    }

    /// Where the sensor clipped, at the size `render` would draw at: white
    /// where any channel reached 99% of its clip point, black elsewhere
    /// (a block of pixels counts if any one in it did, so a small blown
    /// spot still shows). For the Raw screen's Show clipped (D-67).
    /// Nothing, for a linear DNG photoRx wrote: a finished picture.
    pub fn clipped(&self, min_side: Option<usize>) -> Picture {
        let long = self.width.max(self.height);
        let f = match min_side {
            Some(m) if m > 0 => (long / m).max(1),
            _ => 1,
        };
        let (w, h) = (self.width.div_ceil(f), self.height.div_ceil(f));
        let at = self.as_shot.map(|c| (0.99 * c * SCALE) as u16);
        let plain = self.finished;
        let mut samples = vec![0u16; w * h * 3];
        samples
            .par_chunks_exact_mut(w * 3)
            .enumerate()
            .for_each(|(oy, row)| {
                if plain {
                    return;
                }
                let (y0, y1) = (oy * f, ((oy + 1) * f).min(self.height));
                for ox in 0..w {
                    let (x0, x1) = (ox * f, ((ox + 1) * f).min(self.width));
                    let hit = (y0..y1).any(|y| {
                        self.data[(y * self.width + x0) * 3..(y * self.width + x1) * 3]
                            .chunks_exact(3)
                            .any(|p| p[0] >= at[0] || p[1] >= at[1] || p[2] >= at[2])
                    });
                    if hit {
                        row[ox * 3..ox * 3 + 3].fill(65535);
                    }
                }
            });
        Picture {
            width: w,
            height: h,
            samples,
        }
    }

    /// `render` with a look of one's choosing (look comparisons only).
    /// The channel multipliers for the settings' white balance, the
    /// smallest 1: the camera's own when none is set, or when the camera's
    /// numbers cannot be turned into a temperature.
    fn white_balance(&self, settings: &Develop) -> [f32; 3] {
        if settings.temperature.is_none() && settings.tint.is_none() {
            return self.as_shot;
        }
        let Some((t0, tint0)) = self.as_shot_white() else {
            return self.as_shot;
        };
        let t = settings.temperature.unwrap_or(t0);
        let tint = settings.tint.unwrap_or(tint0);
        crate::wb::multipliers(&self.xyz_to_cam, t, tint)
            .map(|m| m.map(|v| v as f32))
            .unwrap_or(self.as_shot)
    }

    #[doc(hidden)]
    pub fn render_look(&self, settings: &Develop, min_side: Option<usize>, look: Look) -> Picture {
        self.render_rect(settings, min_side, look, None)
    }

    /// Develop only the part `part` (left, top, width, height) of the
    /// full-size picture: the same pixels as developing all of it and
    /// cutting that part out (photoRx's zoomed view, 2026-12-05). The
    /// whole photo's measurements (rebuilt highlights, Dehaze, the noise's
    /// level) are taken from the whole sensor as ever; only the pixels are
    /// limited to the part and, for noise reduction and sharpening, the
    /// margin they reach into.
    pub fn render_part(
        &self,
        settings: &Develop,
        part: (usize, usize, usize, usize),
    ) -> Result<Picture> {
        settings.check()?;
        let (x, y, w, h) = part;
        if w == 0 || h == 0 || x + w > self.width || y + h > self.height {
            return Err(Error(format!(
                "a part {w}x{h} at {x},{y} is not inside a {}x{} photo",
                self.width, self.height
            )));
        }
        Ok(self.render_rect(&settings.upgraded(), None, self.look(settings), Some(part)))
    }

    /// `render_look`, of all the picture or of a part of it at the size
    /// drawn.
    fn render_rect(
        &self,
        settings: &Develop,
        min_side: Option<usize>,
        look: Look,
        part: Option<(usize, usize, usize, usize)>,
    ) -> Picture {
        let long = self.width.max(self.height);
        let f = match min_side {
            Some(m) if m > 0 => (long / m).max(1),
            _ => 1,
        };
        let (w, h) = (self.width.div_ceil(f), self.height.div_ceil(f));
        // What is wanted, and what is drawn: that and the margin the
        // sharpening reaches into (the noise reduction's tiles have their
        // own).
        let want = part.unwrap_or((0, 0, w, h));
        let sharpen = (settings.sharpen > 0.0)
            .then(|| {
                let given = [
                    ("sharpen".to_string(), (settings.sharpen * 2.0).to_string()),
                    ("radius".to_string(), "1".to_string()),
                ]
                .into();
                rx_develop::prepare("sharpen", &given).ok()
            })
            .flatten();
        let margin = match sharpen.as_ref().map(|s| s.reach((w, h), 1.0 / f as f64)) {
            Some(rx_develop::Reach::Margin(m)) => m,
            _ => 0,
        };
        let (dx, dy) = (want.0.saturating_sub(margin), want.1.saturating_sub(margin));
        let (dw, dh) = (
            (want.0 + want.2 + margin).min(w) - dx,
            (want.1 + want.3 + margin).min(h) - dy,
        );
        let gain = math::pow(2.0, look.baseline + settings.exposure) as f32;
        // 1. The chosen white balance's multipliers; each channel clips at
        // its own multiplier, as the camera's did.
        let clip = self.white_balance(settings);
        let ratio = [0, 1, 2].map(|c| clip[c] / self.as_shot[c]);
        // 2, rebuilt: measured once for the whole photo. Not for a linear
        // DNG photoRx wrote, a finished picture with nothing clipped to
        // rebuild.
        let rebuild = (settings.rebuild_highlights && look != PLAIN)
            .then(|| Rebuild::measure(self, ratio, clip));
        let top = rebuild.map_or(1.0, |r| r.top);
        // Sensor white, neutral, after the color matrix is 1; after the gain
        // it is `gain` (raised by rebuilding, to fit what it brings back).
        let curve = Curve::new(
            look.shape,
            gain as f64 * top as f64,
            Tones {
                highlights: settings.highlights / 100.0,
                shadows: settings.shadows / 100.0,
                whites: settings.whites / 100.0,
                blacks: settings.blacks / 100.0,
                curve: settings.curve,
            },
        );
        // For `hold`: the roll-off and the sRGB curve alone, in which the
        // color's proportions are read.
        let plain = (look.hold > 0.0).then(|| {
            let shape = Shape {
                contrast: 0.0,
                depth: 0.0,
                ..look.shape
            };
            Curve::new(shape, gain as f64 * top as f64, Tones::default())
        });
        let m = self.to_srgb;
        // 1. A pixel at a size `fac` times smaller than the sensor: its
        // block's average, in linear light, white balanced.
        let block = |fac: usize, ox: usize, oy: usize| -> [f32; 3] {
            let (y0, y1) = (oy * fac, ((oy + 1) * fac).min(self.height));
            let (x0, x1) = (ox * fac, ((ox + 1) * fac).min(self.width));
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
            [
                v[0] / n * ratio[0],
                v[1] / n * ratio[1],
                v[2] / n * ratio[2],
            ]
        };
        // At the size drawn.
        let average = |ox: usize, oy: usize| block(f, ox, oy);
        // 2 and 3, for one pixel: into linear sRGB.
        let to_linear = |v: [f32; 3]| -> [f32; 3] {
            // 2. How close the most-filled channel is to its clip point;
            // from 90% on, ease every channel toward the level all three
            // reach (1, the least amplified one's). Or rebuild.
            let full = (v[0] / clip[0]).max(v[1] / clip[1]).max(v[2] / clip[2]);
            let k = math::smoothstep(0.9, 1.0, full);
            let v = if let Some(r) = &rebuild {
                r.pixel(v, clip)
            } else if k > 0.0 {
                [
                    v[0] + k * (v[0].min(1.0) - v[0]),
                    v[1] + k * (v[1].min(1.0) - v[1]),
                    v[2] + k * (v[2].min(1.0) - v[2]),
                ]
            } else {
                v
            };
            // 3: camera color to linear sRGB, saturation around the
            // pixel's luminance (Rec. 709 weights).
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
            lin
        };
        // 3b. Dehaze (D-67, rx-develop's `Haze`), when set: measured once
        // for the whole photo on a grid over the sensor, each cell through
        // 1 to 3 as a pixel is, so the preview and the export agree.
        let haze = (settings.dehaze != 0.0).then(|| {
            let gs = long.div_ceil(rx_develop::HAZE_GRID_LONG).max(1);
            let (gw, gh) = (self.width.div_ceil(gs), self.height.div_ceil(gs));
            let grid: Vec<[f32; 3]> = (0..gw * gh)
                .into_par_iter()
                .map(|i| to_linear(block(gs, i % gw, i / gw)))
                .collect();
            let cell = (
                gs as f32 / self.width as f32,
                gs as f32 / self.height as f32,
            );
            rx_develop::Haze::measure(&grid, gw, gh, cell, settings.dehaze)
        });
        let haze = haze.flatten();
        // 3c. Vibrance and Saturation (rx-develop's `Vibrance`), before the
        // tone: no white yet, values past 1 are highlights to roll off.
        let vibrance = rx_develop::Vibrance::new(settings.vibrance, settings.saturation);
        // A pixel's center at the size drawn, as shares of the photo.
        let (sx, sy) = (f as f32 / self.width as f32, f as f32 / self.height as f32);
        // 2 to 5, for one pixel at (ox, oy), into its three samples.
        let finish = |v: [f32; 3], (ox, oy): (usize, usize), out: &mut [u16]| {
            let mut lin = to_linear(v);
            if let Some(h) = &haze {
                lin = h.pixel(lin, ((ox as f32 + 0.5) * sx, (oy as f32 + 0.5) * sy));
            }
            if let Some(v) = &vibrance {
                lin = v.pixel(lin, None);
            }
            // 4, 5.
            let light = lin.map(|v| v.max(0.0) * gain);
            let mut done = light.map(|v| curve.at(v));
            // The darks scaled as a whole (`Look::hold`): fully up to a
            // quarter of the way to white, not at all from 60%.
            if let Some(plain) = &plain {
                let y = 0.2126 * light[0] + 0.7152 * light[1] + 0.0722 * light[2];
                let (from, to) = (plain.at(y), curve.at(y));
                let k = look.hold * (1.0 - math::smoothstep(0.25, 0.6, to));
                if k > 0.0 && from > 0.0 {
                    let scale = to / from;
                    for c in 0..3 {
                        let whole = (plain.at(light[c]) * scale).min(1.0);
                        done[c] += k * (whole - done[c]);
                    }
                }
            }
            for c in 0..3 {
                out[c] = (done[c] * 65535.0 + 0.5) as u16;
            }
        };
        let mut samples = vec![0u16; dw * dh * 3];
        // 1b. Noise reduction (`denoise.rs`), when set: on the white-
        // balanced pixels before anything else, in tiles a band of rows at
        // a time, the tiles of a band side by side on the threads.
        let denoise = Denoise::measure(
            &average,
            w,
            h,
            (settings.noise / 100.0) as f32,
            (settings
                .color_noise
                .unwrap_or_else(|| self.color_noise(settings.version))
                / 100.0) as f32,
        );
        // Rows (and, for noise reduction, tiles) of the drawn rectangle,
        // which is the whole picture unless a part was asked for.
        match &denoise {
            None => samples
                .par_chunks_exact_mut(dw * 3)
                .enumerate()
                .for_each(|(r, row)| {
                    let oy = dy + r;
                    for c in 0..dw {
                        let ox = dx + c;
                        finish(average(ox, oy), (ox, oy), &mut row[c * 3..c * 3 + 3]);
                    }
                }),
            Some(d) => {
                samples
                    .par_chunks_mut(dw * 3 * TILE)
                    .enumerate()
                    .for_each(|(band, rows)| {
                        let (y0, th) = (dy + band * TILE, rows.len() / (dw * 3));
                        let tiles: Vec<(usize, usize, Vec<[f32; 3]>)> = (0..dw.div_ceil(TILE))
                            .into_par_iter()
                            .map(|k| {
                                let (x0, tw) = (dx + k * TILE, TILE.min(dw - k * TILE));
                                (x0, tw, d.tile(&average, (w, h), (x0, y0), (tw, th)))
                            })
                            .collect();
                        for (x0, tw, t) in tiles {
                            for y in 0..th {
                                for x in 0..tw {
                                    let i = (y * dw + x0 - dx + x) * 3;
                                    finish(t[y * tw + x], (x0 + x, y0 + y), &mut rows[i..i + 3]);
                                }
                            }
                        }
                    })
            }
        }
        // 6. Sharpening (D-67), on the finished picture: rx-develop's
        // Sharpen step, its radius in sensor pixels, so a preview drawn
        // `f` times smaller is sharpened as the export will look at that
        // size. On a part, the margin drawn around it holds what it
        // reaches for.
        if let Some(sharpen) = &sharpen {
            sharpen.apply_part(&mut samples, dw, dh, (dx, dy), (w, h), 1.0 / f as f64);
        }
        // The part wanted, cut from what was drawn.
        if (dx, dy, dw, dh) != want {
            let (ox, oy) = (want.0 - dx, want.1 - dy);
            samples = (0..want.3)
                .flat_map(|r| {
                    let i = ((oy + r) * dw + ox) * 3;
                    samples[i..i + want.2 * 3].to_vec()
                })
                .collect();
        }
        Picture {
            width: want.2,
            height: want.3,
            samples,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Color noise left alone: these tiny pictures are all edges, which
    /// measure as noise.
    const QUIET: Develop = Develop {
        color_noise: Some(0.0),
        ..Develop::DEFAULT
    };

    /// Version 4 is version 3 with its color noise cleaned, unless told not
    /// to be; before it, and on a finished picture, nothing is cleaned.
    #[test]
    fn color_noise_is_cleaned_by_default_from_version_4() {
        let px: Vec<u16> = (0..64 * 64 * 3u32)
            .map(|i| 9000 + (i.wrapping_mul(2_654_435_761) >> 21) as u16)
            .collect();
        let mut s = Sensor::from_parts(64, 64, px, [1.0; 3]);
        let by = |s: &Sensor, version, color_noise| {
            let d = Develop {
                version,
                color_noise,
                ..Develop::DEFAULT
            };
            s.render(&d, None).unwrap().samples
        };
        assert_eq!(by(&s, 4, None), by(&s, 3, Some(COLOR_NOISE)));
        assert_eq!(by(&s, 4, Some(0.0)), by(&s, 3, None));
        assert_ne!(by(&s, 4, None), by(&s, 3, None));
        s.finished = true;
        assert_eq!(by(&s, 4, None), by(&s, 4, Some(0.0)));
        // A 0 is a choice, so it is written.
        assert!(!QUIET.is_as_shot());
        let text = toml::to_string(&QUIET).unwrap();
        assert_eq!(text, "version = 4\ncolor_noise = 0.0\n");
    }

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
    fn held_shadows_keep_their_color_s_proportions() {
        // Skin in shade, and a gray.
        let look = |hold| Look {
            shape: Shape {
                contrast: 0.6,
                ..LOOK_1.shape
            },
            hold,
            ..LOOK_1
        };
        let run = |rgb, hold| {
            let p = flat(2, 2, rgb, [1.0; 3]).render_look(&Develop::DEFAULT, None, look(hold));
            [
                p.samples[0] as f64,
                p.samples[1] as f64,
                p.samples[2] as f64,
            ]
        };
        let skin = [0.03, 0.018, 0.015];
        let (apart, held) = (run(skin, 0.0), run(skin, 1.0));
        assert!(
            held[0] / held[1] < apart[0] / apart[1] - 0.02,
            "less red against green: {held:?}, apart {apart:?}"
        );
        // As dark either way: only the color differs.
        assert!(
            (held[1] / apart[1] - 1.0).abs() < 0.12,
            "{held:?} {apart:?}"
        );
        let gray = run([0.02; 3], 1.0);
        assert!(gray[0] == gray[1] && gray[1] == gray[2], "{gray:?}");
    }

    /// A raw keeps the look it was edited with: versions 1 and 2 share one,
    /// version 3 has its own, and a finished picture has none.
    #[test]
    fn each_version_keeps_its_own_look() {
        let mut s = flat(2, 2, [0.03, 0.018, 0.015], [1.0; 3]);
        let by = |s: &Sensor, version| {
            let d = Develop {
                version,
                ..Develop::DEFAULT
            };
            let whole = s.render(&d, None).unwrap().samples;
            // Zoomed in, a part of the raw is developed alone.
            let part = s.render_part(&d, (0, 0, 2, 2)).unwrap().samples;
            assert_eq!(whole, part, "version {version}");
            whole
        };
        let old = s.render_look(&Develop::DEFAULT, None, LOOK_1).samples;
        assert_eq!(by(&s, 1), old);
        assert_eq!(by(&s, 2), old);
        assert_eq!(
            by(&s, 3),
            s.render_look(&Develop::DEFAULT, None, LOOK_3).samples
        );
        assert!(by(&s, 3)[0] < old[0], "deeper darks");
        s.finished = true;
        assert_eq!(by(&s, 2), by(&s, 3));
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
        // Version 1's Highlights ran the other way: upgraded, it changes
        // sign; version 2 takes minus values, version 1 did not.
        let up = d.upgraded();
        assert_eq!((up.version, up.highlights, up.exposure), (2, -60.0, 0.7));
        assert!(up.check().is_ok());
        let old_minus = Develop {
            version: 1,
            shadows: -10.0,
            ..Develop::default()
        };
        assert!(old_minus.check().is_err());
        let empty: Develop = toml::from_str("").unwrap();
        assert!(empty.is_as_shot());
        assert!(toml::from_str::<Develop>("contrast = 2").is_err());
        let newer = Develop {
            version: VERSION + 1,
            ..Develop::default()
        };
        assert!(newer.check().is_err());
    }

    /// A sensor whose left half is one color and right half another.
    fn halves(left: [f32; 3], right: [f32; 3], as_shot: [f32; 3]) -> Sensor {
        let (w, h) = (16, 8);
        let px = |rgb: [f32; 3]| rgb.map(|v| (v * SCALE).round() as u16);
        let mut data = Vec::with_capacity(w * h * 3);
        for _ in 0..h {
            for x in 0..w {
                data.extend(px(if x < w / 2 { left } else { right }));
            }
        }
        Sensor::from_parts(w, h, data, as_shot)
    }

    /// The first and last pixels' samples: one from each half.
    fn ends(p: &Picture) -> ([u16; 3], [u16; 3]) {
        let n = p.samples.len();
        let s = |i: usize| [p.samples[i], p.samples[i + 1], p.samples[i + 2]];
        (s(0), s(n - 3))
    }

    const REBUILD: Develop = Develop {
        rebuild_highlights: true,
        ..Develop::DEFAULT
    };

    #[test]
    fn rebuilding_keeps_a_clipped_cloud_s_shape() {
        let rebuild = Develop {
            rebuild_highlights: true,
            ..QUIET
        };
        // Green clipped in both halves; red and blue, amplified less by
        // this white balance, did not, and differ.
        let s = halves([1.2, 1.0, 1.2], [1.5, 1.0, 1.5], [2.0, 1.0, 1.6]);
        let (a, b) = ends(&s.render(&QUIET, None).unwrap());
        assert_eq!(a, b, "eased to white, both halves alike");
        let (a, b) = ends(&s.render(&rebuild, None).unwrap());
        assert!(
            a[0] < b[0],
            "rebuilt: the brighter half is brighter, {a:?} {b:?}"
        );
        assert!(a[0] == a[1] && a[1] == a[2], "and still neutral, {a:?}");
    }

    #[test]
    fn rebuilding_keeps_a_warm_highlight_warm() {
        // Skin in sun: the left half unclipped, the right half brighter,
        // green clipped. Eased, the right half goes neutral white; rebuilt
        // with the edge's proportions, it stays warm.
        // A stop down, as one brings highlights back: room to see them.
        let s = halves([1.2, 0.85, 0.75], [1.6, 1.0, 1.0], [2.0, 1.0, 1.6]);
        let down = Develop {
            exposure: -1.0,
            ..QUIET
        };
        let up = Develop {
            exposure: -1.0,
            ..REBUILD
        };
        let (_, eased) = ends(&s.render(&down, None).unwrap());
        let (_, rebuilt) = ends(&s.render(&up, None).unwrap());
        assert!(eased[0] == eased[1] && eased[1] == eased[2], "{eased:?}");
        assert!(
            rebuilt[0] > rebuilt[1] && rebuilt[1] > rebuilt[2],
            "{rebuilt:?}"
        );
        assert!(rebuilt[0] - rebuilt[2] > 2500, "{rebuilt:?}");
    }

    #[test]
    fn the_clipped_map_marks_what_reached_the_sensor_s_white() {
        let s = halves([1.2, 0.85, 0.75], [1.6, 1.0, 1.0], [2.0, 1.0, 1.6]);
        let (a, b) = ends(&s.clipped(None));
        assert_eq!((a, b), ([0; 3], [65535; 3]));
        // Scaled down, a block with any clipped pixel counts.
        let small = s.clipped(Some(8));
        assert_eq!((small.width, small.height), (8, 4));
        assert_eq!(small.samples[3 * 4..3 * 5], [65535; 3]);
        assert_eq!(small.samples[3 * 3..3 * 4], [0; 3]);
    }

    #[test]
    fn rebuilding_leaves_all_clipped_white_and_unclipped_alone() {
        let blown = flat(2, 2, [2.0, 1.0, 1.6], [2.0, 1.0, 1.6]);
        let p = blown.render(&REBUILD, None).unwrap();
        assert_eq!(&p.samples[..3], &[65535, 65535, 65535]);
        let plain = flat(4, 4, [0.5, 0.3, 0.2], [2.0, 1.0, 1.6]);
        assert_eq!(
            plain.render(&REBUILD, None).unwrap().samples,
            plain.render(&Develop::default(), None).unwrap().samples
        );
        // Kept as one line in the table.
        let text = toml::to_string(&REBUILD).unwrap();
        assert_eq!(text, "version = 4\nrebuild_highlights = true\n");
        assert!(!REBUILD.is_as_shot());
    }

    #[test]
    fn the_curve_shapes_the_finished_tone_and_a_diagonal_changes_nothing() {
        let s = flat(2, 2, [0.1, 0.1, 0.1], [1.0; 3]);
        let plain = s.render(&Develop::default(), None).unwrap().samples[0];
        let with = |text: &str| Develop {
            curve: Some(Points::parse(text).unwrap()),
            ..Develop::default()
        };
        // A gray at about 37% with no curve: lifted midtones lift it.
        assert!(
            s.render(&with("0:0/128:170/255:255"), None)
                .unwrap()
                .samples[0]
                > plain
        );
        assert!(s.render(&with("0:0/128:90/255:255"), None).unwrap().samples[0] < plain);
        let diagonal = with("0:0/255:255");
        assert_eq!(s.render(&diagonal, None).unwrap().samples[0], plain);
        assert!(diagonal.is_as_shot());
        assert_eq!(toml::to_string(&diagonal).unwrap(), "version = 4\n");
        // Written and read as the Curves step's text.
        let d = with("0:0/64:52/192:204/255:255");
        let text = toml::to_string(&d).unwrap();
        assert!(
            text.contains("curve = \"0:0/64:52/192:204/255:255\""),
            "{text}"
        );
        assert_eq!(toml::from_str::<Develop>(&text).unwrap(), d);
        assert!(toml::from_str::<Develop>("version = 2\ncurve = \"0:0\"").is_err());
    }

    #[test]
    fn vibrance_and_saturation_move_color_not_gray() {
        // A muted blue half and a gray half.
        let s = halves([0.10, 0.11, 0.15], [0.12, 0.12, 0.12], [1.0; 3]);
        let plain = ends(&s.render(&QUIET, None).unwrap());
        let spread = |p: [u16; 3]| p.iter().max().unwrap() - p.iter().min().unwrap();
        for d in [
            Develop {
                vibrance: 80.0,
                ..QUIET
            },
            Develop {
                saturation: 60.0,
                ..QUIET
            },
        ] {
            let (blue, gray) = ends(&s.render(&d, None).unwrap());
            assert!(
                spread(blue) > spread(plain.0) + 500,
                "{d:?}: {blue:?} vs {:?}",
                plain.0
            );
            assert_eq!(gray, plain.1, "gray untouched");
            assert!(!d.is_as_shot());
        }
        let bw = Develop {
            saturation: -100.0,
            ..QUIET
        };
        let (blue, _) = ends(&s.render(&bw, None).unwrap());
        assert!(spread(blue) <= 2, "{blue:?}");
    }

    #[test]
    fn dehaze_restores_contrast_and_minus_adds_haze() {
        // A textured scene: dark green and brown squares, under a bright
        // bluish haze over the right half (camera RGB, 1.0 white).
        let (w, h) = (240, 160);
        let haze = [0.55, 0.6, 0.7];
        let mut data = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let scene = if (x / 6 + y / 6) % 2 == 0 {
                    [0.03, 0.12, 0.03]
                } else {
                    [0.15, 0.07, 0.03]
                };
                let t = if y < h / 6 {
                    0.0
                } else if x < w / 2 {
                    1.0
                } else {
                    0.4
                };
                let v = [0, 1, 2].map(|c| scene[c] * t + haze[c] * (1.0 - t));
                data.extend(v.map(|v| (v * SCALE).round() as u16));
            }
        }
        let s = Sensor::from_parts(w, h, data, [1.0; 3]);
        // Contrast on the hazy side: the spread of green over a region.
        let spread = |p: &Picture| {
            let mut vals = vec![];
            for y in h / 3..h - 8 {
                for x in w / 2 + 16..w - 8 {
                    vals.push(p.samples[(y * w + x) * 3 + 1] as i32);
                }
            }
            vals.iter().max().unwrap() - vals.iter().min().unwrap()
        };
        let plain = spread(&s.render(&Develop::default(), None).unwrap());
        let clear = Develop {
            dehaze: 80.0,
            ..Develop::DEFAULT
        };
        let veil = Develop {
            dehaze: -80.0,
            ..Develop::DEFAULT
        };
        let cleared = spread(&s.render(&clear, None).unwrap());
        let veiled = spread(&s.render(&veil, None).unwrap());
        assert!(cleared as f64 > plain as f64 * 1.5, "{plain} -> {cleared}");
        assert!((veiled as f64) < plain as f64 * 0.9, "{plain} -> {veiled}");
        // A preview (a quarter the size) clears alike.
        let small = s.render(&clear, Some(60)).unwrap();
        assert_eq!(small.width, 60);
        assert!(toml::to_string(&clear).unwrap().contains("dehaze = 80.0"));
        assert!(
            Develop {
                dehaze: 101.0,
                ..Develop::DEFAULT
            }
            .check()
            .is_err()
        );
    }

    #[test]
    fn sharpening_raises_an_edge_s_contrast() {
        // A soft step from dark to light: sharpened, the dark side dips
        // and the light side peaks beside it.
        let (w, h) = (32, 4);
        let mut data = Vec::with_capacity(w * h * 3);
        for _ in 0..h {
            for x in 0..w {
                let v = 0.05 + 0.15 * ((x as f32 - 15.5) / 1.5).tanh().mul_add(0.5, 0.5);
                data.extend([v; 3].map(|v| (v * SCALE).round() as u16));
            }
        }
        let s = Sensor::from_parts(w, h, data, [1.0; 3]);
        let row = |d: &Develop| -> Vec<u16> {
            s.render(d, None)
                .unwrap()
                .samples
                .chunks(3)
                .take(w)
                .map(|p| p[1])
                .collect()
        };
        let plain = row(&Develop::default());
        let sharp = row(&Develop {
            sharpen: 60.0,
            ..Develop::DEFAULT
        });
        assert!(
            sharp[13] < plain[13] && sharp[18] > plain[18],
            "{plain:?}\n{sharp:?}"
        );
        // Flat areas far from the edge stay put.
        assert!((sharp[2] as i32 - plain[2] as i32).abs() < 50);
        assert!(
            Develop {
                sharpen: -1.0,
                ..Develop::DEFAULT
            }
            .check()
            .is_err()
        );
    }

    #[test]
    fn a_part_develops_as_the_same_part_of_the_whole() {
        // Texture at several sizes, a clipped patch, noise; every setting
        // that reaches across pixels or measures the whole photo.
        let (w, h) = (300, 200);
        let mut seed = 99u32;
        let mut data = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let base = 0.2 + 0.15 * ((x as f32) * 0.21).sin() * ((y as f32) * 0.13).cos();
                let hot = if (120..170).contains(&x) && (60..100).contains(&y) {
                    0.9
                } else {
                    0.0
                };
                for k in [1.0f32, 0.8, 0.6] {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    let n = (seed as f32 / u32::MAX as f32 - 0.5) * 0.04;
                    data.push((((base * k + hot + n).clamp(0.0, 1.2)) * SCALE) as u16);
                }
            }
        }
        let s = Sensor::from_parts(w, h, data, [1.8, 1.0, 1.4]);
        let settings = [
            Develop::default(),
            Develop {
                exposure: 0.4,
                shadows: 30.0,
                curve: Some(Points::parse("0:0/128:150/255:255").unwrap()),
                ..Develop::DEFAULT
            },
            Develop {
                sharpen: 70.0,
                ..Develop::DEFAULT
            },
            Develop {
                noise: 50.0,
                color_noise: Some(40.0),
                sharpen: 30.0,
                ..Develop::DEFAULT
            },
            Develop {
                rebuild_highlights: true,
                dehaze: 40.0,
                vibrance: 50.0,
                ..Develop::DEFAULT
            },
        ];
        for d in &settings {
            let whole = s.render(d, None).unwrap();
            for part in [
                (37, 41, 90, 70),
                (0, 0, 64, 50),
                (250, 150, 50, 50),
                (0, 0, w, h),
            ] {
                let got = s.render_part(d, part).unwrap();
                let (x0, y0, pw, ph) = part;
                let want: Vec<u16> = (y0..y0 + ph)
                    .flat_map(|y| whole.samples[(y * w + x0) * 3..(y * w + x0 + pw) * 3].to_vec())
                    .collect();
                assert_eq!((got.width, got.height), (pw, ph));
                assert!(got.samples == want, "{d:?} at {part:?}");
            }
        }
        assert!(
            s.render_part(&Develop::default(), (280, 0, 40, 10))
                .is_err()
        );
    }
}
