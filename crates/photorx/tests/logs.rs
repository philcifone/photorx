//! What the log says, and what it must never say: the real program, run on
//! a small library with everything logged, and asked for things over HTTP.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Server, TOKEN, library};

/// Wait for `text` in the file, and give back all of it.
fn wait_for(file: &Path, text: &str) -> String {
    let start = Instant::now();
    loop {
        let all = std::fs::read_to_string(file).unwrap_or_default();
        if all.contains(text) {
            return all;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "no {text:?} in:\n{all}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn the_log_says_what_happened_and_never_a_secret() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    library(dir);
    let token_file = dir.join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        dir,
        "trace",
        &["--desktop", "--token-file", token_file.to_str().unwrap()],
    );
    // The desktop app's own secret, sent as its window sends it.
    let key = std::fs::read_to_string(dir.join("data/desktop-key")).unwrap();
    let key = key.trim();
    let stderr = dir.join("stderr");
    wait_for(&stderr, "read headers");

    // Every way the token travels: the address, then the cookie. A
    // mistyped one is nearly the real one, so it is not to be shown either.
    assert_eq!(s.send("GET", &format!("/?token={TOKEN}"), false, "").0, 303);
    assert_eq!(
        s.send("GET", &format!("/?token={TOKEN}x"), false, "").0,
        401
    );
    assert_eq!(s.send("GET", "/api/status", true, "").0, 200);
    let cookie = format!("Cookie: photorx_token_{}={TOKEN}", s.port);
    let window = format!("X-PhotoRx-Desktop: {key}");
    let (status, said) = s.ask("GET", "/api/settings", &[&cookie, &window], "");
    assert!(status == 200 && said.contains("\"serving\":{"), "{said}");

    // What is written about photos.
    let written = r#"{"title":"Zanzibar","caption":"Yarrow","notes":"Xylophone"}"#;
    let (status, said) = s.send("PATCH", "/api/photos/1", true, written);
    assert_eq!(status, 200, "{said}");
    s.send("GET", "/api/search?q=Quagmire&folder=1", true, "");
    s.send("GET", "/api/keywords/photos?path=%7CWombat%7C", true, "");
    let bad = r#"{"from":"","to":"Vortex|Wombat"}"#;
    s.send("POST", "/api/keywords/rename", true, bad);

    // A download link's id opens the file with no token.
    s.send("GET", "/api/downloads/l1nk-id/a.jpg", false, "");
    // Both photos' thumbnails: one of them cannot be read.
    let tiers: Vec<u16> = ["1", "2"]
        .iter()
        .map(|id| s.send("GET", &format!("/api/thumb/{id}/g"), true, "").0)
        .collect();
    assert!(tiers.contains(&200) && tiers.contains(&415), "{tiers:?}");

    let log = wait_for(&stderr, "status=415");
    for secret in [
        TOKEN,
        key,
        "?token=tok",
        "Zanzibar",
        "Yarrow",
        "Xylophone",
        "Quagmire",
        "Wombat",
        "Vortex",
        "l1nk-id",
    ] {
        assert!(!log.contains(secret), "{secret} is in the log:\n{log}");
    }
    let line = |all: &[&str]| {
        let found = log.lines().any(|l| all.iter().all(|w| l.contains(w)));
        assert!(found, "no line with {all:?} in:\n{log}");
    };
    line(&["INFO", "started", "version=", "library=", "token=true"]);
    line(&["INFO", "scanned", "photos=2", "ms="]);
    line(&["WARN", "sign-in refused", "from=\"127.0.0.1\""]);
    line(&["DEBUG", "request", "path=/api/status", "status=200", "ms="]);
    line(&["WARN", "request", "status=415", "why="]);
    line(&["path=/api/downloads/...", "status=404"]);
}

// macOS keeps it elsewhere (`logs::dir`).
#[cfg(target_os = "linux")]
#[test]
fn the_desktop_apps_server_keeps_a_file_only_its_owner_can_read() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    library(dir);
    let _s = Server::start(dir, "", &["--desktop"]);
    let folder = dir.join("state/photorx");
    let file = std::fs::read_dir(&folder)
        .unwrap()
        .next()
        .expect("a log file")
        .unwrap()
        .path();
    let name = file.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with("photorx.20") && name.ends_with(".log"),
        "{name}"
    );
    wait_for(&file, "started");
    let token = std::fs::read_to_string(dir.join("data/token")).unwrap();
    assert!(
        !std::fs::read_to_string(&file)
            .unwrap()
            .contains(token.trim())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
}
