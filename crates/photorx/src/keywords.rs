//! Keywords (SPEC 8, D-66): what a keyword may be, and reading the ones
//! other programs already wrote into a photo.
//!
//! A keyword is a path of levels joined by `/`: `travel/baltimore`. It keeps
//! the case it was first written in and matches without it (the database
//! compares with `COLLATE NOCASE`, which folds ASCII letters only; so does
//! this module).
//!
//! Keywords already in a file are read in once, during the header pass
//! (D-66), from:
//! - XMP, the packet inside the file: `dc:subject` (flat) and
//!   `lr:hierarchicalSubject` (levels joined by `|`, Lightroom's and
//!   darktable's form);
//! - IPTC, the older block (JPEG's APP13 segment, or a TIFF's tag 33723):
//!   its Keywords dataset (2:25);
//! - a sidecar beside the photo: darktable's `NAME.EXT.xmp` or Lightroom's
//!   `NAME.xmp`.
//!
//! Only the start of the file is read, as for EXIF (`meta.rs`), and the
//! library is only ever read. Everything is best effort: what cannot be
//! read gives no keywords, never an error.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// The most levels a keyword may have.
const MAX_LEVELS: usize = 10;
/// The longest a level may be, in characters.
const MAX_LEVEL: usize = 100;
/// How much of a file is searched for XMP and IPTC (as `meta::HEAD`).
const HEAD: u64 = 256 * 1024;
/// The largest sidecar read.
const MAX_SIDECAR: u64 = 1024 * 1024;

/// A keyword as typed, cleaned: levels split on `/`, each trimmed with
/// runs of spaces made one, empty levels dropped. None if nothing is left,
/// or if it is too long or holds control characters.
pub fn clean(raw: &str) -> Option<String> {
    let mut levels = Vec::new();
    for level in raw.split('/') {
        let level = level.split_whitespace().collect::<Vec<_>>().join(" ");
        if level.is_empty() {
            continue;
        }
        if level.chars().any(char::is_control) || level.chars().count() > MAX_LEVEL {
            return None;
        }
        levels.push(level);
    }
    if levels.is_empty() || levels.len() > MAX_LEVELS {
        return None;
    }
    Some(levels.join("/"))
}

/// A keyword read from a file as one flat word: its own `/` is not a level
/// break (`10/2017`, `f/3.5`), so it becomes `-`.
fn flat(word: &str) -> Option<String> {
    clean(&word.replace('/', "-"))
}

/// A Lightroom or darktable hierarchical keyword, levels joined by `|`.
fn hierarchical(path: &str) -> Option<String> {
    let levels: Vec<String> = path.split('|').filter_map(flat).collect();
    clean(&levels.join("/"))
}

/// The keywords a photo's file (and its sidecar) already carry, cleaned,
/// in the order found, without repeats (case aside).
pub fn from_file(path: &Path, kind: &str) -> Vec<String> {
    let mut found = Found::default();
    let head = match kind {
        "jpeg" | "png" | "webp" | "tiff" | "cr2" | "dng" | "avif" => head(path).ok(),
        // A RAF's metadata lives in the JPEG preview it carries.
        "raf" => crate::media::raf_preview_prefix(path, HEAD).ok(),
        // Projects carry their own app's keywords, not the library's.
        _ => None,
    };
    if let Some(b) = &head {
        if let Some(x) = xmp_packet(b) {
            found.xmp(&String::from_utf8_lossy(x));
        } else if matches!(kind, "tiff" | "dng")
            && let Some(x) = tiff_xmp(path)
        {
            // A TIFF or DNG may keep its packet past the head: photoRx's
            // own exports put it at the end (`xmp.rs`).
            found.xmp(&String::from_utf8_lossy(&x));
        }
        match kind {
            "tiff" | "cr2" | "dng" => {
                if let Some(iptc) = tiff_iptc(b) {
                    found.iptc(&iptc);
                }
            }
            _ => {
                if let Some(iptc) = jpeg_iptc(b) {
                    found.iptc(&iptc);
                }
            }
        }
    }
    for sidecar in sidecars(path) {
        if let Ok(f) = File::open(&sidecar) {
            let mut text = String::new();
            if f.take(MAX_SIDECAR).read_to_string(&mut text).is_ok() {
                found.xmp(&text);
            }
        }
    }
    found.finish()
}

fn head(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    File::open(path)?.take(HEAD).read_to_end(&mut buf)?;
    Ok(buf)
}

/// darktable's sidecar (`DSCF0042.RAF.xmp`) and Lightroom's
/// (`DSCF0042.xmp`), whichever exist.
fn sidecars(path: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut whole = path.as_os_str().to_owned();
    whole.push(".xmp");
    out.push(std::path::PathBuf::from(whole));
    out.push(path.with_extension("xmp"));
    out.retain(|p| p.is_file());
    out
}

/// Keywords as they are found, sorted out at the end: hierarchical ones
/// win over the flat words they were spelled out into.
#[derive(Default)]
struct Found {
    /// From `lr:hierarchicalSubject`, as written (with `|`).
    paths: Vec<String>,
    /// From `dc:subject` and IPTC.
    words: Vec<String>,
}

impl Found {
    fn xmp(&mut self, text: &str) {
        self.paths.extend(rdf_list(text, "lr:hierarchicalSubject"));
        self.words.extend(rdf_list(text, "dc:subject"));
    }

    fn iptc(&mut self, words: &[String]) {
        self.words.extend(words.iter().cloned());
    }

    fn finish(self) -> Vec<String> {
        // Lightroom and darktable also write every level of a
        // hierarchical keyword as a flat word (`darktable`, `format`,
        // `tif`): those are the hierarchy's, not keywords of their own.
        let levels: Vec<String> = self
            .paths
            .iter()
            .flat_map(|p| p.split('|'))
            .map(|l| l.trim().to_ascii_lowercase())
            .collect();
        let kept = self
            .paths
            .iter()
            // darktable's own bookkeeping tags.
            .filter(|p| {
                let p = p.to_ascii_lowercase();
                p != "darktable" && !p.starts_with("darktable|")
            })
            .filter_map(|p| hierarchical(p));
        let words = self
            .words
            .iter()
            .filter(|w| !levels.contains(&w.trim().to_ascii_lowercase()))
            .filter_map(|w| flat(w));
        let mut out: Vec<String> = Vec::new();
        for k in kept.chain(words) {
            // Case as SQLite's NOCASE compares: ASCII letters only.
            if !out.iter().any(|o| o.eq_ignore_ascii_case(&k)) {
                out.push(k);
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// XMP

/// The XMP packet in a file's bytes, if any: from `<x:xmpmeta` to its
/// end, or a bare `<rdf:RDF>`. XMP is plain XML stored as is (JPEG's APP1,
/// PNG's iTXt, TIFF's tag 700, WebP's XMP chunk), so a search finds it in
/// any of them.
fn xmp_packet(b: &[u8]) -> Option<&[u8]> {
    for (open, close) in [
        (&b"<x:xmpmeta"[..], &b"</x:xmpmeta>"[..]),
        (b"<rdf:RDF", b"</rdf:RDF>"),
    ] {
        if let Some(s) = find(b, open, 0)
            && let Some(e) = find(b, close, s)
        {
            return Some(&b[s..e + close.len()]);
        }
    }
    None
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}

/// The `rdf:li` items of an XMP property holding a list (`<dc:subject>
/// <rdf:Bag><rdf:li>travel</rdf:li>...`). A small reader of its own
/// rather than an XML library: XMP writers all use these prefixes, and
/// only these two properties are read.
fn rdf_list(text: &str, property: &str) -> Vec<String> {
    let open = format!("<{property}>");
    let close = format!("</{property}>");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(s) = rest.find(&open) {
        let body = &rest[s + open.len()..];
        let Some(e) = body.find(&close) else { break };
        let mut items = &body[..e];
        while let Some(i) = items.find("<rdf:li") {
            let after = &items[i..];
            let Some(gt) = after.find('>') else { break };
            let value = &after[gt + 1..];
            let Some(end) = value.find("</rdf:li>") else {
                break;
            };
            out.push(unescape(&value[..end]));
            items = &value[end..];
        }
        rest = &body[e..];
    }
    out
}

/// XML's five named entities and numeric ones.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(semi) = tail.find(';') else {
            out.push_str(tail);
            return out;
        };
        let name = &tail[1..semi];
        let ch = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match ch {
            Some(c) => out.push(c),
            None => out.push_str(&tail[..=semi]),
        }
        rest = &tail[semi + 1..];
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// IPTC

/// The IPTC keywords in a JPEG's APP13 segment ("Photoshop 3.0", resource
/// 0x0404), walking the markers from the start of the file.
fn jpeg_iptc(b: &[u8]) -> Option<Vec<String>> {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 4 <= b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marker = b[i + 1];
        // Start of scan or end of image: the metadata is all before.
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        let seg = b.get(i + 4..i + 2 + len)?;
        if marker == 0xED
            && let Some(irb) = seg.strip_prefix(b"Photoshop 3.0\0")
            && let Some(iptc) = photoshop_iptc(irb)
        {
            return Some(iptc_keywords(iptc));
        }
        i += 2 + len;
    }
    None
}

/// The IPTC block among Photoshop's image resources (`8BIM`, id, a padded
/// Pascal name, a size, the data padded to even).
fn photoshop_iptc(mut b: &[u8]) -> Option<&[u8]> {
    while b.len() >= 12 && b.starts_with(b"8BIM") {
        let id = u16::from_be_bytes([b[4], b[5]]);
        let name = 1 + b[6] as usize;
        let at = 6 + name + name % 2;
        let size = u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize;
        let data = b.get(at + 4..at + 4 + size)?;
        if id == 0x0404 {
            return Some(data);
        }
        b = b.get(at + 4 + size + size % 2..)?;
    }
    None
}

/// A TIFF's IPTC (tag 33723, IPTC-NAA), through the EXIF reader.
/// The XMP packet a TIFF's first IFD points to (tag 700), wherever in the
/// file it is: the header, the IFD and the packet are read with seeks,
/// the packet capped as a sidecar is.
fn tiff_xmp(path: &Path) -> Option<Vec<u8>> {
    use std::io::{Seek, SeekFrom};
    let mut f = File::open(path).ok()?;
    let mut read = |at: u64, len: usize| -> Option<Vec<u8>> {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut b = vec![0; len];
        f.read_exact(&mut b).ok()?;
        Some(b)
    };
    let head = read(0, 8)?;
    let le = match &head[..4] {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let u16_at = |b: &[u8], i: usize| {
        let v = [b[i], b[i + 1]];
        if le {
            u16::from_le_bytes(v)
        } else {
            u16::from_be_bytes(v)
        }
    };
    let u32_at = |b: &[u8], i: usize| {
        let v = [b[i], b[i + 1], b[i + 2], b[i + 3]];
        if le {
            u32::from_le_bytes(v)
        } else {
            u32::from_be_bytes(v)
        }
    };
    let ifd = u32_at(&head, 4) as u64;
    let n = u16_at(&read(ifd, 2)?, 0) as usize;
    let entries = read(ifd + 2, n.min(1000) * 12)?;
    let e = entries.chunks_exact(12).find(|e| u16_at(e, 0) == 700)?;
    let count = u32_at(e, 4) as usize;
    if count <= 4 || count as u64 > MAX_SIDECAR {
        return None;
    }
    read(u32_at(e, 8) as u64, count)
}

fn tiff_iptc(b: &[u8]) -> Option<Vec<String>> {
    let exif = exif::Reader::new().read_raw(b.to_vec()).ok()?;
    let field = exif.get_field(exif::Tag(exif::Context::Tiff, 33723), exif::In::PRIMARY)?;
    let bytes: Vec<u8> = match &field.value {
        exif::Value::Undefined(v, _) | exif::Value::Byte(v) => v.clone(),
        // Often stored as LONGs; the bytes are the same, big-endian or not
        // as the file is, so rebuild them in the file's order.
        exif::Value::Long(v) => {
            let le = b.starts_with(b"II");
            v.iter()
                .flat_map(|n| if le { n.to_le_bytes() } else { n.to_be_bytes() })
                .collect()
        }
        _ => return None,
    };
    Some(iptc_keywords(&bytes))
}

/// The Keywords (2:25) in an IPTC block: datasets of `0x1C`, record,
/// number, a 2-byte size, the data. UTF-8 when the block says so (1:90),
/// or when the bytes read as it; Latin-1 otherwise.
fn iptc_keywords(mut b: &[u8]) -> Vec<String> {
    let mut raw = Vec::new();
    while b.len() >= 5 && b[0] == 0x1C {
        let (record, number) = (b[1], b[2]);
        let size = u16::from_be_bytes([b[3], b[4]]) as usize;
        // An extended size (the top bit) is for large binary data, never
        // a keyword: stop rather than misread.
        if size & 0x8000 != 0 {
            break;
        }
        let Some(data) = b.get(5..5 + size) else {
            break;
        };
        if (record, number) == (2, 25) {
            raw.push(data.to_vec());
        }
        b = &b[5 + size..];
    }
    raw.into_iter()
        .map(|d| match String::from_utf8(d) {
            Ok(s) => s,
            Err(e) => e.into_bytes().iter().map(|&c| c as char).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_keywords() {
        assert_eq!(
            clean("  travel / baltimore  ").as_deref(),
            Some("travel/baltimore")
        );
        assert_eq!(clean("places//philly/").as_deref(), Some("places/philly"));
        assert_eq!(clean("New   York").as_deref(), Some("New York"));
        assert_eq!(clean(" / "), None);
        assert_eq!(clean("bad\u{7}bell"), None);
        assert_eq!(clean(&"x".repeat(101)), None);
        assert_eq!(clean(&["a"; 11].join("/")), None);
    }

    /// A JPEG start with an APP13 IPTC block and an APP1 XMP packet.
    fn jpeg_with(iptc_words: &[&str], xmp: &str) -> Vec<u8> {
        let mut iptc = vec![0x1C, 1, 90, 0, 3, 0x1B, b'%', b'G'];
        for w in iptc_words {
            iptc.extend([0x1C, 2, 25]);
            iptc.extend((w.len() as u16).to_be_bytes());
            iptc.extend(w.as_bytes());
        }
        let mut irb = b"8BIM".to_vec();
        irb.extend(0x0404u16.to_be_bytes());
        irb.extend([0, 0]); // an empty name, padded
        irb.extend((iptc.len() as u32).to_be_bytes());
        irb.extend(&iptc);
        if iptc.len() % 2 == 1 {
            irb.push(0);
        }
        let mut app13 = b"Photoshop 3.0\0".to_vec();
        app13.extend(irb);
        let mut b = vec![0xFF, 0xD8];
        b.extend([0xFF, 0xE1]);
        let x = format!("http://ns.adobe.com/xap/1.0/\0{xmp}");
        b.extend(((x.len() + 2) as u16).to_be_bytes());
        b.extend(x.as_bytes());
        b.extend([0xFF, 0xED]);
        b.extend(((app13.len() + 2) as u16).to_be_bytes());
        b.extend(app13);
        b.extend([0xFF, 0xDA, 0, 2]);
        b
    }

    const XMP: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF>
        <rdf:Description>
          <dc:subject><rdf:Bag><rdf:li>art</rdf:li><rdf:li>darktable</rdf:li>
            <rdf:li>format</rdf:li><rdf:li>tif</rdf:li><rdf:li>travel</rdf:li>
            <rdf:li>baltimore</rdf:li><rdf:li>Tom &amp; Jerry</rdf:li></rdf:Bag></dc:subject>
          <lr:hierarchicalSubject><rdf:Bag><rdf:li>darktable|format|tif</rdf:li>
            <rdf:li>travel|baltimore</rdf:li><rdf:li>art</rdf:li></rdf:Bag></lr:hierarchicalSubject>
        </rdf:Description></rdf:RDF></x:xmpmeta>"#;

    #[test]
    fn reads_iptc_and_xmp_from_a_jpeg() {
        let b = jpeg_with(&["DC", "museum", "10/2017", "Caf\u{e9}"], XMP);
        let mut found = Found::default();
        found.xmp(&String::from_utf8_lossy(xmp_packet(&b).unwrap()));
        found.iptc(&jpeg_iptc(&b).unwrap());
        assert_eq!(
            found.finish(),
            // The hierarchy first, darktable's own tags and the spelled-out
            // levels gone; then the flat words, a flat `/` made `-`.
            [
                "travel/baltimore",
                "art",
                "Tom & Jerry",
                "DC",
                "museum",
                "10-2017",
                "Caf\u{e9}"
            ]
        );
    }

    #[test]
    fn iptc_in_latin_1_still_reads() {
        // No 1:90 marker, and a byte that is not UTF-8: Latin-1.
        let iptc = [0x1C, 2, 25, 0, 4, b'C', b'a', b'f', 0xE9];
        assert_eq!(iptc_keywords(&iptc), ["Caf\u{e9}"]);
    }

    #[test]
    fn reads_a_darktable_sidecar_beside_the_photo() {
        let dir = std::env::temp_dir().join(format!("photorx-kw-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let photo = dir.join("DSCF0042.RAF");
        std::fs::write(&photo, b"not really a raw").unwrap();
        std::fs::write(dir.join("DSCF0042.RAF.xmp"), XMP).unwrap();
        assert_eq!(
            from_file(&photo, "raf"),
            ["travel/baltimore", "art", "Tom & Jerry"]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn nothing_to_read_is_no_keywords() {
        assert!(from_file(Path::new("/nonexistent/x.jpg"), "jpeg").is_empty());
        assert!(jpeg_iptc(b"not a jpeg").is_none());
        assert!(xmp_packet(b"<x:xmpmeta never closed").is_none());
    }
}
