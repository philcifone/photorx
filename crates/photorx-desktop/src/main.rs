//! photoRx desktop: the web GUI in a native window (0.14.0, brief
//! `docs/briefs/release-0.14.0.md`, slice 2), after glitchRx's desktop app
//! (its D-35).
//!
//! The window shows the same server as `photorx serve`, so the desktop app
//! and the LAN GUI are one code path. Since 0.15.0 (D-83) that server is
//! `photorx serve --desktop` on photoRx's port (4242), with the token and
//! the desktop key kept in the data folder, so a phone stays signed in from
//! one start to the next. It is either the app's own child, or, with
//! Settings' Keep running on, the systemd user service (`service.rs`),
//! which the window joins. Where glitchRx runs its server inside the app, photoRx
//! runs `photorx serve` as a child process: photoRx restarts itself in place
//! when the library is switched (`restart.rs`, an `exec` of the same
//! program), which would otherwise replace the whole app. The child keeps
//! its process id and port through that, so the window simply carries on.
//!
//! - The `photorx` binary is found beside this one (where the install
//!   script puts both), else on the `PATH`; `PHOTORX_BIN` overrides.
//! - The data folder is photoRx's usual one (`~/.local/share/photorx`), so
//!   the app sees the same library and decisions as `photorx serve` run
//!   without `--data`. `photorx-desktop --data DIR` uses another.
//! - The first time, with no library chosen yet, the app asks for one with
//!   the system's folder dialog.
//! - The child dies with the app: it is stopped when the app exits, and the
//!   kernel stops it if the app is killed (`PR_SET_PDEATHSIG`). A joined
//!   service keeps running.
//! - If something else holds the port, the app's own child takes a free
//!   one, and Keep running is not offered.
//! - Downloads (an edit's export, a list) go to the Downloads folder, under
//!   a free name: the system web view has no download bar of its own.
//! - Folders are chosen with the system's folder dialog (D-76), which goes
//!   anywhere the person at the computer can. A second random secret, the
//!   **desktop key** (`<data>/desktop-key`), is read by the server and given
//!   to the window's pages from the server's address only; the page sends it with
//!   a folder chosen that way, and the server accepts a folder outside its
//!   places (home and config's `browse`) only with it. The window may call
//!   the dialog plugin's `open` and the two Keep running commands from that
//!   address, and nothing else.
//! - Started with a `.phrx` (`photorx-desktop edit.phrx`, which is what a
//!   Linux file manager runs on a double click once `.phrx` is registered),
//!   the page opens that project in Edit first (`launch_file`, D-86, as
//!   glitchRx's). macOS passes no argument: it sends the app an "open these
//!   files" event instead, at startup or while it runs (`RunEvent::Opened`),
//!   which lands in the same place.
//! - One app at a time (`second_start`): started again, the running app
//!   opens the file it was given and comes forward.
//! - The window opens at once (D-80) on the bundled opening page
//!   (`loading/index.html`), whose aperture opens while the server starts,
//!   and then goes to the server. If the server cannot start, the page
//!   says why.

// Release builds on Windows should not open a console; harmless elsewhere.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
// For pre_exec, used on Linux only (an unused import fails the gate on a Mac).
#[cfg(target_os = "linux")]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod service;

use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

/// Label of the one window.
const MAIN: &str = "main";
/// photoRx's port (the server's own default, D-15), where the app's server
/// listens so other devices find it in the same place each time.
const PORT: u16 = 4242;
/// How long the server may take to answer before the app gives up. It
/// listens before its first scan, so this is only ever reached on a fault.
const READY_WITHIN: Duration = Duration::from_secs(30);
/// The server's last lines kept, to show if it fails to start.
const KEPT_LINES: usize = 12;
/// The least time the opening page shows once it is on screen, so its
/// aperture opens before the library replaces it (it opens in 1.1 s; the
/// server is usually quicker). Timed from the page's load, not the
/// window's creation: the web view can take most of a second to draw its
/// first frame, which hid the opening (Phil, 2026-12-06).
const OPENING_AT_LEAST: Duration = Duration::from_millis(1300);
/// The longest the app waits for the opening page to say it is showing.
const OPENING_WAIT_AT_MOST: Duration = Duration::from_secs(3);

/// When the opening page finished loading, once it has.
#[derive(Default)]
struct Opening(Mutex<Option<Instant>>);

/// Where the window's server comes from.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Source {
    /// The app starts `photorx serve` as its child.
    Child,
    /// A server already answers (the Keep running service, or another
    /// window's); the window joins it.
    Join,
}

/// The address and secrets, settled before the window opens: the window's
/// initialization script and its permission name the address. Kept in the
/// app's state for the Keep running commands.
#[derive(Clone)]
struct Session {
    port: u16,
    token: String,
    key: String,
    source: Source,
    /// Keep running can be offered: on Linux with systemd, the default data
    /// folder (the unit's), and photoRx's own port.
    keep_running: bool,
}

impl Session {
    fn new() -> Result<Session, String> {
        let data = data_dir().ok_or("no HOME; pass --data")?;
        std::fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
        let token = secret_file(&data.join("token"))?;
        let key = secret_file(&data.join("desktop-key"))?;
        let default_data = data_arg().is_none();
        let systemd = cfg!(target_os = "linux") && service::available();
        // With Keep running on, the service is the server: start it if it
        // is not running yet, and join it.
        if default_data && systemd && service::enabled() {
            service::start()?;
            return Ok(Session {
                port: PORT,
                token,
                key,
                source: Source::Join,
                keep_running: true,
            });
        }
        // Otherwise photoRx's port: joined if this folder's server already
        // answers there, else the app's own child's, unless something else
        // holds it.
        let (port, source) = if answers(PORT, &token, &key) {
            (PORT, Source::Join)
        } else if TcpStream::connect((Ipv4Addr::LOCALHOST, PORT)).is_err() {
            (PORT, Source::Child)
        } else {
            (
                free_port().map_err(|e| format!("no free port: {e}"))?,
                Source::Child,
            )
        };
        Ok(Session {
            port,
            token,
            key,
            source,
            keep_running: default_data && systemd && port == PORT,
        })
    }

    fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}

/// Does a `photorx serve --desktop` holding these secrets answer on
/// `port`? Asks for Settings as the window would, by plain HTTP/1.0, and
/// looks for the part only the window gets.
fn answers(port: u16, token: &str, key: &str) -> bool {
    use std::io::Write;
    let Ok(mut s) = TcpStream::connect_timeout(
        &(Ipv4Addr::LOCALHOST, port).into(),
        Duration::from_millis(300),
    ) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let ask = format!(
        "GET /api/settings HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\
         Cookie: photorx_token_{port}={token}\r\nX-PhotoRx-Desktop: {key}\r\n\r\n"
    );
    if s.write_all(ask.as_bytes()).is_err() {
        return false;
    }
    let mut reply = String::new();
    let _ = s.take(1 << 20).read_to_string(&mut reply);
    reply.split_whitespace().nth(1) == Some("200") && reply.contains("\"serving\"")
}

/// The running server, and what it last said.
#[derive(Default)]
struct Server {
    child: Mutex<Option<Child>>,
    said: Arc<Mutex<VecDeque<String>>>,
}

impl Server {
    /// Stop it (the app is closing).
    fn stop(&self) {
        if let Some(mut c) = self.child.lock().unwrap().take() {
            // SIGTERM first, so it stops as Ctrl-C would; then make sure.
            // SAFETY: kill only sends a signal to the pid we started.
            unsafe { libc::kill(c.id() as libc::pid_t, libc::SIGTERM) };
            let until = Instant::now() + Duration::from_secs(3);
            while Instant::now() < until {
                if matches!(c.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// The `photorx` program to run.
fn photorx_bin() -> PathBuf {
    if let Some(p) = std::env::var_os("PHOTORX_BIN") {
        return p.into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|me| Some(me.parent()?.join("photorx")))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("photorx"))
}

/// The data folder: `--data`, else photoRx's default (as the server's
/// `default_data_dir`).
fn data_dir() -> Option<PathBuf> {
    if let Some(d) = data_arg() {
        return Some(d.into());
    }
    if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|x| !x.is_empty()) {
        return Some(PathBuf::from(x).join("photorx"));
    }
    Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share/photorx"))
}

/// A secret in the data folder, as the server keeps it (its `secret_file`,
/// D-83): the file's first line, or a new one written there, readable by
/// its owner alone. The app makes them when it starts first, as the
/// window's script needs the key before the server runs.
fn secret_file(path: &Path) -> Result<String, String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Ok(text) = std::fs::read_to_string(path) {
        let line = text.lines().next().unwrap_or("").trim();
        if line.len() >= 32 {
            return Ok(line.to_string());
        }
    }
    let secret = token().map_err(|e| format!("no random secret: {e}"))?;
    let part = path.with_extension("part");
    let _ = std::fs::remove_file(&part);
    let written = (|| {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&part)?;
        f.write_all(format!("{secret}\n").as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&part, path)
    })();
    written.map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(secret)
}

/// The file the app was started with, if any: the page asks for it once.
#[derive(Default)]
struct LaunchFile(Mutex<Option<PathBuf>>);

/// The file the app was started with, in full, once: a reload starts as
/// usual. The page hands it to the server (`/api/desktop/project`), which
/// checks it is a project.
#[tauri::command]
fn launch_file(launch: tauri::State<'_, LaunchFile>) -> Option<String> {
    launch
        .0
        .lock()
        .unwrap()
        .take()
        .map(|p| p.to_string_lossy().into_owned())
}

/// The file named on the command line (a file manager's `%f`): the first
/// argument that is neither a flag nor `--data`'s folder, if it is a file.
fn launch_arg() -> Option<PathBuf> {
    file_arg(std::env::args_os().skip(1), Path::new("."))
}

/// The first argument of `args` that is neither a flag nor `--data`'s
/// folder, if it is a file; a relative one is taken from `cwd`.
fn file_arg(mut args: impl Iterator<Item = OsString>, cwd: &Path) -> Option<PathBuf> {
    while let Some(a) = args.next() {
        if a == "--data" {
            args.next();
            continue;
        }
        if a.to_str().is_some_and(|a| a.starts_with("--")) {
            continue;
        }
        let p = cwd.join(a);
        return p.is_file().then(|| p.canonicalize().unwrap_or(p));
    }
    None
}

/// photoRx started again while it runs (a `.phrx` double-clicked, or the
/// launcher): the running app takes it instead, and that copy quits
/// (tauri-plugin-single-instance; as ScanRx's). The file opens in this
/// window and the window comes forward. One window: two would share one
/// server, and closing the first stopped it under the second.
fn second_start(app: &AppHandle, argv: Vec<String>, cwd: String) {
    let args = argv.into_iter().skip(1).map(OsString::from);
    if let Some(path) = file_arg(args, Path::new(&cwd)) {
        open_file(app, path);
    }
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Open `path` in the running app: it becomes the launch file, and a page
/// already open is told to ask for it. A page still on its way asks anyway
/// as it starts (`launch_file` hands it out only once, so the two cannot
/// both open it).
fn open_file(app: &AppHandle, path: PathBuf) {
    *app.state::<LaunchFile>().0.lock().unwrap() = Some(path);
    if let Some(w) = app.get_webview_window(MAIN) {
        // Only the app's page listens; on the opening page this does nothing.
        let _ = w.eval("window.dispatchEvent(new Event('photorx-launch'))");
    }
}

/// macOS: a `.phrx` double-clicked in Finder (or dropped on the Dock
/// icon). The first file opens, as an argument would on Linux. As
/// glitchRx's (its 7e0add1).
#[cfg(target_os = "macos")]
fn opened(app: &AppHandle, urls: Vec<tauri::Url>) {
    let Some(path) = urls
        .iter()
        .filter_map(|u| u.to_file_path().ok())
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
    else {
        return;
    };
    open_file(app, path);
}

/// `--data DIR` from this app's arguments, if given.
fn data_arg() -> Option<OsString> {
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        if a == "--data" {
            return args.next();
        }
        if let Some(d) = a.to_str().and_then(|a| a.strip_prefix("--data=")) {
            return Some(d.into());
        }
    }
    None
}

/// The library chosen in photoRx's settings, if any (`photorx library`).
fn chosen_library(bin: &Path, data: Option<&OsString>) -> Result<Option<PathBuf>, String> {
    let mut cmd = Command::new(bin);
    cmd.arg("library");
    if let Some(d) = data {
        cmd.arg("--data").arg(d);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("cannot run {}: {e}", bin.display()))?;
    if !out.status.success() {
        // What it said, or at least that it failed and how.
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "{} library ({}){}{said}",
            bin.display(),
            out.status,
            if said.is_empty() { "" } else { ":\n" }
        ));
    }
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok((!line.is_empty()).then(|| PathBuf::from(line)))
}

/// A free port on 127.0.0.1. Asked of the kernel and let go at once, for
/// the server to take; the moment between is the one place two programs
/// could want the same port, and then the server says so and stops.
fn free_port() -> std::io::Result<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

/// 16 random bytes from the kernel, as hex: a token or key. Other users on
/// this machine can reach 127.0.0.1 too; the token keeps them out.
fn token() -> std::io::Result<String> {
    let mut buf = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

/// Start `photorx serve --desktop` on `port`; `root` only the first time.
/// The token and the key it reads from the data folder; where it listens
/// (this computer, or the network) Settings says.
fn start_server(
    bin: &Path,
    data: Option<&OsString>,
    root: Option<&Path>,
    port: u16,
    server: &Server,
) -> Result<(), String> {
    let mut cmd = Command::new(bin);
    cmd.args(["serve", "--desktop", "--port"])
        .arg(port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(d) = data {
        cmd.arg("--data").arg(d);
    }
    if let Some(r) = root {
        cmd.arg("--root").arg(r);
    }
    // SAFETY: prctl is async-signal-safe, and all this child does between
    // fork and exec. The kernel then stops the server if the app dies
    // without stopping it. It holds across photoRx's own restart (an exec).
    // Linux only.
    #[cfg(target_os = "linux")]
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    // Elsewhere (macOS) there is no such request: the server is told the
    // app's process id and watches for it to go (`PARENT_ENV` there).
    #[cfg(not(target_os = "linux"))]
    cmd.env("PHOTORX_PARENT", std::process::id().to_string());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot run {}: {e}", bin.display()))?;
    // Pass its messages on, and keep the last few for an error dialog.
    if let Some(err) = child.stderr.take() {
        let said = server.said.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                eprintln!("{line}");
                let mut s = said.lock().unwrap();
                if s.len() == KEPT_LINES {
                    s.pop_front();
                }
                s.push_back(line);
            }
        });
    }
    *server.child.lock().unwrap() = Some(child);
    Ok(())
}

/// Wait until the server answers on `port`, or say why it never will.
fn wait_ready(port: u16, server: &Server) -> Result<(), String> {
    let until = Instant::now() + READY_WITHIN;
    while Instant::now() < until {
        if TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_ok() {
            return Ok(());
        }
        if let Some(c) = server.child.lock().unwrap().as_mut()
            && let Ok(Some(status)) = c.try_wait()
        {
            // Give the reader a moment to catch its last words.
            std::thread::sleep(Duration::from_millis(100));
            let said: Vec<String> = server.said.lock().unwrap().iter().cloned().collect();
            return Err(format!("photoRx stopped ({status}):\n{}", said.join("\n")));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("photoRx did not answer in time".into())
}

/// `name` in `dir`, or `name-2.ext` and on if taken: a download never
/// replaces a file.
fn free_name(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    (2..)
        .map(|n| dir.join(format!("{stem}-{n}{ext}")))
        .find(|p| !p.exists())
        .expect("some name is free")
}

/// The name a download link ends in (`/api/downloads/ID/NAME`), decoded.
fn link_name(url: &tauri::Url) -> String {
    let last = url
        .path_segments()
        .and_then(|mut s| s.next_back())
        .unwrap_or("download");
    // Percent-decoding by hand: two hex digits after each %.
    let b = last.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    let name = String::from_utf8_lossy(&out).replace(['/', '\\'], "-");
    if name.is_empty() || name.starts_with('.') {
        "download".into()
    } else {
        name
    }
}

/// Open the window at once, on the opening page; [`launch`] sends it to
/// the server when the server answers.
fn open_window(app: &AppHandle, session: &Session) -> tauri::Result<()> {
    let origin = session.origin();
    // The pages from this server, in this window, may open the system's
    // folder dialog (and call nothing else in the app).
    app.add_capability(
        tauri::ipc::CapabilityBuilder::new("server-pages")
            .remote(format!("{origin}/*"))
            .window(MAIN)
            .permission("dialog:allow-open")
            .permission("allow-keep-running")
            .permission("allow-set-keep-running")
            .permission("allow-launch-file"),
    )?;
    // The key, for pages from this server only: neither the opening page
    // nor a page from anywhere else that ended up in the window gets it.
    // The key is hex, so it needs no escaping.
    let key = &session.key;
    let script = format!(
        "if (location.origin === '{origin}') {{ \
           Object.defineProperty(window, '__PHOTORX_DESKTOP__', \
             {{ value: Object.freeze({{ key: '{key}' }}) }}); }}"
    );
    let downloads = app.path().download_dir().ok();
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title("photoRx")
        .inner_size(1280.0, 840.0)
        .min_inner_size(640.0, 480.0)
        // The page color, so nothing flashes white between the two pages.
        .background_color(tauri::window::Color(0x1d, 0x20, 0x21, 0xff))
        .initialization_script(&script)
        // The token's cookie is SameSite=Strict, and the first trip to
        // the server starts from this app's own page, another site: the
        // browser stores the cookie but leaves it off that trip's redirect
        // to the library, which then asks for the token. So, once that
        // first page has loaded, the app opens the library again, now
        // from the server's own page, with the cookie. Once only.
        .on_page_load({
            let origin = origin.clone();
            let again = std::sync::atomic::AtomicBool::new(true);
            move |w, load| {
                use std::sync::atomic::Ordering;
                // The opening page (the app's own, not the server's) is up.
                if load.event() == tauri::webview::PageLoadEvent::Finished
                    && !load.url().as_str().starts_with(&format!("{origin}/"))
                {
                    let opening = w.state::<Opening>();
                    opening.0.lock().unwrap().get_or_insert_with(Instant::now);
                }
                if load.event() == tauri::webview::PageLoadEvent::Finished
                    && load.url().as_str().starts_with(&format!("{origin}/"))
                    && again.swap(false, Ordering::SeqCst)
                    && let Ok(url) = format!("{origin}/").parse()
                {
                    let _ = w.navigate(url);
                }
            }
        })
        .on_download(move |_, event| {
            if let tauri::webview::DownloadEvent::Requested { url, destination } = event
                && let Some(dir) = &downloads
            {
                *destination = free_name(dir, &link_name(&url));
            }
            true
        })
        .build()?;
    Ok(())
}

/// Send the window to the server.
fn show_library(app: &AppHandle, session: &Session) -> Result<(), String> {
    // `?token=` sets the cookie and redirects to the clean URL.
    let url = format!("{}/?token={}", session.origin(), session.token);
    if cfg!(debug_assertions) {
        // So the same session can be opened in a browser with its tools.
        eprintln!("photorx desktop: serving {url}");
    }
    let window = app.get_webview_window(MAIN).ok_or("the window is gone")?;
    window
        .navigate(url.parse().map_err(|e| format!("bad address: {e}"))?)
        .map_err(|e| format!("cannot open the library: {e}"))
}

/// `text` as a JavaScript string literal.
fn js_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            // `<` too, so the text can never close a script.
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Say on the opening page why photoRx could not start; closing the
/// window quits. Without the window, the error dialog says it instead.
fn fail_in_window(app: &AppHandle, message: String) {
    eprintln!("photorx desktop: {message}");
    match app.get_webview_window(MAIN) {
        Some(w) => {
            if w.eval(format!("window.photorxFailed({})", js_string(&message)))
                .is_err()
            {
                fail(app, message);
            }
        }
        None => fail(app, message),
    }
}

/// Tell the person what went wrong, then quit.
fn fail(app: &AppHandle, message: String) {
    eprintln!("photorx desktop: {message}");
    let handle = app.clone();
    app.dialog()
        .message(message)
        .title("photoRx could not start")
        .kind(MessageDialogKind::Error)
        .show(move |_| handle.exit(1));
}

/// Start the app's own server, off the UI thread, and say on the returned
/// channel when it answers or why it never will.
///
/// The thread then stays, watching the server, for two reasons. The
/// kernel's "stop it when I die" (`PR_SET_PDEATHSIG`) is tied to the
/// thread that started the child, not the whole program: were this thread
/// to end, the server would be stopped with it. And a server that stops
/// on its own while the window is open is said, rather than leaving a
/// window that no longer answers.
fn serve_child(
    app: AppHandle,
    root: Option<PathBuf>,
    port: u16,
) -> std::sync::mpsc::Receiver<Result<(), String>> {
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let server = app.state::<Server>();
        let ready = start_server(
            &photorx_bin(),
            data_arg().as_ref(),
            root.as_deref(),
            port,
            &server,
        )
        .and_then(|()| wait_ready(port, &server));
        let failed = ready.is_err();
        if failed {
            server.stop();
        }
        let _ = tell.send(ready);
        if failed {
            return;
        }
        // Watch. `stop` takes the child out when the app closes or Keep
        // running hands over to the service, which ends this loop.
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let mut guard = server.child.lock().unwrap();
            let Some(c) = guard.as_mut() else { return };
            if let Ok(Some(status)) = c.try_wait() {
                guard.take();
                drop(guard);
                std::thread::sleep(Duration::from_millis(100));
                let said: Vec<String> = server.said.lock().unwrap().iter().cloned().collect();
                fail(
                    &app,
                    format!("photoRx stopped ({status}):\n{}", said.join("\n")),
                );
                return;
            }
        }
    });
    told
}

/// Wait until this folder's server answers on the session's port (the
/// service just started, or another window's).
fn wait_joined(session: &Session) -> Result<(), String> {
    let until = Instant::now() + READY_WITHIN;
    while Instant::now() < until {
        if answers(session.port, &session.token, &session.key) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(format!(
        "photoRx's service did not answer on port {}. What it said: \
         journalctl --user -u {}",
        session.port,
        service::UNIT
    ))
}

/// Get the server going (with `root` the first time) and send the window
/// to it, off the UI thread: the wait would freeze it.
fn launch(app: AppHandle, root: Option<PathBuf>, session: Session, opened: Instant) {
    std::thread::spawn(move || {
        let ready = match session.source {
            Source::Child => serve_child(app.clone(), root, session.port)
                .recv()
                .unwrap_or_else(|_| Err("photoRx stopped".into())),
            Source::Join => wait_joined(&session),
        };
        let shown = ready.and_then(|()| {
            // Let the aperture finish opening: from when the page showed,
            // or, if it never says, from when the window opened.
            let mut shown = None;
            while shown.is_none() && opened.elapsed() < OPENING_WAIT_AT_MOST {
                shown = *app.state::<Opening>().0.lock().unwrap();
                if shown.is_none() {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
            let since = shown.unwrap_or(opened);
            std::thread::sleep(OPENING_AT_LEAST.saturating_sub(since.elapsed()));
            show_library(&app, &session)
        });
        if let Err(e) = shown {
            app.state::<Server>().stop();
            fail_in_window(&app, e);
        }
    });
}

/// What Settings shows for Keep running (D-83).
#[derive(serde::Serialize)]
struct KeepRunning {
    /// Offered here at all.
    available: bool,
    /// The service is enabled: it starts at login and runs with the window
    /// closed.
    on: bool,
}

/// Keep running's state, for the window's Settings.
#[tauri::command]
fn keep_running(session: tauri::State<'_, Session>) -> KeepRunning {
    KeepRunning {
        available: session.keep_running,
        on: session.keep_running && service::enabled(),
    }
}

/// Turn Keep running on or off (D-83). On: the app's own server stops and
/// the service takes over, on the same port with the same secrets. Off:
/// the service stops and the app serves again. The window reloads after.
#[tauri::command]
async fn set_keep_running(app: AppHandle, on: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Session>().inner().clone();
        if !session.keep_running {
            return Err("Keep running is not available here".to_string());
        }
        if on {
            app.state::<Server>().stop();
            let joined = service::enable(&photorx_bin()).and_then(|()| wait_joined(&session));
            if let Err(e) = joined {
                // The service did not take over: take it back out of login
                // and serve from the app again, so the window keeps working.
                let _ = service::disable();
                let _ = serve_child(app.clone(), None, session.port).recv();
                return Err(e);
            }
            Ok(())
        } else {
            service::disable()?;
            serve_child(app.clone(), None, session.port)
                .recv()
                .unwrap_or_else(|_| Err("photoRx stopped".into()))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main() {
    let mut builder = tauri::Builder::default();
    // One app at a time on the default data folder (first, as the plugin
    // asks). With `--data`, a development copy runs beside the installed
    // one.
    if data_arg().is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            second_start(app, argv, cwd)
        }));
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            keep_running,
            set_keep_running,
            launch_file
        ])
        .manage(LaunchFile(Mutex::new(launch_arg())))
        .manage(Server::default())
        .manage(Opening::default())
        .setup(|app| {
            let handle = app.handle().clone();
            // The window first, at once (D-80): everything after happens
            // in it.
            let session = match Session::new() {
                Ok(s) => s,
                Err(e) => {
                    fail(&handle, e);
                    return Ok(());
                }
            };
            handle.manage(session.clone());
            if let Err(e) = open_window(&handle, &session) {
                fail(&handle, format!("cannot open the window: {e}"));
                return Ok(());
            }
            let opened = Instant::now();
            match chosen_library(&photorx_bin(), data_arg().as_ref()) {
                Ok(Some(_)) => launch(handle, None, session, opened),
                // The first time: ask where the photos are.
                Ok(None) => {
                    let h = handle.clone();
                    handle
                        .dialog()
                        .file()
                        .set_title("Choose your photo library (photoRx only reads it)")
                        .pick_folder(
                            move |folder| match folder.and_then(|f| f.into_path().ok()) {
                                Some(root) => launch(h, Some(root), session, Instant::now()),
                                None => h.exit(0),
                            },
                        );
                }
                Err(e) => fail_in_window(&handle, e),
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("photorx desktop failed to start")
        .run(|app, event| match event {
            RunEvent::Exit => app.state::<Server>().stop(),
            #[cfg(target_os = "macos")]
            RunEvent::Opened { urls } => opened(app, urls),
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_names_its_file_from_its_own_folder() {
        let dir = std::env::temp_dir().join(format!("photorx-second-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("lake.phrx"), "").unwrap();
        let args = |a: &[&str]| a.iter().map(OsString::from).collect::<Vec<_>>().into_iter();
        let want = dir.join("lake.phrx").canonicalize().unwrap();
        // Relative to where it was started, past flags and --data's folder.
        assert_eq!(
            file_arg(args(&["--data", "x", "--y", "lake.phrx"]), &dir),
            Some(want.clone())
        );
        // A full path stays as it is; nothing, or no such file, is none.
        assert_eq!(
            file_arg(args(&[want.to_str().unwrap()]), Path::new("/")),
            Some(want)
        );
        assert_eq!(file_arg(args(&[]), &dir), None);
        assert_eq!(file_arg(args(&["gone.phrx"]), &dir), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_error_is_a_safe_javascript_string() {
        assert_eq!(js_string("a \"b\"\n\\c"), r#""a \"b\"\n\\c""#);
        assert_eq!(js_string("</script>"), r#""\u003c/script>""#);
        assert_eq!(js_string("\t\u{2028}"), r#""\u0009\u2028""#);
    }

    #[test]
    fn downloads_never_replace_a_file() {
        let dir = std::env::temp_dir().join(format!("photorx-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_name(&dir, "a.csv"), dir.join("a.csv"));
        std::fs::write(dir.join("a.csv"), "").unwrap();
        std::fs::write(dir.join("a-2.csv"), "").unwrap();
        assert_eq!(free_name(&dir, "a.csv"), dir.join("a-3.csv"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_link_names_its_file() {
        let u = |s: &str| tauri::Url::parse(s).unwrap();
        assert_eq!(
            link_name(&u("http://127.0.0.1:1/api/downloads/abc/Trips%202026.csv")),
            "Trips 2026.csv"
        );
        assert_eq!(
            link_name(&u("http://127.0.0.1:1/api/downloads/abc/%2E%2Ex")),
            "download"
        );
        assert_eq!(
            link_name(&u("http://127.0.0.1:1/api/downloads/abc/a%2Fb.jpg")),
            "a-b.jpg"
        );
    }
}
