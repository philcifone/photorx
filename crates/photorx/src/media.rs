//! Thumbnails and previews (SPEC 3.5).
//!
//! Every function here opens library files read-only and returns bytes;
//! writing the result into the cache is the caller's job, and the cache is
//! always in the data folder.

use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use glitchrx_core::raster::{Picture, Raster};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage, imageops::FilterType};
use turbojpeg::{Decompressor, Image, PixelFormat, ScalingFactor, Subsamp};

/// Thumbnail sizes, by their long edge in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    /// Grid cells: 512 px covers a ~170 px cell on a 3x phone screen.
    Grid,
    /// The loupe.
    Preview,
    /// Zoom (D-46): the photo at its full size, or the largest picture the
    /// file holds (a RAF's or CR2's embedded JPEG, a project's preview).
    Full,
}

impl Tier {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "g" => Some(Tier::Grid),
            "p" => Some(Tier::Preview),
            "f" => Some(Tier::Full),
            _ => None,
        }
    }
    pub fn suffix(self) -> &'static str {
        match self {
            Tier::Grid => "g",
            Tier::Preview => "p",
            Tier::Full => "f",
        }
    }
    pub fn long_edge(self) -> u32 {
        match self {
            Tier::Grid => 512,
            Tier::Preview => 2048,
            // Past any camera's long edge: nothing is shrunk. The pixel
            // limit above still guards against absurd files.
            Tier::Full => u32::MAX,
        }
    }
    /// JPEG quality and chroma subsampling. Thumbnails favor small files;
    /// a full-size render is for judging focus and detail, so it keeps
    /// full color resolution (4:4:4) and more of the detail.
    fn encoding(self) -> (i32, Subsamp) {
        match self {
            Tier::Grid | Tier::Preview => (82, Subsamp::Sub2x2),
            Tier::Full => (90, Subsamp::None),
        }
    }
}

/// The full-size picture to send as it is, when the file holds a JPEG that
/// needs no work: a JPEG itself, a RAF's embedded JPEG, a project's
/// preview. The browser applies the JPEG's own orientation tag and color
/// profile, so passing it through loses nothing and costs no decode. None
/// when the picture has to be rendered (a CR2's preview needs the
/// container's rotation; other formats need decoding).
pub fn full_as_is(path: &Path, kind: &str) -> Result<Option<Vec<u8>>> {
    Ok(match kind {
        "jpeg" => Some(std::fs::read(path)?),
        "raf" => Some(raf_preview(path)?),
        "glrx" | "phrx" | "snrx" => Some(crate::glrx::preview(path)?),
        _ => None,
    })
}

/// Refuse to decode anything claiming more pixels than this (a
/// "decompression bomb" guard). 200 MP is above any current camera.
const MAX_PIXELS: usize = 200_000_000;

/// Memory one decode may use. Film scans are big (a 16-bit TIFF of 400+ MB
/// in `~/Pictures/filmscans`), above the `image` crate's 512 MB default.
const MAX_ALLOC: u64 = 3 << 30;

/// Files above this size decode one at a time, so a folder of film scans
/// cannot take every render slot and exhaust memory together.
const BIG_FILE: u64 = 64 << 20;
static BIG_DECODE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Whether a photo of this kind is a project carrying the original an
/// edit starts from: photoRx's own (with its steps) and scanRx's frame
/// (its positive, no steps). A glitchRx project is only ever shown.
pub fn holds_original(kind: &str) -> bool {
    matches!(kind, "phrx" | "snrx")
}

/// The one-at-a-time guard for a project whose original is big, as for a
/// big file (a scan's positive is hundreds of megabytes).
fn big_original(o: &crate::glrx::Original) -> Option<std::sync::MutexGuard<'static, ()>> {
    (o.bytes.len() as u64 > BIG_FILE).then(big_decode)
}

/// How much of each end of a file goes into its fingerprint.
const FINGERPRINT_SPAN: u64 = 256 * 1024;

/// The fingerprint (SPEC D-11): BLAKE3 of the size plus the first and last
/// 256 KiB. Reads at most 512 KiB however big the file is, and is still
/// unique in practice, since a camera file's first bytes hold its EXIF
/// (timestamp, serial, frame counter).
pub fn fingerprint(path: &Path) -> Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let mut h = blake3::Hasher::new();
    h.update(&len.to_le_bytes());
    let mut buf = Vec::with_capacity(FINGERPRINT_SPAN as usize);
    if len <= 2 * FINGERPRINT_SPAN {
        f.read_to_end(&mut buf)?;
        h.update(&buf);
    } else {
        (&mut f).take(FINGERPRINT_SPAN).read_to_end(&mut buf)?;
        h.update(&buf);
        buf.clear();
        f.seek(SeekFrom::End(-(FINGERPRINT_SPAN as i64)))?;
        f.read_to_end(&mut buf)?;
        h.update(&buf);
    }
    Ok(*h.finalize().as_bytes())
}

/// Make a JPEG thumbnail of the photo at `path` for the given tier.
pub fn render(path: &Path, kind: &str, tier: Tier) -> Result<Vec<u8>> {
    let (img, icc) = decode(path, kind, tier.long_edge())?;
    encode(&img, icc.as_deref(), tier)
}

/// The photo at `path`, upright, boxed to `target` pixels on its long edge
/// (never enlarged), with its ICC profile if it has one. The library file
/// is only read.
pub fn decode(path: &Path, kind: &str, target: u32) -> Result<(RgbImage, Option<Vec<u8>>)> {
    Ok(match kind {
        "jpeg" | "raf" | "cr2" | "glrx" | "phrx" | "snrx" => {
            let (data, orientation) = match kind {
                "jpeg" => (std::fs::read(path)?, None),
                "raf" => (raf_preview(path)?, None),
                // A project: the finished picture inside (D-26, D-57), for
                // a scan its positive's preview.
                "glrx" | "phrx" | "snrx" => (crate::glrx::preview(path)?, None),
                // The rotation lives in the CR2's own tags, not in its preview.
                _ => cr2_preview(path).map(|(j, o)| (j, Some(o)))?,
            };
            (decode_jpeg(&data, target, orientation)?, jpeg_icc(&data))
        }
        // The JPEG inside when it is big enough, else developed (D-60).
        "dng" => (raw_picture(&std::fs::read(path)?, target)?, None),
        // The flattened picture, boxed down while it is read (psd.rs).
        "psd" => {
            let (img, icc) = crate::psd::render(path, target)?;
            (shrink(DynamicImage::from(img), target).into_rgb8(), icc)
        }
        _ => decode_other(path, target)?,
    })
}

/// What an edit starts from: the photo itself, as `decode` gives it, except
/// for a project holding its original (a photoRx project, a scanRx
/// frame), whose original inside is decoded rather than its finished
/// preview (the steps would otherwise run twice). Read into memory, never
/// unpacked onto a disk.
pub fn decode_source(path: &Path, kind: &str, target: u32) -> Result<(RgbImage, Option<Vec<u8>>)> {
    if !holds_original(kind) {
        return decode(path, kind, target);
    }
    let o = crate::glrx::original(path)?;
    match o.kind {
        "jpeg" => Ok((decode_jpeg(&o.bytes, target, None)?, jpeg_icc(&o.bytes))),
        "raf" => {
            let jpeg = raf_jpeg_in(&o.bytes)?;
            Ok((decode_jpeg(jpeg, target, None)?, jpeg_icc(jpeg)))
        }
        "cr2" | "dng" => Ok((raw_picture(&o.bytes, target)?, None)),
        // Not around the raws above: `raw_picture` takes the same guard,
        // and it is not reentrant.
        _ => {
            let _one_at_a_time = big_original(&o);
            decode_reader(
                ImageReader::new(Cursor::new(&o.bytes)).with_guessed_format()?,
                target,
            )
        }
    }
}

/// A raw for viewing (not editing): the JPEG the camera stored inside when
/// it is at least `target` pixels long, else the raw developed as shot
/// (a phone's DNG holds only a small preview). Upright, boxed to `target`.
fn raw_picture(bytes: &[u8], target: u32) -> Result<RgbImage> {
    if let Ok(Some(p)) = rx_raw::preview(bytes)
        && p.width.max(p.height) as u32 >= target
        && let Some(img) = RgbImage::from_raw(p.width as u32, p.height as u32, p.rgb)
    {
        return Ok(shrink(DynamicImage::from(img), target).into_rgb8());
    }
    let sensor = {
        let _one = big_decode();
        rx_raw::Sensor::decode(bytes)?
    };
    let min = (target != u32::MAX).then_some(target as usize);
    let p = sensor.render(&rx_raw::Develop::default(), min)?;
    let rgb = glitchrx_core::raster::to_8(&p.samples);
    let img = RgbImage::from_raw(p.width as u32, p.height as u32, rgb).context("raw size")?;
    Ok(shrink(DynamicImage::from(img), target).into_rgb8())
}

/// One big decode at a time (film scans, raws: up to about 1 GB each), so
/// a folder of them cannot take every render slot and exhaust memory.
pub fn big_decode() -> std::sync::MutexGuard<'static, ()> {
    BIG_DECODE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A RAF's embedded JPEG, from the file's bytes (as `raf_preview_prefix`
/// finds it in the file).
pub fn raf_jpeg_in(raf: &[u8]) -> Result<&[u8]> {
    ensure!(
        raf.starts_with(b"FUJIFILMCCD-RAW") && raf.len() >= 92,
        "not a RAF file"
    );
    let at = |i: usize| u32::from_be_bytes(raf[i..i + 4].try_into().unwrap()) as usize;
    let (off, size) = (at(84), at(88));
    let jpeg = raf
        .get(off..off.saturating_add(size))
        .filter(|j| size > 0 && j.starts_with(&[0xFF, 0xD8]))
        .context("RAF preview offset/length out of range")?;
    Ok(jpeg)
}

/// The start of a RAF's embedded JPEG from the start of the file (`head`),
/// as far as `head` reaches: enough for its EXIF and frame header.
pub fn raf_jpeg_start(head: &[u8]) -> Option<&[u8]> {
    if !head.starts_with(b"FUJIFILMCCD-RAW") || head.len() < 92 {
        return None;
    }
    let at = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap()) as usize;
    let (off, size) = (at(84), at(88));
    let end = off.saturating_add(size).min(head.len());
    head.get(off..end).filter(|j| j.starts_with(&[0xFF, 0xD8]))
}

/// A picture as the tier's JPEG, carrying `icc` so colors show as meant.
pub fn encode(img: &RgbImage, icc: Option<&[u8]>, tier: Tier) -> Result<Vec<u8>> {
    // Thumbnails: 4:2:0 at quality 82, small files with no visible loss at
    // screen size. Full size: see Tier::encoding.
    let (quality, subsamp) = tier.encoding();
    let jpeg = turbojpeg::compress_image(img, quality, subsamp)?.to_vec();
    Ok(match icc {
        Some(profile) => with_icc(&jpeg, profile),
        None => jpeg,
    })
}

/// A picture shrunk to exactly `tw` x `th` (no larger than it is), each new
/// pixel the average of what it covers, a pixel at its border counted by
/// the share of it inside.
///
/// glitchRx's `Raster::resize` cuts at whole pixels, which is quicker but
/// moves the picture by up to half a pixel, a different way at every size.
/// The editor shows one size while a slider moves and another once it
/// stops, so there the picture would twitch.
pub fn shrink_exact(img: &RgbImage, tw: u32, th: u32) -> RgbImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (tw, th) = ((tw as usize).clamp(1, w), (th as usize).clamp(1, h));
    if (tw, th) == (w, h) {
        return img.clone();
    }
    // For each new pixel, the first old one it covers and their weights.
    let spans = |from: usize, to: usize| -> Vec<(usize, Vec<f32>)> {
        let step = from as f64 / to as f64;
        (0..to)
            .map(|i| {
                let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
                let first = a as usize;
                let last = (b.ceil() as usize).min(from);
                let share = |k: usize| (b.min((k + 1) as f64) - a.max(k as f64)) / step;
                (first, (first..last).map(|k| share(k) as f32).collect())
            })
            .collect()
    };
    let (xs, ys) = (spans(w, tw), spans(h, th));
    let src = img.as_raw();
    let mut out = vec![0u8; tw * th * 3];
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let band = th.div_ceil(threads).max(16);
    std::thread::scope(|s| {
        for (rows, ys) in out.chunks_mut(band * tw * 3).zip(ys.chunks(band)) {
            let xs = &xs;
            s.spawn(move || {
                let mut line = vec![0.0f32; w * 3];
                for (row, (y0, wy)) in rows.chunks_exact_mut(tw * 3).zip(ys) {
                    // The rows it covers, added up, then along the sum.
                    line.fill(0.0);
                    for (k, wt) in wy.iter().enumerate() {
                        let from = &src[(y0 + k) * w * 3..][..w * 3];
                        for (l, &v) in line.iter_mut().zip(from) {
                            *l += wt * v as f32;
                        }
                    }
                    for (px, (x0, wx)) in row.chunks_exact_mut(3).zip(xs) {
                        let mut sum = [0.0f32; 3];
                        for (p, wt) in line[x0 * 3..].chunks_exact(3).zip(wx) {
                            for c in 0..3 {
                                sum[c] += wt * p[c];
                            }
                        }
                        for c in 0..3 {
                            px[c] = (sum[c] + 0.5) as u8;
                        }
                    }
                }
            });
        }
    });
    RgbImage::from_raw(tw as u32, th as u32, out).expect("the size asked for")
}

/// The signature that opens every ICC chunk in a JPEG's APP2 segments.
const ICC_SIG: &[u8; 12] = b"ICC_PROFILE\0";

/// A JPEG's ICC profile, if it carries one. JPEG segments hold at most
/// 64 KB, so a profile is split over several APP2 segments, each opening
/// with ICC_SIG, its sequence number and the total count; this puts the
/// pieces back in order.
pub fn jpeg_icc(data: &[u8]) -> Option<Vec<u8>> {
    let mut chunks: Vec<(u8, &[u8])> = Vec::new();
    let mut i = 2; // past SOI
    while i + 4 <= data.len() && data[i] == 0xFF {
        let marker = data[i + 1];
        if marker == 0xDA || marker == 0xD9 {
            break; // start of scan / end of image: no more headers
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        let body = data.get(i + 4..i + 2 + len)?;
        if marker == 0xE2 && body.len() > 14 && body.starts_with(ICC_SIG) {
            chunks.push((body[12], &body[14..]));
        }
        i += 2 + len;
    }
    if chunks.is_empty() {
        return None;
    }
    chunks.sort_by_key(|(seq, _)| *seq);
    Some(
        chunks
            .into_iter()
            .flat_map(|(_, c)| c.iter().copied())
            .collect(),
    )
}

/// `jpeg` with `profile` embedded, so browsers color-manage it: the photo
/// keeps its color space (Display P3, Adobe RGB) instead of being read as
/// sRGB and looking dull. The APP2 segments go after the JFIF header.
pub fn with_icc(jpeg: &[u8], profile: &[u8]) -> Vec<u8> {
    const MAX: usize = 65535 - 2 - 14; // segment length minus its own header
    let pieces: Vec<&[u8]> = profile.chunks(MAX).collect();
    if pieces.is_empty() || pieces.len() > 255 || jpeg.len() < 4 {
        return jpeg.to_vec();
    }
    // After SOI, and after APP0 (JFIF) when it is there, which must come first.
    let mut at = 2;
    if jpeg[2] == 0xFF && jpeg[3] == 0xE0 && jpeg.len() > 6 {
        at = 4 + u16::from_be_bytes([jpeg[4], jpeg[5]]) as usize;
    }
    let mut out = Vec::with_capacity(jpeg.len() + profile.len() + 18 * pieces.len());
    out.extend_from_slice(&jpeg[..at]);
    for (n, piece) in pieces.iter().enumerate() {
        out.extend_from_slice(&[0xFF, 0xE2]);
        out.extend_from_slice(&((piece.len() + 2 + 14) as u16).to_be_bytes());
        out.extend_from_slice(ICC_SIG);
        out.push(n as u8 + 1);
        out.push(pieces.len() as u8);
        out.extend_from_slice(piece);
    }
    out.extend_from_slice(&jpeg[at..]);
    out
}

/// The JPEG preview Fujifilm embeds in every RAF. The header is fixed:
/// the magic "FUJIFILMCCD-RAW", then at byte 84 the preview's offset and
/// at 88 its length, both big-endian u32. Only those bytes are read, not
/// the whole RAW (a few MB instead of 30+).
pub fn raf_preview(path: &Path) -> Result<Vec<u8>> {
    raf_preview_prefix(path, u64::MAX)
}

/// The long edge of a photo at full size, as an edit develops or decodes
/// it: a raw's from its sensor's picture area (rx-raw reads the file, not
/// the pixels), otherwise the size the scan stored (`stored`).
pub fn long_edge(path: &Path, kind: &str, stored: Option<(u32, u32)>) -> Option<u32> {
    let raw_long = |bytes: &[u8]| {
        rx_raw::probe(bytes)
            .ok()
            .map(|i| i.width.max(i.height) as u32)
    };
    if is_raw(kind) {
        return raw_long(&std::fs::read(path).ok()?);
    }
    if holds_original(kind) {
        // The original inside, as the edit decodes it.
        let (inner, head) = crate::glrx::original_head(path, 2 << 20).ok()?;
        if is_raw(inner) {
            return raw_long(&crate::glrx::original(path).ok()?.bytes);
        }
        let jpeg = match inner {
            "jpeg" => &head[..],
            _ => return stored.map(|(w, h)| w.max(h)).filter(|&l| l > 0),
        };
        let header = Decompressor::new().ok()?.read_header(jpeg).ok()?;
        return Some(header.width.max(header.height) as u32);
    }
    stored.map(|(w, h)| w.max(h)).filter(|&l| l > 0)
}

/// The first `limit` bytes of a RAF's embedded JPEG (all of it with
/// `u64::MAX`). The EXIF pass needs only the start, where the EXIF block is.
pub fn raf_preview_prefix(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let mut head = [0u8; 92];
    f.read_exact(&mut head).context("RAF header too short")?;
    ensure!(head.starts_with(b"FUJIFILMCCD-RAW"), "not a RAF file");
    let off = u32::from_be_bytes(head[84..88].try_into().unwrap()) as u64;
    let size = u32::from_be_bytes(head[88..92].try_into().unwrap()) as u64;
    ensure!(
        size > 0 && size < 64 << 20 && off.saturating_add(size) <= len,
        "RAF preview offset/length out of range"
    );
    f.seek(SeekFrom::Start(off))?;
    let mut jpeg = vec![0u8; size.min(limit) as usize];
    f.read_exact(&mut jpeg)?;
    ensure!(jpeg.starts_with(&[0xFF, 0xD8]), "RAF preview is not a JPEG");
    Ok(jpeg)
}

/// The full-size JPEG Canon embeds in every CR2, and the photo's
/// orientation. A CR2 is a TIFF file: an 8-byte header ("II*\0", then the
/// offset of the first IFD), "CR" at byte 8, and a chain of IFDs (image file
/// directories: lists of 12-byte tag entries). The first IFD describes the
/// preview: StripOffsets (0x111) and StripByteCounts (0x117) say where its
/// JPEG is, and Orientation (0x112) which way up the photo is. Only the
/// header, that IFD and the JPEG are read.
pub fn cr2_preview(path: &Path) -> Result<(Vec<u8>, Orientation)> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let mut head = [0u8; 16];
    f.read_exact(&mut head).context("CR2 header too short")?;
    let le = match &head[..4] {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => bail!("not a TIFF-based file"),
    };
    ensure!(&head[8..10] == b"CR", "not a CR2 file");
    let u16_at = |b: &[u8]| {
        let b = [b[0], b[1]];
        if le {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        }
    };
    let u32_at = |b: &[u8]| {
        let b = [b[0], b[1], b[2], b[3]];
        if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        }
    };

    // The first IFD: a count, then that many 12-byte entries.
    let ifd = u32_at(&head[4..8]) as u64;
    f.seek(SeekFrom::Start(ifd))?;
    let mut count = [0u8; 2];
    f.read_exact(&mut count)?;
    let count = u16_at(&count) as usize;
    ensure!(
        count > 0 && count < 512,
        "implausible IFD entry count {count}"
    );
    let mut entries = vec![0u8; count * 12];
    f.read_exact(&mut entries)?;

    let (mut off, mut size, mut orient) = (None, None, 1u32);
    for e in entries.chunks_exact(12) {
        let (tag, kind) = (u16_at(&e[0..2]), u16_at(&e[2..4]));
        // A single value sits in the entry itself: a SHORT (type 3) in its
        // first two bytes, a LONG (type 4) in all four.
        let value = match kind {
            3 => u16_at(&e[8..10]) as u32,
            4 => u32_at(&e[8..12]),
            _ => continue,
        };
        match tag {
            0x0111 => off = Some(value as u64),
            0x0117 => size = Some(value as u64),
            0x0112 => orient = value,
            _ => {}
        }
    }
    let (Some(off), Some(size)) = (off, size) else {
        bail!("CR2 has no preview in its first IFD");
    };
    ensure!(
        size > 0 && size < 64 << 20 && off.saturating_add(size) <= len,
        "CR2 preview offset/length out of range"
    );
    f.seek(SeekFrom::Start(off))?;
    let mut jpeg = vec![0u8; size as usize];
    f.read_exact(&mut jpeg)?;
    ensure!(jpeg.starts_with(&[0xFF, 0xD8]), "CR2 preview is not a JPEG");
    let orientation = Orientation::from_exif(orient as u8).unwrap_or(Orientation::NoTransforms);
    Ok((jpeg, orientation))
}

/// Decode a JPEG to at least `target` px on its long edge, then shrink to
/// exactly that. The trick: libjpeg-turbo can decode at 1/2, 1/4 or 1/8
/// size straight from the DCT coefficients, skipping most of the work, so
/// we pick the smallest scale that is still big enough and let a proper
/// resampling filter do the last step. `orientation` overrides the JPEG's
/// own EXIF orientation (for previews whose container holds it).
fn decode_jpeg(data: &[u8], target: u32, orientation: Option<Orientation>) -> Result<RgbImage> {
    let mut d = Decompressor::new()?;
    let header = d.read_header(data)?;
    if header.width.saturating_mul(header.height) > MAX_PIXELS {
        bail!("{}x{} is too large", header.width, header.height);
    }
    let long = header.width.max(header.height);
    let factor = [
        ScalingFactor::ONE_EIGHTH,
        ScalingFactor::ONE_QUARTER,
        ScalingFactor::ONE_HALF,
    ]
    .into_iter()
    .find(|f| f.scale(long) >= target as usize)
    .unwrap_or(ScalingFactor::ONE);
    d.set_scaling_factor(factor)?;
    let scaled = header.scaled(factor);

    let (w, h) = (scaled.width, scaled.height);
    let mut pixels = vec![0u8; w * h * 3];
    d.decompress(
        data,
        Image {
            pixels: &mut pixels[..],
            width: w,
            pitch: w * 3,
            height: h,
            format: PixelFormat::RGB,
        },
    )?;
    let img = RgbImage::from_raw(w as u32, h as u32, pixels).context("pixel buffer size")?;
    let mut img = shrink(DynamicImage::ImageRgb8(img), target);
    img.apply_orientation(orientation.unwrap_or_else(|| jpeg_orientation(data)));
    Ok(img.into_rgb8())
}

/// The EXIF orientation of a JPEG, or "as stored" when there is none.
fn jpeg_orientation(data: &[u8]) -> Orientation {
    exif::Reader::new()
        .read_from_container(&mut Cursor::new(data))
        .ok()
        .and_then(|e| {
            e.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                .and_then(|f| f.value.get_uint(0))
        })
        .and_then(|v| Orientation::from_exif(v as u8))
        .unwrap_or(Orientation::NoTransforms)
}

/// PNG, WebP, AVIF (through dav1d), TIFF, BMP through the `image` crate, which also reads their
/// orientation tags.
fn decode_other(path: &Path, target: u32) -> Result<(RgbImage, Option<Vec<u8>>)> {
    let _one_at_a_time = if std::fs::metadata(path)?.len() > BIG_FILE {
        Some(big_decode())
    } else {
        None
    };
    decode_reader(ImageReader::open(path)?.with_guessed_format()?, target)
}

/// Decode with the limits above: PNG, TIFF and the rest, from a file or
/// from memory.
fn decode_reader<R: std::io::BufRead + std::io::Seek>(
    reader: ImageReader<R>,
    target: u32,
) -> Result<(RgbImage, Option<Vec<u8>>)> {
    let (img, icc) = read_upright(reader)?;
    Ok((shrink(img, target).into_rgb8(), icc))
}

/// The picture a reader holds, upright, at its own depth, with its ICC
/// profile.
fn read_upright<R: std::io::BufRead + std::io::Seek>(
    mut reader: ImageReader<R>,
) -> Result<(DynamicImage, Option<Vec<u8>>)> {
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    if (w as usize).saturating_mul(h as usize) > MAX_PIXELS {
        bail!("{w}x{h} is too large");
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let icc = decoder.icc_profile().ok().flatten();
    let mut img = DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    Ok((img, icc))
}

/// Photo kinds that are raw files: in edit mode they are developed from
/// the sensor's data by rx-raw (D-60), not from the JPEG inside.
pub fn is_raw(kind: &str) -> bool {
    matches!(kind, "raf" | "cr2" | "dng")
}

/// A decoded picture as glitchRx's raster of its depth: 16 bits when the
/// file has more than 8 (a 16-bit PNG or TIFF), else 8.
fn picture_of(img: DynamicImage) -> Picture {
    use image::ColorType::*;
    let (w, h) = (img.width() as usize, img.height() as usize);
    match img.color() {
        L16 | La16 | Rgb16 | Rgba16 | Rgb32F | Rgba32F => {
            Picture::Sixteen(Raster::new16(w, h, img.into_rgb16().into_raw()))
        }
        _ => Picture::Eight(Raster::new(w, h, img.into_rgb8().into_raw())),
    }
}

/// The depth an edit of this photo runs at (D-60), written in its setlist
/// as glitchRx writes it: 16 bits for a raw and for a 16-bit PNG or TIFF
/// (read from its header), 8 for the rest. A project's is its original's.
pub fn depth_of(path: &Path, kind: &str) -> glitchrx_core::raster::Depth {
    use glitchrx_core::raster::Depth;
    let wide = |c: image::ColorType| {
        use image::ColorType::*;
        matches!(c, L16 | La16 | Rgb16 | Rgba16 | Rgb32F | Rgba32F)
    };
    let header = |reader: Result<ImageReader<_>>| {
        reader
            .ok()
            .and_then(|r| r.into_decoder().ok())
            .is_some_and(|d| wide(d.color_type()))
    };
    let sixteen = match kind {
        k if is_raw(k) => true,
        "png" | "tiff" => header(
            ImageReader::open(path)
                .map_err(Into::into)
                .and_then(|r| r.with_guessed_format().map_err(Into::into)),
        ),
        k if holds_original(k) => match crate::glrx::original(path) {
            Ok(o) if is_raw(o.kind) => true,
            Ok(o) if matches!(o.kind, "png" | "tiff") => ImageReader::new(Cursor::new(&o.bytes))
                .with_guessed_format()
                .ok()
                .and_then(|r| r.into_decoder().ok())
                .is_some_and(|d| wide(d.color_type())),
            _ => false,
        },
        _ => false,
    };
    if sixteen {
        Depth::Sixteen
    } else {
        Depth::Eight
    }
}

/// What an edit starts from at full size (exports, the zoomed view), at
/// the photo's depth (D-60): a 16-bit PNG or TIFF keeps its 16 bits, every
/// other photo is 8. Raws are not decoded here: they are developed from
/// their sensor data (rx-raw), with the edit's raw settings.
pub fn decode_picture(path: &Path, kind: &str) -> Result<(Picture, Option<Vec<u8>>)> {
    let wide = |reader| -> Result<(Picture, Option<Vec<u8>>)> {
        let (img, icc) = read_upright(reader)?;
        Ok((picture_of(img), icc))
    };
    match kind {
        "png" | "tiff" => {
            let _one_at_a_time = if std::fs::metadata(path)?.len() > BIG_FILE {
                Some(big_decode())
            } else {
                None
            };
            wide(ImageReader::open(path)?.with_guessed_format()?)
        }
        k if holds_original(k) => {
            let o = crate::glrx::original(path)?;
            if matches!(o.kind, "png" | "tiff") {
                let _one_at_a_time = big_original(&o);
                // The reader's type differs from a file's: decoded here.
                let (img, icc) =
                    read_upright(ImageReader::new(Cursor::new(&o.bytes)).with_guessed_format()?)?;
                Ok((picture_of(img), icc))
            } else {
                let (img, icc) = decode_source(path, kind, u32::MAX)?;
                Ok((picture_of(DynamicImage::from(img)), icc))
            }
        }
        _ => {
            let (img, icc) = decode_source(path, kind, u32::MAX)?;
            Ok((picture_of(DynamicImage::from(img)), icc))
        }
    }
}

/// Fit within `target` x `target`, keeping the aspect ratio; never enlarge.
fn shrink(img: DynamicImage, target: u32) -> DynamicImage {
    if img.width().max(img.height()) <= target {
        img
    } else {
        // Triangle widens its support with the scale factor, so it averages
        // every source pixel: no aliasing, and much faster than Lanczos.
        img.resize(target, target, FilterType::Triangle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// rx-raw's phone DNG (`just fixtures`), if downloaded.
    fn phone_dng() -> Option<std::path::PathBuf> {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../rx-raw/fixtures/IMG_20190918_164153.dng");
        if p.exists() {
            Some(p)
        } else {
            eprintln!("skipped: no {} (just fixtures)", p.display());
            None
        }
    }

    #[test]
    fn an_exact_shrink_keeps_the_picture_in_place() {
        // A ramp along both ways: its middle, and its value at any share of
        // the way, stay where they were at every size, once or twice shrunk.
        let img = RgbImage::from_fn(200, 120, |x, y| image::Rgb([x as u8, y as u8, 77]));
        for (w, h) in [(199, 119), (150, 90), (87, 52), (39, 23)] {
            let once = shrink_exact(&img, w, h);
            let twice = shrink_exact(&shrink_exact(&img, 199, 119), w, h);
            for (x, y, p) in once.enumerate_pixels() {
                let want = |i: u32, n: u32, of: f64| (i as f64 + 0.5) / n as f64 * of - 0.5;
                let q = twice.get_pixel(x, y);
                for (got, want) in [(p[0], want(x, w, 200.0)), (p[1], want(y, h, 120.0))] {
                    assert!(
                        (got as f64 - want).abs() <= 0.6,
                        "{w}x{h} at {x},{y}: {got} {want}"
                    );
                }
                assert!((0..3).all(|c| p[c].abs_diff(q[c]) <= 1), "{p:?} {q:?}");
                assert_eq!(p[2], 77);
            }
        }
    }

    #[test]
    fn a_dng_shows_its_preview_small_and_develops_when_bigger() {
        let Some(p) = phone_dng() else { return };
        // The grid fits in the 672-pixel JPEG inside.
        let (g, _) = decode(&p, "dng", Tier::Grid.long_edge()).unwrap();
        assert_eq!(g.width().max(g.height()), 512);
        // A preview does not: the raw is developed, then boxed.
        let (v, _) = decode(&p, "dng", Tier::Preview.long_edge()).unwrap();
        assert_eq!(v.width().max(v.height()), 2048);
        // The sensor's picture area, as an edit develops it.
        assert_eq!(long_edge(&p, "dng", None), Some(4016));
        assert_eq!(depth_of(&p, "dng"), glitchrx_core::raster::Depth::Sixteen);
    }

    #[test]
    fn tiers_round_trip() {
        for t in [Tier::Grid, Tier::Preview, Tier::Full] {
            assert_eq!(Tier::parse(t.suffix()), Some(t));
        }
        assert_eq!(Tier::parse("x"), None);
    }

    #[test]
    fn jpeg_thumbnail_is_shrunk_and_valid() {
        // A 1200x800 gradient, encoded, then thumbnailed to the grid tier.
        let src = RgbImage::from_fn(1200, 800, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])
        });
        let jpeg = turbojpeg::compress_image(&src, 90, Subsamp::Sub2x2).unwrap();
        let thumb = decode_jpeg(&jpeg, 512, None).unwrap();
        assert_eq!((thumb.width(), thumb.height()), (512, 341));
    }

    #[test]
    fn a_glitchrx_project_is_shown_by_its_preview() {
        let src = RgbImage::from_fn(300, 200, |_, _| image::Rgb([30, 160, 90]));
        let preview = turbojpeg::compress_image(&src, 90, Subsamp::Sub2x2).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("photo-glitch.glrx");
        crate::glrx::tests::make(&p, b"original", &preview);
        let thumb = render(&p, "glrx", Tier::Grid).unwrap();
        let back = turbojpeg::decompress_image::<image::Rgb<u8>>(&thumb).unwrap();
        assert_eq!((back.width(), back.height()), (300, 200)); // never enlarged
    }

    #[test]
    fn a_scanrx_frame_shows_its_preview_and_edits_its_16_bit_positive() {
        // The positive a 40x30 16-bit TIFF (red), the preview 20x10 green.
        let red = image::ImageBuffer::<image::Rgb<u16>, _>::from_fn(40, 30, |_, _| {
            image::Rgb([50_000u16, 5_000, 5_000])
        });
        let mut tif = Cursor::new(Vec::new());
        DynamicImage::from(red)
            .write_to(&mut tif, image::ImageFormat::Tiff)
            .unwrap();
        let green = RgbImage::from_fn(20, 10, |_, _| image::Rgb([20, 200, 20]));
        let preview = turbojpeg::compress_image(&green, 95, Subsamp::None)
            .unwrap()
            .to_vec();
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("test-5-4.snrx");
        crate::glrx::tests::make_snrx(&path, tif.get_ref(), &preview, 1);

        let (shown, _) = decode(&path, "snrx", 1000).unwrap();
        assert_eq!(shown.dimensions(), (20, 10));
        assert!(shown.get_pixel(5, 5).0[1] > 150);
        let (source, _) = decode_source(&path, "snrx", 1000).unwrap();
        assert_eq!(source.dimensions(), (40, 30));
        assert!(source.get_pixel(5, 5).0[0] > 150);
        // Edited at 16 bits, at the positive's full size.
        assert!(matches!(
            depth_of(&path, "snrx"),
            glitchrx_core::raster::Depth::Sixteen
        ));
        let (full, _) = decode_picture(&path, "snrx").unwrap();
        assert!(matches!(full, glitchrx_core::raster::Picture::Sixteen(_)));
        assert_eq!(long_edge(&path, "snrx", Some((40, 30))), Some(40));
        // The size, read from inside the zip without reading the positive.
        assert_eq!(crate::glrx::original_dimensions(&path).unwrap(), (40, 30));
    }

    #[test]
    fn a_photorx_project_shows_its_preview_and_edits_its_original() {
        // The original a 40x30 RAF (its JPEG red), the preview 20x10 green:
        // thumbnails show the preview, an edit starts from the original.
        use crate::edit::phrx::{Phrx, tests::raf_around};
        let red = RgbImage::from_fn(40, 30, |_, _| image::Rgb([200, 20, 20]));
        let jpeg = turbojpeg::compress_image(&red, 95, Subsamp::None)
            .unwrap()
            .to_vec();
        let green = RgbImage::from_fn(20, 10, |_, _| image::Rgb([20, 200, 20]));
        let preview = turbojpeg::compress_image(&green, 95, Subsamp::None)
            .unwrap()
            .to_vec();
        let p = Phrx::new(
            String::new(),
            "DSCF1.RAF",
            "raf",
            &raf_around(&jpeg),
            Some(preview),
        )
        .unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("DSCF1-edit.phrx");
        std::fs::write(&path, p.to_bytes().unwrap()).unwrap();

        let (shown, _) = decode(&path, "phrx", 1000).unwrap();
        assert_eq!(shown.dimensions(), (20, 10));
        assert!(shown.get_pixel(5, 5).0[1] > 150);
        let (source, _) = decode_source(&path, "phrx", 1000).unwrap();
        assert_eq!(source.dimensions(), (40, 30));
        assert!(source.get_pixel(5, 5).0[0] > 150);
        // An edit develops a raw inside from its sensor data, so its size
        // is the sensor's; this RAF is a JPEG in a RAF's wrapping, with no
        // sensor data, so it has none.
        assert_eq!(long_edge(&path, "phrx", None), None);
    }

    #[test]
    fn full_size_is_never_shrunk() {
        let tmp = tempfile::tempdir().unwrap();
        let src = RgbImage::from_fn(3000, 2000, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 7])
        });
        let png = tmp.path().join("big.png");
        src.save(&png).unwrap();
        let full = render(&png, "png", Tier::Full).unwrap();
        let back = turbojpeg::decompress_image::<image::Rgb<u8>>(&full).unwrap();
        assert_eq!((back.width(), back.height()), (3000, 2000));
        assert!(full_as_is(&png, "png").unwrap().is_none());

        // A JPEG goes out byte for byte.
        let jpeg = turbojpeg::compress_image(&src, 90, Subsamp::Sub2x2).unwrap();
        let p = tmp.path().join("big.jpg");
        std::fs::write(&p, &jpeg).unwrap();
        assert_eq!(full_as_is(&p, "jpeg").unwrap().unwrap(), jpeg.to_vec());
    }

    #[test]
    fn cr2_preview_from_a_minimal_file() {
        // A hand-built little-endian CR2: header, a 3-entry IFD at 16
        // (offset, length, orientation 6 = rotate 90), then a tiny JPEG.
        let src = RgbImage::from_fn(64, 32, |_, _| image::Rgb([200, 100, 50]));
        let jpeg = turbojpeg::compress_image(&src, 90, Subsamp::Sub2x2).unwrap();
        let jpeg_off = 16 + 2 + 3 * 12 + 4;
        let mut f = b"II*\0\x10\0\0\0CR\x02\0\0\0\0\0".to_vec();
        f.extend_from_slice(&3u16.to_le_bytes());
        for (tag, kind, value) in [
            (0x0111u16, 4u16, jpeg_off as u32),
            (0x0112, 3, 6),
            (0x0117, 4, jpeg.len() as u32),
        ] {
            f.extend_from_slice(&tag.to_le_bytes());
            f.extend_from_slice(&kind.to_le_bytes());
            f.extend_from_slice(&1u32.to_le_bytes());
            f.extend_from_slice(&value.to_le_bytes());
        }
        f.extend_from_slice(&0u32.to_le_bytes()); // no next IFD
        f.extend_from_slice(&jpeg);

        let dir = std::env::temp_dir().join(format!("photorx-cr2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.cr2");
        std::fs::write(&p, &f).unwrap();
        let (out, o) = cr2_preview(&p).unwrap();
        assert_eq!(out, jpeg.to_vec());
        assert_eq!(o, Orientation::Rotate90);
        // Rotated, so the 64x32 preview comes out 32x64.
        let img = decode_jpeg(&out, 512, Some(o)).unwrap();
        assert_eq!((img.width(), img.height()), (32, 64));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn icc_round_trips_through_a_thumbnail() {
        // A profile big enough to need three APP2 segments.
        let profile: Vec<u8> = (0..150_000u32).map(|i| (i % 251) as u8).collect();
        let src = RgbImage::from_fn(64, 48, |_, _| image::Rgb([10, 20, 30]));
        let plain = turbojpeg::compress_image(&src, 90, Subsamp::Sub2x2).unwrap();
        assert_eq!(jpeg_icc(&plain), None);
        let tagged = with_icc(&plain, &profile);
        assert_eq!(jpeg_icc(&tagged), Some(profile));
        // Still a JPEG that decodes to the same size.
        let back = decode_jpeg(&tagged, 512, None).unwrap();
        assert_eq!((back.width(), back.height()), (64, 48));
    }

    #[test]
    fn raf_rejects_garbage() {
        let dir = std::env::temp_dir().join(format!("photorx-raf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("bad.raf");
        std::fs::write(
            &p,
            b"not a raf at all, just text that is long enough to have a header....................",
        )
        .unwrap();
        assert!(raf_preview(&p).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
