//! Camera info in picture exports (D-87): a small EXIF block, written
//! fresh from what the header pass read (the camera, the lens, the capture
//! date and the exposure), put into an exported JPEG, PNG or TIFF.
//!
//! Fresh rather than copied: a camera's own EXIF holds maker notes whose
//! offsets point into the original file, and other values (the preview's
//! size, the orientation) that are wrong for the export. Writing only what
//! photoRx knows keeps the block small and always valid.
//!
//! Location goes in only when the Export sheet's "Include location" is on
//! (Phil, 2026-12-09; off by default, as phones do when sharing). The
//! same switch covers DNG exports and projects, in `api.rs`: a DNG made
//! from a raw carries the raw's own metadata (rx-raw) and a project the
//! original whole (D-57), so there the location is cleared out of them
//! when the switch is off, rather than left out here. WebP and AVIF go out
//! as before, as they do for keywords.
//!
//! The layout is TIFF's, as EXIF is: an **IFD** (image file directory) is
//! a count, then 12-byte entries (tag, type, count, then the value itself
//! when it fits in 4 bytes, or else where in the file it is), then the
//! offset of the next IFD. The camera fields sit in IFD0 (make, model),
//! the **EXIF IFD** (exposure, date, lens) and the **GPS IFD**, each found
//! from IFD0 by a pointer tag.
//!
//! Only the exported copy is changed, never a library file (SPEC 2).

use crate::edit::save::Format;
use crate::meta::{Gps, Meta};
use crate::xmp::Order;

// The tags written. IFD0:
const MAKE: u16 = 271;
const MODEL: u16 = 272;
const ORIENTATION: u16 = 274;
const SOFTWARE: u16 = 305;
const YCBCR_POSITIONING: u16 = 531;
const EXIF_IFD: u16 = 34665;
const GPS_IFD: u16 = 34853;
// The EXIF IFD:
const EXPOSURE_TIME: u16 = 33434;
const F_NUMBER: u16 = 33437;
const ISO: u16 = 34855;
const EXIF_VERSION: u16 = 36864;
const DATE_TIME_ORIGINAL: u16 = 36867;
const FOCAL_LENGTH: u16 = 37386;
const LENS_MODEL: u16 = 42036;
// What the EXIF standard requires of every block, so validators are content:
const COMPONENTS_CONFIGURATION: u16 = 37121;
const FLASHPIX_VERSION: u16 = 40960;
const COLOR_SPACE: u16 = 40961;
const PIXEL_X: u16 = 40962;
const PIXEL_Y: u16 = 40963;

/// The most a JPEG segment can hold, less its length and the `Exif` name.
const JPEG_MAX: usize = 65_535 - 2 - 6;

/// One tag's value, in the TIFF types EXIF uses.
enum Val {
    Byte(Vec<u8>),
    Ascii(String),
    Short(u16),
    Long(u32),
    /// Numerator and denominator pairs.
    Rational(Vec<(u32, u32)>),
    Undefined(Vec<u8>),
}

impl Val {
    fn kind(&self) -> u16 {
        match self {
            Val::Byte(_) => 1,
            Val::Ascii(_) => 2,
            Val::Short(_) => 3,
            Val::Long(_) => 4,
            Val::Rational(_) => 5,
            Val::Undefined(_) => 7,
        }
    }

    fn count(&self) -> u32 {
        (match self {
            Val::Byte(v) | Val::Undefined(v) => v.len(),
            Val::Ascii(s) => s.len() + 1, // with its NUL
            Val::Short(_) | Val::Long(_) => 1,
            Val::Rational(v) => v.len(),
        }) as u32
    }

    fn bytes(&self, o: &Order) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Val::Byte(v) | Val::Undefined(v) => out.extend_from_slice(v),
            Val::Ascii(s) => {
                out.extend_from_slice(s.as_bytes());
                out.push(0);
            }
            Val::Short(v) => o.put16(&mut out, *v),
            Val::Long(v) => o.put32(&mut out, *v),
            Val::Rational(v) => {
                for (n, d) in v {
                    o.put32(&mut out, *n);
                    o.put32(&mut out, *d);
                }
            }
        }
        out
    }
}

/// A tag and its value.
struct Entry(u16, Val);

/// Text fit for an ASCII tag: printable, no NUL inside.
fn ascii(s: &str) -> Option<Val> {
    let s: String = s
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .collect();
    let s = s.trim();
    (!s.is_empty()).then(|| Val::Ascii(s.to_string()))
}

/// A decimal as a fraction over `den` (an aperture of 2.8 is 28/10).
fn rational(v: f64, den: u32) -> Option<Val> {
    let n = (v * den as f64).round();
    (v.is_finite() && n > 0.0 && n < u32::MAX as f64).then(|| Val::Rational(vec![(n as u32, den)]))
}

/// The shutter as the header pass wrote it ("1/250", "2s", "0.5s") as the
/// fraction EXIF keeps.
fn exposure(s: &str) -> Option<Val> {
    let s = s.trim().trim_end_matches('s');
    if let Some((n, d)) = s.split_once('/') {
        let (n, d): (u32, u32) = (n.trim().parse().ok()?, d.trim().parse().ok()?);
        return (n > 0 && d > 0).then(|| Val::Rational(vec![(n, d)]));
    }
    rational(s.parse().ok()?, 1000)
}

/// IFD0's camera fields and the EXIF IFD's, from what the header pass read.
/// `size` is the exported picture's, when known.
fn camera(m: &Meta, format: Format, size: Option<(u32, u32)>) -> (Vec<Entry>, Vec<Entry>) {
    let mut ifd0 = Vec::new();
    let mut exif = Vec::new();
    if let Some(v) = m.make.as_deref().and_then(ascii) {
        ifd0.push(Entry(MAKE, v));
    }
    if let Some(v) = m.model.as_deref().and_then(ascii) {
        ifd0.push(Entry(MODEL, v));
    }
    if let Some(v) = m.shutter.as_deref().and_then(exposure) {
        exif.push(Entry(EXPOSURE_TIME, v));
    }
    if let Some(v) = m.aperture.and_then(|a| rational(a, 10)) {
        exif.push(Entry(F_NUMBER, v));
    }
    if let Some(iso) = m.iso.filter(|&i| i > 0) {
        exif.push(Entry(ISO, Val::Short(iso.min(u16::MAX as u32) as u16)));
    }
    // "2026-04-12 14:42:31" as EXIF writes it, "2026:04:12 14:42:31".
    if let Some(t) = m.taken_at.as_deref().filter(|t| t.len() == 19) {
        exif.push(Entry(
            DATE_TIME_ORIGINAL,
            Val::Ascii(t.replacen('-', ":", 2)),
        ));
    }
    if let Some(v) = m.focal_mm.and_then(|f| rational(f, 10)) {
        exif.push(Entry(FOCAL_LENGTH, v));
    }
    if let Some(v) = m.lens.as_deref().and_then(ascii) {
        exif.push(Entry(LENS_MODEL, v));
    }
    if !exif.is_empty() {
        exif.push(Entry(EXIF_VERSION, Val::Undefined(b"0232".to_vec())));
        exif.push(Entry(FLASHPIX_VERSION, Val::Undefined(b"0100".to_vec())));
        // Uncalibrated: the ICC profile the export carries says what its
        // colors are (sRGB or another), which every reader goes by.
        exif.push(Entry(COLOR_SPACE, Val::Short(0xFFFF)));
        if let Some((w, h)) = size {
            exif.push(Entry(PIXEL_X, Val::Long(w)));
            exif.push(Entry(PIXEL_Y, Val::Long(h)));
        }
        if format == Format::Jpeg {
            // Y, Cb, Cr, as every JPEG photoRx writes.
            exif.push(Entry(
                COMPONENTS_CONFIGURATION,
                Val::Undefined(vec![1, 2, 3, 0]),
            ));
            ifd0.push(Entry(YCBCR_POSITIONING, Val::Short(1)));
        }
    }
    (ifd0, exif)
}

/// The GPS IFD's entries.
fn location(g: &Gps) -> Vec<Entry> {
    let mut gps = vec![
        Entry(0, Val::Byte(vec![2, 3, 0, 0])), // GPSVersionID
        Entry(1, Val::Ascii((g.lat_ref as char).to_string())),
        Entry(2, Val::Rational(g.lat.to_vec())),
        Entry(3, Val::Ascii((g.lon_ref as char).to_string())),
        Entry(4, Val::Rational(g.lon.to_vec())),
    ];
    if let Some((below, alt)) = g.alt {
        gps.push(Entry(5, Val::Byte(vec![below])));
        gps.push(Entry(6, Val::Rational(vec![alt])));
    }
    gps
}

/// An IFD that starts `at` bytes into the file: its entries in tag order,
/// `next`, then the values too long to sit in an entry.
fn ifd(o: &Order, entries: &mut [Entry], at: u32, next: u32) -> Vec<u8> {
    entries.sort_by_key(|e| e.0);
    let head = 2 + 12 * entries.len() + 4;
    let mut out = Vec::new();
    let mut data = Vec::new();
    o.put16(&mut out, entries.len() as u16);
    for Entry(tag, val) in entries.iter() {
        let b = val.bytes(o);
        o.put16(&mut out, *tag);
        o.put16(&mut out, val.kind());
        o.put32(&mut out, val.count());
        if b.len() <= 4 {
            out.extend_from_slice(&b);
            out.resize(out.len() + 4 - b.len(), 0);
        } else {
            // Word-aligned, as TIFF asks of offsets.
            if (at as usize + head + data.len()) % 2 == 1 {
                data.push(0);
            }
            o.put32(&mut out, at + (head + data.len()) as u32);
            data.extend_from_slice(&b);
        }
    }
    o.put32(&mut out, next);
    out.extend_from_slice(&data);
    if out.len() % 2 == 1 {
        out.push(0);
    }
    out
}

/// The sub-IFDs (EXIF, and GPS if given) laid out from `at`, and the
/// pointer entries IFD0 needs to find them.
fn sub_ifds(
    o: &Order,
    mut exif: Vec<Entry>,
    gps: Option<Vec<Entry>>,
    at: u32,
) -> (Vec<u8>, Vec<Entry>) {
    let mut out = Vec::new();
    let mut pointers = Vec::new();
    if !exif.is_empty() {
        pointers.push(Entry(EXIF_IFD, Val::Long(at)));
        out = ifd(o, &mut exif, at, 0);
    }
    if let Some(mut gps) = gps {
        let gps_at = at + out.len() as u32;
        pointers.push(Entry(GPS_IFD, Val::Long(gps_at)));
        out.extend(ifd(o, &mut gps, gps_at, 0));
    }
    (out, pointers)
}

/// A whole EXIF block (a little-endian TIFF stream with no image), or
/// None when there is nothing to say. The pixels of an export are already
/// upright, so its orientation is 1.
fn block(m: &Meta, gps: Option<&Gps>, format: Format, size: Option<(u32, u32)>) -> Option<Vec<u8>> {
    let o = Order(true);
    let (mut ifd0, exif) = camera(m, format, size);
    if ifd0.is_empty() && exif.is_empty() && gps.is_none() {
        return None;
    }
    ifd0.push(Entry(ORIENTATION, Val::Short(1)));
    ifd0.push(Entry(SOFTWARE, Val::Ascii(software())));
    // IFD0's length does not depend on the pointers' values, so lay it out
    // once to learn where the sub-IFDs start, then for real.
    let n = ifd0.len() + usize::from(!exif.is_empty()) + usize::from(gps.is_some());
    let mut sizing: Vec<Entry> = ifd0.iter().map(|e| Entry(e.0, clone_val(&e.1))).collect();
    sizing.extend((0..n - ifd0.len()).map(|i| Entry(EXIF_IFD + i as u16, Val::Long(0))));
    let ifd0_len = ifd(&o, &mut sizing, 8, 0).len() as u32;
    let (subs, pointers) = sub_ifds(&o, exif, gps.map(location), 8 + ifd0_len);
    ifd0.extend(pointers);
    let mut out = b"II*\0".to_vec();
    o.put32(&mut out, 8);
    out.extend(ifd(&o, &mut ifd0, 8, 0));
    debug_assert_eq!(out.len() as u32, 8 + ifd0_len);
    out.extend(subs);
    Some(out)
}

fn clone_val(v: &Val) -> Val {
    match v {
        Val::Byte(b) => Val::Byte(b.clone()),
        Val::Ascii(s) => Val::Ascii(s.clone()),
        Val::Short(x) => Val::Short(*x),
        Val::Long(x) => Val::Long(*x),
        Val::Rational(r) => Val::Rational(r.clone()),
        Val::Undefined(b) => Val::Undefined(b.clone()),
    }
}

fn software() -> String {
    format!("photoRx {}", env!("CARGO_PKG_VERSION"))
}

/// The exported file with the camera's fields in it, and the location when
/// `gps` is given; a format that cannot carry them, a file not laid out as
/// expected, or nothing to say, and it comes back as it was. The export
/// matters more than its metadata.
pub fn embed(bytes: Vec<u8>, format: Format, m: &Meta, gps: Option<&Gps>) -> Vec<u8> {
    let out = match format {
        Format::Jpeg => {
            let size = turbojpeg::read_header(&bytes)
                .ok()
                .map(|h| (h.width as u32, h.height as u32));
            block(m, gps, format, size).and_then(|b| into_jpeg(&bytes, &b))
        }
        Format::Png => {
            // The header chunk's width and height, right after its type.
            let be = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
            let size = be(16).zip(be(20));
            block(m, gps, format, size).and_then(|b| into_png(&bytes, &b))
        }
        Format::Tiff => into_tiff(&bytes, m, gps, false),
        // A DNG from a raw carries the raw's own EXIF (rx-raw); one made
        // from anything else gets ours, as a TIFF does.
        Format::Dng => into_tiff(&bytes, m, gps, true),
        Format::Webp | Format::Avif | Format::Phrx => None,
    };
    out.unwrap_or(bytes)
}

/// An APP1 segment named `Exif`, after the start marker and a JFIF APP0 if
/// there is one (any XMP segment already there then follows it).
fn into_jpeg(b: &[u8], block: &[u8]) -> Option<Vec<u8>> {
    if !b.starts_with(&[0xFF, 0xD8]) || block.len() > JPEG_MAX {
        return None;
    }
    let mut at = 2;
    if b.get(2..4) == Some(&[0xFF, 0xE0]) {
        let len = u16::from_be_bytes([*b.get(4)?, *b.get(5)?]) as usize;
        at = 4 + len;
        if at > b.len() {
            return None;
        }
    }
    let len = (2 + 6 + block.len()) as u16;
    let mut out = Vec::with_capacity(b.len() + len as usize + 2);
    out.extend_from_slice(&b[..at]);
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(block);
    out.extend_from_slice(&b[at..]);
    Some(out)
}

/// An `eXIf` chunk (PNG 1.5's place for EXIF), right after the header.
fn into_png(b: &[u8], block: &[u8]) -> Option<Vec<u8>> {
    const SIG: &[u8] = b"\x89PNG\r\n\x1a\n";
    if !b.starts_with(SIG) || b.get(12..16) != Some(b"IHDR") {
        return None;
    }
    let at = SIG.len() + 25;
    if at > b.len() {
        return None;
    }
    let mut chunk = b"eXIf".to_vec();
    chunk.extend_from_slice(block);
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

/// A TIFF keeps EXIF in its own first IFD. As `xmp.rs` does for its
/// packet: the sub-IFDs and a new copy of IFD0 (its entries plus ours) are
/// appended and the header pointed at it, so no offset in the file moves.
/// The file's own make, model, software and orientation stay if it has
/// them; the EXIF and GPS pointers are always ours.
fn into_tiff(b: &[u8], m: &Meta, gps: Option<&Gps>, only_if_bare: bool) -> Option<Vec<u8>> {
    let o = match b.get(..4)? {
        b"II*\0" => Order(true),
        b"MM\0*" => Order(false),
        _ => return None, // not TIFF, or BigTIFF
    };
    let first = o.u32(b, 4)? as usize;
    let n = o.u16(b, first)? as usize;
    let old: Vec<&[u8]> = (0..n)
        .map(|i| b.get(first + 2 + i * 12..first + 14 + i * 12))
        .collect::<Option<_>>()?;
    let next = o.u32(b, first + 2 + n * 12)?;
    let has = |tag: u16| old.iter().any(|e| o.u16(e, 0) == Some(tag));
    // A DNG from a raw names its camera (rx-raw copies the raw's EXIF);
    // one from anything else has no make, and only an empty EXIF IFD that
    // the DNG writer leaves, which ours replaces.
    if only_if_bare && has(MAKE) {
        return None;
    }

    let (camera0, exif) = camera(m, Format::Tiff, None);
    if camera0.is_empty() && exif.is_empty() && gps.is_none() {
        return None;
    }
    let mut out = b.to_vec();
    if out.len() % 2 == 1 {
        out.push(0);
    }
    let (subs, pointers) = sub_ifds(&o, exif, gps.map(location), u32::try_from(out.len()).ok()?);
    out.extend(subs);

    // Ours that the file lacks, their long values placed before the IFD.
    let mut ours: Vec<Entry> = camera0.into_iter().filter(|e| !has(e.0)).collect();
    if !has(ORIENTATION) {
        ours.push(Entry(ORIENTATION, Val::Short(1)));
    }
    if !has(SOFTWARE) {
        ours.push(Entry(SOFTWARE, Val::Ascii(software())));
    }
    ours.extend(pointers);
    let mut raw: Vec<Vec<u8>> = old
        .iter()
        .filter(|e| !matches!(o.u16(e, 0), Some(EXIF_IFD | GPS_IFD)))
        .map(|e| e.to_vec())
        .collect();
    for Entry(tag, val) in &ours {
        let bytes = val.bytes(&o);
        let mut e = Vec::with_capacity(12);
        o.put16(&mut e, *tag);
        o.put16(&mut e, val.kind());
        o.put32(&mut e, val.count());
        if bytes.len() <= 4 {
            e.extend_from_slice(&bytes);
            e.resize(12, 0);
        } else {
            if out.len() % 2 == 1 {
                out.push(0);
            }
            o.put32(&mut e, u32::try_from(out.len()).ok()?);
            out.extend_from_slice(&bytes);
        }
        raw.push(e);
    }
    raw.sort_by_key(|e| o.u16(e, 0).unwrap_or(0));
    if out.len() % 2 == 1 {
        out.push(0);
    }
    let new_first = u32::try_from(out.len()).ok()?;
    o.put16(&mut out, raw.len() as u16);
    for e in &raw {
        out.extend_from_slice(e);
    }
    o.put32(&mut out, next);
    let at: [u8; 4] = if o.0 {
        new_first.to_le_bytes()
    } else {
        new_first.to_be_bytes()
    };
    out[4..8].copy_from_slice(&at);
    u32::try_from(out.len()).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use exif::{In, Reader, Tag};

    fn x100v() -> Meta {
        Meta {
            taken_at: Some("2026-04-12 14:42:31".into()),
            make: Some("FUJIFILM".into()),
            model: Some("X100V".into()),
            lens: Some("XF23mmF2".into()),
            iso: Some(320),
            aperture: Some(2.8),
            shutter: Some("1/250".into()),
            focal_mm: Some(23.0),
            ..Meta::default()
        }
    }

    fn where_() -> Gps {
        Gps {
            lat_ref: b'N',
            lat: [(38, 1), (53, 1), (2340, 100)],
            lon_ref: b'W',
            lon: [(77, 1), (2, 1), (1230, 100)],
            alt: Some((0, (125, 10))),
        }
    }

    fn text(e: &exif::Exif, tag: Tag) -> String {
        e.get_field(tag, In::PRIMARY)
            .map(|f| f.display_value().to_string())
            .unwrap_or_default()
    }

    /// Read back with the `exif` crate, as photoRx's own header pass does.
    fn check(e: &exif::Exif, with_gps: bool) {
        assert_eq!(text(e, Tag::Make), "\"FUJIFILM\"");
        assert_eq!(text(e, Tag::Model), "\"X100V\"");
        assert_eq!(text(e, Tag::LensModel), "\"XF23mmF2\"");
        assert_eq!(text(e, Tag::DateTimeOriginal), "2026-04-12 14:42:31");
        assert_eq!(text(e, Tag::ExposureTime), "1/250");
        assert_eq!(text(e, Tag::FNumber), "2.8");
        assert_eq!(text(e, Tag::PhotographicSensitivity), "320");
        assert_eq!(text(e, Tag::FocalLength), "23");
        assert_eq!(
            text(e, Tag::Orientation),
            "row 0 at top and column 0 at left"
        );
        assert_eq!(
            e.get_field(Tag::GPSLatitude, In::PRIMARY).is_some(),
            with_gps
        );
        if with_gps {
            assert_eq!(text(e, Tag::GPSLatitudeRef), "N");
            assert_eq!(text(e, Tag::GPSLongitudeRef), "W");
        }
    }

    fn rgb() -> image::RgbImage {
        image::RgbImage::from_fn(8, 6, |x, y| image::Rgb([x as u8 * 30, y as u8 * 40, 90]))
    }

    /// A JPEG the way photoRx makes them (turbojpeg; the `image` crate here
    /// has no JPEG encoder).
    fn jpeg() -> Vec<u8> {
        turbojpeg::compress_image(&rgb(), 90, turbojpeg::Subsamp::Sub2x2)
            .unwrap()
            .to_vec()
    }

    fn encoded(format: image::ImageFormat) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        rgb().write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_jpeg_carries_the_camera_and_location_only_when_asked() {
        let jpeg = jpeg();
        for gps in [None, Some(where_())] {
            let out = embed(jpeg.clone(), Format::Jpeg, &x100v(), gps.as_ref());
            let e = Reader::new()
                .read_from_container(&mut std::io::Cursor::new(&out))
                .unwrap();
            check(&e, gps.is_some());
            // Still a JPEG that reads as the same size.
            let h = turbojpeg::read_header(&out).unwrap();
            assert_eq!((h.width, h.height), (8, 6));
        }
    }

    #[test]
    fn a_png_carries_the_camera_in_exif_chunk() {
        let png = encoded(image::ImageFormat::Png);
        let out = embed(png, Format::Png, &x100v(), Some(&where_()));
        let e = Reader::new()
            .read_from_container(&mut std::io::Cursor::new(&out))
            .unwrap();
        check(&e, true);
        assert!(image::load_from_memory(&out).is_ok());
    }

    #[test]
    fn a_tiff_keeps_its_pixels_and_gains_the_camera() {
        let tiff = encoded(image::ImageFormat::Tiff);
        let out = embed(tiff, Format::Tiff, &x100v(), None);
        let e = Reader::new().read_raw(out.clone()).unwrap();
        check(&e, false);
        let img = image::load_from_memory(&out).unwrap().to_rgb8();
        assert_eq!(img, rgb());
    }

    #[test]
    fn nothing_known_changes_nothing() {
        let jpeg = jpeg();
        assert_eq!(
            embed(jpeg.clone(), Format::Jpeg, &Meta::default(), None),
            jpeg
        );
        // Formats that do not carry it yet, projects (the original's own),
        // and anything that is not the format it says.
        for f in [Format::Webp, Format::Avif, Format::Dng, Format::Phrx] {
            assert_eq!(embed(jpeg.clone(), f, &x100v(), Some(&where_())), jpeg);
        }
    }

    #[test]
    fn shutter_speeds_read_as_fractions() {
        let r = |s: &str| match exposure(s) {
            Some(Val::Rational(v)) => v[0],
            _ => (0, 0),
        };
        assert_eq!(r("1/250"), (1, 250));
        assert_eq!(r("2s"), (2000, 1000));
        assert_eq!(r("0.5s"), (500, 1000));
        assert!(exposure("fast").is_none());
    }
}
