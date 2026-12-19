//! EXIF for the header pass (SPEC 3.4, step 2): date, camera, lens,
//! exposure and dimensions, read from the start of each file only.
//!
//! Where each format keeps its EXIF:
//! - JPEG: an APP1 block near the start of the file.
//! - RAF: inside the embedded JPEG (whose offset the RAF header gives).
//! - CR2 and TIFF: the file is itself a TIFF, so its tags are the EXIF.
//! - PNG, WebP, BMP: rarely any; we take the dimensions from the header.
//!
//! Everything is best effort: a field we cannot read is None, never an error.

use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;

use exif::{Exif, In, Tag, Value};
use serde::Serialize;

use crate::media;

/// How much of a file the EXIF reader looks at. EXIF blocks are limited to
/// 64 KB in JPEG; CR2 keeps all its tags before the preview (about 95 KB
/// in on a 6D). 256 KB covers both with room to spare.
const HEAD: u64 = 256 * 1024;

/// What the header pass learns about a photo. Field names match the
/// database columns and the JSON the GUI gets.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Meta {
    /// When the shutter fired, camera local time, "YYYY-MM-DD HH:MM:SS".
    /// Sorts correctly as text.
    pub taken_at: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    /// f-number, e.g. 2.8.
    pub aperture: Option<f64>,
    /// Exposure time as people write it: "1/250", "2s".
    pub shutter: Option<String>,
    pub focal_mm: Option<f64>,
    /// As stored, before the orientation is applied.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// EXIF orientation, 1 to 8 (1 = as stored).
    pub orientation: Option<u32>,
    /// The frame's number in a continuous burst (1 for the first), as the
    /// camera counted (D-46). Only Fujifilm's maker note for now.
    pub seq: Option<u32>,
}

/// Read what we can about the photo at `path`.
pub fn read(path: &Path, kind: &str) -> Meta {
    let exif = match kind {
        "jpeg" => head(path).ok().and_then(from_container),
        "raf" => media::raf_preview_prefix(path, HEAD)
            .ok()
            .and_then(from_container),
        "cr2" | "dng" | "tiff" => head(path)
            .ok()
            .and_then(|b| exif::Reader::new().read_raw(b).ok()),
        // A glitchRx project: the original inside holds the EXIF (its
        // location removed by glitchRx) and the photo's dimensions.
        // Photoshop keeps EXIF as a resource, in TIFF form.
        "psd" => crate::psd::info(path)
            .ok()
            .and_then(|i| i.exif)
            .and_then(|b| exif::Reader::new().read_raw(b).ok()),
        // AVIF is HEIF-based: its EXIF item is found the HEIF way.
        "avif" => head(path).ok().and_then(from_container),
        // A project, glitchRx's, photoRx's or scanRx's: the original
        // inside, which for photoRx may be a RAF and for scanRx is the
        // frame's positive (a TIFF).
        "glrx" | "phrx" | "snrx" => match crate::glrx::original_head(path, HEAD) {
            Ok(("jpeg", b)) => {
                let exif = from_container(b.clone());
                let mut m = exif.as_ref().map(from_exif).unwrap_or_default();
                if let Ok(h) = turbojpeg::read_header(&b) {
                    m.width = Some(h.width as u32);
                    m.height = Some(h.height as u32);
                }
                return m;
            }
            Ok(("tiff", b)) => exif::Reader::new().read_raw(b).ok(),
            // TIFF-based raws: the EXIF, but not the size, which is a
            // preview's or nothing.
            Ok(("cr2" | "dng", b)) => {
                let exif = exif::Reader::new().read_raw(b).ok();
                let mut m = exif.as_ref().map(from_exif).unwrap_or_default();
                m.width = None;
                m.height = None;
                return m;
            }
            // Its EXIF is in its JPEG; the JPEG's size is not the photo's,
            // so the dimensions stay blank, as for a RAF.
            Ok(("raf", b)) => {
                let exif =
                    crate::media::raf_jpeg_start(&b).and_then(|j| from_container(j.to_vec()));
                let mut m = exif.as_ref().map(from_exif).unwrap_or_default();
                m.width = None;
                m.height = None;
                return m;
            }
            _ => None,
        },
        _ => None,
    };
    let mut meta = exif.as_ref().map(from_exif).unwrap_or_default();
    if kind == "dng" {
        // A DNG's first image is usually a small preview, and its tags
        // give that size; the raw's own is read when an edit needs it.
        meta.width = None;
        meta.height = None;
    }
    if kind == "raf" {
        // A RAF's EXIF lives in its preview JPEG, so the dimensions it gives
        // are the preview's (4416x2944 on an X100V), not the photo's. Blank
        // beats wrong; the RAF header's own dimensions come later.
        meta.width = None;
        meta.height = None;
    }
    // No dimensions from EXIF (or no EXIF): ask the decoder, which reads
    // just the header.
    if (meta.width.is_none() || meta.height.is_none())
        && let Some((w, h)) = dimensions(path, kind)
    {
        meta.width = Some(w);
        meta.height = Some(h);
    }
    meta
}

/// Where a photo was taken, as its EXIF GPS block gives it: the values
/// kept as the camera wrote them (degrees, minutes and seconds as
/// fractions), so an export carries them unchanged (D-87). Only read when
/// an export asks for location; the index never stores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gps {
    /// `N` or `S`.
    pub lat_ref: u8,
    pub lat: [(u32, u32); 3],
    /// `E` or `W`.
    pub lon_ref: u8,
    pub lon: [(u32, u32); 3],
    /// Metres, and whether below sea level (1) or above (0), if known.
    pub alt: Option<(u8, (u32, u32))>,
}

/// The photo's location, if its EXIF has one (D-87). Read from the same
/// place `read` finds the EXIF, a project's original included.
pub fn gps(path: &Path, kind: &str) -> Option<Gps> {
    let e = exif_of(path, kind)?;
    let field = |tag| e.get_field(tag, In::PRIMARY).map(|f| &f.value);
    let three = |tag| match field(tag) {
        Some(Value::Rational(v)) if v.len() >= 3 && v.iter().all(|r| r.denom != 0) => Some([
            (v[0].num, v[0].denom),
            (v[1].num, v[1].denom),
            (v[2].num, v[2].denom),
        ]),
        _ => None,
    };
    let letter = |tag, ok: &[u8]| match field(tag) {
        Some(Value::Ascii(v)) => v.first()?.first().copied().filter(|c| ok.contains(c)),
        _ => None,
    };
    let alt = match field(Tag::GPSAltitude) {
        Some(Value::Rational(v)) if !v.is_empty() && v[0].denom != 0 => {
            let below = match field(Tag::GPSAltitudeRef) {
                Some(Value::Byte(b)) => b.first().copied().unwrap_or(0).min(1),
                _ => 0,
            };
            Some((below, (v[0].num, v[0].denom)))
        }
        _ => None,
    };
    Some(Gps {
        lat_ref: letter(Tag::GPSLatitudeRef, b"NS")?,
        lat: three(Tag::GPSLatitude)?,
        lon_ref: letter(Tag::GPSLongitudeRef, b"EW")?,
        lon: three(Tag::GPSLongitude)?,
        alt,
    })
}

/// The EXIF of the photo at `path`, wherever its kind keeps it: as `read`
/// looks for it, without the sizes.
fn exif_of(path: &Path, kind: &str) -> Option<Exif> {
    match kind {
        "jpeg" | "avif" => head(path).ok().and_then(from_container),
        "raf" => media::raf_preview_prefix(path, HEAD)
            .ok()
            .and_then(from_container),
        "cr2" | "dng" | "tiff" => head(path)
            .ok()
            .and_then(|b| exif::Reader::new().read_raw(b).ok()),
        "psd" => crate::psd::info(path)
            .ok()
            .and_then(|i| i.exif)
            .and_then(|b| exif::Reader::new().read_raw(b).ok()),
        "glrx" | "phrx" | "snrx" => match crate::glrx::original_head(path, HEAD).ok()? {
            ("jpeg", b) => from_container(b),
            ("tiff" | "cr2" | "dng", b) => exif::Reader::new().read_raw(b).ok(),
            ("raf", b) => crate::media::raf_jpeg_start(&b).and_then(|j| from_container(j.to_vec())),
            _ => None,
        },
        _ => None,
    }
}

fn head(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    File::open(path)?.take(HEAD).read_to_end(&mut buf)?;
    Ok(buf)
}

fn from_container(bytes: Vec<u8>) -> Option<Exif> {
    exif::Reader::new()
        .read_from_container(&mut Cursor::new(bytes))
        .ok()
}

fn from_exif(e: &Exif) -> Meta {
    let field = |tag| e.get_field(tag, In::PRIMARY);
    let uint = |tag| field(tag).and_then(|f| f.value.get_uint(0));
    let ratio = |tag| match field(tag).map(|f| &f.value) {
        Some(Value::Rational(v)) if !v.is_empty() && v[0].denom != 0 => Some(v[0].to_f64()),
        _ => None,
    };
    let text = |tag| match field(tag).map(|f| &f.value) {
        Some(Value::Ascii(v)) if !v.is_empty() => {
            let s = String::from_utf8_lossy(&v[0]);
            let s = s.trim_matches(|c: char| c == '\0' || c.is_whitespace());
            (!s.is_empty()).then(|| s.to_string())
        }
        _ => None,
    };
    let taken_at = [Tag::DateTimeOriginal, Tag::DateTimeDigitized, Tag::DateTime]
        .into_iter()
        .find_map(|tag| match field(tag).map(|f| &f.value) {
            Some(Value::Ascii(v)) if !v.is_empty() => exif::DateTime::from_ascii(&v[0]).ok(),
            _ => None,
        })
        .map(|d| {
            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                d.year, d.month, d.day, d.hour, d.minute, d.second
            )
        });
    // Canon writes the make in the model too ("Canon EOS 6D"); keep both
    // as written and let the GUI decide what to show.
    Meta {
        taken_at,
        make: text(Tag::Make),
        model: text(Tag::Model),
        lens: text(Tag::LensModel),
        iso: uint(Tag::PhotographicSensitivity),
        aperture: ratio(Tag::FNumber),
        shutter: ratio(Tag::ExposureTime).map(shutter_text),
        focal_mm: ratio(Tag::FocalLength),
        width: uint(Tag::PixelXDimension).or_else(|| uint(Tag::ImageWidth)),
        height: uint(Tag::PixelYDimension).or_else(|| uint(Tag::ImageLength)),
        orientation: uint(Tag::Orientation),
        seq: match field(Tag::MakerNote).map(|f| &f.value) {
            Some(Value::Undefined(b, _)) => fuji_sequence(b),
            _ => None,
        },
    }
}

/// SequenceNumber (tag 0x1101) from a Fujifilm maker note: the frame's
/// number in a continuous burst, 1 for the first and for every single
/// press. The note is its own little IFD: "FUJIFILM", then the IFD's
/// offset (always little-endian, counted from the note's start), then
/// 12-byte entries of tag, type, count and value. A 16-bit value sits in
/// the entry itself. Anything malformed is simply no answer.
fn fuji_sequence(note: &[u8]) -> Option<u32> {
    if !note.starts_with(b"FUJIFILM") {
        return None;
    }
    let u16_at = |i: usize| note.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |i: usize| {
        note.get(i..i + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let ifd = u32_at(8)? as usize;
    let count = u16_at(ifd)? as usize;
    (0..count.min(512)).find_map(|n| {
        let e = ifd + 2 + n * 12;
        // Type 3 is SHORT: one value, in the entry's first two value bytes.
        (u16_at(e)? == 0x1101 && u16_at(e + 2)? == 3)
            .then(|| u16_at(e + 8))
            .flatten()
            .map(u32::from)
            .filter(|&s| s > 0)
    })
}

/// 0.004 -> "1/250", 0.5 -> "1/2", 2.0 -> "2s", 1.3 -> "1.3s".
fn shutter_text(secs: f64) -> String {
    if secs <= 0.0 {
        String::new()
    } else if secs < 1.0 {
        format!("1/{}", (1.0 / secs).round() as u64)
    } else if secs.fract() == 0.0 {
        format!("{secs}s")
    } else {
        format!("{secs:.1}s")
    }
}

/// Width and height from the image header, without decoding pixels.
fn dimensions(path: &Path, kind: &str) -> Option<(u32, u32)> {
    match kind {
        "jpeg" => {
            let bytes = head(path).ok()?;
            let h = turbojpeg::read_header(&bytes).ok()?;
            Some((h.width as u32, h.height as u32))
        }
        "raf" | "cr2" | "dng" => None, // the preview's size is not the photo's
        "glrx" | "phrx" => None,       // a zip: read above, from the original inside
        // scanRx writes the positive's TIFF directory after its pixels, so
        // the start read above has no size; it is read from the entry.
        "snrx" => crate::glrx::original_dimensions(path).ok(),
        "psd" => crate::psd::info(path).ok().map(|i| (i.width, i.height)),
        _ => image::ImageReader::open(path)
            .ok()?
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fujifilm_burst_frame() {
        // "FUJIFILM", IFD at 12, two entries: a version, then 0x1101 = 3.
        let mut note = b"FUJIFILM".to_vec();
        note.extend_from_slice(&12u32.to_le_bytes());
        note.extend_from_slice(&2u16.to_le_bytes());
        for (tag, kind, value) in [(0x0000u16, 7u16, 0x3031_3330u32), (0x1101, 3, 3)] {
            note.extend_from_slice(&tag.to_le_bytes());
            note.extend_from_slice(&kind.to_le_bytes());
            note.extend_from_slice(&1u32.to_le_bytes());
            note.extend_from_slice(&value.to_le_bytes());
        }
        assert_eq!(fuji_sequence(&note), Some(3));
        assert_eq!(fuji_sequence(b"Canon"), None);
        assert_eq!(fuji_sequence(&note[..20]), None); // cut short
    }

    use super::*;

    #[test]
    fn shutter_speeds() {
        assert_eq!(shutter_text(1.0 / 250.0), "1/250");
        assert_eq!(shutter_text(0.5), "1/2");
        assert_eq!(shutter_text(2.0), "2s");
        assert_eq!(shutter_text(1.3), "1.3s");
    }

    #[test]
    fn plain_jpeg_gets_dimensions_without_exif() {
        let img = image::RgbImage::from_fn(40, 30, |_, _| image::Rgb([1, 2, 3]));
        let jpeg = turbojpeg::compress_image(&img, 80, turbojpeg::Subsamp::Sub2x2).unwrap();
        let dir = std::env::temp_dir().join(format!("photorx-meta-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.jpg");
        std::fs::write(&p, &jpeg[..]).unwrap();
        let m = read(&p, "jpeg");
        assert_eq!(
            (m.width, m.height, m.taken_at.as_deref()),
            (Some(40), Some(30), None)
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
