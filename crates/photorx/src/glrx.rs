//! Projects in the library: glitchRx's `.glrx` (D-26), photoRx's own
//! `.phrx` (D-57) and scanRx's `.snrx`, one container told apart by its
//! `mimetype`. Each is culled like any photo, shown by the finished
//! picture it carries; a `.phrx` also opens in edit mode, on the original
//! inside, with its steps, and a `.snrx` on its positive, with none.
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
//!
//! A `.snrx` (scanRx's SPEC 6.1) is one film frame: its manifest names no
//! original, since the frame's `positive.tif` (16-bit sRGB) is always the
//! picture to edit. Beside it are `conversion.toml` (how the negative was
//! made positive, shown read-only in the info panel) and `negative.tif`,
//! which photoRx never reads. Converting again is scanRx's.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use zip::ZipArchive;

/// What the `mimetype` entry says: glitchRx's, before and after its
/// rename, photoRx's and scanRx's.
const MIMETYPES: [&str; 4] = [
    "application/vnd.glitchrx.project",
    "application/vnd.glitcharaxia.project",
    crate::edit::phrx::MIMETYPE,
    SNRX_MIMETYPE,
];

/// scanRx's project (`.snrx`): its `mimetype`, its manifest's `format`,
/// the newest version this build reads, and the entries it is read from.
const SNRX_MIMETYPE: &str = "application/vnd.scanrx.project";
const SNRX_FORMAT: &str = "scanrx-project";
const SNRX_VERSION: u32 = 1;
const SNRX_POSITIVE: &str = "positive.tif";
const SNRX_CONVERSION: &str = "conversion.toml";
/// scanRx's own cap on its TIFFs: a large-format frame at a high dpi is
/// over a gigabyte (zip64 above 4 GB, which scanRx never reaches).
const MAX_SCAN_TIFF: u64 = 4 << 30;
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
    /// A `.snrx` names none: its positive is filled in (`manifest`).
    #[serde(default)]
    original: String,
    /// The original's own file name (photoRx writes it; glitchRx may not).
    /// In a `.snrx`, the frame's name, without an extension.
    #[serde(default)]
    name: Option<String>,
}

impl Manifest {
    fn is_scan(&self) -> bool {
        self.format == SNRX_FORMAT
    }

    /// The largest original read whole: a scan's TIFF by scanRx's cap,
    /// any other by glitchRx's.
    fn original_cap(&self) -> u64 {
        if self.is_scan() {
            MAX_SCAN_TIFF
        } else {
            MAX_ORIGINAL
        }
    }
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
        // A scanRx frame's positive.
        SNRX_POSITIVE => "tiff",
        other => bail!("unexpected original entry {other}"),
    })
}

fn manifest(z: &mut ZipArchive<File>) -> Result<Manifest> {
    let text = entry(z, "project.toml", MAX_TEXT, MAX_TEXT)?;
    let mut m: Manifest = toml::from_str(std::str::from_utf8(&text)?).context("project.toml")?;
    // A photoRx project from a newer photoRx may hold what this one cannot
    // read; say so rather than guess (glitchRx's own projects are left to
    // glitchRx's versioning). A scanRx project likewise.
    use crate::edit::phrx;
    if m.format == phrx::FORMAT && m.version > phrx::VERSION {
        bail!(
            "made by a newer photoRx (project version {}; this one reads up to {})",
            m.version,
            phrx::VERSION
        );
    }
    if m.is_scan() {
        if m.version > SNRX_VERSION {
            bail!(
                "made by a newer scanRx (project version {}; this one reads up to {})",
                m.version,
                SNRX_VERSION
            );
        }
        // The positive is the picture; its name is the frame's, as a TIFF,
        // which is what a project saved from it calls its original.
        m.original = SNRX_POSITIVE.into();
        m.name = m.name.filter(|n| !n.is_empty()).map(|n| format!("{n}.tif"));
    } else if m.original.is_empty() {
        bail!("project.toml names no original");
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
    let cap = m.original_cap();
    let bytes = entry(&mut z, &m.original, cap, cap)?;
    Ok(Original {
        kind,
        name: m.name,
        bytes,
    })
}

/// What kind of photo the original inside is, without reading it.
pub fn original_kind(path: &Path) -> Result<&'static str> {
    let mut z = open(path)?;
    kind_of_entry(&manifest(&mut z)?.original)
}

/// The size of the original inside, from the zip's directory, without
/// reading it.
pub fn original_len(path: &Path) -> Result<u64> {
    let mut z = open(path)?;
    let m = manifest(&mut z)?;
    let f = z
        .by_name(&m.original)
        .with_context(|| format!("{} is missing", m.original))?;
    Ok(f.size())
}

/// The original's width and height from its header, wherever in the
/// entry the header is (a TIFF may keep its directory at the end), read
/// by seeking inside the entry rather than reading it whole. Only for an
/// original stored uncompressed, as a `.snrx`'s TIFFs are.
pub fn original_dimensions(path: &Path) -> Result<(u32, u32)> {
    let mut z = open(path)?;
    let m = manifest(&mut z)?;
    let f = z
        .by_name_seek(&m.original)
        .with_context(|| format!("{} is missing or compressed", m.original))?;
    let reader = image::ImageReader::new(std::io::BufReader::new(f)).with_guessed_format()?;
    Ok(reader.into_dimensions()?)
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
        bail!("not a glitchRx, photoRx or scanRx project");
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
    Ok((kind, entry(&mut z, &m.original, m.original_cap(), limit)?))
}

/// A scanRx frame's facts (`conversion.toml`, scanRx's SPEC 6.1), for the
/// info panel. Only what is shown is read; anything else in the file, or
/// missing from it, is left alone, so a later scanRx's additions do not
/// stop the rest showing.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, serde::Serialize)]
pub struct ScanFacts {
    /// The scanRx that wrote it ("0.1.0").
    #[serde(default)]
    pub scanrx: Option<String>,
    /// For a project of an opened file (not a scan): that file's name.
    #[serde(default)]
    pub made_from: Option<String>,
    /// Quarter turns from the scan to the frame as it stands.
    #[serde(default)]
    pub turns: Option<u32>,
    /// Present only for a scan.
    #[serde(default)]
    pub scan: Option<ScanSettings>,
    #[serde(default)]
    pub conversion: Option<Conversion>,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize, serde::Serialize)]
pub struct ScanSettings {
    #[serde(default)]
    pub dpi: Option<u32>,
    /// The frame on the glass, in mm: left, top, width, height.
    #[serde(default)]
    pub frame_mm: Option<[f64; 4]>,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize, serde::Serialize)]
pub struct Conversion {
    /// "negative" or "positive".
    #[serde(default)]
    pub film: Option<String>,
    /// How the negative was inverted ("density", ...).
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub contrast: Option<f64>,
    #[serde(default)]
    pub density: Option<f64>,
    /// What the color balance was taken from ("frame", "roll", ...).
    #[serde(default)]
    pub balance: Option<String>,
    #[serde(default)]
    pub bw: Option<bool>,
}

/// The facts of the scanRx frame at `path`, from its `conversion.toml`.
/// Refused for any other project, or a `.snrx` that does not read.
pub fn scan_facts(path: &Path) -> Result<ScanFacts> {
    let mut z = open(path)?;
    if !manifest(&mut z)?.is_scan() {
        bail!("not a scanRx project");
    }
    let text = entry(&mut z, SNRX_CONVERSION, MAX_TEXT, MAX_TEXT)?;
    toml::from_str(std::str::from_utf8(&text)?).context("conversion.toml")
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

    /// A small scanRx frame as scanRx 0.1.0 writes one (its SPEC 6.1):
    /// `positive` as positive.tif, `preview` as preview.jpg, and a
    /// negative photoRx must never need. `version` is project.toml's.
    pub fn make_snrx(path: &Path, positive: &[u8], preview: &[u8], version: u32) {
        let mut z = ZipWriter::new(File::create(path).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(SNRX_MIMETYPE.as_bytes()).unwrap();
        z.start_file("project.toml", SimpleFileOptions::default())
            .unwrap();
        write!(
            z,
            "format = \"scanrx-project\"\nversion = {version}\nwriter = \"scanrx 0.1.0\"\nname = \"test-5-4\"\n"
        )
        .unwrap();
        z.start_file("conversion.toml", SimpleFileOptions::default())
            .unwrap();
        z.write_all(
            b"version = 2\nscanrx = \"0.1.0\"\nnegative = \"negative.tif\"\nturns = 1\n\
              flip = false\n\n[scan]\ndpi = 3200\nframe_mm = [38.9, 123.4, 23.8, 35.4]\n\
              raw = \"film unit\"\n\n[conversion]\nfilm = \"negative\"\nmethod = \"density\"\n\
              contrast = 0.6\nbw = false\nbalance = \"frame\"\ndensity = 0.075\n\
              something_new = 1\n\n[conversion.ends]\nclear = [0.4, 0.4, 0.5]\n",
        )
        .unwrap();
        z.start_file("negative.tif", stored).unwrap();
        z.write_all(b"NOT A PICTURE: never read").unwrap();
        z.start_file("positive.tif", stored).unwrap();
        z.write_all(positive).unwrap();
        z.start_file("preview.jpg", stored).unwrap();
        z.write_all(preview).unwrap();
        z.finish().unwrap();
    }

    #[test]
    fn reads_a_scanrx_frame() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("test-5-4.snrx");
        make_snrx(&p, b"II*\0POSITIVE", b"PREVIEW", 1);
        assert_eq!(preview(&p).unwrap(), b"PREVIEW");
        // The positive is the original, named for the frame.
        let o = original(&p).unwrap();
        assert_eq!(o.kind, "tiff");
        assert_eq!(o.name.as_deref(), Some("test-5-4.tif"));
        assert_eq!(o.bytes, b"II*\0POSITIVE");
        assert_eq!(original_len(&p).unwrap(), 12);
        assert_eq!(original_head(&p, 4).unwrap(), ("tiff", b"II*\0".to_vec()));

        // Its facts, an unknown key ignored.
        let f = scan_facts(&p).unwrap();
        assert_eq!(f.scanrx.as_deref(), Some("0.1.0"));
        assert_eq!(f.turns, Some(1));
        assert_eq!(f.made_from, None);
        let scan = f.scan.unwrap();
        assert_eq!(scan.dpi, Some(3200));
        assert_eq!(scan.frame_mm, Some([38.9, 123.4, 23.8, 35.4]));
        let c = f.conversion.unwrap();
        assert_eq!(c.film.as_deref(), Some("negative"));
        assert_eq!(
            (c.contrast, c.density, c.bw),
            (Some(0.6), Some(0.075), Some(false))
        );

        // Other projects have no scan facts.
        let g = tmp.path().join("x.glrx");
        make(&g, b"ORIGINAL", b"PREVIEW");
        assert!(scan_facts(&g).is_err());
    }

    #[test]
    fn refuses_a_frame_from_a_newer_scanrx() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("new.snrx");
        make_snrx(&p, b"POSITIVE", b"PREVIEW", 2);
        let e = original(&p).err().unwrap();
        assert!(format!("{e:#}").contains("newer scanRx"), "{e:#}");
        assert!(scan_facts(&p).is_err());
    }

    #[test]
    fn a_project_naming_no_original_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("x.phrx");
        let mut z = ZipWriter::new(File::create(&p).unwrap());
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(crate::edit::phrx::MIMETYPE.as_bytes()).unwrap();
        z.start_file("project.toml", stored).unwrap();
        z.write_all(b"format = \"photorx-project\"\nversion = 1\n")
            .unwrap();
        z.finish().unwrap();
        assert!(original(&p).is_err());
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
