//! rx-raw: raw photos for photoRx and glitchRx (photoRx SPEC D-48, D-60,
//! `docs/briefs/raw-and-dng.md`).
//!
//! Reads Fujifilm RAF (X-Trans included), Canon CR2 and DNG, through
//! rawler (the decoder behind dnglab), and develops them itself into a
//! 16-bit sRGB picture: rawler's own developing is a quick look (a soft
//! X-Trans demosaic, highlights cut off, no tone curve).
//!
//! Developing comes in two halves, so an editor can move a slider without
//! repeating the slow part:
//!
//! - [`Sensor::decode`]: decode, demosaic (Markesteijn's method, 3 passes,
//!   for X-Trans; PPG for Bayer sensors), crop to the picture, turn
//!   upright. About 1.3 s for a 26 MP X-Trans RAF on 16 threads, 2.8 s on
//!   4; a CR2 is much quicker. The result holds 6 bytes a pixel (156 MB
//!   at 26 MP); decoding peaks near 0.9 GB.
//! - [`Sensor::render`]: white balance, highlights, color, exposure and
//!   the tone curve, at any size, from the kept data.
//!
//! Every picture this crate returns ([`Picture`]) is the layout glitchRx's
//! `Raster16` takes as it is: native `u16` samples, R, G, B interleaved,
//! pixels left to right, rows top to bottom, no padding, upright, in sRGB
//! (sRGB primaries, D65 white, the sRGB curve), so no ICC profile is
//! needed.
//!
//! **The same bytes everywhere.** Decoding is integer work; demosaicing
//! and developing use only basic float operations (`+ - * /`, no fused
//! multiply-add, this crate's own `pow`), and threads split the work into
//! independent pieces. So a raw and its settings give the same picture on
//! every machine; the tests hold golden hashes of the fixtures' pictures.
//! rawler is pinned to an exact version for the same reason.

mod curve;
mod denoise;
mod develop;
pub mod dng;
mod lens;
mod math;
mod orient;
mod points;
mod rebuild;
mod sensor;
pub mod wb;

#[doc(hidden)]
pub use curve::Shape;
pub use develop::{Develop, VERSION};
#[doc(hidden)]
pub use develop::{LOOK_1, Look};
pub use lens::lens_profile;
pub use points::Points;
pub use sensor::{Info, Sensor, probe};

use rawler::decoders::RawDecodeParams;
use rawler::rawsource::RawSource;

/// What went wrong, in a sentence fit to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// A developed picture, 16 bits (see the crate's documentation for the
/// layout).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// `width * height * 3` samples.
    pub samples: Vec<u16>,
}

/// The picture the camera stored inside the raw (a JPEG, decoded), upright.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub width: usize,
    pub height: usize,
    /// 8-bit RGB, interleaved, rows top to bottom.
    pub rgb: Vec<u8>,
}

/// Decode and develop a raw in one call, at full size.
pub fn develop(bytes: &[u8], settings: &Develop) -> Result<Picture> {
    settings.check()?;
    Sensor::decode(bytes)?.render(settings, None)
}

/// The largest picture the camera stored inside the raw, if any (tens of
/// milliseconds: no raw decoding). A RAF's and a CR2's are JPEGs the
/// camera made with its own look; a phone's DNG may have none.
pub fn preview(bytes: &[u8]) -> Result<Option<Preview>> {
    let src = RawSource::new_from_slice(bytes);
    let decoder = rawler::get_decoder(&src)
        .map_err(|_| Error("not a raw photo this version reads".into()))?;
    let params = RawDecodeParams::default();
    let image = match decoder.preview_image(&src, &params) {
        Ok(Some(i)) => Some(i),
        _ => decoder.thumbnail_image(&src, &params).ok().flatten(),
    };
    let Some(image) = image else {
        return Ok(None);
    };
    let raw = sensor::raw_image(decoder.as_ref(), &src, true).ok();
    let orientation = sensor::orientation(decoder.as_ref(), &src, raw.as_ref());
    let rgb = image.to_rgb8();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    let (rgb, width, height) = orient::upright::<u8, 3>(rgb.into_raw(), w, h, orientation);
    Ok(Some(Preview { width, height, rgb }))
}
