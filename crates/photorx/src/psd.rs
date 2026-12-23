//! Photoshop files (`.psd`, and `.psb` for large documents): the flattened
//! picture Photoshop stores after the layers, read without the layers.
//!
//! A PSD is laid out in five sections, each but the first led by its
//! length, so everything not needed is skipped with a seek:
//!
//! ```text
//! header            26 bytes: "8BPS", version (1 PSD, 2 PSB), channels,
//!                   height, width, bits per channel, color mode
//! color mode data   (indexed and duotone palettes)
//! image resources   tagged blocks: the ICC profile (1039), EXIF (1058),
//!                   a small JPEG thumbnail (1036), and much else
//! layers and masks  usually most of the file; never read here
//! image data        the composite: one plane per channel, raw or
//!                   PackBits-compressed row by row
//! ```
//!
//! A 550 MB file with a 9,500 x 7,000 composite costs a few hundred KB of
//! memory: each row is unpacked into one buffer and added into a box
//! average at once (box downscaling), so the full-size picture never
//! exists in memory. RGB and grayscale at 8 or 16 bits are read; anything
//! else (CMYK, Lab, 32-bit) falls back to the embedded thumbnail, which
//! Photoshop writes as a JPEG of up to 160 px.
//!
//! Like every library file, only ever read.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use anyhow::{Context, Result, bail};
use image::RgbImage;

/// Resource ids (Adobe's "Image Resource IDs").
const RES_THUMBNAIL: u16 = 1036;
const RES_ICC: u16 = 1039;
const RES_EXIF: u16 = 1058;
/// Resources are small; anything claiming more is damaged.
const MAX_RESOURCE: u32 = 16 << 20;
/// The longest side of a PSD and of a PSB, and the most channels, by
/// Adobe's specification: past these the header is damaged, and would
/// have the reader ask for memory no picture needs.
const MAX_SIDE: u32 = 30_000;
const MAX_SIDE_BIG: u32 = 300_000;
const MAX_CHANNELS: u16 = 56;
/// Pixels in an embedded thumbnail (Photoshop's are 160 px long).
const MAX_THUMBNAIL: usize = 4_000_000;

/// What the header and resources say.
pub struct Info {
    pub width: u32,
    pub height: u32,
    pub icc: Option<Vec<u8>>,
    /// Raw TIFF-style EXIF, as `exif::Reader::read_raw` takes it.
    pub exif: Option<Vec<u8>>,
    /// The embedded thumbnail, a JPEG.
    thumbnail: Option<Vec<u8>>,
    channels: u16,
    depth: u16,
    mode: u16,
    /// PSB: wider lengths in two places.
    big: bool,
}

/// Color modes this reader decodes itself.
const MODE_GRAY: u16 = 1;
const MODE_RGB: u16 = 3;

fn u16_of(r: &mut impl Read) -> Result<u16> {
    let mut b = [0; 2];
    r.read_exact(&mut b)?;
    Ok(u16::from_be_bytes(b))
}
fn u32_of(r: &mut impl Read) -> Result<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}

/// Read the header and resources, leaving `r` at the layers section.
fn head(r: &mut (impl Read + Seek)) -> Result<Info> {
    let mut sig = [0; 4];
    r.read_exact(&mut sig)?;
    let version = u16_of(r)?;
    if &sig != b"8BPS" || !(1..=2).contains(&version) {
        bail!("not a Photoshop file");
    }
    r.seek(SeekFrom::Current(6))?; // reserved
    let channels = u16_of(r)?;
    let height = u32_of(r)?;
    let width = u32_of(r)?;
    let depth = u16_of(r)?;
    let mode = u16_of(r)?;
    if width == 0 || height == 0 || channels == 0 {
        bail!("damaged Photoshop file");
    }
    let side = if version == 2 { MAX_SIDE_BIG } else { MAX_SIDE };
    if width.max(height) > side || channels > MAX_CHANNELS {
        bail!("damaged Photoshop file: {width}x{height}, {channels} channels");
    }

    let palette = u32_of(r)?;
    r.seek(SeekFrom::Current(palette as i64))?;

    let mut info = Info {
        width,
        height,
        icc: None,
        exif: None,
        thumbnail: None,
        channels,
        depth,
        mode,
        big: version == 2,
    };
    // Resource blocks: "8BIM", id, a Pascal name padded to even length,
    // the data's length, the data padded to even length.
    let len = u32_of(r)? as u64;
    let end = r.stream_position()? + len;
    while r.stream_position()? + 12 <= end {
        let mut tag = [0; 4];
        r.read_exact(&mut tag)?;
        if &tag != b"8BIM" {
            break; // other tags exist in the wild; nothing we need follows
        }
        let id = u16_of(r)?;
        let mut n = [0; 1];
        r.read_exact(&mut n)?;
        let name = n[0] as i64;
        r.seek(SeekFrom::Current(name + (name + 1) % 2))?;
        let size = u32_of(r)?;
        if size > MAX_RESOURCE {
            break;
        }
        let padded = size as i64 + (size as i64 & 1);
        if matches!(id, RES_THUMBNAIL | RES_ICC | RES_EXIF) {
            let mut data = vec![0; size as usize];
            r.read_exact(&mut data)?;
            r.seek(SeekFrom::Current(padded - size as i64))?;
            match id {
                // A 28-byte header, then the JPEG.
                RES_THUMBNAIL if data.len() > 28 => info.thumbnail = Some(data.split_off(28)),
                RES_ICC => info.icc = Some(data),
                RES_EXIF => info.exif = Some(data),
                _ => {}
            }
        } else {
            r.seek(SeekFrom::Current(padded))?;
        }
    }
    r.seek(SeekFrom::Start(end))?;
    Ok(info)
}

/// Dimensions, color profile and EXIF, from the start of the file.
pub fn info(path: &Path) -> Result<Info> {
    head(&mut BufReader::new(File::open(path)?))
}

/// The composite, box-averaged to at least `target` px on its longer side
/// (or the full size, if smaller), with its ICC profile.
pub fn render(path: &Path, target: u32) -> Result<(RgbImage, Option<Vec<u8>>)> {
    let mut r = BufReader::with_capacity(1 << 20, File::open(path)?);
    let info = head(&mut r)?;
    let decodable = matches!(info.mode, MODE_GRAY | MODE_RGB)
        && matches!(info.depth, 8 | 16)
        && info.channels >= if info.mode == MODE_RGB { 3 } else { 1 };
    let composite = if decodable {
        composite(&mut r, &info, target)
    } else {
        Err(anyhow::anyhow!(
            "color mode {} at {} bits",
            info.mode,
            info.depth
        ))
    };
    match composite {
        Ok(img) => Ok((img, info.icc)),
        // No composite we can read: the small thumbnail beats nothing.
        Err(e) => {
            let jpeg = info.thumbnail.context(e)?;
            let h = turbojpeg::read_header(&jpeg)?;
            if h.width.saturating_mul(h.height) > MAX_THUMBNAIL {
                bail!("the thumbnail is too large: {}x{}", h.width, h.height);
            }
            let img = turbojpeg::decompress_image::<image::Rgb<u8>>(&jpeg)?;
            Ok((img, None))
        }
    }
}

/// Decode the image data section, which `r` is at the start of the layers
/// section before.
fn composite(r: &mut BufReader<File>, info: &Info, target: u32) -> Result<RgbImage> {
    let layers = if info.big {
        let mut b = [0; 8];
        r.read_exact(&mut b)?;
        u64::from_be_bytes(b)
    } else {
        u32_of(r)? as u64
    };
    r.seek(SeekFrom::Current(layers as i64))?;
    let compression = u16_of(r)?;

    let (w, h) = (info.width as usize, info.height as usize);
    let bytes = info.depth as usize / 8; // per sample
    let planes = if info.mode == MODE_RGB { 3 } else { 1 };

    // Box size: whole source pixels per output pixel, so the result is at
    // least `target` and the caller's resize does the last, small step.
    let s = (w.max(h) / target.max(1) as usize).max(1);
    let (ow, oh) = (w.div_ceil(s), h.div_ceil(s));
    let mut sums = vec![0u32; ow * oh * 3];

    let mut row = vec![0u8; w * bytes];
    let mut packed = Vec::new();
    // RLE: a table of every row's packed length (all channels, alpha too),
    // then the rows themselves, plane after plane.
    let lengths: Vec<u32> = match compression {
        0 => Vec::new(),
        1 => {
            let n = info.channels as usize * h;
            let mut t = Vec::with_capacity(n);
            for _ in 0..n {
                t.push(if info.big {
                    u32_of(r)?
                } else {
                    u16_of(r)? as u32
                });
            }
            t
        }
        other => bail!("compression {other} (zip) is not read"),
    };

    for plane in 0..planes {
        for y in 0..h {
            if compression == 0 {
                r.read_exact(&mut row)?;
            } else {
                // Packing at worst adds a byte for every 128; twice the row
                // is a damaged table, not a row.
                let len = lengths[plane * h + y] as usize;
                if len > 2 * row.len() + 16 {
                    bail!("damaged row table");
                }
                packed.resize(len, 0);
                r.read_exact(&mut packed)?;
                unpack_bits(&packed, &mut row)?;
            }
            let out = (y / s) * ow;
            for x in 0..w {
                // 16-bit samples are big-endian: the first byte is the high one.
                let v = row[x * bytes] as u32;
                let i = (out + x / s) * 3;
                if planes == 1 {
                    sums[i] += v;
                    sums[i + 1] += v;
                    sums[i + 2] += v;
                } else {
                    sums[i + plane] += v;
                }
            }
        }
    }

    // Divide each sum by its box's pixel count (the last row and column
    // of boxes may be cut short by the edge).
    let mut img = RgbImage::new(ow as u32, oh as u32);
    for oy in 0..oh {
        let bh = s.min(h - oy * s) as u32;
        for ox in 0..ow {
            let n = bh * s.min(w - ox * s) as u32;
            let i = (oy * ow + ox) * 3;
            img.put_pixel(
                ox as u32,
                oy as u32,
                image::Rgb([
                    (sums[i] / n) as u8,
                    (sums[i + 1] / n) as u8,
                    (sums[i + 2] / n) as u8,
                ]),
            );
        }
    }
    Ok(img)
}

/// PackBits, Apple's run-length scheme: a signed count byte, then either
/// count + 1 literal bytes (0 to 127) or one byte repeated 1 - count times
/// (-1 to -127); -128 is padding. `out` must come out exactly full.
fn unpack_bits(src: &[u8], out: &mut [u8]) -> Result<()> {
    let (mut i, mut o) = (0, 0);
    while i < src.len() && o < out.len() {
        let n = src[i] as i8;
        i += 1;
        if n >= 0 {
            let k = n as usize + 1;
            let (Some(from), Some(to)) = (src.get(i..i + k), out.get_mut(o..o + k)) else {
                bail!("damaged row");
            };
            to.copy_from_slice(from);
            i += k;
            o += k;
        } else if n != -128 {
            let k = 1 - n as isize;
            let (Some(&b), Some(to)) = (src.get(i), out.get_mut(o..o + k as usize)) else {
                bail!("damaged row");
            };
            to.fill(b);
            i += 1;
            o += k as usize;
        }
    }
    if o != out.len() {
        bail!("damaged row");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packbits() {
        // Apple's own example (TN1023).
        let src = [
            0xFE, 0xAA, 0x02, 0x80, 0x00, 0x2A, 0xFD, 0xAA, 0x03, 0x80, 0x00, 0x2A, 0x22, 0xF7,
            0xAA,
        ];
        let want = [
            0xAA, 0xAA, 0xAA, 0x80, 0x00, 0x2A, 0xAA, 0xAA, 0xAA, 0xAA, 0x80, 0x00, 0x2A, 0x22,
            0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
        ];
        let mut out = [0; 24];
        unpack_bits(&src, &mut out).unwrap();
        assert_eq!(out, want);
        assert!(unpack_bits(&src[..5], &mut out).is_err()); // cut short
    }

    /// A hand-made PSD: 4x2 RGB, RLE, one resource, no layers.
    fn tiny(path: &Path) {
        let mut f = Vec::new();
        f.extend_from_slice(b"8BPS\0\x01\0\0\0\0\0\0");
        f.extend_from_slice(&3u16.to_be_bytes()); // channels
        f.extend_from_slice(&2u32.to_be_bytes()); // height
        f.extend_from_slice(&4u32.to_be_bytes()); // width
        f.extend_from_slice(&8u16.to_be_bytes());
        f.extend_from_slice(&3u16.to_be_bytes()); // RGB
        f.extend_from_slice(&0u32.to_be_bytes()); // no palette
        // One resource: EXIF of 3 bytes (padded to 4), empty name.
        let res = b"8BIM\x04\x22\0\0\0\0\0\x03abc\0";
        f.extend_from_slice(&(res.len() as u32).to_be_bytes());
        f.extend_from_slice(res);
        f.extend_from_slice(&0u32.to_be_bytes()); // no layers
        f.extend_from_slice(&1u16.to_be_bytes()); // RLE
        // Each row: a run of 4 (count -3), 2 bytes packed.
        for _ in 0..6 {
            f.extend_from_slice(&2u16.to_be_bytes());
        }
        for v in [200u8, 100, 50] {
            for _ in 0..2 {
                f.extend_from_slice(&[0xFD, v]);
            }
        }
        std::fs::write(path, f).unwrap();
    }

    /// Sizes no picture has are refused before any memory is asked for: a
    /// header of four billion pixels a side, and a PSB row of 4 GB.
    #[test]
    fn a_damaged_header_or_row_table_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("t.psd");
        tiny(&p);
        let good = std::fs::read(&p).unwrap();
        // Channels at 12, height at 14, width at 18.
        for (at, bytes) in [
            (12, vec![0xFF; 2]),
            (14, vec![0xFF; 4]),
            (18, vec![0xFF; 4]),
        ] {
            let mut bad = good.clone();
            bad[at..at + bytes.len()].copy_from_slice(&bytes);
            std::fs::write(&p, bad).unwrap();
            assert!(info(&p).is_err());
            assert!(render(&p, 512).is_err());
        }
        // The six row lengths, 24 bytes before the end: the first one long.
        let mut bad = good.clone();
        let at = good.len() - 24;
        bad[at..at + 2].copy_from_slice(&[0xFF; 2]);
        std::fs::write(&p, bad).unwrap();
        let e = render(&p, 512).unwrap_err();
        assert!(format!("{e:#}").contains("row table"), "{e:#}");
    }

    #[test]
    fn reads_the_composite_and_resources() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("t.psd");
        tiny(&p);
        let i = info(&p).unwrap();
        assert_eq!((i.width, i.height), (4, 2));
        assert_eq!(i.exif.as_deref(), Some(b"abc".as_slice()));
        let (img, _) = render(&p, 512).unwrap();
        assert_eq!(img.dimensions(), (4, 2));
        assert_eq!(img.get_pixel(3, 1).0, [200, 100, 50]);
        // Boxed down: 2 px per box, the same color.
        let (img, _) = render(&p, 2).unwrap();
        assert_eq!(img.dimensions(), (2, 1));
        assert_eq!(img.get_pixel(1, 0).0, [200, 100, 50]);
    }
}
