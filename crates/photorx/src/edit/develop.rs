//! A raw's development settings (D-60): white balance, exposure and
//! highlights on the sensor's data, before anything is clipped. The
//! settings themselves are rx-raw's `Develop`; this is where photoRx keeps
//! them.
//!
//! In a setlist they are a table of photoRx's own beside `[crop]` and
//! `[frame]`:
//!
//! ```toml
//! [develop]
//! version = 3
//! exposure = 0.7
//! highlights = -60
//! ```
//!
//! A table of an older developing (version 1, whose Highlights ran the
//! other way) is upgraded as it is read (`Develop::upgraded`), with the
//! same picture. Versions 3 and 4 look different, so an older one stays as it is.
//!
//! **A missing version is version 2** ([`UNRECORDED`]), in a setlist with no
//! table and from a page that sends none: until version 3 a raw as shot
//! wrote no table, so an edit without one was made with the old look and
//! must keep it. A new edit of a raw records its version from the start,
//! even with nothing else set.
//!
//! In memory they ride in the recipe as one step of photoRx's, last, which
//! the step runner skips (a raw's settings shape the picture the steps
//! start from, `api::edit_source`); this keeps every function that passes a
//! recipe around unchanged, as the frame's steps do (`edit::frame`). The
//! table is taken out before glitchRx's reader sees the rest, and written
//! back by `steps::write`. The page and its JSON only see `develop`.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use glitchrx_core::recipe::{Recipe, Step};
pub use rx_raw::Develop;
use rx_raw::Points;

/// The table's name in a setlist, and the step that carries it in memory.
pub const TABLE: &str = "develop";
pub const EFFECT: &str = "develop";

/// The developing of an edit that does not say (see above). Never raise it:
/// every old edit of a raw would change.
pub const UNRECORDED: u32 = 2;

/// A raw as shot, by a version of the developing.
pub fn as_shot(version: u32) -> Develop {
    Develop {
        version,
        ..Develop::DEFAULT
    }
}

/// Whether a step is the one that carries a raw's settings.
pub fn is_develop(effect: &str) -> bool {
    effect == EFFECT
}

/// A raw's settings as their step's settings (text, as every step keeps
/// them), and back.
fn to_params(d: &Develop) -> BTreeMap<String, String> {
    let mut p = BTreeMap::new();
    p.insert(super::steps::OWNER_KEY.into(), super::steps::OWNER.into());
    if let Some(t) = d.temperature {
        p.insert("temperature".into(), t.to_string());
    }
    if let Some(t) = d.tint {
        p.insert("tint".into(), t.to_string());
    }
    if d.exposure != 0.0 {
        p.insert("exposure".into(), d.exposure.to_string());
    }
    if d.highlights != 0.0 {
        p.insert("highlights".into(), d.highlights.to_string());
    }
    if d.shadows != 0.0 {
        p.insert("shadows".into(), d.shadows.to_string());
    }
    if d.whites != 0.0 {
        p.insert("whites".into(), d.whites.to_string());
    }
    if d.blacks != 0.0 {
        p.insert("blacks".into(), d.blacks.to_string());
    }
    if let Some(c) = d.curve.filter(|c| !c.is_identity()) {
        p.insert("curve".into(), c.to_string());
    }
    if d.rebuild_highlights {
        p.insert("rebuild_highlights".into(), "true".into());
    }
    if d.noise != 0.0 {
        p.insert("noise".into(), d.noise.to_string());
    }
    // A 0 too: left out, it is the version's own.
    if let Some(n) = d.color_noise {
        p.insert("color_noise".into(), n.to_string());
    }
    for (k, v) in [
        ("dehaze", d.dehaze),
        ("vibrance", d.vibrance),
        ("saturation", d.saturation),
        ("sharpen", d.sharpen),
    ] {
        if v != 0.0 {
            p.insert(k.into(), v.to_string());
        }
    }
    p
}

fn from_step(s: &Step) -> Result<Develop> {
    let maybe = |k: &str| -> Result<Option<f64>> {
        s.params
            .get(k)
            .map(|v| {
                v.parse::<f64>()
                    .with_context(|| format!("develop: {k} is not a number"))
            })
            .transpose()
    };
    let num = |k: &str| maybe(k).map(|v| v.unwrap_or(0.0));
    let d = Develop {
        version: s.effect_version,
        temperature: maybe("temperature")?,
        tint: maybe("tint")?,
        exposure: num("exposure")?,
        highlights: num("highlights")?,
        shadows: num("shadows")?,
        whites: num("whites")?,
        blacks: num("blacks")?,
        curve: s
            .params
            .get("curve")
            .map(|c| Points::parse(c))
            .transpose()?,
        rebuild_highlights: s
            .params
            .get("rebuild_highlights")
            .map(|v| {
                v.parse::<bool>()
                    .context("develop: rebuild_highlights is true or false")
            })
            .transpose()?
            .unwrap_or(false),
        noise: num("noise")?,
        color_noise: maybe("color_noise")?,
        dehaze: num("dehaze")?,
        vibrance: num("vibrance")?,
        saturation: num("saturation")?,
        sharpen: num("sharpen")?,
    };
    d.check()?;
    Ok(d.upgraded())
}

/// The raw settings a recipe carries, untouched; if none, as shot with the
/// look of an edit that does not say.
pub fn of(recipe: &Recipe) -> Result<Develop> {
    recipe
        .steps
        .iter()
        .find(|s| is_develop(&s.effect))
        .map(from_step)
        .unwrap_or_else(|| Ok(as_shot(UNRECORDED)))
}

/// Take the settings' step out of a recipe.
pub fn take(recipe: &mut Recipe) -> Result<Option<Develop>> {
    let found = recipe
        .steps
        .iter()
        .find(|s| is_develop(&s.effect))
        .map(from_step)
        .transpose()?;
    recipe.steps.retain(|s| !is_develop(&s.effect));
    Ok(found)
}

/// Put the settings at the end of a recipe as their step, replacing any.
pub fn put(recipe: &mut Recipe, d: &Develop) {
    recipe.steps.retain(|s| !is_develop(&s.effect));
    recipe.steps.push(Step {
        effect: EFFECT.into(),
        effect_version: d.version,
        seed: 0,
        name: None,
        params: to_params(d),
        mask: None,
        pull: Vec::new(),
        pieces: Vec::new(),
        order: Vec::new(),
        text: None,
        shape: None,
        group: None,
    });
}

/// Check the settings a step carries.
pub fn check_step(s: &Step) -> Result<()> {
    from_step(s).map(|_| ())
}

/// Read a setlist's `[develop]` table.
pub fn from_value(v: toml::Value) -> Result<Develop> {
    let d: Develop = v.try_into().context("the raw settings ([develop])")?;
    d.check()?;
    Ok(d.upgraded())
}

/// Whether the settings are the raw as shot by the first look (versions 1
/// and 2), which needs no table: a missing one reads as that.
pub fn is_plain(d: &Develop) -> bool {
    d.is_as_shot() && d.version <= UNRECORDED
}

/// The `[develop]` table as setlist text: nothing for a raw as shot by
/// the first look (a missing table reads as exactly that).
pub fn to_text(d: &Develop) -> Result<String> {
    if is_plain(d) {
        return Ok(String::new());
    }
    Ok(format!("\n[{TABLE}]\n{}", toml::to_string(d)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::{dto::RecipeDto, dto_of, setlist_of, steps};

    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    #[test]
    fn raw_settings_are_saved_as_their_own_table_and_read_back() {
        let d: RecipeDto = serde_json::from_str(
            r#"{"develop": {"temperature": 4800, "tint": -3, "exposure": 0.7, "highlights": 60},
                "steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#,
        )
        .unwrap();
        let text = setlist_of(&d).unwrap();
        assert!(
            text.contains(
                "[develop]\nversion = 2\ntemperature = 4800.0\ntint = -3.0\nexposure = 0.7\nhighlights = 60.0\n"
            ),
            "{text}"
        );
        assert!(!text.contains("effect = \"develop\""), "{text}");
        let back = dto_of(&text).unwrap();
        // The page sent no version: read as the one before it was recorded.
        assert_eq!(back.develop.unwrap().version, UNRECORDED);
        assert_eq!(back.develop, d.develop);
        assert_eq!(back.steps.len(), 1);
        // In memory, last, and skipped by the runner.
        let r = steps::read(&text).unwrap();
        assert_eq!(r.steps.last().unwrap().effect, EFFECT);
        assert_eq!(of(&r).unwrap().highlights, 60.0);
        steps::validate(&r).unwrap();
    }

    #[test]
    fn the_raw_curve_is_kept_as_its_text_and_a_diagonal_is_left_out() {
        let d: RecipeDto = serde_json::from_str(
            r#"{"develop": {"curve": "0:0/64:52/192:204/255:255"}, "steps": []}"#,
        )
        .unwrap();
        let text = setlist_of(&d).unwrap();
        assert!(
            text.contains("[develop]\nversion = 2\ncurve = \"0:0/64:52/192:204/255:255\"\n"),
            "{text}"
        );
        let r = steps::read(&text).unwrap();
        assert_eq!(
            of(&r).unwrap().curve.unwrap().to_string(),
            "0:0/64:52/192:204/255:255"
        );
        assert_eq!(dto_of(&text).unwrap().develop, d.develop);
        // A curve that changes nothing: the raw as shot, no table at all.
        let flat: RecipeDto =
            serde_json::from_str(r#"{"develop": {"curve": "0:0/255:255"}, "steps": []}"#).unwrap();
        assert!(!setlist_of(&flat).unwrap().contains("[develop]"));
        // Rebuilt highlights: one line, through the step form too.
        let on: RecipeDto =
            serde_json::from_str(r#"{"develop": {"rebuild_highlights": true}, "steps": []}"#)
                .unwrap();
        let text = setlist_of(&on).unwrap();
        assert!(
            text.contains("[develop]\nversion = 2\nrebuild_highlights = true\n"),
            "{text}"
        );
        assert!(of(&steps::read(&text).unwrap()).unwrap().rebuild_highlights);
        // Noise reduction: two numbers, the same way.
        let nr: RecipeDto =
            serde_json::from_str(r#"{"develop": {"noise": 30, "color_noise": 25}, "steps": []}"#)
                .unwrap();
        let text = setlist_of(&nr).unwrap();
        assert!(
            text.contains("noise = 30.0\ncolor_noise = 25.0\n"),
            "{text}"
        );
        let back = of(&steps::read(&text).unwrap()).unwrap();
        assert_eq!((back.noise, back.color_noise), (30.0, Some(25.0)));
        // One point is no curve: refused as it arrives.
        assert!(
            serde_json::from_str::<RecipeDto>(r#"{"develop": {"curve": "0:0"}, "steps": []}"#)
                .is_err()
        );
    }

    #[test]
    fn dehaze_vibrance_and_saturation_round_trip() {
        let d: RecipeDto = serde_json::from_str(
            r#"{"develop": {"dehaze": 40, "vibrance": 30, "saturation": -10}, "steps": []}"#,
        )
        .unwrap();
        let text = setlist_of(&d).unwrap();
        assert!(
            text.contains("dehaze = 40.0\nvibrance = 30.0\nsaturation = -10.0\n"),
            "{text}"
        );
        let back = of(&steps::read(&text).unwrap()).unwrap();
        assert_eq!(
            (back.dehaze, back.vibrance, back.saturation),
            (40.0, 30.0, -10.0)
        );
        let over: RecipeDto =
            serde_json::from_str(r#"{"develop": {"vibrance": 140}, "steps": []}"#).unwrap();
        assert!(setlist_of(&over).is_err());
    }

    /// What keeps old edits looking as they did: no table is version 2, and
    /// only a new edit says 3, which survives the round trip on its own.
    #[test]
    fn an_edit_that_does_not_say_keeps_the_old_look() {
        let bare = steps::read(HEAD).unwrap();
        assert_eq!(of(&bare).unwrap().version, 2);
        let old = steps::read(&format!("{HEAD}\n[develop]\nversion = 2\nblacks = -10\n")).unwrap();
        assert_eq!(of(&old).unwrap().version, 2);
        assert!(steps::write(&old).contains("[develop]\nversion = 2\nblacks = -10.0\n"));
        let new: RecipeDto =
            serde_json::from_str(r#"{"develop": {"version": 3}, "steps": []}"#).unwrap();
        let text = setlist_of(&new).unwrap();
        assert!(text.contains("[develop]\nversion = 3\n"), "{text}");
        assert_eq!(of(&steps::read(&text).unwrap()).unwrap().version, 3);
        assert_eq!(dto_of(&text).unwrap().develop, new.develop);
    }

    #[test]
    fn version_1_settings_read_as_version_2_with_the_same_picture() {
        // Version 1's Highlights 60 pulled the bright tones down: version
        // 2's -60. Shadows ran the same way in both.
        let old = format!("{HEAD}\n[develop]\nversion = 1\nhighlights = 60\nshadows = 20\n");
        let d = of(&steps::read(&old).unwrap()).unwrap();
        assert_eq!((d.version, d.highlights, d.shadows), (2, -60.0, 20.0));
        // A table without a version is version 1's, too.
        let bare = format!("{HEAD}\n[develop]\nhighlights = 30\n");
        assert_eq!(of(&steps::read(&bare).unwrap()).unwrap().highlights, -30.0);
        // And written back as version 2.
        let back = steps::write(&steps::read(&old).unwrap());
        assert!(
            back.contains("version = 2\nhighlights = -60.0\nshadows = 20.0"),
            "{back}"
        );
        // The page may send version 1's settings it held: upgraded too.
        let page: RecipeDto =
            serde_json::from_str(r#"{"develop": {"version": 1, "highlights": 40}, "steps": []}"#)
                .unwrap();
        assert!(setlist_of(&page).unwrap().contains("highlights = -40.0"));
    }

    #[test]
    fn a_raw_as_shot_writes_nothing_and_bad_settings_are_refused() {
        let d: RecipeDto = serde_json::from_str(r#"{"develop": {}, "steps": []}"#).unwrap();
        assert!(!setlist_of(&d).unwrap().contains("develop"));
        let bad = format!("{HEAD}\n[develop]\nexposure = 9\n");
        assert!(steps::read(&bad).is_err());
        let newer = format!("{HEAD}\n[develop]\nversion = 7\n");
        assert!(steps::read(&newer).is_err());
    }
}
