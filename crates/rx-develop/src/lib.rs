//! rx-develop: the photo development tools photoRx adds to glitchRx's
//! engine, written to be shared by both apps (photoRx SPEC D-48).
//!
//! Each tool works on an upright RGB picture (three samples a pixel, row
//! after row), which is glitchRx's raster, at 8 or 16 bits a sample
//! ([`Sample`]; 16 since 0.7.0, for raws). Inside, a tool works in
//! floating point and, where light adds up (exposure, white balance), in
//! linear light: the sRGB curve is undone first and put back after, so +1
//! stop really doubles the light rather than the stored number.
//!
//! The crate knows nothing of setlists, steps or opacity: an app reads a
//! tool's settings as text (as glitchRx keeps every parameter), asks
//! [`prepare`] for a ready tool, and runs it with [`Prepared::apply`].
//! Blending a result over its input, masks and the order of steps are the
//! app's job.

use std::collections::BTreeMap;
use std::fmt;

mod detail;
pub mod geometry;
mod haze;
mod hue;
mod light;
mod local;
mod sample;
mod vibrance;
mod zones;

pub use haze::{GRID_LONG as HAZE_GRID_LONG, Haze};
pub use hue::{Place, place, spread};
pub use local::{FINEST as DETAIL_FINEST, SPAN_DOUBLINGS as DETAIL_DOUBLINGS};
pub use sample::Sample;
pub use vibrance::Vibrance;
pub use zones::{STOPS as ZONE_STOPS, zone_map};

/// A tool's setting: always a number, shown as a slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamInfo {
    pub name: &'static str,
    /// Whole numbers only.
    pub int: bool,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    /// One line on what it does, for the GUI's help.
    pub help: &'static str,
}

/// A tool, as an app lists it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolInfo {
    /// The id written in setlists. Never changed once released, and never
    /// one of glitchRx's effect ids.
    pub id: &'static str,
    /// Raised when the same settings would make a different picture.
    pub version: u32,
    /// The tool's plain name.
    pub name: &'static str,
    /// Where photoRx's tool rail shows it: `light`, `color`, `pixel` or
    /// `geometry`.
    pub group: &'static str,
    pub summary: &'static str,
    pub details: &'static str,
    pub params: &'static [ParamInfo],
    /// Settings drawn as curves (hue curves), after the numbers.
    pub curves: &'static [CurveInfo],
}

/// A setting drawn as a curve: points `IN:OUT` from 0 to 255, inputs
/// rising, joined by `/` (the text of glitchRx's Curves step). Flat along
/// the middle (128) is no change, and that is every curve's default
/// ([`FLAT_CURVE`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveInfo {
    pub name: &'static str,
    /// What runs across the curve.
    pub across: Across,
    /// One line on what it does, for the GUI's help.
    pub help: &'static str,
}

/// What runs across a curve, left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Across {
    /// The hue circle, once round; the ends are the same hue, so the
    /// curve wraps.
    Hue,
    /// The brightness, black to white.
    Brightness,
    /// Zones of light (D-67, Zone EQ): stops under white, from 8 under
    /// (`ZONE_STOPS`) to white, evenly.
    Zones,
    /// The size of detail (D-67, Detail EQ): the largest at the left,
    /// `DETAIL_DOUBLINGS` doublings down to `DETAIL_FINEST` of the long side.
    Detail,
}

/// A curve that changes nothing: flat along the middle.
pub const FLAT_CURVE: &str = "0:128/255:128";
/// The most points a curve may have (as glitchRx's Curves).
pub const MAX_CURVE_POINTS: usize = 16;

/// Every tool, in the order the rail lists them.
pub static TOOLS: &[&ToolInfo] = &[
    &light::EXPOSURE,
    &light::WHITE_BALANCE,
    &hue::HUE_CURVES,
    &vibrance::VIBRANCE,
    &haze::DEHAZE,
    &local::DETAIL_EQ,
    &zones::ZONE_EQ,
    &detail::SHARPEN,
    &geometry::STRAIGHTEN,
    &geometry::PERSPECTIVE,
];

/// The tool with this id.
pub fn lookup(id: &str) -> Option<&'static ToolInfo> {
    TOOLS.iter().copied().find(|t| t.id == id)
}

/// A setting that cannot be used, or a tool that does not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A tool with its settings read and checked, ready to run.
#[derive(Debug, Clone)]
pub enum Prepared {
    /// A gain on each of red, green and blue in linear light (the light
    /// times `gain[c]`, divided by `divide`): tools that change each value
    /// on its own, whatever its neighbours (exposure, white balance). Run
    /// through a lookup table built for the picture's depth.
    Gains { gain: [f64; 3], divide: f64 },
    /// Sharpen and noise: shares of full strength, the radius in the
    /// photo's pixels.
    Detail {
        amount: f64,
        radius: f64,
        noise: f64,
    },
    /// Detail EQ (D-67): a gain per level of detail, and Midtones.
    DetailEq(Box<local::DetailEq>),
    /// Vibrance and Saturation (D-67); None changes nothing.
    Vibrance(Option<vibrance::Vibrance>),
    /// Dehaze (D-67): the amount, -100 to 100, measured on each picture.
    Dehaze { amount: f64 },
    /// Hue curves (D-67): three tables round the hue circle.
    Hue(Box<hue::HueCurves>),
    /// Zone EQ (D-67): a gain per zone, the map's reach.
    Zones(Box<zones::ZoneEq>),
    /// Straighten and perspective: a turn and tilts, which keep the size.
    Warp(geometry::Warp),
}

impl Prepared {
    /// Run the tool on `rgb`, a `width` x `height` picture. `scale` is the
    /// picture's size as a share of the photo's (a preview at a quarter of
    /// the width is 0.25), so tools that reach across pixels (sharpening)
    /// look the same on a preview as on the export.
    pub fn apply<S: Sample>(&self, rgb: &mut [S], width: usize, height: usize, scale: f64) {
        assert_eq!(
            rgb.len(),
            width * height * 3,
            "an RGB picture of {width}x{height}"
        );
        match self {
            Prepared::Gains { gain, divide } => {
                let t: [Vec<S>; 3] = std::array::from_fn(|c| light::table(gain[c], *divide));
                for px in rgb.chunks_exact_mut(3) {
                    px[0] = t[0][px[0].index()];
                    px[1] = t[1][px[1].index()];
                    px[2] = t[2][px[2].index()];
                }
            }
            Prepared::Detail {
                amount,
                radius,
                noise,
            } => detail::apply(rgb, width, height, scale, *amount, *radius, *noise),
            Prepared::DetailEq(d) => d.apply(rgb, width, height),
            Prepared::Vibrance(v) => {
                if let Some(v) = v {
                    v.apply(rgb)
                }
            }
            Prepared::Dehaze { amount } => haze::apply(rgb, width, height, *amount),
            Prepared::Hue(h) => h.apply(rgb),
            Prepared::Zones(z) => z.apply(rgb, width, height),
            Prepared::Warp(w) => w.apply(rgb, width, height),
        }
    }

    /// Whether the tool changes nothing with these settings (all at their
    /// defaults), so an app may skip it.
    pub fn is_identity(&self) -> bool {
        match self {
            // At 8 bits the tables change nothing (the test of old).
            Prepared::Gains { gain, divide } => gain.iter().all(|&g| {
                light::table::<u8>(g, *divide)
                    .iter()
                    .enumerate()
                    .all(|(i, &v)| i == v as usize)
            }),
            Prepared::Detail { amount, noise, .. } => *amount == 0.0 && *noise == 0.0,
            Prepared::DetailEq(d) => d.is_identity(),
            Prepared::Vibrance(v) => v.is_none(),
            Prepared::Dehaze { amount } => *amount == 0.0,
            Prepared::Hue(h) => h.is_identity(),
            Prepared::Zones(z) => z.is_identity(),
            Prepared::Warp(w) => w.is_identity(),
        }
    }
}

/// The settings a tool was given, read and checked against its list:
/// unknown names, text that is not a number, and values out of range are
/// refused, naming the tool. A missing setting takes its default.
pub fn settings(tool: &ToolInfo, given: &BTreeMap<String, String>) -> Result<Vec<f64>, Error> {
    if let Some(k) = given.keys().find(|k| {
        !tool.params.iter().any(|p| p.name == k.as_str())
            && !tool.curves.iter().any(|c| c.name == k.as_str())
    }) {
        return Err(Error(format!("{} has no setting `{k}`", tool.name)));
    }
    tool.params
        .iter()
        .map(|p| {
            let Some(text) = given.get(p.name) else {
                return Ok(p.default);
            };
            let v: f64 = text
                .trim()
                .parse()
                .ok()
                .filter(|v: &f64| v.is_finite())
                .ok_or_else(|| {
                    Error(format!(
                        "{}: {} must be a number, not `{text}`",
                        tool.name, p.name
                    ))
                })?;
            if p.int && v.fract() != 0.0 {
                return Err(Error(format!(
                    "{}: {} must be a whole number",
                    tool.name, p.name
                )));
            }
            if !(p.min..=p.max).contains(&v) {
                return Err(Error(format!(
                    "{}: {} must be from {} to {}, not {v}",
                    tool.name, p.name, p.min, p.max
                )));
            }
            Ok(v)
        })
        .collect()
}

/// A tool's curves as given, read and checked (see [`CurveInfo`]): at
/// least two points, at most [`MAX_CURVE_POINTS`], each from 0 to 255,
/// inputs rising. A missing curve is flat.
pub fn curves(
    tool: &ToolInfo,
    given: &BTreeMap<String, String>,
) -> Result<Vec<Vec<(f64, f64)>>, Error> {
    tool.curves
        .iter()
        .map(|c| {
            let text = given.get(c.name).map_or(FLAT_CURVE, String::as_str);
            let bad = || {
                Error(format!(
                    "{}: {} must be IN:OUT points from 0 to 255, inputs rising, joined by /, \
                     not `{text}`",
                    tool.name, c.name
                ))
            };
            let mut pts: Vec<(f64, f64)> = Vec::new();
            for part in text.split('/') {
                let (x, y) = part.split_once(':').ok_or_else(bad)?;
                let x: u8 = x.trim().parse().map_err(|_| bad())?;
                let y: u8 = y.trim().parse().map_err(|_| bad())?;
                if pts.last().is_some_and(|&(px, _)| f64::from(x) <= px) {
                    return Err(bad());
                }
                pts.push((x.into(), y.into()));
            }
            if !(2..=MAX_CURVE_POINTS).contains(&pts.len()) {
                return Err(bad());
            }
            Ok(pts)
        })
        .collect()
}

/// Run `f` on bands of whole pixels of an RGB picture, one band per
/// processor at once. For tools where each pixel is its own, so the
/// result is the same however the picture is cut.
pub(crate) fn bands<S: Sample>(rgb: &mut [S], f: impl Fn(&mut [S]) + Sync) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Small pictures (previews) are not worth the threads.
    let per = (rgb.len() / 3).div_ceil(threads).max(1 << 16) * 3;
    if per >= rgb.len() {
        f(rgb);
        return;
    }
    std::thread::scope(|s| {
        for band in rgb.chunks_mut(per) {
            let f = &f;
            s.spawn(move || f(band));
        }
    });
}

/// Read a tool's settings and make it ready to run.
pub fn prepare(id: &str, given: &BTreeMap<String, String>) -> Result<Prepared, Error> {
    let tool = lookup(id).ok_or_else(|| Error(format!("no tool `{id}`")))?;
    let v = settings(tool, given)?;
    Ok(match id {
        "exposure" => light::exposure(v[0]),
        "whitebalance" => light::white_balance(v[0], v[1]),
        "sharpen" => detail::sharpen(v[0], v[1], v[2]),
        "huecurves" => hue::hue_curves(&curves(tool, given)?),
        "detaileq" => local::detail_eq(&curves(tool, given)?[0], v[0]),
        "vibrance" => vibrance::vibrance(v[0], v[1]),
        "dehaze" => haze::dehaze(v[0]),
        "zoneeq" => zones::zone_eq(&curves(tool, given)?[0], v[0]),
        "straighten" => geometry::straighten(v[0]),
        "perspective" => geometry::perspective(v[0], v[1]),
        _ => unreachable!("every listed tool is prepared here"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn given(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn settings_are_checked_and_name_the_tool() {
        assert!(prepare("exposure", &given(&[])).unwrap().is_identity());
        for bad in [
            ("ev", "1"),
            ("exposure", "lots"),
            ("exposure", "9"),
            ("exposure", "NaN"),
        ] {
            let e = prepare("exposure", &given(&[bad])).unwrap_err().to_string();
            assert!(e.contains("Exposure"), "{e}");
        }
        assert!(prepare("glow", &given(&[])).is_err());
    }

    #[test]
    fn every_tool_has_a_unique_id_and_sane_defaults() {
        for (i, t) in TOOLS.iter().enumerate() {
            assert!(TOOLS[..i].iter().all(|o| o.id != t.id), "{}", t.id);
            for p in t.params {
                assert!(
                    p.min <= p.default && p.default <= p.max,
                    "{}.{}",
                    t.id,
                    p.name
                );
            }
            // At its defaults, a tool changes nothing.
            assert!(
                prepare(t.id, &BTreeMap::new()).unwrap().is_identity(),
                "{}",
                t.id
            );
        }
    }

    #[test]
    fn at_16_bits_every_tool_agrees_with_8_and_keeps_its_steps() {
        // A smooth ramp, the same at both depths.
        let (w, h) = (64, 8);
        let ramp8: Vec<u8> = (0..w * h * 3).map(|i| ((i / 3) % w * 4) as u8).collect();
        let ramp16: Vec<u16> = ramp8.iter().map(|&v| v as u16 * 257).collect();
        let cases: &[(&str, &[(&str, &str)])] = &[
            ("exposure", &[("exposure", "0.6")]),
            ("whitebalance", &[("temperature", "40"), ("tint", "-20")]),
            ("sharpen", &[("sharpen", "80"), ("noise", "30")]),
            ("detaileq", &[("detail", "0:128/120:220/255:160")]),
            ("vibrance", &[("vibrance", "70"), ("saturation", "-20")]),
            ("dehaze", &[("amount", "60")]),
            (
                "zoneeq",
                &[("zones", "0:128/90:200/255:128"), ("size", "20")],
            ),
            (
                "huecurves",
                &[
                    ("saturation", "0:128/60:200/255:128"),
                    ("hue", "0:128/120:60/255:128"),
                ],
            ),
            ("straighten", &[("angle", "3")]),
        ];
        for (id, settings) in cases {
            let p = prepare(id, &given(settings)).unwrap();
            let (mut a, mut b) = (ramp8.clone(), ramp16.clone());
            p.apply(&mut a, w, h, 1.0);
            p.apply(&mut b, w, h, 1.0);
            for (x, y) in a.iter().zip(&b) {
                let back = (*y as f64 / 257.0).round() as i32;
                assert!((back - *x as i32).abs() <= 1, "{id}: {x} vs {y}");
            }
        }
        // Exposure on a 16-bit ramp keeps far more distinct levels.
        let p = prepare("exposure", &given(&[("exposure", "2")])).unwrap();
        let mut fine: Vec<u16> = (0..1024u16).flat_map(|i| [i * 8; 3]).collect();
        p.apply(&mut fine, 1024, 1, 1.0);
        let mut levels: Vec<u16> = fine.iter().step_by(3).copied().collect();
        levels.dedup();
        assert!(levels.len() > 500, "{} levels", levels.len());
    }
}
