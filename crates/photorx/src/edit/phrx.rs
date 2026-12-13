//! photoRx projects, `.phrx` (SPEC 15.6, D-45, D-57): an edit that opens
//! again anywhere, as a `.psd` does: the original photo, every step and a
//! preview, in one file.
//!
//! The container is glitchRx's `.glrx` (its SPEC 8.1, `project.rs` in
//! glitchrx-core), entry for entry, told apart by its names, as `.docx`
//! and `.xlsx` share one container:
//!
//! ```text
//! mimetype        first and uncompressed: application/vnd.photorx.project
//! project.toml    the manifest: format = "photorx-project", version, the
//!                 original's entry name and file name, what wrote it
//! setlist.toml    the edit, a setlist (photoRx's steps marked as theirs)
//! original.jpg    the original photo, byte for byte
//!                 (or .png, .tif, or .raf: photoRx carries raw files)
//! preview.jpg     the finished picture, 1024 px on the longer side
//! smushed.png     (0.16.0, version 3) the picture the setlist's smush
//!                 pressed its steps into, as glitchRx 0.10.0 keeps it
//!                 (edit::smush), when the edit is smushed
//! ```
//!
//! Written here rather than with glitchRx's `Project`, whose names and
//! steps are glitchRx's. A `.phrx` opens only in photoRx (D-65).
//!
//! This is the writer. Projects in the library are read by `glrx.rs`,
//! which reads glitchRx's and photoRx's alike. Writing is deterministic
//! (fixed timestamps, a fixed order), as glitchRx's is. Unlike glitchRx,
//! photoRx keeps the original's location (Phil, 2026-12-04: a general
//! photo editor keeps the coordinates the camera wrote; D-60).

use std::io::{Cursor, Write};

use anyhow::{Result, anyhow, bail};
use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// The file extension, without the dot.
pub const EXTENSION: &str = "phrx";
/// The `mimetype` entry's content (the `vnd.` tree, unregistered).
pub const MIMETYPE: &str = "application/vnd.photorx.project";
/// The manifest's `format`.
pub const FORMAT: &str = "photorx-project";
/// The newest format version this build reads. 2 (0.7.0) adds CR2 and DNG
/// originals, 3 (0.16.0) a smushed picture; a project is written at the
/// lowest version that holds it (`version_for`), so one with a JPEG, PNG,
/// TIFF or RAF inside and no smush still opens in 0.6.
pub const VERSION: u32 = 3;

/// The entry holding a smushed picture.
const SMUSHED: &str = "smushed.png";

/// The version a project with this kind of original is written at, with
/// or without a smushed picture.
fn version_for(kind: &str, smushed: bool) -> u32 {
    if smushed {
        3
    } else if matches!(kind, "cr2" | "dng") {
        2
    } else {
        1
    }
}

/// The original entries a project may have, and the photo kinds they hold.
const ORIGINALS: [(&str, &str); 6] = [
    ("original.jpg", "jpeg"),
    ("original.png", "png"),
    ("original.tif", "tiff"),
    ("original.raf", "raf"),
    ("original.cr2", "cr2"),
    ("original.dng", "dng"),
];

/// `project.toml`.
#[derive(Debug, Serialize)]
struct Manifest {
    format: String,
    version: u32,
    /// The entry holding the original (`original.raf`).
    original: String,
    /// The original's own file name.
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    writer: Option<String>,
    /// The entry holding the smushed picture (`smushed.png`), version 3,
    /// named as glitchRx's manifest names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    smushed: Option<String>,
}

/// A project about to be written.
#[derive(Debug, Clone, PartialEq)]
pub struct Phrx {
    /// The edit, as setlist text.
    pub setlist: String,
    /// The original's file name (`DSCF0042.RAF`).
    pub name: String,
    /// The photo kind of the original (`raf`, `jpeg`, `png`, `tiff`).
    pub kind: String,
    /// The original file, byte for byte.
    pub original: Vec<u8>,
    /// The finished picture as a JPEG, if there is one.
    pub preview: Option<Vec<u8>>,
    /// The smushed picture as a PNG (edit::smush), when the edit has one.
    pub smushed: Option<std::sync::Arc<Vec<u8>>>,
}

/// Whether a photo of this kind can go into a project.
pub fn can_hold(kind: &str) -> bool {
    ORIGINALS.iter().any(|(_, k)| *k == kind)
}

impl Phrx {
    /// A new project from the original file's bytes, kept as they are
    /// (location included).
    pub fn new(
        setlist: String,
        name: &str,
        kind: &str,
        original: &[u8],
        preview: Option<Vec<u8>>,
    ) -> Result<Phrx> {
        Ok(Phrx {
            setlist,
            name: name.to_string(),
            kind: kind.to_string(),
            original: if can_hold(kind) {
                original.to_vec()
            } else {
                bail!("a {kind} photo cannot go into a project yet")
            },
            preview,
            smushed: None,
        })
    }

    /// The project with its smushed picture (a PNG), if any.
    pub fn with_smushed(mut self, png: Option<std::sync::Arc<Vec<u8>>>) -> Phrx {
        self.smushed = png;
        self
    }

    /// The `.phrx` file's bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let entry = ORIGINALS
            .iter()
            .find(|(_, k)| *k == self.kind)
            .map(|(e, _)| *e)
            .ok_or_else(|| anyhow!("a {} photo cannot go into a project yet", self.kind))?;
        let manifest = toml::to_string(&Manifest {
            format: FORMAT.into(),
            version: version_for(&self.kind, self.smushed.is_some()),
            original: entry.into(),
            name: self.name.clone(),
            writer: Some(format!("photorx {}", env!("CARGO_PKG_VERSION"))),
            smushed: self.smushed.as_ref().map(|_| SMUSHED.into()),
        })?;
        // A fixed time keeps the bytes the same from one save to the next.
        let base = SimpleFileOptions::default().last_modified_time(DateTime::default());
        let stored = base.compression_method(CompressionMethod::Stored);
        let deflated = base.compression_method(CompressionMethod::Deflated);
        let mut z = ZipWriter::new(Cursor::new(Vec::new()));
        z.start_file("mimetype", stored)?;
        z.write_all(MIMETYPE.as_bytes())?;
        z.start_file("project.toml", deflated)?;
        z.write_all(manifest.as_bytes())?;
        z.start_file("setlist.toml", deflated)?;
        z.write_all(self.setlist.as_bytes())?;
        // Photos are compressed already: stored, they read back faster.
        z.start_file(entry, stored)?;
        z.write_all(&self.original)?;
        if let Some(p) = &self.preview {
            z.start_file("preview.jpg", stored)?;
            z.write_all(p)?;
        }
        // A PNG is compressed already, as the photos are.
        if let Some(png) = &self.smushed {
            z.start_file(SMUSHED, stored)?;
            z.write_all(png)?;
        }
        Ok(z.finish()?.into_inner())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A tiny JPEG with a GPS block in its EXIF (from glitchRx's tests: an
    /// APP1 Exif segment whose IFD0 points to a GPS IFD with a latitude).
    pub fn jpeg_with_gps() -> Vec<u8> {
        let mut img = image::RgbImage::new(4, 4);
        img.pixels_mut().for_each(|p| p.0 = [200, 100, 50]);
        let jpeg = crate::media::encode(&img, None, crate::media::Tier::Preview).unwrap();
        // TIFF, big-endian: IFD0 with one entry, GPSInfo (0x8825) -> IFD at
        // 26, which has GPSLatitudeRef (1) = "N".
        let mut tiff: Vec<u8> = b"MM\0\x2a\0\0\0\x08".to_vec();
        tiff.extend([0, 1, 0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0]);
        tiff.extend([
            0, 1, 0, 1, 0, 2, 0, 0, 0, 2, b'N', 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend(&tiff);
        let len = (app1.len() + 2) as u16;
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
        out.extend(len.to_be_bytes());
        out.extend(&app1);
        out.extend(&jpeg[2..]);
        out
    }

    fn setlist() -> String {
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n\n\
         [[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1.5\n"
            .into()
    }

    /// A RAF as far as photoRx reads one: the magic, the embedded JPEG's
    /// offset and length at 84 and 88, the JPEG, then raw data.
    pub fn raf_around(jpeg: &[u8]) -> Vec<u8> {
        let mut raf = b"FUJIFILMCCD-RAW 0201FF383501".to_vec();
        raf.resize(100, 0);
        raf[84..88].copy_from_slice(&100u32.to_be_bytes());
        raf[88..92].copy_from_slice(&(jpeg.len() as u32).to_be_bytes());
        raf.extend(jpeg);
        raf.extend([7u8; 32]);
        raf
    }

    /// Written to a file and read back the way the library reads it.
    fn through_a_file(p: &Phrx) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.phrx");
        std::fs::write(&path, p.to_bytes().unwrap()).unwrap();
        (dir, path)
    }

    #[test]
    fn a_smushed_edit_carries_its_picture_at_version_3() {
        let png = std::sync::Arc::new(b"\x89PNG fake".to_vec());
        let p = Phrx::new(setlist(), "a.jpg", "jpeg", &jpeg_with_gps(), None)
            .unwrap()
            .with_smushed(Some(png.clone()));
        let (_dir, path) = through_a_file(&p);
        assert_eq!(crate::glrx::smushed(&path).unwrap(), *png);
        let bytes = std::fs::read(&path).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut m = String::new();
        std::io::Read::read_to_string(&mut z.by_name("project.toml").unwrap(), &mut m).unwrap();
        assert!(
            m.contains("version = 3") && m.contains("smushed = \"smushed.png\""),
            "{m}"
        );
        // Without one, still the version before.
        let plain = Phrx::new(setlist(), "a.jpg", "jpeg", &jpeg_with_gps(), None).unwrap();
        let (_dir, path) = through_a_file(&plain);
        assert!(crate::glrx::smushed(&path).is_err());
    }

    #[test]
    fn a_project_reads_back_as_written_and_the_same_bytes_every_time() {
        let original = jpeg_with_gps();
        let p = Phrx::new(
            setlist(),
            "IMG_1.jpg",
            "jpeg",
            &original,
            Some(vec![1, 2, 3]),
        )
        .unwrap();
        let bytes = p.to_bytes().unwrap();
        assert!(crate::glrx::is_project(&bytes));
        assert_eq!(bytes, p.to_bytes().unwrap(), "deterministic");
        let (_dir, path) = through_a_file(&p);
        let back = crate::glrx::original(&path).unwrap();
        assert_eq!(
            (back.name.as_deref(), back.kind),
            (Some("IMG_1.jpg"), "jpeg")
        );
        assert_eq!(crate::glrx::setlist(&path).unwrap(), p.setlist);
        assert_eq!(crate::glrx::preview(&path).unwrap(), [1u8, 2, 3]);
        // The original is kept byte for byte, its location included.
        assert_eq!(back.bytes, original);
    }

    #[test]
    fn a_raw_original_is_kept_byte_for_byte() {
        let raf = raf_around(&jpeg_with_gps());
        let p = Phrx::new(setlist(), "DSCF1.RAF", "raf", &raf, None).unwrap();
        assert_eq!(p.original, raf);
        let (_dir, path) = through_a_file(&p);
        assert_eq!(crate::glrx::original(&path).unwrap().kind, "raf");
    }

    #[test]
    fn other_photos_are_refused() {
        assert!(Phrx::new(setlist(), "a.webp", "webp", b"RIFF", None).is_err());
        assert!(can_hold("cr2") && can_hold("dng") && can_hold("raf"));
    }

    #[test]
    fn only_a_cr2_or_dng_inside_needs_version_2() {
        // A RAF project stays at 1, so photoRx 0.6 still opens it.
        let raf = Phrx::new(
            setlist(),
            "a.RAF",
            "raf",
            &raf_around(&jpeg_with_gps()),
            None,
        )
        .unwrap();
        let (_d, path) = through_a_file(&raf);
        assert!(manifest_text(&path).contains("version = 1\n"));
        let dng = Phrx::new(setlist(), "a.dng", "dng", b"II*\0dng", None).unwrap();
        let (_d, path) = through_a_file(&dng);
        assert!(manifest_text(&path).contains("version = 2\n"));
        assert!(manifest_text(&path).contains("original = \"original.dng\"\n"));
        assert_eq!(crate::glrx::original(&path).unwrap().kind, "dng");
    }

    fn manifest_text(path: &std::path::Path) -> String {
        let mut z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
        std::io::read_to_string(z.by_name("project.toml").unwrap()).unwrap()
    }
}
