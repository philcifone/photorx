//! Projects in the library: glitchRx's `.glrx` (D-26) and photoRx's own
//! `.phrx` (D-57), one container told apart by its `mimetype`. Each is
//! culled like any photo, shown by the finished picture it carries; a
//! `.phrx` also opens in edit mode, on the original inside, with its steps.
//!
//! A `.glrx` is a zip (glitchRx's SPEC 8.1):
//!
//! ```text
//! mimetype        first and uncompressed: application/vnd.glitchrx.project
//! project.toml    the manifest: format, version, the original's entry name
//! setlist.toml    the recipe
//! original.jpg    the original photo (or .png, .tif), its location removed
//! preview.jpg     the finished picture, 1024 px on the longer side
//! ```
//!
//! photoRx reads it as glitchRx does (its `project.rs`): only the entries it
//! needs, by exact name, into memory, each with a size cap checked against
//! what is actually read; nothing is ever unpacked onto a disk. The zip is
//! read from the open file, so a 100 MB project costs only its directory
//! and the entry wanted. And, as for every library file, only ever read.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use zip::ZipArchive;

/// What the `mimetype` entry says: glitchRx's, before and after its
/// rename, and photoRx's.
const MIMETYPES: [&str; 3] = [
    "application/vnd.glitchrx.project",
    "application/vnd.glitcharaxia.project",
    crate::edit::phrx::MIMETYPE,
];
const MAX_ENTRIES: usize = 64;
const MAX_TEXT: u64 = 1 << 20;
const MAX_PREVIEW: u64 = 8 << 20;
/// The largest original read whole (for editing): glitchRx's own cap, so
/// any project glitchRx saves opens here (1 GB since glitchRx 0.10.0).
const MAX_ORIGINAL: u64 = glitchrx_core::project::MAX_ORIGINAL;
/// The smushed picture's entry, and its cap: a PNG of the whole canvas,
/// 16 bits at most (glitchRx's own).
const SMUSHED: &str = "smushed.png";
const MAX_SMUSHED: u64 = 1 << 30;

#[derive(Deserialize)]
struct Manifest {
    /// `glitchrx-project` or `photorx-project`.
    #[serde(default)]
    format: String,
    #[serde(default)]
    version: u32,
    /// The original's entry: original.jpg, .png or .tif (or .raf, photoRx).
    original: String,
    /// The original's own file name (photoRx writes it; glitchRx may not).
    #[serde(default)]
    name: Option<String>,
}

/// The photo kind an original entry holds.
fn kind_of_entry(entry: &str) -> Result<&'static str> {
    Ok(match entry {
        "original.jpg" => "jpeg",
        "original.png" => "png",
        "original.tif" => "tiff",
        "original.raf" => "raf",
        // photoRx projects from 0.7.0 (version 2).
        "original.cr2" => "cr2",
        "original.dng" => "dng",
        other => bail!("unexpected original entry {other}"),
    })
}

fn manifest(z: &mut ZipArchive<File>) -> Result<Manifest> {
    let text = entry(z, "project.toml", MAX_TEXT, MAX_TEXT)?;
    let m: Manifest = toml::from_str(std::str::from_utf8(&text)?).context("project.toml")?;
    // A photoRx project from a newer photoRx may hold what this one cannot
    // read; say so rather than guess (glitchRx's own projects are left to
    // glitchRx's versioning).
    use crate::edit::phrx;
    if m.format == phrx::FORMAT && m.version > phrx::VERSION {
        bail!(
            "made by a newer photoRx (project version {}; this one reads up to {})",
            m.version,
            phrx::VERSION
        );
    }
    Ok(m)
}

/// The original photo inside, whole: its kind, its file name if the
/// project records one, and its bytes. In memory only, never on a disk.
pub struct Original {
    pub kind: &'static str,
    pub name: Option<String>,
    pub bytes: Vec<u8>,
}

pub fn original(path: &Path) -> Result<Original> {
    let mut z = open(path)?;
    let m = manifest(&mut z)?;
    let kind = kind_of_entry(&m.original)?;
    let bytes = entry(&mut z, &m.original, MAX_ORIGINAL, MAX_ORIGINAL)?;
    Ok(Original {
        kind,
        name: m.name,
        bytes,
    })
}

/// The project's steps, as setlist text.
pub fn setlist(path: &Path) -> Result<String> {
    let mut z = open(path)?;
    let text = entry(&mut z, "setlist.toml", MAX_TEXT, MAX_TEXT)?;
    String::from_utf8(text).context("setlist.toml is not text")
}

/// Open a project, after checking that it starts like one.
fn open(path: &Path) -> Result<ZipArchive<File>> {
    let mut f = File::open(path)?;
    let mut start = Vec::with_capacity(128);
    (&mut f).take(128).read_to_end(&mut start)?;
    if !is_project(&start) {
        bail!("not a glitchRx or photoRx project");
    }
    let z = ZipArchive::new(f).context("damaged project")?;
    if z.len() > MAX_ENTRIES {
        bail!("damaged project: too many entries");
    }
    Ok(z)
}

/// Up to `limit` bytes of one entry; an entry larger than `cap` is refused.
fn entry(z: &mut ZipArchive<File>, name: &str, cap: u64, limit: u64) -> Result<Vec<u8>> {
    let f = z
        .by_name(name)
        .with_context(|| format!("{name} is missing"))?;
    if f.size() > cap {
        bail!("{name} is too large");
    }
    let mut out = Vec::new();
    f.take(limit.min(cap + 1)).read_to_end(&mut out)?;
    if out.len() as u64 > cap {
        bail!("{name} is too large");
    }
    Ok(out)
}

/// The picture a project's smush pressed its steps into (`smushed.png`,
/// glitchRx 0.10.0 and photoRx 0.16.0; see `edit::smush`), as its PNG.
pub fn smushed(path: &Path) -> Result<Vec<u8>> {
    let mut z = open(path)?;
    entry(&mut z, SMUSHED, MAX_SMUSHED, MAX_SMUSHED)
}

/// The finished picture a project carries (a JPEG), for thumbnails and the
/// loupe.
pub fn preview(path: &Path) -> Result<Vec<u8>> {
    let mut z = open(path)?;
    entry(&mut z, "preview.jpg", MAX_PREVIEW, MAX_PREVIEW)
}

/// The start of the original photo inside (up to `limit` bytes), and its
/// kind ("jpeg", "png", "tiff", "raf"): where the capture date is.
pub fn original_head(path: &Path, limit: u64) -> Result<(&'static str, Vec<u8>)> {
    let mut z = open(path)?;
    let m = manifest(&mut z)?;
    let kind = kind_of_entry(&m.original)?;
    // The original may be large; only its start is read.
    Ok((kind, entry(&mut z, &m.original, MAX_ORIGINAL, limit)?))
}

/// Whether `bytes` start like a project: a zip whose first entry is the
/// uncompressed `mimetype` naming glitchRx or photoRx (the OpenDocument
/// trick).
pub fn is_project(bytes: &[u8]) -> bool {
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
        && MIMETYPES
            .iter()
            .any(|m| bytes.get(data..data + m.len()) == Some(m.as_bytes()))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    /// A small project as glitchRx writes one: `original` as original.jpg,
    /// `preview` as preview.jpg.
    pub fn make(path: &Path, original: &[u8], preview: &[u8]) {
        let mut z = ZipWriter::new(File::create(path).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(MIMETYPES[0].as_bytes()).unwrap();
        z.start_file("project.toml", SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"format = \"glitchrx-project\"\nversion = 1\noriginal = \"original.jpg\"\n")
            .unwrap();
        z.start_file("setlist.toml", SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"").unwrap();
        z.start_file("original.jpg", stored).unwrap();
        z.write_all(original).unwrap();
        z.start_file("preview.jpg", stored).unwrap();
        z.write_all(preview).unwrap();
        z.finish().unwrap();
    }

    /// glitchRx 0.7.0 keeps a raw original in its projects (project
    /// version 2, `original.raf`); photoRx opens them as its own.
    #[test]
    fn reads_a_glitchrx_0_7_project_holding_a_raw() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("x.glrx");
        let mut z = ZipWriter::new(File::create(&p).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(MIMETYPES[0].as_bytes()).unwrap();
        z.start_file("project.toml", SimpleFileOptions::default())
            .unwrap();
        z.write_all(
            b"format = \"glitchrx-project\"\nversion = 2\noriginal = \"original.raf\"\n\
              name = \"DSCF0734.RAF\"\nwriter = \"glitchrx 0.7.0\"\n",
        )
        .unwrap();
        z.start_file("setlist.toml", SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"").unwrap();
        z.start_file("original.raf", stored).unwrap();
        z.write_all(b"FUJIFILMCCD-RAW").unwrap();
        z.start_file("preview.jpg", stored).unwrap();
        z.write_all(b"PREVIEW").unwrap();
        z.finish().unwrap();
        let o = original(&p).unwrap();
        assert_eq!(o.kind, "raf");
        assert_eq!(o.name.as_deref(), Some("DSCF0734.RAF"));
        assert_eq!(o.bytes, b"FUJIFILMCCD-RAW");
    }

    #[test]
    fn reads_the_preview_and_the_original_start() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("x.glrx");
        make(&p, b"ORIGINAL-BYTES", b"PREVIEW");
        assert_eq!(preview(&p).unwrap(), b"PREVIEW");
        let (kind, head) = original_head(&p, 8).unwrap();
        assert_eq!((kind, head.as_slice()), ("jpeg", b"ORIGINAL".as_slice()));

        // Any other zip is refused, as is anything else.
        let other = tmp.path().join("y.glrx");
        let mut z = ZipWriter::new(File::create(&other).unwrap());
        z.start_file("readme.txt", SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"hi").unwrap();
        z.finish().unwrap();
        assert!(preview(&other).is_err());
        std::fs::write(&other, b"not a zip at all").unwrap();
        assert!(preview(&other).is_err());
    }
}
