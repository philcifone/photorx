//! What Phil wrote about a photo, carried into its exports (D-66, slice
//! 5): an XMP packet with the title, the caption and the keywords, put
//! into the exported file. Notes are private and never go out.
//!
//! Fields (SPEC 9's mapping, as the brief settled it):
//! - `dc:title` and `dc:description`: the title and the caption.
//! - `dc:subject`: every keyword and each of its levels, flat (`travel`,
//!   `dc`), which is what most programs search.
//! - `lr:hierarchicalSubject`: the keywords with their levels, joined by
//!   `|` (`travel|dc`), which Lightroom, darktable and digiKam read back
//!   as a tree, and photoRx's own reader too (`keywords.rs`).
//!
//! Where the packet goes, by format:
//! - JPEG: an APP1 segment named `http://ns.adobe.com/xap/1.0/`, right
//!   after the JFIF header.
//! - PNG: an `iTXt` chunk with the keyword `XML:com.adobe.xmp`, right
//!   after the header chunk.
//! - TIFF and DNG: tag 700 in the first IFD. Rather than shuffle the file,
//!   the packet and a new copy of the first IFD (the same entries plus
//!   700) are appended and the header pointed at it; the old IFD stays as
//!   unused bytes. Every other offset in the file is left valid. If the
//!   file already has a packet (a camera's DNG sent out as it is), ours
//!   joins it, adding only the fields it lacks.
//! - WebP, AVIF and projects: not yet; they go out as before.
//!
//! Only the exported copy is changed, never a library file (SPEC 2).

use std::fmt::Write as _;

use crate::db::Described;
use crate::edit::save::Format;

/// The most a JPEG segment can hold, less its header and name.
const JPEG_MAX: usize = 65_535 - 2 - JPEG_NS.len();
const JPEG_NS: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

/// `s` made safe inside XML text and attributes.
pub(crate) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// The fields as XMP properties (inside an `rdf:Description`), each only
/// if there is something to say and `has` (what a packet already holds)
/// does not say it already.
pub(crate) fn properties(d: &Described, has: &dyn Fn(&str) -> bool) -> String {
    let mut out = String::new();
    let alt = |out: &mut String, name: &str, text: &str| {
        let _ = writeln!(
            out,
            "   <{name}><rdf:Alt><rdf:li xml:lang=\"x-default\">{}</rdf:li></rdf:Alt></{name}>",
            escape(text)
        );
    };
    let bag = |out: &mut String, name: &str, items: &[String]| {
        let _ = write!(out, "   <{name}><rdf:Bag>");
        for i in items {
            let _ = write!(out, "<rdf:li>{}</rdf:li>", escape(i));
        }
        let _ = writeln!(out, "</rdf:Bag></{name}>");
    };
    if let Some(t) = d.title.as_deref().filter(|t| !t.is_empty())
        && !has("dc:title")
    {
        alt(&mut out, "dc:title", t);
    }
    if let Some(c) = d.caption.as_deref().filter(|c| !c.is_empty())
        && !has("dc:description")
    {
        alt(&mut out, "dc:description", c);
    }
    if !d.keywords.is_empty() {
        // Every level once, in the order first met, without regard to case.
        let mut flat: Vec<String> = Vec::new();
        for k in &d.keywords {
            for level in k.split('/') {
                if !flat.iter().any(|f| f.eq_ignore_ascii_case(level)) {
                    flat.push(level.to_string());
                }
            }
        }
        if !has("dc:subject") {
            bag(&mut out, "dc:subject", &flat);
        }
        if !has("lr:hierarchicalSubject") {
            let tree: Vec<String> = d.keywords.iter().map(|k| k.replace('/', "|")).collect();
            bag(&mut out, "lr:hierarchicalSubject", &tree);
        }
    }
    out
}

/// One `rdf:Description` holding `props`.
fn description(props: &str) -> String {
    format!(
        "  <rdf:Description rdf:about=\"\"\n    xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n    xmlns:lr=\"http://ns.adobe.com/lightroom/1.0/\">\n{props}  </rdf:Description>\n"
    )
}

/// A whole packet for `d`, or None when there is nothing to carry.
pub fn packet(d: &Described) -> Option<String> {
    let props = properties(d, &|_| false);
    if props.is_empty() {
        return None;
    }
    Some(format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"photoRx {}\">\n \
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n{} </rdf:RDF>\n\
         </x:xmpmeta>\n<?xpacket end=\"w\"?>",
        env!("CARGO_PKG_VERSION"),
        description(&props)
    ))
}

/// `existing` (a file's own packet) with `d`'s fields that it lacks added
/// as a description of their own; None if it lacks none, or cannot be read.
fn join(existing: &[u8], d: &Described) -> Option<String> {
    let text = std::str::from_utf8(existing).ok()?;
    let end = text.rfind("</rdf:RDF>")?;
    let props = properties(d, &|name| text.contains(&format!("<{name}")));
    if props.is_empty() {
        return None;
    }
    Some(format!(
        "{}{}{}",
        &text[..end],
        description(&props),
        &text[end..]
    ))
}

/// The exported file with `d` in it, for the formats that can carry it
/// (see the top of this file); anything else, or nothing to say, comes
/// back as it was. A file not laid out as expected is also left alone:
/// the export matters more than its keywords.
pub fn embed(bytes: Vec<u8>, format: Format, d: &Described) -> Vec<u8> {
    let out = match format {
        Format::Jpeg => packet(d).and_then(|p| into_jpeg(&bytes, &p)),
        Format::Png => packet(d).and_then(|p| into_png(&bytes, &p)),
        Format::Tiff | Format::Dng => into_tiff(&bytes, d),
        Format::Webp | Format::Avif | Format::Phrx => None,
    };
    out.unwrap_or(bytes)
}

fn into_jpeg(b: &[u8], packet: &str) -> Option<Vec<u8>> {
    if !b.starts_with(&[0xFF, 0xD8]) || packet.len() > JPEG_MAX {
        return None;
    }
    // After the start marker and a JFIF APP0, if there is one.
    let mut at = 2;
    if b.get(2..4) == Some(&[0xFF, 0xE0]) {
        let len = u16::from_be_bytes([*b.get(4)?, *b.get(5)?]) as usize;
        at = 4 + len;
        if at > b.len() {
            return None;
        }
    }
    let len = (2 + JPEG_NS.len() + packet.len()) as u16;
    let mut out = Vec::with_capacity(b.len() + len as usize + 2);
    out.extend_from_slice(&b[..at]);
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(JPEG_NS);
    out.extend_from_slice(packet.as_bytes());
    out.extend_from_slice(&b[at..]);
    Some(out)
}

fn into_png(b: &[u8], packet: &str) -> Option<Vec<u8>> {
    const SIG: &[u8] = b"\x89PNG\r\n\x1a\n";
    // The header chunk comes first: 4 length, 4 type, 13 data, 4 CRC.
    if !b.starts_with(SIG) || b.get(12..16) != Some(b"IHDR") {
        return None;
    }
    let at = SIG.len() + 25;
    if at > b.len() {
        return None;
    }
    // iTXt: keyword, 0, compression flag 0 and method 0, an empty language
    // and translated keyword (each ended by 0), then the text.
    let mut chunk = b"iTXt".to_vec();
    chunk.extend_from_slice(b"XML:com.adobe.xmp\0\0\0\0\0");
    chunk.extend_from_slice(packet.as_bytes());
    let mut crc = flate2::Crc::new();
    crc.update(&chunk);
    let mut out = Vec::with_capacity(b.len() + chunk.len() + 8);
    out.extend_from_slice(&b[..at]);
    out.extend_from_slice(&((chunk.len() - 4) as u32).to_be_bytes());
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    out.extend_from_slice(&b[at..]);
    Some(out)
}

/// A TIFF's numbers, in its own byte order.
pub(crate) struct Order(pub(crate) bool); // true: little-endian ("II")

impl Order {
    pub(crate) fn u16(&self, b: &[u8], at: usize) -> Option<u16> {
        let v: [u8; 2] = b.get(at..at + 2)?.try_into().ok()?;
        Some(if self.0 {
            u16::from_le_bytes(v)
        } else {
            u16::from_be_bytes(v)
        })
    }
    pub(crate) fn u32(&self, b: &[u8], at: usize) -> Option<u32> {
        let v: [u8; 4] = b.get(at..at + 4)?.try_into().ok()?;
        Some(if self.0 {
            u32::from_le_bytes(v)
        } else {
            u32::from_be_bytes(v)
        })
    }
    pub(crate) fn put16(&self, out: &mut Vec<u8>, v: u16) {
        out.extend_from_slice(&if self.0 {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        });
    }
    pub(crate) fn put32(&self, out: &mut Vec<u8>, v: u32) {
        out.extend_from_slice(&if self.0 {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        });
    }
}

const XMP_TAG: u16 = 700;

fn into_tiff(b: &[u8], d: &Described) -> Option<Vec<u8>> {
    let o = match b.get(..4)? {
        b"II*\0" => Order(true),
        b"MM\0*" => Order(false),
        _ => return None, // not TIFF, or BigTIFF
    };
    let ifd = o.u32(b, 4)? as usize;
    let n = o.u16(b, ifd)? as usize;
    let entries: Vec<&[u8]> = (0..n)
        .map(|i| b.get(ifd + 2 + i * 12..ifd + 14 + i * 12))
        .collect::<Option<_>>()?;
    let next = o.u32(b, ifd + 2 + n * 12)?;
    // A packet already there: ours joins it.
    let had = entries.iter().find(|e| o.u16(e, 0) == Some(XMP_TAG));
    let packet = match had {
        Some(e) => {
            let count = o.u32(e, 4)? as usize;
            let bytes = if count <= 4 {
                e.get(8..8 + count)?
            } else {
                let at = o.u32(e, 8)? as usize;
                b.get(at..at.checked_add(count)?)?
            };
            join(bytes, d)?
        }
        None => packet(d)?,
    };
    let mut out = b.to_vec();
    // Word-aligned, as TIFF asks of offsets.
    if out.len() % 2 == 1 {
        out.push(0);
    }
    let packet_at = u32::try_from(out.len()).ok()?;
    out.extend_from_slice(packet.as_bytes());
    if out.len() % 2 == 1 {
        out.push(0);
    }
    let new_ifd = u32::try_from(out.len()).ok()?;
    let mut ours = Vec::with_capacity(12);
    o.put16(&mut ours, XMP_TAG);
    o.put16(&mut ours, 1); // BYTE, as the DNG and XMP specifications use
    o.put32(&mut ours, packet.len() as u32);
    o.put32(&mut ours, packet_at);
    // The entries in tag order, ours in its place (replacing any old one).
    let mut all: Vec<&[u8]> = entries
        .into_iter()
        .filter(|e| o.u16(e, 0) != Some(XMP_TAG))
        .collect();
    let pos = all
        .iter()
        .position(|e| o.u16(e, 0).is_some_and(|t| t > XMP_TAG))
        .unwrap_or(all.len());
    all.insert(pos, &ours);
    o.put16(&mut out, all.len() as u16);
    for e in all {
        out.extend_from_slice(e);
    }
    o.put32(&mut out, next);
    // The header now points at the new first IFD.
    let at: [u8; 4] = if o.0 {
        new_ifd.to_le_bytes()
    } else {
        new_ifd.to_be_bytes()
    };
    out[4..8].copy_from_slice(&at);
    u32::try_from(out.len()).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn described() -> Described {
        Described {
            title: Some("Rain & <wind>".into()),
            caption: Some("At the museum".into()),
            notes: Some("private".into()),
            keywords: vec!["museum".into(), "travel/DC".into(), "Travel".into()],
        }
    }

    /// Write `bytes` to a scratch file and read its keywords back with
    /// photoRx's own reader. Each call has a folder of its own: tests run
    /// at once, and two TIFF tests sharing one removed each other's file.
    fn read_back(bytes: &[u8], ext: &str, kind: &str) -> Vec<String> {
        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("photorx-xmp-{}-{n}-{ext}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(format!("a.{ext}"));
        std::fs::write(&p, bytes).unwrap();
        let got = crate::keywords::from_file(&p, kind);
        std::fs::remove_dir_all(&dir).unwrap();
        got
    }

    fn picture(format: image::ImageFormat) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(4, 3, image::Rgb([10, 20, 30]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[test]
    fn the_packet_says_title_caption_and_keywords_never_notes() {
        let p = packet(&described()).unwrap();
        assert!(p.contains("Rain &amp; &lt;wind&gt;"));
        assert!(p.contains("At the museum"));
        assert!(p.contains("<rdf:li>travel|DC</rdf:li>"));
        // Each level once in the flat list, whatever its case.
        assert!(p.contains(
            "<dc:subject><rdf:Bag><rdf:li>museum</rdf:li><rdf:li>travel</rdf:li><rdf:li>DC</rdf:li></rdf:Bag>"
        ));
        assert!(!p.contains("private"));
        assert!(packet(&Described::default()).is_none());
    }

    #[test]
    fn a_jpeg_carries_it_and_still_decodes() {
        let jpeg = crate::media::encode(
            &image::RgbImage::new(8, 8),
            None,
            crate::media::Tier::Preview,
        )
        .unwrap();
        let out = embed(jpeg, Format::Jpeg, &described());
        assert!(image::load_from_memory(&out).is_ok());
        // "Travel" is a keyword of its own as well as travel/DC's parent.
        assert_eq!(
            read_back(&out, "jpg", "jpeg"),
            ["museum", "travel/DC", "Travel"]
        );
    }

    #[test]
    fn a_png_carries_it_and_still_decodes() {
        let out = embed(picture(image::ImageFormat::Png), Format::Png, &described());
        assert!(image::load_from_memory(&out).is_ok());
        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("XML:com.adobe.xmp") && text.contains("travel|DC"));
    }

    #[test]
    fn a_tiff_carries_it_and_still_decodes() {
        let out = embed(
            picture(image::ImageFormat::Tiff),
            Format::Tiff,
            &described(),
        );
        let img = image::load_from_memory(&out).unwrap();
        assert_eq!((img.width(), img.height()), (4, 3));
        assert_eq!(
            read_back(&out, "tif", "tiff"),
            ["museum", "travel/DC", "Travel"]
        );
        // Again, onto its own packet: nothing new to add, so unchanged.
        assert_eq!(embed(out.clone(), Format::Tiff, &described()), out);
    }

    #[test]
    fn a_big_tiff_is_read_back_past_the_head() {
        // 400 x 300 RGB, unpacked: 360 KB, so the packet at the end lies
        // past the 256 KB the header pass reads.
        let img = image::RgbImage::from_pixel(400, 300, image::Rgb([1, 2, 3]));
        let mut tiff = std::io::Cursor::new(Vec::new());
        img.write_to(&mut tiff, image::ImageFormat::Tiff).unwrap();
        let out = embed(tiff.into_inner(), Format::Tiff, &described());
        assert!(out.len() > 300 * 1024);
        assert_eq!(
            read_back(&out, "tif", "tiff"),
            ["museum", "travel/DC", "Travel"]
        );
    }

    #[test]
    fn nothing_to_say_leaves_the_file_as_it_was() {
        let png = picture(image::ImageFormat::Png);
        assert_eq!(embed(png.clone(), Format::Png, &Described::default()), png);
        assert_eq!(embed(b"junk".to_vec(), Format::Jpeg, &described()), b"junk");
    }
}
