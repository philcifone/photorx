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

use anyhow::{Context, Result, bail};
use glitchrx_core::raster::Raster;
use glitchrx_core::recipe::Recipe;
use image::RgbImage;

/// The longest setlist accepted: a few hundred steps' worth. Stops a
/// runaway request, not a real edit.
pub const MAX_SETLIST: usize = 256 * 1024;

/// Check that a setlist reads and every step builds, before it is saved.
pub fn check(setlist: &str) -> Result<()> {
    if setlist.len() > MAX_SETLIST {
        bail!("the edit is too long");
    }
    let recipe = Recipe::from_toml(setlist)?;
    recipe.validate()?;
    Ok(())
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

    #[test]
    fn check_refuses_what_would_not_render() {
        assert!(
            check(&format!(
                "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\n"
            ))
            .is_ok()
        );
        assert!(
            check(&format!(
                "{HEAD}\n[[step]]\neffect = \"nonesuch\"\neffect_version = 1\nseed = 1\n"
            ))
            .is_err()
        );
        assert!(check("not a setlist").is_err());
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
