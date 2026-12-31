//! photoRx: a self-hosted photo culling tool that never writes to your
//! library. See SPEC.md.
//!
//! Module map:
//! - [`api`]: routes, access token
//! - [`assets`]: the embedded Svelte frontend (`build.rs`)
//! - [`config`]: `config.toml`: the chosen library, the known ones, settings
//! - [`db`]: SQLite schema and migrations
//! - [`glrx`]: reading glitchRx projects in the library
//! - [`headers`]: the background EXIF and fingerprint pass
//! - [`logs`]: the log, and what never goes into it
//! - [`psd`]: the flattened picture in Photoshop files
//! - [`adding`]: adding a library, and finding one that was moved
//! - [`marks`]: marks files, written when a library is forgotten
//! - [`media`]: thumbnails, RAF and CR2 previews, fingerprints
//! - [`meta`]: reading EXIF
//! - [`moves`]: photos and folders renamed on disk
//! - [`restart`]: starting again in place, after a library switch
//! - [`share`]: one database for a library and those inside it
//! - [`view`]: the open library's paths, in full and short
//! - [`scan`]: walking the library into the index
//! - [`watch`]: rescanning when the library changes
//!
//! A library with one public function, [`run`], so that the fuzz targets
//! (`fuzz/`) can reach the file readers; `main.rs` is the program.

mod adding;
mod api;
mod assets;
mod away;
mod backup;
mod browse;
mod config;
mod db;
mod drives;
mod edit;
mod exif_out;
mod export;
mod find;
mod folders;
#[cfg(fuzzing)]
pub mod fuzzing;
mod glrx;
mod headers;
mod import;
mod keywords;
mod layout;
mod lists;
mod logs;
mod marks;
mod media;
mod meta;
mod moves;
mod notify;
mod pdf;
mod psd;
mod reach;
mod restart;
mod scan;
mod settings;
mod share;
mod sheet;
mod sound;
mod view;
mod watch;
mod xmp;

use std::io::Read;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

/// Default port. glitchRx has 7878.
/// photoRx's port unless `--port` says otherwise (D-15; Phil, 2026-12-07:
/// 4242, was 7979). Development runs on 7979, given by hand (`just serve`).
const DEFAULT_PORT: u16 = 4242;

/// The environment variable that carries the token.
pub(crate) const TOKEN_ENV: &str = "PHOTORX_TOKEN";
/// In the data folder, for `serve --desktop` (D-83): the token, kept so a
/// phone stays signed in from one start to the next.
pub(crate) const TOKEN_FILE: &str = "token";
/// In the data folder, for `serve --desktop`: the desktop app's own secret
/// (D-76). Its window sends it, so the server knows a request comes from
/// the person at this computer rather than from a page with only the token.
pub(crate) const DESKTOP_KEY_FILE: &str = "desktop-key";
/// Set by the desktop app where Linux's parent-death signal does not exist
/// (macOS): the app's process id, which the server watches ([`watch_parent`]).
pub(crate) const PARENT_ENV: &str = "PHOTORX_PARENT";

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
    /// Print the library chosen in Settings (nothing if none is yet). The
    /// desktop app asks this to know whether to ask for one.
    Library(LibraryArgs),
    /// Say which libraries are inside another, and what bringing their
    /// flags, stars and edits into its database would do. photoRx does it
    /// at its next start; this changes nothing.
    Merge(MergeArgs),
}

#[derive(clap::Args)]
struct MergeArgs {
    /// The data folder. Default: $XDG_DATA_HOME/photorx.
    #[arg(long)]
    data: Option<PathBuf>,
    /// Only say it (the only way there is).
    #[arg(long, required = true)]
    dry_run: bool,
}

#[derive(clap::Args)]
struct LibraryArgs {
    /// The data folder. Default: $XDG_DATA_HOME/photorx.
    #[arg(long)]
    data: Option<PathBuf>,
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
    /// read. Without it, the library chosen in Settings (D-41); with it,
    /// this library for this run, and Settings cannot switch it.
    #[arg(long, visible_alias = "library", value_name = "LIBRARY")]
    root: Option<PathBuf>,
    /// Where photoRx keeps everything it writes: database, thumbnail
    /// cache, exports. Default: $XDG_DATA_HOME/photorx.
    #[arg(long)]
    data: Option<PathBuf>,
    /// Address to listen on. 0.0.0.0 for the LAN or a VPN (use a token).
    /// Default 127.0.0.1, this computer only; with --desktop, as Settings'
    /// Open to other devices says.
    #[arg(long)]
    host: Option<IpAddr>,
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
    /// Require an access token. Without a value it comes from --token-file
    /// or PHOTORX_TOKEN, or else one is generated and printed.
    #[arg(long, num_args = 0..=1, require_equals = true)]
    token: Option<Option<String>>,
    /// Read the access token from a file (its first line).
    #[arg(long)]
    token_file: Option<PathBuf>,
    /// Serve for the desktop app (D-83), as the app itself or its systemd
    /// unit runs it: the token and the app's key from files in the data
    /// folder (made the first time, readable by you alone), the address
    /// from Settings' Open to other devices, and the app's own features
    /// (saving downloads, the system folder dialog) for its window.
    #[arg(long)]
    desktop: bool,
}

/// The whole program: `main.rs` only calls this.
pub fn run() -> ExitCode {
    // Before any thread starts: only the main thread holds it.
    restart::note_parent_death();
    let cli = Cli::parse();
    let result = match cli.cmd {
        Cmd::Serve(args) => serve(args),
        Cmd::Backup(args) => backup_cmd(args),
        Cmd::Library(args) => library_cmd(args),
        Cmd::Merge(args) => merge_cmd(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("photorx: {e:#}");
            ExitCode::from(1)
        }
    }
}

fn library_cmd(args: LibraryArgs) -> Result<()> {
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    // No data folder yet: no library either. Nothing is created here.
    if !data.join(config::CONFIG_FILE).is_file() {
        return Ok(());
    }
    let (store, _) = config::Store::open(&data)?;
    if let Some(l) = store.get().library {
        println!("{}", l.display());
    }
    Ok(())
}

fn merge_cmd(args: MergeArgs) -> Result<()> {
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    let found = if data.join(config::CONFIG_FILE).is_file() {
        let (store, _) = config::Store::open(&data)?;
        share::rehearse(&data, &store)?
    } else {
        Vec::new()
    };
    for (inner, outer, m) in &found {
        println!(
            "{} is inside {}. Its database would join the outer one's:",
            inner.path.display(),
            outer.path.display()
        );
        println!("  {} photos the outer one does not have", m.photos);
        println!(
            "  {} photos with a flag, stars, a label or a text",
            m.marked
        );
        println!("  {} edits", m.edits);
        println!("  {} layouts", m.layouts);
        println!("  {} photos marked in both: the later change wins", m.both);
    }
    if found.is_empty() {
        println!("nothing to merge");
    } else {
        println!("Nothing was changed. photoRx does this when it next starts.");
    }
    Ok(())
}

fn backup_cmd(args: BackupArgs) -> Result<()> {
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    // Every library's database (D-41); a 0.2 data folder has one, at the
    // top. --out copies the chosen library's (or the only one).
    let (store, _) = config::Store::open(&data)?;
    let cfg = store.get();
    let mut homes: Vec<PathBuf> = cfg.libraries.iter().map(|l| data.join(&l.folder)).collect();
    // Libraries inside one another share one.
    homes.sort();
    homes.dedup();
    if let Some(out) = args.out {
        let home = cfg
            .library
            .as_deref()
            .and_then(|p| cfg.find(p))
            .map(|l| data.join(&l.folder))
            .unwrap_or_else(|| data.clone());
        let db = home.join(db::DB_FILE);
        if !db.is_file() {
            bail!("no database at {}", db.display());
        }
        backup::copy_to(&db, &out)?;
        println!("{}", out.display());
        return Ok(());
    }
    if homes.is_empty() {
        homes.push(data.clone());
    }
    let mut made = 0;
    for home in homes {
        if home.join(db::DB_FILE).is_file() {
            println!("{}", backup::run(&home)?.display());
            made += 1;
        }
    }
    if made == 0 {
        bail!("no database in {}", data.display());
    }
    Ok(())
}

/// What a run of the server serves.
struct Place {
    /// The library, and where it is in the index: `top` and `view` as in
    /// `api::AppState`.
    library: PathBuf,
    top: PathBuf,
    view: String,
    library_data: PathBuf,
    without: Option<api::Without>,
}

/// The library: --root for this run (pinned), else the one chosen in Settings
/// (D-41); or none, for the page to ask for one (SPEC 3.8).
fn place(root: Option<PathBuf>, data: &Path, store: &config::Store) -> Result<Place> {
    let (given, what) = match (root, store.get().library) {
        (Some(r), _) => (r, "--root"),
        (None, Some(l)) => (l, "the library chosen in Settings"),
        (None, None) => return no_place(data, None),
    };
    // One inside another whose own folder is gone may only have a new name,
    // which the first scan finds (api.rs).
    let known = store.get().find(&given).cloned();
    let renamed = known
        .as_ref()
        .is_some_and(|l| !l.inside.is_empty() && reach::folder(&l.top(), reach::PATIENT).is_some());
    // Opened before: its index opens without its photos (away.rs).
    let indexed = known
        .as_ref()
        .is_some_and(|l| data.join(&l.folder).join(db::DB_FILE).is_file());
    // All of it asked in one go: a drive may answer once and then no more.
    let found = reach::ask(&given, reach::PATIENT, |p| {
        p.canonicalize().map(|l| (l.is_dir(), l))
    });
    let library = match found {
        Some(Ok((true, l))) => l,
        _ if renamed || (indexed && what != "--root") => given,
        // A drive that is not there yet, or a folder that was moved.
        _ if what != "--root" => {
            return no_place(data, Some(known.map_or(given, |l| l.top())));
        }
        None => bail!("{what}, {}, is not answering", given.display()),
        Some(found) => {
            let (_, l) = found.with_context(|| format!("{what}, {}", given.display()))?;
            bail!("{what}, {}, is not a directory", l.display());
        }
    };
    if data == library || library.starts_with(data) {
        bail!("the library must not be photoRx's data folder, or inside it");
    }
    // Its own folder for its database and backups; registered on first
    // use, and remembered as the choice when given with --root and none
    // was chosen yet (a first start).
    let entry = store.update(|c| -> Result<config::Library, String> {
        if c.library.is_none() {
            c.library = Some(library.clone());
        }
        Ok(c.register(&library, data, &|l, inside| {
            share::left_out(data, l, inside).unwrap_or(true)
        }))
    });
    let entry = entry.map_err(|e| anyhow::anyhow!(e))?;
    // Libraries inside one another with a database each: into one (SPEC
    // 3.6). If that fails they stay apart, as they were, until next time.
    match share::settle(data, store) {
        Ok(done) => {
            for (l, m) in done {
                tracing::info!(
                    photos = m.photos,
                    marked = m.marked,
                    edits = m.edits,
                    layouts = m.layouts,
                    both = m.both,
                    "{} now shares the database of the library it is in",
                    l.path.display()
                );
            }
        }
        Err(e) => tracing::error!("libraries inside one another stay apart: {e:#}"),
    }
    let entry = store.get().find(&library).cloned().unwrap_or(entry);
    let library_data = data.join(&entry.folder);
    std::fs::create_dir_all(&library_data)
        .with_context(|| format!("creating {}", library_data.display()))?;
    clear_stand_in(data);
    Ok(Place {
        library,
        top: entry.top(),
        view: entry.inside,
        library_data,
        without: None,
    })
}

/// The stand-in library's folder in the data folder.
const STAND_IN: &str = "no-library";

/// Nothing to serve: an empty library of photoRx's own stands in, so that
/// everything runs, and the page asks for a real one. `gone`: the chosen
/// library's folder (the outer one's, for one inside another), not found.
fn no_place(data: &Path, gone: Option<PathBuf>) -> Result<Place> {
    clear_stand_in(data);
    let library_data = data.join(STAND_IN);
    let library = library_data.join("photos");
    std::fs::create_dir_all(&library).with_context(|| format!("creating {}", library.display()))?;
    match &gone {
        Some(g) => tracing::warn!("the library {} is not there", g.display()),
        None => tracing::info!("no library yet; the page asks for one"),
    }
    Ok(Place {
        top: library.clone(),
        library,
        view: String::new(),
        library_data,
        without: Some(api::Without { gone }),
    })
}

/// Take the stand-in away again. It never held anything.
fn clear_stand_in(data: &Path) {
    let home = data.join(STAND_IN);
    let _ = config::delete_library_files(&home);
    let _ = std::fs::remove_dir(home.join("photos"));
    let _ = std::fs::remove_dir(home);
}

/// Start again once the library's folder is there: a network drive may be
/// ready only after photoRx is.
fn wait_for(gone: PathBuf, state: &Arc<api::AppState>) {
    let token = state.token.clone();
    std::thread::spawn(move || {
        while !gone.is_dir() {
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        tracing::info!("{} is there now; starting again with it", gone.display());
        let e = restart::exec_self(token.as_deref());
        tracing::error!("could not restart ({e}); it opens at the next start");
    });
}

fn serve(args: ServeArgs) -> Result<()> {
    let data = match args.data {
        Some(d) => d,
        None => default_data_dir()?,
    };
    // The desktop app's server has no terminal to say things on, so it also
    // keeps a file; one that systemd runs has the journal.
    logs::init(args.desktop && std::env::var_os("JOURNAL_STREAM").is_none());
    std::fs::create_dir_all(&data).with_context(|| format!("--data {}", data.display()))?;
    let data = data.canonicalize()?;
    let (store, created) = config::Store::open(&data)?;

    let pinned = args.root.is_some();
    let Place {
        library,
        top,
        view,
        library_data,
        without,
    } = place(args.root, &data, &store)?;

    // The desktop app's server keeps its token and the app's key in the
    // data folder (D-83); otherwise the token is as given.
    let (token, generated) = if args.desktop && args.token.is_none() && args.token_file.is_none() {
        (Some(secret_file(&data.join(TOKEN_FILE))?), false)
    } else {
        let file_token = args
            .token_file
            .as_deref()
            .map(read_token_file)
            .transpose()?;
        resolve_token(args.token, file_token, std::env::var(TOKEN_ENV).ok())?
    };
    let desktop_key = args
        .desktop
        .then(|| secret_file(&data.join(DESKTOP_KEY_FILE)))
        .transpose()?;
    // Where to listen: as given; else, for the desktop app, as Settings
    // says; else this computer only.
    let open = args.desktop && store.get().open_to_other_devices;
    let host = args.host.unwrap_or(if open {
        IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    });

    let conn = db::open(&library_data.join(db::DB_FILE))?;
    // The library's top folder, before the server answers: on a new
    // library the page asks for it at once, and the first scan writes it
    // only with its first batch (a 404 after switching libraries, Phil,
    // 2026-12-06). The scan fills in the rest as before.
    db::ensure_folder(&conn, &view)?;
    if created {
        // A 0.2 data folder: its settings were all in the database.
        store
            .update(|c| settings::adopt(&conn, c).map_err(|e| format!("{e:#}")))
            .map_err(|e| anyhow::anyhow!(e))?;
    }
    let renames = moves::untold(&conn)?;
    let restored = marks::restored(&conn)?;
    let excluded = settings::excluded(&conn)?.into_iter().collect();
    // Leave a few cores for everything else on the machine.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let renders = threads.saturating_sub(2).max(2);
    let (watch, events) = watch::Watch::new();
    let state = Arc::new(api::AppState {
        library: top,
        view: view.clone(),
        data: data.clone(),
        library_data: library_data.clone(),
        config: store,
        pinned,
        token: token.clone(),
        db: Mutex::new(conn),
        renders: Arc::new(tokio::sync::Semaphore::new(renders)),
        scans: Mutex::new(api::ScanQueue::default()),
        scan_now: Mutex::new(None),
        scan_stop: AtomicBool::new(false),
        renamed: Mutex::new(renames),
        restoring: Mutex::new(restored),
        last_scan: Mutex::new(None),
        folder_index: Mutex::new(None),
        watch,
        excluded: std::sync::RwLock::new(excluded),
        // Nothing goes into the stand-in.
        library_read_only: without.is_some()
            || reach::ask(&library, reach::PATIENT, read_only_mount)
                .flatten()
                .unwrap_or(false),
        without,
        reading_headers: AtomicBool::new(false),
        // Header reading is mostly waiting on the disk; half the render
        // slots keeps it from crowding out thumbnails.
        header_workers: (renders / 2).max(1),
        headers_read: AtomicU64::new(0),
        generation: AtomicU64::new(0),
        tree_generation: AtomicU64::new(0),
        home: browse::home_dir(),
        presence: Default::default(),
        export: Mutex::new(None),
        edit_exports: Default::default(),
        books: Default::default(),
        import: Default::default(),
        downloads: Default::default(),
        desktop_key,
        port: args.port,
        open,
        cookie: api::token_cookie(args.port),
        saved: Default::default(),
        edit_names: Default::default(),
        layout_pictures: Default::default(),
        long_edges: Default::default(),
        full_renders: Default::default(),
        prefixes: Default::default(),
        kept: Default::default(),
        sensors: Default::default(),
        full_sources: Default::default(),
        smush_source: Default::default(),
        parts: Default::default(),
    });

    watch_parent();
    if let Some(gone) = state.without.as_ref().and_then(|w| w.gone.clone()) {
        wait_for(gone, &state);
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let addr = SocketAddr::new(host, args.port);
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .with_context(|| format!("cannot listen on {addr}"))?;
        announce(
            host,
            args.port,
            token.as_deref(),
            generated,
            state.without.is_none().then_some(library.as_path()),
            &library_data,
        );
        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            address = %addr,
            library = %library.display(),
            data = %library_data.display(),
            token = token.is_some(),
            "started"
        );
        // Listening: tell systemd, when it started us (the Status: line).
        notify::ready(&library);
        // Answer at once; the first scan runs in the background, watching
        // each folder as it reads it, and the tree fills in as it goes.
        watch::listen(state.clone(), events);
        // Quick: into the folders that changed while photoRx was off. (On a
        // new library, that is all of them.)
        api::request_scan(&state, view, scan::Look::Quick, api::Why::Start);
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
        // With each caller's address, for a refused sign-in in the log.
        let app = api::router(state).into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
                tracing::info!("stopping");
            })
            .await?;
        Ok(())
    })
}

/// Stop when the desktop app that started this server is gone, where
/// Linux's parent-death signal is not there to do it (macOS). The app puts
/// its process id in `PHOTORX_PARENT`; once this process's parent is
/// anything else, the app has died and the server was handed to launchd.
/// Checked each second, which is soon enough for a server nobody can see.
fn watch_parent() {
    if cfg!(target_os = "linux") {
        return;
    }
    let Some(app) = std::env::var(PARENT_ENV)
        .ok()
        .and_then(|p| p.parse::<libc::pid_t>().ok())
    else {
        return;
    };
    std::thread::spawn(move || {
        loop {
            // SAFETY: getppid has no arguments and cannot fail.
            if unsafe { libc::getppid() } != app {
                tracing::info!("the desktop app is gone; stopping");
                std::process::exit(0);
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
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
    library: Option<&Path>,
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
    match library {
        Some(l) => eprintln!("  library: {}", l.display()),
        None => eprintln!("  no library yet: the page asks for one"),
    }
    let mount = |l: &Path| reach::ask(l, reach::PATIENT, read_only_mount).flatten();
    match library.map_or(Some(true), mount) {
        Some(true) if library.is_none() => {}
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
            tracing::warn!(
                "{} can be read by other users (chmod 600 it)",
                path.display()
            );
        }
    }
    Ok(text.lines().next().unwrap_or("").trim().to_string())
}

/// A secret kept in a file in the data folder (D-83): its first line, or,
/// if the file is missing or holds too short a line, a new one written
/// there, readable by its owner alone. Written whole and renamed into
/// place, so a reader never sees half of one.
pub(crate) fn secret_file(path: &Path) -> Result<String> {
    if let Ok(text) = std::fs::read_to_string(path) {
        let line = text.lines().next().unwrap_or("").trim();
        if line.len() >= 32 {
            return Ok(line.to_string());
        }
    }
    write_secret(path)
}

/// A new secret into `path` (mode 600), replacing any there.
pub(crate) fn write_secret(path: &Path) -> Result<String> {
    use std::os::unix::fs::OpenOptionsExt;
    let secret = random_hex(16)?;
    let part = path.with_extension("part");
    let _ = std::fs::remove_file(&part);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&part)
        .with_context(|| format!("writing {}", part.display()))?;
    std::io::Write::write_all(&mut f, format!("{secret}\n").as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&part, path).with_context(|| format!("writing {}", path.display()))?;
    Ok(secret)
}

/// `n` random bytes from the kernel, as hex.
pub(crate) fn random_hex(n: usize) -> Result<String> {
    let mut buf = vec![0u8; n];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_file_is_made_once_and_kept_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("token");
        let first = secret_file(&path).unwrap();
        assert_eq!(first.len(), 32);
        assert_eq!(secret_file(&path).unwrap(), first, "read back, not remade");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        // A new one replaces it.
        assert_ne!(write_secret(&path).unwrap(), first);
        // A damaged file is replaced rather than trusted.
        std::fs::write(&path, "short\n").unwrap();
        assert_eq!(secret_file(&path).unwrap().len(), 32);
    }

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
