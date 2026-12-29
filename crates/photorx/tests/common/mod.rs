//! The real program, run on a small library and asked for things over HTTP:
//! what the test programs beside this folder share.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The token the tests sign in with.
pub const TOKEN: &str = "tok-5ecret-5ecret-5ecret-5ecret-5ecret";

/// The server, stopped when the test ends, however it ends.
pub struct Server {
    child: Child,
    pub port: u16,
}

/// The ports given out so far. Held from picking one until its server runs:
/// - A port is free again until its server has it. A second test given the
///   same one would talk to the wrong server.
/// - A program started meanwhile has, until it is running, a copy of every
///   open socket, the one that tried the port too. `up` would take that for
///   the server, and the next request would be refused.
static PORTS: Mutex<Vec<u16>> = Mutex::new(Vec::new());

/// A free port that is not among `given`, and is from now on.
fn free_port(given: &mut Vec<u16>) -> u16 {
    loop {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        if !given.contains(&port) {
            given.push(port);
            return port;
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// Start on a free port, with `more` arguments, its stderr in
    /// `dir/stderr`; back once it answers. Programs in `dir/bin` stand in
    /// for the system's.
    #[allow(dead_code)] // not every test program does
    pub fn start(dir: &Path, level: &str, more: &[&str]) -> Server {
        Server::open(dir, Some(&dir.join("library")), level, more)
    }

    /// `start` with another folder as the library, or with the one chosen in
    /// Settings.
    pub fn open(dir: &Path, root: Option<&Path>, level: &str, more: &[&str]) -> Server {
        // A test that failed while it held them does not matter here.
        let mut ports = PORTS.lock().unwrap_or_else(|e| e.into_inner());
        let port = free_port(&mut ports);
        let mut path = dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let child = Command::new(env!("CARGO_BIN_EXE_photorx"))
            .args(["serve", "--host", "127.0.0.1", "--port", &port.to_string()])
            .args(root.map(|r| format!("--root={}", r.display())))
            .arg("--data")
            .arg(dir.join("data"))
            .args(more)
            .env("PHOTORX_LOG", level)
            .env("HOME", dir)
            .env("PATH", path)
            .env("XDG_STATE_HOME", dir.join("state"))
            .env_remove("JOURNAL_STREAM")
            .env_remove("NOTIFY_SOCKET")
            .env_remove("PHOTORX_PARENT")
            .stderr(std::fs::File::create(dir.join("stderr")).unwrap())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        drop(ports);
        let server = Server { child, port };
        server.up();
        server
    }

    /// Until it answers.
    pub fn up(&self) {
        let start = Instant::now();
        while TcpStream::connect(("127.0.0.1", self.port)).is_err() {
            assert!(start.elapsed() < Duration::from_secs(30), "never answered");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Send a request, signed in or not; its status and the whole answer as
    /// text.
    pub fn send(&self, method: &str, path: &str, signed: bool, body: &str) -> (u16, String) {
        let cookie = format!("Cookie: photorx_token_{}={TOKEN}", self.port);
        let headers: &[&str] = if signed { &[&cookie] } else { &[] };
        self.ask(method, path, headers, body)
    }

    /// Send a request with these header lines.
    pub fn ask(&self, method: &str, path: &str, headers: &[&str], body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        let more: String = headers.iter().map(|h| format!("{h}\r\n")).collect();
        write!(
            s,
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{more}Connection: close\r\n\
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
#[allow(dead_code)]
pub fn library(dir: &Path) {
    std::fs::create_dir_all(dir.join("library")).unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let img = image::RgbImage::from_pixel(64, 48, image::Rgb([90, 120, 60]));
    img.save(dir.join("library/lake.png")).unwrap();
    std::fs::write(dir.join("library/broken.png"), b"no").unwrap();
}
