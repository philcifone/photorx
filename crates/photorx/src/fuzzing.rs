//! What the fuzz targets (`fuzz/`) call: each function runs a group of file
//! readers on any bytes. Built only by cargo-fuzz.
//!
//! The readers take a path, so the bytes go to a file kept in memory
//! (`/dev/shm`), one per process: about ten microseconds, and the readers
//! run exactly as they do on a library.

use std::io::Write;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, ImageReader, Rgb, RgbImage};
use std::io::Cursor;

use crate::db::Described;
use crate::edit::{phrx::Phrx, save::Format};
use crate::{exif_out, glrx, keywords, media, meta, psd, xmp};

/// Pictures up to this many pixels are decoded: bigger ones are allowed,
/// but at a second each they would leave the fuzzer little to do.
const SMALL: usize = 4_000_000;
/// And past what photoRx takes (`media::MAX_PIXELS`): to be refused.
const REFUSED: usize = 200_000_000;

/// `data` as a file with this extension.
fn file(data: &[u8], ext: &str) -> PathBuf {
    let p = PathBuf::from(format!(
        "/dev/shm/photorx-fuzz-{}.{ext}",
        std::process::id()
    ));
    std::fs::write(&p, data).expect("writing to /dev/shm");
    p
}

fn worth_decoding(size: Option<(usize, usize)>) -> bool {
    size.is_none_or(|(w, h)| {
        let n = w.saturating_mul(h);
        n <= SMALL || n > REFUSED
    })
}

/// Pictures: PNG, TIFF, WebP, AVIF and BMP through `image`, and JPEG
/// through turbojpeg.
pub fn decode(data: &[u8]) {
    if data.starts_with(&[0xFF, 0xD8]) {
        let size = turbojpeg::read_header(data)
            .ok()
            .map(|h| (h.width, h.height));
        if worth_decoding(size) {
            let p = file(data, "bin");
            let _ = media::decode(&p, "jpeg", 512);
            let _ = media::jpeg_icc(data);
        }
        return;
    }
    let size = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .ok()
        .and_then(|r| r.into_dimensions().ok())
        .map(|(w, h)| (w as usize, h as usize));
    if worth_decoding(size) {
        let p = file(data, "bin");
        // Any kind but the special ones: the format is told from the bytes.
        let _ = media::decode(&p, "png", 512);
        let _ = media::decode_picture(&p, "png");
    }
}

/// The previews inside RAF, CR2 and PSD files, and what the header pass
/// reads of every kind.
pub fn previews(data: &[u8]) {
    let p = file(data, "bin");
    let _ = media::fingerprint(&p);
    let _ = media::raf_preview(&p);
    let _ = media::cr2_preview(&p);
    let _ = psd::info(&p);
    let _ = psd::render(&p, 512);
    for kind in ["jpeg", "raf", "cr2", "tiff", "psd", "avif", "png"] {
        let _ = meta::read(&p, kind);
        let _ = meta::gps(&p, kind);
        let _ = media::depth_of(&p, kind);
    }
}

/// Keywords, from a file's own XMP and IPTC and from a sidecar, and an
/// export's metadata put into any JPEG, PNG or TIFF bytes.
pub fn xmp(data: &[u8]) {
    let p = file(data, "bin");
    file(data, "xmp");
    for kind in ["jpeg", "raf", "tiff"] {
        let _ = keywords::from_file(&p, kind);
    }
    let gps = meta::gps(&p, "jpeg").or_else(|| meta::gps(&p, "tiff"));
    for format in [Format::Jpeg, Format::Png, Format::Tiff, Format::Dng] {
        let out = xmp::embed(data.to_vec(), format, &described());
        let _ = exif_out::embed(out, format, &camera(), gps.as_ref());
    }
}

/// Projects: `.glrx`, `.phrx` and `.snrx`.
pub fn phrx(data: &[u8]) {
    let _ = glrx::is_project(data);
    let p = file(data, "bin");
    let _ = glrx::preview(&p);
    let _ = glrx::setlist(&p);
    let _ = glrx::smushed(&p);
    let _ = glrx::original(&p);
    let _ = glrx::original_len(&p);
    let _ = glrx::original_head(&p, 4096);
    let _ = glrx::original_dimensions(&p);
    let _ = glrx::scan_facts(&p);
    let _ = meta::read(&p, "phrx");
}

fn described() -> Described {
    Described {
        title: Some("A title".into()),
        caption: Some("One & <two>".into()),
        notes: None,
        keywords: vec!["places/coast".into(), "film".into()],
    }
}

fn camera() -> meta::Meta {
    meta::Meta {
        taken_at: Some("2026-12-22 10:00:00".into()),
        make: Some("FUJIFILM".into()),
        model: Some("X-T5".into()),
        iso: Some(400),
        aperture: Some(2.8),
        shutter: Some("1/250".into()),
        ..Default::default()
    }
}

/// Small good files for a target to start from, one of each format it
/// reads, written into `dir` (those there already are left alone).
pub fn seeds(target: &str, dir: &Path) {
    let picture = RgbImage::from_fn(48, 32, |x, y| Rgb([x as u8 * 5, y as u8 * 7, 90]));
    let as_format = |img: &DynamicImage, f| {
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, f).expect("a seed picture");
        out.into_inner()
    };
    let eight = DynamicImage::from(picture.clone());
    let sixteen = DynamicImage::from(eight.to_rgb16());
    let png = as_format(&eight, ImageFormat::Png);
    let tiff = as_format(&eight, ImageFormat::Tiff);
    let plain = media::encode(&picture, Some(&[7; 200]), media::Tier::Preview).expect("a JPEG");
    let dressed =
        |bytes: Vec<u8>, f| exif_out::embed(xmp::embed(bytes, f, &described()), f, &camera(), None);
    let jpeg = dressed(plain, Format::Jpeg);
    let mut raf = b"FUJIFILMCCD-RAW 0201FF383501".to_vec();
    raf.resize(100, 0);
    raf[84..88].copy_from_slice(&100u32.to_be_bytes());
    raf[88..92].copy_from_slice(&(jpeg.len() as u32).to_be_bytes());
    raf.extend(&jpeg);

    let mut all: Vec<(&str, Vec<u8>)> = Vec::new();
    match target {
        "decode" => {
            all.push(("jpeg", jpeg));
            all.push(("png", png));
            all.push(("png16", as_format(&sixteen, ImageFormat::Png)));
            all.push(("tiff", tiff));
            all.push(("tiff16", as_format(&sixteen, ImageFormat::Tiff)));
            all.push(("webp", as_format(&eight, ImageFormat::WebP)));
            all.push(("bmp", as_format(&eight, ImageFormat::Bmp)));
        }
        "previews" => {
            all.push(("cr2", cr2(&jpeg)));
            all.push(("psd-rle", photoshop(&jpeg, true)));
            all.push(("psd", photoshop(&jpeg, false)));
            all.push(("tiff", dressed(tiff, Format::Tiff)));
            all.push(("raf", raf));
            all.push(("jpeg", jpeg));
        }
        "xmp" => {
            let packet = xmp::packet(&described()).expect("a packet");
            all.push(("sidecar", packet.into_bytes()));
            all.push(("png", dressed(png, Format::Png)));
            all.push(("tiff", dressed(tiff, Format::Tiff)));
            all.push(("raf", raf));
            all.push(("jpeg", jpeg));
        }
        "phrx" => {
            for (name, kind, original) in [("jpeg", "jpeg", &jpeg), ("raf", "raf", &raf)] {
                let p = Phrx::new(String::new(), "a", kind, original, Some(jpeg.clone()));
                let p = p.expect("a project").with_smushed(Some(png.clone().into()));
                all.push((name, p.to_bytes().expect("a project")));
            }
        }
        _ => {}
    }
    for (name, bytes) in all {
        // `create_new`: never over a file that is there.
        let path = dir.join(format!("seed-{name}"));
        if let Ok(mut f) = std::fs::File::create_new(path) {
            f.write_all(&bytes).expect("writing a seed");
        }
    }
}

/// A CR2 as far as `media::cr2_preview` reads one.
fn cr2(jpeg: &[u8]) -> Vec<u8> {
    let mut f = b"II*\0\x10\0\0\0CR\x02\0\0\0\0\0".to_vec();
    f.extend(3u16.to_le_bytes());
    let at = 16 + 2 + 3 * 12 + 4;
    for (tag, kind, value) in [
        (0x0111u16, 4u16, at),
        (0x0112, 3, 6),
        (0x0117, 4, jpeg.len()),
    ] {
        f.extend(tag.to_le_bytes());
        f.extend(kind.to_le_bytes());
        f.extend(1u32.to_le_bytes());
        f.extend((value as u32).to_le_bytes());
    }
    f.extend(0u32.to_le_bytes());
    f.extend(jpeg);
    f
}

/// A 4x2 RGB Photoshop file with a thumbnail, packed or not.
fn photoshop(jpeg: &[u8], packed: bool) -> Vec<u8> {
    let mut f = b"8BPS\0\x01\0\0\0\0\0\0\0\x03\0\0\0\x02\0\0\0\x04\0\x08\0\x03\0\0\0\0".to_vec();
    let mut thumbnail = vec![0; 28];
    thumbnail.extend(jpeg);
    let mut res = b"8BIM\x04\x0c\0\0".to_vec();
    res.extend((thumbnail.len() as u32).to_be_bytes());
    res.extend(&thumbnail);
    res.resize(res.len() + res.len() % 2, 0);
    f.extend((res.len() as u32).to_be_bytes());
    f.extend(res);
    f.extend([0; 4]); // no layers
    f.extend([0, packed as u8]);
    if packed {
        f.extend([0, 2].repeat(6)); // each row's packed length
        f.extend([0xFD, 200].repeat(6)); // each row: a run of four
    } else {
        f.extend([200; 24]);
    }
    f
}
