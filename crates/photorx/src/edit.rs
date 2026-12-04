//! Edit mode's engine (SPEC section 15, D-45, D-47).
//!
//! An edit is a setlist: glitchRx's TOML list of steps, replayed on the
//! original photo every time, so the library's file is never touched.
//! glitchRx's own steps (levels, curves, HSL, color balance, invert) run in
//! `glitchrx-core`, pinned to a released glitchRx tag; photoRx's steps will
//! run in a shared crate of their own (D-48) once they exist.
//!
//! This is the first slice's start: rendering a setlist of glitchRx steps.
//! Reading setlists that also hold photoRx's steps, the `edits` table and
//! the previews come next.

// Not wired into the server yet: the first slice builds it up.
#![allow(dead_code)]

use anyhow::{Context, Result};
use glitchrx_core::raster::Raster;
use glitchrx_core::recipe::Recipe;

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
}
