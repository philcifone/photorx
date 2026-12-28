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
mod finish;
pub mod geometry;
mod graymix;
mod haze;
mod hue;
mod lens;
mod light;
mod local;
mod mixer;
mod print;
mod retouch;
mod sample;
pub mod tone;
mod toning;
pub mod upright;
mod vibrance;
mod zones;

pub use finish::{Grain, Vignette};
pub use haze::{GRID_LONG as HAZE_GRID_LONG, Haze};
pub use hue::{Place, is_gray, lightness, place, spread};
pub use lens::{Lens, LensProfile};
pub use local::{FINEST as DETAIL_FINEST, SPAN_DOUBLINGS as DETAIL_DOUBLINGS};
pub use mixer::Mixer;
pub use print::print_map;
pub use retouch::{
    MAX_POINTS as MAX_STROKE_POINTS, MAX_RADIUS as MAX_SPOT_RADIUS, Retouch, Spot, find_source,
    find_stroke_source, read_spots, write_spots,
};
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
    /// Settings that are one of a few named choices (0.13.0), shown first.
    pub choices: &'static [ChoiceInfo],
    /// Settings kept as text of the tool's own (0.13.0: Retouch's spots),
    /// edited on the photo rather than with a slider.
    pub texts: &'static [TextInfo],
}

/// A setting that is one of a few named choices, written as the name
/// (`camera = "on"`), shown as a segmented control.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChoiceInfo {
    pub name: &'static str,
    /// The names, the first the default.
    pub choices: &'static [&'static str],
    /// One line on what it does, for the GUI's help.
    pub help: &'static str,
}

/// A setting kept as text the tool reads itself (Retouch's spots). Empty
/// is the default, and changes nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextInfo {
    pub name: &'static str,
    /// What the GUI edits it with (`spots`).
    pub kind: &'static str,
    /// The longest text accepted, in bytes.
    pub max: usize,
    /// One line on what it does, for the GUI's help.
    pub help: &'static str,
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
    /// Lightness (Print): Ansel Adams' eleven zones, 0 (black) to X (paper
    /// white), evenly, in tenths of CIE lightness.
    Lightness,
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
    &tone::LIGHTING,
    &light::WHITE_BALANCE,
    &mixer::CHANNEL_MIXER,
    &hue::HUE_EQ,
    &hue::NEUTRALS_EQ,
    &vibrance::VIBRANCE,
    &haze::DEHAZE,
    &local::DETAIL_EQ,
    &zones::ZONE_EQ,
    &graymix::GRAY_MIX,
    &print::PRINT,
    &toning::TONING,
    &detail::SHARPEN,
    &finish::VIGNETTE,
    &finish::GRAIN,
    &lens::LENS,
    &retouch::RETOUCH,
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

/// A rectangle of a picture in whole pixels: left, top, width, height.
pub type Rect = (usize, usize, usize, usize);

/// How far a tool reaches for each pixel it makes (photoRx's zoomed view,
/// 2026-12-05): a part of a picture can be run alone, with the same
/// result there as the whole picture would give, if its input holds this
/// much more around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Each pixel from itself alone (curves, colour).
    Pixel,
    /// From pixels up to this far away, in the picture's pixels.
    Margin(usize),
    /// From the whole picture (a measurement of it, or a map smoothed
    /// across it): only the whole picture will do.
    Whole,
}

/// A tool with its settings read and checked, ready to run.
#[derive(Debug, Clone)]
pub enum Prepared {
    /// A gain on each of red, green and blue in linear light (the light
    /// times `gain[c]`, divided by `divide`): tools that change each value
    /// on its own, whatever its neighbours (exposure, white balance). Run
    /// through a lookup table built for the picture's depth.
    Gains {
        gain: [f64; 3],
        divide: f64,
    },
    /// Sharpen and noise: shares of full strength, the radius in the
    /// photo's pixels.
    Detail {
        amount: f64,
        radius: f64,
        noise: f64,
        color: f64,
    },
    /// Detail EQ (D-67): a gain per level of detail, and Midtones.
    DetailEq(Box<local::DetailEq>),
    /// Vibrance and Saturation (D-67); None changes nothing.
    Vibrance(Option<vibrance::Vibrance>),
    /// Dehaze (D-67): the amount, -100 to 100, measured on each picture.
    Dehaze {
        amount: f64,
    },
    /// Hue EQ and Neutrals EQ (D-67): tables round the hue circle and
    /// along the grays' brightness.
    Hue(Box<hue::HueCurves>),
    /// Zone EQ (D-67): a gain per zone, the map's reach.
    Zones(Box<zones::ZoneEq>),
    /// Gray Mix: a color photo into gray, by its colors.
    GrayMix(Box<graymix::GrayMix>),
    /// Print: the paper's grade, and each zone lighter or darker.
    Print(Box<print::Print>),
    /// Toning: a color for the shadows, one for the highlights, the paper's.
    Toning(toning::Toning),
    /// Straighten and perspective: a turn and tilts, which keep the size.
    Warp(geometry::Warp),
    /// Lighting (D-78): highlights, shadows, white and black point.
    Lighting(tone::Lighting),
    /// Channel mixer: each channel made from a mix of all three.
    Mixer(mixer::Mixer),
    Vignette(finish::Vignette),
    Grain(finish::Grain),
    Lens(Box<lens::Lens>),
    Retouch(retouch::Retouch),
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
                color,
            } => detail::apply(rgb, width, height, scale, *amount, *radius, *noise, *color),
            Prepared::DetailEq(d) => d.apply(rgb, width, height),
            Prepared::Vibrance(v) => {
                if let Some(v) = v {
                    v.apply(rgb)
                }
            }
            Prepared::Dehaze { amount } => haze::apply(rgb, width, height, *amount),
            Prepared::Hue(h) => h.apply(rgb),
            Prepared::Zones(z) => z.apply(rgb, width, height),
            Prepared::Print(p) => p.apply(rgb, width, height),
            Prepared::Toning(t) => t.apply(rgb),
            Prepared::GrayMix(m) => m.apply(rgb),
            Prepared::Warp(w) => w.apply(rgb, width, height),
            Prepared::Vignette(v) => v.apply(rgb, width, height),
            Prepared::Lighting(l) => l.apply(rgb),
            Prepared::Mixer(m) => m.apply(rgb),
            // The photo's long side, from this raster's and its scale.
            Prepared::Lens(l) => l.apply(rgb, width, height),
            Prepared::Retouch(r) => r.apply(rgb, width, height),
            Prepared::Grain(g) => g.apply(
                rgb,
                width,
                scale,
                width.max(height) as f64 / scale.max(1e-6),
            ),
        }
    }

    /// How far the tool reaches (see [`Reach`]) on a picture `full` in
    /// size at `scale` (as `apply`'s). Straighten and perspective move
    /// pixels rather than reach for them: see `geometry::Warp`'s
    /// `source_rect` and `apply_part`; here they count as `Whole`.
    pub fn reach(&self, full: (usize, usize), scale: f64) -> Reach {
        match self {
            Prepared::Gains { .. }
            | Prepared::Vibrance(_)
            | Prepared::Hue(_)
            | Prepared::Mixer(_)
            | Prepared::Toning(_)
            | Prepared::GrayMix(_)
            | Prepared::Lighting(_) => Reach::Pixel,
            // Each pixel from itself and where it sits in the whole
            // picture, which `apply_part` is told (0.14.0, slice 4).
            Prepared::Vignette(_) | Prepared::Grain(_) => Reach::Pixel,
            Prepared::Detail {
                amount,
                radius,
                noise,
                color,
            } => Reach::Margin(detail::reach(scale, *amount, *radius, *noise, *color)),
            Prepared::DetailEq(d) => Reach::Margin(d.reach(full.0.max(full.1))),
            // The grade alone is each pixel's own; the zones need the map.
            Prepared::Print(p) if p.is_pixelwise() => Reach::Pixel,
            // Where a pixel sits changes what they do: the whole picture.
            Prepared::Dehaze { .. }
            | Prepared::Zones(_)
            | Prepared::Print(_)
            | Prepared::Warp(_)
            | Prepared::Lens(_)
            | Prepared::Retouch(_) => Reach::Whole,
        }
    }

    /// Run the tool on a part of a picture (`rgb`, `width` x `height`,
    /// its top-left corner at `at` in the whole) whose whole is `full` in
    /// size; the part's pixels further than the tool's [`Reach`] from its
    /// edges come out exactly as the whole picture's would there. Not for
    /// a tool whose reach is `Whole`: that one runs as if the part were
    /// the whole picture.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_part<S: Sample>(
        &self,
        rgb: &mut [S],
        width: usize,
        height: usize,
        at: (usize, usize),
        full: (usize, usize),
        scale: f64,
    ) {
        match self {
            // Both work from where a pixel sits in the whole picture.
            Prepared::Vignette(v) => v.apply_at(rgb, width, at, full),
            Prepared::Grain(g) => g.apply_at(
                rgb,
                width,
                at,
                scale,
                full.0.max(full.1) as f64 / scale.max(1e-6),
            ),
            // Detail EQ's levels are sized by the whole picture's long side.
            Prepared::DetailEq(d) => d.apply_sized(rgb, width, height, full.0.max(full.1)),
            _ => self.apply(rgb, width, height, scale),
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
            Prepared::Detail {
                amount,
                noise,
                color,
                ..
            } => *amount == 0.0 && *noise == 0.0 && *color == 0.0,
            Prepared::DetailEq(d) => d.is_identity(),
            Prepared::Vibrance(v) => v.is_none(),
            Prepared::Dehaze { amount } => *amount == 0.0,
            Prepared::Hue(h) => h.is_identity(),
            Prepared::Zones(z) => z.is_identity(),
            Prepared::Print(p) => p.is_identity(),
            Prepared::Toning(t) => t.is_identity(),
            // Untouched, it still turns a photo gray.
            Prepared::GrayMix(_) => false,
            Prepared::Warp(w) => w.is_identity(),
            Prepared::Vignette(v) => v.is_identity(),
            Prepared::Lighting(l) => l.is_identity(),
            Prepared::Mixer(m) => m.is_identity(),
            Prepared::Grain(g) => g.is_identity(),
            Prepared::Lens(l) => l.is_identity(),
            Prepared::Retouch(r) => r.is_identity(),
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
            && !tool.choices.iter().any(|c| c.name == k.as_str())
            && !tool.texts.iter().any(|t| t.name == k.as_str())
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
/// A tool's choices, each as the index of the name given (0, the first,
/// when not given).
pub fn choices(tool: &ToolInfo, given: &BTreeMap<String, String>) -> Result<Vec<usize>, Error> {
    tool.choices
        .iter()
        .map(|c| match given.get(c.name) {
            None => Ok(0),
            Some(v) => c
                .choices
                .iter()
                .position(|n| n == &v.trim())
                .ok_or_else(|| {
                    Error(format!(
                        "{}: {} must be one of {}, not `{v}`",
                        tool.name,
                        c.name,
                        c.choices.join(", ")
                    ))
                }),
        })
        .collect()
}

/// A tool's texts, as given (empty when not), checked for length.
pub fn texts<'a>(
    tool: &ToolInfo,
    given: &'a BTreeMap<String, String>,
) -> Result<Vec<&'a str>, Error> {
    tool.texts
        .iter()
        .map(|t| {
            let v = given.get(t.name).map_or("", String::as_str);
            if v.len() > t.max {
                return Err(Error(format!("{}: {} is too long", tool.name, t.name)));
            }
            Ok(v)
        })
        .collect()
}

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
    // Bands of at least 16K pixels: less is not worth a thread.
    let per = (rgb.len() / 3).div_ceil(threads).max(1 << 14) * 3;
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

/// Fill `out`, rows of `width` values, a band of rows per processor at
/// once: `f` gets each row's number and the row. For work where a row does
/// not depend on another's result, so it is the same however it is cut.
pub(crate) fn rows<T: Send>(out: &mut [T], width: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let width = width.max(1);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Bands of at least 32K values: less is not worth a thread.
    let per = (out.len() / width)
        .div_ceil(threads)
        .max((1usize << 15).div_ceil(width));
    let run = |first: usize, band: &mut [T]| {
        for (r, row) in band.chunks_mut(width).enumerate() {
            f(first + r, row);
        }
    };
    if per * width >= out.len() {
        run(0, out);
        return;
    }
    std::thread::scope(|s| {
        for (i, band) in out.chunks_mut(per * width).enumerate() {
            let run = &run;
            s.spawn(move || run(i * per, band));
        }
    });
}

/// Read a tool's settings and make it ready to run.
pub fn prepare(id: &str, given: &BTreeMap<String, String>) -> Result<Prepared, Error> {
    let tool = lookup(id).ok_or_else(|| Error(format!("no tool `{id}`")))?;
    let v = settings(tool, given)?;
    Ok(match id {
        "exposure" => light::exposure(v[0]),
        "lighting" => tone::lighting(v[0], v[1], v[2], v[3]),
        "whitebalance" => light::white_balance(v[0], v[1]),
        "sharpen" => detail::sharpen(v[0], v[1], v[2], v[3]),
        "hueeq" => hue::hue_eq(&curves(tool, given)?),
        "neutralseq" => hue::neutrals_eq(&curves(tool, given)?),
        "detaileq" => local::detail_eq(&curves(tool, given)?[0], v[0]),
        "vibrance" => vibrance::vibrance(v[0], v[1]),
        "channelmixer" => mixer::mixer(&v, choices(tool, given)?[0] == 0),
        "dehaze" => haze::dehaze(v[0]),
        "zoneeq" => zones::zone_eq(&curves(tool, given)?[0], v[0]),
        "graymix" => graymix::gray_mix(&curves(tool, given)?[0]),
        "print" => print::print(&curves(tool, given)?[0], v[0]),
        "toning" => toning::toning(&v, tool.choices[0].choices[choices(tool, given)?[0]]),
        "straighten" => geometry::straighten(v[0]),
        "perspective" => geometry::perspective(v[0], v[1]),
        "vignette" => finish::vignette(v[0], v[1], v[2], v[3]),
        "grain" => finish::grain(v[0], v[1], v[2]),
        "retouch" => retouch::retouch(texts(tool, given)?[0])
            .map_err(|e| Error(format!("{}: {e}", tool.name)))?,
        "lens" => {
            let c = choices(tool, given)?;
            let profile = texts(tool, given)?[0];
            let mut l = lens::lens(c[0] == 0, v[0], v[1], v[2], v[3]);
            if let Prepared::Lens(l) = &mut l
                && !profile.is_empty()
            {
                let p = LensProfile::from_text(profile).ok_or_else(|| {
                    Error(format!(
                        "{}: the profile is not one photoRx wrote",
                        tool.name
                    ))
                })?;
                l.with_profile(Some(p));
            }
            l
        }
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
            // At its defaults, a tool changes nothing; Gray Mix is added to
            // turn a photo gray, and does.
            assert!(
                t.id == "graymix" || prepare(t.id, &BTreeMap::new()).unwrap().is_identity(),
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
            ("sharpen", &[("color_noise", "50")]),
            ("detaileq", &[("detail", "0:128/120:220/255:160")]),
            ("vibrance", &[("vibrance", "70"), ("saturation", "-20")]),
            ("channelmixer", &[("blue_green", "40"), ("red_blue", "-30")]),
            ("dehaze", &[("amount", "60")]),
            (
                "zoneeq",
                &[("zones", "0:128/90:200/255:128"), ("size", "20")],
            ),
            ("neutralseq", &[("temperature", "0:90/255:180")]),
            ("graymix", &[("colors", "19:200/179:40")]),
            (
                "print",
                &[("zones", "0:128/77:200/255:128"), ("grade", "3.5")],
            ),
            (
                "toning",
                &[
                    ("shadow_strength", "50"),
                    ("highlight_strength", "30"),
                    ("paper", "warm"),
                ],
            ),
            (
                "hueeq",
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

    /// A 16-bit picture with texture at every size: two crossed ripples
    /// and a hard-edged block.
    fn textured(w: usize, h: usize) -> Vec<u16> {
        (0..w * h)
            .flat_map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                let block = if (60.0..140.0).contains(&x) && (40.0..110.0).contains(&y) {
                    0.3
                } else {
                    0.0
                };
                let v = |k: f64| {
                    let r = 0.35
                        + 0.15 * (x * 0.37 * k).sin() * (y * 0.23).cos()
                        + 0.1 * ((x + y) * 0.05 * k).sin()
                        + block;
                    (r.clamp(0.0, 1.0) * 65535.0) as u16
                };
                [v(1.0), v(1.3), v(0.7)]
            })
            .collect()
    }

    /// Cut `r` from a `w`-wide picture.
    fn cut(px: &[u16], w: usize, r: Rect) -> Vec<u16> {
        let (x0, y0, rw, rh) = r;
        (y0..y0 + rh)
            .flat_map(|y| px[(y * w + x0) * 3..(y * w + x0 + rw) * 3].to_vec())
            .collect()
    }

    /// Grow `r` by `m` within a `w` x `h` picture.
    fn grow(r: Rect, m: usize, w: usize, h: usize) -> Rect {
        let (x0, y0) = (r.0.saturating_sub(m), r.1.saturating_sub(m));
        let (x1, y1) = ((r.0 + r.2 + m).min(w), (r.1 + r.3 + m).min(h));
        (x0, y0, x1 - x0, y1 - y0)
    }

    #[test]
    fn a_part_run_alone_matches_the_same_part_of_the_whole() {
        let (w, h) = (240, 160);
        let full = textured(w, h);
        let cases: &[(&str, &[(&str, &str)])] = &[
            ("exposure", &[("exposure", "0.6")]),
            ("sharpen", &[("sharpen", "80"), ("noise", "30")]),
            ("sharpen", &[("color_noise", "50")]),
            ("sharpen", &[("sharpen", "150"), ("radius", "2.5")]),
            ("detaileq", &[("detail", "0:128/120:220/255:160")]),
            ("detaileq", &[("detail", "0:128/180:128/255:230")]),
            ("vibrance", &[("vibrance", "70"), ("saturation", "-20")]),
            ("hueeq", &[("saturation", "0:128/60:200/255:128")]),
            ("channelmixer", &[("blue_green", "40"), ("grays", "free")]),
            ("neutralseq", &[("tint", "0:160/255:100")]),
            // The zones need the whole picture; the grade alone does not.
            ("print", &[("grade", "4.5")]),
            ("graymix", &[("colors", "19:200/179:40")]),
            ("toning", &[("shadow_strength", "60"), ("balance", "-30")]),
            // Slice 4: where the pixel sits matters to these two.
            (
                "vignette",
                &[("amount", "-60"), ("midpoint", "30"), ("roundness", "-40")],
            ),
            ("vignette", &[("amount", "45"), ("feather", "80")]),
            (
                "grain",
                &[("amount", "70"), ("size", "60"), ("roughness", "80")],
            ),
            ("lighting", &[("highlights", "-50"), ("blacks", "30")]),
        ];
        // Inside, and touching two edges.
        for part in [(70, 50, 60, 40), (0, 100, 80, 60)] {
            for (id, given) in cases {
                let given = given
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect();
                let tool = prepare(id, &given).unwrap();
                let mut whole = full.clone();
                tool.apply(&mut whole, w, h, 1.0);
                let want = cut(&whole, w, part);
                let Reach::Margin(m) = tool.reach((w, h), 1.0) else {
                    assert_eq!(tool.reach((w, h), 1.0), Reach::Pixel, "{id}");
                    let mut got = cut(&full, w, part);
                    tool.apply_part(&mut got, part.2, part.3, (part.0, part.1), (w, h), 1.0);
                    assert_eq!(got, want, "{id}");
                    continue;
                };
                let g = grow(part, m, w, h);
                let mut buf = cut(&full, w, g);
                tool.apply_part(&mut buf, g.2, g.3, (g.0, g.1), (w, h), 1.0);
                let got = cut(&buf, g.2, (part.0 - g.0, part.1 - g.1, part.2, part.3));
                assert_eq!(got, want, "{id} {given:?} at {part:?}");
            }
        }
    }

    #[test]
    fn a_warped_part_matches_the_same_part_of_the_whole_warp() {
        let (w, h) = (240, 160);
        let full = textured(w, h);
        let warp = geometry::Warp {
            angle: 4.0,
            vertical: 0.3,
            horizontal: -0.2,
        };
        let mut whole = full.clone();
        warp.apply(&mut whole, w, h);
        for out in [(70, 50, 60, 40), (0, 0, 50, 30), (200, 130, 40, 30)] {
            let from = warp.source_rect(out, (w, h));
            let got = warp.apply_part(&cut(&full, w, from), from, out, (w, h));
            assert_eq!(got, cut(&whole, w, out), "{out:?} from {from:?}");
        }
    }
}
