//! What the log says, and what it must never say: the real program, run on
//! a small library with everything logged, and asked for things over HTTP.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const TOKEN: &str = "tok-5ecret-5ecret-5ecret-5ecret-5ecret";

/// The server, stopped when the test ends, however it ends.
struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// Start on a free port, with `more` arguments, its stderr in
    /// `dir/stderr`; back once it answers.
    fn start(dir: &Path, level: &str, more: &[&str]) -> Server {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let child = Command::new(env!("CARGO_BIN_EXE_photorx"))
            .args(["serve", "--host", "127.0.0.1", "--port", &port.to_string()])
            .arg("--root")
            .arg(dir.join("library"))
            .arg("--data")
            .arg(dir.join("data"))
            .args(more)
            .env("PHOTORX_LOG", level)
            .env("HOME", dir)
            .env("XDG_STATE_HOME", dir.join("state"))
            .env_remove("JOURNAL_STREAM")
            .env_remove("NOTIFY_SOCKET")
            .env_remove("PHOTORX_PARENT")
            .stderr(std::fs::File::create(dir.join("stderr")).unwrap())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let server = Server { child, port };
        let start = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(start.elapsed() < Duration::from_secs(30), "never answered");
            std::thread::sleep(Duration::from_millis(50));
        }
        server
    }

    /// Send a request; its status and the whole answer as text.
    fn send(&self, method: &str, path: &str, signed: bool, body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let cookie = match signed {
            true => format!("Cookie: photorx_token_{}={TOKEN}\r\n", self.port),
            false => String::new(),
        };
        write!(
            s,
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{cookie}Connection: close\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.port,
            body.len()
        )
        .unwrap();
        let mut out = Vec::new();
        s.read_to_end(&mut out).unwrap();
        let text = String::from_utf8_lossy(&out).into_owned();
        (text[9..12].parse().unwrap(), text)
    }
}

/// A library of one good photo and one that is not a photo at all.
fn library(dir: &Path) {
    std::fs::create_dir_all(dir.join("library")).unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let img = image::RgbImage::from_pixel(64, 48, image::Rgb([90, 120, 60]));
    img.save(dir.join("library/lake.png")).unwrap();
    std::fs::write(dir.join("library/broken.png"), b"no").unwrap();
}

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
        &["--token-file", token_file.to_str().unwrap()],
    );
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
