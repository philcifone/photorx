//! HTTP routes and the access token (SPEC 5 and 6).
//!
//! The token guard is glitchRx's (`crates/glitchrx-serve/src/api.rs`), kept
//! behaviorally identical: a cookie, or `?token=` once, which sets the
//! cookie and redirects to the clean URL.

mod book;
mod layouts;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use glitchrx_core::paper::Print;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::db::{self, DB_FILE, DecisionPatch};
use crate::edit::looks::{self, Look, LookError};
use crate::folders::{self, Folder};
use crate::media::{self, Tier};
use crate::sound::{self, Finally, Hold, HoldRw};
use crate::{
    adding, assets, away, browse, drives, export, logs, marks, moves, reach, scan, view, watch,
};

/// Bumped when thumbnails change; part of each cached file's name.
const THUMB_VERSION: u32 = 2;

/// The token cookie's name before 0.15.0, still read so nobody is signed
/// out by the update. Browsers keep cookies per host, not per port, so two
/// photoRx servers on one computer (the installed app and a development
/// server) shared it and signed each other out.
const OLD_TOKEN_COOKIE: &str = "photorx_token";

/// The token cookie's name for a server on `port` (D-83).
pub fn token_cookie(port: u16) -> String {
    format!("photorx_token_{port}")
}

/// Why no library is open.
pub struct Without {
    /// The chosen one's folder, which is not there; None: none was chosen.
    pub gone: Option<PathBuf>,
}

/// Shared server state.
pub struct AppState {
    /// The folder the index's paths start from: the library that is open, or
    /// the outermost one it is inside of (view.rs).
    pub library: PathBuf,
    /// Where the open library is in that one, "" if it is that one. Paths
    /// from and to the page are relative to it (`AppState::opened`); the
    /// scanner's and the database's are relative to `library`.
    pub view: String,
    /// The data folder: config, thumbnail cache, default exports.
    pub data: PathBuf,
    /// This library's own folder inside it (D-41): its database and
    /// backups. The data folder itself for the first library.
    pub library_data: PathBuf,
    /// `config.toml`: the chosen library, the known ones, settings.
    pub config: crate::config::Store,
    /// The library was given with --root: Settings cannot switch it.
    pub pinned: bool,
    pub token: Option<String>,
    pub db: Mutex<Connection>,
    /// Thumbnails rendered at once. Decoding is CPU-bound; the limit keeps
    /// a grid of a thousand lazy images from queueing a thousand threads.
    pub renders: Arc<Semaphore>,
    /// Scans asked for and not yet run, and whether the scan thread runs.
    pub scans: Mutex<ScanQueue>,
    /// The scan under way that was asked for as such, for the page to show;
    /// not the small ones changes and opened folders lead to.
    pub scan_now: Mutex<Option<ScanNow>>,
    /// Someone pressed Stop.
    pub scan_stop: AtomicBool,
    /// Folders found under another name, for the page to say so once (SPEC
    /// 3.4). Kept in the database too (`moves::untold`), in full.
    pub renamed: Mutex<Vec<moves::Renamed>>,
    /// Marks being put back into the library, or how that went, until the
    /// page says it was read (marks.rs).
    pub restoring: Mutex<Option<marks::Progress>>,
    /// The last scan of the whole library, and when it ended.
    pub last_scan: Mutex<Option<(Instant, scan::Report)>>,
    /// The folder tree in memory (folders.rs).
    pub folder_index: Mutex<Option<Arc<folders::Index>>>,
    /// The library's inotify watches.
    pub watch: watch::Watch,
    /// Folders left out of the library (D-38), relative to it: the
    /// `excluded` setting, kept here for the scanner.
    pub excluded: std::sync::RwLock<std::collections::HashSet<String>>,
    /// Whether the library's mount is read-only (the second guard, SPEC 2.1).
    pub library_read_only: bool,
    /// No library is open; an empty one stands in (SPEC 3.8).
    pub without: Option<Without>,
    /// The header pass (headers.rs) is running.
    pub reading_headers: AtomicBool,
    /// Threads the header pass uses.
    pub header_workers: usize,
    /// Photos whose headers were read since startup (for progress).
    pub headers_read: AtomicU64,
    /// Goes up whenever what the GUI shows may have changed (photos added,
    /// moved or gone; capture dates read). Pages poll it and reload.
    pub generation: AtomicU64,
    /// Goes up with every batch a scan commits: the folder tree may have
    /// grown, but no folder's photos changed (each folder's photos commit
    /// together). Pages reload the tree, not the open folder.
    pub tree_generation: AtomicU64,
    /// The server user's home folder.
    pub home: Option<PathBuf>,
    /// Whether the library's drive is there (away.rs).
    pub presence: away::Presence,
    /// The running or last export (one at a time).
    pub export: Mutex<Option<Arc<export::Job>>>,
    /// Exports of edits under way, by the page's id (D-53, glitchRx's
    /// D-85): their progress, and Cancel.
    pub edit_exports: Arc<crate::edit::jobs::Jobs>,
    /// PDFs of photos and layouts being made, or just made.
    pub books: book::Books,
    /// Cards, and the running or last import from one.
    pub import: crate::import::Desk,
    /// Finished edit exports waiting behind a download link.
    pub downloads: crate::edit::downloads::Downloads,
    /// The desktop app's secret (`serve --desktop`, D-76, D-83): a request
    /// carrying it comes from the app's own window, at this computer. Only
    /// such requests get the app's features: downloads saved by photoRx
    /// itself into the Downloads folder setting (the web view has no
    /// download bar, D-74), Show in folder, any folder from the system's
    /// dialog, and the server's own switches. A phone using the same
    /// server gets none of them.
    pub desktop_key: Option<String>,
    /// The port this server listens on, and whether on the network (Open to
    /// other devices, D-83).
    pub port: u16,
    pub open: bool,
    /// The token cookie's name, which carries the port (D-83).
    pub cookie: String,
    /// Files saved that way, the newest last: the only paths Show in
    /// folder will open.
    pub saved: Mutex<Vec<PathBuf>>,
    /// The name each photo's edit was last exported under (its stem), for
    /// the next export to suggest (glitchRx's D-93). Kept while the server
    /// runs.
    pub edit_names: Mutex<std::collections::HashMap<i64, String>>,
    /// Layouts' photos as last rendered for the page (api/layouts.rs).
    pub layout_pictures: Mutex<layouts::Pictures>,
    /// Each photo's long edge at full size, as found (`photo_long_edge`).
    pub long_edges: Mutex<std::collections::HashMap<i64, u32>>,
    /// Full-resolution renders kept for the zoomed view's patches (glitchRx
    /// D-42): the photo, the setlist they show, the picture. The newest
    /// last; two at most (the edit and the original, for comparing).
    pub full_renders: Mutex<Vec<FullRender>>,
    /// The zoomed view's prefix (`edit::part`): a photo's steps up to the
    /// last one that needs the whole picture, at full resolution, kept so
    /// a later step's patches render only the part on screen. One at most
    /// (about 150 MB for a 26 MP raw); keyed by the photo and those steps.
    pub prefixes: Mutex<Vec<(i64, String, Arc<glitchrx_core::raster::Picture>)>>,
    /// The photo being edited, step by step at preview size, so a change
    /// runs only the steps from it on.
    pub kept: Arc<crate::edit::kept::Kept>,
    /// Raws decoded and demosaiced for editing (rx-raw's slow half, D-60),
    /// the two newest photos' (about 150 MB each at 26 MP); `None` for a
    /// project whose original is not a raw.
    pub sensors: Mutex<Vec<(i64, Option<Arc<rx_raw::Sensor>>)>>,
    /// The last photo decoded at full size for the zoomed view, if not a
    /// raw (`full_source`).
    pub full_sources: Mutex<Vec<(i64, Arc<FullSource>)>>,
    /// The smushed picture the zoomed view last started from, by
    /// fingerprint, with the photo's color profile (`part_patch`).
    pub smush_source: Mutex<Option<(String, Arc<FullSource>)>>,
    /// What the zoomed view's last renders left for the next
    /// (`edit::parts`).
    pub parts: crate::edit::parts::Parts,
}

pub type Shared = Arc<AppState>;

impl AppState {
    /// The requests' database connection, whatever happened to the last
    /// request that held it (sound.rs).
    pub fn db(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.db.hold()
    }

    /// The folder of the library that is open.
    pub fn opened(&self) -> PathBuf {
        if self.view.is_empty() {
            self.library.clone()
        } else {
            self.library.join(&self.view)
        }
    }

    /// An index path as the page has it. One from outside the library (a
    /// loose project's, in full) stays as it is.
    fn shown<'a>(&self, path: &'a str) -> &'a str {
        view::short(&self.view, path).unwrap_or(path)
    }

    /// This library's database file.
    pub fn db_file(&self) -> PathBuf {
        self.library_data.join(DB_FILE)
    }
}

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/api/status", get(status))
        .route("/api/folders", get(root_folder))
        .route("/api/folders/{id}", get(one_folder))
        .route("/api/folders/{id}/photos", get(folder_photos))
        .route("/api/folders/{id}/below", get(photos_below))
        .route("/api/thumb/{id}/{tier}", get(thumb))
        .route("/api/rescan", post(rescan))
        .route("/api/rescan/stop", post(stop_scan))
        .route("/api/renamed/read", post(renamed_read))
        .route("/api/restored/read", post(restored_read))
        .route("/api/folders/{id}/look", post(look_into))
        .route("/api/photos", patch(update_photos))
        .route("/api/keywords", get(list_keywords))
        .route("/api/keywords/rename", post(rename_keyword))
        .route("/api/keywords/of", post(keywords_of))
        .route("/api/keywords/photos", get(keyword_photos))
        .route("/api/search", get(search_photos))
        .route("/api/keywords/delete", post(delete_keyword))
        .route("/api/photos/{id}", get(photo_detail).patch(update_photo))
        .route(
            "/api/photos/{id}/edit",
            get(get_edit).put(put_edit).delete(delete_edit),
        )
        .route("/api/photos/{id}/dupe", post(make_dupe).delete(remove_dupe))
        .route("/api/photos/{id}/preview", post(preview))
        .route("/api/photos/{id}/raw", get(raw_info))
        .route("/api/photos/{id}/raw/neutral", post(raw_neutral))
        .route("/api/photos/{id}/raw/clipped", post(raw_clipped))
        .route("/api/photos/{id}/zones", post(zone_view))
        .route("/api/upright", post(upright))
        .route("/api/photos/{id}/histogram", post(histogram))
        .route("/api/photos/{id}/color", post(color_at))
        .route("/api/photos/{id}/spot-source", post(spot_source))
        .route("/api/photos/{id}/mask", post(mask_view))
        .route("/api/photos/{id}/cutout", post(cutout))
        .route("/api/photos/{id}/smush", post(smush))
        .route("/api/smush/{picture}", get(smush_held))
        .route("/api/effects", get(effects))
        .route("/api/fonts", get(fonts))
        .route("/api/letters", post(letters))
        .route("/api/photos/{id}/export", post(export_edit))
        .route("/api/photos/{id}/save-to", post(save_edit_to))
        .route("/api/photos/{id}/suggest", post(suggest_name))
        .route("/api/photos/{id}/last-save", get(last_save))
        .route("/api/photos/{id}/save-over", post(save_over))
        .route("/api/exports/{job}", get(edit_export_progress))
        .route("/api/exports/{job}/cancel", post(cancel_edit_export))
        .route("/api/downloads", post(stash_download))
        .route("/api/downloads/{id}/{name}", get(fetch_download))
        .merge(layouts::routes())
        .merge(book::routes())
        .route("/api/looks", get(list_looks))
        .route(
            "/api/looks/{name}",
            axum::routing::put(save_look).delete(delete_look),
        )
        .route("/api/recipe/to-toml", post(recipe_to_toml))
        .route("/api/recipe/from-toml", post(recipe_from_toml))
        .route("/api/settings", get(get_settings).patch(patch_settings))
        .route("/api/backup", post(backup_now))
        .route("/api/library", post(switch_library).delete(delete_library))
        .route("/api/library/look", get(look_at_folder))
        .route("/api/library/moved", post(moved_library))
        .route("/api/library/kept", get(kept_marks))
        .route("/api/library/forget", post(forget_library))
        .route(
            "/api/marks",
            get(list_marks)
                .put(upload_marks)
                .layer(axum::extract::DefaultBodyLimit::max(MARKS_LIMIT)),
        )
        .route("/api/marks/restore", post(restore_marks))
        .route("/api/marks/{name}", get(download_marks))
        .route("/api/dirs", get(list_dirs).post(new_dir))
        .route("/api/browse", axum::routing::put(set_browse))
        .route("/api/export", get(export_progress).post(start_export))
        .route("/api/sidecars", post(write_sidecars))
        .route("/api/list", post(download_list))
        .route("/api/sheet", post(download_sheet))
        .route("/api/sheet/fonts/{id}", get(sheet_font))
        .route("/api/save-download", post(save_download))
        .route("/api/reveal", post(reveal))
        .route("/api/desktop/open", post(set_open))
        .route("/api/desktop/project", post(open_project))
        .route("/api/desktop/token", post(new_token))
        .route("/api/desktop/qr", get(address_qr))
        .route("/api/export/cancel", post(cancel_export))
        .route("/api/cards", get(list_cards))
        .route("/api/cards/{id}/open", post(open_card))
        .route("/api/cards/{id}/photos", get(card_photos))
        .route("/api/cards/{id}/thumb", get(card_thumb))
        .route("/api/cards/{id}/eject", post(eject_card))
        .route("/api/import", get(import_progress).post(start_import))
        .route("/api/import/again", post(import_again))
        .route("/api/import/cancel", post(cancel_import))
        .fallback(assets::serve)
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        // A handler that panics answers 500 instead of dropping the
        // connection.
        .layer(CatchPanicLayer::custom(panicked))
        // Outermost, so the log has every answer.
        .layer(middleware::from_fn(logs::requests))
        .with_state(state)
}

/// The answer to a request whose handler panicked. (The hook in `logs` has
/// said what, and where.)
fn panicked(_: Box<dyn std::any::Any + Send>) -> Response {
    ApiError(
        StatusCode::INTERNAL_SERVER_ERROR,
        "something went wrong inside photoRx".into(),
    )
    .into_response()
}

/// Make today's backup if backups are on and it is not made yet.
pub async fn daily_backup(st: Shared) {
    let on = {
        let db = st.db();
        crate::settings::load(&db, &st.config.get(), &st.view)
            .map(|s| s.backups)
            .unwrap_or(true)
    };
    if !on || crate::backup::done_today(&st.library_data) {
        return;
    }
    let data = st.library_data.clone();
    match tokio::task::spawn_blocking(move || crate::backup::run(&data)).await {
        Ok(Ok(out)) => tracing::info!("backed up the database to {}", out.display()),
        Ok(Err(e)) => tracing::error!("backup failed: {e:#}"),
        Err(e) => tracing::error!("backup failed: {e}"),
    }
}

/// Why a scan of the library runs, as the page says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// photoRx started: anything may have changed while it was off.
    Start,
    /// Someone came back to photoRx after a while.
    Back,
    /// Someone pressed the key.
    Asked,
    /// More changed at once than the system could say.
    Missed,
}

/// A scan asked for as such.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The folder to look at, with all below it, as the index has it.
    folder: String,
    look: scan::Look,
    why: Why,
}

impl Ask {
    /// Whether doing this one does the other as well.
    fn covers(&self, other: &Ask) -> bool {
        self.look >= other.look && view::within(&self.folder, &other.folder)
    }
}

/// The scan the page shows.
pub struct ScanNow {
    ask: Ask,
    started: Instant,
    /// The folder being looked at, as the page has it.
    current: String,
    folders: u64,
    /// How many folders the index has there: 0 the first time.
    known: u64,
}

/// Scans waiting to run. Requests made while a scan runs pile up here.
#[derive(Default)]
pub struct ScanQueue {
    /// The scan thread is running.
    pub running: bool,
    /// Scans of the library, or of a folder and all below it, in turn.
    pub asked: std::collections::VecDeque<Ask>,
    /// Paths the watcher saw change (scan::resolve makes scopes of them).
    /// These, and `opened`, go ahead of a scan under way.
    pub changed: Vec<String>,
    /// Folders just opened on a page, their own photos to be looked at.
    pub opened: Vec<String>,
}

/// Ask for a scan of the library, or of a folder and all below it.
pub fn request_scan(st: &Shared, folder: String, look: scan::Look, why: Why) {
    let ask = Ask { folder, look, why };
    let mut q = st.scans.hold();
    if q.asked.iter().any(|a| a.covers(&ask)) {
        return;
    }
    q.asked.retain(|a| !ask.covers(a));
    q.asked.push_back(ask);
    run_scans(st, q);
}

/// Ask for a look at what changed at these paths (relative to the library;
/// "" means it could be anywhere).
pub fn request_changes(st: &Shared, changed: Vec<String>) {
    let (anywhere, changed): (Vec<_>, Vec<_>) = changed.into_iter().partition(|c| c.is_empty());
    if !anywhere.is_empty() {
        request_scan(st, st.view.clone(), scan::Look::Quick, Why::Missed);
    }
    if changed.is_empty() {
        return;
    }
    let mut q = st.scans.hold();
    q.changed.extend(changed);
    run_scans(st, q);
}

/// How long photoRx may have been left alone before coming back to it has
/// the library looked at again.
const BACK_AFTER: Duration = Duration::from_secs(15 * 60);

/// Start the scan thread unless it is running. It runs on a thread of its
/// own rather than tokio's blocking pool: on a big library a full scan
/// takes many minutes.
fn run_scans(st: &Shared, mut q: std::sync::MutexGuard<'_, ScanQueue>) {
    if q.running {
        return;
    }
    q.running = true;
    drop(q);
    let st2 = st.clone();
    let spawned = std::thread::Builder::new()
        .name("photorx-scan".into())
        .spawn(move || scan_thread(st2));
    if let Err(e) = spawned {
        tracing::error!("cannot start indexing: {e}");
        st.scans.hold().running = false;
    }
}

/// What the scan tells the rest of the server as it goes, and asks it.
struct ScanHooks<'a> {
    st: &'a Shared,
    /// A scan the page shows, which can be stopped and lets changes go
    /// first; not one for those changes.
    shown: bool,
}

impl scan::Hooks for ScanHooks<'_> {
    fn skip(&self, dir: &std::path::Path) -> bool {
        // The data folder may sit inside the library; never index it.
        if dir == self.st.data {
            return true;
        }
        let excluded = self.st.excluded.hold_read();
        !excluded.is_empty()
            && dir
                .strip_prefix(&self.st.library)
                .ok()
                .and_then(|rel| rel.to_str())
                .is_some_and(|rel| excluded.contains(rel))
    }
    fn entering(&mut self, dir: &std::path::Path) {
        self.st.watch.add(dir);
        if self.shown
            && let Some(now) = self.st.scan_now.hold().as_mut()
        {
            let path = browse::relative(&self.st.library, dir);
            now.current = self.st.shown(&path).to_string();
        }
    }
    fn known(&mut self, folders: u64) {
        if self.shown
            && let Some(now) = self.st.scan_now.hold().as_mut()
        {
            now.known = folders;
        }
    }
    fn committed(&mut self, folders: u64, _photos: u64) {
        if self.shown
            && let Some(now) = self.st.scan_now.hold().as_mut()
        {
            now.folders = folders;
        }
    }
    fn wrote(&mut self) {
        if self.shown {
            self.st.tree_generation.fetch_add(1, Ordering::SeqCst);
        }
    }
    fn stopped(&self) -> bool {
        self.shown && self.st.scan_stop.load(Ordering::SeqCst)
    }
    fn there(&self) -> bool {
        away::check(self.st).is_none()
    }
    fn waiting(&self) -> bool {
        self.shown && {
            let q = self.st.scans.hold();
            !q.changed.is_empty() || !q.opened.is_empty() || self.st.import.busy()
        }
    }
    /// What changed goes first; and while an import copies, the disk is its.
    fn changes(&mut self, conn: &rusqlite::Connection) {
        loop {
            look_at_changes(self.st, conn);
            if !self.st.import.busy() || self.stopped() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

/// Scan what changed, and the folders just opened, if any wait. Whether
/// anything was new, gone or moved.
fn look_at_changes(st: &Shared, conn: &rusqlite::Connection) -> bool {
    let (changed, opened) = {
        let mut q = st.scans.hold();
        (
            std::mem::take(&mut q.changed),
            std::mem::take(&mut q.opened),
        )
    };
    if changed.is_empty() && opened.is_empty() {
        return false;
    }
    let scopes = scan::resolve(conn, &st.library, &changed).map(|mut scopes| {
        scopes.extend(opened.into_iter().map(scan::Scope::Folder));
        scopes
    });
    scopes.is_ok_and(|s| scan_and_tell(st, conn, &s, scan::Look::Quick, false))
}

/// Scan, log it, and tell the pages. Whether anything was new, gone or
/// moved.
fn scan_and_tell(
    st: &Shared,
    conn: &rusqlite::Connection,
    scopes: &[scan::Scope],
    look: scan::Look,
    shown: bool,
) -> bool {
    // Without its drive every photo would seem to be missing.
    if st.without.is_none() && away::check(st).is_some() {
        return false;
    }
    // The open library's folder is gone, but the one it was in is not: it may
    // be there under another name.
    let mut scopes = scopes.to_vec();
    let whole = matches!(&scopes[..], [scan::Scope::Tree(f)] if *f == st.view);
    if !st.view.is_empty() && !st.opened().is_dir() && st.library.is_dir() {
        let above = st.view.rsplit_once('/').map_or("", |(a, _)| a);
        scopes.push(scan::Scope::Tree(st.view.clone()));
        scopes.push(scan::Scope::Folder(above.to_string()));
    }
    // A panic ends this scan, not the ones queued after it.
    let result = sound::survive("scanning", || {
        scan::scan(
            conn,
            &st.library,
            &scopes,
            look,
            &mut ScanHooks { st, shown },
        )
    });
    match result {
        Some(Ok(mut r)) => {
            // All of the library that is open.
            r.full = whole;
            follow_renamed(st, conn, &r.renamed);
            let news = finished(st, r);
            // Dates and fingerprints, without waiting for a scan this one
            // interrupted.
            start_headers(st.clone());
            news
        }
        Some(Err(e)) => {
            tracing::error!("indexing failed: {e:#}");
            false
        }
        None => false,
    }
}

/// Folders have other names (moves.rs): the index has followed them; now the
/// libraries among them do, and the folders left out.
fn follow_renamed(st: &Shared, conn: &rusqlite::Connection, renamed: &[moves::Renamed]) {
    if renamed.is_empty() {
        return;
    }
    for r in renamed {
        tracing::info!(photos = r.photos, "{} is now {}", r.from, r.to);
    }
    // The open library itself, if it is one of them: its new folder.
    let now = moves::follow(renamed, &st.view).filter(|v| *v != st.view);
    let told = st.config.update(|c| -> Result<(), String> {
        let open = c.library.clone();
        for l in &mut c.libraries {
            if st.data.join(&l.folder) != st.library_data || l.inside.is_empty() {
                continue;
            }
            if let Some(inside) = moves::follow(renamed, &l.inside) {
                let path = st.library.join(&inside);
                if open.as_ref() == Some(&l.path) {
                    c.library = Some(path.clone());
                }
                l.path = path;
                l.inside = inside;
            }
        }
        Ok(())
    });
    if let Err(e) = told {
        tracing::error!("the libraries keep their old names: {e}");
    }
    match crate::settings::excluded(conn) {
        Ok(list) => apply_exclusions(st, &list),
        Err(e) => tracing::error!("cannot read the excluded folders: {e:#}"),
    }
    st.renamed.hold().extend(renamed.iter().cloned());
    // Every path here starts from the old name: start again from the new one.
    // Not from under an export or an import; the next start is soon enough.
    if now.is_some() && !st.pinned && !st.import.busy() && !exporting(st) {
        tracing::info!("starting again in the folder's new name");
        let e = crate::restart::exec_self(st.token.as_deref());
        tracing::error!("could not restart ({e}); the new name opens at the next start");
    }
}

/// Whether photos are being copied to the export folder.
fn exporting(st: &AppState) -> bool {
    st.export
        .hold()
        .as_ref()
        .is_some_and(|j| !j.finished.load(Ordering::Relaxed))
}

/// Run queued scans until none are left.
fn scan_thread(st: Shared) {
    // Should this thread die, the next change starts a new one. (Not
    // reset on the usual way out: by then it is off already, and another
    // thread may have turned it on again.)
    let _running = Finally(|| {
        if std::thread::panicking() {
            *st.scan_now.hold() = None;
            st.scans.hold().running = false;
        }
    });
    // A connection of its own, so the rest of the server never waits on a
    // scan (scan.rs).
    let conn = match db::open(&st.db_file()) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("cannot index: {e:#}");
            st.scans.hold().running = false;
            return;
        }
    };
    let mut news = false;
    loop {
        news |= look_at_changes(&st, &conn);
        let ask = {
            let mut q = st.scans.hold();
            let Some(ask) = q.asked.pop_front() else {
                if !q.changed.is_empty() || !q.opened.is_empty() {
                    continue;
                }
                // While a scan runs, the folder index is rebuilt at most
                // every few seconds, so pages may hold a slightly old tree.
                // One more change now, with the scan over, has them fetch
                // the final one.
                q.running = false;
                if news {
                    st.tree_generation.fetch_add(1, Ordering::SeqCst);
                }
                break;
            };
            st.scan_stop.store(false, Ordering::SeqCst);
            *st.scan_now.hold() = Some(ScanNow {
                ask: ask.clone(),
                started: Instant::now(),
                current: String::new(),
                folders: 0,
                known: 0,
            });
            ask
        };
        // Its end is news to the pages, whatever it found.
        news = true;
        let scopes = [scan::Scope::Tree(ask.folder)];
        scan_and_tell(&st, &conn, &scopes, ask.look, true);
        *st.scan_now.hold() = None;
    }
    if news {
        compare_cards(&st);
    }
    put_marks_back(&st);
}

/// Put back the marks that wait for their photos, if any do (marks.rs): after
/// each scan those that are found by path, and after each header pass those
/// found by fingerprint. Once there is nothing more to wait for, it is over.
fn put_marks_back(st: &AppState) {
    if !marks::waiting(&st.library_data) {
        return;
    }
    // Held throughout: one at a time.
    let mut now = st.restoring.hold();
    let done = (|| -> anyhow::Result<marks::Progress> {
        let scanned = st
            .last_scan
            .hold()
            .as_ref()
            .is_some_and(|(_, r)| !r.stopped);
        let idle = {
            let q = st.scans.hold();
            !q.running && q.asked.is_empty()
        };
        // With a library open that is inside the one they are for, the rest
        // of that one is not looked at.
        let all = view::within(&st.view, &marks::place(&st.library_data)?);
        let read = !crate::headers::pending(&st.db(), &st.view)?;
        marks::put_back(
            &st.db_file(),
            &st.library_data,
            scanned && idle && all && read,
        )
    })();
    match done {
        Ok(p) => {
            if p.missing.is_some() || now.as_ref().is_none_or(|n| n.found != p.found) {
                tracing::info!(found = p.found, of = p.photos, "put marks back");
                st.generation.fetch_add(1, Ordering::SeqCst);
            }
            *now = Some(p);
        }
        Err(e) => tracing::error!("cannot put the marks back: {e:#}"),
    }
}

/// Log a scan and tell the pages about it. Whether it changed anything.
fn finished(st: &AppState, r: scan::Report) -> bool {
    let mut news = Vec::new();
    for (n, what) in [
        (r.added, "new"),
        (r.restored, "back"),
        (r.moved, "moved"),
        (r.newly_missing, "now missing"),
    ] {
        if n > 0 {
            news.push(format!("{n} {what}"));
        }
    }
    let changed = !news.is_empty();
    let news = if changed {
        format!(", {}", news.join(", "))
    } else {
        String::new()
    };
    if r.full {
        tracing::info!(
            look = ?r.look,
            folders = r.folders,
            read = r.read,
            photos = r.photos,
            stopped = r.stopped,
            ms = r.millis,
            "indexed{news}"
        );
    } else if changed {
        tracing::info!(folders = r.folders, ms = r.millis, "indexed again{news}");
    }
    if r.full {
        let first = st.last_scan.hold().replace((Instant::now(), r)).is_none();
        if first {
            st.generation.fetch_add(1, Ordering::SeqCst);
        }
    }
    if changed {
        st.generation.fetch_add(1, Ordering::SeqCst);
    }
    changed
}

/// Compare the cards that are open with the library again, which has
/// changed: what they hold may be in it now, or no longer.
fn compare_cards(st: &AppState) {
    // An import marks its own card, when it is over.
    if st.import.busy() {
        return;
    }
    let open: Vec<_> = {
        let cards = st.import.cards.hold();
        let read = cards.iter().filter(|(_, c)| c.read.load(Ordering::Relaxed));
        read.map(|(id, c)| (id.clone(), c.clone())).collect()
    };
    if open.is_empty() {
        return;
    }
    let library = match photos_by_size(st) {
        Ok(l) => l,
        Err(e) => return tracing::warn!("cannot compare the card: {e:#}"),
    };
    for (id, card) in open {
        let again = Arc::new(card.again(&library));
        // Unless it was taken out, or opened anew, or an import from it
        // began meanwhile.
        if let Some(c) = st.import.cards.hold().get_mut(&id)
            && Arc::ptr_eq(c, &card)
            && !st.import.busy()
        {
            *c = again;
        }
    }
}

/// The folder tree in memory, rebuilt if it may be out of date (folders.rs).
fn folder_index(st: &AppState) -> anyhow::Result<Arc<folders::Index>> {
    let key = (
        st.generation.load(Ordering::SeqCst),
        st.tree_generation.load(Ordering::SeqCst),
    );
    // Held while rebuilding, so a burst of requests rebuilds once.
    let mut cached = st.folder_index.hold();
    if let Some(ix) = cached.as_ref() {
        let scanning = st.scans.hold().running || st.import.busy();
        // One built before the top folder existed is never kept.
        let fresh =
            ix.key == key || (scanning && ix.built.elapsed() < folders::REBUILD_WHILE_SCANNING);
        if fresh && ix.root().is_some() {
            return Ok(ix.clone());
        }
    }
    let ix = Arc::new(folders::Index::build(&st.db_file(), &st.view, key)?);
    *cached = Some(ix.clone());
    Ok(ix)
}

/// Run the header pass on a thread of its own, unless it is already
/// running. A scan starts it; anything the scan found new or changed gets
/// read.
pub fn start_headers(st: Shared) {
    if st.reading_headers.swap(true, Ordering::SeqCst) {
        return;
    }
    let st2 = st.clone();
    let spawned = std::thread::Builder::new()
        .name("photorx-headers".into())
        .spawn(move || {
            let st = st2;
            let _done = Finally(|| st.reading_headers.store(false, Ordering::SeqCst));
            match crate::headers::run(&st) {
                // New capture dates can reorder a folder.
                Ok(n) if n > 0 => {
                    st.generation.fetch_add(1, Ordering::SeqCst);
                }
                Ok(_) => {}
                Err(e) => tracing::error!("header pass failed: {e:#}"),
            }
            put_marks_back(&st);
        });
    if spawned.is_err() {
        st.reading_headers.store(false, Ordering::SeqCst);
    }
}

// ---------------------------------------------------------------------------
// Errors

/// An error response: a status and a short message.
struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let why = logs::Why(self.1.clone());
        let mut res = (self.0, self.1).into_response();
        // For the log (logs::requests).
        res.extensions_mut().insert(why);
        res
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("database: {e}"))
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
    }
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

fn not_found() -> ApiError {
    ApiError(StatusCode::NOT_FOUND, "not found".into())
}

type ApiResult<T> = Result<T, ApiError>;

// ---------------------------------------------------------------------------
// Handlers

#[derive(Serialize)]
struct Status {
    /// The running server's version, for the editor's bottom bar.
    version: &'static str,
    /// The library folder's own name, for the top of the folder tree.
    library: String,
    /// The library is on a read-only mount (SPEC 2.1).
    library_read_only: bool,
    /// The library, or a folder with all below it, is being scanned.
    scanning: bool,
    scan: Option<Scanning>,
    last_scan: Option<LastScan>,
    photos: i64,
    /// The library's folder is not there, or does not answer (away.rs).
    away: Option<AwayView>,
    /// Folders found under another name, until the page says it was read.
    renamed: Vec<moves::Renamed>,
    /// Marks being put back, or how that went, until the page says it was read.
    restoring: Option<marks::Progress>,
    /// See `AppState::generation` and `tree_generation`.
    generation: u64,
    tree_generation: u64,
}

/// The library's drive is not there.
#[derive(Serialize)]
struct AwayView {
    why: away::Why,
    /// The folder to look for, in full, and its name.
    path: String,
    name: String,
    /// The external drive it is on, where its path says so.
    drive: Option<String>,
    /// Given with --root: it cannot be looked for elsewhere here.
    pinned: bool,
}

/// The scan under way.
#[derive(Serialize)]
struct Scanning {
    why: Why,
    look: scan::Look,
    /// The folder scanned; "" for the library.
    folder: String,
    /// Where it is, how many folders it has looked at, and how many the
    /// index has there (0 the first time).
    current: String,
    folders: u64,
    known: u64,
    seconds: u64,
    /// It waits for an import to finish.
    paused: bool,
}

/// The last scan of the whole library.
#[derive(Serialize)]
struct LastScan {
    look: scan::Look,
    folders: u64,
    added: u64,
    stopped: bool,
    /// How long it took, and how long ago it ended.
    seconds: u64,
    ago: u64,
}

async fn status(State(st): State<Shared>) -> ApiResult<Json<Status>> {
    let ix = {
        let st = st.clone();
        tokio::task::spawn_blocking(move || folder_index(&st))
            .await
            .map_err(|e| anyhow::anyhow!(e))??
    };
    let scan = st.scan_now.hold().as_ref().map(|n| Scanning {
        why: n.ask.why,
        look: n.ask.look,
        folder: st.shown(&n.ask.folder).to_string(),
        current: n.current.clone(),
        folders: n.folders,
        known: n.known,
        seconds: n.started.elapsed().as_secs(),
        paused: st.import.busy(),
    });
    Ok(Json(Status {
        version: env!("CARGO_PKG_VERSION"),
        library: st
            .opened()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Library".into()),
        library_read_only: st.library_read_only,
        scanning: scan.is_some(),
        scan,
        last_scan: st.last_scan.hold().as_ref().map(|(ended, r)| LastScan {
            look: r.look,
            folders: r.folders,
            added: r.added,
            stopped: r.stopped,
            seconds: r.millis / 1000,
            ago: ended.elapsed().as_secs(),
        }),
        photos: ix.root().map_or(0, |r| r.total),
        away: away::ask(&st).map(|why| AwayView {
            why,
            path: st.library.to_string_lossy().into_owned(),
            name: folder_name(&st.library),
            drive: drives::name_of(&st.library, st.home.as_deref()),
            pinned: st.pinned,
        }),
        renamed: st
            .renamed
            .hold()
            .iter()
            .filter(|r| view::within(&st.view, &r.to))
            .cloned()
            .collect(),
        // Not waited for: putting them back holds it.
        restoring: st.restoring.try_lock().ok().and_then(|p| p.clone()),
        generation: st.generation.load(Ordering::SeqCst),
        tree_generation: st.tree_generation.load(Ordering::SeqCst),
    }))
}

#[derive(Deserialize, Default)]
struct Rescan {
    #[serde(default)]
    look: scan::Look,
    /// This folder and all below it; the library without.
    #[serde(default)]
    folder: Option<i64>,
    /// Nobody asked: someone came back to the page. Only after a while.
    #[serde(default)]
    back: bool,
}

/// Scan the library, or a folder and all below it.
async fn rescan(State(st): State<Shared>, req: Option<Json<Rescan>>) -> ApiResult<StatusCode> {
    let req = req.map(|Json(r)| r).unwrap_or_default();
    if req.back {
        let last = st.last_scan.hold().as_ref().map(|(ended, _)| *ended);
        // None yet: the one photoRx starts with is still under way.
        if last.is_some_and(|ended| ended.elapsed() >= BACK_AFTER) {
            request_scan(&st, st.view.clone(), scan::Look::Quick, Why::Back);
        }
        return Ok(StatusCode::ACCEPTED);
    }
    let folder = match req.folder {
        Some(id) => folder_path(&st, id)?,
        None => st.view.clone(),
    };
    request_scan(&st, folder, req.look, Why::Asked);
    Ok(StatusCode::ACCEPTED)
}

/// The notice about renamed folders was read.
async fn renamed_read(State(st): State<Shared>) -> ApiResult<StatusCode> {
    st.renamed.hold().clear();
    moves::tell(&st.db(), &[])?;
    Ok(StatusCode::NO_CONTENT)
}

/// The notice about marks put back was read.
async fn restored_read(State(st): State<Shared>) -> ApiResult<StatusCode> {
    let mut now = st.restoring.hold();
    if now.as_ref().is_some_and(|p| p.missing.is_some()) {
        *now = None;
        marks::restored_read(&st.db())?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Stop the scan under way, and those waiting. What it found stays.
async fn stop_scan(State(st): State<Shared>) -> StatusCode {
    let mut q = st.scans.hold();
    q.asked.clear();
    // Set with the queue held: the next scan to start clears it.
    if st.scan_now.hold().is_some() {
        st.scan_stop.store(true, Ordering::SeqCst);
    }
    StatusCode::NO_CONTENT
}

/// A folder was opened: look at its own photos, for any changed in place,
/// which a quick scan does not see.
async fn look_into(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    let path = folder_path(&st, id)?;
    let mut q = st.scans.hold();
    if !q.opened.contains(&path) {
        q.opened.push(path);
    }
    run_scans(&st, q);
    Ok(StatusCode::ACCEPTED)
}

/// The index path of a folder in the library that is open (not the one of
/// loose projects).
fn folder_path(st: &AppState, id: i64) -> ApiResult<String> {
    st.db()
        .query_row(
            "SELECT path FROM folders WHERE id = ?1 AND substr(path, 1, 1) <> '/'",
            [id],
            |r| r.get(0),
        )
        .optional()?
        .filter(|p: &String| view::within(&st.view, p))
        .ok_or_else(not_found)
}

/// A folder and its shown subfolders: one level of the tree.
#[derive(Serialize)]
struct Level {
    folder: Folder,
    children: Vec<Folder>,
}

/// The library's root folder and its subfolders.
async fn root_folder(State(st): State<Shared>) -> ApiResult<Json<Level>> {
    level(st, None).await
}

/// One folder and its subfolders. The tree asks for each as it is opened.
async fn one_folder(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<Level>> {
    level(st, Some(id)).await
}

async fn level(st: Shared, id: Option<i64>) -> ApiResult<Json<Level>> {
    let ix = tokio::task::spawn_blocking(move || folder_index(&st))
        .await
        .map_err(|e| anyhow::anyhow!(e))??;
    let folder = match id {
        None => ix.root(),
        Some(id) => ix.get(id),
    }
    .ok_or_else(not_found)?;
    Ok(Json(Level {
        folder: folder.clone(),
        children: ix.children(folder.id).into_iter().cloned().collect(),
    }))
}

#[derive(Serialize)]
struct Photo {
    id: i64,
    name: String,
    kind: String,
    #[serde(flatten)]
    decision: db::Decision,
    /// For grouping bursts in the grid (D-46): the capture time, and the
    /// camera's frame number in a burst when it gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    taken_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seq: Option<i64>,
    /// When its edit last changed (edit mode, SPEC 15.3), if it has one:
    /// the page adds it to thumbnail URLs, so a new edit is not hidden by
    /// the browser's cached copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    edited: Option<i64>,
    /// The camera and lens, for the Find sheet's lists (0.11.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    camera: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lens: Option<String>,
    /// A dupe (SPEC 3.10): the photo of the same file it is a dupe of.
    #[serde(skip_serializing_if = "Option::is_none")]
    dupe_of: Option<i64>,
}

use crate::settings::Order;

/// `?order=` on both photo lists (the page sends the setting); oldest
/// when absent.
#[derive(Deserialize, Default)]
struct OrderQuery {
    #[serde(default)]
    order: Order,
}

/// The photos in one folder, in the order asked for. All at once (a
/// 10,000-photo folder is about 400 KB of JSON).
async fn folder_photos(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Query(order): Query<OrderQuery>,
) -> ApiResult<Json<Vec<Photo>>> {
    let db = st.db();
    let mut q = db.prepare(&format!(
        "SELECT p.id, p.name, p.kind,
                coalesce(d.flag, 0), coalesce(d.rating, 0), d.color, p.taken_at, p.seq,
                e.updated_at, p.make, p.model, p.lens, p.dupe_of
         FROM photos p
         LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
         LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?2
         WHERE p.folder_id = ?1 AND p.missing_since IS NULL
         ORDER BY {}",
        order.order.sql()
    ))?;
    let rows = q
        .query_map(params![id, db::OWNER], |r| {
            Ok(Photo {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                decision: db::Decision {
                    flag: r.get(3)?,
                    rating: r.get(4)?,
                    color: r.get(5)?,
                },
                taken_at: r.get(6)?,
                seq: r.get(7)?,
                edited: r.get(8)?,
                camera: crate::find::camera_name(
                    r.get::<_, Option<String>>(9)?.as_deref(),
                    r.get::<_, Option<String>>(10)?.as_deref(),
                ),
                lens: r.get(11)?,
                dupe_of: r.get(12)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(rows))
}

/// One photo as the grid lists it, or None if it is not in the index (or
/// missing).
fn photo_by_id(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<Option<Photo>> {
    conn.query_row(
        "SELECT p.id, p.name, p.kind,
                coalesce(d.flag, 0), coalesce(d.rating, 0), d.color, p.taken_at, p.seq,
                e.updated_at, p.make, p.model, p.lens, p.dupe_of
         FROM photos p
         LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
         LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?2
         WHERE p.id = ?1 AND p.missing_since IS NULL",
        params![id, db::OWNER],
        |r| {
            Ok(Photo {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                decision: db::Decision {
                    flag: r.get(3)?,
                    rating: r.get(4)?,
                    color: r.get(5)?,
                },
                taken_at: r.get(6)?,
                seq: r.get(7)?,
                edited: r.get(8)?,
                camera: crate::find::camera_name(
                    r.get::<_, Option<String>>(9)?.as_deref(),
                    r.get::<_, Option<String>>(10)?.as_deref(),
                ),
                lens: r.get(11)?,
                dupe_of: r.get(12)?,
            })
        },
    )
    .optional()
}

/// Photos per line of `photos_below`: the page shows each line as it
/// arrives, so the grid starts filling before the last line is sent.
const BELOW_CHUNK: usize = 2_000;

/// Every photo in a folder and in all the folders below it, by capture date:
/// "All photos below" (D-39); for the root, the whole library.
///
/// Built for 250,000 photos and more. One query, on a read-only connection
/// of its own (so nothing else waits for it), sorted once. The answer is
/// newline-delimited JSON, a chunk of photos per line, each photo a compact
/// array rather than an object (a third of the size):
///
/// ```text
/// {"folders":{"812":"000/0010APPLE"},"cameras":{"1":"FUJIFILM X100V"},"lenses":{},
///  "photos":[[id,name,kind,flag,rating,color,folder,taken_at,seq,edited,camera,lens,dupe_of],...]}
/// ```
///
/// `folders` names each folder the first time one of its photos appears,
/// relative to the folder asked about, so the loupe can say where a photo
/// is from. `cameras` and `lenses` (0.11.0, for the Find sheet) name each
/// the same way, once, a photo giving its number or null.
///
/// Sent gzipped when the browser accepts it (they all do): the list is
/// repetitive text and shrinks several times over, which matters on a
/// phone over WireGuard. The browser unzips as it reads, so the first
/// chunk still shows first.
async fn photos_below(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Query(order): Query<OrderQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let gzip = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("gzip"));
    let body = tokio::task::spawn_blocking(move || -> ApiResult<Vec<u8>> {
        let body = below_lines(&st, id, order.order)?;
        if !gzip {
            return Ok(body);
        }
        use std::io::Write;
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(&body).map_err(|e| anyhow::anyhow!(e))?;
        Ok(z.finish().map_err(|e| anyhow::anyhow!(e))?)
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))??;
    let mut res = ([(header::CONTENT_TYPE, "application/x-ndjson")], body).into_response();
    if gzip {
        res.headers_mut()
            .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    }
    Ok(res)
}

/// The photos of `photos_below`. ?1 is the folder's path ("" for the
/// library), ?2 the owner. The folder's descendants are the paths from
/// "dir/" up to, not including, "dir0" ('0' is the character after '/'):
/// a range the path index answers, where LIKE 'dir/%' would scan every
/// folder and mistake '_' and '%' in names for wildcards. "dir b" and
/// "dir-x" sort before "dir/", "dirb" after "dir0", so neither is taken.
const BELOW_FROM: &str = "SELECT p.id, p.name, p.kind, coalesce(d.flag, 0), coalesce(d.rating, 0),
        d.color, p.folder_id, p.taken_at, p.seq, e.updated_at, p.make, p.model, p.lens, p.dupe_of
 FROM photos p
 JOIN folders f ON f.id = p.folder_id
 LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
 LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?2
 WHERE p.missing_since IS NULL AND f.path <> '/'
   AND (?1 = '' OR f.path = ?1 OR (f.path >= ?1 || '/' AND f.path < ?1 || '0'))
";

/// BELOW_FROM in the order asked for.
fn below_sql(order: Order) -> String {
    format!("{BELOW_FROM} ORDER BY {}", order.sql())
}

/// One photo of `photos_below`: id, name, kind, flag, rating, color,
/// folder, capture time, burst frame number, when its edit changed, its
/// camera's and lens's numbers, and the photo it is a dupe of.
type Row = (
    i64,
    String,
    String,
    i64,
    i64,
    Option<String>,
    i64,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<usize>,
    Option<usize>,
    Option<i64>,
);

/// Names sent once each and then by number (`photos_below`'s cameras and
/// lenses): each new one goes in the next line's map.
#[derive(Default)]
struct Numbered {
    known: std::collections::HashMap<String, usize>,
    new: serde_json::Map<String, serde_json::Value>,
}

impl Numbered {
    fn number(&mut self, name: Option<String>) -> Option<usize> {
        let name = name?;
        if let Some(&n) = self.known.get(&name) {
            return Some(n);
        }
        let n = self.known.len() + 1;
        self.new.insert(n.to_string(), name.clone().into());
        self.known.insert(name, n);
        Some(n)
    }
}

fn below_lines(st: &AppState, id: i64, order: Order) -> ApiResult<Vec<u8>> {
    let ix = folder_index(st)?;
    let base = ix.get(id).ok_or_else(not_found)?.path.clone();
    let conn = Connection::open_with_flags(
        st.db_file(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let mut q = conn.prepare(&below_sql(order))?;
    let mut rows = q.query(params![view::full(&st.view, &base), db::OWNER])?;

    let mut out = Vec::new();
    let mut named = std::collections::HashSet::new();
    let mut folders = serde_json::Map::new();
    let mut photos: Vec<Row> = Vec::with_capacity(BELOW_CHUNK);
    let (mut cameras, mut lenses) = (Numbered::default(), Numbered::default());
    /// Write one line, and start the next chunk.
    fn line(
        out: &mut Vec<u8>,
        folders: &mut serde_json::Map<String, serde_json::Value>,
        cameras: &mut Numbered,
        lenses: &mut Numbered,
        photos: &mut Vec<Row>,
    ) -> ApiResult<()> {
        let json = serde_json::json!({
            "folders": folders,
            "cameras": cameras.new,
            "lenses": lenses.new,
            "photos": photos,
        });
        serde_json::to_writer(&mut *out, &json).map_err(|e| anyhow::anyhow!(e))?;
        out.push(b'\n');
        folders.clear();
        cameras.new.clear();
        lenses.new.clear();
        photos.clear();
        Ok(())
    }
    while let Some(r) = rows.next()? {
        let row: Row = (
            r.get(0)?,
            r.get(1)?,
            r.get(2)?,
            r.get(3)?,
            r.get(4)?,
            r.get(5)?,
            r.get(6)?,
            r.get(7)?,
            r.get(8)?,
            r.get(9)?,
            cameras.number(crate::find::camera_name(
                r.get::<_, Option<String>>(10)?.as_deref(),
                r.get::<_, Option<String>>(11)?.as_deref(),
            )),
            lenses.number(r.get(12)?),
            r.get(13)?,
        );
        if named.insert(row.6) {
            let path = ix.get(row.6).map_or("", |f| f.path.as_str());
            let rel = if base.is_empty() {
                path
            } else {
                path.strip_prefix(base.as_str())
                    .map_or(path, |p| p.trim_start_matches('/'))
            };
            folders.insert(row.6.to_string(), rel.into());
        }
        photos.push(row);
        if photos.len() == BELOW_CHUNK {
            line(
                &mut out,
                &mut folders,
                &mut cameras,
                &mut lenses,
                &mut photos,
            )?;
        }
    }
    if !photos.is_empty() || out.is_empty() {
        line(
            &mut out,
            &mut folders,
            &mut cameras,
            &mut lenses,
            &mut photos,
        )?;
    }
    Ok(out)
}

/// The settings, and what the backups and export cards show.
#[derive(Serialize)]
struct SettingsView {
    settings: crate::settings::Settings,
    library: LibraryView,
    backups: BackupsView,
    export: ExportView,
    /// The Downloads folder, in the desktop app only (D-74).
    downloads: Option<DownloadsView>,
    /// Desktop app only: the folders beyond home other devices may browse
    /// (D-76).
    #[serde(skip_serializing_if = "Option::is_none")]
    browse: Option<BrowseView>,
    /// Desktop app only: how other devices reach this server (D-83).
    #[serde(skip_serializing_if = "Option::is_none")]
    serving: Option<ServingView>,
}

#[derive(Serialize)]
struct ServingView {
    /// Listening on the network (Open to other devices).
    open: bool,
    port: u16,
    /// This computer's addresses other devices can use (LAN, VPN), IPv4,
    /// in a steady order; empty while not open.
    addresses: Vec<String>,
    /// The token, for the window to show and copy (it is the window's own
    /// person asking).
    token: Option<String>,
}

/// Interfaces other devices cannot reach this computer through: the
/// bridges containers and virtual machines make for themselves.
const INNER_INTERFACES: &[&str] = &[
    "docker", "br-", "veth", "virbr", "lxcbr", "lxdbr", "podman", "cni",
];

/// This computer's IPv4 addresses another device might use: no loopback,
/// no link-local, no container bridges; the one on `first` (the default
/// route's interface, usually the LAN) before the rest (VPNs).
fn reachable_addresses(first: &str) -> Vec<String> {
    let mut ips: Vec<(bool, std::net::Ipv4Addr)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !INNER_INTERFACES.iter().any(|p| i.name.starts_with(p)))
        .filter_map(|i| match i.ip() {
            std::net::IpAddr::V4(v4) if !v4.is_loopback() && !v4.is_link_local() => {
                Some((i.name != first, v4))
            }
            _ => None,
        })
        .collect();
    ips.sort();
    ips.dedup();
    ips.into_iter().map(|(_, ip)| ip.to_string()).collect()
}

/// The interface of the default route (`/proc/net/route`'s line whose
/// destination is 0), or "" if there is none.
fn default_route_interface() -> String {
    std::fs::read_to_string("/proc/net/route")
        .ok()
        .and_then(|t| {
            t.lines()
                .skip(1)
                .map(|l| l.split_whitespace().collect::<Vec<_>>())
                .find(|f| f.get(1) == Some(&"00000000"))
                .and_then(|f| f.first().map(|n| n.to_string()))
        })
        .unwrap_or_default()
}

/// How other devices reach this server, for the desktop app's Settings.
fn serving_view(st: &AppState) -> ServingView {
    let addresses = if st.open {
        reachable_addresses(&default_route_interface())
    } else {
        Vec::new()
    };
    ServingView {
        open: st.open,
        port: st.port,
        addresses,
        token: st.token.clone(),
    }
}

#[derive(Serialize)]
struct DownloadsView {
    /// The folder in effect, as a full path.
    dir: String,
    /// It is the system's Downloads folder.
    default: bool,
    /// Relative to home, where the folder browser starts.
    rel: Option<String>,
}

/// The library card (D-41).
#[derive(Serialize)]
struct LibraryView {
    /// `open`; `none`: photoRx has no library yet; `gone`: the chosen one's
    /// folder (`path`) is not there.
    state: &'static str,
    /// The library in use, as a full path.
    path: String,
    name: String,
    /// Given with --root: Settings cannot switch it.
    pinned: bool,
    /// The same folder relative to home, where the folder browser starts.
    rel: Option<String>,
    /// The other libraries photoRx knows: to switch back to in one tap, or
    /// to delete (D-42).
    others: Vec<OtherLibrary>,
    /// Those taken off the list whose marks are still kept.
    removed: Vec<OtherLibrary>,
}

#[derive(Serialize)]
struct OtherLibrary {
    path: String,
    name: String,
    /// Its folder is gone (or unreachable).
    missing: bool,
    /// So is the folder its index starts from: it can be looked for
    /// elsewhere (`/api/library/moved`).
    lost: bool,
    /// The library whose marks it shares, being inside it.
    inside: Option<String>,
    /// Those that share its marks and are on the list: it cannot be forgotten.
    used_by: Vec<String>,
}

fn folder_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

#[derive(Serialize)]
struct ExportView {
    /// The export folder in effect, as a full path.
    dir: String,
    /// It is the default, `<data>/exports`.
    default: bool,
    /// The same folder as the folder browser writes it, where it starts
    /// (None when it lies outside every place it may open).
    rel: Option<String>,
    /// Whether there is anywhere to browse at all.
    can_browse: bool,
}

#[derive(Serialize)]
struct BrowseView {
    folders: Vec<String>,
    /// The drives connected to the computer are offered too.
    drives: bool,
}

#[derive(Serialize)]
struct BackupsView {
    /// The folder's full path, shown so the user can include it in their
    /// own backups (SPEC D-24).
    dir: String,
    keep: usize,
    /// Newest first.
    files: Vec<crate::backup::BackupFile>,
}

fn settings_view(st: &AppState, settings: crate::settings::Settings, window: bool) -> SettingsView {
    let dir = crate::backup::dir(&st.library_data);
    let opened = st.opened();
    let cfg = st.config.get();
    let there = reach::folders(
        cfg.libraries.iter().flat_map(|l| [l.path.clone(), l.top()]),
        reach::BRIEF,
    );
    let other = |l: &crate::config::Library| OtherLibrary {
        path: l.path.to_string_lossy().into_owned(),
        name: folder_name(&l.path),
        missing: !there.contains(&l.path),
        lost: !there.contains(&l.top()),
        inside: (!l.inside.is_empty()).then(|| folder_name(&l.top())),
        used_by: cfg
            .sharing(&l.folder, &l.path)
            .filter(|_| l.inside.is_empty())
            .map(|l| folder_name(&l.path))
            .collect(),
    };
    let (state, at) = match &st.without {
        None => ("open", opened.clone()),
        Some(Without { gone: None }) => ("none", PathBuf::new()),
        Some(Without { gone: Some(g) }) => ("gone", g.clone()),
    };
    let places = places(st);
    let library = LibraryView {
        state,
        path: at.to_string_lossy().into_owned(),
        name: folder_name(&at),
        pinned: st.pinned,
        rel: places.wire(&at),
        others: cfg
            .listed()
            .filter(|l| l.path != opened)
            .map(other)
            .collect(),
        removed: cfg
            .libraries
            .iter()
            .filter(|l| l.removed)
            .map(other)
            .collect(),
    };
    let out = export_dir(st, &settings);
    let wire = |dir: &std::path::Path| places.wire(&reach::folder(dir, reach::BRIEF)?);
    let export = ExportView {
        dir: out.to_string_lossy().into_owned(),
        default: settings.export_dir.is_none(),
        rel: wire(&out),
        can_browse: places.any(),
    };
    let downloads = window.then(|| {
        let dir = downloads_dir(st, &settings);
        DownloadsView {
            default: settings.downloads_dir.is_none(),
            rel: wire(&dir),
            dir: dir.to_string_lossy().into_owned(),
        }
    });
    // The desktop app shows the list (and only its own window may change
    // it); elsewhere it stays the server's business.
    let browse = window.then(|| BrowseView {
        folders: places
            .extra
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        drives: !cfg.hide_drives,
    });
    let serving = window.then(|| serving_view(st));
    SettingsView {
        export,
        downloads,
        browse,
        serving,
        library,
        settings,
        backups: BackupsView {
            dir: dir.to_string_lossy().into_owned(),
            keep: crate::backup::KEEP,
            files: crate::backup::list(&dir),
        },
    }
}

async fn get_settings(
    State(st): State<Shared>,
    headers: HeaderMap,
) -> ApiResult<Json<SettingsView>> {
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(settings_view(&st, settings, from_app(&st, &headers))))
}

/// The export folder, without links, if it is there.
fn export_folder_there(dir: &std::path::Path) -> Result<PathBuf, ApiError> {
    reach::folder(dir, reach::PATIENT).ok_or_else(|| {
        bad(format!(
            "the export folder {} is not there. Check that its drive is connected, \
             or choose another in Settings.",
            dir.display()
        ))
    })
}

/// The export folder in effect: the setting, or `<data>/exports`.
fn export_dir(st: &AppState, settings: &crate::settings::Settings) -> PathBuf {
    settings
        .export_dir
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| st.data.join("exports"))
}

/// Where the desktop app saves downloads: the setting, or the system's
/// Downloads folder (`XDG_DOWNLOAD_DIR` in `user-dirs.dirs`, else
/// `~/Downloads`).
fn downloads_dir(st: &AppState, settings: &crate::settings::Settings) -> PathBuf {
    if let Some(d) = &settings.downloads_dir {
        return PathBuf::from(d);
    }
    let home = st.home.clone().unwrap_or_else(|| st.data.clone());
    xdg_download_dir(&home).unwrap_or_else(|| home.join("Downloads"))
}

/// The desktop's Downloads folder, from `~/.config/user-dirs.dirs`
/// (`XDG_DOWNLOAD_DIR="$HOME/Downloads"`), as `xdg-user-dir` reads it.
fn xdg_download_dir(home: &std::path::Path) -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    let text = std::fs::read_to_string(config.join("user-dirs.dirs")).ok()?;
    parse_download_dir(&text, home)
}

/// `XDG_DOWNLOAD_DIR` from a `user-dirs.dirs` file's text.
fn parse_download_dir(text: &str, home: &std::path::Path) -> Option<PathBuf> {
    let line = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let value = line.trim().trim_matches('"');
    let path = match value.strip_prefix("$HOME") {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(value),
    };
    // `$HOME/` alone means "no Downloads folder": use the fallback.
    (path.is_absolute() && path != home).then_some(path)
}

/// May photoRx export here? Anywhere but its own data folder's top level
/// (SPEC 2.1, D-36). A folder inside the library is fine: exports only ever
/// add new files, never overwriting, and show up as photos of their own,
/// with decisions of their own. `path` must be canonical.
fn writable_target(st: &AppState, path: &std::path::Path) -> Result<(), ApiError> {
    if path == st.data {
        return Err(bad(
            "choose a folder other than photoRx's data folder itself",
        ));
    }
    Ok(())
}

/// The desktop app's own switches (D-83) may be changed from its window
/// alone: a page with only the token may not open the server to the
/// network, or take the token from the people using it.
fn window_only(st: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    if from_app(st, headers) {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::FORBIDDEN,
            "only the photoRx app's own window can change this".into(),
        ))
    }
}

/// Answer, then start again in place (the library switch's way): the
/// server comes back on the same port with what changed.
fn restart_soon(st: &AppState, why: &str) {
    tracing::info!("{why}; starting again");
    let token = st.token.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let e = crate::restart::exec_self(token.as_deref());
        tracing::error!("could not restart ({e}); the change applies at the next start");
    });
}

#[derive(Deserialize)]
struct SetOpen {
    open: bool,
}

/// Settings' Open to other devices (D-83): listen on the network, or on
/// this computer only. Saved, then the server starts again on the same
/// port; the window reloads.
async fn set_open(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<SetOpen>,
) -> ApiResult<Json<serde_json::Value>> {
    window_only(&st, &headers)?;
    st.config
        .update(|c| -> Result<(), String> {
            c.open_to_other_devices = req.open;
            Ok(())
        })
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let restarting = req.open != st.open;
    if restarting {
        restart_soon(
            &st,
            if req.open {
                "open to other devices"
            } else {
                "this computer only"
            },
        );
    }
    Ok(Json(serde_json::json!({ "restarting": restarting })))
}

/// A new token (D-83): every other device must sign in again. The window
/// gets it in the answer, to sign itself back in after the restart.
async fn new_token(
    State(st): State<Shared>,
    headers: HeaderMap,
) -> ApiResult<Json<serde_json::Value>> {
    window_only(&st, &headers)?;
    let token = crate::write_secret(&st.data.join(crate::TOKEN_FILE))
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?;
    restart_soon(&st, "a new token");
    Ok(Json(serde_json::json!({ "token": token })))
}

#[derive(Deserialize)]
struct QrQuery {
    address: String,
}

/// A QR code of the address that signs a phone in (`?token=`), as SVG,
/// for one of this computer's addresses (D-83).
async fn address_qr(
    State(st): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<QrQuery>,
) -> ApiResult<Response> {
    window_only(&st, &headers)?;
    if !serving_view(&st).addresses.contains(&q.address) {
        return Err(bad("not one of this computer's addresses"));
    }
    let mut url = format!("http://{}:{}/", q.address, st.port);
    if let Some(t) = &st.token {
        url.push_str(&format!("?token={t}"));
    }
    let code = qrcode::QrCode::new(url.as_bytes()).map_err(|e| bad(e.to_string()))?;
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(160, 160)
        .quiet_zone(true)
        .dark_color(qrcode::render::svg::Color("#1d2021"))
        .light_color(qrcode::render::svg::Color("#ebdbb2"))
        .build();
    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}

#[derive(Deserialize)]
struct OpenProject {
    /// The file, in full, as the system handed it to the desktop app.
    path: String,
}

/// A `.phrx` opened from the system (D-86): double-clicked in Finder or a
/// Linux file manager, or named on the desktop app's command line. The app
/// hands the path to its window, which asks here, and gets the photo to
/// open in Edit. Inside the library, that is the library's own photo; any
/// other folder, a row of its own that only this opens (db::open_loose).
/// Only from the desktop app's own window: a browser names no files on
/// the server's disk. Opening only reads the file.
async fn open_project(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<OpenProject>,
) -> ApiResult<Json<Photo>> {
    window_only(&st, &headers)?;
    let st2 = st.clone();
    let opened = tokio::task::spawn_blocking(move || -> ApiResult<Json<Photo>> {
        let st = st2;
        let not_found = |what: String| ApiError(StatusCode::NOT_FOUND, what);
        let path = std::path::Path::new(&req.path)
            .canonicalize()
            .map_err(|e| not_found(format!("{}: {e}", req.path)))?;
        if !path.is_file() {
            return Err(not_found(format!("{} is not a file", path.display())));
        }
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(crate::edit::phrx::EXTENSION))
        {
            return Err(bad("photoRx opens its own projects (.phrx) this way"));
        }
        // A project photoRx cannot read says so now, not in the editor.
        crate::glrx::setlist(&path)
            .map_err(|e| bad(format!("{} does not open: {e:#}", path.display())))?;

        // In the library: its own photo, as the grid has it.
        let library = st
            .library
            .canonicalize()
            .unwrap_or_else(|_| st.library.clone());
        if let Ok(rel) = path.strip_prefix(&library) {
            let rel = rel.to_string_lossy();
            let conn = st.db();
            let id: Option<i64> = conn
                .query_row(
                    "SELECT id FROM photos WHERE path = ?1 AND missing_since IS NULL
                       AND dupe_of IS NULL",
                    [rel.as_ref()],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(photo) = id.map(|id| photo_by_id(&conn, id)).transpose()?.flatten() {
                return Ok(Json(photo));
            }
            // Not indexed (a folder left out, or not scanned yet): opened
            // as a loose project below.
        }

        let (size, mtime_ns) = crate::edit::save::stamp(&path)
            .map_err(|e| not_found(format!("{}: {e}", path.display())))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let conn = st.db();
        let id = db::open_loose(&conn, &path.to_string_lossy(), &name, size, mtime_ns)?;
        let photo = photo_by_id(&conn, id)?.ok_or_else(|| {
            ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the project went missing".into(),
            )
        })?;
        Ok(Json(photo))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    // A loose project's camera, date and size, read as a scan's photos are
    // (no scan ever reaches it); a no-op when nothing waits.
    start_headers(st);
    opened
}

/// Does this request come from the desktop app's own window (D-76)? It
/// carries the app's secret in `X-PhotoRx-Desktop`.
fn from_app(st: &AppState, headers: &HeaderMap) -> bool {
    match (&st.desktop_key, headers.get(DESKTOP_HEADER)) {
        (Some(key), Some(v)) => v.to_str().is_ok_and(|v| same_secret(v, key)),
        _ => false,
    }
}

const DESKTOP_HEADER: &str = "x-photorx-desktop";

/// Where the folder browser may go: home, config's `browse`, the open
/// library, and the drives connected now, unless config hides them.
fn places(st: &AppState) -> browse::Places {
    let cfg = st.config.get();
    let drives = if cfg.hide_drives {
        Vec::new()
    } else {
        let found = drives::connected(st.home.as_deref(), &st.data);
        let cards = if found.is_empty() {
            None
        } else {
            reach::ask(std::path::Path::new("camera cards"), reach::BRIEF, |_| {
                crate::import::drives()
            })
        };
        let cards: Vec<PathBuf> = cards
            .into_iter()
            .flatten()
            .filter_map(|c| c.mount)
            .collect();
        drives::less_cards(found, &cards)
    };
    let library = st.without.is_none().then(|| st.opened());
    browse::Places::new(st.home.clone(), &cfg.browse).with_drives(library, drives)
}

/// The answer when a drive gives none.
fn silent(path: &str) -> ApiError {
    ApiError(
        StatusCode::GATEWAY_TIMEOUT,
        format!("{path} is not answering. Check that its drive is connected."),
    )
}

/// A folder chosen for a setting, the library or a save: from the folder
/// browser, inside a place it may open; or, from the desktop app's own
/// window, any folder in full (its system folder dialog goes anywhere the
/// person at the computer can). Canonical, and a folder.
fn chosen_folder(st: &AppState, headers: &HeaderMap, path: &str) -> Result<PathBuf, ApiError> {
    let anywhere = path.starts_with('/') && from_app(st, headers);
    let places = places(st);
    let asked = path.to_owned();
    reach::ask(std::path::Path::new(path), reach::PATIENT, move |p| {
        let found = if anywhere {
            p.canonicalize().ok()
        } else {
            places.resolve(&asked)
        };
        found.filter(|p| p.is_dir())
    })
    .ok_or_else(|| silent(path))?
    .ok_or_else(|| bad(format!("{path}: not a folder photoRx may open")))
}

/// Change some settings: `{"auto_advance": true}`. `export_dir` and
/// `downloads_dir` arrive as a folder from the browser (or, from the
/// desktop app, in full), or null for the default, and are stored in full.
async fn patch_settings(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(mut patch): Json<serde_json::Map<String, serde_json::Value>>,
) -> ApiResult<Json<SettingsView>> {
    if let Some(serde_json::Value::String(rel)) = patch.get("export_dir") {
        let dir = chosen_folder(&st, &headers, rel)?;
        writable_target(&st, &dir)?;
        patch.insert(
            "export_dir".into(),
            serde_json::Value::String(dir.to_string_lossy().into_owned()),
        );
    }
    if let Some(serde_json::Value::String(rel)) = patch.get("downloads_dir") {
        let dir = chosen_folder(&st, &headers, rel)?;
        writable_target(&st, &dir)?;
        patch.insert(
            "downloads_dir".into(),
            serde_json::Value::String(dir.to_string_lossy().into_owned()),
        );
    }
    if let Some(list) = patch.get("excluded") {
        let list: Vec<String> =
            serde_json::from_value(list.clone()).map_err(|_| bad("excluded: a list of folders"))?;
        let clean = crate::settings::clean_excluded(&list).map_err(bad)?;
        patch.insert("excluded".into(), serde_json::json!(clean));
    }
    let (settings, excluded) = {
        let mut db = st.db();
        if let Some(list) = patch.get("excluded") {
            keep_libraries(&st, &crate::settings::excluded(&db)?, list)?;
        }
        let settings = st
            .config
            .update(|cfg| crate::settings::update(&mut db, cfg, &st.view, &patch))
            .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
        (settings, crate::settings::excluded(&db)?)
    };
    if patch.contains_key("excluded") {
        apply_exclusions(&st, &excluded);
    }
    Ok(Json(settings_view(&st, settings, from_app(&st, &headers))))
}

/// Refuse to exclude a folder that is a library, or has one in it: the two
/// share the index, so its photos would go missing in both.
fn keep_libraries(
    st: &AppState,
    before: &[String],
    list: &serde_json::Value,
) -> Result<(), ApiError> {
    let list: Vec<String> = serde_json::from_value(list.clone()).unwrap_or_default();
    let cfg = st.config.get();
    for folder in list.iter().map(|f| view::full(&st.view, f)) {
        if before.contains(&folder) {
            continue;
        }
        let shared = |l: &&crate::config::Library| st.data.join(&l.folder) == st.library_data;
        if let Some(l) = cfg
            .listed()
            .filter(shared)
            .find(|l| !l.inside.is_empty() && view::within(&folder, &l.inside))
        {
            return Err(ApiError(
                StatusCode::CONFLICT,
                format!(
                    "{} is a library too; remove it from the libraries first",
                    folder_name(&l.path)
                ),
            ));
        }
    }
    Ok(())
}

/// Put a new exclusion list into effect, the index's whole one (D-38): rescan every folder that
/// joined or left it. A newly excluded folder is then not looked at, so its
/// photos go missing (decisions kept); one included again is read again,
/// and its photos come back as they were.
fn apply_exclusions(st: &Shared, list: &[String]) {
    let new: std::collections::HashSet<String> = list.iter().cloned().collect();
    let changed: Vec<String> = {
        let mut excluded = st.excluded.hold_write();
        let changed = excluded.symmetric_difference(&new).cloned().collect();
        *excluded = new;
        changed
    };
    if !changed.is_empty() {
        request_changes(st, changed);
    }
}

#[derive(Deserialize)]
struct SwitchLibrary {
    /// A folder from the folder browser (or the desktop app's dialog).
    #[serde(default)]
    path: Option<String>,
    /// Or one of the libraries photoRx knows, as its full path.
    #[serde(default)]
    known: Option<String>,
    /// With `path`: the folders in it to leave out, and those to be
    /// libraries too, from its top.
    #[serde(default)]
    excluded: Vec<String>,
    #[serde(default)]
    inside: Vec<String>,
    /// With `path`: a marks file to put back.
    #[serde(default)]
    restore: Option<String>,
}

/// Switch to another library (D-41): remember it in `config.toml`, answer,
/// then start again in place with it (restart.rs). Each library keeps its
/// own database, so nothing is lost either way.
async fn switch_library(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<SwitchLibrary>,
) -> ApiResult<(StatusCode, Json<serde_json::Value>)> {
    if st.pinned {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "this run's library was given with --root; start photoRx without it to switch here"
                .into(),
        ));
    }
    if exporting(&st) {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "an export is running; switch when it is done".into(),
        ));
    }
    let adding = req.path.is_some();
    let target = match (req.path, req.known) {
        (Some(rel), None) => chosen_folder(&st, &headers, &rel)?,
        (None, Some(full)) => {
            let p = PathBuf::from(full);
            if st.config.get().find(&p).is_none() {
                return Err(bad("not a library photoRx knows"));
            }
            if reach::folder(&p, reach::PATIENT).is_none() {
                let name = folder_name(&p);
                return Err(bad(format!(
                    "{name} is not there. Check that its drive is connected."
                )));
            }
            p
        }
        _ => return Err(bad("give either path or known")),
    };
    if target == st.data || target.starts_with(&st.data) {
        return Err(bad(
            "the library must not be photoRx's data folder, or inside it",
        ));
    }
    let name = folder_name(&target);
    if target == st.opened() {
        return Ok((
            StatusCode::OK,
            Json(serde_json::json!({ "restarting": false, "name": name, "path": target })),
        ));
    }
    if adding && st.config.get().listed().all(|l| l.path != target) {
        let choices = adding::Choices {
            excluded: req.excluded,
            inside: req.inside,
            restore: req.restore,
        };
        let (st2, top) = (st.clone(), target.clone());
        tokio::task::spawn_blocking(move || adding::add(&st2.config, &st2.data, &top, &choices))
            .await
            .map_err(|e| anyhow::anyhow!(e))?
            .map_err(|e| bad(format!("{e:#}")))?;
    } else {
        st.config
            .update(|c| -> Result<(), String> {
                c.library = Some(target.clone());
                Ok(())
            })
            .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    }
    tracing::info!("switching to the library {}", target.display());
    start_again(&st);
    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({ "restarting": true, "name": name, "path": target })),
    ))
}

/// Answer first, then start again: the page waits for the new library.
fn start_again(st: &AppState) {
    let token = st.token.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let e = crate::restart::exec_self(token.as_deref());
        // Only reached if exec failed: carry on with the old library; the
        // new one is chosen and opens at the next start.
        tracing::error!("could not restart ({e}); the new library opens at the next start");
    });
}

/// How many photos have stars, texts or edits, once the index they are in
/// was read back and tested (away.rs); null if it was not, or not in time.
async fn kept_marks(State(st): State<Shared>) -> ApiResult<Json<Option<i64>>> {
    let kept = tokio::task::spawn_blocking(move || {
        let file = st.library_data.join(crate::db::DB_FILE);
        reach::ask(&file, reach::PATIENT, away::kept)
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))?;
    if let Some(Err(e)) = &kept {
        tracing::error!("the library's index did not pass its test: {e:#}");
    }
    Ok(Json(kept.and_then(Result::ok)))
}

#[derive(Deserialize)]
struct LookQuery {
    /// The folder to add, as the folder browser (or the desktop app's
    /// dialog) gave it.
    path: String,
    /// The folder in it to list, from its top.
    #[serde(default)]
    at: String,
}

/// A folder that may become a library: the folders in it, and what photoRx
/// knows of it from before.
async fn look_at_folder(
    State(st): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<LookQuery>,
) -> ApiResult<Json<adding::Look>> {
    tokio::task::spawn_blocking(move || {
        let top = chosen_folder(&st, &headers, &q.path)?;
        if top.starts_with(&st.data) {
            return Err(bad("that is photoRx's own data folder"));
        }
        adding::look(&st.config.get(), &st.data, &top, &q.at)
            .map(Json)
            .map_err(|e| bad(format!("{e:#}")))
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))?
}

#[derive(Deserialize)]
struct MovedLibrary {
    /// A known library whose folder is not there.
    known: String,
    /// Where it is now (for one inside another, where that one is).
    path: String,
}

/// A library's folder was moved: look for it there from now on.
async fn moved_library(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<MovedLibrary>,
) -> ApiResult<Json<SettingsView>> {
    let window = from_app(&st, &headers);
    let known = req.known.clone();
    let st2 = st.clone();
    tokio::task::spawn_blocking(move || -> ApiResult<()> {
        let to = chosen_folder(&st2, &headers, &req.path)?;
        if to.starts_with(&st2.data) {
            return Err(bad("that is photoRx's own data folder"));
        }
        adding::moved(
            &st2.config,
            &st2.data,
            std::path::Path::new(&req.known),
            &to,
        )
        .map_err(|e| bad(format!("{e:#}")))
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))??;
    // The one that is open, or should be: open it.
    if st.without.is_some() || st.library == std::path::Path::new(&known) {
        start_again(&st);
    }
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(settings_view(&st, settings, window)))
}

#[derive(Deserialize)]
struct DeleteLibrary {
    /// One of the libraries photoRx knows, as its full path.
    known: String,
}

/// Take a library off the list. Nothing of it goes: its index stays, for the
/// libraries inside it and for when it is added again. Taking off the one in
/// use starts photoRx again, with the first other that is there, or none.
async fn delete_library(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<DeleteLibrary>,
) -> ApiResult<Json<SettingsView>> {
    let target = PathBuf::from(&req.known);
    let in_use = target == st.opened()
        || st.without.is_some() && st.config.get().library.as_ref() == Some(&target);
    if in_use && (st.pinned || exporting(&st) || st.import.busy()) {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "this library is in use".into(),
        ));
    }
    if st.config.get().find(&target).is_none() {
        return Err(bad("not a library photoRx knows"));
    }
    st.config
        .update(|c| -> Result<(), String> {
            c.remove(&target);
            // The choice for the next start (when this run is pinned to
            // another) falls back to the library in use.
            if c.library.as_deref() == Some(target.as_path()) {
                let open = (!in_use).then(|| st.opened());
                let next = c
                    .listed()
                    .find(|l| reach::folder(&l.path, reach::BRIEF).is_some());
                c.library = open.or(next.map(|l| l.path.clone()));
            }
            Ok(())
        })
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    tracing::info!("removed the library {} from the list", target.display());
    if in_use {
        start_again(&st);
    }
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(settings_view(&st, settings, from_app(&st, &headers))))
}

/// What forgetting left: the marks file, if there was anything to put in it.
#[derive(Serialize)]
struct Forgotten {
    marks: Option<marks::Listed>,
    settings: SettingsView,
}

/// Delete the index and backups of a library that was taken off the list,
/// never its photos. Its marks go into a file first ([`marks::write`]); no
/// file, no forgetting. Refused while a library inside it uses them.
async fn forget_library(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<DeleteLibrary>,
) -> ApiResult<Json<Forgotten>> {
    let target = PathBuf::from(&req.known);
    let cfg = st.config.get();
    let entry = cfg
        .find(&target)
        .filter(|l| l.removed)
        .cloned()
        .ok_or_else(|| bad("remove the library first"))?;
    let used: Vec<String> = cfg
        .sharing(&entry.folder, &target)
        .map(|l| folder_name(&l.path))
        .collect();
    let home = st.data.join(&entry.folder);
    if !used.is_empty() || home == st.library_data {
        return Err(ApiError(
            StatusCode::CONFLICT,
            format!("{} still uses its stars and edits", used.join(", ")),
        ));
    }
    let st2 = st.clone();
    let file = tokio::task::spawn_blocking(move || -> anyhow::Result<Option<PathBuf>> {
        let index = home.join(DB_FILE);
        let mut file = None;
        if index.is_file() {
            if marks::waiting(&home) {
                anyhow::bail!("marks are still being put back into it; open it first");
            }
            let conn = db::open(&index)?;
            let m = marks::gather(&conn, &cfg, &entry)?;
            if !marks::complete(&conn, &m)? {
                anyhow::bail!("not every mark could be read; nothing was deleted");
            }
            drop(conn);
            file = Some(marks::write(&st2.data, &m)?);
        }
        crate::config::delete_library_files(&home)?;
        st2.config
            .update(|c| -> Result<(), String> {
                c.libraries.retain(|l| l.folder != entry.folder);
                Ok(())
            })
            .map_err(|e| anyhow::anyhow!(e))?;
        Ok(file)
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))??;
    tracing::info!(
        "forgot the library {} (its photos untouched); its marks are in {}",
        target.display(),
        file.as_deref()
            .unwrap_or(std::path::Path::new("no file"))
            .display()
    );
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(Forgotten {
        marks: file.and_then(|f| {
            let name = f.file_name()?.to_str()?.to_string();
            Some(marks::listed(name, &marks::read(&f).ok()?))
        }),
        settings: settings_view(&st, settings, from_app(&st, &headers)),
    }))
}

/// The most a marks file sent from a browser may hold: a million photos'
/// stars, or tens of thousands of edits.
const MARKS_LIMIT: usize = 256 << 20;

/// The marks files there are.
async fn list_marks(State(st): State<Shared>) -> ApiResult<Json<Vec<marks::Listed>>> {
    let list = tokio::task::spawn_blocking(move || marks::list(&st.data)).await;
    Ok(Json(list.map_err(|e| anyhow::anyhow!(e))?))
}

async fn download_marks(State(st): State<Shared>, Path(name): Path<String>) -> ApiResult<Response> {
    let file = marks::file(&st.data, &name).ok_or_else(not_found)?;
    let text = std::fs::read(file).map_err(|e| anyhow::anyhow!(e))?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/json".to_string()),
            (header::CONTENT_DISPOSITION, attachment(&name)),
        ],
        text,
    )
        .into_response())
}

/// A marks file from the browser joins the others.
async fn upload_marks(
    State(st): State<Shared>,
    body: axum::body::Bytes,
) -> ApiResult<Json<marks::Listed>> {
    let listed = tokio::task::spawn_blocking(move || -> ApiResult<marks::Listed> {
        let mut m = marks::parse(&body).map_err(|e| bad(format!("{e:#}")))?;
        // Which files photoRx wrote is what lets it write over them (D-54):
        // it takes nobody's word for that.
        for p in &mut m.photos {
            p.saved.clear();
        }
        for l in &mut m.layouts {
            l.saved.clear();
        }
        let file = marks::write(&st.data, &m)?;
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        Ok(marks::listed(name.into_owned(), &m))
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))??;
    Ok(Json(listed))
}

#[derive(Deserialize)]
struct RestoreMarks {
    name: String,
}

/// Put a marks file's marks back into the library that is open. How it goes
/// is in `/api/status`.
async fn restore_marks(
    State(st): State<Shared>,
    Json(req): Json<RestoreMarks>,
) -> ApiResult<StatusCode> {
    let file = marks::file(&st.data, &req.name).ok_or_else(not_found)?;
    tokio::task::spawn_blocking(move || -> ApiResult<()> {
        let m = marks::read(&file).map_err(|e| bad(format!("{e:#}")))?;
        // At its own place in the index, if it is of a folder in the open
        // library; else (it was moved, or comes from elsewhere) the open one.
        let top = crate::config::Library {
            path: st.library.clone(),
            folder: String::new(),
            inside: String::new(),
            removed: false,
        };
        let at = top
            .holds(&m.library)
            .filter(|at| view::within(&st.view, at))
            .unwrap_or_else(|| st.view.clone());
        marks::begin(&st.library_data, &req.name, &m, &at)
            .map_err(|e| ApiError(StatusCode::CONFLICT, format!("{e:#}")))?;
        *st.restoring.hold() = None;
        put_marks_back(&st);
        Ok(())
    })
    .await
    .map_err(|e| anyhow::anyhow!(e))??;
    Ok(StatusCode::ACCEPTED)
}

/// Back up now (replacing today's backup), whatever the setting.
async fn backup_now(State(st): State<Shared>, headers: HeaderMap) -> ApiResult<Json<SettingsView>> {
    let data = st.library_data.clone();
    tokio::task::spawn_blocking(move || crate::backup::run(&data))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?;
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(settings_view(&st, settings, from_app(&st, &headers))))
}

#[derive(Deserialize)]
struct BrowseList {
    /// Folders in full, beyond home.
    folders: Vec<String>,
    /// Offer the connected drives too; as it was, if not said.
    #[serde(default)]
    drives: Option<bool>,
}

/// Change the folders beyond home that the folder browser may open
/// (config's `browse`, D-76). Only from the desktop app's own window: a page
/// with only the token cannot widen what the token reaches.
async fn set_browse(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<BrowseList>,
) -> ApiResult<Json<SettingsView>> {
    if !from_app(&st, &headers) {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "only the desktop app, or config.toml on the server, can change this".into(),
        ));
    }
    let mut list: Vec<PathBuf> = Vec::new();
    for f in &req.folders {
        let p = std::path::Path::new(f);
        let real = p
            .canonicalize()
            .ok()
            .filter(|r| p.is_absolute() && r.is_dir())
            .ok_or_else(|| bad(format!("{f}: not a folder")))?;
        // The whole disk is not a place; neither is photoRx's data folder.
        if real.parent().is_none() || real.starts_with(&st.data) {
            return Err(bad(format!(
                "{f}: choose a folder, not the whole disk or photoRx's data"
            )));
        }
        if !list.contains(&real) {
            list.push(real);
        }
    }
    st.config
        .update(|cfg| -> Result<(), String> {
            cfg.browse = list.clone();
            if let Some(show) = req.drives {
                cfg.hide_drives = !show;
            }
            Ok(())
        })
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    Ok(Json(settings_view(&st, settings, from_app(&st, &headers))))
}

// ---------------------------------------------------------------------------
// Choosing a folder (copied from glitchRx, SPEC D-9)

#[derive(Deserialize)]
struct DirQuery {
    #[serde(default)]
    path: String,
    /// Browse the library alone, paths relative to it (Import's folder).
    #[serde(default)]
    library: bool,
}

/// What the folder browser may open: home and config's `browse`; or, for
/// Import, the library alone, wherever it is. The token already reaches
/// everything in the library, so this opens nothing new to it.
fn places_for(st: &AppState, library: bool) -> ApiResult<browse::Places> {
    if !library {
        return Ok(places(st));
    }
    let opened = st.opened();
    let root = opened
        .canonicalize()
        .map_err(|e| bad(format!("the library: {e}")))?;
    Ok(browse::Places::only(root, folder_name(&opened)))
}

/// The folders inside a folder in a place (home, one listed in config's
/// `browse`, or the library).
async fn list_dirs(
    State(st): State<Shared>,
    Query(q): Query<DirQuery>,
) -> ApiResult<Json<browse::Listing>> {
    tokio::task::spawn_blocking(move || {
        let places = places_for(&st, q.library)?;
        let path = q.path.clone();
        reach::ask(std::path::Path::new(&q.path), reach::PATIENT, move |_| {
            places.list(&path)
        })
        .ok_or_else(|| silent(&q.path))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??
    .map(Json)
    .ok_or_else(not_found)
}

#[derive(Deserialize)]
struct NewDir {
    /// The folder to make it in, as the browser writes it.
    path: String,
    name: String,
    /// As in `DirQuery`.
    #[serde(default)]
    library: bool,
}

/// Make one new, empty folder (only when asked), and list it. A taken name
/// is refused rather than reused.
async fn new_dir(
    State(st): State<Shared>,
    Json(req): Json<NewDir>,
) -> ApiResult<Json<browse::Listing>> {
    let name = req.name.trim().to_owned();
    if !browse::plain_name(&name) {
        return Err(bad(
            "a folder name, without slashes, not starting with a dot",
        ));
    }
    tokio::task::spawn_blocking(move || {
        let places = places_for(&st, req.library)?;
        let at = req.path.clone();
        reach::ask(std::path::Path::new(&req.path), reach::PATIENT, move |_| {
            make_dir(&st, &places, &at, &name)
        })
        .ok_or_else(|| silent(&req.path))?
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map(Json)
}

/// Make the folder `name` in `path`, a folder in one of the places.
fn make_dir(
    st: &AppState,
    places: &browse::Places,
    path: &str,
    name: &str,
) -> ApiResult<browse::Listing> {
    let parent = places.resolve(path).ok_or_else(not_found)?;
    let dir = parent.join(name);
    writable_target(st, &dir)?;
    std::fs::create_dir(&dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            ApiError(StatusCode::CONFLICT, format!("{name} is already there"))
        }
        std::io::ErrorKind::PermissionDenied => ApiError(
            StatusCode::FORBIDDEN,
            format!(
                "no permission to make a folder in {}",
                shown_path(st, &parent)
            ),
        ),
        _ => ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("cannot make {name}: {e}"),
        ),
    })?;
    places
        .wire(&dir)
        .and_then(|p| places.list(&p))
        .ok_or_else(not_found)
}

// ---------------------------------------------------------------------------
// Export (SPEC D-25, D-30)

#[derive(Deserialize)]
struct ExportRequest {
    /// The photos, in the order they show.
    ids: Vec<i64>,
    /// A folder to make (or use) inside the export folder; "" for none.
    #[serde(default)]
    subfolder: String,
    /// Copy each photo's `.xmp` sidecar too.
    #[serde(default)]
    sidecars: bool,
}

/// Start copying photos to the export folder. One export at a time.
async fn start_export(
    State(st): State<Shared>,
    Json(req): Json<ExportRequest>,
) -> ApiResult<Json<export::Progress>> {
    if let Some(job) = st.export.hold().as_ref()
        && !job.finished.load(Ordering::Relaxed)
    {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "an export is already running".into(),
        ));
    }
    if req.ids.is_empty() || req.ids.len() > 1_000_000 {
        return Err(bad("no photos to export"));
    }
    let sub = req.subfolder.trim();
    if !sub.is_empty() && !browse::plain_name(sub) {
        return Err(bad(
            "a subfolder name, without slashes, not starting with a dot",
        ));
    }

    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    let base = export_dir(&st, &settings);
    if settings.export_dir.is_none() {
        std::fs::create_dir_all(&base).map_err(|e| anyhow::anyhow!("{}: {e}", base.display()))?;
    }
    // Checked before anything is made in it, in case the library moved
    // (a different --root) since the folder was chosen.
    let base = export_folder_there(&base)?;
    writable_target(&st, &base)?;
    let dest = if sub.is_empty() {
        base
    } else {
        let d = base.join(sub);
        match std::fs::create_dir(&d) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(bad(format!("cannot make {}: {e}", d.display()))),
        }
        // Resolved, so a link is checked where it really leads.
        let d = d
            .canonicalize()
            .map_err(|e| bad(format!("{}: {e}", d.display())))?;
        if !d.is_dir() {
            return Err(bad(format!("{} is a file, not a folder", d.display())));
        }
        writable_target(&st, &d)?;
        d
    };

    // The photos' files, in the order given.
    let photos = {
        let conn = st.db();
        let mut q = conn
            .prepare_cached("SELECT path, name, missing_since IS NULL FROM photos WHERE id = ?1")?;
        let mut out = Vec::with_capacity(req.ids.len());
        for id in &req.ids {
            let row: Option<(String, String, bool)> = q
                .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()?;
            out.push(match row {
                Some((rel, name, true)) => (name, Some(st.library.join(rel))),
                Some((_, name, false)) => (name, None),
                None => (format!("photo {id}"), None),
            });
        }
        out
    };

    let job = Arc::new(export::Job::new(dest, photos.len()));
    *st.export.hold() = Some(job.clone());
    let runner = job.clone();
    let sidecars = req.sidecars;
    tokio::task::spawn_blocking(move || runner.run(photos, sidecars));
    Ok(Json(job.progress()))
}

// ---------------------------------------------------------------------------
// Sidecars and lists (0.14.0, SPEC 9)

#[derive(Deserialize)]
struct IdsRequest {
    /// The photos, in the order they show.
    ids: Vec<i64>,
}

/// What writing sidecars did, and how to put them beside the photos.
#[derive(Serialize)]
struct SidecarsDone {
    #[serde(flatten)]
    counts: crate::lists::SidecarCounts,
    /// Where they are (`<data>/xmp`).
    dir: String,
    /// Where the `rsync` lines put them: the folder their paths start from,
    /// the outer library's if the open one is inside another.
    library: String,
}

/// Write the XMP sidecars of the photos into `<data>/xmp/` (D-4, D-13).
async fn write_sidecars(
    State(st): State<Shared>,
    Json(req): Json<IdsRequest>,
) -> ApiResult<Json<SidecarsDone>> {
    if req.ids.is_empty() || req.ids.len() > 1_000_000 {
        return Err(bad("no photos to write sidecars for"));
    }
    let root = st.data.join("xmp");
    let st2 = st.clone();
    let counts = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        // Read under the lock, written without it: the files take longest.
        let photos = crate::lists::load(&st2.db(), &req.ids)?;
        Ok(crate::lists::write_sidecars(&root, &photos))
    })
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))??;
    Ok(Json(SidecarsDone {
        counts,
        dir: st.data.join("xmp").to_string_lossy().into_owned(),
        library: st.library.to_string_lossy().into_owned(),
    }))
}

#[derive(Deserialize)]
struct ListRequest {
    ids: Vec<i64>,
    /// `csv` or `json`.
    format: String,
    /// The file name to download as, ending in `.csv` or `.json`.
    name: String,
}

/// The photos as a CSV or JSON list, behind a download link (SPEC 9).
async fn download_list(
    State(st): State<Shared>,
    Json(req): Json<ListRequest>,
) -> ApiResult<Json<Link>> {
    if req.ids.is_empty() || req.ids.len() > 1_000_000 {
        return Err(bad("no photos to list"));
    }
    let (ext, mime) = match req.format.as_str() {
        "csv" => ("csv", "text/csv; charset=utf-8"),
        "json" => ("json", "application/json"),
        _ => return Err(bad("a list is csv or json")),
    };
    let name = crate::edit::save::sanitize_name(&req.name);
    if name.starts_with('.') || !name.to_lowercase().ends_with(&format!(".{ext}")) {
        return Err(bad(format!("a file name ending in .{ext}")));
    }
    let st2 = st.clone();
    let bytes = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let mut photos = crate::lists::load(&st2.db(), &req.ids)?;
        for p in &mut photos {
            p.path = st2.shown(&p.path).to_string();
        }
        Ok(match ext {
            "csv" => crate::lists::csv(&photos),
            _ => crate::lists::json(&photos, &crate::lists::utc_stamp(crate::scan::now_ms())),
        }
        .into_bytes())
    })
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))??;
    // A list is held in memory behind its link like any download; 64 MB is
    // some 200,000 photos as CSV.
    if bytes.len() > 64 << 20 {
        return Err(bad("too many photos for one list; narrow the view"));
    }
    Ok(Json(link_to(&st, name, mime.to_string(), bytes)))
}

#[derive(Deserialize)]
struct SheetRequest {
    /// The grid's cells in order: a stack once, by the photo on top.
    ids: Vec<i64>,
    /// `letter` or `a4`.
    paper: String,
    landscape: bool,
    columns: usize,
    rows: usize,
    /// In points (1/72 inch); the page converts from mm or inches.
    margin: f64,
    names: bool,
    /// Printed at the top of each page; empty for none.
    heading: String,
    /// A smaller line under the heading; empty for none.
    #[serde(default)]
    subheading: String,
    /// Their fonts (`sheet::Font`'s names); Young Serif and Outfit when
    /// not given.
    #[serde(default = "default_heading_font")]
    heading_font: crate::sheet::Font,
    #[serde(default = "default_subheading_font")]
    subheading_font: crate::sheet::Font,
    /// The file name to download as, ending in `.pdf`.
    name: String,
}

fn default_heading_font() -> crate::sheet::Font {
    crate::sheet::Font::YoungSerif
}

fn default_subheading_font() -> crate::sheet::Font {
    crate::sheet::Font::Outfit
}

/// The most photos one sheet takes: at some 60 KB a thumbnail, about
/// 120 MB of PDF held in memory behind its link.
const SHEET_MAX: usize = 2000;

/// One of the sheet's fonts, for the Export sheet to show the heading in
/// it while you choose. The files never change within a version.
async fn sheet_font(Path(id): Path<String>) -> Response {
    let Some(data) =
        crate::sheet::Font::from_id(id.trim_end_matches(".ttf")).and_then(|f| f.data())
    else {
        return not_found().into_response();
    };
    (
        [
            (header::CONTENT_TYPE, "font/ttf"),
            (header::CACHE_CONTROL, "private, max-age=86400"),
        ],
        data,
    )
        .into_response()
}

/// The name a PDF downloads under.
fn pdf_name(name: &str) -> ApiResult<String> {
    let name = crate::edit::save::sanitize_name(name);
    if name.starts_with('.') || !name.to_lowercase().ends_with(".pdf") {
        return Err(bad("a file name ending in .pdf"));
    }
    Ok(name)
}

/// The photos as a contact sheet PDF, behind a download link (SPEC 9, D-73).
async fn download_sheet(
    State(st): State<Shared>,
    Json(req): Json<SheetRequest>,
) -> ApiResult<Json<Link>> {
    if req.ids.is_empty() {
        return Err(bad("no photos for a sheet"));
    }
    if req.ids.len() > SHEET_MAX {
        return Err(bad(format!(
            "a sheet takes up to {SHEET_MAX} photos; narrow the view"
        )));
    }
    let paper = match req.paper.as_str() {
        "letter" => crate::sheet::Paper::Letter,
        "a4" => crate::sheet::Paper::A4,
        _ => return Err(bad("the paper is letter or a4")),
    };
    if !(1..=12).contains(&req.columns) || !(1..=16).contains(&req.rows) {
        return Err(bad("1 to 12 columns and 1 to 16 rows"));
    }
    // Up to two inches.
    if !(0.0..=144.0).contains(&req.margin) {
        return Err(bad("a margin of 0 to 2 inches"));
    }
    let name = pdf_name(&req.name)?;
    let layout = crate::sheet::Layout {
        paper,
        landscape: req.landscape,
        columns: req.columns,
        rows: req.rows,
        margin: req.margin,
        names: req.names,
        heading: req.heading.chars().take(200).collect(),
        subheading: req.subheading.chars().take(200).collect(),
        heading_font: req.heading_font,
        subheading_font: req.subheading_font,
    };
    // Refused before any thumbnail is made.
    layout.grid().map_err(bad)?;
    let st2 = st.clone();
    let bytes = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        // One name per id, in order (an id not in the index prints blank).
        let names: Vec<String> = {
            let conn = st2.db();
            let mut q = conn.prepare_cached("SELECT name FROM photos WHERE id = ?1")?;
            let mut names = Vec::with_capacity(req.ids.len());
            for id in &req.ids {
                names.push(
                    q.query_row([id], |r| r.get(0))
                        .optional()?
                        .unwrap_or_default(),
                );
            }
            names
        };
        // The grid's thumbnails, from the cache, or made now (an edited
        // photo's may render), a few at a time. A photo that cannot be
        // read is a gray box: one bad file does not spoil the sheet.
        let mut jpegs: Vec<Option<Vec<u8>>> = vec![None; req.ids.len()];
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2)
            .min(8);
        let chunk = req.ids.len().div_ceil(threads);
        std::thread::scope(|s| {
            for (ids, out) in req.ids.chunks(chunk).zip(jpegs.chunks_mut(chunk)) {
                let st = &st2;
                s.spawn(move || {
                    for (id, slot) in ids.iter().zip(out.iter_mut()) {
                        *slot = thumb_of(st, *id, Tier::Grid).ok().flatten();
                    }
                });
            }
        });
        let cells: Vec<crate::sheet::Cell> = jpegs
            .into_iter()
            .zip(names)
            .map(|(jpeg, name)| crate::sheet::Cell { jpeg, name })
            .collect();
        crate::sheet::render(&layout, &cells).map_err(|e| anyhow::anyhow!(e))
    })
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))??;
    Ok(Json(link_to(&st, name, "application/pdf".into(), bytes)))
}

/// The running or last export, if any.
async fn export_progress(State(st): State<Shared>) -> Json<Option<export::Progress>> {
    Json(st.export.hold().as_ref().map(|j| j.progress()))
}

/// Stop after the file being copied now; what is copied stays.
async fn cancel_export(State(st): State<Shared>) -> Json<Option<export::Progress>> {
    let guard = st.export.hold();
    if let Some(job) = guard.as_ref() {
        job.cancel.store(true, Ordering::Relaxed);
    }
    Json(guard.as_ref().map(|j| j.progress()))
}

/// Everything known about one photo, for the loupe's EXIF panel.
#[derive(Serialize)]
struct PhotoDetail {
    id: i64,
    path: String,
    name: String,
    kind: String,
    size: i64,
    #[serde(flatten)]
    meta: crate::meta::Meta,
    #[serde(flatten)]
    decision: db::Decision,
    /// Title, caption, notes and keywords (SPEC 8).
    #[serde(flatten)]
    described: db::Described,
    /// A scanRx frame's facts (`.snrx`), read-only; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    scan: Option<crate::glrx::ScanFacts>,
    /// Bits per channel an edit runs at (16 or 8, `media::depth_of`), for
    /// the editor's bottom bar; only when asked (`?depth=true`), as a
    /// project's is read from its original, which may be big.
    #[serde(skip_serializing_if = "Option::is_none")]
    depth: Option<u8>,
}

/// `GET /api/photos/{id}`'s options.
#[derive(Deserialize, Default)]
struct DetailQuery {
    /// Add the depth (the editor asks; the loupe does not).
    #[serde(default)]
    depth: bool,
}

async fn photo_detail(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Query(q): Query<DetailQuery>,
) -> ApiResult<Json<PhotoDetail>> {
    // The database in a block of its own: its lock must not be held over
    // the wait for the depth below.
    let (detail, described) = {
        let db = st.db();
        let detail = db
            .query_row(
                "SELECT p.id, p.path, p.name, p.kind, p.size,
                    p.taken_at, p.make, p.model, p.lens, p.iso, p.aperture, p.shutter,
                    p.focal_mm, p.width, p.height, p.orientation,
                    coalesce(d.flag, 0), coalesce(d.rating, 0), d.color, p.seq
             FROM photos p
             LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
             WHERE p.id = ?1",
                params![id, db::OWNER],
                |r| {
                    Ok(PhotoDetail {
                        id: r.get(0)?,
                        path: r.get(1)?,
                        name: r.get(2)?,
                        kind: r.get(3)?,
                        size: r.get(4)?,
                        meta: crate::meta::Meta {
                            taken_at: r.get(5)?,
                            make: r.get(6)?,
                            model: r.get(7)?,
                            lens: r.get(8)?,
                            iso: r.get(9)?,
                            aperture: r.get(10)?,
                            shutter: r.get(11)?,
                            focal_mm: r.get(12)?,
                            width: r.get(13)?,
                            height: r.get(14)?,
                            orientation: r.get(15)?,
                            seq: r.get(19)?,
                        },
                        decision: db::Decision {
                            flag: r.get(16)?,
                            rating: r.get(17)?,
                            color: r.get(18)?,
                        },
                        described: db::Described::default(),
                        scan: None,
                        depth: None,
                    })
                },
            )
            .optional()?
            .ok_or_else(not_found)?;
        let described = db::described(&db, id)?;
        (detail, described)
    };
    // Read from the file, after the database is let go. A frame whose
    // facts do not read still shows the rest.
    let scan = (detail.kind == "snrx")
        .then(|| crate::glrx::scan_facts(&st.library.join(&detail.path)).ok())
        .flatten();
    let depth = if q.depth {
        let (path, kind) = (st.library.join(&detail.path), detail.kind.clone());
        let d = tokio::task::spawn_blocking(move || media::depth_of(&path, &kind))
            .await
            .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        Some(if d == glitchrx_core::raster::Depth::Sixteen {
            16
        } else {
            8
        })
    } else {
        None
    };
    Ok(Json(PhotoDetail {
        path: st.shown(&detail.path).to_string(),
        described,
        scan,
        depth,
        ..detail
    }))
}

/// Change a photo's flag, stars, color label, title, caption, notes or
/// keywords; returns the result (with the texts and keywords when the
/// change touched them).
async fn update_photo(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(patch): Json<DecisionPatch>,
) -> ApiResult<Json<Changed>> {
    patch
        .validate()
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    let mut conn = st.db();
    let decision = db::update_decision(&mut conn, id, &patch, scan::now_ms())
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?
        .ok_or_else(not_found)?;
    let described = if patch.describes() {
        Some(db::described(&conn, id)?)
    } else {
        None
    };
    Ok(Json(Changed {
        id,
        decision,
        described,
    }))
}

/// One photo's part of a change to several (`PATCH /api/photos`).
#[derive(Deserialize)]
struct Change {
    id: i64,
    #[serde(flatten)]
    patch: DecisionPatch,
}

/// What one photo became.
#[derive(Serialize)]
struct Changed {
    id: i64,
    #[serde(flatten)]
    decision: db::Decision,
    /// Only when the change touched the texts or keywords.
    #[serde(flatten)]
    described: Option<db::Described>,
}

/// The most photos one request may change: a stack or a burst is a
/// handful, a selection may be a whole library view (2,444 photos in
/// Phil's); this only stops a runaway request.
const MAX_CHANGES: usize = 10_000;

/// Change several photos' decisions at once, all or none (a stack, D-22):
/// `[{"id": 1, "flag": 1}, {"id": 2, "flag": 1}]`.
async fn update_photos(
    State(st): State<Shared>,
    Json(changes): Json<Vec<Change>>,
) -> ApiResult<Json<Vec<Changed>>> {
    if changes.is_empty() || changes.len() > MAX_CHANGES {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            format!("1 to {MAX_CHANGES} changes at a time"),
        ));
    }
    for c in &changes {
        c.patch
            .validate()
            .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    }
    let describes: std::collections::HashSet<i64> = changes
        .iter()
        .filter(|c| c.patch.describes())
        .map(|c| c.id)
        .collect();
    let list: Vec<(i64, DecisionPatch)> = changes.into_iter().map(|c| (c.id, c.patch)).collect();
    let mut conn = st.db();
    let done = db::update_decisions(&mut conn, &list, scan::now_ms())
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?
        .ok_or_else(not_found)?;
    let mut out = Vec::with_capacity(done.len());
    for (id, decision) in done {
        let described = if describes.contains(&id) {
            Some(db::described(&conn, id)?)
        } else {
            None
        };
        out.push(Changed {
            id,
            decision,
            described,
        });
    }
    Ok(Json(out))
}

// ---------------------------------------------------------------------------
// Dupes (SPEC 3.10)

/// Make a dupe of a photo: an entry in the index for the same file, with an
/// edit and marks of its own. No file is made or changed.
async fn make_dupe(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<Photo>> {
    let photo = photo_by_id(&st.db(), id)?.ok_or_else(not_found)?;
    editable(&photo.kind)?;
    // A `.phrx` not changed here has its edit in the file. The dupe takes it as
    // its own: what is saved to the file later is not the dupe's.
    let steps = match photo.edited {
        None => project_steps(&st, id)?,
        Some(_) => None,
    };
    let steps = match &steps {
        Some(dto) => Some(crate::edit::steps::write(&recipe_for(&st, id, dto)?)),
        None => None,
    };
    let conn = st.db();
    let now = scan::now_ms();
    let new = db::dupe(&conn, id, now)?.ok_or_else(not_found)?;
    if let Some(steps) = &steps {
        db::set_edit(&conn, new, None, Some((steps, None)), now)?;
    }
    let made = photo_by_id(&conn, new)?.ok_or_else(not_found)?;
    drop(conn);
    // The folder counts.
    st.tree_generation.fetch_add(1, Ordering::SeqCst);
    Ok(Json(made))
}

/// Remove a dupe, with its edit and marks. The file, and the photo itself, stay.
async fn remove_dupe(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    if !db::undupe(&st.db(), id)? {
        return Err(not_found());
    }
    st.tree_generation.fetch_add(1, Ordering::SeqCst);
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------
// Keywords for the whole library (D-66): the list, rename and delete.

/// Every keyword with how many photos have it.
async fn list_keywords(State(st): State<Shared>) -> ApiResult<Json<Vec<db::KeywordCount>>> {
    let conn = st.db();
    Ok(Json(db::keyword_counts(&conn, &st.view)?))
}

#[derive(Deserialize)]
struct KeywordsOf {
    ids: Vec<i64>,
}

/// The keywords on some photos (a selection), each with which have it.
async fn keywords_of(
    State(st): State<Shared>,
    Json(req): Json<KeywordsOf>,
) -> ApiResult<Json<Vec<db::KeywordHolders>>> {
    if req.ids.len() > MAX_CHANGES {
        return Err(bad(format!("at most {MAX_CHANGES} photos at once")));
    }
    let conn = st.db();
    Ok(Json(db::keywords_of(&conn, &req.ids)?))
}

#[derive(Deserialize)]
struct KeywordQuery {
    path: String,
}

/// The photos with a keyword or one under it (the filter), as ids.
async fn keyword_photos(
    State(st): State<Shared>,
    Query(q): Query<KeywordQuery>,
) -> ApiResult<Json<Vec<i64>>> {
    let path = crate::keywords::clean(&q.path).ok_or_else(|| bad("that is not a keyword"))?;
    let conn = st.db();
    Ok(Json(db::photos_with_keyword(&conn, &path)?))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    /// The folder shown...
    folder: i64,
    /// ...and whether with every folder below it (All photos below; the
    /// root's is the whole library).
    #[serde(default)]
    below: bool,
}

/// The Find sheet's words (0.11.0, `find.rs`): the photos in view whose
/// names, texts, keywords, camera or lens match, by id. The page keeps
/// the grid's own order and filters it by these.
async fn search_photos(
    State(st): State<Shared>,
    Query(q): Query<SearchQuery>,
) -> ApiResult<Json<Vec<i64>>> {
    let terms = crate::find::Terms::parse(&q.q);
    if terms.is_empty() {
        return Err(bad("nothing to search for"));
    }
    let ix = folder_index(&st)?;
    let path = ix.get(q.folder).ok_or_else(not_found)?.path.clone();
    let scope = crate::find::Scope {
        folder_id: q.folder,
        folder_path: &view::full(&st.view, &path),
        view: &st.view,
        below: q.below,
    };
    let conn = st.db();
    Ok(Json(crate::find::search(&conn, db::OWNER, &scope, &terms)?))
}

#[derive(Deserialize)]
struct RenameKeyword {
    from: String,
    to: String,
}

/// How many keywords a rename or delete changed.
#[derive(Serialize)]
struct KeywordsChanged {
    changed: usize,
}

/// Rename a keyword everywhere, with the keywords under it; onto one that
/// exists, a merge.
async fn rename_keyword(
    State(st): State<Shared>,
    Json(req): Json<RenameKeyword>,
) -> ApiResult<Json<KeywordsChanged>> {
    let from = crate::keywords::clean(&req.from).ok_or_else(|| bad("that is not a keyword"))?;
    let to = crate::keywords::clean(&req.to).ok_or_else(|| bad("that is not a keyword"))?;
    // Into itself (`a` to `a/b`) would chase its own tail.
    if to
        .to_ascii_lowercase()
        .starts_with(&format!("{}/", from.to_ascii_lowercase()))
    {
        return Err(bad(format!("{from} cannot move under itself")));
    }
    let mut conn = st.db();
    let changed = db::rename_keyword(&mut conn, &st.view, &from, &to)?;
    if changed == 0 {
        return Err(not_found());
    }
    Ok(Json(KeywordsChanged { changed }))
}

#[derive(Deserialize)]
struct DeleteKeyword {
    path: String,
}

/// Take a keyword, and those under it, off every photo.
async fn delete_keyword(
    State(st): State<Shared>,
    Json(req): Json<DeleteKeyword>,
) -> ApiResult<Json<KeywordsChanged>> {
    let path = crate::keywords::clean(&req.path).ok_or_else(|| bad("that is not a keyword"))?;
    let mut conn = st.db();
    let changed = db::delete_keyword(&mut conn, &st.view, &path)?;
    if changed == 0 {
        return Err(not_found());
    }
    Ok(Json(KeywordsChanged { changed }))
}

/// A thumbnail or preview, from the cache or rendered now.
async fn thumb(
    State(st): State<Shared>,
    Path((id, tier)): Path<(i64, String)>,
) -> ApiResult<Response> {
    let tier = Tier::parse(&tier).ok_or_else(not_found)?;
    // The permit goes along with the work. A page that scrolled on drops its
    // request, which ends the wait here, but not a render already begun:
    // that one must keep its place, or a long scroll would start hundreds.
    let permit = st
        .renders
        .clone()
        .acquire_owned()
        .await
        .expect("semaphore never closes");
    let st2 = st.clone();
    let bytes = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        // The page tells a file it cannot open (415) from one that is not there now,
        // its drive being away.
        thumb_of(&st2, id, tier).map_err(|e| {
            let there = photo_file(&st2, id).is_ok_and(|(path, ..)| path.is_file());
            let status = if there {
                StatusCode::UNSUPPORTED_MEDIA_TYPE
            } else {
                StatusCode::NOT_FOUND
            };
            ApiError(status, format!("{e:#}"))
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??
    .ok_or_else(not_found)?;

    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            // An hour: long enough for scrolling back and forth, short
            // enough that an edited file shows its new thumbnail soon. The
            // fingerprint-keyed URLs that allow "forever" come later.
            (header::CACHE_CONTROL, "private, max-age=3600"),
        ],
        bytes,
    )
        .into_response())
}

/// Photo `id`'s thumbnail or preview as a JPEG, as the grid shows it (its
/// edit included); None for a photo not in the library (or missing).
/// Blocking: it may render.
fn thumb_of(st: &AppState, id: i64, tier: Tier) -> anyhow::Result<Option<Vec<u8>>> {
    #[allow(clippy::type_complexity)]
    let row: Option<(String, String, Option<Vec<u8>>, Option<String>)> = st
        .db
        .hold()
        .query_row(
            "SELECT p.path, p.kind, p.fingerprint, e.setlist FROM photos p
             LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?2
             WHERE p.id = ?1 AND p.missing_since IS NULL",
            params![id, db::OWNER],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((rel, kind, fp, edit)) = row else {
        return Ok(None);
    };
    cached_thumb(st, id, &rel, &kind, fp, tier, edit.as_deref()).map(Some)
}

/// Look in `cache/thumbs/` under the photo's fingerprint, or render and
/// store it. The cache is keyed by content, so a moved file keeps its
/// thumbnails and a changed file gets new ones. An edited photo's are
/// keyed by its edit too, so every edit gets its own and the original's
/// stay for when the edit is removed.
fn cached_thumb(
    st: &AppState,
    id: i64,
    rel: &str,
    kind: &str,
    fp: Option<Vec<u8>>,
    tier: Tier,
    edit: Option<&str>,
) -> anyhow::Result<Vec<u8>> {
    let src = st.library.join(rel);
    // Without the library's drive there is only what the cache has.
    let away = st.presence.why().is_some() && !rel.starts_with('/');
    // Full size, when the file already holds a JPEG: sent as it is, and not
    // cached (it costs only a read, and the cache would hold a copy of
    // every photo ever zoomed). Not for an edited photo, which is rendered.
    if tier == Tier::Full
        && edit.is_none()
        && !away
        && let Some(bytes) = media::full_as_is(&src, kind)?
    {
        return Ok(bytes);
    }
    let fp = match fp {
        Some(fp) => fp,
        None if away => anyhow::bail!(not_connected(st)),
        None => {
            let fp = media::fingerprint(&src)?.to_vec();
            st.db().execute(
                "UPDATE photos SET fingerprint = ?1 WHERE id = ?2",
                params![fp, id],
            )?;
            fp
        }
    };
    let hex: String = fp.iter().map(|b| format!("{b:02x}")).collect();
    let dir = st.data.join("cache/thumbs").join(&hex[..2]);
    // The version goes up whenever thumbnails are made differently, so old
    // cached ones are not served (v2: with the source's ICC profile). Old
    // files just sit unused; the cache can be deleted at any time.
    let edited = edit.map_or(String::new(), |e| format!("-e{}", crate::edit::hash(e)));
    // A raw shown as shot from its sensor data, for want of a big enough
    // picture inside (a phone's DNG), changes with the default look.
    let look = if edit.unwrap_or_default().is_empty()
        && (kind == "dng" || edit.is_some() || (tier == Tier::Full && media::is_raw(kind)))
    {
        format!("-d{}", rx_raw::VERSION)
    } else {
        String::new()
    };
    let file = dir.join(format!(
        "{hex}-{}{THUMB_VERSION}{edited}{look}.jpg",
        tier.suffix()
    ));
    if let Ok(bytes) = std::fs::read(&file) {
        return Ok(bytes);
    }
    if away {
        anyhow::bail!(not_connected(st));
    }
    let bytes = match edit {
        None => media::render(&src, kind, tier)?,
        // An edit renders on the photo's source (a project's original), and
        // an empty one is that source alone (preview_base, for a project).
        Some(setlist) => {
            // A raw renders from its sensor data (D-60), with the edit's raw
            // settings; anything else from its decoded picture.
            let raw = sensor(st, id, &src, kind)?;
            let recipe = (!setlist.is_empty())
                .then(|| crate::edit::steps::read(setlist))
                .transpose()
                .map(|r| {
                    r.map(|mut r| {
                        load_smush(st, id, &mut r);
                        r
                    })
                });
            let (pic, icc) = match (&raw, &recipe) {
                (Some(s), Ok(r)) => (develop_raw(s, r.as_ref(), Some(tier.long_edge()))?, None),
                _ => {
                    let (img, icc) = media::decode_source(&src, kind, tier.long_edge())?;
                    let (w, h) = img.dimensions();
                    let r =
                        glitchrx_core::raster::Raster::new(w as usize, h as usize, img.into_raw());
                    (glitchrx_core::raster::Picture::Eight(r), icc)
                }
            };
            let rendered = match recipe {
                Ok(None) => Ok(pic),
                Ok(Some(r)) => crate::edit::run_picture(&r, &pic, photo_long_edge(st, id)),
                Err(e) => Err(e),
            };
            let img = {
                match rendered.and_then(crate::edit::to_rgb8) {
                    Ok(img) => img,
                    // An edit this build cannot read (a newer photoRx's):
                    // the photo as it is rather than a broken thumbnail,
                    // and not cached, so it renders once the edit reads.
                    Err(e) => {
                        tracing::warn!("photo {id}: its edit does not render: {e:#}");
                        return media::render(&src, kind, tier);
                    }
                }
            };
            media::encode(&img, icc.as_deref(), tier)?
        }
    };
    store_thumb(&file, &bytes)?;
    Ok(bytes)
}

/// Write a thumbnail under a temporary name and rename it, so a reader never
/// sees half a file. Both are in the data folder, never the library. Each
/// write has a name of its own: two devices may ask for the same one at once.
fn store_thumb(file: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let tmp = file.with_extension(format!("{}-{n}.tmp", std::process::id()));
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&tmp, bytes)
        .and_then(|()| std::fs::rename(&tmp, file))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
}

// ---------------------------------------------------------------------------
// Edit mode (SPEC section 15, D-45)
//
// The page is glitchRx's editor, copied (web/src/editor), so these speak
// glitchRx's shapes (crate::edit::dto): its effect list, its recipe JSON,
// its preview and histogram requests, with a photo in place of glitchRx's
// open document.

use crate::edit::dto::{self as edto, RecipeDto};
use tower_http::catch_panic::CatchPanicLayer;

/// The tools, as glitchRx lists its effects (`GET /api/effects`).
/// Guided upright (0.13.0): lines drawn on the crop screen's Perspective
/// mode, along edges that should be vertical or horizontal.
#[derive(Deserialize)]
struct UprightRequest {
    /// The edit, with the frame as the sliders have it now.
    recipe: RecipeDto,
    /// The photo's size, in pixels.
    width: usize,
    height: usize,
    /// Each line as drawn on the framed picture, in its pixels: x1, y1,
    /// x2, y2. Steep lines should be vertical, the rest horizontal.
    lines: Vec<[f64; 4]>,
}

/// The turn and tilts that make the lines upright (rx-develop's
/// `upright`), worked out against the frame's own matrix.
async fn upright(Json(req): Json<UprightRequest>) -> ApiResult<Json<crate::edit::frame::Frame>> {
    use crate::edit::frame;
    use rx_develop::upright::{Frame as Dials, upright as solve};
    let (w, h) = (req.width, req.height);
    if w == 0 || h == 0 || w > 100_000 || h > 100_000 {
        return Err(bad("the photo's size is out of range"));
    }
    if req.lines.is_empty()
        || req.lines.len() > 8
        || req.lines.iter().flatten().any(|v| !v.is_finite())
    {
        return Err(bad("draw one to eight lines"));
    }
    let mut recipe = crate::edit::recipe_of(&req.recipe).map_err(|e| bad(format!("{e:#}")))?;
    let now = frame::take(&mut recipe);
    let found = tokio::task::spawn_blocking(move || -> anyhow::Result<frame::Frame> {
        // Only the frame moves pixels about, and at any values (the dials'
        // steps would leave the search nothing to slide on).
        let matrix_for = |f: &frame::Frame| frame::matrix(f, w, h);
        // The lines, as drawn, back to the photo's pixels.
        let now_m =
            matrix_for(&now).ok_or_else(|| anyhow::anyhow!("the frame flattens the photo"))?;
        let back = rx_develop::geometry::invert(&now_m)
            .ok_or_else(|| anyhow::anyhow!("the frame flattens the photo"))?;
        let to_photo = |x: f64, y: f64| {
            let d = back[2][0] * x + back[2][1] * y + back[2][2];
            (
                (back[0][0] * x + back[0][1] * y + back[0][2]) / d,
                (back[1][0] * x + back[1][1] * y + back[1][2]) / d,
            )
        };
        let lines: Vec<_> = req
            .lines
            .iter()
            .map(|&[x1, y1, x2, y2]| {
                let steep = (y2 - y1).abs() > (x2 - x1).abs();
                let (a, b) = (to_photo(x1, y1), to_photo(x2, y2));
                ((a.0, a.1, b.0, b.1), steep)
            })
            .collect();
        let dials = solve(
            &lines,
            |d: Dials| {
                matrix_for(&frame::Frame {
                    angle: d.angle,
                    vertical: d.vertical,
                    horizontal: d.horizontal,
                    ..now
                })
            },
            Dials {
                angle: now.angle,
                vertical: now.vertical,
                horizontal: now.horizontal,
            },
        );
        Ok(frame::Frame {
            angle: dials.angle,
            vertical: dials.vertical,
            horizontal: dials.horizontal,
            ..now
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok(Json(found))
}

/// A raw's white balance as shot, where the Raw screen's sliders start
/// (D-60). Not found for a photo that is not a raw.
#[derive(Serialize)]
struct RawInfo {
    /// Kelvin and tint (green -100 to magenta 100).
    temperature: f64,
    tint: f64,
    /// Its color noise when an edit does not say, by today's developing.
    #[serde(skip_serializing_if = "Option::is_none")]
    color_noise: Option<f64>,
}

async fn raw_info(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<RawInfo>> {
    let (path, kind, _) = photo_file(&st, id)?;
    let st2 = st.clone();
    // Decoding a raw takes a second or two; the preview shares the result.
    let white = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        Ok(sensor(&st2, id, &path, &kind)?
            .map(|s| (s.as_shot_white(), s.color_noise(rx_raw::VERSION))))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    match white {
        None => Err(ApiError(StatusCode::NOT_FOUND, "not a raw photo".into())),
        // The camera's numbers make no sense: start from daylight.
        Some((w, color_noise)) => {
            let (temperature, tint) = w.unwrap_or((5500.0, 0.0));
            Ok(Json(RawInfo {
                temperature,
                tint,
                color_noise: Some(color_noise),
            }))
        }
    }
}

/// The gray-point picker: a spot on the picture as shown (shares of the
/// edit's result, after the crop and the frame), and the recipe it shows.
#[derive(Deserialize)]
struct NeutralRequest {
    recipe: RecipeDto,
    x: f64,
    y: f64,
}

/// The white balance that makes the clicked spot neutral grey. The spot is
/// followed back through the crop and the frame to the photo's own pixels,
/// where the raw's sensor data is read.
/// What `zone_view` is asked: the edit and its Zone EQ or Print step, from 0.
#[derive(Deserialize)]
struct ZoneRequest {
    recipe: RecipeDto,
    step: usize,
}

/// Zone EQ's or Print's map (D-67, layout C's map key): a gray PNG at the preview's
/// size, black for the deepest zone and white for white, lying on the
/// stage's picture (its frame and crop applied).
async fn zone_view(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<ZoneRequest>,
) -> ApiResult<Response> {
    let recipe = with_lens(
        &st,
        id,
        crate::edit::recipe_of(&req.recipe).map_err(|e| bad(format!("{e:#}")))?,
    );
    let st2 = st.clone();
    let png = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
        crate::edit::zone_png(&recipe, req.step, &pic, photo_long_edge(&st2, id))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        png,
    )
        .into_response())
}

/// What `raw_clipped` is asked: the edit, for its frame and crop.
#[derive(Deserialize)]
struct ClippedRequest {
    recipe: RecipeDto,
}

/// The raw's clipped areas (D-67, Show clipped): a white PNG with how much
/// each pixel clipped as its alpha, at the preview's size and lying on the
/// stage's picture as the mask view does (its frame and crop applied).
/// The page draws its stripes through it. Refused for a photo that is not
/// a raw.
async fn raw_clipped(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<ClippedRequest>,
) -> ApiResult<Response> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    let (path, kind, _) = photo_file(&st, id)?;
    let st2 = st.clone();
    let png = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let Some(s) = sensor(&st2, id, &path, &kind)? else {
            anyhow::bail!("not a raw photo");
        };
        let map = s.clipped(Some(Tier::Preview.long_edge() as usize));
        let pic = glitchrx_core::raster::Picture::Sixteen(glitchrx_core::raster::Raster::new16(
            map.width,
            map.height,
            map.samples,
        ));
        let (w, h, coverage) = crate::edit::clip_view(&recipe, &pic, photo_long_edge(&st2, id))?;
        crate::edit::mask_png(w, h, &coverage, [255, 255, 255])
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        png,
    )
        .into_response())
}

async fn raw_neutral(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<NeutralRequest>,
) -> ApiResult<Json<RawInfo>> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    let (path, kind, _) = photo_file(&st, id)?;
    let st2 = st.clone();
    let found = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let Some(s) = sensor(&st2, id, &path, &kind)? else {
            anyhow::bail!("not a raw photo");
        };
        let (w, h) = (s.width(), s.height());
        // Shares of the cropped result to a result pixel...
        let c = recipe.crop.unwrap_or(glitchrx_core::recipe::Crop {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        });
        let rx = (c.x + req.x.clamp(0.0, 1.0) * c.w) * w as f64;
        let ry = (c.y + req.y.clamp(0.0, 1.0) * c.h) * h as f64;
        // ...and back through the frame to the photo's own.
        let to_result = crate::edit::warp_matrix(&recipe, w, h)?;
        let m = rx_develop::geometry::invert(&to_result)
            .ok_or_else(|| anyhow::anyhow!("the frame flattens the photo"))?;
        let z = m[2][0] * rx + m[2][1] * ry + m[2][2];
        let px = (m[0][0] * rx + m[0][1] * ry + m[0][2]) / z;
        let py = (m[1][0] * rx + m[1][1] * ry + m[1][2]) / z;
        if !(0.0..w as f64).contains(&px) || !(0.0..h as f64).contains(&py) {
            anyhow::bail!("that spot is outside the photo");
        }
        s.neutral_at(px / w as f64, py / h as f64).ok_or_else(|| {
            anyhow::anyhow!("that spot is too bright to read (clipped); pick another")
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok(Json(RawInfo {
        temperature: found.0,
        tint: found.1,
        color_noise: None,
    }))
}

async fn effects() -> Json<Vec<edto::EffectDto>> {
    Json(edto::effects())
}

/// The fonts for text, by kind, each with its name drawn in it (glitchRx's
/// `/api/fonts`).
async fn fonts() -> Json<serde_json::Value> {
    let fonts = glitchrx_core::text::FONTS.iter().map(|f| {
        let name = glitchrx_core::text::Text::label(f.name, f.id);
        serde_json::json!({
            "id": f.id, "name": f.name, "kind": f.kind,
            "bold": f.has_bold(), "italic": f.has_italic(),
            "sketch": name.sketch(),
        })
    });
    Json(fonts.collect())
}

/// Texts as outlines, for the page to draw, each with the letters no font
/// has (glitchRx's `/api/letters`).
async fn letters(
    Json(texts): Json<Vec<glitchrx_core::text::Text>>,
) -> ApiResult<Json<serde_json::Value>> {
    if texts.len() > glitchrx_core::paper::MAX_ITEMS {
        return Err(bad("too many texts at once"));
    }
    tokio::task::spawn_blocking(move || {
        let drawn = texts.iter().map(|t| {
            t.validate()?;
            let missing: String = t.missing().into_iter().collect();
            Ok(serde_json::json!({ "sketch": t.sketch(), "missing": missing }))
        });
        drawn.collect::<Result<serde_json::Value, glitchrx_core::Error>>()
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map(Json)
    .map_err(|e| bad(e.to_string()))
}

/// A photo's edit: the recipe that renders, and the editor's own list as
/// it last sent it (nulls when the photo has none).
#[derive(Serialize)]
struct EditBody {
    recipe: Option<RecipeDto>,
    state: Option<serde_json::Value>,
    updated_at: Option<i64>,
    /// For a raw: the developing (rx-raw's version, so the look) of an edit
    /// whose settings do not say. The current one for a photo with no edit;
    /// for an edit already there, the one from before it was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    developing: Option<u32>,
}

/// `EditBody::developing` for a photo with an edit (or a project's own
/// steps), or without.
fn developing(st: &AppState, id: i64, edited: bool) -> Option<u32> {
    let (path, kind, _) = photo_file(st, id).ok()?;
    let raw = media::is_raw(&kind)
        || media::holds_original(&kind)
            && crate::glrx::original_kind(&path).is_ok_and(media::is_raw);
    raw.then_some(if edited {
        crate::edit::develop::UNRECORDED
    } else {
        rx_raw::VERSION
    })
}

async fn get_edit(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<EditBody>> {
    // A project saved elsewhere a moment ago, before a scan has seen it.
    if let Ok((path, kind, _)) = photo_file(&st, id)
        && kind == "phrx"
        && let Ok((size, mtime_ns)) = crate::edit::save::stamp(&path)
    {
        db::follow_project(&st.db(), id, &path.to_string_lossy(), size, mtime_ns)?;
    }
    let e = db::edit(&st.db(), id)?;
    Ok(Json(match e {
        Some(e) => EditBody {
            recipe: Some(crate::edit::dto_of(&e.setlist)?),
            // A list that no longer reads is dropped: the recipe stands.
            state: e.state.and_then(|t| serde_json::from_str(&t).ok()),
            updated_at: Some(e.updated_at),
            developing: developing(&st, id, true),
        },
        // Not edited here: a photoRx project starts from its own steps
        // (D-57); anything else from the original.
        None => {
            let recipe = project_steps(&st, id)?;
            if recipe.is_some() {
                remember_project(&st, id);
            }
            EditBody {
                developing: developing(&st, id, recipe.is_some()),
                recipe,
                state: None,
                updated_at: None,
            }
        }
    }))
}

/// A `.phrx` opened in Edit from its own steps (D-86): recorded as
/// photoRx's own, as it is on disk now, so Save over may replace it while
/// it stays unchanged since, wherever it was made. Phil, 2026-12-09: "I
/// want photoRx to be able to save over its own project file." A record
/// already there is renewed: the file's steps were just read, so this is
/// the version being edited. Best effort: without it, Save over is simply
/// not offered.
fn remember_project(st: &AppState, id: i64) {
    let Ok((path, kind, _)) = photo_file(st, id) else {
        return;
    };
    let Ok((size, mtime_ns)) = crate::edit::save::stamp(&path) else {
        return;
    };
    if kind != "phrx" {
        return;
    }
    let conn = st.db();
    // Saved, a dupe makes a file of its own.
    if db::is_dupe(&conn, id).unwrap_or(true) {
        return;
    }
    let path = path.to_string_lossy().into_owned();
    // Keep the settings of a save photoRx made itself (none matter for a
    // project, but the record is the same as Save over's).
    let old = db::written(&conn, &path).ok().flatten();
    let record = db::Written {
        path,
        // An export keeps the photo it was made from, whose Save over
        // still names it.
        photo_id: old.as_ref().map_or(id, |w| w.photo_id),
        kind: "phrx".into(),
        settings: old.as_ref().and_then(|w| w.settings.clone()),
        with_setlist: old.as_ref().is_some_and(|w| w.with_setlist),
        size,
        mtime_ns,
        saved_at: old.map_or_else(now_secs, |w| w.saved_at),
    };
    let _ = db::record_written(&conn, &record);
}

/// A photoRx project's own steps, or None for any other photo.
fn project_steps(st: &AppState, id: i64) -> Result<Option<RecipeDto>, ApiError> {
    let Ok((path, kind, _)) = photo_file(st, id) else {
        return Ok(None); // a missing photo: as before, no edit
    };
    if kind != "phrx" {
        return Ok(None);
    }
    let setlist = crate::glrx::setlist(&path).map_err(|e| bad(format!("{e:#}")))?;
    let dto =
        crate::edit::dto_of(&setlist).map_err(|e| bad(format!("the project's steps: {e:#}")))?;
    Ok(Some(dto))
}

/// What the editor saves: the steps that render (switched-on ones), and
/// its own list, which it reads back as it left it. No list removes the
/// edit: the photo is back to its original.
#[derive(Deserialize)]
struct SaveEdit {
    recipe: RecipeDto,
    #[serde(default)]
    state: Option<serde_json::Value>,
    /// The `updated_at` of the edit this replaces, as read; none for a photo
    /// that had no edit. Another edit by now, and it is refused (409).
    #[serde(default)]
    base: Option<i64>,
}

/// The same for removing an edit.
#[derive(Deserialize)]
struct EditBase {
    #[serde(default)]
    base: Option<i64>,
}

/// The stamp of an edit just set, or why it was not.
fn edit_set(did: db::SetEdit) -> ApiResult<Option<i64>> {
    match did {
        db::SetEdit::Done(stamp) => Ok(stamp),
        db::SetEdit::NoPhoto => Err(not_found()),
        db::SetEdit::Changed => Err(ApiError(
            StatusCode::CONFLICT,
            "this photo's edit was changed somewhere else".into(),
        )),
    }
}

/// The longest editor list kept: far more than any real edit.
const MAX_STATE: usize = 512 * 1024;

async fn put_edit(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(body): Json<SaveEdit>,
) -> ApiResult<Json<EditBody>> {
    // Written and checked first, so a saved edit always renders.
    let setlist = crate::edit::steps::write(&recipe_for(&st, id, &body.recipe)?);
    let state = match &body.state {
        Some(v) if !v.is_null() => {
            let t = v.to_string();
            if t.len() > MAX_STATE {
                return Err(bad("the edit is too long"));
            }
            Some(t)
        }
        _ => None,
    };
    let now = scan::now_ms();
    // Nothing to keep: no steps and no crop, so back to the original.
    // Except in a photoRx project, where no edit means the project's own
    // steps: emptied, it is kept, empty.
    let project = photo_file(&st, id).is_ok_and(|(_, kind, _)| kind == "phrx");
    let r = &body.recipe;
    let keep = project
        || state.is_some()
        || !r.steps.is_empty()
        || r.smush.is_some()
        || r.crop.is_some()
        || r.frame.is_some()
        // A version alone is a raw as shot: nothing to keep.
        || r.develop.is_some_and(|d| !d.is_as_shot());
    // Steps that are switched off are an edit too. Saving nothing is not: it
    // clears an edit made before glitchRx's projects were left alone.
    if keep && let Ok((_, kind, _)) = photo_file(&st, id) {
        editable(&kind)?;
    }
    let stamp = edit_set(db::set_edit(
        &st.db(),
        id,
        body.base,
        keep.then_some((setlist.as_str(), state.as_deref())),
        now,
    )?)?;
    Ok(Json(EditBody {
        recipe: keep.then_some(body.recipe),
        state: if keep { body.state } else { None },
        updated_at: stamp,
        developing: developing(&st, id, keep),
    }))
}

/// Remove a photo's edit: back to the original.
async fn delete_edit(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Query(q): Query<EditBase>,
) -> ApiResult<StatusCode> {
    edit_set(db::set_edit(&st.db(), id, q.base, None, scan::now_ms())?)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The photo's preview-size picture, decoded: what the live preview and
/// the histograms start from (the cached preview, so only the steps run).
/// A photo's long edge at full size, for rendering a smaller picture of it
/// at the photo's scale (sharpening). Remembered once found: a RAF's means
/// reading the header of its embedded JPEG.
fn photo_long_edge(st: &AppState, id: i64) -> Option<u32> {
    if let Some(&l) = st.long_edges.hold().get(&id) {
        return Some(l);
    }
    #[allow(clippy::type_complexity)]
    let row: Option<(String, String, Option<u32>, Option<u32>)> = st
        .db
        .hold()
        .query_row(
            "SELECT path, kind, width, height FROM photos WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .ok()?;
    let (rel, kind, w, h) = row?;
    let long = media::long_edge(&st.library.join(&rel), &kind, w.zip(h))?;
    st.long_edges.hold().insert(id, long);
    Some(long)
}

/// A photo's size at full size, upright, given its preview's. The preview's
/// shape at the photo's long edge can be a pixel or so off, as its short side
/// was rounded, so the size the scan stored is used when it is the same
/// picture: the same long edge, and a short one within a preview pixel. It is
/// stored as the file holds it, so either way round.
fn full_size(preview: (u32, u32), long: Option<u32>, stored: Option<(u32, u32)>) -> (u32, u32) {
    let big = preview.0.max(preview.1).max(1);
    let long = long.unwrap_or(big);
    let at = |n: u32| (n as f64 * long as f64 / big as f64).round() as u32;
    let scaled = (at(preview.0), at(preview.1));
    let slack = long.div_ceil(big);
    let off = |s: (u32, u32)| s.0.abs_diff(scaled.0).max(s.1.abs_diff(scaled.1));
    stored
        .into_iter()
        .flat_map(|(w, h)| [(w, h), (h, w)])
        .filter(|&s| s.0.max(s.1) == long && off(s) <= slack)
        .min_by_key(|&s| off(s))
        .unwrap_or(scaled)
}

/// The size the scan stored for a photo, as its file holds it.
fn stored_size(st: &AppState, id: i64) -> Option<(u32, u32)> {
    let size: (Option<u32>, Option<u32>) = st
        .db
        .hold()
        .query_row(
            "SELECT width, height FROM photos WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok()?;
    size.0.zip(size.1)
}

fn preview_base(st: &AppState, id: i64) -> anyhow::Result<(image::RgbImage, Option<Vec<u8>>)> {
    #[allow(clippy::type_complexity)]
    let row: Option<(String, String, Option<Vec<u8>>)> = st
        .db
        .hold()
        .query_row(
            "SELECT path, kind, fingerprint FROM photos WHERE id = ?1 AND missing_since IS NULL",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (rel, kind, fp) = row.ok_or_else(|| anyhow::anyhow!("no such photo"))?;
    // A photoRx project's thumbnail is its finished picture (a scanRx
    // frame's, its positive's preview); its edit starts from the original
    // inside, cached apart as the empty edit.
    let source = media::holds_original(&kind).then_some("");
    let base = cached_thumb(st, id, &rel, &kind, fp, Tier::Preview, source)?;
    let icc = media::jpeg_icc(&base);
    Ok((turbojpeg::decompress_image::<image::Rgb<u8>>(&base)?, icc))
}

/// The photo's raw, decoded and kept for the next request (rx-raw's slow
/// half, a second or more), if the photo is a raw or a project holding
/// one; `None` for any other photo.
fn sensor(
    st: &AppState,
    id: i64,
    path: &std::path::Path,
    kind: &str,
) -> anyhow::Result<Option<Arc<rx_raw::Sensor>>> {
    if !media::is_raw(kind) && !media::holds_original(kind) {
        return Ok(None);
    }
    let kept = |st: &AppState| {
        st.sensors
            .hold()
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, s)| s.clone())
    };
    if let Some(s) = kept(st) {
        return Ok(s);
    }
    let _one = media::big_decode();
    // Decoded by another request while this one waited.
    if let Some(s) = kept(st) {
        return Ok(s);
    }
    let bytes = if media::holds_original(kind) {
        let o = crate::glrx::original(path)?;
        media::is_raw(o.kind).then_some(o.bytes)
    } else {
        Some(std::fs::read(path)?)
    };
    let made = match bytes {
        Some(b) => Some(Arc::new(rx_raw::Sensor::decode(&b)?)),
        None => None,
    };
    let mut kept = st.sensors.hold();
    kept.retain(|(i, _)| *i != id);
    if kept.len() >= 2 {
        kept.remove(0);
    }
    kept.push((id, made.clone()));
    Ok(made)
}

/// A raw developed with a recipe's raw settings (as shot without one), at
/// least `min_side` pixels on its long side or at full size.
fn develop_raw(
    s: &rx_raw::Sensor,
    recipe: Option<&glitchrx_core::Recipe>,
    min_side: Option<u32>,
) -> anyhow::Result<glitchrx_core::raster::Picture> {
    let d = recipe
        .map(crate::edit::develop::of)
        .transpose()?
        .unwrap_or_default();
    let p = s.render(&d, min_side.map(|m| m as usize))?;
    Ok(glitchrx_core::raster::Picture::Sixteen(
        glitchrx_core::raster::Raster::new16(p.width, p.height, p.samples),
    ))
}

/// What an edit starts from at preview size, at the photo's depth (D-60):
/// a raw developed from its sensor data with the recipe's raw settings,
/// at 16 bits; any other photo, its cached preview at 8. Kept, as are the
/// renders made from it (`edit::kept`).
fn edit_preview(
    st: &AppState,
    id: i64,
    recipe: Option<&glitchrx_core::Recipe>,
) -> anyhow::Result<(crate::edit::kept::Start, Option<Vec<u8>>)> {
    edit_preview_at(st, id, recipe, Tier::Preview.long_edge())
}

/// `edit_preview` with about `long` pixels on its long side, for a picture
/// shown smaller (`work_long`).
fn edit_preview_at(
    st: &AppState,
    id: i64,
    recipe: Option<&glitchrx_core::Recipe>,
    long: u32,
) -> anyhow::Result<(crate::edit::kept::Start, Option<Vec<u8>>)> {
    use glitchrx_core::raster::{Picture, Raster};
    let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
    let sensor = sensor(st, id, &path, &kind)?;
    // The file as it is now: one changed on disk is another picture.
    let m = std::fs::metadata(&path)?;
    let develop = match (&sensor, recipe) {
        (Some(_), Some(r)) => Some(crate::edit::develop::of(r)?),
        _ => None,
    };
    let key = format!(
        "{id}|{}|{:?}|{long}|{develop:?}",
        m.len(),
        m.modified().ok()
    );
    st.kept.start(key, || {
        if let Some(s) = &sensor {
            return Ok((develop_raw(s, recipe, Some(long))?, None));
        }
        let (img, icc) = preview_base(st, id)?;
        let img = fit_within(img, long, long);
        let (w, h) = img.dimensions();
        let raster = Raster::new(w as usize, h as usize, img.into_raw());
        Ok((Picture::Eight(raster), icc))
    })
}

/// How large a picture to run the steps on for a stage of `box_` pixels: a
/// phone's shows a fraction of the 2048 px preview, and the steps' time
/// goes by the pixels. Twice the size shown, so fine detail is still
/// averaged from more than is seen (a sharpened edge, grain), and in whole
/// steps, so a stage that changes by a few pixels finds what was kept.
fn work_long(recipe: Option<&glitchrx_core::Recipe>, full: (u32, u32), box_: (u32, u32)) -> u32 {
    const STEP: f64 = 128.0;
    let most = Tier::Preview.long_edge();
    // The part the crop leaves fills the stage, so the whole is larger.
    let (cw, ch) = recipe
        .and_then(|r| r.crop)
        .map_or((1.0, 1.0), |c| (c.w.max(0.01), c.h.max(0.01)));
    let shown = |w: u32, h: u32| {
        let (w, h) = (w.max(1) as f64, h.max(1) as f64);
        (box_.0 as f64 / (w * cw)).min(box_.1 as f64 / (h * ch)) * w.max(h)
    };
    // The stored size does not say which way up the photo is (its file
    // may turn it): the way that needs more pixels.
    let shown = shown(full.0, full.1).max(shown(full.1, full.0));
    let long = (2.0 * shown / STEP).ceil() * STEP;
    (long as u32).clamp(4 * STEP as u32, most)
}

/// What an edit starts from at full size (exports, the zoomed view): a
/// raw developed (16 bits), a 16-bit PNG or TIFF at 16, the rest at 8.
fn edit_full(
    st: &AppState,
    id: i64,
    path: &std::path::Path,
    kind: &str,
    recipe: Option<&glitchrx_core::Recipe>,
) -> anyhow::Result<(glitchrx_core::raster::Picture, Option<Vec<u8>>)> {
    if let Some(s) = sensor(st, id, path, kind)? {
        return Ok((develop_raw(&s, recipe, None)?, None));
    }
    media::decode_picture(path, kind)
}

/// `edit_full` for the zoomed and sharp views, which ask again on every
/// change: a raw is developed afresh (its sensor data is kept, and
/// developing takes tens of milliseconds); any other photo is decoded once
/// and kept, the last photo's only (decoding a 24 MP JPEG takes a quarter
/// of a second).
fn full_source(
    st: &AppState,
    id: i64,
    path: &std::path::Path,
    kind: &str,
    recipe: Option<&glitchrx_core::Recipe>,
) -> anyhow::Result<Arc<FullSource>> {
    if let Some(s) = sensor(st, id, path, kind)? {
        return Ok(Arc::new((develop_raw(&s, recipe, None)?, None)));
    }
    if let Some((_, s)) = st.full_sources.hold().iter().find(|(i, _)| *i == id) {
        return Ok(s.clone());
    }
    let made = Arc::new(media::decode_picture(path, kind)?);
    *st.full_sources.hold() = vec![(id, made.clone())];
    Ok(made)
}

/// A photo decoded at full size, at its depth, with its ICC profile.
pub type FullSource = (glitchrx_core::raster::Picture, Option<Vec<u8>>);

/// Refuse to edit a glitchRx project: only glitchRx does (SPEC 15.5). All
/// photoRx reads of one is its small preview, the glitches already in it.
fn editable(kind: &str) -> Result<(), ApiError> {
    if kind == "glrx" {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "a glitchRx project is edited in glitchRx".into(),
        ));
    }
    Ok(())
}

/// The page's recipe for a photo, its depth set from the photo (D-60), so
/// a saved setlist says `depth = 16` for a raw as glitchRx's do.
fn recipe_for(st: &AppState, id: i64, dto: &RecipeDto) -> Result<glitchrx_core::Recipe, ApiError> {
    let mut recipe = crate::edit::recipe_of(dto).map_err(|e| bad(format!("{e:#}")))?;
    if let Ok((path, kind, _)) = photo_file(st, id) {
        // Exported as it is, a glitchRx project is a picture like any other.
        if !crate::edit::is_untouched(&recipe) {
            editable(&kind)?;
        }
        recipe.depth = media::depth_of(&path, &kind);
        // The Lens step's camera correction, read from the photo.
        crate::edit::lens::attach(&mut recipe, &path, &kind);
    }
    load_smush(st, id, &mut recipe);
    Ok(recipe)
}

/// The page's recipe, checked, with the photo's lens correction in its
/// Lens steps: what a render, a histogram or a picker works from.
fn edit_recipe(st: &AppState, id: i64, dto: &RecipeDto) -> Result<glitchrx_core::Recipe, ApiError> {
    Ok(with_lens(
        st,
        id,
        crate::edit::recipe_of(dto).map_err(|e| bad(format!("{e:#}")))?,
    ))
}

/// Fill a recipe's smush with its picture (edit::smush): held in memory,
/// or for a one-way smush, read again from the project the photo is.
/// Best effort: a smush with its steps kept renders without it, and a
/// one-way one without it says so when rendered.
fn load_smush(st: &AppState, id: i64, recipe: &mut glitchrx_core::Recipe) {
    use crate::edit::smush::STORE;
    STORE.load(recipe);
    let Some(s) = &recipe.smush else { return };
    if s.loaded.0.is_some() || s.kept() {
        return;
    }
    let Ok((path, kind, _)) = photo_file(st, id) else {
        return;
    };
    if kind != "phrx" && kind != "glrx" {
        return;
    }
    let read = crate::glrx::smushed(&path).and_then(|png| {
        let (fp, picture) = glitchrx_core::smush::decode(&png)?;
        Ok((fp, picture, png))
    });
    match read {
        Ok((fp, picture, png)) if fp == s.picture => {
            STORE.hold(Arc::new(picture), Some(Arc::new(png)));
            STORE.load(recipe);
        }
        Ok(_) => tracing::warn!("photo {id}: the project's smushed picture is not the edit's"),
        Err(e) => tracing::warn!("photo {id}: the project's smushed picture: {e:#}"),
    }
}

/// The recipe with the photo's lens correction in its Lens steps (see
/// `edit::lens`), for renders that keep the recipe's own depth, and its
/// smush's picture (`load_smush`).
fn with_lens(st: &AppState, id: i64, mut recipe: glitchrx_core::Recipe) -> glitchrx_core::Recipe {
    if let Ok((path, kind, _)) = photo_file(st, id) {
        crate::edit::lens::attach(&mut recipe, &path, &kind);
    }
    load_smush(st, id, &mut recipe);
    recipe
}

/// glitchRx's preview request: the recipe, the room it has, and whether
/// the original is wanted instead. With `crop`, a zoomed view's patch: that
/// part of the picture (fractions of it) at full resolution, at most
/// `max_w` x `max_h` pixels.
#[derive(Deserialize)]
struct PreviewRequest {
    recipe: RecipeDto,
    #[serde(default)]
    original: bool,
    #[serde(default)]
    crop: Option<glitchrx_core::recipe::Crop>,
    #[serde(default)]
    max_w: Option<u32>,
    #[serde(default)]
    max_h: Option<u32>,
}

/// A full-resolution render kept for patches: the photo, the setlist it
/// shows (empty for the original), the picture and its color profile.
#[derive(Clone)]
pub struct FullRender {
    id: i64,
    key: String,
    img: Arc<image::RgbImage>,
    icc: Option<Arc<Vec<u8>>>,
}

/// The full-resolution render kept for this photo and recipe, if any.
fn cached_full(
    st: &AppState,
    id: i64,
    recipe: Option<&glitchrx_core::Recipe>,
) -> Option<FullRender> {
    let key = recipe.map(crate::edit::steps::write).unwrap_or_default();
    st.full_renders
        .hold()
        .iter()
        .find(|r| r.id == id && r.key == key)
        .cloned()
}

/// A patch: the picture, the pixels it covers, the finished picture's size
/// and the color profile.
type PartPatch = (
    image::RgbImage,
    (u32, u32, u32, u32),
    (u32, u32),
    Option<Arc<Vec<u8>>>,
);

/// A zoomed view's patch rendered alone (`edit::part`, Phil 2026-12-05):
/// only the part on screen at full resolution, from the raw's sensor or
/// the photo's pixels, or from the kept prefix. None when the edit needs
/// the whole render (a crop before the steps, a work size).
fn part_patch(
    st: &AppState,
    id: i64,
    recipe: &glitchrx_core::Recipe,
    c: &glitchrx_core::recipe::Crop,
    max_w: u32,
    max_h: u32,
) -> anyhow::Result<Option<PartPatch>> {
    use crate::edit::{part, parts};
    use glitchrx_core::raster::Picture;
    let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
    let mut raw = sensor(st, id, &path, &kind)?;
    let mut source = match &raw {
        Some(_) => None,
        None => Some(full_source(st, id, &path, &kind, Some(recipe))?),
    };
    // Smushed (edit::smush): the steps below start from its picture, which
    // stands in for the photo. Not held: the whole render makes it again.
    if let Some(s) = &recipe.smush {
        let Some(picture) = &s.loaded.0 else {
            return Ok(None);
        };
        let icc = source.as_ref().and_then(|s| s.1.clone());
        source = Some(smush_source(st, &s.picture, picture, icc));
        raw = None;
    }
    let photo = match (&raw, &source) {
        (Some(s), _) => (s.width(), s.height()),
        (None, Some(src)) => src.0.size(),
        (None, None) => return Ok(None),
    };
    // Quarter turns (edit::frame): the steps see the photo turned. A
    // smush's picture is turned by the photo's turn since it was made.
    let turns = if recipe.smush.is_some() {
        crate::edit::frame::after_smush(recipe)
    } else {
        crate::edit::frame::turns_of(recipe)
    };
    let full = crate::edit::frame::turned_size(photo, turns);
    let size = recipe.output_size(full.0, full.1);
    let rect = patch_rect(c, size.0 as u32, size.1 as u32);
    let mut want = (
        rect.0 as usize,
        rect.1 as usize,
        rect.2 as usize,
        rect.3 as usize,
    );
    // On a canvas: the part of the picture that shows, then the canvas laid
    // round it. One held to a print size shrinks the whole picture first.
    let paper = match &recipe.paper {
        Some(p) => {
            let bare = recipe.bare_size(full.0, full.1);
            let laid = p.printed(bare.0, bare.1);
            if laid.photo != bare {
                return Ok(None);
            }
            Some((p, laid, want))
        }
        None => None,
    };
    if let Some((p, laid, part)) = &paper {
        let Some(shown) = part::on_paper(laid, *part) else {
            // The border alone.
            let done = Picture::Eight(p.draw_part::<u8>(laid, *part, None));
            let img = shrink_patch(crate::edit::to_rgb8(done)?, max_w, max_h);
            let icc = source.and_then(|s| s.1.clone()).map(Arc::new);
            return Ok(Some((img, rect, (size.0 as u32, size.1 as u32), icc)));
        };
        want = shown;
    }
    let mut runs = crate::edit::steps::prepare_for(recipe, full)?;
    let Some(mut plan) = part::plan(recipe, &runs, full, want) else {
        return Ok(None);
    };
    let reads = plan.original.is_some() || plan.prefix_reads_original(&runs);
    // Under a smush that keeps its steps, the original is still the photo,
    // not the picture this starts from: the whole render has both.
    if reads && recipe.smush.as_ref().is_some_and(|s| s.kept()) {
        return Ok(None);
    }
    use crate::edit::frame::turn_raster;
    // A part of the photo as the first step gets it: from the sensor, or
    // from the photo's pixels. A part of the turned photo is read from
    // where it was, then turned.
    let untouched = |r: part::Rect| -> anyhow::Result<Picture> {
        let (x, y, w, h) = crate::edit::frame::rect_before_turn(r, photo, turns);
        Ok(match (&raw, &source) {
            (Some(s), _) => {
                let d = crate::edit::develop::of(recipe)?;
                let p = s.render_part(&d, (x, y, w, h))?;
                let p = glitchrx_core::raster::Raster::new16(p.width, p.height, p.samples);
                Picture::Sixteen(turn_raster(&p, turns))
            }
            (None, Some(src)) => match &src.0 {
                Picture::Eight(r) => Picture::Eight(turn_raster(&r.crop(x, y, w, h), turns)),
                Picture::Sixteen(r) => Picture::Sixteen(turn_raster(&r.crop(x, y, w, h), turns)),
            },
            (None, None) => anyhow::bail!("nothing to render"),
        })
    };
    let cut = |p: &Picture, from: part::Rect, r: part::Rect| match p {
        Picture::Eight(p) => Picture::Eight(part::cut(p, from, r)),
        Picture::Sixteen(p) => Picture::Sixteen(part::cut(p, from, r)),
    };
    // Everything that decides the picture the first step gets.
    let photo_key = format!(
        "{id} {turns} {:?} {:?}",
        recipe.smush.as_ref().map(|s| &s.picture),
        crate::edit::develop::of(recipe).ok()
    );
    let keys = crate::edit::kept::keys(recipe, &plan.spans);
    let found = st.parts.find(&photo_key, &keys, &plan);
    let t = Instant::now();
    let start = match (&found, plan.prefix, plan.original) {
        (Some(f), ..) => cut(&f.piece.pic, f.piece.rect, plan.need(f.piece.after)),
        (None, Some(k), _) => {
            let whole = prefix_picture(
                st,
                id,
                recipe,
                &mut runs,
                &mut plan,
                k,
                raw.as_deref(),
                source.as_deref(),
            )?;
            // A kept prefix is the turned photo already.
            cut(&whole, (0, 0, full.0, full.1), plan.start())
        }
        (None, None, _) => untouched(plan.start())?,
    };
    let start_took = t.elapsed();
    if let Some(r) = plan.original {
        let make = || {
            let area = glitchrx_core::mask::Area::part(full, r);
            let bytes = untouched(r)?.to_8().into_owned().bytes;
            Ok(glitchrx_core::mask::Original::new(area, bytes))
        };
        let o = st.parts.original(format!("{photo_key} {r:?}"), make)?;
        crate::edit::steps::give_original(&mut runs, &mut plan.spans, &o);
    }
    let from = found.as_ref().map_or(plan.first(), |f| f.piece.after);
    let held = found.as_ref().and_then(|f| f.held.as_ref());
    let mut left = parts::Left::from(found.as_ref());
    // A start that took a while (a raw's part from its sensor) is kept too.
    if found.is_none() && plan.prefix.is_none() && start_took >= left.worth {
        match &start {
            Picture::Eight(r) => left.keep(from, plan.start(), r),
            Picture::Sixteen(r) => left.keep(from, plan.start(), r),
        }
    }
    let done = match start {
        Picture::Eight(r) => part::finish_from(&runs, &plan, from, r, held, full, &mut left),
        Picture::Sixteen(r) => part::finish_from(&runs, &plan, from, r, held, full, &mut left),
    };
    // A render given up on leaves the steps it ran.
    st.parts.put(&photo_key, keys, left);
    let mut done = done?;
    if let Some((p, laid, part)) = &paper {
        use glitchrx_core::paper::Photo;
        let at = (want.0, want.1);
        done = match &done {
            Picture::Eight(r) => {
                Picture::Eight(p.draw_part(laid, *part, Some(Photo { pixels: r, at })))
            }
            Picture::Sixteen(r) => {
                Picture::Sixteen(p.draw_part(laid, *part, Some(Photo { pixels: r, at })))
            }
        };
    }
    let img = shrink_patch(crate::edit::to_rgb8(done)?, max_w, max_h);
    let icc = source.and_then(|s| s.1.clone()).map(Arc::new);
    Ok(Some((img, rect, (size.0 as u32, size.1 as u32), icc)))
}

/// A smushed picture as the zoomed view's source, with the photo's color
/// profile, kept for the next patch (a copy of a large picture takes a
/// moment).
fn smush_source(
    st: &AppState,
    id: &str,
    picture: &glitchrx_core::raster::Picture,
    icc: Option<Vec<u8>>,
) -> Arc<FullSource> {
    let mut kept = st.smush_source.hold();
    if let Some((k, s)) = kept.as_ref()
        && k == id
        && s.1 == icc
    {
        return s.clone();
    }
    let made = Arc::new((picture.clone(), icc));
    *kept = Some((id.to_string(), made.clone()));
    made
}

/// The steps up to `k` on the whole photo at full resolution, kept (see
/// `AppState::prefixes`).
#[allow(clippy::too_many_arguments)]
fn prefix_picture(
    st: &AppState,
    id: i64,
    recipe: &glitchrx_core::Recipe,
    runs: &mut [crate::edit::steps::Run],
    plan: &mut crate::edit::part::Plan,
    k: usize,
    raw: Option<&rx_raw::Sensor>,
    source: Option<&FullSource>,
) -> anyhow::Result<Arc<glitchrx_core::raster::Picture>> {
    use glitchrx_core::raster::Picture;
    // The steps up to k, and the raw's settings and the quarter turns,
    // which shape what they start from. The named masks and pieces are
    // written too, so a change to one these steps use makes it again.
    let mut upto = recipe.upto(k + 1);
    if !crate::edit::steps::uses_lists(&upto) {
        upto.masks.clear();
        upto.pieces.clear();
    }
    crate::edit::frame::keep_turn(recipe, &mut upto);
    let key = format!(
        "{}\n{:?}",
        crate::edit::steps::write(&upto),
        crate::edit::develop::of(recipe).ok()
    );
    if let Some((_, _, p)) = st
        .prefixes
        .hold()
        .iter()
        .find(|(i, k, _)| *i == id && *k == key)
    {
        return Ok(p.clone());
    }
    let whole = match (raw, source) {
        (Some(s), _) => develop_raw(s, Some(recipe), None)?,
        (None, Some(src)) => src.0.clone(),
        (None, None) => anyhow::bail!("nothing to render"),
    };
    // Turned as `render` would (a smush's picture by the turn since).
    let turns = if recipe.smush.is_some() {
        crate::edit::frame::after_smush(recipe)
    } else {
        crate::edit::frame::turns_of(recipe)
    };
    let whole = match whole {
        Picture::Eight(r) if turns != 0 => {
            Picture::Eight(crate::edit::frame::turn_raster(&r, turns))
        }
        Picture::Sixteen(r) if turns != 0 => {
            Picture::Sixteen(crate::edit::frame::turn_raster(&r, turns))
        }
        p => p,
    };
    if plan.prefix_reads_original(runs) {
        let area = glitchrx_core::mask::Area::whole(whole.size().0, whole.size().1);
        let o = glitchrx_core::mask::Original::new(area, whole.to_8().into_owned().bytes);
        crate::edit::steps::give_original(runs, &mut plan.spans, &o);
    }
    let made = Arc::new(match whole {
        Picture::Eight(r) => Picture::Eight(crate::edit::part::prefix(runs, plan, &r)?),
        Picture::Sixteen(r) => Picture::Sixteen(crate::edit::part::prefix(runs, plan, &r)?),
    });
    *st.prefixes.hold() = vec![(id, key, made.clone())];
    Ok(made)
}

/// The edit (or with no recipe, the original) at full resolution, kept for
/// the next patch: rendered once, so panning a zoomed view only cuts and
/// encodes (glitchRx D-42 keeps its full-resolution rasters the same way).
fn full_render(
    st: &AppState,
    id: i64,
    recipe: Option<&glitchrx_core::Recipe>,
) -> anyhow::Result<FullRender> {
    let key = recipe.map(crate::edit::steps::write).unwrap_or_default();
    if let Some(r) = st
        .full_renders
        .hold()
        .iter()
        .find(|r| r.id == id && r.key == key)
    {
        return Ok(r.clone());
    }
    let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
    let source = full_source(st, id, &path, &kind, recipe)?;
    let (pic, icc) = (&source.0, source.1.clone());
    let pic = match recipe {
        Some(r) => crate::edit::run_picture(r, pic, None)?,
        None => pic.clone(),
    };
    let img = crate::edit::to_rgb8(pic)?;
    let made = FullRender {
        id,
        key,
        img: Arc::new(img),
        icc: icc.map(Arc::new),
    };
    // Another photo's go; of this one's, the newest two stay.
    let mut kept = st.full_renders.hold();
    kept.retain(|r| r.id == id);
    if kept.len() >= 2 {
        kept.remove(0);
    }
    kept.push(made.clone());
    Ok(made)
}

/// A picture shrunk to fit `max_w` x `max_h` (at least 16 each), keeping
/// its shape; unchanged if it fits. glitchRx's area average (see
/// `cut_patch`).
fn fit_within(img: image::RgbImage, max_w: u32, max_h: u32) -> image::RgbImage {
    let (w, h) = img.dimensions();
    let (mw, mh) = (max_w.max(16), max_h.max(16));
    if w <= mw && h <= mh {
        return img;
    }
    let (w, h) = glitchrx_core::raster::fit_size(w as usize, h as usize, mw as usize, mh as usize);
    media::shrink_exact(&img, w as u32, h as u32)
}

/// Part of a picture, as fractions of it, cut in whole pixels (at least
/// one) and shrunk to fit `max_w` x `max_h` if larger. Returns the pixel
/// rectangle cut, which the page places the patch by.
fn cut_patch(
    img: &image::RgbImage,
    c: &glitchrx_core::recipe::Crop,
    max_w: u32,
    max_h: u32,
) -> (image::RgbImage, (u32, u32, u32, u32)) {
    let (w, h) = img.dimensions();
    let (x, y, cw, ch) = patch_rect(c, w, h);
    let part = image::imageops::crop_imm(img, x, y, cw, ch).to_image();
    (shrink_patch(part, max_w, max_h), (x, y, cw, ch))
}

/// The pixels a patch covers of a `w` x `h` picture: the crop's edges
/// rounded outward, at least one pixel.
fn patch_rect(c: &glitchrx_core::recipe::Crop, w: u32, h: u32) -> (u32, u32, u32, u32) {
    let span = |a: f64, len: f64, n: u32| {
        let lo = ((a.clamp(0.0, 1.0) * n as f64).floor() as u32).min(n - 1);
        let hi = (((a + len).clamp(0.0, 1.0) * n as f64).ceil() as u32).clamp(lo + 1, n);
        (lo, hi - lo)
    };
    let (x, cw) = span(c.x, c.w, w);
    let (y, ch) = span(c.y, c.h, h);
    (x, y, cw, ch)
}

/// A patch shrunk to fit `max_w` x `max_h` if larger.
fn shrink_patch(part: image::RgbImage, max_w: u32, max_h: u32) -> image::RgbImage {
    let (cw, ch) = part.dimensions();
    let (mw, mh) = (max_w.max(16), max_h.max(16));
    if cw > mw || ch > mh {
        let s = (mw as f64 / cw as f64).min(mh as f64 / ch as f64);
        let (tw, th) = (
            ((cw as f64 * s).round() as u32).max(1),
            ((ch as f64 * s).round() as u32).max(1),
        );
        // glitchRx's area average: every source pixel counts, so nothing
        // aliases, and it is six times quicker than `image`'s Triangle
        // filter (45 against 300 ms for a 20 MP photo at fit), which
        // decided how long a change took to show sharp.
        let r = glitchrx_core::raster::Raster::new(cw as usize, ch as usize, part.into_raw())
            .resize(tw as usize, th as usize);
        image::RgbImage::from_raw(r.width as u32, r.height as u32, r.bytes)
            .expect("a raster's size matches its bytes")
    } else {
        part
    }
}

/// The live preview while settings move: the recipe (not saved) on the
/// photo's preview picture, as a JPEG, with glitchRx's headers for its size
/// and how long it took.
async fn preview(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<PreviewRequest>,
) -> ApiResult<Response> {
    // The original keeps the crop, so it lines up with the edit when
    // comparing (and a zoomed view's patches match).
    let mut dto = req.recipe;
    if req.original {
        dto.steps.clear();
        // Nor what a smush pressed in (0.16.0).
        dto.smush = None;
        dto.groups.clear();
        // A raw's original is the raw as shot, with the edit's own look, so
        // comparing shows only what the edit did.
        dto.develop = dto
            .develop
            .map(|d| crate::edit::develop::as_shot(d.version));
    }
    // Nor the turn: the original stands the same way up as the edit.
    let turned = dto.frame.is_some_and(|f| !f.turns.is_multiple_of(4));
    let recipe = if req.original && dto.crop.is_none() && dto.develop.is_none() && !turned {
        None
    } else {
        Some(with_lens(
            &st,
            id,
            crate::edit::recipe_of(&dto).map_err(|e| bad(format!("{e:#}")))?,
        ))
    };
    if let Some(c) = req.crop {
        return zoom_patch(st, id, recipe, c, req.max_w, req.max_h).await;
    }
    let (max_w, max_h) = (req.max_w, req.max_h);
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    // Held while this waits: the page gone, the render stops (edit::stop).
    let waiter = crate::edit::stop::Waiter::new();
    let stop = waiter.stop();
    let st2 = st.clone();
    let (bytes, w, h, full, ms, has_icc) = tokio::task::spawn_blocking(move || {
        stop.during(|| -> anyhow::Result<_> {
            let t0 = Instant::now();
            let long = photo_long_edge(&st2, id);
            // The photo's own size, upright, for the crop screen's readout.
            // Told from the full preview unless the scan stored it: a
            // smaller one's shape is a few pixels off at full size, and the
            // answer must not change with the stage.
            let most = Tier::Preview.long_edge();
            let stored = stored_size(&st2, id);
            let of = |p: &crate::edit::kept::Start| {
                let (w, h) = p.pic.size();
                full_size((w as u32, h as u32), long, stored)
            };
            // The steps run on a picture sized for the stage, if it said.
            let box_ = max_w.zip(max_h);
            let work = match (box_, stored) {
                (None, _) => most,
                (Some(b), Some(full)) => work_long(recipe.as_ref(), full, b),
                // A raw's is not stored: its preview's shape will do.
                (Some(b), None) => {
                    let whole = edit_preview(&st2, id, recipe.as_ref())?.0;
                    work_long(recipe.as_ref(), of(&whole), b)
                }
            };
            let (pic, icc) = edit_preview_at(&st2, id, recipe.as_ref(), work)?;
            let (mut fw, mut fh) = of(&pic);
            if work < most && !stored.is_some_and(|s| s == (fw, fh) || s == (fh, fw)) {
                (fw, fh) = of(&edit_preview(&st2, id, recipe.as_ref())?.0);
            }
            // As the steps see it: turned (edit::frame).
            let turns = recipe.as_ref().map_or(0, crate::edit::frame::turns_of);
            let full = if turns % 2 == 1 { (fh, fw) } else { (fw, fh) };
            let pic = match &recipe {
                Some(r) => crate::edit::run_picture(r, &pic, long)?,
                None => (*pic.pic).clone(),
            };
            let img = crate::edit::to_rgb8(pic)?;
            // Shrunk to the page's stage, if it said (glitchRx's fast render).
            let img = match (max_w, max_h) {
                (Some(w), Some(h)) => fit_within(img, w, h),
                _ => img,
            };
            let (w, h) = img.dimensions();
            let jpeg = media::encode(&img, icc.as_deref(), Tier::Preview)?;
            Ok((jpeg, w, h, full, t0.elapsed().as_millis(), icc.is_some()))
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
            (header::HeaderName::from_static("x-width"), w.to_string()),
            (header::HeaderName::from_static("x-height"), h.to_string()),
            (
                header::HeaderName::from_static("x-photo-width"),
                full.0.to_string(),
            ),
            (
                header::HeaderName::from_static("x-photo-height"),
                full.1.to_string(),
            ),
            (
                header::HeaderName::from_static("x-render-ms"),
                ms.to_string(),
            ),
            // Whether the photo carries a color profile, for the bottom
            // bar (glitchRx's "ICC").
            (
                header::HeaderName::from_static("x-icc"),
                u8::from(has_icc).to_string(),
            ),
        ],
        bytes,
    )
        .into_response())
}

/// A zoomed view's patch (see `PreviewRequest`): cut from the full
/// resolution render, with `X-Crop` (the pixels cut: x,y,w,h) and the full
/// picture's size, so the page can place it.
async fn zoom_patch(
    st: Shared,
    id: i64,
    recipe: Option<glitchrx_core::Recipe>,
    c: glitchrx_core::recipe::Crop,
    max_w: Option<u32>,
    max_h: Option<u32>,
) -> ApiResult<Response> {
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    // Held while this waits: the page gone, the render stops (edit::stop).
    let waiter = crate::edit::stop::Waiter::new();
    let stop = waiter.stop();
    let st2 = st.clone();
    let (bytes, rect, size, ms, part) = tokio::task::spawn_blocking(move || {
        stop.during(|| -> anyhow::Result<_> {
            let t0 = Instant::now();
            let (mw, mh) = (max_w.unwrap_or(4096), max_h.unwrap_or(4096));
            // An edit already rendered whole (a pan, or the original): cut
            // from it. Otherwise only the part on screen, when the edit
            // allows (`edit::part`), else the whole as before.
            let kept = cached_full(&st2, id, recipe.as_ref());
            if kept.is_none()
                && let Some(r) = &recipe
                && let Some((part, rect, size, icc)) = part_patch(&st2, id, r, &c, mw, mh)?
            {
                let jpeg =
                    media::encode(&part, icc.as_deref().map(|v| v.as_slice()), Tier::Preview)?;
                return Ok((jpeg, rect, size, t0.elapsed().as_millis(), true));
            }
            let full = match kept {
                Some(f) => f,
                None => full_render(&st2, id, recipe.as_ref())?,
            };
            let (part, rect) = cut_patch(&full.img, &c, mw, mh);
            let jpeg = media::encode(
                &part,
                full.icc.as_deref().map(|v| v.as_slice()),
                Tier::Preview,
            )?;
            Ok((
                jpeg,
                rect,
                full.img.dimensions(),
                t0.elapsed().as_millis(),
                false,
            ))
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    let header = |name: &'static str, v: String| (header::HeaderName::from_static(name), v);
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
            header(
                "x-crop",
                format!("{},{},{},{}", rect.0, rect.1, rect.2, rect.3),
            ),
            header("x-canvas-width", size.0.to_string()),
            header("x-canvas-height", size.1.to_string()),
            header("x-render-ms", ms.to_string()),
            // Rendered as the part alone (`edit::part`): quick enough for
            // the page to ask again while a slider moves.
            header("x-render-part", u8::from(part).to_string()),
        ],
        bytes,
    )
        .into_response())
}

#[derive(Deserialize)]
struct HistogramRequest {
    recipe: RecipeDto,
    /// The step whose input is measured, from 0.
    step: usize,
    /// Also the photo's colors as Hue EQ and Neutrals EQ see them (D-67).
    #[serde(default)]
    colors: bool,
    /// Also the photo's zones as the Zone EQ step at `step` sees them.
    #[serde(default)]
    zones: bool,
}

/// The Hue EQ and Neutrals EQ picker (D-67): a spot on the picture as shown (shares of
/// the edit's result), and the step whose input is read.
#[derive(Deserialize)]
struct ColorRequest {
    recipe: RecipeDto,
    step: usize,
    x: f64,
    y: f64,
}

/// Retouch's new spot (0.13.0): where it is, as shares of the photo, and
/// its radius as a share of the long edge; `step` is the Retouch step.
#[derive(Deserialize)]
struct SpotRequest {
    recipe: RecipeDto,
    step: usize,
    x: f64,
    y: f64,
    r: f64,
    /// A brush stroke's points after the first; none for a round spot.
    #[serde(default)]
    path: Vec<(f64, f64)>,
}

/// A source for it, as shares of the photo.
#[derive(Serialize)]
struct SpotSource {
    x: f64,
    y: f64,
}

/// The color reaching a step at a spot, and where it sits on Hue EQ's
/// curves (rx-develop's `Place`).
#[derive(Serialize)]
struct ColorAt {
    rgb: [u8; 3],
    /// 0 to 255 round the hue circle.
    hue: f64,
    /// 0 (black) to 255 (white).
    brightness: f64,
    /// How much the hue curves move it, 0 to 1.
    color: f64,
    /// How much Neutrals EQ's curves tint it, 0 to 1.
    gray: f64,
    /// For a Zone EQ step: where the spot sits across its zones, 0 to
    /// 255 (the map's value there, not the pixel's own).
    #[serde(skip_serializing_if = "Option::is_none")]
    zone: Option<f64>,
}

/// glitchRx's mask view request (its `MaskRequest`): photoRx's preview is
/// one size, so there is no room to give.
#[derive(Deserialize)]
struct MaskRequest {
    recipe: RecipeDto,
    /// Which step's mask, from 0.
    #[serde(default)]
    step: usize,
    /// A group's mask instead (0.16.0): its number in the setlist, from
    /// 1. `step` is then ignored.
    #[serde(default)]
    group: Option<usize>,
    /// The overlay's color; the page passes its own (glitchRx's rubylith).
    #[serde(default = "mask_tint")]
    tint: [u8; 3],
}

#[derive(Deserialize)]
struct CutoutRequest {
    recipe: RecipeDto,
    /// The Collage step, from 0, and its piece, by its number in the setlist.
    step: usize,
    piece: usize,
    /// No larger than on a photo this many pixels on its long edge.
    #[serde(default)]
    long: Option<u32>,
}

fn mask_tint() -> [u8; 3] {
    [204, 36, 29]
}

#[derive(Serialize)]
struct Histogram {
    red: Vec<u32>,
    green: Vec<u32>,
    blue: Vec<u32>,
    luma: Vec<u32>,
    /// With `colors`: how much color sits at each of 128 places round the
    /// hue circle, and how much gray at each of 128 brightnesses, weighted
    /// as Hue EQ and Neutrals EQ weigh them (rx-develop's `spread`), in hundredths of
    /// a pixel.
    #[serde(skip_serializing_if = "Option::is_none")]
    hues: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grays: Option<Vec<u32>>,
    /// With `zones`: how many pixels sit at each of 128 places across
    /// Zone EQ's zones, deep shadow to white.
    #[serde(skip_serializing_if = "Option::is_none")]
    zones: Option<Vec<u32>>,
}

// ---------------------------------------------------------------------------
// Exporting an edit (D-53): glitchRx's export, copied. A download, or Save
// into a folder, at full size, with progress and Cancel. Written over only
// where the file is photoRx's own export, unchanged since (Replace and Save
// over, D-54); never the photo, never any other file.

/// Where download links live (`GET`, no token needed).
const DOWNLOAD_PREFIX: &str = "/api/downloads/";
/// The largest file made in the page (a setlist) that may become a link.
const MAX_STASH: usize = 4 << 20;

/// What the page asks for, in glitchRx's shape (its `ExportRequest`).
#[derive(Deserialize)]
struct EditExport {
    recipe: RecipeDto,
    format: crate::edit::save::Format,
    /// JPEG, lossy WebP and AVIF quality, 1..=100 (default per format).
    #[serde(default)]
    quality: Option<u8>,
    /// WebP: lossless.
    #[serde(default)]
    lossless: bool,
    /// AVIF: 1 (slowest, smallest) to 10 (fastest).
    #[serde(default)]
    speed: Option<u8>,
    /// Save: also write the setlist beside the picture.
    #[serde(default)]
    with_recipe: bool,
    /// Save: the answer to a taken name. Only Keep both is honored.
    #[serde(default)]
    taken: Option<Taken>,
    /// Save: only check the name (204 when free, else the 409 that asks),
    /// rendering nothing, so the page asks before the export starts.
    #[serde(default)]
    check: bool,
    /// Download: the name typed in the sheet (the extension is added).
    #[serde(default)]
    file_name: Option<String>,
    /// The page's id for this export, for its progress and Cancel.
    #[serde(default)]
    job: Option<String>,
    /// Include location (D-87): the photo's GPS goes into a picture
    /// export with its camera info. Off unless the sheet says so.
    #[serde(default)]
    location: bool,
    /// The size a picture prints at, for this file alone.
    #[serde(default)]
    print: Option<Print>,
}

/// The answer to "DSCF0042-edit.tif already exists" (glitchRx's D-93).
#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Taken {
    /// Write over it: only a file photoRx wrote, unchanged (D-54).
    Replace,
    KeepBoth,
}

impl EditExport {
    fn settings(&self) -> Result<glitchrx_core::EncodeSettings, ApiError> {
        if self.quality.is_some_and(|q| !(1..=100).contains(&q)) {
            return Err(bad("quality must be 1 to 100"));
        }
        if self.speed.is_some_and(|q| !(1..=10).contains(&q)) {
            return Err(bad("speed must be 1 to 10"));
        }
        Ok(glitchrx_core::EncodeSettings {
            quality: self.quality,
            lossless: self.lossless,
            speed: self.speed,
        })
    }

    /// Track this export's progress under the page's id, if it gave one.
    fn track(&self, st: &AppState) -> Result<Option<crate::edit::jobs::JobGuard>, ApiError> {
        match self.job.as_deref() {
            None => Ok(None),
            Some(id) if crate::edit::jobs::valid_id(id) => Ok(Some(st.edit_exports.start(id))),
            Some(_) => Err(bad("an export id is letters, digits, - and _")),
        }
    }
}

/// Why a photo's file cannot be read now, in the notice's words.
fn not_connected(st: &AppState) -> String {
    let what = match drives::name_of(&st.library, st.home.as_deref()) {
        Some(drive) => format!("External drive {drive}"),
        None => format!("Library {}", folder_name(&st.library)),
    };
    format!("{what} not found. Ensure your disk is plugged in and mounted.")
}

/// A photo's file in the library and its name, if it is there.
fn photo_file(st: &AppState, id: i64) -> Result<(PathBuf, String, String), ApiError> {
    let row: Option<(String, String, String)> = st
        .db
        .hold()
        .query_row(
            "SELECT path, kind, name FROM photos WHERE id = ?1 AND missing_since IS NULL",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (rel, kind, name) =
        row.ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "no such photo".into()))?;
    if st.presence.why().is_some() && !rel.starts_with('/') {
        return Err(ApiError(StatusCode::SERVICE_UNAVAILABLE, not_connected(st)));
    }
    Ok((st.library.join(rel), kind, name))
}

/// The edit at full size, encoded, carrying the photo's title, caption and
/// keywords where the format can (`xmp.rs`, D-66; notes never go out).
#[allow(clippy::too_many_arguments)]
fn export_bytes(
    st: &AppState,
    id: i64,
    recipe: &glitchrx_core::Recipe,
    format: crate::edit::save::Format,
    settings: &glitchrx_core::EncodeSettings,
    job: Option<&crate::edit::jobs::Job>,
    location: bool,
    print: Option<Print>,
) -> anyhow::Result<Vec<u8>> {
    // A project holds the edit as it is.
    let sized = match print {
        Some(p) if format != crate::edit::save::Format::Phrx => Some(recipe.printed(p)?),
        _ => None,
    };
    let recipe = sized.as_ref().unwrap_or(recipe);
    let bytes = encode_edit(st, id, recipe, format, settings, job, location)?;
    let (described, camera) = {
        let conn = st.db();
        (db::described(&conn, id)?, camera_of(&conn, id)?)
    };
    let bytes = crate::xmp::embed(bytes, format, &described);
    // The camera's fields after the XMP, so in a JPEG the EXIF segment
    // comes first, where readers look (D-87). Location only when asked,
    // read from the photo itself: the index never keeps it.
    let gps = if location {
        let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
        crate::meta::gps(&path, &kind)
    } else {
        None
    };
    Ok(crate::exif_out::embed(bytes, format, &camera, gps.as_ref()))
}

/// A copy of a photo file (JPEG, PNG, TIFF, RAF, CR2 or DNG) without where
/// it was taken: glitchRx's own clearing (its SPEC 8.1), in place, the
/// picture untouched. A file whose metadata cannot be followed is refused
/// rather than sent out with its location possibly in it (D-87).
fn without_location(bytes: &[u8]) -> anyhow::Result<Vec<u8>> {
    glitchrx_core::meta::remove_location(bytes).map_err(|e| {
        anyhow::anyhow!(
            "could not take the location out ({e}); turn on Include location to export it as it is"
        )
    })
}

/// What the header pass read of photo `id`'s camera, for its exports.
fn camera_of(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<crate::meta::Meta> {
    conn.query_row(
        "SELECT taken_at, make, model, lens, iso, aperture, shutter, focal_mm
         FROM photos WHERE id = ?1",
        [id],
        |r| {
            Ok(crate::meta::Meta {
                taken_at: r.get(0)?,
                make: r.get(1)?,
                model: r.get(2)?,
                lens: r.get(3)?,
                iso: r.get(4)?,
                aperture: r.get(5)?,
                shutter: r.get(6)?,
                focal_mm: r.get(7)?,
                ..Default::default()
            })
        },
    )
}

/// The edit at full size, encoded: the photo decoded whole (read only),
/// the steps run with progress, then the encoder. A cancel that lands
/// while encoding (which cannot be stopped) throws the result away.
fn encode_edit(
    st: &AppState,
    id: i64,
    recipe: &glitchrx_core::Recipe,
    format: crate::edit::save::Format,
    settings: &glitchrx_core::EncodeSettings,
    job: Option<&crate::edit::jobs::Job>,
    location: bool,
) -> anyhow::Result<Vec<u8>> {
    let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
    if format == crate::edit::save::Format::Dng {
        let dng = dng_bytes(st, id, &path, &kind, recipe, job)?;
        return if location {
            Ok(dng)
        } else {
            without_location(&dng)
        };
    }
    if format.core().is_none()
        && !media::holds_original(&kind)
        && !crate::edit::phrx::can_hold(&kind)
    {
        anyhow::bail!(
            "a project holds JPEG, PNG, TIFF, RAF, CR2 and DNG photos; save this one as a picture"
        );
    }
    if format.core().is_none() {
        fits_a_project(&path, &kind)?;
    }
    let (pic, icc) = edit_full(st, id, &path, &kind, Some(recipe))?;
    let size = crate::edit::frame::turned_size(pic.size(), crate::edit::frame::turns_of(recipe));
    let picture = crate::edit::render_picture(recipe, &pic, job, 1.0)?;
    drop(pic);
    if let Some(j) = job {
        j.encoding();
    }
    use glitchrx_core::raster::Picture;
    let bytes = match format.core() {
        // TIFF and PNG keep 16 bits from a 16-bit picture; the rest are 8.
        Some(f) => {
            let icc = icc.as_deref();
            let bytes = match &picture {
                Picture::Eight(r) => glitchrx_core::codec::encode_with(r, f, icc, settings)?,
                Picture::Sixteen(r) => glitchrx_core::codec::encode_with(r, f, icc, settings)?,
            };
            // A canvas says how large it prints.
            match recipe.dpi(size.0, size.1) {
                Some(dpi) => glitchrx_core::dpi::set(bytes, f, dpi),
                None => bytes,
            }
        }
        // A project (D-57): the original file (read only, as every library
        // file), the setlist, and the finished picture as its preview.
        // A project's own project (Save over, or a copy) carries the
        // original it holds, under the original's name.
        None => {
            let preview = match &picture {
                Picture::Eight(r) => glitchrx_core::project::preview(r, icc.as_deref())?,
                Picture::Sixteen(r) => glitchrx_core::project::preview(&r.to_8(), icc.as_deref())?,
            };
            let file_name = path.file_name().unwrap_or_default().to_string_lossy();
            // A scanRx frame's original is its positive, named for the
            // frame ("test-5-4.tif").
            let (name, kind, original) = if media::holds_original(&kind) {
                let o = crate::glrx::original(&path)?;
                (
                    o.name.unwrap_or_else(|| file_name.into_owned()),
                    o.kind,
                    o.bytes,
                )
            } else {
                (file_name.into_owned(), kind.as_str(), std::fs::read(&path)?)
            };
            // Include location off (D-87): the original goes in without
            // where it was taken, cleared in place as glitchRx does for its
            // projects, so it still decodes to the same picture.
            let original = if location {
                original
            } else {
                without_location(&original)?
            };
            // A smush's picture goes in with it (0.16.0, edit::smush).
            let mut recipe = recipe.clone();
            let smushed = smushed_png(st, id, &mut recipe)?;
            crate::edit::phrx::Phrx::new(
                crate::edit::steps::write(&recipe),
                &name,
                kind,
                &original,
                Some(preview),
            )?
            .with_smushed(smushed)
            .to_bytes()?
        }
    };
    if job.is_some_and(|j| j.cancelled()) {
        anyhow::bail!("the export was cancelled");
    }
    Ok(bytes)
}

/// Refuse, before any work, a project whose original is larger than a
/// project can carry: glitchRx's cap (1 GB), which photoRx's reader keeps
/// too, so a bigger one would save but never open. A large-format film
/// scan can be over it (a 4x5 at 3200 dpi, about 1.2 GB); it saves as a
/// picture instead.
fn fits_a_project(path: &std::path::Path, kind: &str) -> anyhow::Result<()> {
    let len = if media::holds_original(kind) {
        crate::glrx::original_len(path)?
    } else {
        std::fs::metadata(path)?.len()
    };
    let cap = glitchrx_core::project::MAX_ORIGINAL;
    if len > cap {
        anyhow::bail!(
            "this photo is {:.1} GB, and a project holds originals up to {} GB; \
             save it as a picture (TIFF keeps its 16 bits)",
            len as f64 / f64::from(1u32 << 30),
            cap >> 30
        );
    }
    Ok(())
}

/// A photo as DNG (D-60). A raw nobody has edited is the camera's data
/// rewritten as a raw DNG (a DNG goes out as it is); anything else, the
/// finished edit as a 16-bit linear DNG, in sRGB, carrying the raw's
/// camera metadata when it came from one. A project counts by the
/// original inside it.
fn dng_bytes(
    st: &AppState,
    id: i64,
    path: &std::path::Path,
    kind: &str,
    recipe: &glitchrx_core::Recipe,
    job: Option<&crate::edit::jobs::Job>,
) -> anyhow::Result<Vec<u8>> {
    let software = format!("photoRx {}", env!("CARGO_PKG_VERSION"));
    let file_name = path.file_name().unwrap_or_default().to_string_lossy();
    // The raw behind the photo, its kind and name, if there is one.
    let raw: Option<(&str, Vec<u8>, String)> = if media::is_raw(kind) {
        Some((kind, std::fs::read(path)?, file_name.into_owned()))
    } else if media::holds_original(kind) {
        let o = crate::glrx::original(path)?;
        media::is_raw(o.kind).then(|| (o.kind, o.bytes, o.name.unwrap_or_default()))
    } else {
        None
    };
    if let Some((raw_kind, bytes, name)) = &raw
        && crate::edit::is_untouched(recipe)
    {
        if let Some(j) = job {
            j.encoding();
        }
        return Ok(if *raw_kind == "dng" {
            bytes.clone()
        } else {
            rx_raw::dng::from_raw(bytes, name, &software)?
        });
    }
    let (pic, icc) = edit_full(st, id, path, kind, Some(recipe))?;
    let picture = crate::edit::render_picture(recipe, &pic, job, 1.0)?;
    drop(pic);
    if let Some(j) = job {
        j.encoding();
    }
    use glitchrx_core::raster::Picture;
    let (width, height) = picture.size();
    let mut samples: Vec<u16> = match picture {
        Picture::Eight(r) => r.bytes.iter().map(|v| *v as u16 * 257).collect(),
        Picture::Sixteen(r) => r.bytes,
    };
    // A linear DNG says sRGB: a photo in another color space is converted.
    if let Some(icc) = icc {
        to_srgb16(&mut samples, &icc)?;
    }
    let p = rx_raw::Picture {
        width,
        height,
        samples,
    };
    let bytes = rx_raw::dng::linear(&p, raw.as_ref().map(|r| r.1.as_slice()), &software)?;
    if job.is_some_and(|j| j.cancelled()) {
        anyhow::bail!("the export was cancelled");
    }
    Ok(bytes)
}

/// 16-bit RGB samples in the color space of an ICC profile, converted to
/// sRGB in place (colors outside sRGB are clipped to its edge).
fn to_srgb16(samples: &mut [u16], icc: &[u8]) -> anyhow::Result<()> {
    let from = moxcms::ColorProfile::new_from_slice(icc)
        .map_err(|e| anyhow::anyhow!("the photo's color profile: {e}"))?;
    let to = moxcms::ColorProfile::new_srgb();
    let t = from
        .create_transform_16bit(
            moxcms::Layout::Rgb,
            &to,
            moxcms::Layout::Rgb,
            moxcms::TransformOptions::default(),
        )
        .map_err(|e| anyhow::anyhow!("the photo's color profile: {e}"))?;
    let input = samples.to_vec();
    t.transform(&input, samples)
        .map_err(|e| anyhow::anyhow!("converting to sRGB: {e}"))
}

/// `Content-Disposition` for a download named `name`. RFC 6266: an ASCII
/// fallback plus the exact UTF-8 name. (glitchRx's `attachment`.)
fn attachment(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!(
        "attachment; filename=\"{ascii}\"; filename*=UTF-8''{}",
        percent_encode(name)
    )
}

fn percent_encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

#[derive(Serialize, Clone)]
struct Link {
    /// Fetch this (a plain GET) to download the file.
    url: String,
    name: String,
}

#[derive(Deserialize)]
struct SaveDownload {
    /// The link's url, as the page has it (`/api/downloads/ID/NAME`).
    url: String,
}

#[derive(Serialize)]
struct SavedFile {
    path: String,
    dir: String,
    name: String,
}

/// The desktop app's download (D-74): the file behind a link, saved into
/// the Downloads folder setting under a free name (`-2`, `-3`). Only when
/// run by the desktop app: a browser saves its own downloads.
async fn save_download(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<SaveDownload>,
) -> ApiResult<Json<SavedFile>> {
    if !from_app(&st, &headers) {
        return Err(not_found());
    }
    let id = req
        .url
        .strip_prefix(DOWNLOAD_PREFIX)
        .and_then(|rest| rest.split('/').next())
        .ok_or_else(|| bad("not a download link"))?;
    let file = st
        .downloads
        .get(id)
        .ok_or_else(|| bad("the download has expired; export it again"))?;
    let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
    let dir = downloads_dir(&st, &settings);
    let st2 = st.clone();
    let path = tokio::task::spawn_blocking(move || -> anyhow::Result<PathBuf> {
        // The system's folder may not exist yet; a chosen one must.
        if settings.downloads_dir.is_none() {
            std::fs::create_dir_all(&dir)?;
        }
        // Two saves at once could pick the same free name: the loser of
        // the race (AlreadyExists) tries the next.
        loop {
            let path = crate::edit::save::free_name(&dir, &file.name, false);
            match crate::edit::save::write_new(&path, &file.bytes) {
                Ok(()) => break Ok(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => break Err(anyhow::anyhow!("cannot save into {}: {e}", dir.display())),
            }
        }
    })
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))??;
    {
        let mut saved = st2.saved.hold();
        saved.push(path.clone());
        let over = saved.len().saturating_sub(64);
        saved.drain(..over);
    }
    Ok(Json(SavedFile {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        dir: path
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: path.to_string_lossy().into_owned(),
    }))
}

#[derive(Deserialize)]
struct Reveal {
    path: String,
}

/// Show in folder (D-74): open the file manager on a file the desktop app
/// just saved, with the file selected where the file manager can (the
/// freedesktop `FileManager1.ShowItems` call, which Dolphin, Nautilus and
/// Nemo answer), else the folder itself. Only paths saved this session.
async fn reveal(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<Reveal>,
) -> ApiResult<axum::http::StatusCode> {
    if !from_app(&st, &headers) {
        return Err(not_found());
    }
    let path = PathBuf::from(&req.path);
    if !st.saved.hold().contains(&path) {
        return Err(bad("only a file photoRx just saved"));
    }
    tokio::task::spawn_blocking(move || {
        use std::process::{Command, Stdio};
        // On a Mac, Finder shows the file selected in its folder (`open
        // -R`); macOS has neither D-Bus nor xdg-open. As glitchRx's.
        if cfg!(target_os = "macos") {
            let _ = Command::new("open")
                .arg("-R")
                .arg(&path)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            return;
        }
        let uri = format!("file://{}", percent_encode_path(&path));
        let shown = Command::new("dbus-send")
            .args([
                "--session",
                "--dest=org.freedesktop.FileManager1",
                "--type=method_call",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
                &format!("array:string:{uri}"),
                "string:",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !shown && let Some(dir) = path.parent() {
            let _ = Command::new("xdg-open")
                .arg(dir)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    })
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// A path as a `file://` URI's path: each byte outside the unreserved set
/// and `/` written as `%XX`.
fn percent_encode_path(p: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::new();
    for &b in p.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Hold a finished file behind a download link.
fn link_to(st: &AppState, name: String, mime: String, bytes: Vec<u8>) -> Link {
    let id = st.downloads.put(name.clone(), mime, bytes);
    Link {
        url: format!("{DOWNLOAD_PREFIX}{id}/{}", percent_encode(&name)),
        name,
    }
}

/// Remember the name an edit was exported under, for the next export.
fn remember_name(st: &AppState, id: i64, file: &str) {
    let stem = std::path::Path::new(file)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    st.edit_names.hold().insert(id, stem);
}

/// The edited photo at full size, held behind a download link.
async fn export_edit(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<EditExport>,
) -> ApiResult<Json<Link>> {
    let recipe = recipe_for(&st, id, &req.recipe)?;
    let settings = req.settings()?;
    let (_, _, photo) = photo_file(&st, id)?;
    let ext = req.format.extension();
    let conversion = crate::edit::save::is_conversion(req.format, &recipe);
    let name = match &req.file_name {
        Some(n) => crate::edit::save::file_name(n, ext).map_err(|e| bad(e.to_string()))?,
        None if conversion => crate::edit::save::conversion_name(&photo, ext),
        None => crate::edit::save::export_name(&photo, ext),
    };
    let job = req.track(&st)?;
    let st2 = st.clone();
    let format = req.format;
    let location = req.location;
    let print = req.print;
    tokio::task::spawn_blocking(move || -> Result<Json<Link>, ApiError> {
        let bytes = export_bytes(
            &st2,
            id,
            &recipe,
            format,
            &settings,
            job.as_deref(),
            location,
            print,
        )
        .map_err(|e| bad(format!("{e:#}")))?;
        // A conversion's name is not an edit's, so the next edit's export
        // is not offered it.
        if !conversion {
            remember_name(&st2, id, &name);
        }
        Ok(Json(link_to(&st2, name, format.mime().to_string(), bytes)))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
}

/// How far an export has got. Not found: not started yet, or ended.
async fn edit_export_progress(
    State(st): State<Shared>,
    Path(job): Path<String>,
) -> ApiResult<Json<crate::edit::jobs::Progress>> {
    st.edit_exports.progress(&job).map(Json).ok_or_else(|| {
        ApiError(
            StatusCode::NOT_FOUND,
            "no export under way by that id".into(),
        )
    })
}

/// Stop an export: nothing it would have written is written.
async fn cancel_edit_export(
    State(st): State<Shared>,
    Path(job): Path<String>,
) -> ApiResult<StatusCode> {
    if !crate::edit::jobs::valid_id(&job) {
        return Err(bad("an export id is letters, digits, - and _"));
    }
    st.edit_exports.cancel(&job);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct StashQuery {
    name: String,
}

/// A small file made in the page (a setlist) gets a download link too.
async fn stash_download(
    State(st): State<Shared>,
    Query(q): Query<StashQuery>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> ApiResult<Json<Link>> {
    if body.len() > MAX_STASH {
        return Err(bad("too large for a download link"));
    }
    let clean = crate::edit::save::sanitize_name(&q.name);
    if clean.is_empty() || clean.starts_with('.') || clean != q.name.trim() {
        return Err(bad("a file name, without folders, not starting with a dot"));
    }
    let mime = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    Ok(Json(link_to(&st, clean, mime, body.to_vec())))
}

/// Fetch a download link. Needs no token: the id is the secret.
async fn fetch_download(
    State(st): State<Shared>,
    Path((id, _name)): Path<(String, String)>,
) -> ApiResult<Response> {
    let Some(file) = st.downloads.get(&id) else {
        return Err(ApiError(
            StatusCode::NOT_FOUND,
            "this download link has expired; export again".into(),
        ));
    };
    Ok((
        [
            (header::CONTENT_TYPE, file.mime),
            (header::CONTENT_DISPOSITION, attachment(&file.name)),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        file.bytes.as_ref().clone(),
    )
        .into_response())
}

/// The folder a save goes into: one chosen in the folder picker (or the
/// desktop app's dialog), or the export folder in Settings. Never photoRx's
/// data folder.
fn save_folder(
    st: &AppState,
    headers: &HeaderMap,
    folder: Option<&str>,
) -> Result<PathBuf, ApiError> {
    let dir = match folder {
        Some(rel) => chosen_folder(st, headers, rel)?,
        None => {
            let settings = crate::settings::load(&st.db(), &st.config.get(), &st.view)?;
            let d = export_dir(st, &settings);
            if settings.export_dir.is_none() {
                std::fs::create_dir_all(&d).map_err(|e| anyhow::anyhow!("{}: {e}", d.display()))?;
            }
            export_folder_there(&d)?
        }
    };
    writable_target(st, &dir)?;
    Ok(dir)
}

/// A path as the page shows it: `~/...` under home, else in full.
fn shown_path(st: &AppState, p: &std::path::Path) -> String {
    match st.home.as_deref() {
        Some(h) if p.starts_with(h) => format!("~/{}", browse::relative(h, p)),
        _ => p.to_string_lossy().into_owned(),
    }
}

/// The 409 that asks what to do about a taken name (glitchRx's D-93):
/// `X-Taken` marks it as a question, and the body names the file in the way
/// and whether Replace may be offered: only over a file photoRx wrote and
/// that is unchanged since (D-54).
fn taken_answer(st: &AppState, clash: &Clash) -> Response {
    let name = clash
        .file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let body = serde_json::json!({
        "error": format!("{} already exists", shown_path(st, &clash.file)),
        "file": name,
        "replaceable": clash.replaceable,
    });
    let mut res = (StatusCode::CONFLICT, Json(body)).into_response();
    res.headers_mut()
        .insert("x-taken", HeaderValue::from_static("1"));
    res
}

/// A save's name, taken: the file in the way, and whether Replace may be
/// offered for it.
struct Clash {
    file: PathBuf,
    replaceable: bool,
}

/// What photoRx wrote at `path`, if it did and the file is unchanged
/// since (the same size and modified time): the only files it may ever
/// write over (D-54).
fn ours(st: &AppState, path: &std::path::Path) -> Option<db::Written> {
    let w = db::written(&st.db(), &path.to_string_lossy()).ok()??;
    let (size, mtime) = crate::edit::save::stamp(path).ok()?;
    (w.size == size && w.mtime_ns == mtime).then_some(w)
}

/// Whether saving to `out` (with its setlist beside it) meets a file, and
/// whether every file in the way is photoRx's own, unchanged.
fn clash_at(st: &AppState, out: &std::path::Path, with_setlist: bool) -> Option<Clash> {
    use crate::edit::save;
    let file = save::clash(out, with_setlist)?;
    let free_or_ours =
        |p: &std::path::Path| std::fs::symlink_metadata(p).is_err() || ours(st, p).is_some();
    let replaceable =
        free_or_ours(out) && (!with_setlist || free_or_ours(&save::setlist_beside(out)));
    Some(Clash { file, replaceable })
}

#[derive(Deserialize)]
struct SaveToRequest {
    #[serde(flatten)]
    export: EditExport,
    /// Relative to home; none for the export folder in Settings.
    #[serde(default)]
    folder: Option<String>,
    /// The file name; the format's extension is added unless it is there.
    name: String,
}

#[derive(Serialize)]
struct Saved {
    /// The files written, as the page shows them.
    saved: Vec<String>,
}

/// How a picture was encoded, kept with its record for Save over.
#[derive(Serialize, Deserialize, Default)]
struct EncodeRecord {
    #[serde(default)]
    quality: Option<u8>,
    #[serde(default)]
    lossless: bool,
    #[serde(default)]
    speed: Option<u8>,
    /// Saved with its location or without (D-87). None: a record from
    /// before the switch, or a project photoRx did not write.
    #[serde(default)]
    location: Option<bool>,
    /// The size it was made to print at, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    print: Option<Print>,
}

/// Why a save was not written: a name taken since it was checked (asked
/// about again), or a failure.
enum Refused {
    Taken(Clash),
    Failed(ApiError),
}

/// Write a save: the picture, and the setlist beside it when one is given;
/// over the files there only when `replace` (and then only over files
/// photoRx wrote, unchanged, checked again here). Records what it wrote.
#[allow(clippy::too_many_arguments)]
fn write_save(
    st: &AppState,
    id: i64,
    out: &std::path::Path,
    bytes: &[u8],
    setlist: Option<&str>,
    replace: bool,
    format: crate::edit::save::Format,
    encode: &EncodeRecord,
) -> Result<Vec<PathBuf>, Refused> {
    use crate::edit::save;
    let beside = save::setlist_beside(out);
    let mut files: Vec<(PathBuf, &[u8], &str)> = vec![(out.to_path_buf(), bytes, format.name())];
    if let Some(t) = setlist {
        files.push((beside, t.as_bytes(), "setlist"));
    }
    let taken = |e: &std::io::Error| e.kind() == std::io::ErrorKind::AlreadyExists;
    let mut written = Vec::new();
    for (path, data, kind) in files {
        let exists = std::fs::symlink_metadata(&path).is_ok();
        let result = if exists && replace {
            if ours(st, &path).is_none() {
                // Changed (or not ours) since the name was checked: ask again.
                return Err(Refused::Taken(Clash {
                    file: path,
                    replaceable: false,
                }));
            }
            save::replace(&path, data)
        } else {
            save::write_new(&path, data)
        };
        match result {
            Ok(()) => {}
            Err(e) if taken(&e) => {
                let clash = clash_at(st, out, setlist.is_some()).unwrap_or(Clash {
                    file: path,
                    replaceable: false,
                });
                return Err(Refused::Taken(clash));
            }
            Err(e) => {
                return Err(Refused::Failed(bad(format!(
                    "cannot write {}: {e}",
                    shown_path(st, &path)
                ))));
            }
        }
        let (size, mtime_ns) = save::stamp(&path).unwrap_or((-1, -1));
        let record = db::Written {
            path: path.to_string_lossy().into_owned(),
            photo_id: id,
            kind: kind.to_string(),
            settings: (kind != "setlist")
                .then(|| serde_json::to_string(encode).unwrap_or_default()),
            with_setlist: kind != "setlist" && setlist.is_some(),
            size,
            mtime_ns,
            saved_at: now_secs(),
        };
        let row = path.strip_prefix(&st.library).unwrap_or(&path);
        let recorded = {
            let conn = st.db();
            db::record_written(&conn, &record)
                .and_then(|()| db::project_written(&conn, &row.to_string_lossy(), id))
        };
        if let Err(e) = recorded {
            return Err(Refused::Failed(ApiError(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("saved, but not recorded: {e}"),
            )));
        }
        tracing::info!(
            photo = id,
            kind,
            bytes = data.len(),
            "saved {}",
            path.display()
        );
        written.push(path);
    }
    Ok(written)
}

/// Seconds since 1970, for records.
fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Save the edited photo into a folder, with the name chosen in the sheet,
/// and the setlist beside it if asked. A taken name is asked about (Keep
/// both, Cancel, and Replace where the file is photoRx's own export,
/// unchanged, D-54); a file that appears while the export renders is asked
/// about again.
async fn save_edit_to(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(req): Json<SaveToRequest>,
) -> ApiResult<Response> {
    use crate::edit::save;
    let export = req.export;
    let recipe = recipe_for(&st, id, &export.recipe)?;
    let settings = export.settings()?;
    let dir = save_folder(&st, &headers, req.folder.as_deref())?;
    let name =
        save::file_name(&req.name, export.format.extension()).map_err(|e| bad(e.to_string()))?;
    let with_setlist = export.with_recipe;
    // Checked before the long render.
    let (path, _, _) = photo_file(&st, id)?;
    let mut out = dir.join(&name);
    let mut replace = false;
    if let Some(c) = clash_at(&st, &out, with_setlist) {
        match export.taken {
            Some(Taken::KeepBoth) => out = save::free_name(&dir, &name, with_setlist),
            Some(Taken::Replace) if c.replaceable => replace = true,
            _ => return Ok(taken_answer(&st, &c)),
        }
    }
    // Never the photo itself, whatever the records say.
    if out.canonicalize().ok() == path.canonicalize().ok() {
        return Err(bad("that is the photo itself; choose another name"));
    }
    if export.check {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let job = export.track(&st)?;
    let st2 = st.clone();
    let format = export.format;
    let (location, print) = (export.location, export.print);
    let encode = EncodeRecord {
        quality: export.quality,
        lossless: export.lossless,
        speed: export.speed,
        location: Some(export.location),
        print: export.print,
    };
    tokio::task::spawn_blocking(move || -> Result<Response, ApiError> {
        let bytes = export_bytes(
            &st2,
            id,
            &recipe,
            format,
            &settings,
            job.as_deref(),
            location,
            print,
        )
        .map_err(|e| bad(format!("{e:#}")))?;
        let setlist = with_setlist.then(|| crate::edit::steps::write(&recipe));
        match write_save(
            &st2,
            id,
            &out,
            &bytes,
            setlist.as_deref(),
            replace,
            format,
            &encode,
        ) {
            Ok(paths) => {
                if !crate::edit::save::is_conversion(format, &recipe) {
                    remember_name(
                        &st2,
                        id,
                        &out.file_name().unwrap_or_default().to_string_lossy(),
                    );
                }
                Ok(Json(Saved {
                    saved: paths.iter().map(|p| shown_path(&st2, p)).collect(),
                })
                .into_response())
            }
            Err(Refused::Taken(c)) => Ok(taken_answer(&st2, &c)),
            Err(Refused::Failed(e)) => Err(e),
        }
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
}

/// Where a photo's edit was last saved, for Save over (glitchRx's D-96).
#[derive(Serialize)]
struct LastSave {
    /// The file's name, as on disk.
    file: String,
    /// Its folder, as shown.
    folder: String,
    format: String,
    project: bool,
}

/// The newest file saved from this photo's edit that is still there,
/// unchanged: what Save over writes over.
fn last_save_of(st: &AppState, id: i64) -> Option<db::Written> {
    let list = db::written_for(&st.db(), id).ok()?;
    let last = list
        .into_iter()
        .find(|w| ours(st, std::path::Path::new(&w.path)).is_some());
    // A photoRx project photoRx wrote, unchanged since, can be saved over
    // itself (glitchRx's "Save over NAME.glrx"; D-54 still holds).
    last.or_else(|| {
        if db::is_dupe(&st.db(), id).unwrap_or(true) {
            return None; // that file is the other's
        }
        let (path, kind, _) = photo_file(st, id).ok()?;
        (kind == "phrx").then(|| ours(st, &path))?
    })
}

async fn last_save(
    State(st): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Option<LastSave>>> {
    let st2 = st.clone();
    let last = tokio::task::spawn_blocking(move || last_save_of(&st2, id))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(last.map(|w| {
        let p = std::path::Path::new(&w.path);
        LastSave {
            file: p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            folder: p.parent().map(|d| shown_path(&st, d)).unwrap_or_default(),
            project: w.kind == "phrx",
            format: w.kind,
        }
    })))
}

#[derive(Deserialize)]
struct SaveOverRequest {
    recipe: RecipeDto,
    #[serde(default)]
    job: Option<String>,
    /// Include location as the sheet has it now (D-87).
    #[serde(default)]
    location: Option<bool>,
}

/// Save over the file this photo's edit was last saved to (glitchRx's
/// D-96): the same file, format and settings, with the current steps, and
/// its setlist beside it again if it was saved with one. Only while that
/// file is unchanged since photoRx wrote it (D-54).
async fn save_over(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<SaveOverRequest>,
) -> ApiResult<Json<Saved>> {
    let recipe = recipe_for(&st, id, &req.recipe)?;
    let last = last_save_of(&st, id)
        .ok_or_else(|| bad("nothing to save over: the last export is gone or was changed"))?;
    let format: crate::edit::save::Format =
        serde_json::from_value(serde_json::Value::String(last.kind.clone()))
            .map_err(|_| bad("the last export's format is unknown"))?;
    let encode: EncodeRecord = last
        .settings
        .as_deref()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default();
    let export = EditExport {
        recipe: req.recipe,
        format,
        quality: encode.quality,
        lossless: encode.lossless,
        speed: encode.speed,
        with_recipe: last.with_setlist,
        taken: None,
        check: false,
        file_name: None,
        job: req.job,
        // The sheet's Include location, as for every export (the page
        // always sends it); a client that does not, the last save's
        // choice; else off, the default everywhere (D-87).
        location: req.location.or(encode.location).unwrap_or(false),
        print: encode.print,
    };
    let settings = export.settings()?;
    let job = export.track(&st)?;
    let (location, print) = (export.location, export.print);
    let encode = EncodeRecord {
        location: Some(location),
        ..encode
    };
    photo_file(&st, id)?;
    let out = PathBuf::from(&last.path);
    let st2 = st.clone();
    tokio::task::spawn_blocking(move || -> Result<Json<Saved>, ApiError> {
        let bytes = export_bytes(
            &st2,
            id,
            &recipe,
            format,
            &settings,
            job.as_deref(),
            location,
            print,
        )
        .map_err(|e| bad(format!("{e:#}")))?;
        let setlist = last
            .with_setlist
            .then(|| crate::edit::steps::write(&recipe));
        match write_save(
            &st2,
            id,
            &out,
            &bytes,
            setlist.as_deref(),
            true,
            format,
            &encode,
        ) {
            Ok(paths) => Ok(Json(Saved {
                saved: paths.iter().map(|p| shown_path(&st2, p)).collect(),
            })),
            Err(Refused::Taken(c)) => Err(bad(format!(
                "{} was changed since it was saved; export it again instead",
                shown_path(&st2, &c.file)
            ))),
            Err(Refused::Failed(e)) => Err(e),
        }
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
}

#[derive(Deserialize)]
struct SuggestRequest {
    /// Relative to home; none for the export folder in Settings.
    #[serde(default)]
    folder: Option<String>,
    format: crate::edit::save::Format,
    /// The edit as it stands: a photo left as it is, as a DNG, is a
    /// conversion and suggests its own name (`is_conversion`).
    #[serde(default)]
    recipe: Option<RecipeDto>,
}

#[derive(Serialize)]
struct Suggested {
    /// The name to suggest, without the extension.
    name: String,
    /// Whether AVIF can carry the photo's color profile (glitchRx's
    /// `avif_keeps_profile`): the sheet warns when it cannot.
    avif_keeps_profile: bool,
}

/// The name Export suggests (glitchRx's D-93): the one the edit was last
/// exported under, or `NAME-edit`. Never the photo's own file: where that
/// is the name in the folder, the next free `-N` instead.
async fn suggest_name(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(req): Json<SuggestRequest>,
) -> ApiResult<Json<Suggested>> {
    use crate::edit::save;
    let (path, _, photo) = photo_file(&st, id)?;
    let ext = req.format.extension();
    let conversion = match &req.recipe {
        Some(dto) => save::is_conversion(req.format, &recipe_for(&st, id, dto)?),
        None => false,
    };
    let last = st.edit_names.hold().get(&id).cloned();
    let name = match last {
        _ if conversion => save::conversion_name(&photo, ext),
        Some(stem) => format!("{stem}.{ext}"),
        None => save::export_name(&photo, ext),
    };
    let dir = save_folder(&st, &headers, req.folder.as_deref()).ok();
    let own = |d: &std::path::Path| d.join(&name).canonicalize().ok() == path.canonicalize().ok();
    let name = match &dir {
        Some(d) if own(d) => save::free_name(d, &name, false)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(name),
        _ => name,
    };
    let stem = std::path::Path::new(&name)
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // The cached preview carries the photo's profile (thumbs keep it).
    let st2 = st.clone();
    let avif_keeps_profile = tokio::task::spawn_blocking(move || {
        preview_base(&st2, id)
            .map(|(_, icc)| glitchrx_core::avif::keeps_profile(icc.as_deref()))
            .unwrap_or(true)
    })
    .await
    .unwrap_or(true);
    Ok(Json(Suggested {
        name: stem,
        avif_keeps_profile,
    }))
}

/// A recipe as a setlist (glitchRx's TOML), checked as a save is.
async fn recipe_to_toml(Json(dto): Json<RecipeDto>) -> ApiResult<Response> {
    let text = crate::edit::setlist_of(&dto).map_err(|e| bad(format!("{e:#}")))?;
    Ok(([(header::CONTENT_TYPE, "application/toml")], text).into_response())
}

/// A setlist file read back as the page's recipe. Only edit mode's tools
/// load: a glitchRx setlist with glitch steps is refused, named.
async fn recipe_from_toml(body: String) -> ApiResult<Json<RecipeDto>> {
    let dto = crate::edit::dto_of(&body).map_err(|e| bad(format!("not a setlist: {e:#}")))?;
    crate::edit::recipe_of(&dto).map_err(|e| bad(format!("{e:#}")))?;
    Ok(Json(dto))
}

// The user's own looks (edit::looks).

impl From<LookError> for ApiError {
    fn from(e: LookError) -> ApiError {
        let code = match &e {
            LookError::Bad(_) => StatusCode::BAD_REQUEST,
            LookError::NotFound(_) => StatusCode::NOT_FOUND,
            LookError::Exists(_) => StatusCode::CONFLICT,
            LookError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError(code, e.to_string())
    }
}

async fn list_looks(State(st): State<Shared>) -> ApiResult<Json<Vec<Look>>> {
    Ok(Json(looks::list(&looks::dir(&st.data))?))
}

#[derive(Deserialize)]
struct SaveLook {
    #[serde(flatten)]
    look: Look,
    /// Replace the one of the same name (after the user said so).
    #[serde(default)]
    replace: bool,
}

/// Save a look: as saved, or 409 if the name is taken and `replace` was not
/// given.
async fn save_look(
    State(st): State<Shared>,
    Path(name): Path<String>,
    Json(req): Json<SaveLook>,
) -> ApiResult<Json<Look>> {
    let dir = looks::dir(&st.data);
    Ok(Json(looks::put(&dir, &name, &req.look, req.replace)?))
}

async fn delete_look(State(st): State<Shared>, Path(name): Path<String>) -> ApiResult<StatusCode> {
    looks::delete(&looks::dir(&st.data), &name)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The picture as it reaches a step, as histograms (levels and curves).
async fn histogram(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<HistogramRequest>,
) -> ApiResult<Json<Histogram>> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    let st2 = st.clone();
    let ([red, green, blue, luma], colors, zones) =
        tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
            let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
            let input =
                crate::edit::step_input(&recipe, req.step, &pic, photo_long_edge(&st2, id))?;
            let colors = req.colors.then(|| {
                let (hues, grays) = rx_develop::spread(input.as_raw(), 128);
                let whole = |v: Vec<f64>| v.into_iter().map(|c| (c * 100.0) as u32).collect();
                (whole(hues), whole(grays))
            });
            let zones = if req.zones {
                let (_, _, map) =
                    crate::edit::zone_map(&recipe, req.step, &pic, photo_long_edge(&st2, id))?;
                Some(crate::edit::zone_spread(&map, 128))
            } else {
                None
            };
            Ok((crate::edit::histogram_of(&input), colors, zones))
        })
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| bad(format!("{e:#}")))?;
    let (hues, grays) = colors.unzip();
    Ok(Json(Histogram {
        red,
        green,
        blue,
        luma,
        hues,
        grays,
        zones,
    }))
}

/// Retouch: a source for a new spot, picked on the picture as it reaches
/// the step (rx-develop's `find_source`), at the preview's size.
async fn spot_source(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<SpotRequest>,
) -> ApiResult<Json<SpotSource>> {
    let ok = |v: f64| v.is_finite() && (0.0..=1.0).contains(&v);
    if !(ok(req.x) && ok(req.y) && req.r > 0.0 && req.r <= rx_develop::MAX_SPOT_RADIUS) {
        return Err(bad("the spot is outside the photo"));
    }
    let on = |v: f64| v.is_finite() && (-1.0..=2.0).contains(&v);
    if req.path.len() >= rx_develop::MAX_STROKE_POINTS
        || !req.path.iter().all(|&(x, y)| on(x) && on(y))
    {
        return Err(bad("the stroke is too long, or outside the photo"));
    }
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    let st2 = st.clone();
    let (x, y) = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
        let input = crate::edit::step_input(&recipe, req.step, &pic, photo_long_edge(&st2, id))?;
        let (w, h) = (input.width() as usize, input.height() as usize);
        if !req.path.is_empty() {
            let points: Vec<_> = std::iter::once((req.x, req.y)).chain(req.path).collect();
            return Ok(rx_develop::find_stroke_source(
                input.as_raw(),
                w,
                h,
                &points,
                req.r,
            ));
        }
        Ok(rx_develop::find_source(
            input.as_raw(),
            w,
            h,
            req.x,
            req.y,
            req.r,
        ))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    let round = |v: f64| (v * 1e4).round() / 1e4;
    Ok(Json(SpotSource {
        x: round(x),
        y: round(y),
    }))
}

/// The Hue EQ and Neutrals EQ picker (D-67): the color reaching a step at a spot on the
/// picture as shown, read from the preview, and where it sits on the
/// step's curves.
async fn color_at(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<ColorRequest>,
) -> ApiResult<Json<ColorAt>> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    let st2 = st.clone();
    let (rgb, zone) = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
        let long = photo_long_edge(&st2, id);
        let spot = (req.x, req.y);
        let rgb = crate::edit::color_at(&recipe, req.step, &pic, long, spot)?;
        let zone = match recipe.steps.get(req.step) {
            Some(s) if crate::edit::has_zones(&s.effect) => {
                Some(crate::edit::zone_at(&recipe, req.step, &pic, long, spot)?)
            }
            _ => None,
        };
        Ok((rgb, zone))
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    let p = rx_develop::place(rgb);
    Ok(Json(ColorAt {
        rgb,
        hue: p.hue,
        brightness: p.brightness,
        color: p.color,
        gray: p.gray,
        zone,
    }))
}

#[derive(Deserialize)]
struct SmushRequest {
    recipe: RecipeDto,
    /// Smush through this many of the steps (from the top), from 1.
    through: usize,
}

#[derive(Serialize)]
struct Smushed {
    /// The picture's fingerprint, for the page's smush.
    picture: String,
    /// Its PNG's size: what a project saved with it grows by.
    bytes: usize,
}

/// Smush (0.16.0, edit::smush): the steps through `through` rendered at
/// full size, as an export, into the picture the steps below then start
/// from. The page keeps the steps and the fingerprint; the server holds
/// the picture. A smush already there is where these steps start.
async fn smush(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<SmushRequest>,
) -> ApiResult<Json<Smushed>> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    // The steps the page shows: not the frame's or the raw settings',
    // which photoRx keeps after them.
    let shown = recipe
        .steps
        .iter()
        .take_while(|s| {
            !crate::edit::frame::is_frame(&s.effect) && !crate::edit::develop::is_develop(&s.effect)
        })
        .count();
    if req.through == 0 || req.through > shown {
        return Err(bad(format!(
            "cannot smush through step {} of {shown}",
            req.through
        )));
    }
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let st2 = st.clone();
    let made = tokio::task::spawn_blocking(move || -> anyhow::Result<Smushed> {
        let (picture, png) = smush_picture(&st2, id, &recipe, req.through)?;
        Ok(Smushed {
            picture,
            bytes: png.len(),
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok(Json(made))
}

/// Whether the server holds a smushed picture (204) or not (404): the
/// editor asks on opening a smushed edit, and makes it again when it is
/// gone (a restart), as glitchRx does, so the steps below stay fast.
async fn smush_held(Path(picture): Path<String>) -> StatusCode {
    if crate::edit::smush::STORE.get(&picture).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

/// The picture a smush through step `through` of `recipe` makes, held
/// (edit::smush): its fingerprint and its PNG. The steps through it on
/// the canvas at full size, with the raw settings, which shape the
/// picture they start from, but without the frame and the crop of the
/// result, which come after them.
fn smush_picture(
    st: &AppState,
    id: i64,
    recipe: &glitchrx_core::Recipe,
    through: usize,
) -> anyhow::Result<(String, Arc<Vec<u8>>)> {
    use crate::edit::smush::STORE;
    let (path, kind, _) = photo_file(st, id).map_err(|e| anyhow::anyhow!(e.1))?;
    let (pic, _) = edit_full(st, id, &path, &kind, Some(recipe))?;
    let size = crate::edit::frame::turned_size(pic.size(), crate::edit::frame::turns_of(recipe));
    let top = crate::edit::smush::top_through(recipe, through, size)?;
    let picture = crate::edit::render_picture(&top, &pic, None, 1.0)?;
    drop(pic);
    let png = Arc::new(glitchrx_core::smush::encode(&picture)?);
    Ok((STORE.hold(Arc::new(picture), Some(png.clone())), png))
}

/// A smushed edit's picture as a PNG for a project: held, or made again
/// from its kept steps (the setlist then names the picture made).
fn smushed_png(
    st: &AppState,
    id: i64,
    recipe: &mut glitchrx_core::Recipe,
) -> anyhow::Result<Option<Arc<Vec<u8>>>> {
    let Some(s) = &recipe.smush else {
        return Ok(None);
    };
    if let Some(png) = crate::edit::smush::STORE.png(&s.picture) {
        return Ok(Some(png?));
    }
    if !s.kept() {
        anyhow::bail!("the smushed picture is missing: unsmush and smush again");
    }
    let (count, kept) = (s.count, s.jams.len());
    let (picture, png) = smush_picture(st, id, &recipe.unsmushed(), kept)?;
    if let Some(s) = &mut recipe.smush {
        s.picture = picture;
        s.count = count;
    }
    Ok(Some(png))
}

/// A step's (or a group's) mask while it is painted (D-64): a PNG of the tint with the
/// mask as its alpha, at the preview's size and cut as it is, to lay over
/// the picture. Not part of the preview's latest-wins queue on the page:
/// both are asked for after each stroke and must not cancel each other.
async fn mask_view(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<MaskRequest>,
) -> ApiResult<Response> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    // Held while this waits: the page gone, the render stops (edit::stop).
    let waiter = crate::edit::stop::Waiter::new();
    let stop = waiter.stop();
    let st2 = st.clone();
    let png = tokio::task::spawn_blocking(move || {
        stop.during(|| -> anyhow::Result<Vec<u8>> {
            let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
            let which = match req.group {
                Some(g) => crate::edit::MaskOf::Group(g),
                None => crate::edit::MaskOf::Step(req.step),
            };
            let (w, h, coverage) =
                crate::edit::mask_view(&recipe, which, &pic, photo_long_edge(&st2, id))?;
            crate::edit::mask_png(w, h, &coverage, req.tint)
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        png,
    )
        .into_response())
}

/// One of a Collage step's pieces as a PNG with transparency, for the page to drag
/// about while a copy is placed. Where it lies is in `x-place`: x, y, width
/// and height, as shares of the photo. 204 while its outline is empty.
async fn cutout(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<CutoutRequest>,
) -> ApiResult<Response> {
    let recipe = edit_recipe(&st, id, &req.recipe)?;
    // Held while this waits: the page gone, the render stops (edit::stop).
    let waiter = crate::edit::stop::Waiter::new();
    let stop = waiter.stop();
    let st2 = st.clone();
    let cut = tokio::task::spawn_blocking(move || {
        stop.during(|| {
            let (pic, _) = edit_preview(&st2, id, Some(&recipe))?;
            crate::edit::cutout(
                &recipe,
                req.step,
                req.piece,
                &pic,
                photo_long_edge(&st2, id),
                req.long,
            )
        })
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| bad(format!("{e:#}")))?;
    let Some((place, png)) = cut else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    let place = place.map(|v| v.to_string()).join(",");
    Ok((
        [
            (header::CONTENT_TYPE, "image/png".to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
            (header::HeaderName::from_static("x-place"), place),
        ],
        png,
    )
        .into_response())
}

// ---------------------------------------------------------------------------
// Access token (from glitchRx)

/// Constant-time comparison, so the token cannot be guessed byte by byte
/// from response timings.
pub(crate) fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// What the token cookie's name starts with when it is set over HTTPS. A
/// browser takes a name like this only with the `Secure` flag. The name
/// must differ from plain HTTP's: a page over HTTP may not replace a Secure
/// cookie, so one shared name would keep a host once used over HTTPS from
/// ever signing in at its LAN port.
const SECURE_PREFIX: &str = "__Secure-";

/// The tokens the request's cookies carry for this server: its own
/// cookie's (set over HTTPS or not), then the old shared name's.
fn cookie_tokens<'a>(headers: &'a HeaderMap, name: &'a str) -> impl Iterator<Item = &'a str> {
    let pairs = || {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|kv| kv.trim().split_once('='))
    };
    pairs()
        .filter(move |(k, _)| k.strip_prefix(SECURE_PREFIX).unwrap_or(k) == name)
        .chain(pairs().filter(|(k, _)| *k == OLD_TOKEN_COOKIE))
        .map(|(_, v)| v)
}

/// Whether the browser reached us over HTTPS: a proxy in front (Cloudflare
/// Tunnel, Caddy) ends the encryption and says so in `X-Forwarded-Proto`;
/// behind several, the first name is the browser's own side. Only the
/// cookie's `Secure` flag hangs on it, so a client that makes it up can
/// only lose its own cookie over plain HTTP.
fn over_https(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .is_some_and(|proto| proto.trim().eq_ignore_ascii_case("https"))
}

/// The `Set-Cookie` that signs a browser in for a year. Over HTTPS it never
/// travels in the clear. Over plain HTTP, as on the LAN, a browser would
/// refuse the flag and could not sign in.
fn sign_in_cookie(name: &str, token: &str, https: bool) -> String {
    let (prefix, secure) = if https {
        (SECURE_PREFIX, "; Secure")
    } else {
        ("", "")
    };
    format!("{prefix}{name}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000{secure}")
}

fn query_token(req: &Request) -> Option<String> {
    req.uri()
        .query()?
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == "token")
        .map(|(_, v)| v.to_string())
}

/// The page a browser gets instead of the app when it has no token: one
/// field to paste it into. No script; the form reloads with `?token=`.
/// `<!--wrong-->` is where WRONG_TOKEN goes after one that did not fit.
const SIGN_IN: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="dark light">
<title>photoRx: sign in</title>
<style>
@font-face{font-family:'Young Serif';font-weight:400;font-display:swap;src:url(/fonts/young-serif.woff2) format('woff2')}
:root{--bg:#f4efe0;--card:#fbf7ec;--fg:#3c3836;--dim:#928374;--fill:rgb(60 56 54/.07);--accent:#79740e;--on:#fbf7ec;--bad:#9d0006}
@media (prefers-color-scheme:dark){:root{--bg:#1d2021;--card:#282828;--fg:#ebdbb2;--fill:rgb(235 219 178/.08);--accent:#b8bb26;--on:#1d2021;--bad:#fb4934}}
*{box-sizing:border-box}
body{margin:0;min-height:100dvh;display:grid;place-items:center;padding:24px;background:var(--bg);color:var(--fg);
font:15px/1.4 -apple-system,BlinkMacSystemFont,system-ui,'Segoe UI',Roboto,sans-serif;-webkit-font-smoothing:antialiased}
main{width:min(360px,100%);background:var(--card);border-radius:14px;padding:24px 20px;text-align:center}
h1{font:400 1.4rem 'Young Serif',Georgia,serif;margin:0 0 4px}
p{color:var(--dim);margin:0 0 18px;font-size:.9rem}
code{white-space:nowrap}
img{width:64px;height:64px;border-radius:14px}
input,button{font:inherit;width:100%;min-height:44px;border:none;border-radius:10px}
input{background:var(--fill);color:var(--fg);padding:0 12px;font-size:16px}
button{margin-top:10px;background:var(--accent);color:var(--on);font-weight:600}
.wrong{color:var(--bad);margin:10px 0 0;display:flex;align-items:center;gap:8px}
.wrong svg{width:17px;fill:none;stroke:currentColor;stroke-width:1.75;stroke-linecap:round;stroke-linejoin:round}
</style></head>
<body><main>
<img src="/apple-touch-icon.png" alt="">
<h1>photoRx</h1>
<p>Paste the access token: the part after <code>?token=</code> in the address <code>photorx serve</code> printed.</p>
<form method="get" action="">
<input name="token" type="password" autocomplete="current-password" autocapitalize="off" spellcheck="false" placeholder="Access token" required autofocus>
<!--wrong-->
<button type="submit">Open</button>
</form>
</main></body></html>
"#;

const WRONG_TOKEN: &str = r#"<p class="wrong" role="alert"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01"/></svg>That token is not the right one.</p>"#;

fn wants_html(req: &Request) -> bool {
    req.method() == axum::http::Method::GET
        && req
            .headers()
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|a| a.contains("text/html"))
}

/// Token check plus security headers on every response.
async fn guard(State(st): State<Shared>, req: Request, next: Next) -> Response {
    let mut res = check_token(&st, req, next).await;
    let h = res.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    // Everything comes from this server; the browser enforces it.
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; \
             object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    res
}

/// Files that need no token: the web app manifest and its icons. Browsers
/// fetch a manifest without cookies, and iOS fetches the home-screen icon
/// on its own, so these must be public. They are static and say nothing
/// about the photos. (As in glitchRx.)
const PUBLIC: &[&str] = &[
    "/manifest.webmanifest",
    "/favicon.svg",
    "/icon.svg",
    "/icon-192.png",
    "/icon-512.png",
    "/icon-maskable-512.png",
    "/apple-touch-icon.png",
    // The sign-in page's heading font (Phil, 2026-12-04): a fixed copy in
    // web/public, since the app's own copy has a hashed name.
    "/fonts/young-serif.woff2",
];

async fn check_token(st: &Shared, req: Request, next: Next) -> Response {
    if let Some(token) = &st.token {
        let from_cookie = cookie_tokens(req.headers(), &st.cookie).any(|t| same_secret(t, token));
        // A download link needs no token: its id is the secret (as in
        // glitchRx; see edit/downloads.rs).
        let public = PUBLIC.contains(&req.uri().path())
            || (req.method() == axum::http::Method::GET
                && req.uri().path().starts_with(DOWNLOAD_PREFIX));
        if !from_cookie && !public {
            if query_token(&req).is_some_and(|t| same_secret(&t, token)) {
                let cookie = sign_in_cookie(&st.cookie, token, over_https(req.headers()));
                let mut res = Response::new(Body::empty());
                *res.status_mut() = StatusCode::SEE_OTHER;
                let location = req.uri().path().to_string();
                res.headers_mut().insert(
                    header::LOCATION,
                    HeaderValue::from_str(&location).unwrap_or(HeaderValue::from_static("/")),
                );
                if let Ok(v) = HeaderValue::from_str(&cookie) {
                    res.headers_mut().insert(header::SET_COOKIE, v);
                }
                return res;
            }
            // Said in the log; a visit with no token at all is not a try.
            let wrong = query_token(&req).is_some();
            if wants_html(&req) {
                let mut res = (
                    StatusCode::UNAUTHORIZED,
                    [
                        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                        (header::CACHE_CONTROL, "no-store"),
                    ],
                    SIGN_IN.replace("<!--wrong-->", if wrong { WRONG_TOKEN } else { "" }),
                )
                    .into_response();
                if wrong {
                    res.extensions_mut().insert(logs::BadToken);
                }
                return res;
            }
            let mut res = (
                StatusCode::UNAUTHORIZED,
                "photorx: access token required. Open the URL printed by `photorx serve` \
                 (it ends in ?token=...).\n",
            )
                .into_response();
            if wrong {
                res.extensions_mut().insert(logs::BadToken);
            }
            return res;
        }
    }
    next.run(req).await
}

// ---------------------------------------------------------------------------
// Import (import.rs): cards in this computer, and copying from one. Any
// signed-in device may see a card and import from it: the phone of someone
// who put one in and walked away.

/// A card, as the folder list shows it.
#[derive(Serialize)]
struct CardRow {
    id: String,
    name: String,
    size: u64,
    /// "found": not mounted. "ready": it can be read. "ejected": unmounted
    /// by Eject, safe to take out.
    state: &'static str,
    /// Photos the library does not have; none until the card was read.
    new: Option<usize>,
}

/// Blocking work off the request threads, its refusals as a 400.
async fn aside<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> ApiResult<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(bad)
}

async fn list_cards(State(st): State<Shared>) -> ApiResult<Json<Vec<CardRow>>> {
    let drives = aside(|| Ok(crate::import::drives())).await?;
    let desk = &st.import;
    // Taken out, or put back: what was known about it is over.
    desk.cards.hold().retain(|id, c| {
        drives
            .iter()
            .any(|d| d.id == *id && d.mount.as_ref() == Some(&c.root) && d.size == c.drive.size)
    });
    desk.ejected
        .hold()
        .retain(|id| drives.iter().any(|d| d.id == *id && d.mount.is_none()));
    let (cards, ejected) = (desk.cards.hold(), desk.ejected.hold());
    Ok(Json(
        drives
            .into_iter()
            .map(|d| CardRow {
                state: match (&d.mount, ejected.contains(&d.id)) {
                    (Some(_), _) => "ready",
                    (None, true) => "ejected",
                    (None, false) => "found",
                },
                new: cards
                    .get(&d.id)
                    .filter(|c| c.read.load(Ordering::Relaxed))
                    .map(|c| {
                        let shots = c.shots.hold();
                        // A RAW and its JPEG are one photo, as on the page.
                        shots
                            .iter()
                            .filter(|s| s.kind.is_some() && s.known == crate::import::Known::New)
                            .map(|s| s.path.rsplit_once('.').map_or(&s.path[..], |p| p.0))
                            .collect::<std::collections::HashSet<_>>()
                            .len()
                    }),
                name: d.label.unwrap_or_else(|| {
                    format!("{} GB card", (d.size as f64 / 1e9).round().max(1.0))
                }),
                id: d.id,
                size: d.size,
            })
            .collect(),
    ))
}

/// The library's photos by size, to tell which of a card's are here.
/// Read on a connection of its own: a big library takes a moment, which the
/// pages should not wait for.
fn photos_by_size(st: &AppState) -> anyhow::Result<crate::import::BySize> {
    let conn = db::open(&st.db_file())?;
    let mut q = conn.prepare(
        "SELECT size, path, fingerprint, missing_since IS NULL FROM photos WHERE dupe_of IS NULL",
    )?;
    let mut out = crate::import::BySize::new();
    for row in q.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get(2)?,
            r.get(3)?,
        ))
    })? {
        let (size, path, print, there) = row?;
        out.entry(size as u64)
            .or_default()
            .push((st.library.join(path), print, there));
    }
    Ok(out)
}

/// Open a card: mount it, read-only, if nothing has, and start reading it.
async fn open_card(State(st): State<Shared>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    aside(move || {
        let drive = crate::import::drives()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or("the card is gone")?;
        let root = crate::import::mounted(&drive)?;
        st.import.ejected.hold().remove(&id);
        let library = photos_by_size(&st).map_err(|e| format!("{e:#}"))?;
        let open = st.import.cards.hold().get(&id).cloned();
        if let Some(c) = open.filter(|c| c.root == root) {
            // Opened before, by this page or another: only the library may
            // have changed.
            if c.read.load(Ordering::Relaxed) {
                let again = Arc::new(c.again(&library));
                st.import.cards.hold().insert(id, again);
            }
            return Ok(());
        }
        let mut cards = st.import.cards.hold();
        let card = Arc::new(crate::import::Card::new(drive, root));
        cards.insert(id, card.clone());
        drop(cards);
        std::thread::Builder::new()
            .name("photorx-card".into())
            .spawn(move || card.look(&library))
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn card(st: &AppState, id: &str) -> ApiResult<Arc<crate::import::Card>> {
    let c = st.import.cards.hold().get(id).cloned();
    c.ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "the card is not open".into()))
}

#[derive(Serialize)]
struct CardPhotos {
    shots: Vec<crate::import::Shot>,
    /// Files on the card, and whether all of them are in `shots` yet.
    total: usize,
    read: bool,
    /// Room in the library, in bytes.
    room: Option<u64>,
    read_only: bool,
    /// Where the shoot's folder goes, as last time: its path in the library,
    /// and in full, where the desktop app's folder dialog opens.
    into: String,
    into_full: String,
}

/// The folder Import last used, or the library, if that has gone. The
/// library and the folder, resolved.
fn import_base(st: &AppState) -> ApiResult<(PathBuf, PathBuf)> {
    // Not into the empty folder its drive is connected at: the photos would
    // land on the computer's own disk, out of sight once the drive is back.
    let library = reach::folder(&st.opened(), reach::PATIENT)
        .filter(|_| st.presence.why().is_none())
        .ok_or_else(|| {
            let name = folder_name(&st.library);
            bad(format!(
                "{name} is not there. Check that its drive is connected."
            ))
        })?;
    let last = crate::settings::load(&st.db(), &st.config.get(), &st.view)?.import_dir;
    let base = last
        .and_then(|d| library.join(d).canonicalize().ok())
        .filter(|d| d.is_dir() && d.starts_with(&library))
        .unwrap_or_else(|| library.clone());
    Ok((library, base))
}

async fn card_photos(
    State(st): State<Shared>,
    Path(id): Path<String>,
) -> ApiResult<Json<CardPhotos>> {
    let c = card(&st, &id)?;
    // Before the list, so that "read" never comes with a list still short.
    let read = c.read.load(Ordering::Relaxed);
    let (library, base) = import_base(&st)?;
    Ok(Json(CardPhotos {
        into: browse::relative(&library, &base),
        into_full: base.to_string_lossy().into_owned(),
        shots: c.shots.hold().clone(),
        total: c.total.load(Ordering::Relaxed),
        read,
        room: crate::import::room(&st.opened()),
        read_only: st.library_read_only,
    }))
}

#[derive(Deserialize)]
struct CardThumb {
    path: String,
}

/// A small picture of a photo on the card. Not kept: the card is soon gone.
async fn card_thumb(
    State(st): State<Shared>,
    Path(id): Path<String>,
    Query(q): Query<CardThumb>,
) -> ApiResult<Response> {
    let c = card(&st, &id)?;
    let shot = c.find(&q.path).ok_or_else(not_found)?;
    let kind = shot.kind.ok_or_else(not_found)?;
    let share = if st.import.busy() {
        crate::import::LOOKS
    } else {
        1
    };
    // The page drops a request for a picture scrolled past, which ends its
    // wait here.
    let look = st
        .import
        .looks
        .clone()
        .acquire_many_owned(share)
        .await
        .expect("semaphore never closes");
    // Ejected while it waited.
    card(&st, &id)?;
    let bytes = tokio::task::spawn_blocking(move || {
        let _look = look;
        media::render(&c.root.join(&shot.path), kind, Tier::Grid)
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .map_err(|e| ApiError(StatusCode::UNSUPPORTED_MEDIA_TYPE, format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, "private, max-age=3600"),
        ],
        bytes,
    )
        .into_response())
}

async fn eject_card(State(st): State<Shared>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    if st.import.busy() {
        return Err(bad("photos are still being copied"));
    }
    // Closed first, so that thumbnails still waiting give up; then those
    // under way are waited for, or the card is too busy to unmount.
    let open = st.import.cards.hold().remove(&id);
    let looks = st.import.looks.clone();
    let _still = looks
        .acquire_many(crate::import::LOOKS)
        .await
        .expect("semaphore never closes");
    let st = st.clone();
    aside(move || {
        let drive = crate::import::drives()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or("the card is gone")?;
        if drive.mount.is_some()
            && let Err(e) = crate::import::eject(&drive.device)
        {
            // Still there, so still open.
            if let Some(c) = open {
                st.import.cards.hold().insert(id, c);
            }
            return Err(format!("could not eject it: {e}"));
        }
        st.import.ejected.hold().insert(id);
        Ok(())
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ImportRequest {
    card: String,
    /// The new folders: one, or one for each month.
    folders: Vec<ImportFolder>,
    /// The folder they go in: relative to the library, or in full from the
    /// desktop app's folder dialog; none for the one used last.
    #[serde(default)]
    into: Option<String>,
}

#[derive(Deserialize)]
struct ImportFolder {
    /// If it is there, the photos join it.
    name: String,
    /// Paths on the card, as listed.
    files: Vec<String>,
}

async fn start_import(
    State(st): State<Shared>,
    headers: HeaderMap,
    Json(req): Json<ImportRequest>,
) -> ApiResult<Json<ImportNow>> {
    if st.library_read_only {
        return Err(bad("the library is mounted read-only on this computer"));
    }
    // Before a folder is made for it.
    if st.import.busy() {
        return Err(bad("an import is already running"));
    }
    let c = card(&st, &req.card)?;
    let (library, last) = import_base(&st)?;
    let into = match &req.into {
        // The desktop app's folder dialog.
        Some(full) if full.starts_with('/') => chosen_folder(&st, &headers, full)?,
        Some(rel) => browse::resolve(&library, rel)
            .filter(|p| p.is_dir())
            .ok_or_else(|| bad(format!("{rel}: not a folder in the library")))?,
        None => last,
    };
    if !into.starts_with(&library) {
        return Err(bad("choose a folder in the library"));
    }
    // All of them, before any folder is made.
    if !req
        .folders
        .iter()
        .all(|f| browse::plain_name(f.name.trim()))
    {
        return Err(bad(
            "a folder name, without slashes, not starting with a dot",
        ));
    }
    let listed: std::collections::HashMap<String, u64> = c
        .shots
        .hold()
        .iter()
        .map(|s| (s.path.clone(), s.size))
        .collect();
    let mut files = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for f in req.folders.iter().flat_map(|f| &f.files) {
        let size = listed
            .get(f)
            .ok_or_else(|| bad(format!("{f} is not on the card")))?;
        if seen.insert(f) {
            files.push((f.clone(), *size));
        }
    }
    if files.is_empty() {
        return Err(bad("no photos chosen"));
    }
    if let Err(short) = crate::import::fits(&into, files.iter().map(|f| f.1).sum()) {
        return Err(bad(format!(
            "not enough room in the library: {:.1} GB more is needed (1 GB is kept free)",
            short as f64 / 1e9
        )));
    }
    let mut places = Vec::with_capacity(req.folders.len());
    for f in req.folders.into_iter().filter(|f| !f.files.is_empty()) {
        let name = f.name.trim();
        let dest = into.join(name);
        match std::fs::create_dir(&dest) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(bad(format!("cannot make {}: {e}", dest.display()))),
        }
        // Resolved, so a link is checked where it really leads.
        let dest = dest
            .canonicalize()
            .map_err(|e| bad(format!("{}: {e}", dest.display())))?;
        if !dest.is_dir() || !dest.starts_with(&library) {
            return Err(bad(format!("{name} is not a folder in the library")));
        }
        places.push(crate::import::Place {
            folder: view::full(&st.view, &browse::relative(&library, &dest)),
            dest,
            files: f.files.into_iter().collect(),
        });
    }
    let patch = serde_json::json!({ "import_dir": browse::relative(&library, &into) });
    if let serde_json::Value::Object(patch) = patch {
        let mut conn = st.db();
        st.config
            .update(|cfg| crate::settings::update(&mut conn, cfg, &st.view, &patch))
            .map_err(bad)?;
    }
    // Listed from the start, for the page to go to.
    let folders: Vec<String> = places.iter().map(|p| p.folder.clone()).collect();
    {
        let db = st.db();
        let hooks = &mut ScanHooks {
            st: &st,
            shown: false,
        };
        scan::land(&db, &st.library, &folders, &[], hooks)?;
    }
    *st.folder_index.hold() = None;
    st.tree_generation.fetch_add(1, Ordering::SeqCst);
    let job = crate::import::Job::new(places, c.drive.size, files);
    run_import(&st, job, c.root.clone())
}

/// Start a job, unless one is running. Its photos are listed as they come,
/// while any scan waits; at its end the folders are read once more.
fn run_import(st: &Shared, job: crate::import::Job, root: PathBuf) -> ApiResult<Json<ImportNow>> {
    let mut slot = st.import.job.hold();
    if slot
        .as_ref()
        .is_some_and(|j| !j.finished.load(Ordering::Relaxed))
    {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "an import is already running".into(),
        ));
    }
    let job = Arc::new(job);
    *slot = Some(job.clone());
    drop(slot);
    let (st2, run) = (st.clone(), job.clone());
    std::thread::Builder::new()
        .name("photorx-import".into())
        .spawn(move || {
            // Over on any way out, or no other import could ever start.
            // And one more change with it over, or a page could be left with
            // the folder tree as it was a moment before (`folder_index`).
            let _over = crate::sound::Finally(|| {
                run.finished.store(true, Ordering::Relaxed);
                st2.tree_generation.fetch_add(1, Ordering::SeqCst);
            });
            let given = run.left.hold().clone();
            let copying = AtomicBool::new(true);
            std::thread::scope(|s| {
                s.spawn(|| list_landings(&st2, &run, &copying));
                let _done = Finally(|| copying.store(false, Ordering::SeqCst));
                run.run(&root);
            });
            let card = st2
                .import
                .cards
                .hold()
                .values()
                .find(|c| c.root == root)
                .cloned();
            if let Some(card) = card {
                card.copied(&given, &run.left.hold());
            }
            request_changes(&st2, run.places.iter().map(|p| p.folder.clone()).collect());
        })
        .map_err(|e| {
            job.finished.store(true, Ordering::Relaxed);
            anyhow::anyhow!("starting the import: {e}")
        })?;
    Ok(Json(import_now(st, &job)?))
}

/// List an import's photos as they land, every second, until it is over.
fn list_landings(st: &Shared, job: &crate::import::Job, copying: &AtomicBool) {
    let conn = match db::open(&st.db_file()) {
        Ok(c) => c,
        // The scan at the end finds them all the same.
        Err(e) => return tracing::warn!("cannot list the photos as they land: {e:#}"),
    };
    loop {
        let last = !copying.load(Ordering::SeqCst);
        let files = std::mem::take(&mut *job.landed.hold());
        if !files.is_empty() {
            let hooks = &mut ScanHooks { st, shown: false };
            match scan::land(&conn, &st.library, &[], &files, hooks) {
                Ok(_) => {
                    st.generation.fetch_add(1, Ordering::SeqCst);
                    start_headers(st.clone());
                }
                Err(e) => tracing::warn!("cannot list what has landed: {e:#}"),
            }
        }
        if last {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// The import, and its folders' ids once they are in the index.
#[derive(Serialize)]
struct ImportNow {
    #[serde(flatten)]
    progress: crate::import::Progress,
    folder_ids: Vec<Option<i64>>,
}

async fn import_progress(State(st): State<Shared>) -> ApiResult<Json<Option<ImportNow>>> {
    let job = st.import.job.hold().clone();
    Ok(Json(job.map(|j| import_now(&st, &j)).transpose()?))
}

fn import_now(st: &AppState, job: &crate::import::Job) -> ApiResult<ImportNow> {
    let mut progress = job.progress();
    let folder_ids = {
        let db = st.db();
        let id = |f: &String| {
            db.query_row("SELECT id FROM folders WHERE path = ?1", [f], |r| r.get(0))
                .optional()
        };
        progress.folders.iter().map(id).collect::<Result<_, _>>()?
    };
    for f in &mut progress.folders {
        *f = st.shown(f).to_string();
    }
    Ok(ImportNow {
        progress,
        folder_ids,
    })
}

async fn cancel_import(State(st): State<Shared>) -> StatusCode {
    if let Some(j) = st.import.job.hold().as_ref() {
        j.cancel.store(true, Ordering::Relaxed);
    }
    StatusCode::NO_CONTENT
}

/// Carry on with what the last import did not get to. The card may have
/// come back under another name: it is the one that holds those files.
async fn import_again(State(st): State<Shared>) -> ApiResult<Json<ImportNow>> {
    let last = st.import.job.hold().clone();
    let last = last
        .filter(|j| j.finished.load(Ordering::Relaxed) && !j.left.hold().is_empty())
        .ok_or_else(|| bad("there is nothing left to import"))?;
    let job = last.again();
    let left = job.left.hold().clone();
    let size = job.card_size;
    let root = aside(move || {
        for d in crate::import::drives()
            .into_iter()
            .filter(|d| d.size == size)
        {
            let root = crate::import::mounted(&d)?;
            let same = |(p, n): &(String, u64)| {
                std::fs::metadata(root.join(p)).is_ok_and(|m| m.len() == *n)
            };
            if left.iter().any(same) {
                return Ok(root);
            }
        }
        Err("put the same card back first".into())
    })
    .await?;
    run_import(&st, job, root)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same thumbnail, rendered for several devices at once: every one
    /// is stored whole, and nothing is left behind.
    #[test]
    fn one_thumbnail_stored_by_many_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("ab/abcd-g.jpg");
        std::thread::scope(|s| {
            for n in 0..8u8 {
                let file = &file;
                s.spawn(move || {
                    for _ in 0..50 {
                        store_thumb(file, &vec![n; 20_000]).unwrap();
                        let read = std::fs::read(file).unwrap();
                        assert_eq!(read, vec![read[0]; 20_000]);
                    }
                });
            }
        });
        assert_eq!(std::fs::read_dir(dir.path().join("ab")).unwrap().count(), 1);
    }

    #[test]
    fn the_full_size_is_the_files_own_when_it_fits() {
        // 6240x4160 has a preview of 2048x1365, which alone gives 4159.
        let long = Some(6240);
        assert_eq!(full_size((2048, 1365), long, None), (6240, 4159));
        assert_eq!(
            full_size((2048, 1365), long, Some((6240, 4160))),
            (6240, 4160)
        );
        // Upright, though stored on its side.
        assert_eq!(
            full_size((1365, 2048), long, Some((6240, 4160))),
            (4160, 6240)
        );
        // Another picture's size (an embedded one, another shape) is not it.
        assert_eq!(
            full_size((2048, 1365), long, Some((1920, 1280))),
            (6240, 4159)
        );
        assert_eq!(
            full_size((2048, 1365), long, Some((6240, 3512))),
            (6240, 4159)
        );
        assert_eq!(full_size((800, 600), None, Some((800, 600))), (800, 600));
    }

    #[test]
    fn a_request_that_panics_answers_500_and_the_next_one_is_served() {
        use std::io::{Read, Write};
        async fn breaks() -> &'static str {
            panic!("a mangled file")
        }
        let app = Router::new()
            .route("/breaks", get(breaks))
            .route("/works", get(|| async { "fine" }))
            .layer(CatchPanicLayer::custom(panicked));
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let addr = listener.local_addr().unwrap();
        runtime.spawn(async move { axum::serve(listener, app).await });
        let ask = |path: &str| {
            let mut s = std::net::TcpStream::connect(addr).unwrap();
            write!(s, "GET {path} HTTP/1.0\r\n\r\n").unwrap();
            let mut reply = String::new();
            s.read_to_string(&mut reply).unwrap();
            reply
        };
        let reply = ask("/breaks");
        assert!(reply.contains(" 500 "), "{reply}");
        // What broke is for the log, not the page.
        assert!(!reply.contains("mangled"), "{reply}");
        assert!(ask("/works").contains(" 200 "));
    }

    #[test]
    fn the_downloads_folder_comes_from_user_dirs() {
        let home = std::path::Path::new("/home/me");
        let text =
            "# comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"$HOME/Hämtningar\"\n";
        assert_eq!(
            parse_download_dir(text, home),
            Some(home.join("Hämtningar"))
        );
        assert_eq!(
            parse_download_dir("XDG_DOWNLOAD_DIR=\"/data/dl\"", home),
            Some("/data/dl".into())
        );
        // `$HOME/` alone means none; so does a file without the line.
        assert_eq!(
            parse_download_dir("XDG_DOWNLOAD_DIR=\"$HOME/\"", home),
            None
        );
        assert_eq!(parse_download_dir("", home), None);
        assert_eq!(
            percent_encode_path(std::path::Path::new("/a b/é.csv")),
            "/a%20b/%C3%A9.csv"
        );
    }

    #[test]
    fn a_patch_is_cut_in_whole_pixels_and_shrunk_to_fit() {
        let img = image::RgbImage::from_fn(100, 50, |x, _| image::Rgb([x as u8, 0, 0]));
        let c = |x, y, w, h| glitchrx_core::recipe::Crop { x, y, w, h };
        // The right quarter, roomy: cut as it is, edges rounded outward.
        let (part, rect) = cut_patch(&img, &c(0.751, 0.0, 0.25, 1.0), 1000, 1000);
        assert_eq!(rect, (75, 0, 25, 50));
        assert_eq!(part.dimensions(), (25, 50));
        assert_eq!(part.get_pixel(0, 0).0[0], 75);
        // The whole picture into 20 x 20: shrunk, its shape kept.
        let (part, rect) = cut_patch(&img, &c(0.0, 0.0, 1.0, 1.0), 20, 20);
        assert_eq!((rect, part.dimensions()), ((0, 0, 100, 50), (20, 10)));
        // Nothing at all still cuts one pixel.
        let (_, rect) = cut_patch(&img, &c(1.0, 1.0, 0.0, 0.0), 20, 20);
        assert_eq!(rect, (99, 49, 1, 1));
    }

    /// "All photos below" takes the folder and everything under it, and
    /// nothing from folders whose names merely start the same (D-39).
    #[test]
    fn photos_below_stay_below() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO folders (id, path, parent_id, last_seen) VALUES
                 (1, '', NULL, 0), (2, 'a', 1, 0), (3, 'a/b', 2, 0), (4, 'a/b/c_d', 3, 0),
                 (5, 'a b', 1, 0), (6, 'a-x', 1, 0), (7, 'ab', 1, 0), (8, 'a0', 1, 0);
             INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, taken_at,
                                 first_seen, last_seen, missing_since) VALUES
                 (10, 2, 'a/1.jpg', '1.jpg', 'jpeg', 1, 0, 30, 0, 0, NULL),
                 (11, 3, 'a/b/2.jpg', '2.jpg', 'jpeg', 1, 0, 10, 0, 0, NULL),
                 (12, 4, 'a/b/c_d/3.jpg', '3.jpg', 'jpeg', 1, 0, 20, 0, 0, NULL),
                 (13, 3, 'a/b/gone.jpg', 'gone.jpg', 'jpeg', 1, 0, 5, 0, 0, 9),
                 (14, 5, 'a b/4.jpg', '4.jpg', 'jpeg', 1, 0, 1, 0, 0, NULL),
                 (15, 6, 'a-x/5.jpg', '5.jpg', 'jpeg', 1, 0, 1, 0, 0, NULL),
                 (16, 7, 'ab/6.jpg', '6.jpg', 'jpeg', 1, 0, 1, 0, 0, NULL),
                 (17, 8, 'a0/7.jpg', '7.jpg', 'jpeg', 1, 0, 1, 0, 0, NULL);",
        )
        .unwrap();
        let ids = |path: &str| -> Vec<i64> {
            let mut q = conn.prepare(&below_sql(Order::Oldest)).unwrap();
            q.query_map(params![path, db::OWNER], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        // By capture date, the missing one left out.
        assert_eq!(ids("a"), vec![11, 12, 10]);
        assert_eq!(ids("a/b"), vec![11, 12]);
        assert_eq!(ids("a/b/c_d"), vec![12]);
        assert_eq!(ids("").len(), 7); // the whole library
        // A project opened from outside (D-86) is in none of it.
        db::open_loose(&conn, "/home/me/Desktop/x.phrx", "x.phrx", 1, 0).unwrap();
        assert_eq!(ids("").len(), 7);

        // The other order: newest first.
        let ordered = |order: Order| -> Vec<i64> {
            let mut q = conn.prepare(&below_sql(order)).unwrap();
            q.query_map(params!["a", db::OWNER], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        assert_eq!(ordered(Order::Newest), vec![10, 12, 11]);
    }

    /// Every public path is a real file in the embedded frontend, and none
    /// is under /api. (Skipped when the frontend was not built: the
    /// placeholder build has no icons.)
    #[test]
    fn public_paths_are_static_icons() {
        let built = crate::assets::ASSETS
            .iter()
            .any(|(p, _, _)| *p == "manifest.webmanifest");
        for path in PUBLIC {
            assert!(!path.starts_with("/api"), "{path}");
            if built {
                let name = path.trim_start_matches('/');
                assert!(
                    crate::assets::ASSETS.iter().any(|(p, _, _)| *p == name),
                    "{path} is public but not in the build"
                );
            }
        }
    }

    #[test]
    fn secret_comparison() {
        assert!(same_secret("abc", "abc"));
        assert!(!same_secret("abc", "abd"));
        assert!(!same_secret("abc", "abcd"));
    }
}
