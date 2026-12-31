//! Writing a PDF by hand: its objects, and a book of pages with one picture each,
//! which every PDF photoRx makes of photos and layouts is. The contact sheet
//! (`sheet`) writes its own pages with the same `Pdf`.

use std::fmt::Write as _;

/// The PDF being written: objects in order, and where each starts.
pub struct Pdf {
    out: Vec<u8>,
    offsets: Vec<usize>,
}

impl Pdf {
    pub fn new() -> Pdf {
        // The comment's high bytes tell file tools the file is binary.
        Pdf {
            out: b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec(),
            offsets: Vec::new(),
        }
    }

    /// Add an object; returns its number.
    pub fn object(&mut self, body: &[u8]) -> usize {
        self.offsets.push(self.out.len());
        let id = self.offsets.len();
        self.out
            .extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
        id
    }

    /// Add a stream object: `dict` (without its Length) and the bytes.
    pub fn stream(&mut self, dict: &str, data: &[u8]) -> usize {
        let mut body = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
        body.extend_from_slice(data);
        body.extend_from_slice(b"\nendstream");
        self.object(&body)
    }

    /// Put an object at a number reserved earlier (the page tree, which
    /// names its pages, written once they are known).
    pub fn object_at(&mut self, id: usize, body: &[u8]) {
        self.offsets[id - 1] = self.out.len();
        self.out
            .extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        self.out.extend_from_slice(body);
        self.out.extend_from_slice(b"\nendobj\n");
    }

    /// Reserve a number for an object written later.
    pub fn reserve(&mut self) -> usize {
        self.offsets.push(0);
        self.offsets.len()
    }

    /// The cross-reference table and trailer; the file is done.
    pub fn finish(mut self, root: usize, info: usize) -> Vec<u8> {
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

/// What wrote the file, and more about it (`/Title (...)`): the info object.
pub fn info(pdf: &mut Pdf, more: &[u8]) -> usize {
    let mut body = format!(
        "<< /Producer (photoRx {}) /Creator (photoRx)",
        env!("CARGO_PKG_VERSION")
    )
    .into_bytes();
    body.extend_from_slice(more);
    body.extend_from_slice(b" >>");
    pdf.object(&body)
}

/// A page of a book: a JPEG in sRGB, and where it lies. All in points, 72 to the
/// inch, from the page's bottom left.
pub struct Leaf {
    pub jpeg: Vec<u8>,
    /// The JPEG's size in pixels.
    pub px: (u32, u32),
    pub page: (f64, f64),
    /// The picture's place: x, y, width, height.
    pub at: [f64; 4],
    /// With bleed, how far in from the edge that ends and the cut is, which print
    /// shops look for.
    pub cut: Option<(f64, f64)>,
}

/// A PDF of these pages, in this order.
pub fn book(leaves: &[Leaf]) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let catalog = pdf.reserve();
    let tree = pdf.reserve();
    let mut kids = String::new();
    for Leaf {
        jpeg,
        px: (pw, ph),
        page: (w, h),
        at: [x, y, iw, ih],
        cut,
    } in leaves
    {
        let img = pdf.stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {pw} /Height {ph} /ColorSpace /DeviceRGB \
                 /BitsPerComponent 8 /Filter /DCTDecode"
            ),
            jpeg,
        );
        let ops = format!("q {iw:.2} 0 0 {ih:.2} {x:.2} {y:.2} cm /Im0 Do Q");
        let draw = pdf.stream("", ops.as_bytes());
        let inset = |by: f64| format!("[{by:.2} {by:.2} {:.2} {:.2}]", w - by, h - by);
        let boxes = cut.map_or(String::new(), |(bleed, trim)| {
            format!(" /BleedBox {} /TrimBox {}", inset(bleed), inset(trim))
        });
        let leaf = pdf.object(
            format!(
                "<< /Type /Page /Parent {tree} 0 R /MediaBox [0 0 {w:.2} {h:.2}]{boxes} \
                 /Resources << /XObject << /Im0 {img} 0 R >> >> /Contents {draw} 0 R >>"
            )
            .as_bytes(),
        );
        let _ = write!(kids, "{leaf} 0 R ");
    }
    pdf.object_at(
        tree,
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", leaves.len()).as_bytes(),
    );
    pdf.object_at(
        catalog,
        format!("<< /Type /Catalog /Pages {tree} 0 R >>").as_bytes(),
    );
    let info = info(&mut pdf, b"");
    pdf.finish(catalog, info)
}

/// The paper a photo is a page on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paper {
    /// Its short and long side; none: the page is as large as the photo.
    pub size: Option<(f64, f64)>,
    /// Lying down, standing, or as the photo is.
    pub landscape: Option<bool>,
}

/// Dots to the inch: the most a photo has on paper, and what one with no paper has.
const DPI: f64 = 300.0;

impl Paper {
    /// The page for a photo of `w` by `h` pixels, the photo's place on it, and how
    /// much smaller it can be made (1: not at all).
    pub fn place(&self, w: u32, h: u32) -> ((f64, f64), [f64; 4], f64) {
        let (w, h) = (f64::from(w), f64::from(h));
        let Some((short, long)) = self.size else {
            let page = (w * 72.0 / DPI, h * 72.0 / DPI);
            return (page, [0.0, 0.0, page.0, page.1], 1.0);
        };
        let page = if self.landscape.unwrap_or(w > h) {
            (long, short)
        } else {
            (short, long)
        };
        let k = (page.0 / w).min(page.1 / h);
        let (iw, ih) = (w * k, h * k);
        let at = [(page.0 - iw) / 2.0, (page.1 - ih) / 2.0, iw, ih];
        (page, at, (iw / 72.0 * DPI / w).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_is_its_own_page_or_whole_on_paper() {
        let own = Paper {
            size: None,
            landscape: None,
        };
        assert_eq!(
            own.place(3000, 1500),
            ((720.0, 360.0), [0.0, 0.0, 720.0, 360.0], 1.0)
        );
        let letter = Paper {
            size: Some((612.0, 792.0)),
            landscape: None,
        };
        // Lying down with the photo, as wide as the paper.
        let (page, at, k) = letter.place(6600, 3300);
        assert_eq!((page, at), ((792.0, 612.0), [0.0, 108.0, 792.0, 396.0]));
        assert_eq!(k, 0.5);
        // Standing whatever the photo is, and never made larger than its pixels.
        let standing = Paper {
            landscape: Some(false),
            ..letter
        };
        let (page, at, k) = standing.place(600, 300);
        assert_eq!((page, at), ((612.0, 792.0), [0.0, 243.0, 612.0, 306.0]));
        assert_eq!(k, 1.0);
    }
}
