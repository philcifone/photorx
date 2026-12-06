//! Contact sheets (0.14.0, `docs/briefs/release-0.14.0.md` slice 3; SPEC 9):
//! the photos in view as a PDF, a grid of them per page, written here by
//! hand, with no library and no system tools.
//!
//! A PDF is mostly text: numbered objects (the pages, the fonts, the
//! pictures), then a table of where each one starts (the "xref", byte
//! offsets), then a trailer naming the first. Each page's drawing is a
//! small program in PDF's own language: `q 120 0 0 90 36 600 cm /Im3 Do Q`
//! draws picture 3 into a 120 x 90 point box at (36, 600). Points are
//! 1/72 inch, from the page's bottom left.
//!
//! Each photo goes in as its grid thumbnail, a JPEG, as it is: PDF reads
//! JPEG itself (the `DCTDecode` filter), so nothing is decoded or encoded
//! again and a 200-photo sheet stays a few MB. A thumbnail carrying an ICC
//! profile keeps it (an `ICCBased` color space, each profile once), so a
//! wide-gamut photo prints in its own colors.
//!
//! Text is set in fonts built into photoRx and embedded in the PDF (slice
//! 8, `font.rs`): the heading and subheading in the fonts chosen, names and
//! page numbers in Outfit. Helvetica, one of the 14 fonts every PDF reader
//! has, can be chosen too; it is not embedded, and its encoding (WinAnsi)
//! covers only Western European letters, the rest printing as `?`.

mod font;

use std::fmt::Write as _;

pub use font::Font;

/// A page size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paper {
    Letter,
    A4,
}

impl Paper {
    /// Width and height in points, portrait.
    fn size(self) -> (f64, f64) {
        match self {
            Paper::Letter => (612.0, 792.0),
            Paper::A4 => (595.28, 841.89),
        }
    }
}

/// How the sheet is laid out.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub paper: Paper,
    pub landscape: bool,
    pub columns: usize,
    pub rows: usize,
    /// Around the page, in points.
    pub margin: f64,
    /// The file name under each photo.
    pub names: bool,
    /// The line at the top of each page; empty for none.
    pub heading: String,
    /// A smaller line under it; empty for none.
    pub subheading: String,
    pub heading_font: Font,
    pub subheading_font: Font,
}

/// One photo: its thumbnail (a JPEG, or None if it could not be read) and
/// the name to print under it.
pub struct Cell {
    pub jpeg: Option<Vec<u8>>,
    pub name: String,
}

/// The space between photos, in points.
const GAP: f64 = 8.0;
/// The heading's and subheading's sizes, and the room each takes (its
/// line and the space under it).
const HEADING_SIZE: f64 = 18.0;
const HEADING_ROOM: f64 = 28.0;
const SUBHEADING_SIZE: f64 = 10.5;
const SUBHEADING_ROOM: f64 = 18.0;
/// Names and page numbers, in Outfit.
const NAME_FONT: Font = Font::Outfit;
const NAME_SIZE: f64 = 7.5;
const NAME_ROOM: f64 = 12.0;
const FOOTER_ROOM: f64 = 16.0;

/// Where things go on a page, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub page_w: f64,
    pub page_h: f64,
    /// One cell: the photo's box, plus its name line when names are on.
    pub cell_w: f64,
    pub cell_h: f64,
    /// The photo's box within the cell.
    pub photo_h: f64,
    /// The grid's top left corner (from the page's bottom).
    left: f64,
    top: f64,
}

impl Layout {
    /// The room the heading and subheading take at the top of a page.
    fn header_room(&self) -> f64 {
        let room = |text: &str, r: f64| if text.trim().is_empty() { 0.0 } else { r };
        room(&self.heading, HEADING_ROOM) + room(&self.subheading, SUBHEADING_ROOM)
    }

    /// The grid this layout makes, or why it cannot be.
    pub fn grid(&self) -> Result<Grid, String> {
        let (w, h) = self.paper.size();
        let (page_w, page_h) = if self.landscape { (h, w) } else { (w, h) };
        let heading = self.header_room();
        let (cols, rows) = (self.columns as f64, self.rows as f64);
        let cell_w = (page_w - 2.0 * self.margin - (cols - 1.0) * GAP) / cols;
        let cell_h =
            (page_h - 2.0 * self.margin - heading - FOOTER_ROOM - (rows - 1.0) * GAP) / rows;
        let photo_h = cell_h - if self.names { NAME_ROOM } else { 0.0 };
        // Under about a third of an inch a photo is no longer a photo.
        if cell_w < 24.0 || photo_h < 24.0 {
            return Err("too many columns or rows for the page and margin".into());
        }
        Ok(Grid {
            page_w,
            page_h,
            cell_w,
            cell_h,
            photo_h,
            left: self.margin,
            top: page_h - self.margin - heading,
        })
    }
}

/// A JPEG's size and number of color components, from its frame header
/// (the SOF marker); None if it is not a JPEG PDF can show.
fn jpeg_info(b: &[u8]) -> Option<(u32, u32, u8)> {
    if b.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2;
    while i + 4 <= b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marker = b[i + 1];
        // Fill bytes between segments.
        if marker == 0xFF {
            i += 1;
            continue;
        }
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        // Baseline, extended and progressive frames (SOF0 to SOF2).
        if (0xC0..=0xC2).contains(&marker) {
            let s = b.get(i + 4..i + 10)?;
            let h = u16::from_be_bytes([s[1], s[2]]) as u32;
            let w = u16::from_be_bytes([s[3], s[4]]) as u32;
            return (w > 0 && h > 0).then_some((w, h, s[5]));
        }
        i += 2 + len;
    }
    None
}

/// Helvetica's widths for ASCII 32 to 126, in thousandths of the size
/// (from its Adobe font metrics); other letters count as 556.
const WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// The text in WinAnsi, one byte a letter: ASCII and Latin-1 as they are,
/// anything else `?`.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c as u32 {
            0x20..=0x7E | 0xA0..=0xFF => c as u8,
            _ => b'?',
        })
        .collect()
}

/// How wide `text` (WinAnsi bytes) is at `size` points.
fn width(text: &[u8], size: f64) -> f64 {
    let units: u32 = text
        .iter()
        .map(|&b| match b {
            0x20..=0x7E => u32::from(WIDTHS[(b - 0x20) as usize]),
            0x85 => 1000,
            _ => 556,
        })
        .sum();
    f64::from(units) * size / 1000.0
}

/// `text` cut to fit `max` points, ending in an ellipsis when cut.
fn fit(text: &str, size: f64, max: f64) -> Vec<u8> {
    let mut t = win_ansi(text);
    if width(&t, size) <= max {
        return t;
    }
    while !t.is_empty() && width(&t, size) + width(&[0x85], size) > max {
        t.pop();
    }
    t.push(0x85);
    t
}

/// A PDF string literal: `(text)`, with `(`, `)` and `\` escaped.
fn literal(text: &[u8]) -> Vec<u8> {
    let mut out = vec![b'('];
    for &b in text {
        if matches!(b, b'(' | b')' | b'\\') {
            out.push(b'\\');
        }
        out.push(b);
    }
    out.push(b')');
    out
}

/// Show `line` with its left end at (x, y), in a gray (0 black, 1 white).
fn text(ops: &mut Vec<u8>, line: &font::Line, gray: &str, x: f64, y: f64) {
    ops.extend_from_slice(format!("BT {gray} g {} {} Td ", n(x), n(y)).as_bytes());
    ops.extend_from_slice(&line.show);
    ops.extend_from_slice(b" ET\n");
}

/// A number as PDF writes it: at most two decimals, no trailing zeros.
fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The PDF being written: objects in order, and where each starts.
struct Pdf {
    out: Vec<u8>,
    offsets: Vec<usize>,
}

impl Pdf {
    fn new() -> Pdf {
        // The comment's high bytes tell file tools the file is binary.
        Pdf {
            out: b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec(),
            offsets: Vec::new(),
        }
    }

    /// Add an object; returns its number.
    fn object(&mut self, body: &[u8]) -> usize {
        self.offsets.push(self.out.len());
        let id = self.offsets.len();
        self.out
            .extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
        id
    }

    /// Add a stream object: `dict` (without its Length) and the bytes.
    fn stream(&mut self, dict: &str, data: &[u8]) -> usize {
        let mut body = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
        body.extend_from_slice(data);
        body.extend_from_slice(b"\nendstream");
        self.object(&body)
    }

    /// Put an object at a number reserved earlier (the page tree, which
    /// names its pages, written once they are known).
    fn object_at(&mut self, id: usize, body: &[u8]) {
        self.offsets[id - 1] = self.out.len();
        self.out
            .extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
    }

    /// Reserve a number for an object written later.
    fn reserve(&mut self) -> usize {
        self.offsets.push(0);
        self.offsets.len()
    }

    /// The cross-reference table and trailer; the file is done.
    fn finish(mut self, root: usize, info: usize) -> Vec<u8> {
        let at = self.out.len();
        let mut x = format!("xref\n0 {}\n0000000000 65535 f \n", self.offsets.len() + 1);
        for o in &self.offsets {
            // Each entry is exactly 20 bytes, line end included.
            let _ = writeln!(x, "{o:010} 00000 n ");
        }
        let _ = write!(
            x,
            "trailer\n<< /Size {} /Root {root} 0 R /Info {info} 0 R >>\nstartxref\n{at}\n%%EOF\n",
            self.offsets.len() + 1
        );
        self.out.extend_from_slice(x.as_bytes());
        self.out
    }
}

/// The sheet: every cell, `columns x rows` a page, as a PDF.
pub fn render(layout: &Layout, cells: &[Cell]) -> Result<Vec<u8>, String> {
    let g = layout.grid()?;
    let per_page = layout.columns * layout.rows;
    let pages = cells.len().div_ceil(per_page).max(1);
    let mut pdf = Pdf::new();

    let catalog = pdf.reserve();
    let tree = pdf.reserve();
    // Every page points at one font dictionary, written at the end, when
    // the fonts know every glyph the sheet used.
    let font_dict = pdf.reserve();
    let mut fonts = font::Fonts::new();

    // The pictures, each once, with its size; ICC profiles once each.
    let mut profiles: Vec<(Vec<u8>, usize)> = Vec::new();
    let mut images: Vec<Option<(usize, u32, u32)>> = Vec::with_capacity(cells.len());
    for c in cells {
        let Some(jpeg) = &c.jpeg else {
            images.push(None);
            continue;
        };
        let Some((w, h, comps)) = jpeg_info(jpeg) else {
            images.push(None);
            continue;
        };
        let space = match comps {
            1 => "/DeviceGray".to_string(),
            3 => match crate::media::jpeg_icc(jpeg) {
                Some(icc) => {
                    let id = match profiles.iter().find(|(p, _)| *p == icc) {
                        Some((_, id)) => *id,
                        None => {
                            let id = pdf.stream("/N 3 /Alternate /DeviceRGB", &icc);
                            profiles.push((icc, id));
                            id
                        }
                    };
                    format!("[/ICCBased {id} 0 R]")
                }
                None => "/DeviceRGB".to_string(),
            },
            // CMYK and others: not what a thumbnail is; left blank.
            _ => {
                images.push(None);
                continue;
            }
        };
        let id = pdf.stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace {space} \
                 /BitsPerComponent 8 /Filter /DCTDecode"
            ),
            jpeg,
        );
        images.push(Some((id, w, h)));
    }

    let heading = layout.heading.trim();
    let subheading = layout.subheading.trim();
    let mut kids = Vec::with_capacity(pages);
    for page in 0..pages {
        let mut ops: Vec<u8> = Vec::new();
        let mut xobjects = String::new();
        let first = page * per_page;
        for (i, cell) in cells.iter().enumerate().skip(first).take(per_page) {
            let k = i - first;
            let (col, row) = ((k % layout.columns) as f64, (k / layout.columns) as f64);
            let x = g.left + col * (g.cell_w + GAP);
            let cell_top = g.top - row * (g.cell_h + GAP);
            let box_bottom = cell_top - g.photo_h;
            match images[i] {
                Some((id, w, h)) => {
                    // Fitted, centred in its box.
                    let s = (g.cell_w / f64::from(w)).min(g.photo_h / f64::from(h));
                    let (dw, dh) = (f64::from(w) * s, f64::from(h) * s);
                    let dx = x + (g.cell_w - dw) / 2.0;
                    let dy = box_bottom + (g.photo_h - dh) / 2.0;
                    let _ = write!(xobjects, "/Im{id} {id} 0 R ");
                    ops.extend_from_slice(
                        format!(
                            "q {} 0 0 {} {} {} cm /Im{id} Do Q\n",
                            n(dw),
                            n(dh),
                            n(dx),
                            n(dy)
                        )
                        .as_bytes(),
                    );
                }
                // Not readable: a light gray box in its place.
                None => ops.extend_from_slice(
                    format!(
                        "q 0.9 g {} {} {} {} re f Q\n",
                        n(x),
                        n(box_bottom),
                        n(g.cell_w),
                        n(g.photo_h)
                    )
                    .as_bytes(),
                ),
            }
            if layout.names {
                let line = fonts.line(&mut pdf, NAME_FONT, false, &cell.name, NAME_SIZE, g.cell_w);
                let tx = x + (g.cell_w - line.width) / 2.0;
                let ty = box_bottom - NAME_ROOM + 3.5;
                text(&mut ops, &line, "0.25", tx, ty);
            }
        }
        // The heading and subheading, from the top margin down; a line's
        // baseline sits about four fifths of its size below its top.
        let wide = g.page_w - 2.0 * layout.margin;
        let mut top = g.page_h - layout.margin;
        if !heading.is_empty() {
            let line = fonts.line(
                &mut pdf,
                layout.heading_font,
                true,
                heading,
                HEADING_SIZE,
                wide,
            );
            text(
                &mut ops,
                &line,
                "0.1",
                layout.margin,
                top - HEADING_SIZE * 0.8,
            );
            top -= HEADING_ROOM;
        }
        if !subheading.is_empty() {
            let line = fonts.line(
                &mut pdf,
                layout.subheading_font,
                false,
                subheading,
                SUBHEADING_SIZE,
                wide,
            );
            text(
                &mut ops,
                &line,
                "0.35",
                layout.margin,
                top - SUBHEADING_SIZE * 0.8,
            );
        }
        if pages > 1 {
            let label = format!("{} / {pages}", page + 1);
            let line = fonts.line(&mut pdf, NAME_FONT, false, &label, NAME_SIZE, wide);
            let tx = (g.page_w - line.width) / 2.0;
            text(&mut ops, &line, "0.45", tx, layout.margin + 2.0);
        }
        let content = pdf.stream("", &ops);
        let page_obj = pdf.object(
            format!(
                "<< /Type /Page /Parent {tree} 0 R /MediaBox [0 0 {} {}] /Contents {content} 0 R \
                 /Resources << /Font {font_dict} 0 R \
                 /XObject << {xobjects}>> >> >>",
                n(g.page_w),
                n(g.page_h)
            )
            .as_bytes(),
        );
        kids.push(page_obj);
    }

    fonts.finish(&mut pdf, font_dict)?;
    let kids_list: String = kids.iter().map(|k| format!("{k} 0 R ")).collect();
    pdf.object_at(
        tree,
        format!(
            "<< /Type /Pages /Kids [{kids_list}] /Count {} >>",
            kids.len()
        )
        .as_bytes(),
    );
    pdf.object_at(
        catalog,
        format!("<< /Type /Catalog /Pages {tree} 0 R >>").as_bytes(),
    );
    let mut info = format!(
        "<< /Producer (photoRx {}) /Creator (photoRx)",
        env!("CARGO_PKG_VERSION")
    )
    .into_bytes();
    if !heading.is_empty() {
        info.extend_from_slice(b" /Title ");
        info.extend_from_slice(&font::text_string(heading));
    }
    info.extend_from_slice(b" >>");
    let info = pdf.object(&info);
    Ok(pdf.finish(catalog, info))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        Layout {
            paper: Paper::Letter,
            landscape: false,
            columns: 4,
            rows: 5,
            margin: 36.0,
            names: true,
            heading: "Trips, 6 December 2026".into(),
            subheading: String::new(),
            // One font throughout, so the test's reader has one map.
            heading_font: Font::Outfit,
            subheading_font: Font::Outfit,
        }
    }

    /// The text a sheet shows in its embedded font, line by line, read back
    /// through its ToUnicode map (which `layout()` keeps to one font).
    fn texts(pdf: &[u8]) -> Vec<String> {
        let s = String::from_utf8_lossy(pdf);
        let hex = |h: &str| -> Vec<u16> {
            (0..h.len() / 4)
                .filter_map(|i| u16::from_str_radix(&h[i * 4..i * 4 + 4], 16).ok())
                .collect()
        };
        let mut map = std::collections::HashMap::new();
        for l in s.lines() {
            if let Some((g, u)) = l.strip_prefix('<').and_then(|l| l.split_once("> <"))
                && let Some(u) = u.strip_suffix('>')
                && g.len() == 4
            {
                map.insert(hex(g)[0], String::from_utf16_lossy(&hex(u)));
            }
        }
        let mut out = Vec::new();
        let mut rest = &s[..];
        while let Some(at) = rest.find("Tf [") {
            let end = rest[at..].find("] TJ").unwrap() + at;
            let mut line = String::new();
            for part in rest[at + 4..end].split('<').skip(1) {
                let h = part.split('>').next().unwrap();
                for g in hex(h) {
                    line.push_str(map.get(&g).map_or("", |s| s.as_str()));
                }
            }
            out.push(line);
            rest = &rest[end..];
        }
        out
    }

    /// A small JPEG, as a thumbnail would be.
    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([200, 120, 40]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    }

    fn count(hay: &[u8], needle: &[u8]) -> usize {
        hay.windows(needle.len()).filter(|w| *w == needle).count()
    }

    #[test]
    fn a_jpeg_tells_its_size() {
        assert_eq!(jpeg_info(&jpeg(30, 20)), Some((30, 20, 3)));
        assert_eq!(jpeg_info(b"not a jpeg"), None);
    }

    #[test]
    fn photos_fill_pages_in_turn() {
        let cells: Vec<Cell> = (0..23)
            .map(|i| Cell {
                jpeg: (i != 5).then(|| jpeg(40, 30)),
                name: format!("DSCF{i:04}.JPG"),
            })
            .collect();
        let pdf = render(&layout(), &cells).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        // 4 x 5 a page: 23 photos take two.
        assert_eq!(count(&pdf, b"/Type /Page "), 2);
        assert_eq!(count(&pdf, b"/Count 2"), 1);
        // 22 pictures (one would not read: a gray box).
        assert_eq!(count(&pdf, b"/Subtype /Image"), 22);
        // One font, embedded once, for every line on both pages.
        assert_eq!(count(&pdf, b"/Subtype /Type0"), 1);
        assert_eq!(count(&pdf, b"/FontFile2"), 1);
        let t = texts(&pdf);
        let n = |s: &str| t.iter().filter(|l| *l == s).count();
        assert_eq!(n("Trips, 6 December 2026"), 2);
        assert_eq!(n("DSCF0022.JPG"), 1);
        assert_eq!(n("1 / 2"), 1);
    }

    #[test]
    fn the_cross_reference_table_points_at_each_object() {
        let cells = vec![Cell {
            jpeg: Some(jpeg(10, 10)),
            name: "a.jpg".into(),
        }];
        let l = Layout {
            heading: "a (1)".into(),
            heading_font: Font::Helvetica,
            ..layout()
        };
        let pdf = render(&l, &cells).unwrap();
        // Offsets count bytes, so they are checked on the bytes: a lossy
        // string would turn each binary byte into a 3-byte replacement.
        let at_xref = (0..pdf.len() - 6)
            .rev()
            .find(|&i| &pdf[i..i + 6] == b"\nxref\n")
            .unwrap()
            + 1;
        let table = String::from_utf8(pdf[at_xref..].to_vec()).unwrap();
        let entries: Vec<usize> = table
            .lines()
            .skip(3)
            .take_while(|l| l.ends_with(" n "))
            .map(|l| l[..10].parse().unwrap())
            .collect();
        assert!(!entries.is_empty());
        for (i, at) in entries.iter().enumerate() {
            let head = format!("{} 0 obj", i + 1);
            assert!(pdf[*at..].starts_with(head.as_bytes()), "object {}", i + 1);
        }
        let text = String::from_utf8_lossy(&pdf);
        // Helvetica's text is a string, with its parentheses escaped.
        assert!(text.contains("/Helvetica-Bold"));
        assert!(text.contains("(a \\(1\\)) Tj"));
    }

    #[test]
    fn long_names_are_cut_and_odd_letters_replaced() {
        let t = fit("a very long file name that cannot fit.jpg", NAME_SIZE, 60.0);
        assert!(width(&t, NAME_SIZE) <= 60.0);
        assert_eq!(*t.last().unwrap(), 0x85);
        assert_eq!(win_ansi("café 東京"), b"caf\xE9 ??".to_vec());
    }

    #[test]
    fn every_font_makes_a_sheet() {
        let cells = vec![Cell {
            jpeg: None,
            name: "IMG_0001.JPG".into(),
        }];
        for f in Font::ALL {
            let l = Layout {
                subheading: "Pennsylvania, April 2022".into(),
                heading_font: f,
                subheading_font: f,
                ..layout()
            };
            let pdf = render(&l, &cells).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            // Helvetica is the reader's own; the names are in Outfit.
            let embedded = if matches!(f, Font::Helvetica | Font::Outfit) {
                1
            } else {
                2
            };
            assert_eq!(count(&pdf, b"/Subtype /Type0"), embedded, "{f:?}");
        }
    }

    #[test]
    fn a_subheading_takes_its_room() {
        let one = layout().grid().unwrap();
        let two = Layout {
            subheading: "Pennsylvania".into(),
            ..layout()
        }
        .grid()
        .unwrap();
        let rows = 5.0;
        assert!((one.cell_h - two.cell_h - SUBHEADING_ROOM / rows).abs() < 1e-9);
    }

    #[test]
    fn too_many_cells_for_the_page_is_refused() {
        let l = Layout {
            columns: 30,
            ..layout()
        };
        assert!(l.grid().is_err());
        let g = layout().grid().unwrap();
        assert!(g.cell_w > 100.0 && g.photo_h > 100.0, "{g:?}");
    }
}
