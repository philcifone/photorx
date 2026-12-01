//! photoRx: a self-hosted photo culling tool that never writes to your
//! library. See SPEC.md.
//!
//! Module map:
//! - [`api`]: routes, access token
//! - [`assets`]: the embedded Svelte frontend (`build.rs`)
//! - [`db`]: SQLite schema and migrations
//! - [`headers`]: the background EXIF and fingerprint pass
//! - [`media`]: thumbnails, RAF and CR2 previews, fingerprints
//! - [`meta`]: reading EXIF
//! - [`scan`]: walking the library into the index
//! - [`watch`]: rescanning when the library changes

mod api;
mod assets;
mod backup;
mod browse;
mod db;
mod export;
mod folders;
mod headers;
mod media;
mod meta;
mod scan;
mod settings;
mod watch;

use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

/// Default port. glitchRx has 7878.
const DEFAULT_PORT: u16 = 7979;

/// The environment variable that carries the token.
const TOKEN_ENV: &str = "PHOTORX_TOKEN";

#[derive(Parser)]
#[command(
    name = "photorx",
    version,
    about = "Cull a photo library from any browser. Never changes its files."
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Serve the web GUI.
    Serve(ServeArgs),
    /// Copy the database to a backup file, safely, even while the server
    /// runs. Without --out: today's file in <data>/backups/, as the daily
    /// backup does.
    Backup(BackupArgs),
}

#[derive(clap::Args)]
struct BackupArgs {
    /// The data folder. Default: $XDG_DATA_HOME/photorx.
    #[arg(long)]
    data: Option<PathBuf>,
    /// Write the copy here instead.
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(clap::Args)]
struct ServeArgs {
    // Named as glitchRx's flag is (D-35); `--library` is the old name.
    /// The photo library: the folder photoRx indexes and culls. Only ever
    /// read.
    #[arg(long, visible_alias = "library", value_name = "LIBRARY")]
    root: PathBuf,
    /// Where photoRx keeps everything it writes: database, thumbnail
    /// cache, exports. Default: $XDG_DATA_HOME/photorx.
    #[arg(long)]
    data: Option<PathBuf>,
    /// Address to listen on. 0.0.0.0 for the LAN or a VPN (use a token).
    #[arg(long, default_value = "127.0.0.1")]
    host: IpAddr,
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
    /// Require an access token. Without a value it comes from --token-file
    /// or PHOTORX_TOKEN, or else one is generated and printed.
    #[arg(long, num_args = 0..=1, require_equals = true)]
    token: Option<Option<String>>,
    /// Read the access token from a file (its first line).
    #[arg(long)]
    token_file: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.cmd {
        Cmd::Serve(args) => serve(args),
        Cmd::Backup(args) => backup_cmd(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("photorx: {e:#}");
            ExitCode::from(1)
        }
    }
}

fn backup_cmd(args: BackupArgs) -> Result<()> {
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    let db = data.join("photorx.db");
    if !db.is_file() {
        bail!("no database at {}", db.display());
    }
    let out = match args.out {
        Some(out) => {
            backup::copy_to(&db, &out)?;
            out
        }
        None => backup::run(&data)?,
    };
    println!("{}", out.display());
    Ok(())
}

fn serve(args: ServeArgs) -> Result<()> {
    let library = args
        .root
        .canonicalize()
        .with_context(|| format!("--root {}", args.root.display()))?;
    if !library.is_dir() {
        bail!("--root {} is not a directory", library.display());
    }
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    std::fs::create_dir_all(&data).with_context(|| format!("--data {}", data.display()))?;
    let data = data.canonicalize()?;
    if data == library {
        bail!("--data must not be the library folder itself");
    }

    let file_token = args
        .token_file
        .as_deref()
        .map(read_token_file)
        .transpose()?;
    let (token, generated) = resolve_token(args.token, file_token, std::env::var(TOKEN_ENV).ok())?;

    let conn = db::open(&data.join(db::DB_FILE))?;
    let excluded = settings::load(&conn)?.excluded.into_iter().collect();
    // Leave a few cores for everything else on the machine.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let renders = threads.saturating_sub(2).max(2);
    let (watch, events) = watch::Watch::new();
    let state = Arc::new(api::AppState {
        library: library.clone(),
        data: data.clone(),
        token: token.clone(),
        db: Mutex::new(conn),
        renders: tokio::sync::Semaphore::new(renders),
        scans: Mutex::new(api::ScanQueue::default()),
        scan_folders: AtomicU64::new(0),
        scan_photos: AtomicU64::new(0),
        last_scan: Mutex::new(None),
        last_full: Mutex::new(None),
        folder_index: Mutex::new(None),
        watch,
        excluded: std::sync::RwLock::new(excluded),
        library_read_only: read_only_mount(&library).unwrap_or(false),
        reading_headers: AtomicBool::new(false),
        // Header reading is mostly waiting on the disk; half the render
        // slots keeps it from crowding out thumbnails.
        header_workers: (renders / 2).max(1),
        headers_read: AtomicU64::new(0),
        generation: AtomicU64::new(0),
        tree_generation: AtomicU64::new(0),
        home: browse::home_dir(),
        export: Mutex::new(None),
    });

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let addr = SocketAddr::new(args.host, args.port);
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .with_context(|| format!("cannot listen on {addr}"))?;
        announce(
            args.host,
            args.port,
            token.as_deref(),
            generated,
            &library,
            &data,
        );
        // Answer at once; the first scan runs in the background, watching
        // each folder as it reads it, and the tree fills in as it goes.
        watch::listen(state.clone(), events);
        api::request_full(&state);
        // The daily database backup (SPEC D-24): checked hourly, made once
        // a day while the setting is on. The first check waits a minute,
        // so startup's scan goes first.
        let daily = state.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            let mut every = tokio::time::interval(std::time::Duration::from_secs(3600));
            loop {
                every.tick().await;
                api::daily_backup(daily.clone()).await;
            }
        });
        // The safety-net full scan, when due (watch::safety_interval).
        let periodic = state.clone();
        tokio::spawn(async move {
            let mut every = tokio::time::interval(std::time::Duration::from_secs(60));
            loop {
                every.tick().await;
                if api::full_scan_due(&periodic) {
                    api::request_full(&periodic);
                }
            }
        });
        axum::serve(listener, api::router(state))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
                eprintln!("\nphotorx: stopped");
            })
            .await?;
        Ok(())
    })
}

fn default_data_dir() -> Result<PathBuf> {
    if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|x| !x.is_empty()) {
        return Ok(PathBuf::from(x).join("photorx"));
    }
    let home = std::env::var_os("HOME").context("no HOME; pass --data")?;
    Ok(PathBuf::from(home).join(".local/share/photorx"))
}

/// Print where to point a browser, plus warnings about exposure.
fn announce(
    host: IpAddr,
    port: u16,
    token: Option<&str>,
    generated: bool,
    library: &Path,
    data: &Path,
) {
    let suffix = match token {
        None => String::new(),
        Some(t) if generated => format!("/?token={t}"),
        Some(_) => "/?token=...".to_string(),
    };
    let url = |ip: IpAddr| match ip {
        IpAddr::V6(v6) => format!("http://[{v6}]:{port}{suffix}"),
        IpAddr::V4(v4) => format!("http://{v4}:{port}{suffix}"),
    };
    eprintln!("photorx serve {}", env!("CARGO_PKG_VERSION"));
    if host.is_unspecified() {
        // Listening everywhere: list this machine's addresses (LAN, VPN).
        let mut addrs: Vec<IpAddr> = if_addrs::get_if_addrs()
            .map(|v| v.into_iter().map(|i| i.ip()).collect())
            .unwrap_or_default();
        addrs.retain(|ip| ip.is_ipv4() || host.is_ipv6());
        addrs.sort_by_key(|ip| (ip.is_loopback(), *ip));
        addrs.dedup();
        for ip in addrs {
            eprintln!("  open {}", url(ip));
        }
    } else {
        eprintln!("  open {}", url(host));
    }
    eprintln!("  library: {}", library.display());
    match read_only_mount(library) {
        Some(true) => eprintln!("  library mount: read-only (both guards on)"),
        Some(false) => eprintln!(
            "  note: the library's mount is writable. photoRx never changes its files, but in \
             production mount it read-only as a second guard (a read-only bind mount, or \
             ReadOnlyPaths= in the systemd unit), with the export folder as its own mount"
        ),
        None => eprintln!("  note: could not tell whether the library's mount is read-only"),
    }
    eprintln!("  data: {}", data.display());
    if token.is_some() && !generated {
        eprintln!("  (the token is the one you supplied; it is not printed)");
    }
    if !host.is_loopback() && token.is_none() {
        eprintln!(
            "  warning: reachable from other machines with no access token \
             (set {TOKEN_ENV} or add --token)"
        );
    }
    if !assets::BUILT {
        eprintln!("  note: built without the web UI; run `just web` and rebuild");
    }
    eprintln!("  Ctrl-C to stop");
}

/// Whether the filesystem holding `path` is mounted read-only, from the
/// kernel's own flag (statvfs ST_RDONLY). This is what a read-only bind
/// mount, a container's `:ro` volume or systemd's `ReadOnlyPaths=` set.
/// None if the kernel cannot be asked.
fn read_only_mount(path: &Path) -> Option<bool> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs only writes into the struct we pass, and `c` is a
    // valid NUL-terminated path for the duration of the call.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    (rc == 0).then_some(st.f_flag & libc::ST_RDONLY != 0)
}

/// Pick the access token (glitchRx's rules): `--token=SECRET`, then
/// `--token-file`, then PHOTORX_TOKEN; a bare `--token` with none of those
/// generates one. Returns the token and whether it was generated (only a
/// generated token is printed, so a chosen one stays out of logs).
fn resolve_token(
    flag: Option<Option<String>>,
    file: Option<String>,
    env: Option<String>,
) -> Result<(Option<String>, bool)> {
    let given = |t: String, what: &str| -> Result<(Option<String>, bool)> {
        check_token(&t, what)?;
        Ok((Some(t), false))
    };
    if let Some(Some(t)) = &flag
        && !t.is_empty()
    {
        return given(t.clone(), "--token");
    }
    if let Some(t) = file {
        return given(t, "the --token-file");
    }
    if let Some(t) = env.filter(|t| !t.is_empty()) {
        return given(t, TOKEN_ENV);
    }
    Ok(match flag {
        Some(_) => (Some(random_hex(16)?), true),
        None => (None, false),
    })
}

/// A token travels in a URL and a cookie, so it is limited to characters
/// that need no escaping in either.
fn check_token(t: &str, what: &str) -> Result<()> {
    if t.is_empty() {
        bail!("{what} is empty");
    }
    if !t
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c))
    {
        bail!("{what} may only use letters, digits and -_.~");
    }
    Ok(())
}

fn read_token_file(path: &Path) -> Result<String> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("--token-file {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(path)
            && meta.permissions().mode() & 0o077 != 0
        {
            eprintln!(
                "photorx: warning: {} can be read by other users (chmod 600 it)",
                path.display()
            );
        }
    }
    Ok(text.lines().next().unwrap_or("").trim().to_string())
}

/// `n` random bytes from the kernel, as hex.
fn random_hex(n: usize) -> Result<String> {
    let mut buf = vec![0u8; n];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Option<String> {
        Some(v.to_string())
    }

    #[test]
    fn read_only_mount_check() {
        // /tmp is writable, and a path that does not exist cannot be asked
        // about. The read-only case needs a mount to test against; it was
        // checked by hand with a read-only bind mount in a user namespace.
        assert_eq!(read_only_mount(Path::new("/tmp")), Some(false));
        assert_eq!(read_only_mount(Path::new("/no/such/path")), None);
    }

    #[test]
    fn token_precedence() {
        assert_eq!(resolve_token(None, None, None).unwrap(), (None, false));
        assert_eq!(
            resolve_token(Some(s("flag")), s("file"), s("env")).unwrap(),
            (s("flag"), false)
        );
        assert_eq!(
            resolve_token(Some(None), s("file"), s("env")).unwrap(),
            (s("file"), false)
        );
        assert_eq!(
            resolve_token(Some(None), None, s("env")).unwrap(),
            (s("env"), false)
        );
        // PHOTORX_TOKEN alone switches the token on, as in glitchRx.
        assert_eq!(
            resolve_token(None, None, s("env")).unwrap(),
            (s("env"), false)
        );
        let (t, generated) = resolve_token(Some(None), None, s("")).unwrap();
        assert!(generated && t.unwrap().len() == 32);
        assert!(resolve_token(Some(s("bad token")), None, None).is_err());
    }
}
