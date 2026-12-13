//! The frame (D-58, `docs/briefs/geometry.md`, Phil, 2026-12-04): the
//! turn and the two tilts the crop screen sets. They belong to the crop,
//! not to the step list, so a setlist keeps them in a table of photoRx's
//! own beside glitchRx's `[crop]`:
//!
//! ```toml
//! [frame]
//! angle = 3.5        # degrees, clockwise
//! vertical = -20     # -100 to 100
//! horizontal = 0     # (a zero is left out)
//! ```
//!
//! Where they apply (option A of the brief): on the finished picture,
//! after every step and before the crop cuts it, so the crop screen frames
//! the result as a whole, as photoRx's crop already does (D-56).
//!
//! In memory the frame is two of photoRx's steps (rx-develop's perspective
//! and straighten) at the end of the recipe, so rendering needs nothing
//! new. They are put there when a setlist is read and taken out again when
//! it is written: the file and the page only ever see `[frame]`. An older
//! edit that kept them as steps (before 0.6.0 shipped) is converted on read.
//!
//! glitchRx's core does not know `[frame]`; `edit::steps` takes it out
//! before the core reads the rest, as it takes out photoRx's steps.
//! glitchRx does not read photoRx's setlists (D-65).

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use glitchrx_core::recipe::{Recipe, Step};
use serde::{Deserialize, Serialize};

/// The table's name in a setlist.
pub const TABLE: &str = "frame";
/// The rx-develop tools that carry the frame in memory.
const STRAIGHTEN: &str = "straighten";
const PERSPECTIVE: &str = "perspective";

/// The turn and tilts. Zero is level; a level frame is not written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// Degrees, clockwise, -45 to 45.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub angle: f64,
    /// Tilt up and down, -100 to 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub vertical: f64,
    /// Tilt side to side, -100 to 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub horizontal: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Frame {
    pub fn is_level(&self) -> bool {
        *self == Frame::default()
    }
}

/// Whether a step is one the frame is carried by.
pub fn is_frame(effect: &str) -> bool {
    effect == STRAIGHTEN || effect == PERSPECTIVE
}

/// Take the frame's steps out of a recipe, wherever they are, and return
/// the frame they made. If an older edit has more than one of a kind, the
/// first counts (the crop screen only ever set the first).
pub fn take(recipe: &mut Recipe) -> Frame {
    let mut f = Frame::default();
    let (mut turned, mut tilted) = (false, false);
    let num = |s: &Step, k: &str| {
        s.params
            .get(k)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    for s in recipe.steps.iter().filter(|s| is_frame(&s.effect)) {
        if s.effect == STRAIGHTEN && !turned {
            f.angle = num(s, "angle");
            turned = true;
        } else if s.effect == PERSPECTIVE && !tilted {
            f.vertical = num(s, "vertical");
            f.horizontal = num(s, "horizontal");
            tilted = true;
        }
    }
    recipe.steps.retain(|s| !is_frame(&s.effect));
    f
}

/// Put the frame at the end of a recipe as steps: the tilts first, then
/// the turn, so the horizon is leveled on the corrected picture.
pub fn put(recipe: &mut Recipe, f: &Frame) {
    let step = |effect: &str, params: &[(&str, f64)]| {
        let mut p: BTreeMap<String, String> = params
            .iter()
            .filter(|(_, v)| *v != 0.0)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        p.insert(super::steps::OWNER_KEY.into(), super::steps::OWNER.into());
        Step {
            effect: effect.into(),
            effect_version: super::steps::own_version(effect).unwrap_or(1),
            seed: 0,
            name: None,
            params: p,
            mask: None,
            pull: Vec::new(),
            group: None,
        }
    };
    if f.vertical != 0.0 || f.horizontal != 0.0 {
        recipe.steps.push(step(
            PERSPECTIVE,
            &[("vertical", f.vertical), ("horizontal", f.horizontal)],
        ));
    }
    if f.angle != 0.0 {
        recipe.steps.push(step(STRAIGHTEN, &[("angle", f.angle)]));
    }
}

/// Read a setlist's `[frame]` table.
pub fn from_value(v: toml::Value) -> Result<Frame> {
    v.try_into().context("the frame")
}

/// The `[frame]` table as setlist text, or nothing for a level frame.
pub fn to_text(f: &Frame) -> Result<String> {
    if f.is_level() {
        return Ok(String::new());
    }
    Ok(format!("\n[{TABLE}]\n{}", toml::to_string(f)?))
}

/// The frame's matrix from photo pixels to result pixels for a `w` x `h`
/// photo, as `edit::warp_matrix` works it out from the frame's steps (the
/// tilts, then the turn), but for any values, not only the dials' steps:
/// guided upright searches between them.
pub fn matrix(f: &Frame, w: usize, h: usize) -> Option<rx_develop::geometry::Mat> {
    use rx_develop::geometry::{Warp, invert, mul};
    let tilts = Warp {
        angle: 0.0,
        vertical: f.vertical / 100.0,
        horizontal: f.horizontal / 100.0,
    };
    let turn = Warp {
        angle: f.angle,
        vertical: 0.0,
        horizontal: 0.0,
    };
    invert(&mul(&tilts.sampling(w, h), &turn.sampling(w, h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_is_the_rendered_warps() {
        let f = Frame {
            angle: 2.5,
            vertical: 18.0,
            horizontal: -7.0,
        };
        let mut r = Recipe::default();
        put(&mut r, &f);
        let want = crate::edit::warp_matrix(&r, 1800, 1200).unwrap();
        let got = matrix(&f, 1800, 1200).unwrap();
        for (a, b) in want.iter().flatten().zip(got.iter().flatten()) {
            assert!((a - b).abs() < 1e-9 * a.abs().max(1.0), "{want:?} {got:?}");
        }
    }
    use crate::edit::{dto::RecipeDto, dto_of, setlist_of, steps};

    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    fn dto(json: &str) -> RecipeDto {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_frame_is_saved_as_its_own_table_not_as_steps() {
        let d = dto(r#"{"frame": {"angle": 3.5, "vertical": -20},
            "steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#);
        let text = setlist_of(&d).unwrap();
        assert!(
            text.contains("[frame]\nangle = 3.5\nvertical = -20.0\n"),
            "{text}"
        );
        assert!(
            !text.contains("straighten") && !text.contains("perspective"),
            "{text}"
        );
        // Read back: the same frame, and only the real steps in the list.
        let back = dto_of(&text).unwrap();
        assert_eq!(back.frame, d.frame);
        let ids: Vec<_> = back.steps.iter().map(|s| s.effect.as_str()).collect();
        assert_eq!(ids, ["exposure"]);
    }

    #[test]
    fn the_frame_runs_last_tilts_then_turn() {
        let text = format!(
            "{HEAD}\n[frame]\nangle = 2\nhorizontal = 10\n\
             \n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1\n"
        );
        let r = steps::read(&text).unwrap();
        let ids: Vec<_> = r.steps.iter().map(|s| s.effect.as_str()).collect();
        assert_eq!(ids, ["exposure", "perspective", "straighten"]);
    }

    #[test]
    fn an_older_edit_s_geometry_steps_become_its_frame() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"straighten\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nangle = 3\n\
             \n[[jam]]\neffect = \"perspective\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nvertical = 20\n\
             \n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1\n"
        );
        let d = dto_of(&text).unwrap();
        assert_eq!(
            d.frame,
            Some(Frame {
                angle: 3.0,
                vertical: 20.0,
                horizontal: 0.0
            })
        );
        assert_eq!(d.steps.len(), 1);
        // Saved again, it is written the new way.
        assert!(setlist_of(&d).unwrap().contains("[frame]"));
    }

    #[test]
    fn a_level_frame_writes_nothing_and_an_unknown_setting_is_refused() {
        let d = dto(r#"{"frame": {"angle": 0}, "steps": []}"#);
        assert!(!setlist_of(&d).unwrap().contains("frame"));
        let bad = format!("{HEAD}\n[frame]\nroll = 2\n");
        assert!(steps::read(&bad).is_err());
    }
}
