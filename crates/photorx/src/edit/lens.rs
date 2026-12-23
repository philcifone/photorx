//! The Lens step's "From the camera" (0.13.0,
//! `docs/briefs/export-and-corrections.md`): the correction the camera
//! maker stored in a raw, read once per file and put into each Lens step
//! of an edit as its `profile` setting, so the edit carries the
//! correction it was made with wherever it goes (a saved edit, an export,
//! a project).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use crate::sound::Hold;
use glitchrx_core::Recipe;

/// The Lens step's id, its choice and its profile setting.
const LENS: &str = "lens";
const CAMERA: &str = "camera";
const PROFILE: &str = "profile";

/// Profiles read, by file (path, size, modified time): reading one means
/// reading the whole raw, so once per file is plenty.
type Key = (PathBuf, u64, Option<SystemTime>);
fn cache() -> &'static Mutex<HashMap<Key, Option<String>>> {
    static C: OnceLock<Mutex<HashMap<Key, Option<String>>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// The profile of the raw at `path`, as the step's text; None when it has
/// none or cannot be read.
pub fn profile_of(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.len(), meta.modified().ok());
    if let Some(p) = cache().hold().get(&key) {
        return p.clone();
    }
    let p = std::fs::read(path)
        .ok()
        .and_then(|b| rx_raw::lens_profile(&b))
        .map(|p| p.to_text());
    let mut c = cache().hold();
    // A handful of raws is all an editing session touches.
    if c.len() > 256 {
        c.clear();
    }
    c.insert(key, p.clone());
    p
}

/// Put the photo's profile into every Lens step that uses the camera's
/// correction, and take it out of the rest. `kind` is the photo's file
/// kind: a raw is read; a project keeps the profile saved in it (its
/// original is inside the project, read when the project was made); any
/// other photo has none.
pub fn attach(recipe: &mut Recipe, path: &Path, kind: &str) {
    // A smush's kept steps too: they render when its picture is not held.
    let lens = recipe
        .steps
        .iter()
        .chain(recipe.smush.iter().flat_map(|s| &s.jams))
        .any(|s| s.effect == LENS);
    if !lens {
        return;
    }
    let profile = if crate::media::is_raw(kind) {
        Some(profile_of(path))
    } else if kind == "phrx" {
        None // keep what is there
    } else {
        Some(None)
    };
    let kept = recipe.smush.iter_mut().flat_map(|s| s.jams.iter_mut());
    for s in recipe
        .steps
        .iter_mut()
        .chain(kept)
        .filter(|s| s.effect == LENS)
    {
        let wanted = s.params.get(CAMERA).is_none_or(|c| c != "off");
        match (&profile, wanted) {
            (Some(Some(p)), true) => {
                s.params.insert(PROFILE.into(), p.clone());
            }
            (None, true) => {}
            _ => {
                s.params.remove(PROFILE);
            }
        }
    }
}
