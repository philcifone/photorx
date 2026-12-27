//! The three CC0 raws (`fixtures/README.md`): decoding, developing and the
//! promise of the same bytes everywhere. Each test says "skipped" and
//! passes when its fixture has not been downloaded (`just fixtures`).

use rx_raw::{Develop, Sensor};

const RAF: &str = "DSCF0734.RAF";
const CR2: &str = "EOS_6D_RAW.CR2";
const DNG: &str = "IMG_20190918_164153.dng";

fn fixture(name: &str) -> Option<Vec<u8>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    match std::fs::read(&path) {
        Ok(b) => Some(b),
        Err(_) => {
            eprintln!("skipped: {name} not downloaded (just fixtures)");
            None
        }
    }
}

/// A picture's fingerprint: its size and a hash of its samples.
fn fingerprint(p: &rx_raw::Picture) -> String {
    let mut h = blake3::Hasher::new();
    for s in &p.samples {
        h.update(&s.to_le_bytes());
    }
    format!("{}x{} {}", p.width, p.height, &h.finalize().to_hex()[..16])
}

/// Decoded, the size the header promised, developed at preview size to
/// the golden fingerprints: versions 1 and 2, which look the same (an old
/// edit must never change), then versions 3 and 4.
fn develops_to(name: &str, size: (usize, usize), golden: [&str; 3]) {
    let Some(bytes) = fixture(name) else { return };
    let info = rx_raw::probe(&bytes).unwrap();
    assert_eq!((info.width, info.height), size, "{name}: header");
    let s = Sensor::decode(&bytes).unwrap();
    assert_eq!((s.width(), s.height()), size, "{name}: decoded");
    let by = |version| {
        let d = Develop {
            version,
            ..Develop::default()
        };
        fingerprint(&s.render(&d, Some(800)).unwrap())
    };
    assert_eq!(by(1), golden[0], "{name}: version 1's picture changed");
    assert_eq!(by(2), golden[0], "{name}: version 2's picture changed");
    assert_eq!(by(3), golden[1], "{name}: version 3's picture changed");
    assert_eq!(by(4), golden[2], "{name}: version 4's picture changed");
}

#[test]
fn an_x_trans_raf_develops_the_same_everywhere() {
    develops_to(
        RAF,
        (6240, 4160),
        [
            "892x595 00d83ba851cc55e9",
            "892x595 418b1c51ca0fb033",
            "892x595 25c3fcbcffa335c8",
        ],
    );
}

#[test]
fn a_canon_cr2_develops_the_same_everywhere() {
    develops_to(
        CR2,
        (5472, 3648),
        [
            "912x608 4e145534eff4f7d9",
            "912x608 8cd231ba74fb7c1a",
            "912x608 2f273f78e146d770",
        ],
    );
}

#[test]
fn a_phone_s_dng_develops_the_same_everywhere() {
    develops_to(
        DNG,
        (4016, 3008),
        [
            "804x602 45202094fd7ed3f0",
            "804x602 2661f6b625d0411d",
            "804x602 274a5ce7b436d501",
        ],
    );
}

#[test]
fn the_number_of_threads_changes_nothing() {
    let Some(bytes) = fixture(CR2) else { return };
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                let s = Sensor::decode(&bytes).unwrap();
                let settings = Develop {
                    exposure: 0.5,
                    highlights: 40.0,
                    ..Develop::default()
                };
                fingerprint(&s.render(&settings, Some(600)).unwrap())
            })
    };
    assert_eq!(run(1), run(3));
}

#[test]
fn the_camera_s_own_pictures_come_out_upright() {
    for name in [RAF, CR2] {
        let Some(bytes) = fixture(name) else { continue };
        let p = rx_raw::preview(&bytes).unwrap().expect("a preview");
        assert!(p.width > p.height, "{name}: a landscape photo");
        assert_eq!(p.rgb.len(), p.width * p.height * 3);
    }
}

#[test]
fn other_files_are_refused_politely() {
    let err = rx_raw::probe(b"\xff\xd8\xff\xe0 a jpeg, not a raw").unwrap_err();
    assert_eq!(err.to_string(), "not a raw photo this version reads");
    assert!(Sensor::decode(&[]).is_err());
}

/// The camera's white balance read back as temperature and tint is a
/// daylight-ish light for these outdoor photos, and setting exactly that
/// develops (almost) exactly as shot.
#[test]
fn the_camera_s_white_balance_reads_as_a_temperature() {
    for name in [RAF, CR2, DNG] {
        let Some(bytes) = fixture(name) else { return };
        let s = Sensor::decode(&bytes).unwrap();
        let (t, tint) = s.as_shot_white().unwrap();
        eprintln!("{name}: as shot {t:.0} K, tint {tint:.1}");
        assert!((3500.0..9000.0).contains(&t), "{name}: {t} K");
        assert!(tint.abs() < 40.0, "{name}: tint {tint}");
        let shot = s.render(&Develop::default(), Some(200)).unwrap();
        let same = Develop {
            temperature: Some(t),
            tint: Some(tint),
            ..Develop::default()
        };
        let again = s.render(&same, Some(200)).unwrap();
        let worst = shot
            .samples
            .iter()
            .zip(&again.samples)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst < 400, "{name}: differs by {worst} of 65535");
        // Warmer settings make the picture warmer (more red than blue).
        let warm = Develop {
            temperature: Some(t + 1500.0),
            ..Develop::default()
        };
        let w = s.render(&warm, Some(200)).unwrap();
        let rb = |p: &rx_raw::Picture| {
            let (mut r, mut b) = (0u64, 0u64);
            for px in p.samples.chunks_exact(3) {
                r += px[0] as u64;
                b += px[2] as u64;
            }
            r as f64 / b as f64
        };
        assert!(rb(&w) > rb(&shot), "{name}: warmer is not warmer");
    }
}

/// The picker: the white balance it finds for a spot makes that spot grey.
#[test]
fn a_picked_spot_develops_grey() {
    let Some(bytes) = fixture(CR2) else { return };
    let s = Sensor::decode(&bytes).unwrap();
    for (x, y) in [(0.5, 0.5), (0.25, 0.7), (0.8, 0.3)] {
        let Some((t, tint)) = s.neutral_at(x, y) else {
            continue;
        };
        let d = Develop {
            temperature: Some(t),
            tint: Some(tint),
            ..Develop::default()
        };
        // Clamped to the sliders' range, a spot may stay a little colored.
        if t <= 2000.0 || t >= 15000.0 || tint.abs() >= 100.0 {
            continue;
        }
        // The same square the picker averaged, developed.
        let p = s.render(&d, None).unwrap();
        let r = (p.width.max(p.height) / 200).max(2);
        let (px, py) = (
            (x * p.width as f64) as usize,
            (y * p.height as f64) as usize,
        );
        let mut rgb = [0f64; 3];
        let mut n = 0.0;
        for yy in py - r..=py + r {
            for xx in px - r..=px + r {
                let at = (yy * p.width + xx) * 3;
                for (sum, v) in rgb.iter_mut().zip(&p.samples[at..at + 3]) {
                    *sum += *v as f64;
                }
                n += 1.0;
            }
        }
        let rgb = rgb.map(|v| v / n);
        let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
        let spread = rgb.iter().map(|v| (v - mean).abs()).fold(0.0, f64::max);
        eprintln!("spot ({x}, {y}): {t:.0} K, tint {tint:.1}, rgb {rgb:?}");
        assert!(spread < mean * 0.08 + 600.0, "spot ({x}, {y}) is {rgb:?}");
    }
}

/// The mean difference between two same-size pictures, per sample.
fn mean_difference(a: &rx_raw::Picture, b: &rx_raw::Picture) -> f64 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let sum: u64 = a
        .samples
        .iter()
        .zip(&b.samples)
        .map(|(x, y)| x.abs_diff(*y) as u64)
        .sum();
    sum as f64 / a.samples.len() as f64
}

#[test]
fn a_raw_rewritten_as_dng_develops_as_the_raw() {
    for name in [RAF, CR2] {
        let Some(bytes) = fixture(name) else { continue };
        let dng = rx_raw::dng::from_raw(&bytes, name, "photoRx test").unwrap();
        let (a, b) = (
            Sensor::decode(&bytes).unwrap(),
            Sensor::decode(&dng).unwrap(),
        );
        assert_eq!((a.width(), a.height()), (b.width(), b.height()), "{name}");
        assert_eq!(a.make(), b.make(), "{name}");
        // The same sensor data, so the same picture, or within a hair
        // (the DNG's black level is stored rounded).
        let d = Develop::default();
        let (pa, pb) = (
            a.render(&d, Some(800)).unwrap(),
            b.render(&d, Some(800)).unwrap(),
        );
        let diff = mean_difference(&pa, &pb);
        assert!(diff < 64.0, "{name}: {diff}");
        // The white balance is stored as rationals: the same within a kelvin.
        let (ta, tb) = (a.as_shot_white().unwrap().0, b.as_shot_white().unwrap().0);
        assert!((ta - tb).abs() < 2.0, "{name}: {ta} {tb}");
    }
}

#[test]
fn a_developed_raw_as_linear_dng_keeps_the_camera_s_metadata() {
    let Some(bytes) = fixture(CR2) else { return };
    let picture = Sensor::decode(&bytes)
        .unwrap()
        .render(&Develop::default(), Some(600))
        .unwrap();
    let dng = rx_raw::dng::linear(&picture, Some(&bytes), "photoRx test").unwrap();
    let s = Sensor::decode(&dng).unwrap();
    assert_eq!((s.width(), s.height()), (picture.width, picture.height));
    assert_eq!(s.make(), "Canon");
    let info = rx_raw::probe(&dng).unwrap();
    assert_eq!(info.orientation, 1);
}
