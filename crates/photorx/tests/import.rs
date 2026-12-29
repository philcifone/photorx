//! Importing into a folder of a library that is outside the home folder.
//! Cards are found with `lsblk`, so a stand-in for it makes a folder a card.
#![cfg(target_os = "linux")]

mod common;

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::time::{Duration, Instant};

use common::{Server, TOKEN, library};

/// A folder with one photo, listed as a mounted card named `sdz1`.
fn card(dir: &Path) {
    let dcim = dir.join("card/DCIM/100TEST");
    std::fs::create_dir_all(&dcim).unwrap();
    let img = image::RgbImage::from_pixel(32, 24, image::Rgb([10, 60, 200]));
    img.save(dcim.join("NEW.png")).unwrap();
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    let list = serde_json::json!({ "blockdevices": [{
        "name": "sdz1", "path": "/dev/sdz1", "rm": true, "hotplug": true,
        "fstype": "exfat", "label": "TEST", "size": 1_000_000,
        "mountpoints": [dir.join("card")],
    }] });
    let lsblk = dir.join("bin/lsblk");
    std::fs::write(&lsblk, format!("#!/bin/sh\ncat <<'END'\n{list}\nEND\n")).unwrap();
    std::fs::set_permissions(&lsblk, PermissionsExt::from_mode(0o755)).unwrap();
}

/// 0.19.0 opened Import's folder browser at home, with no way to the library
/// when that was elsewhere (another disk, a network share).
#[test]
fn a_library_outside_home_can_be_imported_into() {
    let home = tempfile::tempdir().unwrap();
    let share = tempfile::tempdir().unwrap();
    // The library really is outside home; what is in home is a link to it.
    library(share.path());
    let real = share.path().join("library");
    std::fs::create_dir_all(real.join("ALL UPLOADS/2026")).unwrap();
    symlink(&real, home.path().join("library")).unwrap();
    std::fs::create_dir_all(home.path().join("data")).unwrap();
    std::fs::create_dir_all(home.path().join("private")).unwrap();
    card(home.path());
    let token = home.path().join("token");
    std::fs::write(&token, TOKEN).unwrap();
    let s = Server::start(home.path(), "", &["--token-file", token.to_str().unwrap()]);
    let get = |path: &str| s.send("GET", path, true, "");
    let post = |path: &str, body: serde_json::Value| s.send("POST", path, true, &body.to_string());

    // The folder browser shows the library, and nothing of home.
    let (status, top) = get("/api/dirs?library=true");
    assert_eq!(status, 200, "{top}");
    assert!(top.contains(r#""path":"ALL UPLOADS""#), "{top}");
    assert!(!top.contains("private") && !top.contains("Home"), "{top}");
    let (status, year) = get("/api/dirs?library=true&path=ALL%20UPLOADS/2026");
    assert_eq!(status, 200, "{year}");
    assert_eq!(get("/api/dirs?library=true&path=..").0, 404);
    // Nor does this open the library to the other folder choices.
    let full = real.canonicalize().unwrap();
    assert_eq!(get(&format!("/api/dirs?path={}", full.display())).0, 404);
    // New folder there.
    let made = serde_json::json!({ "path": "ALL UPLOADS", "name": "2027", "library": true });
    assert_eq!(post("/api/dirs", made).0, 200);
    assert!(real.join("ALL UPLOADS/2027").is_dir());

    // Wait for something to be so.
    let until = |path: &str, what: &str| {
        let start = Instant::now();
        loop {
            let said = get(path).1;
            if said.contains(what) {
                return said;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "{path}: {said}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (status, said) = post("/api/cards/sdz1/open", serde_json::json!({}));
    assert_eq!(status, 204, "{said}");
    until("/api/cards/sdz1/photos", r#""read":true"#);

    let import = |into: &str| {
        let folders =
            serde_json::json!([{ "name": "2026-12-28_test", "files": ["DCIM/100TEST/NEW.png"] }]);
        post(
            "/api/import",
            serde_json::json!({ "card": "sdz1", "into": into, "folders": folders }),
        )
    };
    // Outside the library, up or in full: refused.
    let private = home.path().join("private");
    for bad in ["..", "missing", private.to_str().unwrap()] {
        assert_eq!(import(bad).0, 400, "{bad}");
    }
    let (status, said) = import("ALL UPLOADS/2026");
    assert_eq!(status, 200, "{said}");
    until("/api/import", r#""finished":true"#);
    assert!(
        real.join("ALL UPLOADS/2026/2026-12-28_test/NEW.png")
            .is_file()
    );
    // Remembered for the next one.
    let next = get("/api/cards/sdz1/photos").1;
    assert!(next.contains(r#""into":"ALL UPLOADS/2026""#), "{next}");
}
