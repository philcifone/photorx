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
    // For the other folder choices (an export into the library) it is a place
    // beside home; what is around it is not.
    let full = real.canonicalize().unwrap();
    let dirs = |p: &std::path::Path| get(&format!("/api/dirs?path={}", p.display()));
    let (status, there) = dirs(&full);
    assert_eq!(status, 200, "{there}");
    assert!(there.contains(r#""name":"Home""#), "{there}");
    assert_eq!(dirs(full.parent().unwrap()).0, 404);
    // A folder made in the library from there can take the exports.
    let made = serde_json::json!({ "path": full, "name": "Exports" });
    let (status, said) = post("/api/dirs", made);
    assert_eq!(status, 200, "{said}");
    let exports = serde_json::json!({ "export_dir": full.join("Exports") });
    let (status, said) = s.send("PATCH", "/api/settings", true, &exports.to_string());
    assert_eq!(status, 200, "{said}");
    assert!(full.join("Exports").is_dir());
    let (_, settings) = get("/api/settings");
    assert!(settings.contains("library/Exports"), "{settings}");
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
    until("/api/cards", r#""new":1"#);
    let (status, said) = import("ALL UPLOADS/2026");
    assert_eq!(status, 200, "{said}");
    // The new folder is listed at once, for the page to go to.
    let said: serde_json::Value = {
        let body = said.split_once("\r\n\r\n").unwrap().1;
        serde_json::from_str(body).unwrap()
    };
    let folder = said["folder_ids"][0].as_i64().expect("listed at once");
    until("/api/import", r#""finished":true"#);
    // By the time it is over, so is its photo; and the card has no more new.
    let photos = get(&format!("/api/folders/{folder}/photos")).1;
    assert!(photos.contains("NEW.png"), "{photos}");
    until("/api/cards", r#""new":0"#);
    assert!(
        real.join("ALL UPLOADS/2026/2026-12-28_test/NEW.png")
            .is_file()
    );
    // Remembered for the next one.
    let next = get("/api/cards/sdz1/photos").1;
    assert!(next.contains(r#""into":"ALL UPLOADS/2026""#), "{next}");
}

/// 0.19.1 compared a card with the library once, when it was opened: photos
/// that came in another way, or before the library was scanned, stayed "new".
#[test]
fn an_open_card_is_compared_again_when_the_library_changes() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    card(dir.path());
    let s = Server::start(dir.path(), "", &[]);
    let get = |path: &str| s.send("GET", path, true, "").1;
    let post = |path: &str, body: &str| s.send("POST", path, true, body);
    let until = |path: &str, what: &str| {
        let start = Instant::now();
        while !get(path).contains(what) {
            let said = get(path);
            assert!(start.elapsed() < Duration::from_secs(30), "{path}: {said}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    assert_eq!(post("/api/cards/sdz1/open", "{}").0, 204);
    until("/api/cards", r#""new":1"#);
    // Copied by hand, under another name.
    let copy = dir.path().join("library/by hand.png");
    std::fs::copy(dir.path().join("card/DCIM/100TEST/NEW.png"), &copy).unwrap();
    assert_eq!(post("/api/rescan", "{}").0, 202);
    until("/api/cards", r#""new":0"#);
    // Deleted again: known, so still not new, but no longer here.
    std::fs::remove_file(&copy).unwrap();
    assert_eq!(post("/api/rescan", r#"{"look":"full"}"#).0, 202);
    until("/api/cards/sdz1/photos", r#""known":"before""#);
    // The scan's other calls.
    assert_eq!(post("/api/rescan", r#"{"back":true}"#).0, 202);
    assert_eq!(post("/api/rescan", r#"{"folder":999}"#).0, 404);
    assert_eq!(post("/api/folders/1/look", "{}").0, 202);
    assert_eq!(post("/api/rescan/stop", "{}").0, 204);
    until("/api/status", r#""scanning":false"#);
}
