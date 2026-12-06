//! The lens correction a camera maker stored in a raw file (photoRx 0.13.0,
//! `docs/briefs/export-and-corrections.md`), read for rx-develop's Lens step:
//!
//! - **Fujifilm RAF**: three tags in the RAF's own directory (0xF000, which
//!   rawler reads but does not hand out for a RAF): GeometricDistortion-
//!   Params (0xF00B), ChromaticAberrationParams (0xF00F) and
//!   VignettingParams (0xF010).
//! - **DNG**: OpcodeList3 (tag 51022), the opcodes the DNG specification
//!   runs on the finished picture: WarpRectilinear and FixVignetteRadial.
//!
//! Anything else, or a file without them: none, and the Lens step offers
//! its hand settings alone.

use rawler::formats::tiff::{IFD, Value};
use rawler::rawsource::RawSource;
use rx_develop::LensProfile;

/// Where a RAF keeps the offset of its own directory.
const RAF_DIRECTORY_POINTER: u64 = 100;
/// The RAF directory's tag that holds the others.
const FUJI_IFD: u16 = 0xF000;
const FUJI_DISTORTION: u16 = 0xF00B;
const FUJI_FRINGES: u16 = 0xF00F;
const FUJI_VIGNETTING: u16 = 0xF010;
/// A DNG's OpcodeList3.
const OPCODE_LIST_3: u16 = 51022;

/// The lens correction in a raw file's bytes, if it has one.
pub fn lens_profile(bytes: &[u8]) -> Option<LensProfile> {
    if bytes.starts_with(b"FUJIFILMCCD-RAW") {
        return fujifilm(bytes);
    }
    let src = RawSource::new_from_slice(bytes);
    let decoder = rawler::get_decoder(&src).ok()?;
    if decoder.format_hint() != rawler::decoders::FormatHint::DNG {
        return None;
    }
    // The opcodes live with the raw data, or (older writers) at the root.
    for which in [
        rawler::decoders::WellKnownIFD::Raw,
        rawler::decoders::WellKnownIFD::Root,
    ] {
        if let Ok(Some(ifd)) = decoder.ifd(which)
            && let Some(e) = ifd.get_entry(OPCODE_LIST_3)
            && let Value::Undefined(list) = &e.value
            && let Some(p) = LensProfile::dng_opcodes(list)
        {
            return Some(p);
        }
    }
    None
}

/// A RAF's three Fujifilm tags.
fn fujifilm(bytes: &[u8]) -> Option<LensProfile> {
    let at = RAF_DIRECTORY_POINTER as usize;
    let base = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?);
    let mut stream = std::io::Cursor::new(bytes);
    let ifd = IFD::new_root_with_correction(&mut stream, 0, base, 0, 10, &[FUJI_IFD]).ok()?;
    // Signed fractions, kept exact rather than through rawler's f32.
    let numbers = |tag: u16| -> Option<Vec<f64>> {
        match &ifd.get_entry_recursive(tag)?.value {
            Value::SRational(v) => Some(v.iter().map(|r| r.n as f64 / r.d as f64).collect()),
            Value::Rational(v) => Some(v.iter().map(|r| r.n as f64 / r.d as f64).collect()),
            _ => None,
        }
    };
    LensProfile::fujifilm(
        &numbers(FUJI_DISTORTION)?,
        &numbers(FUJI_FRINGES)?,
        &numbers(FUJI_VIGNETTING)?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Option<Vec<u8>> {
        std::fs::read(format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).ok()
    }

    #[test]
    fn the_x100v_raf_carries_vignetting_and_fringes() {
        let Some(b) = fixture("DSCF0734.RAF") else {
            eprintln!("skipped: run `just fixtures`");
            return;
        };
        let p = lens_profile(&b).expect("a profile");
        assert_eq!(p.knots.len(), 9);
        // Wide open, the X100V's corners lose about 30 % of the light.
        assert!((p.light[8] - 0.696).abs() < 0.01, "{:?}", p.light);
        assert!(p.warp[0][0] > 1.0 && p.warp[2][0] < 1.0);
    }

    #[test]
    fn the_pixel_dng_carries_a_warp() {
        let Some(b) = fixture("IMG_20190918_164153.dng") else {
            eprintln!("skipped: run `just fixtures`");
            return;
        };
        let p = lens_profile(&b).expect("a profile");
        assert!(p.warp[1].iter().any(|&v| (v - 1.0).abs() > 1e-4));
    }

    #[test]
    fn a_cr2_has_none() {
        let Some(b) = fixture("EOS_6D_RAW.CR2") else {
            return;
        };
        assert!(lens_profile(&b).is_none());
    }
}
