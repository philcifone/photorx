//! The slow half of developing: the sensor's data decoded, demosaiced,
//! cropped to the picture and turned upright, kept so the fast half
//! (`develop.rs`) can run again and again as settings change.
//!
//! What it keeps is camera color (the sensor's own red, green and blue,
//! not yet sRGB), linear, with the white balance the camera chose already
//! applied: demosaicing white-balanced data gives visibly cleaner edges
//! and less of X-Trans's "maze" pattern (compared on an X100V photo,
//! 2026-12-04), as darktable also does. Choosing another white balance
//! later is a multiplication by the ratio, so the slow half never repeats.

use rawler::RawImage;
use rawler::cfa::{CFA_COLOR_B, CFA_COLOR_G, CFA_COLOR_R};
use rawler::decoders::{RawDecodeParams, RawPhotometricInterpretation};
use rawler::imgop::chromatic_adaption::adapt_bradford;
use rawler::imgop::matrix::{multiply, normalize, pseudo_inverse};
use rawler::imgop::sensor::Demosaic;
use rawler::imgop::sensor::bayer::ppg::PPGDemosaic;
use rawler::imgop::sensor::xtrans::markesteijn::XTransMarkesteijnDemosaic;
use rawler::imgop::xyz::{Illuminant, SRGB_TO_XYZ_D65};
use rawler::imgop::{Dim2, Point, Rect};
use rawler::pixarray::{Color2D, PixF32};
use rawler::rawsource::RawSource;

use crate::{Error, Result, orient};

/// Stored samples are linear with 1.0 (the sensor's white, for the least
/// amplified channel) at this value, leaving room up to 4.0 for the
/// channels the white balance amplifies. 16384 steps to white is as fine
/// as the sensor's own 14 bits.
pub const SCALE: f32 = 16384.0;

/// A raw photo, decoded and demosaiced (see the module comment).
pub struct Sensor {
    pub(crate) width: usize,
    pub(crate) height: usize,
    /// Camera RGB, interleaved, rows top to bottom, upright; `SCALE` is 1.
    pub(crate) data: Vec<u16>,
    /// The camera's white balance as shot, as multipliers on its red, green
    /// and blue, the smallest 1. Each channel's data clips at its own
    /// multiplier (1.0 of sensor white times the gain it was given).
    pub(crate) as_shot: [f32; 3],
    /// White-balanced camera RGB to linear sRGB (D65).
    pub(crate) to_srgb: [[f32; 3]; 3],
    /// The camera's color matrix (XYZ to camera RGB) as the raw gives it,
    /// and its inverse: white balance as temperature and tint (`wb.rs`).
    pub(crate) xyz_to_cam: crate::wb::Matrix,
    pub(crate) cam_to_xyz: crate::wb::Matrix,
    pub(crate) make: String,
    pub(crate) model: String,
    /// The look it develops with: photoRx's own, or none at all for a
    /// linear DNG photoRx wrote (`dng::linear`), whose samples are a
    /// finished picture already.
    pub(crate) look: crate::develop::Look,
}

/// Size, camera and orientation, read without decoding the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// The developed picture's size, upright.
    pub width: usize,
    pub height: usize,
    /// The camera, as its maker names it (`Fujifilm`, `X100V`).
    pub make: String,
    pub model: String,
    /// The EXIF orientation the camera recorded (1 to 8), already applied
    /// to `width`, `height` and every picture this crate returns.
    pub orientation: u16,
}

fn rawler_error(e: impl std::fmt::Display) -> Error {
    Error(e.to_string())
}

/// The decoder for a file's bytes. Only what this crate reads gets as far
/// as rawler: a RAF by its magic, a CR2 or DNG as the TIFF it is. rawler
/// tries a dozen more formats, whose readers trust a damaged file more.
pub(crate) fn open(
    bytes: &[u8],
) -> Result<(RawSource, Box<dyn rawler::decoders::Decoder + 'static>)> {
    let not_ours = || Error("not a raw photo this version reads".into());
    let known: [&[u8]; 3] = [b"FUJIFILMCCD-RAW", b"II*\0", b"MM\0*"];
    if !known.iter().any(|magic| bytes.starts_with(magic)) {
        return Err(not_ours());
    }
    let src = RawSource::new_from_slice(bytes);
    // A panic inside rawler is a file it did not expect, as in `raw_image`.
    let decoder =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rawler::get_decoder(&src)))
            .map_err(|_| not_ours())?
            .map_err(|_| not_ours())?;
    // The decoder borrows nothing from `src` past this call (it keeps its
    // own copies of the parsed headers).
    Ok((src, decoder))
}

/// Which way up the camera was held. rawler leaves the image's own field
/// at "normal" for RAF and CR2 and keeps the EXIF value in the metadata,
/// so that comes first. Without the image (it could not be read), upright.
pub(crate) fn orientation(
    decoder: &dyn rawler::decoders::Decoder,
    src: &RawSource,
    raw: Option<&RawImage>,
) -> rawler::Orientation {
    decoder
        .raw_metadata(src, &RawDecodeParams::default())
        .ok()
        .and_then(|m| m.exif.orientation)
        .map(rawler::Orientation::from_u16)
        .filter(|o| *o != rawler::Orientation::Unknown)
        .unwrap_or(raw.map_or(rawler::Orientation::Normal, |r| r.orientation))
}

/// rawler's `raw_image` (`dummy`: the headers only, no samples), made
/// safe: a DNG rawler would misread is refused first (see
/// [`jxl_supported`]), and a panic inside rawler (it panics on some files
/// it does not expect rather than returning an error) becomes an error
/// like any other. Every call into rawler's image reading goes through
/// here.
pub(crate) fn raw_image(
    decoder: &dyn rawler::decoders::Decoder,
    src: &RawSource,
    dummy: bool,
) -> Result<RawImage> {
    if decoder.format_hint() == rawler::decoders::FormatHint::DNG {
        jxl_check(decoder)?;
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        decoder.raw_image(src, &RawDecodeParams::default(), dummy)
    }))
    .map_err(|_| Error("the raw could not be read (the decoder failed on it)".into()))?
    .map_err(rawler_error)
}

/// Where the picture lies inside the sensor's full data, and its size:
/// the camera's default crop if it gives one, else the active area.
fn picture_area(raw: &RawImage) -> Rect {
    let whole = Rect::new(Point::new(0, 0), Dim2::new(raw.width, raw.height));
    raw.crop_area.or(raw.active_area).unwrap_or(whole)
}

/// Read a raw's size, camera and orientation (tens of milliseconds).
pub fn probe(bytes: &[u8]) -> Result<Info> {
    let (src, decoder) = open(bytes)?;
    let raw = raw_image(decoder.as_ref(), &src, true)?;
    let area = picture_area(&raw);
    let turn = orientation(decoder.as_ref(), &src, Some(&raw));
    let (w, h) = if orient::swaps(turn) {
        (area.d.h, area.d.w)
    } else {
        (area.d.w, area.d.h)
    };
    Ok(Info {
        width: w,
        height: h,
        make: raw.clean_make.clone(),
        model: raw.clean_model.clone(),
        orientation: turn.to_u16(),
    })
}

/// The white balance the camera chose, smallest multiplier 1.
fn as_shot(raw: &RawImage) -> [f32; 3] {
    let wb = [raw.wb_coeffs[0], raw.wb_coeffs[1], raw.wb_coeffs[2]];
    if wb.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return [1.0; 3];
    }
    let least = wb[0].min(wb[1]).min(wb[2]);
    [wb[0] / least, wb[1] / least, wb[2] / least]
}

/// White-balanced camera RGB to linear sRGB, from the camera's color
/// matrix (XYZ to camera) for daylight, D65; a matrix for another light is
/// adapted to D65 first. Rows are normalized so that camera white is sRGB
/// white, the method dcraw made standard.
fn to_srgb(raw: &RawImage, analog: [f32; 3]) -> Result<([[f32; 3]; 3], crate::wb::Matrix)> {
    let (light, m) = raw
        .color_matrix_find_first([
            Illuminant::D65,
            Illuminant::D50,
            Illuminant::D55,
            Illuminant::D75,
            Illuminant::Daylight,
            Illuminant::Flash,
            Illuminant::A,
            Illuminant::B,
            Illuminant::C,
        ])
        .ok_or_else(|| Error("the camera's color matrix is unknown".into()))?;
    if m.len() != 9 {
        return Err(Error("a four-color sensor is not supported".into()));
    }
    // The DNG specification's XYZ to camera: AnalogBalance times the
    // color matrix (each camera channel's row scaled by its gain).
    let mut xyz_to_cam = [0, 1, 2].map(|r| [0, 1, 2].map(|c| m[r * 3 + c] * analog[r]));
    let as_given = xyz_to_cam.map(|row| row.map(|v| v as f64));
    if light != Illuminant::D65 {
        xyz_to_cam = adapt_bradford(&light, &Illuminant::D65, &xyz_to_cam);
    }
    let srgb_to_cam = normalize(multiply(&xyz_to_cam, &SRGB_TO_XYZ_D65));
    Ok((pseudo_inverse(srgb_to_cam), as_given))
}

/// A DNG's AnalogBalance: gains already applied to each channel before
/// the data was stored, which the color matrix has to be scaled by (DNG
/// specification, "Mapping Camera Color Space to CIE XYZ Space"). rawler
/// 0.8.0 reads the tag but leaves it out. Cameras' DNGs give 1, 1, 1; an
/// iPhone's ProRAW puts its white balance here (with an as-shot neutral
/// of 1, 1, 1), so without it the colors and the camera's temperature are
/// off. 1, 1, 1 for anything else.
fn analog_balance(decoder: &dyn rawler::decoders::Decoder) -> [f32; 3] {
    use rawler::decoders::{FormatHint, WellKnownIFD};
    if decoder.format_hint() != FormatHint::DNG {
        return [1.0; 3];
    }
    decoder
        .ifd(WellKnownIFD::Root)
        .ok()
        .flatten()
        .and_then(|ifd| {
            let e = ifd.get_entry(rawler::tags::DngTag::AnalogBalance)?;
            let v = [0, 1, 2].map(|i| e.value.force_f32(i));
            (e.count() == 3 && v.iter().all(|g| g.is_finite() && *g > 0.0)).then_some(v)
        })
        .unwrap_or([1.0; 3])
}

/// Whether rawler 0.8.0 reads a DNG's data compression at this depth.
/// Its JPEG XL reader gets samples back scaled to 16 bits whatever the
/// DNG says, so a 10-bit stream (an iPhone 17's ProRAW saved as "JPEG-XL
/// Lossless") comes out 64 times too bright and overruns the DNG's
/// linearization table (a panic). 8 and 16 bits read correctly.
fn jxl_supported(compression: u32, bits: u32) -> bool {
    // 52546: JPEG XL (DNG 1.7).
    compression != 52546 || bits == 8 || bits == 16
}

/// An error, before decoding, for a DNG rawler would misread (see
/// [`jxl_supported`]).
fn jxl_check(decoder: &dyn rawler::decoders::Decoder) -> Result<()> {
    use rawler::decoders::WellKnownIFD;
    use rawler::tags::TiffCommonTag;
    let Ok(Some(ifd)) = decoder.ifd(WellKnownIFD::Raw) else {
        return Ok(());
    };
    let tag = |t| ifd.get_entry(t).map(|e| e.force_u32(0));
    let compression = tag(TiffCommonTag::Compression).unwrap_or(1);
    let bits = tag(TiffCommonTag::BitsPerSample).unwrap_or(16);
    if jxl_supported(compression, bits) {
        Ok(())
    } else {
        Err(Error(format!(
            "a {bits}-bit JPEG XL DNG cannot be read yet (an iPhone's ProRAW \
             reads when saved as JPEG Lossless)"
        )))
    }
}

/// Whether a DNG is a finished picture photoRx wrote (`dng::linear`),
/// by the camera name it gives.
fn is_photorx_linear(decoder: &dyn rawler::decoders::Decoder) -> bool {
    use rawler::decoders::WellKnownIFD;
    decoder
        .ifd(WellKnownIFD::Root)
        .ok()
        .flatten()
        .and_then(|ifd| {
            ifd.get_entry(rawler::tags::DngTag::UniqueCameraModel)
                .and_then(|e| e.value.as_string().cloned())
        })
        .is_some_and(|m| m.trim_end_matches('\0') == crate::dng::LINEAR_CAMERA)
}

/// Put a DNG's color filter pattern back where it belongs.
///
/// A DNG states the pattern from the corner of its active area, not of
/// the whole sensor data. rawler 0.8.0's DNG reader means to move it back
/// to the data's corner but moves it the same way again instead, so the
/// pattern ends up twice the offset away from where it should be. A
/// Bayer sensor's 2x2 pattern usually survives (an even offset), an
/// X-Trans 6x6 one does not: every DNG made from a RAF (rawler's own,
/// dnglab's, Adobe's) developed with its colors swapped. Moving it back
/// by twice the offset undoes both. rawler is pinned exactly, so this
/// cannot go wrong under us; a fixed rawler means removing it, which the
/// fixture test of a RAF rewritten as DNG will say.
fn dng_pattern_fix(raw: &mut RawImage) {
    let Some(area) = raw.active_area else { return };
    if let RawPhotometricInterpretation::Cfa(config) = &mut raw.photometric {
        let (w, h) = (config.cfa.width, config.cfa.height);
        if w == 0 || h == 0 {
            return;
        }
        let back = |offset: usize, n: usize| (n - (2 * offset) % n) % n;
        config.cfa = config.cfa.shift(back(area.p.x, w), back(area.p.y, h));
    }
}

/// Linear floats (0 to 1 of sensor white, white-balanced) to stored
/// samples.
fn store(v: f32) -> u16 {
    ((v * SCALE).clamp(0.0, 65535.0) + 0.5) as u16
}

impl Sensor {
    /// Decode and demosaic a raw file (a second or more for a large photo;
    /// see the crate's documentation for figures).
    pub fn decode(bytes: &[u8]) -> Result<Sensor> {
        let (src, decoder) = open(bytes)?;
        let mut raw = raw_image(decoder.as_ref(), &src, false)?;
        if raw.fuji_rotation_width.is_some() {
            return Err(Error(
                "Fujifilm's rotated sensors (the S-series) are not supported".into(),
            ));
        }
        let dng = decoder.format_hint() == rawler::decoders::FormatHint::DNG;
        if dng {
            dng_pattern_fix(&mut raw);
        }
        let finished = dng && is_photorx_linear(decoder.as_ref());
        // Black level off, then 0 to 1 of the sensor's white.
        raw.apply_scaling().map_err(rawler_error)?;
        let as_shot = as_shot(&raw);
        let turn = orientation(decoder.as_ref(), &src, Some(&raw));
        let (to_srgb, xyz_to_cam) = to_srgb(&raw, analog_balance(decoder.as_ref()))?;
        let cam_to_xyz = crate::wb::invert(&xyz_to_cam)
            .ok_or_else(|| Error("the camera's color matrix cannot be inverted".into()))?;
        let area = picture_area(&raw);
        let rgb: Color2D<f32, 3> = match raw.photometric.clone() {
            RawPhotometricInterpretation::Cfa(config) if raw.cpp == 1 && config.cfa.is_rgb() => {
                let mut flat = raw.data.as_f32().into_owned();
                raw.data = rawler::RawImageData::Integer(Vec::new()); // free it
                // White balance first: each photosite by its own color.
                let gain = |c: usize| match c {
                    CFA_COLOR_R => as_shot[0],
                    CFA_COLOR_G => as_shot[1],
                    CFA_COLOR_B => as_shot[2],
                    _ => 1.0,
                };
                for (r, row) in flat.chunks_exact_mut(raw.width).enumerate() {
                    for (c, v) in row.iter_mut().enumerate() {
                        *v *= gain(config.cfa.color_at(r, c));
                    }
                }
                let pixels = PixF32::new_with(flat, raw.width, raw.height);
                let whole = pixels.rect();
                let active = raw.active_area.unwrap_or(whole);
                let rgb = match config.sensor {
                    rawler::imgop::sensor::SensorType::Xtrans => {
                        XTransMarkesteijnDemosaic::new_pass_3().demosaic(
                            &pixels,
                            &config.cfa,
                            &config.colors,
                            active,
                        )
                    }
                    rawler::imgop::sensor::SensorType::Bayer => {
                        PPGDemosaic::new().demosaic(&pixels, &config.cfa, &config.colors, active)
                    }
                    #[allow(unreachable_patterns)]
                    _ => return Err(Error("this sensor layout is not supported".into())),
                };
                // The demosaiced picture covers the active area; the crop is
                // inside it.
                cut(rgb, area, active)?
            }
            RawPhotometricInterpretation::LinearRaw if raw.cpp == 3 => {
                // Already RGB (a linear DNG): only the white balance.
                let flat = raw.data.as_f32();
                let px: Vec<[f32; 3]> = flat
                    .chunks_exact(3)
                    .map(|p| [p[0] * as_shot[0], p[1] * as_shot[1], p[2] * as_shot[2]])
                    .collect();
                let whole = Rect::new(Point::new(0, 0), Dim2::new(raw.width, raw.height));
                cut(Color2D::new_with(px, raw.width, raw.height), area, whole)?
            }
            _ => return Err(Error("this raw's sensor layout is not supported".into())),
        };
        let (w, h) = (rgb.dim().w, rgb.dim().h);
        let mut data = Vec::with_capacity(w * h * 3);
        for p in rgb.into_inner() {
            data.extend([store(p[0]), store(p[1]), store(p[2])]);
        }
        let (data, width, height) = orient::upright::<u16, 3>(data, w, h, turn);
        Ok(Sensor {
            width,
            height,
            data,
            as_shot,
            to_srgb,
            xyz_to_cam,
            cam_to_xyz,
            make: raw.clean_make,
            model: raw.clean_model,
            look: if finished {
                crate::develop::PLAIN
            } else {
                crate::develop::LOOK_1
            },
        })
    }

    /// The developed picture's size, upright.
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The camera, as its maker names it.
    pub fn make(&self) -> &str {
        &self.make
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    /// The camera's own white balance as temperature (kelvin) and tint,
    /// where the sliders start. None if the camera's numbers make no sense.
    pub fn as_shot_white(&self) -> Option<(f64, f64)> {
        crate::wb::temperature_of(&self.cam_to_xyz, self.as_shot.map(|v| v as f64))
    }

    /// The white balance that makes the spot at (`x`, `y`) neutral grey, as
    /// temperature and tint: the gray-point picker. `x` and `y` are shares
    /// (0 to 1) of the developed, upright picture; the spot is a small
    /// square around them (half a percent of the long side, at least 2
    /// pixels each way), its clipped pixels left out, since a clipped
    /// channel no longer says what color the light was. None if the whole
    /// spot is clipped or black.
    pub fn neutral_at(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let r = (self.width.max(self.height) / 200).max(2);
        let cx = ((x.clamp(0.0, 1.0) * self.width as f64) as usize).min(self.width - 1);
        let cy = ((y.clamp(0.0, 1.0) * self.height as f64) as usize).min(self.height - 1);
        let (x0, x1) = (cx.saturating_sub(r), (cx + r + 1).min(self.width));
        let (y0, y1) = (cy.saturating_sub(r), (cy + r + 1).min(self.height));
        let mut sum = [0f64; 3];
        let mut n = 0usize;
        for yy in y0..y1 {
            for p in
                self.data[(yy * self.width + x0) * 3..(yy * self.width + x1) * 3].chunks_exact(3)
            {
                let v = [
                    p[0] as f32 / SCALE,
                    p[1] as f32 / SCALE,
                    p[2] as f32 / SCALE,
                ];
                // Clipped: a channel at 98% of its own clip point.
                if (0..3).any(|c| v[c] >= 0.98 * self.as_shot[c]) {
                    continue;
                }
                for c in 0..3 {
                    sum[c] += v[c] as f64;
                }
                n += 1;
            }
        }
        if n == 0 || !sum.iter().all(|v| *v > 0.0) {
            return None;
        }
        // The spot in the camera's own terms (the as-shot balance taken
        // off); the multipliers that make it neutral are its inverse.
        let raw = [0, 1, 2].map(|c| sum[c] / n as f64 / self.as_shot[c] as f64);
        crate::wb::temperature_of(&self.cam_to_xyz, raw.map(|v| 1.0 / v))
    }

    /// Bytes held, for a cache that counts what it keeps.
    pub fn memory(&self) -> usize {
        self.data.len() * 2
    }

    /// A sensor from samples already in memory, for tests of the fast half.
    #[cfg(test)]
    pub(crate) fn from_parts(
        width: usize,
        height: usize,
        data: Vec<u16>,
        as_shot: [f32; 3],
    ) -> Sensor {
        Sensor {
            width,
            height,
            data,
            as_shot,
            to_srgb: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            xyz_to_cam: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            cam_to_xyz: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            make: String::new(),
            model: String::new(),
            look: crate::develop::LOOK_1,
        }
    }
}

/// `rgb` (covering `within`, in sensor coordinates) cut down to `area`.
fn cut(rgb: Color2D<f32, 3>, area: Rect, within: Rect) -> Result<Color2D<f32, 3>> {
    let inside = area.p.x >= within.p.x
        && area.p.y >= within.p.y
        && area.p.x + area.d.w <= within.p.x + within.d.w
        && area.p.y + area.d.h <= within.p.y + within.d.h;
    if !inside {
        // A crop the camera says lies outside its own data: keep it all.
        return Ok(rgb);
    }
    let local = area.adapt(&within);
    if local.d == rgb.dim() {
        return Ok(rgb);
    }
    if local.d.w == 0 || local.d.h == 0 {
        return Err(Error("the raw's picture area is empty".into()));
    }
    Ok(rgb.crop(local))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_jpeg_xl_at_odd_depths_is_refused() {
        // Uncompressed, lossless JPEG: any depth.
        assert!(jxl_supported(1, 10) && jxl_supported(7, 10) && jxl_supported(7, 14));
        // JPEG XL: 8 and 16 bits, not an iPhone 17's 10.
        assert!(jxl_supported(52546, 8) && jxl_supported(52546, 16));
        assert!(!jxl_supported(52546, 10) && !jxl_supported(52546, 12));
    }
}
