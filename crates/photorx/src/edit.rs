//! Edit mode's engine (SPEC section 15, D-45, D-47).
//!
//! An edit is a setlist: glitchRx's TOML list of steps, replayed on the
//! original photo every time, so the library's file is never touched.
//! glitchRx's own steps (levels, curves, HSL, color balance, invert) run in
//! `glitchrx-core`, pinned to a released glitchRx tag; photoRx's steps will
//! run in a shared crate of their own (D-48) once they exist.
//!
//! Slice 1 renders setlists of glitchRx's steps; setlists that also hold
//! photoRx's own steps come with those tools (slice 3).

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use glitchrx_core::params::Kind;
use glitchrx_core::raster::Raster;
use glitchrx_core::recipe::{Recipe, Step};
use image::RgbImage;
use serde::{Deserialize, Serialize};

/// The tools edit mode offers, glitchRx's id and photoRx's name for each
/// (slice 1: glitchRx's Adjust group, D-45). photoRx's own tools join with
/// the shared crate (D-48).
pub const TOOLS: &[(&str, &str)] = &[
    ("levels", "Levels"),
    ("curves", "Curves"),
    ("hsl", "HSL"),
    ("balance", "Color balance"),
    ("invert", "Invert"),
];

/// glitchRx's invert has an eighth mode, `samples`, a glitch (the audio
/// effect): photoRx offers the seven color modes only (D-47).
const GLITCH_INVERT: &str = "samples";

/// How strongly a step's result is blended over what it received, a step
/// setting in glitchRx's format (0 to 1), offered on every step (D-47).
const OPACITY: &str = "opacity";

/// One step as the page sees it: the tool and its settings as text, as
/// they are written in the setlist. Settings left out take the tool's
/// defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepData {
    pub effect: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    /// A step photoRx keeps but does not edit (glitchRx's own, from a
    /// project): shown locked. Never taken from the page.
    #[serde(default, skip_deserializing)]
    pub locked: bool,
}

/// Write the page's steps as a setlist, with glitchRx's own writer, so the
/// file is exactly what glitchRx writes. Settings at their default are left
/// out, as glitchRx does, so a setlist stays short and readable.
pub fn to_setlist(steps: &[StepData]) -> Result<String> {
    let mut recipe = Recipe::default();
    for (i, s) in steps.iter().enumerate() {
        if !TOOLS.iter().any(|(id, _)| *id == s.effect) {
            bail!("`{}` is not one of edit mode's tools", s.effect);
        }
        if s.effect == "invert" && s.params.get("mode").is_none_or(|m| m == GLITCH_INVERT) {
            bail!("invert needs one of its color modes");
        }
        let info = glitchrx_core::effects::lookup(&s.effect)?;
        // A seed is part of every step; the adjust tools draw no random
        // numbers, so it is only a number in order.
        let mut step = Step::new(&s.effect, "", i as u64 + 1)?;
        step.params = s
            .params
            .iter()
            .filter(|(k, v)| {
                let default = if k.as_str() == OPACITY {
                    Some("1")
                } else {
                    info.params
                        .iter()
                        .find(|p| p.name == k.as_str())
                        .map(|p| p.default)
                };
                default != Some(v.as_str())
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        recipe.steps.push(step);
    }
    recipe.validate()?;
    Ok(recipe.to_toml())
}

/// Read a setlist back into steps for the page. Steps from tools photoRx
/// does not offer are kept, marked locked.
pub fn from_setlist(setlist: &str) -> Result<Vec<StepData>> {
    let recipe = Recipe::from_toml(setlist)?;
    Ok(recipe
        .steps
        .into_iter()
        .map(|s| StepData {
            locked: !TOOLS.iter().any(|(id, _)| *id == s.effect)
                || (s.effect == "invert"
                    && s.params.get("mode").is_none_or(|m| m == GLITCH_INVERT)),
            effect: s.effect,
            params: s.params,
        })
        .collect())
}

/// One setting of a tool, for building its controls on the page.
#[derive(Debug, Serialize)]
pub struct ParamInfo {
    pub name: &'static str,
    /// "int", "float", "choice", "set" (several of the choices, joined by
    /// +), or "curve" (IN:OUT pairs joined by /).
    pub kind: &'static str,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub choices: Option<Vec<&'static str>>,
    pub default: &'static str,
    pub help: &'static str,
}

/// A tool, for the page's tool rail and step cards.
#[derive(Debug, Serialize)]
pub struct ToolInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub params: Vec<ParamInfo>,
}

/// The tools and their settings, read from glitchRx's registry so they
/// always match the engine photoRx is built with.
pub fn tools() -> Result<Vec<ToolInfo>> {
    TOOLS
        .iter()
        .map(|&(id, name)| {
            let info = glitchrx_core::effects::lookup(id)?;
            let mut params: Vec<ParamInfo> = info
                .params
                .iter()
                .map(|p| {
                    let (kind, min, max, choices) = match p.kind {
                        Kind::Int { min, max } => ("int", Some(min as f64), Some(max as f64), None),
                        Kind::Float { min, max } => ("float", Some(min), Some(max), None),
                        Kind::Choice(c) => ("choice", None, None, Some(c.to_vec())),
                        Kind::Set(c) => ("set", None, None, Some(c.to_vec())),
                        Kind::Curve => ("curve", None, None, None),
                        _ => ("text", None, None, None),
                    };
                    ParamInfo {
                        name: p.name,
                        kind,
                        min,
                        max,
                        choices,
                        default: p.default,
                        help: p.help,
                    }
                })
                .collect();
            // Invert: the color modes only, a negative first.
            if id == "invert"
                && let Some(mode) = params.iter_mut().find(|p| p.name == "mode")
            {
                if let Some(c) = &mut mode.choices {
                    c.retain(|m| *m != GLITCH_INVERT);
                }
                mode.default = "negative";
                mode.help = "how the colors are inverted";
            }
            params.push(ParamInfo {
                name: OPACITY,
                kind: "float",
                min: Some(0.0),
                max: Some(1.0),
                choices: None,
                default: "1",
                help: "how strongly the step shows over the steps before it",
            });
            Ok(ToolInfo {
                id,
                name,
                summary: info.summary,
                params,
            })
        })
        .collect()
}

/// A short name for a setlist, for cache file names: an edited photo's
/// thumbnails are kept apart from its original ones and from older edits.
pub fn hash(setlist: &str) -> String {
    blake3::hash(setlist.as_bytes()).to_hex()[..12].to_string()
}

/// Render a setlist on a decoded photo (media::decode), for thumbnails,
/// previews and exports.
pub fn render_image(setlist: &str, img: RgbImage) -> Result<RgbImage> {
    let (w, h) = img.dimensions();
    let raster = Raster::new(w as usize, h as usize, img.into_raw());
    let out = render(setlist, &raster)?;
    RgbImage::from_raw(out.width as u32, out.height as u32, out.bytes)
        .context("edited picture size")
}

/// Render a setlist on a photo: crop, then every step in order. The
/// original is left as it is.
pub fn render(setlist: &str, original: &Raster) -> Result<Raster> {
    let recipe = Recipe::from_toml(setlist).context("reading the edit")?;
    recipe.render(original).context("rendering the edit")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A setlist header, as glitchRx 0.4.2 writes it.
    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    fn gray(levels: &[u8]) -> Raster {
        let bytes = levels.iter().flat_map(|&v| [v, v, v]).collect();
        Raster::new(levels.len(), 1, bytes)
    }

    #[test]
    fn a_negative_flips_every_value() {
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n"
        );
        let out = render(&setlist, &gray(&[0, 64, 200, 255])).unwrap();
        assert_eq!(
            out.bytes,
            [255, 255, 255, 191, 191, 191, 55, 55, 55, 0, 0, 0]
        );
    }

    #[test]
    fn levels_stretch_and_steps_run_in_order() {
        // Levels pull 50..200 out to 0..255; the invert after it flips that.
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"levels\"\neffect_version = 2\nseed = 1\nblack = 50\nwhite = 200\n\
             \n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 2\nmode = \"negative\"\n"
        );
        let out = render(&setlist, &gray(&[50, 200])).unwrap();
        assert_eq!(out.bytes, [255, 255, 255, 0, 0, 0]);
    }

    #[test]
    fn the_original_is_not_changed() {
        let photo = gray(&[10, 20]);
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n"
        );
        render(&setlist, &photo).unwrap();
        assert_eq!(photo.bytes, [10, 10, 10, 20, 20, 20]);
    }

    #[test]
    fn a_broken_setlist_is_an_error_not_a_panic() {
        assert!(render("not a setlist", &gray(&[0])).is_err());
    }

    fn step(effect: &str, params: &[(&str, &str)]) -> StepData {
        StepData {
            effect: effect.into(),
            params: params
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            locked: false,
        }
    }

    #[test]
    fn steps_round_trip_through_glitchrx_s_writer() {
        let steps = vec![
            step(
                "levels",
                &[("black", "20"), ("white", "255"), ("opacity", "0.5")],
            ),
            step("invert", &[("mode", "hue")]),
        ];
        let text = to_setlist(&steps).unwrap();
        assert!(text.contains("format = \"glitchrx-setlist\""));
        // Defaults are left out.
        assert!(!text.contains("white"));
        let back = from_setlist(&text).unwrap();
        assert_eq!(
            back[0],
            step("levels", &[("black", "20"), ("opacity", "0.5")])
        );
        assert_eq!(back[1], step("invert", &[("mode", "hue")]));
        // And it renders.
        render(&text, &gray(&[100])).unwrap();
    }

    #[test]
    fn only_edit_mode_s_tools_are_written() {
        assert!(to_setlist(&[step("echo", &[])]).is_err());
        assert!(to_setlist(&[step("invert", &[])]).is_err()); // the glitch mode
        assert!(to_setlist(&[step("levels", &[("black", "999")])]).is_err());
    }

    #[test]
    fn glitch_steps_read_back_locked() {
        let v = glitchrx_core::effects::lookup("echo").unwrap().version;
        let text = format!("{HEAD}\n[[step]]\neffect = \"echo\"\neffect_version = {v}\nseed = 1\n");
        let steps = from_setlist(&text).unwrap();
        assert!(steps[0].locked);
    }

    #[test]
    fn tools_come_from_the_engine() {
        let tools = tools().unwrap();
        assert_eq!(tools.len(), TOOLS.len());
        let invert = tools.iter().find(|t| t.id == "invert").unwrap();
        let mode = invert.params.iter().find(|p| p.name == "mode").unwrap();
        assert_eq!(mode.choices.as_ref().unwrap().len(), 7);
        assert!(invert.params.iter().any(|p| p.name == "opacity"));
    }

    #[test]
    fn an_image_round_trips_through_an_edit() {
        let img = RgbImage::from_raw(2, 1, vec![0, 0, 0, 255, 255, 255]).unwrap();
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n"
        );
        let out = render_image(&setlist, img).unwrap();
        assert_eq!(out.dimensions(), (2, 1));
        assert_eq!(out.into_raw(), [255, 255, 255, 0, 0, 0]);
    }
}
