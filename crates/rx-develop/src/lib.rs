//! rx-develop: the photo development tools photoRx adds to glitchRx's
//! engine, written to be shared by both apps (photoRx SPEC D-48).
//!
//! Each tool works on an upright 8-bit RGB picture (three bytes a pixel,
//! row after row), which is glitchRx's raster. Inside, a tool works in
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
mod light;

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
}

/// Every tool, in the order the rail lists them.
pub static TOOLS: &[&ToolInfo] = &[
    &light::EXPOSURE,
    &light::WHITE_BALANCE,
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
    /// A lookup table for each of red, green and blue: tools that change
    /// each value on its own, whatever its neighbours (exposure, white
    /// balance).
    Tables(Box<[[u8; 256]; 3]>),
    /// Sharpen and noise: shares of full strength, the radius in the
    /// photo's pixels.
    Detail {
        amount: f64,
        radius: f64,
        noise: f64,
    },
    /// Straighten and perspective: a turn and tilts, which keep the size.
    Warp(geometry::Warp),
}

impl Prepared {
    /// Run the tool on `rgb`, a `width` x `height` picture. `scale` is the
    /// picture's size as a share of the photo's (a preview at a quarter of
    /// the width is 0.25), so tools that reach across pixels (sharpening)
    /// look the same on a preview as on the export.
    pub fn apply(&self, rgb: &mut [u8], width: usize, height: usize, scale: f64) {
        assert_eq!(
            rgb.len(),
            width * height * 3,
            "an RGB picture of {width}x{height}"
        );
        match self {
            Prepared::Tables(t) => {
                for px in rgb.chunks_exact_mut(3) {
                    px[0] = t[0][px[0] as usize];
                    px[1] = t[1][px[1] as usize];
                    px[2] = t[2][px[2] as usize];
                }
            }
            Prepared::Detail {
                amount,
                radius,
                noise,
            } => detail::apply(rgb, width, height, scale, *amount, *radius, *noise),
            Prepared::Warp(w) => w.apply(rgb, width, height),
        }
    }

    /// Whether the tool changes nothing with these settings (all at their
    /// defaults), so an app may skip it.
    pub fn is_identity(&self) -> bool {
        match self {
            Prepared::Tables(t) => t
                .iter()
                .all(|c| c.iter().enumerate().all(|(i, &v)| i == v as usize)),
            Prepared::Detail { amount, noise, .. } => *amount == 0.0 && *noise == 0.0,
            Prepared::Warp(w) => w.is_identity(),
        }
    }
}

/// The settings a tool was given, read and checked against its list:
/// unknown names, text that is not a number, and values out of range are
/// refused, naming the tool. A missing setting takes its default.
pub fn settings(tool: &ToolInfo, given: &BTreeMap<String, String>) -> Result<Vec<f64>, Error> {
    if let Some(k) = given
        .keys()
        .find(|k| !tool.params.iter().any(|p| p.name == k.as_str()))
    {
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

/// Read a tool's settings and make it ready to run.
pub fn prepare(id: &str, given: &BTreeMap<String, String>) -> Result<Prepared, Error> {
    let tool = lookup(id).ok_or_else(|| Error(format!("no tool `{id}`")))?;
    let v = settings(tool, given)?;
    Ok(match id {
        "exposure" => light::exposure(v[0]),
        "whitebalance" => light::white_balance(v[0], v[1]),
        "sharpen" => detail::sharpen(v[0], v[1], v[2]),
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
}
