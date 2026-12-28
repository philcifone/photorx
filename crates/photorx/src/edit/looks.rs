//! The user's own looks: a group of steps saved under a name, to put on
//! other photos (SPEC 15). photoRx's own are the page's (`looks.json`).
//!
//! Each is an ordinary recipe file, `<name>.toml`, in `<data>/looks`, its
//! steps in one group whose opacity is the look's strength. The store is
//! glitchRx's presets (`crates/glitchrx-serve/src/presets.rs`): names become
//! file names, so they are checked rather than cleaned up, and a look is
//! only replaced when asked to.
//!
//! Unlike there, two names that differ only by case are the same look.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{Result as Checked, bail};
use serde::{Deserialize, Serialize};

use super::dto::{RecipeDto, StepDto};

/// Longest name, in characters.
pub const MAX_NAME: usize = 40;

/// Steps made for one photo: spots placed on it, pieces cut from it, its
/// lens. They are left out of a look, and so are masks. The page's
/// `looks.ts` has the same list, to say so before saving.
const ONE_PHOTO: [&str; 5] = ["retouch", "collage", "text", "shape", "lens"];

/// A look as the page has it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Look {
    #[serde(default)]
    pub name: String,
    /// Its strength, 0 to 1.
    #[serde(default = "full")]
    pub opacity: f64,
    #[serde(default)]
    pub steps: Vec<StepDto>,
    /// Why this build cannot use it (a step it does not know, say).
    #[serde(default, skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn full() -> f64 {
    1.0
}

/// What can go wrong, mapped to HTTP statuses by the API.
#[derive(Debug)]
pub enum LookError {
    /// The name or the steps cannot be saved, and why.
    Bad(String),
    NotFound(String),
    Exists(String),
    Io(io::Error),
}

impl std::fmt::Display for LookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LookError::Bad(m) => f.write_str(m),
            LookError::NotFound(n) => write!(f, "no look named {n}"),
            LookError::Exists(n) => write!(f, "you have a look named {n}"),
            LookError::Io(e) => write!(f, "looks: {e}"),
        }
    }
}

impl From<io::Error> for LookError {
    fn from(e: io::Error) -> Self {
        LookError::Io(e)
    }
}

type Result<T> = std::result::Result<T, LookError>;

/// A name, trimmed: letters of any script, digits, spaces and a little
/// punctuation; no leading dot, no slashes.
pub fn check_name(name: &str) -> Result<&str> {
    let n = name.trim();
    let fine = |c: char| c.is_alphanumeric() || " -_.,()'&+!#".contains(c);
    if n.is_empty() {
        return Err(LookError::Bad("a look needs a name".into()));
    }
    if n.chars().count() > MAX_NAME {
        return Err(LookError::Bad(format!(
            "a name is at most {MAX_NAME} characters"
        )));
    }
    if n.starts_with('.') || !n.chars().all(fine) {
        return Err(LookError::Bad(
            "use letters, digits, spaces and - _ . , ( ) ' & + ! # (not a leading dot)".into(),
        ));
    }
    Ok(n)
}

/// The look as a recipe file: its steps in one group, without what belongs
/// to the photo it was made on.
fn to_toml(name: &str, look: &Look) -> Checked<String> {
    let steps: Vec<StepDto> = look
        .steps
        .iter()
        .filter(|s| !ONE_PHOTO.contains(&s.effect.as_str()))
        .map(|s| StepDto {
            mask: None,
            pieces: Vec::new(),
            order: Vec::new(),
            group: Some(1),
            ..s.clone()
        })
        .collect();
    if steps.is_empty() {
        bail!("nothing here can go on another photo");
    }
    let dto: RecipeDto = serde_json::from_value(serde_json::json!({
        "steps": steps,
        "groups": [{ "name": name, "opacity": look.opacity }],
    }))?;
    // Checked as an edit is, each step's settings included.
    super::setlist_of(&dto)
}

fn from_toml(name: &str, text: &str) -> Checked<Look> {
    let dto = super::dto_of(text)?;
    super::recipe_of(&dto)?;
    Ok(Look {
        name: name.to_string(),
        opacity: dto.groups.first().map_or(1.0, |g| g.opacity),
        steps: dto
            .steps
            .into_iter()
            .map(|s| StepDto { group: None, ..s })
            .collect(),
        error: None,
    })
}

/// The looks folder inside a data folder; made on the first save.
pub fn dir(data: &Path) -> PathBuf {
    data.join("looks")
}

/// Every look, by name. A file that cannot be used is listed with the reason,
/// and stays as it is.
pub fn list(dir: &Path) -> Result<Vec<Look>> {
    let mut out: Vec<Look> = names(dir)?
        .into_iter()
        .map(|name| {
            let read = fs::read_to_string(dir.join(format!("{name}.toml")))
                .map_err(anyhow::Error::from)
                .and_then(|t| from_toml(&name, &t));
            read.unwrap_or_else(|e| Look {
                name,
                opacity: 1.0,
                steps: Vec::new(),
                error: Some(format!("{e:#}")),
            })
        })
        .collect();
    out.sort_by_key(|l| l.name.to_lowercase());
    Ok(out)
}

/// The names in the folder. Files not saved from here (temporary ones, a
/// name the page could not have sent) are left alone.
fn names(dir: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    Ok(entries
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().into_string().ok()?;
            let name = file.strip_suffix(".toml")?;
            (check_name(name).ok() == Some(name)).then(|| name.to_string())
        })
        .collect())
}

/// The name a look is saved under now, whatever its case.
fn taken(dir: &Path, name: &str) -> Result<Option<String>> {
    let low = name.to_lowercase();
    Ok(names(dir)?.into_iter().find(|n| n.to_lowercase() == low))
}

/// Save a look, returning it as saved. One of that name is replaced only
/// with `replace`; the new file is written beside it and renamed over it, so
/// a failed save never leaves half a look.
pub fn put(dir: &Path, name: &str, look: &Look, replace: bool) -> Result<Look> {
    let name = check_name(name)?;
    let text = to_toml(name, look).map_err(|e| LookError::Bad(format!("{e:#}")))?;
    let had = taken(dir, name)?;
    if let Some(had) = &had
        && !replace
    {
        return Err(LookError::Exists(had.clone()));
    }
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{name}.toml"));
    if replace {
        let tmp = dir.join(format!(".{name}.toml.tmp"));
        fs::write(&tmp, &text)?;
        fs::rename(&tmp, &path)?;
        // Saved under another case: the old file goes.
        if let Some(had) = had.filter(|h| h != name) {
            // On a disk that ignores case it is the file just written.
            let old = dir.join(format!("{had}.toml"));
            if names(dir)?.iter().any(|n| n == name) && old.exists() {
                fs::remove_file(old)?;
            }
        }
    } else {
        // Fails if the file came to be since it was looked for.
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => f.write_all(text.as_bytes())?,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                return Err(LookError::Exists(name.into()));
            }
            Err(e) => return Err(e.into()),
        }
    }
    from_toml(name, &text).map_err(|e| LookError::Bad(format!("{e:#}")))
}

/// Remove a look. Photos it was put on keep their steps.
pub fn delete(dir: &Path, name: &str) -> Result<()> {
    let name = check_name(name)?;
    match fs::remove_file(dir.join(format!("{name}.toml"))) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(LookError::NotFound(name.into())),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(steps: serde_json::Value) -> Look {
        serde_json::from_value(serde_json::json!({ "opacity": 0.6, "steps": steps })).unwrap()
    }

    fn warm() -> Look {
        look(serde_json::json!([
            { "effect": "curves", "seed": "1", "params": { "points": "0:20/128:134/255:248" } },
            { "effect": "vibrance", "seed": "2", "params": { "vibrance": "20", "owner": "photorx" } },
        ]))
    }

    #[test]
    fn saved_listed_replaced_and_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let d = dir(tmp.path());
        assert!(list(&d).unwrap().is_empty(), "no folder yet");
        let saved = put(&d, " Porch ", &warm(), false).unwrap();
        assert_eq!((saved.name.as_str(), saved.opacity), ("Porch", 0.6));
        let back = list(&d).unwrap();
        assert_eq!(back, [saved]);
        assert_eq!(back[0].steps[0].params["points"], "0:20/128:134/255:248");
        assert!(back[0].steps.iter().all(|s| s.group.is_none()));

        // The same name in another case is the same look: asked first.
        assert!(matches!(
            put(&d, "porch", &warm(), false),
            Err(LookError::Exists(n)) if n == "Porch"
        ));
        put(&d, "porch", &warm(), true).unwrap();
        let names: Vec<_> = list(&d).unwrap().into_iter().map(|l| l.name).collect();
        assert_eq!(names, ["porch"]);

        delete(&d, "porch").unwrap();
        assert!(matches!(delete(&d, "porch"), Err(LookError::NotFound(_))));
        assert!(list(&d).unwrap().is_empty());
    }

    #[test]
    fn what_was_made_for_one_photo_stays_behind() {
        let tmp = tempfile::tempdir().unwrap();
        let mut l = warm();
        l.steps[0].mask = serde_json::from_value(serde_json::json!({
            "op": [{ "shape": "ellipse", "mode": "add", "center": [0.3, 0.3], "size": [0.3, 0.2] }]
        }))
        .ok();
        assert!(l.steps[0].mask.is_some());
        l.steps.push(StepDto {
            effect: "retouch".into(),
            params: Default::default(),
            ..l.steps[1].clone()
        });
        let saved = put(tmp.path(), "Porch", &l, false).unwrap();
        assert_eq!(saved.steps.len(), 2);
        assert!(saved.steps.iter().all(|s| s.mask.is_none()));

        l.steps.drain(..2);
        assert!(matches!(
            put(tmp.path(), "Spots", &l, false),
            Err(LookError::Bad(_))
        ));
    }

    #[test]
    fn names_and_settings_are_checked() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["", "  ", ".hidden", "a/b", "..", "a\\b", &"n".repeat(41)] {
            assert!(
                matches!(put(tmp.path(), name, &warm(), true), Err(LookError::Bad(_))),
                "{name:?}"
            );
        }
        let bad = look(serde_json::json!([{ "effect": "nope", "seed": "1", "params": {} }]));
        assert!(matches!(
            put(tmp.path(), "Bad", &bad, false),
            Err(LookError::Bad(_))
        ));
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_file_it_cannot_read_is_listed_with_the_reason() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("old.toml"), "junk").unwrap();
        fs::write(tmp.path().join(".half.toml.tmp"), "junk").unwrap();
        let l = list(tmp.path()).unwrap();
        assert_eq!(l.len(), 1);
        assert!(l[0].error.is_some() && l[0].steps.is_empty());
    }

    /// photoRx's own looks live in the page; every one must be a recipe this
    /// build runs, and none may hold what belongs to one photo.
    #[test]
    fn photorx_own_looks_are_all_usable() {
        #[derive(Deserialize)]
        struct Own {
            name: String,
            steps: Vec<OwnStep>,
        }
        #[derive(Deserialize)]
        struct OwnStep {
            effect: String,
            params: serde_json::Value,
        }
        let all: Vec<Own> =
            serde_json::from_str(include_str!("../../../../web/src/editor/lib/looks.json"))
                .unwrap();
        assert!(all.len() >= 21);
        for l in all {
            let steps: Vec<_> = l
                .steps
                .iter()
                .map(|s| serde_json::json!({ "effect": s.effect, "seed": "1", "params": s.params }))
                .collect();
            let n = steps.len();
            let text = to_toml(&l.name, &look(steps.into()))
                .unwrap_or_else(|e| panic!("{}: {e:#}", l.name));
            assert_eq!(from_toml(&l.name, &text).unwrap().steps.len(), n);
            for s in &l.steps {
                assert!(
                    !["exposure", "whitebalance", "levels", "dehaze"].contains(&s.effect.as_str()),
                    "{} corrects the photo",
                    l.name
                );
            }
        }
    }
}
