//! Writing DNG (photoRx SPEC D-60): the open raw format other editors
//! (Lightroom, darktable, RawTherapee) read.
//!
//! Two kinds, one meaning ("the picture as you see it, as a DNG another
//! editor can develop further"):
//!
//! - [`from_raw`]: a raw as the camera made it, rewritten as DNG by
//!   rawler (dnglab's converter): the sensor's mosaic kept, lossless,
//!   with the camera's color matrices, white balance and metadata
//!   (location included). The original file is not embedded. For a raw
//!   nobody has edited.
//! - [`linear`]: a finished picture (an edit, raw or not) as a *linear*
//!   DNG: already RGB, 16 bits, lossless. The samples are the picture's
//!   sRGB light undone to linear, and the color matrix says "these are
//!   sRGB primaries, D65 white", so another editor starts from exactly
//!   what photoRx showed, with the room 16 bits give to push it further.
//!   glitchRx writes its 16-bit pictures the same way.
//!
//! A linear DNG also says to apply no tone curve of the reader's own
//! (an identity `ProfileToneCurve`, which Lightroom and Camera Raw honor),
//! so it opens looking as it was exported rather than with a second
//! contrast curve on top.

use std::io::Cursor;

use rawler::decoders::RawDecodeParams;
use rawler::dng::convert::{ConvertParams, convert_raw_source};
use rawler::dng::writer::DngWriter;
use rawler::dng::{DNG_VERSION_V1_4, DngCompression};
use rawler::formats::tiff::SRational;
use rawler::imgop::xyz::{Illuminant, XYZ_TO_SRGB_D65};
use rawler::rawsource::RawSource;
use rawler::tags::{DngTag, ExifTag, TiffCommonTag};

use crate::{Error, Picture, Result};

/// The name a linear DNG gives as its camera, so no reader mistakes its
/// sRGB samples for a real camera's and applies that camera's profile.
pub const LINEAR_CAMERA: &str = "photoRx linear sRGB";

/// The long side of the small JPEG a linear DNG carries for file browsers
/// (and for photoRx's own grid).
const PREVIEW_SIDE: usize = 1024;

/// rawler's preview quality (0 to 1), as its converter uses.
const PREVIEW_QUALITY: f32 = 0.75;

fn dng_error(e: impl std::fmt::Display) -> Error {
    Error(format!("the DNG could not be written: {e}"))
}

/// A raw file (RAF, CR2, DNG, ...) rewritten as a raw DNG: the sensor's
/// data as it is, lossless, with the camera's metadata. `file_name` is
/// the original's name, recorded in the DNG; `software` names the writer.
pub fn from_raw(bytes: &[u8], file_name: &str, software: &str) -> Result<Vec<u8>> {
    let src = RawSource::new_from_slice(bytes);
    // Lossless, with a preview and a thumbnail, the original left out
    // (embedding it would double the size).
    let params = ConvertParams::default()
        .with_embedded(false)
        .with_software(software.to_string());
    let mut out = Cursor::new(Vec::new());
    convert_raw_source(&src, &mut out, file_name, &params).map_err(dng_error)?;
    Ok(out.into_inner())
}

/// The sRGB curve undone (IEC 61966-2-1), for every 16-bit value: sRGB
/// samples to linear ones. With this crate's own `pow`, so the table is
/// the same on every machine.
fn linear_table() -> Vec<u16> {
    (0..=u16::MAX)
        .map(|v| {
            let e = v as f64 / 65535.0;
            let l = if e <= 0.04045 {
                e / 12.92
            } else {
                crate::math::pow((e + 0.055) / 1.055, 2.4)
            };
            (l * 65535.0 + 0.5).clamp(0.0, 65535.0) as u16
        })
        .collect()
}

/// An 8-bit copy of the picture no more than `side` pixels on its long
/// side, each pixel the average of a whole block (the preview).
fn small_rgb8(p: &Picture, side: usize) -> image::RgbImage {
    let k = p.width.max(p.height).div_ceil(side).max(1);
    let (w, h) = ((p.width / k).max(1), (p.height / k).max(1));
    let mut out = Vec::with_capacity(w * h * 3);
    for by in 0..h {
        for bx in 0..w {
            let mut sum = [0u64; 3];
            for y in by * k..(by * k + k).min(p.height) {
                let row = &p.samples[(y * p.width + bx * k) * 3..];
                for px in row[..k.min(p.width - bx * k) * 3].chunks_exact(3) {
                    for c in 0..3 {
                        sum[c] += px[c] as u64;
                    }
                }
            }
            let n = (k.min(p.height - by * k) * k.min(p.width - bx * k)) as u64;
            // 16 bits to 8, rounded: / 257.
            out.extend(sum.map(|s| ((s / n + 128) / 257) as u8));
        }
    }
    image::RgbImage::from_raw(w as u32, h as u32, out).expect("the size matches")
}

/// A finished 16-bit sRGB picture as a linear DNG. `source` is the raw it
/// came from, if any: its camera metadata (date, exposure, lens,
/// location) is copied in; the picture's own size and orientation (it is
/// upright) replace the raw's. `software` names the writer.
pub fn linear(picture: &Picture, source: Option<&[u8]>, software: &str) -> Result<Vec<u8>> {
    let (w, h) = (picture.width, picture.height);
    if w == 0 || h == 0 || picture.samples.len() != w * h * 3 {
        return Err(Error(
            "the picture's size does not match its samples".into(),
        ));
    }
    let table = linear_table();
    let data: Vec<u16> = picture.samples.iter().map(|v| table[*v as usize]).collect();

    let mut out = Cursor::new(Vec::new());
    let mut dng = DngWriter::new(&mut out, DNG_VERSION_V1_4).map_err(dng_error)?;

    // The picture: RGB, white balanced already (AsShotNeutral 1, 1, 1),
    // lossless JPEG in tiles.
    let mut raw = dng.subframe(0);
    raw.rgb_image_u16(&data, w, h, DngCompression::Lossless, 1)
        .map_err(dng_error)?;
    raw.finalize().map_err(dng_error)?;
    drop(data);

    // A small preview for file browsers, and the thumbnail in the root.
    let small = image::DynamicImage::ImageRgb8(small_rgb8(picture, PREVIEW_SIDE));
    let mut preview = dng.subframe(1);
    preview
        .preview(&small, PREVIEW_QUALITY)
        .map_err(dng_error)?;
    preview.finalize().map_err(dng_error)?;
    dng.thumbnail(&small).map_err(dng_error)?;

    // The camera's metadata, when the picture came from a raw.
    if let Some(bytes) = source {
        let src = RawSource::new_from_slice(bytes);
        if let Ok(decoder) = rawler::get_decoder(&src) {
            let params = RawDecodeParams::default();
            if let Ok(meta) = decoder.raw_metadata(&src, &params) {
                dng.load_metadata(&meta).map_err(dng_error)?;
            }
            if let Ok(r) = crate::sensor::raw_image(decoder.as_ref(), &src, true) {
                dng.root_ifd_mut()
                    .add_tag(TiffCommonTag::Make, r.clean_make.as_str());
                dng.root_ifd_mut()
                    .add_tag(TiffCommonTag::Model, r.clean_model.as_str());
            }
        }
    }

    // Color: sRGB primaries, D65 white. The DNG color matrix maps XYZ to
    // the "camera", here linear sRGB, so it is the standard XYZ to sRGB
    // matrix, in ten-thousandths.
    let matrix: Vec<SRational> = XYZ_TO_SRGB_D65
        .iter()
        .flatten()
        .map(|v| SRational::new((v * 10_000.0).round() as i32, 10_000))
        .collect();
    dng.color_matrix(1, Illuminant::D65, matrix.as_slice());
    let root = dng.root_ifd_mut();
    root.add_tag(DngTag::UniqueCameraModel, LINEAR_CAMERA);
    root.add_tag(DngTag::ProfileName, LINEAR_CAMERA);
    // No tone curve of the reader's own: (0, 0) to (1, 1).
    root.add_tag(DngTag::ProfileToneCurve, &[0.0f32, 0.0, 1.0, 1.0][..]);
    // Black is black already: no automatic black subtraction.
    root.add_tag(DngTag::DefaultBlackRender, 1u32);
    // Upright: the raw's own orientation was applied while developing.
    root.add_tag(ExifTag::Orientation, 1u16);
    root.add_tag(TiffCommonTag::Software, software);
    dng.close().map_err(dng_error)?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sensor;

    /// A small picture: a ramp across, three colors down.
    fn ramp(w: usize, h: usize) -> Picture {
        let mut samples = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let v = (x * 65535 / (w - 1)) as u16;
                samples.extend(match y % 3 {
                    0 => [v, v, v],
                    1 => [v, v / 2, 0],
                    _ => [0, v / 3, v],
                });
            }
        }
        Picture {
            width: w,
            height: h,
            samples,
        }
    }

    #[test]
    fn the_table_undoes_srgb() {
        let t = linear_table();
        assert_eq!(t[0], 0);
        assert_eq!(t[65535], 65535);
        // Mid grey (sRGB 0.5) is about 21.4% of the light.
        let mid = t[32768] as f64 / 65535.0;
        assert!((mid - 0.2140).abs() < 0.001, "{mid}");
        assert!(t.windows(2).all(|p| p[0] <= p[1]));
    }

    #[test]
    fn a_linear_dng_reads_back_as_the_same_light() {
        let p = ramp(70, 33);
        let bytes = linear(&p, None, "photoRx test").unwrap();
        assert_eq!(&bytes[..2], b"II");
        // Read by rawler, as any DNG: RGB, the size kept, white balance
        // neutral, and sRGB as its color.
        let s = Sensor::decode(&bytes).unwrap();
        assert_eq!((s.width(), s.height()), (70, 33));
        assert_eq!(s.make(), "");
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|c| (a[c] - b[c]).abs() < 0.002);
        assert!(near(s.as_shot, [1.0; 3]), "{:?}", s.as_shot);
        for (r, row) in s.to_srgb.iter().enumerate() {
            let mut one = [0.0; 3];
            one[r] = 1.0;
            assert!(near(*row, one), "{:?}", s.to_srgb);
        }
        // Lossless: the samples are the table's, exactly.
        let t = linear_table();
        let want: Vec<u16> = p.samples.iter().map(|v| t[*v as usize]).collect();
        let src = RawSource::new_from_slice(&bytes);
        let raw = rawler::get_decoder(&src)
            .unwrap()
            .raw_image(&src, &RawDecodeParams::default(), false)
            .unwrap();
        match raw.data {
            rawler::RawImageData::Integer(got) => assert!(got == want),
            _ => panic!("float data"),
        }
    }

    #[test]
    fn photorx_develops_its_own_linear_dng_as_it_went_in() {
        let p = ramp(90, 30);
        let back = Sensor::decode(&linear(&p, None, "photoRx test").unwrap())
            .unwrap()
            .render(&crate::Develop::default(), None)
            .unwrap();
        // Within a few 16-bit levels: linear 16 bits loses a little in the
        // deepest shadows, and the curve is a table.
        let worst = p
            .samples
            .iter()
            .zip(&back.samples)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst < 300, "{worst}");
    }

    #[test]
    fn the_preview_is_small_and_averaged() {
        let p = ramp(3000, 9);
        let s = small_rgb8(&p, 1024);
        assert_eq!((s.width(), s.height()), (1000, 3));
        assert_eq!(s.get_pixel(0, 0).0, [0, 0, 0]);
        // Each 3x3 block averages a grey, an orange and a blue row: red is
        // full in two of the three.
        assert_eq!(s.get_pixel(999, 0).0[0], 170);
    }
}
