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
/// the golden fingerprint.
fn develops_to(name: &str, size: (usize, usize), golden: &str) {
    let Some(bytes) = fixture(name) else { return };
    let info = rx_raw::probe(&bytes).unwrap();
    assert_eq!((info.width, info.height), size, "{name}: header");
    let s = Sensor::decode(&bytes).unwrap();
    assert_eq!((s.width(), s.height()), size, "{name}: decoded");
    let p = s.render(&Develop::default(), Some(800)).unwrap();
    assert_eq!(
        fingerprint(&p),
        golden,
        "{name}: the developed picture changed"
    );
}

#[test]
fn an_x_trans_raf_develops_the_same_everywhere() {
    develops_to(RAF, (6240, 4160), "892x595 00d83ba851cc55e9");
}

#[test]
fn a_canon_cr2_develops_the_same_everywhere() {
    develops_to(CR2, (5472, 3648), "912x608 4e145534eff4f7d9");
}

#[test]
fn a_phone_s_dng_develops_the_same_everywhere() {
    develops_to(DNG, (4016, 3008), "804x602 45202094fd7ed3f0");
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
