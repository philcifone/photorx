//! Writing an edited photo out (D-53): glitchRx's export, with photoRx's
//! rule that nothing is ever written over.
//!
//! The naming is glitchRx 0.4.2's (`crates/glitchrx-serve/src/api.rs`:
//! `sanitize_name`, `file_name`, `free_name`, and `base_stem` from its
//! docs.rs), with photoRx's `-edit` where glitchRx says `-glitch`. The
//! write is photoRx's own: glitchRx's Replace and Save over write over a
//! file, and photoRx never does (SPEC 2.1), so a taken name only ever
//! offers Keep both. A file is claimed with `create_new`, which the
//! filesystem checks and creates in one step, as the file copy does
//! (export.rs), so two saves at once cannot both take a name.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use serde::Deserialize;

/// What an edit is exported as: glitchRx's picture formats, or a photoRx
/// project (`.phrx`, D-57), which glitchRx's sheet offers as Project.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Tiff,
    Png,
    Jpeg,
    Webp,
    Avif,
    Phrx,
    /// DNG (D-60): a raw as the camera made it, or a finished edit as a
    /// linear DNG (rx-raw's `dng`).
    Dng,
}

/// DNG's media type, as Adobe registered it.
pub const DNG_MIME: &str = "image/x-adobe-dng";

impl Format {
    /// The picture format glitchRx encodes; none for a project or a DNG,
    /// which photoRx writes itself.
    pub fn core(self) -> Option<glitchrx_core::Format> {
        Some(match self {
            Format::Tiff => glitchrx_core::Format::Tiff,
            Format::Png => glitchrx_core::Format::Png,
            Format::Jpeg => glitchrx_core::Format::Jpeg,
            Format::Webp => glitchrx_core::Format::Webp,
            Format::Avif => glitchrx_core::Format::Avif,
            Format::Phrx | Format::Dng => return None,
        })
    }
    pub fn extension(self) -> &'static str {
        match self {
            Format::Phrx => super::phrx::EXTENSION,
            Format::Dng => "dng",
            f => f.core().map_or("", |c| c.extension()),
        }
    }
    /// The format's name, as glitchRx's JSON and the records say it.
    pub fn name(self) -> &'static str {
        match self {
            Format::Phrx => "phrx",
            Format::Dng => "dng",
            f => f.core().map_or("", |c| c.name()),
        }
    }
    pub fn mime(self) -> &'static str {
        match self {
            Format::Phrx => super::phrx::MIMETYPE,
            Format::Dng => DNG_MIME,
            f => f.core().map_or("", |c| c.mime()),
        }
    }
}

/// The suffix an exported edit's name gets: `DSCF0042-edit.tif`.
pub const SUFFIX: &str = "-edit";

/// Keep only the final path component and drop control characters, so a
/// name from the browser can only ever name a file, never a path.
pub fn sanitize_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    last.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

/// A file name typed in the browser, made safe: one path component, no
/// hidden files, with the format's extension (added unless it is there).
pub fn file_name(name: &str, ext: &str) -> Result<String> {
    let clean = sanitize_name(name);
    if clean.is_empty() || clean.starts_with('.') || clean != name.trim() || clean.len() > 200 {
        bail!("a file name, without folders, not starting with a dot");
    }
    // The extension itself, or another spelling of the same format (`.jpeg`).
    let has_ext = Path::new(&clean).extension().is_some_and(|e| {
        let e = e.to_string_lossy();
        e.eq_ignore_ascii_case(ext)
            || glitchrx_core::Format::parse(&e)
                .is_some_and(|f| glitchrx_core::Format::parse(ext) == Some(f))
    });
    Ok(if has_ext {
        clean
    } else {
        format!("{clean}.{ext}")
    })
}

/// A name's stem without an earlier export's `-edit` or `-edit-N`, so an
/// export of an export is not `-edit-edit`.
pub fn base_stem(stem: &str) -> &str {
    let s = match stem.rsplit_once('-') {
        Some((head, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => stem,
    };
    s.strip_suffix(SUFFIX).unwrap_or(stem)
}

/// The name an export of `photo` gets with nothing typed: `NAME-edit.ext`,
/// or for a project the project's own name (as glitchRx names a picture of
/// a project).
pub fn export_name(photo: &str, ext: &str) -> String {
    let path = Path::new(photo);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let project = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(super::phrx::EXTENSION));
    if project {
        return format!("{stem}.{ext}");
    }
    format!("{}{SUFFIX}.{ext}", base_stem(&stem))
}

/// The name a raw left as it is gets as a DNG with nothing typed: the
/// photo's own stem, `NAME.dng` (Phil, 2026-12-04: a conversion, not an
/// edit, so no `-edit`). A project's name is its own either way.
pub fn conversion_name(photo: &str, ext: &str) -> String {
    let stem = Path::new(photo)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{stem}.{ext}")
}

/// Whether an export is a conversion (see [`conversion_name`]): a DNG of
/// a photo nobody has edited.
pub fn is_conversion(format: Format, recipe: &glitchrx_core::Recipe) -> bool {
    format == Format::Dng && super::is_untouched(recipe)
}

/// The setlist saved beside an export: `NAME-edit.setlist.toml`.
pub fn setlist_beside(out: &Path) -> PathBuf {
    out.with_extension("setlist.toml")
}

/// Whether anything is at `p` (a broken link counts).
fn taken(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok()
}

/// What is in the way of saving to `out`: the picture, or with the setlist
/// beside it, the setlist. None when both are free.
pub fn clash(out: &Path, with_setlist: bool) -> Option<PathBuf> {
    let setlist = setlist_beside(out);
    if taken(out) {
        Some(out.to_path_buf())
    } else if with_setlist && taken(&setlist) {
        Some(setlist)
    } else {
        None
    }
}

/// `name` in `dir`, or `stem-2.ext`, `stem-3.ext`, ... if it is taken
/// (photoRx 0.14.0: the second copy is 2, as Export's copies and the
/// desktop app number them; glitchRx's original starts at 1). With
/// a setlist beside it, its `.setlist.toml` must be free too.
pub fn free_name(dir: &Path, name: &str, with_setlist: bool) -> PathBuf {
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    std::iter::once(0)
        .chain(2..)
        .map(|n| {
            let s = if n == 0 {
                stem.to_string()
            } else {
                format!("{stem}-{n}")
            };
            dir.join(format!("{s}.{ext}"))
        })
        .find(|p| !(taken(p) || (with_setlist && taken(&setlist_beside(p)))))
        .expect("an unbounded search finds a free name")
}

/// Write `bytes` to `path` only if nothing is there. `AlreadyExists` when
/// the name was taken; a failed write removes the half-written file, which
/// only we ever had.
pub fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Err(e) = f.write_all(bytes).and_then(|_| f.sync_all()) {
        drop(f);
        let _ = std::fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}

/// A file's size and modified time (nanoseconds), to tell later whether
/// it is still the file photoRx wrote.
pub fn stamp(path: &Path) -> io::Result<(i64, i64)> {
    let m = std::fs::symlink_metadata(path)?;
    let mtime = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0);
    Ok((m.len() as i64, mtime))
}

/// Write `bytes` over the file at `path` (D-54): into a hidden file beside
/// it first, then renamed over it in one step, so the old file is whole
/// until the new one is. The caller has checked that the file is one
/// photoRx wrote and is unchanged since.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    // A dot name with an extension no photo has: never indexed as a photo.
    let part = dir.join(format!(".{name}.{}.photorx-part", std::process::id()));
    let _ = std::fs::remove_file(&part);
    write_new(&part, bytes)?;
    std::fs::rename(&part, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&part);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_of_a_project_takes_its_name() {
        assert_eq!(
            export_name("DSCF0008-edit.phrx", "tif"),
            "DSCF0008-edit.tif"
        );
        assert_eq!(export_name("trip.PHRX", "jpg"), "trip.jpg");
        assert_eq!(export_name("DSCF0008.RAF", "tif"), "DSCF0008-edit.tif");
    }

    #[test]
    fn dng_is_a_format_photorx_writes_itself() {
        let f: Format = serde_json::from_str("\"dng\"").unwrap();
        assert_eq!(f, Format::Dng);
        assert!(f.core().is_none());
        assert_eq!(
            (f.extension(), f.name(), f.mime()),
            ("dng", "dng", DNG_MIME)
        );
        assert_eq!(file_name("trip", f.extension()).unwrap(), "trip.dng");
        assert_eq!(file_name("trip.DNG", f.extension()).unwrap(), "trip.DNG");
    }

    #[test]
    fn a_project_is_a_format_of_its_own() {
        let f: Format = serde_json::from_str("\"phrx\"").unwrap();
        assert_eq!(f, Format::Phrx);
        assert!(f.core().is_none());
        assert_eq!((f.extension(), f.name()), ("phrx", "phrx"));
        assert_eq!(f.mime(), "application/vnd.photorx.project");
        assert_eq!(Format::Jpeg.extension(), "jpg");
    }

    #[test]
    fn names_are_one_plain_component_with_the_extension() {
        assert_eq!(file_name("summer", "tif").unwrap(), "summer.tif");
        assert_eq!(file_name("summer.TIF", "tif").unwrap(), "summer.TIF");
        assert_eq!(file_name("summer.jpeg", "jpg").unwrap(), "summer.jpeg");
        assert!(file_name("../etc/passwd", "tif").is_err());
        assert!(file_name(".hidden", "tif").is_err());
        assert!(file_name("", "tif").is_err());
    }

    #[test]
    fn an_export_of_an_export_is_not_edit_edit() {
        assert_eq!(export_name("DSCF0042.RAF", "tif"), "DSCF0042-edit.tif");
        assert_eq!(conversion_name("DSCF0042.RAF", "dng"), "DSCF0042.dng");
        assert_eq!(export_name("DSCF0042-edit.tif", "jpg"), "DSCF0042-edit.jpg");
        assert_eq!(
            export_name("DSCF0042-edit-3.tif", "png"),
            "DSCF0042-edit.png"
        );
        // A number that is part of the photo's own name stays.
        assert_eq!(export_name("IMG-2024.jpg", "png"), "IMG-2024-edit.png");
    }

    #[test]
    fn nothing_is_written_over() {
        let dir = std::env::temp_dir().join(format!("photorx-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a-edit.tif");
        write_new(&a, b"first").unwrap();
        let e = write_new(&a, b"second").unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&a).unwrap(), b"first");
        assert_eq!(clash(&a, false), Some(a.clone()));
        assert_eq!(
            free_name(&dir, "a-edit.tif", false),
            dir.join("a-edit-2.tif")
        );
        // The setlist beside it must be free too.
        write_new(&dir.join("b-edit.setlist.toml"), b"").unwrap();
        assert_eq!(
            free_name(&dir, "b-edit.tif", true),
            dir.join("b-edit-2.tif")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn replace_swaps_the_whole_file_and_leaves_nothing_beside_it() {
        let dir = std::env::temp_dir().join(format!("photorx-replace-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a-edit.tif");
        write_new(&a, b"first").unwrap();
        let before = stamp(&a).unwrap();
        replace(&a, b"second, longer").unwrap();
        assert_eq!(std::fs::read(&a).unwrap(), b"second, longer");
        assert_ne!(stamp(&a).unwrap(), before);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
