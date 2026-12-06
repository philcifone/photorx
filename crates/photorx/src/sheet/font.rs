//! The contact sheet's fonts (0.14.0 slice 8, D-75): ten open fonts built
//! into photoRx, embedded in the PDF, plus Helvetica, which every PDF
//! reader has.
//!
//! The font files are the projects' own static TrueType files, unchanged
//! (`crates/photorx/fonts`, each with its license). Three steps put a line
//! of text in the PDF:
//!
//! 1. **Shaping** (`rustybuzz`, a Rust port of HarfBuzz) turns the text into
//!    the font's glyphs and their spacing, kerning and ligatures included.
//! 2. Each glyph the sheet uses gets a new, consecutive number, and
//!    **subsetting** (`subsetter`) copies only those glyphs into a small
//!    font, so a PDF carries a few KB of each font, not the whole file.
//! 3. The font goes in as a **CID font** (`Type0` / `CIDFontType2`, the
//!    `Identity-H` encoding): the text in the page is two bytes per glyph,
//!    the glyph's new number. A **ToUnicode** map says which letters each
//!    glyph stands for, so text can still be searched and copied.
//!
//! Embedding a subset in a document is what the SIL Open Font License
//! allows without renaming the font (OFL FAQ, "embedding").

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

use rustybuzz::ttf_parser::{GlyphId, name_id};
use rustybuzz::{Direction, Face, UnicodeBuffer};
use serde::Deserialize;
use subsetter::GlyphRemapper;

use super::{Pdf, literal, n, win_ansi};

/// A font the heading or subheading can be set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Font {
    #[serde(rename = "young-serif")]
    YoungSerif,
    #[serde(rename = "outfit")]
    Outfit,
    #[serde(rename = "source-serif-4")]
    SourceSerif4,
    #[serde(rename = "eb-garamond")]
    EbGaramond,
    #[serde(rename = "libre-baskerville")]
    LibreBaskerville,
    #[serde(rename = "fraunces")]
    Fraunces,
    #[serde(rename = "work-sans")]
    WorkSans,
    #[serde(rename = "inter")]
    Inter,
    #[serde(rename = "ibm-plex-sans")]
    IbmPlexSans,
    #[serde(rename = "courier-prime")]
    CourierPrime,
    /// Built into every PDF reader, so nothing is embedded; Western
    /// European letters only.
    #[serde(rename = "helvetica")]
    Helvetica,
}

impl Font {
    /// Every font, in the order the Export sheet lists them.
    pub const ALL: [Font; 11] = [
        Font::YoungSerif,
        Font::Outfit,
        Font::SourceSerif4,
        Font::EbGaramond,
        Font::LibreBaskerville,
        Font::Fraunces,
        Font::WorkSans,
        Font::Inter,
        Font::IbmPlexSans,
        Font::CourierPrime,
        Font::Helvetica,
    ];

    /// The name in requests and in the font route (as serde reads it).
    pub fn id(self) -> &'static str {
        match self {
            Font::YoungSerif => "young-serif",
            Font::Outfit => "outfit",
            Font::SourceSerif4 => "source-serif-4",
            Font::EbGaramond => "eb-garamond",
            Font::LibreBaskerville => "libre-baskerville",
            Font::Fraunces => "fraunces",
            Font::WorkSans => "work-sans",
            Font::Inter => "inter",
            Font::IbmPlexSans => "ibm-plex-sans",
            Font::CourierPrime => "courier-prime",
            Font::Helvetica => "helvetica",
        }
    }

    pub fn from_id(id: &str) -> Option<Font> {
        Font::ALL.into_iter().find(|f| f.id() == id)
    }

    /// The font file, built into the program; None for Helvetica.
    pub fn data(self) -> Option<&'static [u8]> {
        macro_rules! ttf {
            ($f:literal) => {
                Some(include_bytes!(concat!("../../fonts/", $f)) as &[u8])
            };
        }
        match self {
            Font::YoungSerif => ttf!("YoungSerif-Regular.ttf"),
            Font::Outfit => ttf!("Outfit-Regular.ttf"),
            Font::SourceSerif4 => ttf!("SourceSerif4-Regular.ttf"),
            Font::EbGaramond => ttf!("EBGaramond-Regular.ttf"),
            Font::LibreBaskerville => ttf!("LibreBaskerville-Regular.ttf"),
            Font::Fraunces => ttf!("Fraunces72pt-Regular.ttf"),
            Font::WorkSans => ttf!("WorkSans-Regular.ttf"),
            Font::Inter => ttf!("Inter-Regular.ttf"),
            Font::IbmPlexSans => ttf!("IBMPlexSans-Regular.ttf"),
            Font::CourierPrime => ttf!("CourierPrime-Regular.ttf"),
            Font::Helvetica => None,
        }
    }
}

/// A line of text ready for a page: the operators that pick its font and
/// show it (to go between `BT x y Td` and `ET`), and how wide it is.
pub struct Line {
    pub show: Vec<u8>,
    pub width: f64,
}

/// One embedded font, as the sheet uses it.
struct Embedded {
    font: Font,
    face: Face<'static>,
    /// Old glyph numbers to the subset's (glyph 0, `.notdef`, stays 0).
    remap: GlyphRemapper,
    /// What each new glyph stands for, for the ToUnicode map.
    text: BTreeMap<u16, String>,
    /// The `Type0` font's object number, reserved at first use.
    obj: usize,
}

/// The fonts a sheet uses, gathered while its pages are written; the font
/// objects themselves are written at the end, once every glyph is known.
pub struct Fonts {
    embedded: Vec<Embedded>,
    /// Helvetica and Helvetica-Bold, once used: their object numbers.
    helvetica: [Option<usize>; 2],
}

/// A shaped glyph: its number in the font, where its letters start in the
/// text, and how far it moves the line (font units).
struct Glyph {
    id: u16,
    cluster: usize,
    advance: i32,
}

impl Fonts {
    pub fn new() -> Fonts {
        Fonts {
            embedded: Vec::new(),
            helvetica: [None, None],
        }
    }

    /// `text` in `font` at `size` points, cut to `max` points wide with an
    /// ellipsis. Helvetica is set bold when `bold` (the heading, as before);
    /// the embedded fonts come in one weight.
    pub fn line(
        &mut self,
        pdf: &mut Pdf,
        font: Font,
        bold: bool,
        text: &str,
        size: f64,
        max: f64,
    ) -> Line {
        match font {
            Font::Helvetica => self.helvetica_line(pdf, bold, text, size, max),
            _ => self.embedded_line(pdf, font, text, size, max),
        }
    }

    fn helvetica_line(
        &mut self,
        pdf: &mut Pdf,
        bold: bool,
        text: &str,
        size: f64,
        max: f64,
    ) -> Line {
        let k = usize::from(bold);
        if self.helvetica[k].is_none() {
            let base = if bold { "Helvetica-Bold" } else { "Helvetica" };
            self.helvetica[k] = Some(pdf.object(
                format!("<< /Type /Font /Subtype /Type1 /BaseFont /{base} /Encoding /WinAnsiEncoding >>")
                    .as_bytes(),
            ));
        }
        // Bold runs a little wider than the regular widths say.
        let scale = if bold { 1.06 } else { 1.0 };
        let t = super::fit(text, size, max / scale);
        let mut show = format!("/H{k} {} Tf ", n(size)).into_bytes();
        show.extend_from_slice(&literal(&t));
        show.extend_from_slice(b" Tj");
        Line {
            width: super::width(&t, size) * scale,
            show,
        }
    }

    /// The embedded font's slot, added (its object number reserved) the
    /// first time it is used.
    fn slot(&mut self, pdf: &mut Pdf, font: Font) -> usize {
        if let Some(i) = self.embedded.iter().position(|e| e.font == font) {
            return i;
        }
        let data = font.data().expect("an embedded font has its file");
        // The files are built in and checked by a test, so this holds.
        let face = Face::from_slice(data, 0).expect("a built-in font parses");
        self.embedded.push(Embedded {
            font,
            face,
            remap: GlyphRemapper::new(),
            text: BTreeMap::new(),
            obj: pdf.reserve(),
        });
        self.embedded.len() - 1
    }

    fn embedded_line(
        &mut self,
        pdf: &mut Pdf,
        font: Font,
        text: &str,
        size: f64,
        max: f64,
    ) -> Line {
        let i = self.slot(pdf, font);
        let e = &mut self.embedded[i];
        let upem = f64::from(e.face.units_per_em());
        let points = |units: i64| units as f64 * size / upem;

        // Letters the font does not have print as `?`, as Helvetica's do,
        // rather than as empty boxes.
        let text: String = text
            .chars()
            .map(|c| {
                if c == ' ' || e.face.glyph_index(c).is_some() {
                    c
                } else {
                    '?'
                }
            })
            .collect();
        let mut glyphs = shape(&e.face, &text);
        let total = |g: &[Glyph]| points(g.iter().map(|g| i64::from(g.advance)).sum());

        // Too long: keep whole letters from the start, then an ellipsis
        // (three dots where the font has no ellipsis). The clusters stay
        // byte positions in `full`, the text as printed.
        let mut full = text.clone();
        if total(&glyphs) > max {
            let tail = if e.face.glyph_index('\u{2026}').is_some() {
                "\u{2026}"
            } else {
                "..."
            };
            let dots = shape(&e.face, tail);
            let room = max - total(&dots);
            let (mut used, mut keep) = (0.0, 0);
            for (k, g) in glyphs.iter().enumerate() {
                used += points(i64::from(g.advance));
                if used > room {
                    break;
                }
                // Cut only where a new cluster (letter) starts.
                if glyphs.get(k + 1).is_none_or(|nx| nx.cluster != g.cluster) {
                    keep = k + 1;
                }
            }
            let cut = glyphs.get(keep).map_or(text.len(), |g| g.cluster);
            glyphs.truncate(keep);
            full = format!("{}{tail}", &text[..cut]);
            glyphs.extend(dots.into_iter().map(|mut g| {
                g.cluster += cut;
                g
            }));
        }

        // The page shows each glyph at the font's own width for it (the
        // widths written with the font); a number between two glyphs moves
        // the next one by the difference shaping asks for (kerning), in
        // thousandths of the size, the other way round.
        let mut show = format!("/E{i} {} Tf [<", n(size)).into_bytes();
        let mut width = 0.0;
        for (k, g) in glyphs.iter().enumerate() {
            let new = e.remap.remap(g.id);
            if k == 0 || glyphs[k - 1].cluster != g.cluster {
                // The letters this cluster stands for: up to the next one.
                let end = glyphs[k..]
                    .iter()
                    .find(|o| o.cluster != g.cluster)
                    .map_or(full.len(), |o| o.cluster)
                    .min(full.len());
                let start = g.cluster.min(end);
                if let Some(s) = full.get(start..end) {
                    e.text.entry(new).or_insert_with(|| s.to_string());
                }
            }
            show.extend_from_slice(format!("{new:04X}").as_bytes());
            let own = i64::from(e.face.glyph_hor_advance(GlyphId(g.id)).unwrap_or(0));
            let adjust = (own - i64::from(g.advance)) as f64 * 1000.0 / upem;
            if adjust.abs() >= 0.5 && k + 1 < glyphs.len() {
                show.extend_from_slice(format!("> {} <", adjust.round()).as_bytes());
            }
            width += points(i64::from(g.advance));
        }
        show.extend_from_slice(b"> ] TJ");
        Line { show, width }
    }

    /// The `/Font` dictionary every page points at, and the fonts in it,
    /// written now that every glyph is known.
    pub fn finish(self, pdf: &mut Pdf, dict: usize) -> Result<(), String> {
        let mut names = String::new();
        for (k, id) in self.helvetica.iter().enumerate() {
            if let Some(id) = id {
                let _ = write!(names, "/H{k} {id} 0 R ");
            }
        }
        for (i, e) in self.embedded.iter().enumerate() {
            write_embedded(pdf, e)?;
            let _ = write!(names, "/E{i} {} 0 R ", e.obj);
        }
        pdf.object_at(dict, format!("<< {names}>>").as_bytes());
        Ok(())
    }
}

/// Shape `text` left to right in `face`.
fn shape(face: &Face, text: &str) -> Vec<Glyph> {
    let mut buf = UnicodeBuffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    // Every letter that reaches here is one the font has: Latin, Greek or
    // Cyrillic, all left to right.
    buf.set_direction(Direction::LeftToRight);
    let out = rustybuzz::shape(face, &[], buf);
    out.glyph_infos()
        .iter()
        .zip(out.glyph_positions())
        .map(|(info, pos)| Glyph {
            id: info.glyph_id as u16,
            cluster: info.cluster as usize,
            advance: pos.x_advance,
        })
        .collect()
}

/// Write one embedded font: the subset font file, its descriptor, the CID
/// font with its widths, the ToUnicode map, and the `Type0` font at the
/// number reserved for it.
fn write_embedded(pdf: &mut Pdf, e: &Embedded) -> Result<(), String> {
    let data = e.font.data().expect("an embedded font has its file");
    let subset = subsetter::subset(data, 0, &e.remap)
        .map_err(|err| format!("font {}: {err}", e.font.id()))?;
    let face = &e.face;
    let scale = 1000.0 / f64::from(face.units_per_em());
    let s = |v: i16| (f64::from(v) * scale).round() as i64;

    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&subset).map_err(|err| err.to_string())?;
    let packed = z.finish().map_err(|err| err.to_string())?;
    let file = pdf.stream(
        &format!("/Length1 {} /Filter /FlateDecode", subset.len()),
        &packed,
    );

    // A subset's name starts with six capital letters and `+` (PDF 9.6.4),
    // made here from the glyphs it holds, so the same subset gets the same
    // name.
    let ps = face
        .names()
        .into_iter()
        .find(|nm| nm.name_id == name_id::POST_SCRIPT_NAME && nm.is_unicode())
        .and_then(|nm| nm.to_string())
        .unwrap_or_else(|| e.font.id().to_string());
    let mut h: u32 = 2166136261;
    for g in e.remap.remapped_gids() {
        h = (h ^ u32::from(g)).wrapping_mul(16777619);
    }
    let tag: String = (0..6)
        .map(|k| char::from(b'A' + ((h >> (k * 5)) % 26) as u8))
        .collect();
    let base = format!("{tag}+{ps}");

    let bb = face.global_bounding_box();
    let ascent = s(face.ascender());
    let descent = s(face.descender());
    let cap = face.capital_height().map_or(ascent, s);
    // Flags: 4 is "symbolic", the usual choice for a CID font whose glyphs
    // are found by number; 1 adds "fixed pitch" for Courier Prime.
    let flags = 4 | u32::from(face.is_monospaced());
    let descriptor = pdf.object(
        format!(
            "<< /Type /FontDescriptor /FontName /{base} /Flags {flags} \
             /FontBBox [{} {} {} {}] /ItalicAngle {} /Ascent {ascent} /Descent {descent} \
             /CapHeight {cap} /StemV 80 /FontFile2 {file} 0 R >>",
            s(bb.x_min),
            s(bb.y_min),
            s(bb.x_max),
            s(bb.y_max),
            n(f64::from(face.italic_angle())),
        )
        .as_bytes(),
    );

    // Widths by new glyph number, which run 0, 1, 2 ... in order.
    let mut widths = String::new();
    for old in e.remap.remapped_gids() {
        let w = face.glyph_hor_advance(GlyphId(old)).unwrap_or(0);
        let _ = write!(widths, "{} ", (f64::from(w) * scale).round());
    }
    let cid = pdf.object(
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{base} \
             /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
             /FontDescriptor {descriptor} 0 R /CIDToGIDMap /Identity /W [0 [{widths}]] >>"
        )
        .as_bytes(),
    );
    let unicode = pdf.stream("", to_unicode(&e.text).as_bytes());
    pdf.object_at(
        e.obj,
        format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /{base} /Encoding /Identity-H \
             /DescendantFonts [{cid} 0 R] /ToUnicode {unicode} 0 R >>"
        )
        .as_bytes(),
    );
    Ok(())
}

/// The ToUnicode map: a small program in PostScript's CMap language that
/// pairs each two-byte glyph number with its letters in UTF-16.
fn to_unicode(text: &BTreeMap<u16, String>) -> String {
    let mut out = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let pairs: Vec<_> = text.iter().filter(|(_, s)| !s.is_empty()).collect();
    // At most 100 pairs to a block.
    for chunk in pairs.chunks(100) {
        let _ = writeln!(out, "{} beginbfchar", chunk.len());
        for (g, s) in chunk {
            let hex: String = s.encode_utf16().map(|u| format!("{u:04X}")).collect();
            let _ = writeln!(out, "<{g:04X}> <{hex}>");
        }
        out.push_str("endbfchar\n");
    }
    out.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    out
}

/// A PDF text string for any text: UTF-16 with its byte-order mark, as hex
/// (PDF 7.9.2.2); used for the document's title.
pub fn text_string(s: &str) -> Vec<u8> {
    if s.chars().all(|c| matches!(c as u32, 0x20..=0x7E)) {
        return literal(&win_ansi(s));
    }
    let mut out = String::from("<FEFF");
    for u in s.encode_utf16() {
        let _ = write!(out, "{u:04X}");
    }
    out.push('>');
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(font: Font, text: &str, max: f64) -> (Line, Fonts) {
        let mut pdf = Pdf::new();
        let mut fonts = Fonts::new();
        let l = fonts.line(&mut pdf, font, false, text, 10.0, max);
        (l, fonts)
    }

    #[test]
    fn every_font_is_built_in_and_named() {
        for f in Font::ALL {
            assert_eq!(Font::from_id(f.id()), Some(f));
            let Some(data) = f.data() else {
                assert_eq!(f, Font::Helvetica);
                continue;
            };
            let face = Face::from_slice(data, 0).unwrap_or_else(|| panic!("{f:?} parses"));
            for c in ('a'..='z').chain('A'..='Z').chain('0'..='9') {
                assert!(face.glyph_index(c).is_some(), "{f:?} has {c}");
            }
        }
    }

    #[test]
    fn a_long_line_is_cut_with_an_ellipsis() {
        let (l, fonts) = line(
            Font::Outfit,
            "a very long file name that cannot fit.jpg",
            60.0,
        );
        assert!(l.width <= 60.0 && l.width > 40.0, "{}", l.width);
        let text: String = fonts.embedded[0].text.values().cloned().collect();
        assert!(text.contains('\u{2026}'));
        assert!(!text.contains("fit"));
    }

    #[test]
    fn letters_the_font_lacks_print_as_question_marks() {
        let (_, fonts) = line(Font::Outfit, "caf\u{e9} \u{6771}\u{4eac}", 500.0);
        let text: Vec<&str> = fonts.embedded[0]
            .text
            .values()
            .map(|s| s.as_str())
            .collect();
        assert!(text.contains(&"\u{e9}"));
        assert!(text.contains(&"?"));
    }

    #[test]
    fn kerning_moves_letters() {
        // "AV" is the classic kerning pair: V tucks under A.
        let (l, _) = line(Font::Inter, "AV", 500.0);
        let show = String::from_utf8(l.show).unwrap();
        assert!(show.contains("> "), "{show}");
        let (plain, _) = line(Font::Inter, "AA", 500.0);
        assert!(l.width < plain.width);
    }

    #[test]
    fn a_title_outside_ascii_is_utf16() {
        assert_eq!(text_string("Trips"), b"(Trips)".to_vec());
        assert_eq!(text_string("\u{e9}"), b"<FEFF00E9>".to_vec());
    }
}
