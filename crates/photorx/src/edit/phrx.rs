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
//! original.jpg    the original photo, byte for byte but for its location
//!                 (or .png, .tif, or .raf: photoRx carries raw files)
//! preview.jpg     the finished picture, 1024 px on the longer side
//! ```
//!
//! Written here rather than with glitchRx's `Project` because glitchRx
//! 0.5.0 reads neither photoRx's steps nor raw originals; glitchRx learns
//! `.phrx` in the handoff release (0.8.0).
//!
//! The rules are glitchRx's: reading takes only these entries, by exact
//! name, into memory, each with a size cap checked against what is read;
//! writing is deterministic (fixed timestamps, a fixed order); and the
//! location is removed from the original as it goes in, as a phone does
//! when sharing a photo, without touching the image data.

use std::io::{Cursor, Read, Write};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

/// The file extension, without the dot.
pub const EXTENSION: &str = "phrx";
/// The `mimetype` entry's content (the `vnd.` tree, unregistered).
pub const MIMETYPE: &str = "application/vnd.photorx.project";
/// The manifest's `format`.
const FORMAT: &str = "photorx-project";
/// The format version this build writes, and the newest it reads.
pub const VERSION: u32 = 1;

// Reading is used by the tests until a .phrx can be opened (the next
// slice); the caps and the reader stay with the writer they check.

/// Size caps for reading, as glitchRx's, with room for a raw original.
#[allow(dead_code)]
const MAX_ORIGINAL: u64 = 512 << 20;
#[allow(dead_code)]
const MAX_TEXT: u64 = 1 << 20;
#[allow(dead_code)]
const MAX_PREVIEW: u64 = 8 << 20;
#[allow(dead_code)]
const MAX_ENTRIES: usize = 64;

/// The original entries a project may have, and the photo kinds they hold.
const ORIGINALS: [(&str, &str); 4] = [
    ("original.jpg", "jpeg"),
    ("original.png", "png"),
    ("original.tif", "tiff"),
    ("original.raf", "raf"),
];

/// `project.toml`.
#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    /// The entry holding the original (`original.raf`).
    original: String,
    /// The original's own file name.
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    writer: Option<String>,
}

/// A project, read or about to be written.
#[derive(Debug, Clone, PartialEq)]
pub struct Phrx {
    /// The edit, as setlist text.
    pub setlist: String,
    /// The original's file name (`DSCF0042.RAF`).
    pub name: String,
    /// The photo kind of the original (`raf`, `jpeg`, `png`, `tiff`).
    pub kind: String,
    /// The original file, its location removed.
    pub original: Vec<u8>,
    /// The finished picture as a JPEG, if there is one.
    pub preview: Option<Vec<u8>>,
    /// What wrote it (`photorx 0.6.0`), when read from a file.
    pub writer: Option<String>,
}

/// Whether a photo of this kind can go into a project.
pub fn can_hold(kind: &str) -> bool {
    ORIGINALS.iter().any(|(_, k)| *k == kind)
}

/// A copy of the original without its location (glitchRx's `meta`, which
/// blanks it in place). A raw file's location is in the EXIF of the JPEG
/// it carries, where Fujifilm cameras write it, so that JPEG is cleaned
/// where it lies: in place, its length unchanged, so the raw data is not
/// moved.
fn without_location(original: &[u8], kind: &str) -> Result<Vec<u8>> {
    match kind {
        "jpeg" | "png" | "tiff" => Ok(glitchrx_core::meta::remove_location(original)?),
        "raf" => {
            let at = |i: usize| -> Result<usize> {
                let b = original
                    .get(i..i + 4)
                    .ok_or_else(|| anyhow!("not a RAF file"))?;
                Ok(u32::from_be_bytes(b.try_into().unwrap()) as usize)
            };
            if !original.starts_with(b"FUJIFILMCCD-RAW") {
                bail!("not a RAF file");
            }
            let (off, len) = (at(84)?, at(88)?);
            let jpeg = original
                .get(off..off.saturating_add(len))
                .ok_or_else(|| anyhow!("the RAF's preview lies past its end"))?;
            let clean = glitchrx_core::meta::remove_location(jpeg)?;
            if clean.len() != jpeg.len() {
                bail!("the RAF's preview changed length");
            }
            let mut out = original.to_vec();
            out[off..off + len].copy_from_slice(&clean);
            Ok(out)
        }
        _ => bail!("a {kind} photo cannot go into a project yet"),
    }
}

impl Phrx {
    /// A new project from the original file's bytes; its location is
    /// removed here, so every way of making a project removes it.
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
            original: without_location(original, kind)?,
            preview,
            writer: None,
        })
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
            version: VERSION,
            original: entry.into(),
            name: self.name.clone(),
            writer: Some(format!("photorx {}", env!("CARGO_PKG_VERSION"))),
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
        Ok(z.finish()?.into_inner())
    }

    /// Read a `.phrx` file. The setlist is checked as any edit is.
    #[allow(dead_code)]
    pub fn from_bytes(bytes: &[u8]) -> Result<Phrx> {
        if !is_phrx(bytes) {
            bail!("not a photoRx project");
        }
        let mut z = ZipArchive::new(Cursor::new(bytes)).context("damaged")?;
        if z.len() > MAX_ENTRIES {
            bail!("damaged: too many entries");
        }
        let text = |z: &mut ZipArchive<Cursor<&[u8]>>, name: &str| -> Result<String> {
            String::from_utf8(entry(z, name, MAX_TEXT)?).map_err(|_| anyhow!("{name} is not text"))
        };
        let m: Manifest = toml::from_str(&text(&mut z, "project.toml")?).context("project.toml")?;
        if m.format != FORMAT {
            bail!("not a photoRx project");
        }
        if m.version > VERSION {
            bail!(
                "made by a newer photoRx (project version {}; this one reads up to {VERSION})",
                m.version
            );
        }
        let kind = ORIGINALS
            .iter()
            .find(|(e, _)| *e == m.original)
            .map(|(_, k)| k.to_string())
            .ok_or_else(|| anyhow!("unexpected original entry `{}`", m.original))?;
        let setlist = text(&mut z, "setlist.toml")?;
        super::steps::read(&setlist).context("the project's setlist")?;
        let original = entry(&mut z, &m.original, MAX_ORIGINAL)?;
        let preview = if z.index_for_name("preview.jpg").is_some() {
            Some(entry(&mut z, "preview.jpg", MAX_PREVIEW)?)
        } else {
            None
        };
        Ok(Phrx {
            setlist,
            name: m.name,
            kind,
            original,
            preview,
            writer: m.writer,
        })
    }
}

/// One entry, at most `cap` bytes, however large the zip says it is.
#[allow(dead_code)]
fn entry(z: &mut ZipArchive<Cursor<&[u8]>>, name: &str, cap: u64) -> Result<Vec<u8>> {
    let f = z.by_name(name).map_err(|_| anyhow!("{name} is missing"))?;
    if f.size() > cap {
        bail!("{name} is too large");
    }
    let mut out = Vec::with_capacity(f.size() as usize);
    f.take(cap + 1).read_to_end(&mut out)?;
    if out.len() as u64 > cap {
        bail!("{name} is too large");
    }
    Ok(out)
}

/// Whether `bytes` start like a photoRx project: a zip whose first entry
/// is the uncompressed `mimetype` (glitchRx's `is_project`, with photoRx's
/// type).
#[allow(dead_code)]
pub fn is_phrx(bytes: &[u8]) -> bool {
    let u16_at = |i: usize| {
        bytes
            .get(i..i + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
    };
    let (Some(method), Some(name), Some(extra)) = (u16_at(8), u16_at(26), u16_at(28)) else {
        return false;
    };
    let data = 30 + name + extra;
    bytes.starts_with(b"PK\x03\x04")
        && method == 0
        && bytes.get(30..30 + name) == Some(b"mimetype")
        && bytes.get(data..data + MIMETYPE.len()) == Some(MIMETYPE.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny JPEG with a GPS block in its EXIF (from glitchRx's tests: an
    /// APP1 Exif segment whose IFD0 points to a GPS IFD with a latitude).
    fn jpeg_with_gps() -> Vec<u8> {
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
        assert!(is_phrx(&bytes));
        assert_eq!(bytes, p.to_bytes().unwrap(), "deterministic");
        let back = Phrx::from_bytes(&bytes).unwrap();
        assert_eq!(
            (back.name.as_str(), back.kind.as_str()),
            ("IMG_1.jpg", "jpeg")
        );
        assert_eq!(back.setlist, p.setlist);
        assert_eq!(back.preview.as_deref(), Some(&[1u8, 2, 3][..]));
        assert!(back.writer.unwrap().starts_with("photorx "));
        // The location is gone, and nothing else moved: same length, and
        // the picture decodes the same.
        assert_eq!(back.original.len(), original.len());
        assert_ne!(back.original, original, "the GPS block is blanked");
        let decode = |b: &[u8]| turbojpeg::decompress_image::<image::Rgb<u8>>(b).unwrap();
        let (a, b) = (decode(&original), decode(&back.original));
        assert_eq!(a, b);
    }

    #[test]
    fn a_raw_original_is_cleaned_where_its_jpeg_lies() {
        // A RAF: the magic, the preview's offset and length at 84 and 88,
        // the JPEG, then raw data that must not move.
        let jpeg = jpeg_with_gps();
        let mut raf = b"FUJIFILMCCD-RAW 0201FF383501".to_vec();
        raf.resize(100, 0);
        raf[84..88].copy_from_slice(&100u32.to_be_bytes());
        raf[88..92].copy_from_slice(&(jpeg.len() as u32).to_be_bytes());
        raf.extend(&jpeg);
        raf.extend([7u8; 32]);
        let p = Phrx::new(setlist(), "DSCF1.RAF", "raf", &raf, None).unwrap();
        assert_eq!(p.original.len(), raf.len());
        assert_eq!(p.original[..100], raf[..100]);
        assert_eq!(p.original[raf.len() - 32..], [7u8; 32]);
        let cleaned = &p.original[100..100 + jpeg.len()];
        assert_eq!(
            cleaned,
            glitchrx_core::meta::remove_location(&jpeg).unwrap()
        );
        let back = Phrx::from_bytes(&p.to_bytes().unwrap()).unwrap();
        assert_eq!(back.kind, "raf");
    }

    #[test]
    fn other_projects_and_photos_are_refused() {
        assert!(Phrx::from_bytes(b"PK\x03\x04 not really").is_err());
        assert!(Phrx::new(setlist(), "a.webp", "webp", b"RIFF", None).is_err());
        assert!(!can_hold("cr2") && can_hold("raf"));
    }
}
