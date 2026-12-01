//! HTTP routes and the access token (SPEC 5 and 6).
//!
//! The token guard is glitchRx's (`crates/glitchrx-serve/src/api.rs`), kept
//! behaviorally identical: a cookie, or `?token=` once, which sets the
//! cookie and redirects to the clean URL.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;

use crate::db::{self, DecisionPatch};
use crate::media::{self, Tier};
use crate::{assets, browse, export, scan};

/// Bumped when thumbnails change; part of each cached file's name.
const THUMB_VERSION: u32 = 2;

/// Name of the cookie that carries the access token.
const TOKEN_COOKIE: &str = "photorx_token";

/// Shared server state.
pub struct AppState {
    pub library: PathBuf,
    pub data: PathBuf,
    pub token: Option<String>,
    pub db: Mutex<Connection>,
    /// Thumbnails rendered at once. Decoding is CPU-bound; the limit keeps
    /// a grid of a thousand lazy images from queueing a thousand threads.
    pub renders: Semaphore,
    pub scanning: AtomicBool,
    pub last_scan: Mutex<Option<scan::Report>>,
    /// Whether the library's mount is read-only (the second guard, SPEC 2.1).
    pub library_read_only: bool,
    /// The header pass (headers.rs) is running.
    pub reading_headers: AtomicBool,
    /// Threads the header pass uses.
    pub header_workers: usize,
    /// Photos whose headers were read since startup (for progress).
    pub headers_read: AtomicU64,
    /// Goes up whenever what the GUI shows may have changed (photos added,
    /// moved or gone; capture dates read). Pages poll it and reload.
    pub generation: AtomicU64,
    /// A scan was asked for while one was running; run another after it,
    /// so no change is missed.
    pub rescan_pending: AtomicBool,
    /// The server user's home folder: where the folder browser may go.
    pub home: Option<PathBuf>,
    /// Folders inside the library the last scan left out (the export
    /// folder, D-36), by their library path. The watcher ignores them.
    pub excluded_at: Mutex<Vec<PathBuf>>,
    /// The running or last export (one at a time).
    pub export: Mutex<Option<Arc<export::Job>>>,
}

pub type Shared = Arc<AppState>;

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/api/status", get(status))
        .route("/api/folders", get(folders))
        .route("/api/folders/{id}/photos", get(folder_photos))
        .route("/api/thumb/{id}/{tier}", get(thumb))
        .route("/api/rescan", post(rescan))
        .route("/api/photos/{id}", get(photo_detail).patch(update_photo))
        .route("/api/settings", get(get_settings).patch(patch_settings))
        .route("/api/backup", post(backup_now))
        .route("/api/dirs", get(list_dirs).post(new_dir))
        .route("/api/export", get(export_progress).post(start_export))
        .route("/api/export/cancel", post(cancel_export))
        .fallback(assets::serve)
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// Make today's backup if backups are on and it is not made yet.
pub async fn daily_backup(st: Shared) {
    let on = {
        let db = st.db.lock().unwrap();
        crate::settings::load(&db)
            .map(|s| s.backups)
            .unwrap_or(true)
    };
    if !on || crate::backup::done_today(&st.data) {
        return;
    }
    let data = st.data.clone();
    match tokio::task::spawn_blocking(move || crate::backup::run(&data)).await {
        Ok(Ok(out)) => eprintln!("photorx: backed up the database to {}", out.display()),
        Ok(Err(e)) => eprintln!("photorx: backup failed: {e:#}"),
        Err(e) => eprintln!("photorx: backup failed: {e}"),
    }
}

/// What the scan leaves out: the data folder, and the export folder, which
/// may sit inside the library (D-36), perhaps reached through another
/// mount, so it is matched by identity on disk rather than by path.
fn scan_exclusions(st: &AppState, db: &rusqlite::Connection) -> scan::Exclude {
    let mut ex = scan::Exclude::default();
    if let Ok(data) = st.data.canonicalize() {
        ex.paths.push(data);
    }
    if let Some(id) = crate::dirid::of(&st.data) {
        ex.ids.push(id);
    }
    if let Ok(settings) = crate::settings::load(db)
        && let Some(id) = crate::dirid::of(&export_dir(st, &settings))
    {
        ex.ids.push(id);
    }
    ex
}

/// Run a scan on a blocking thread, unless one is already running.
pub fn start_scan(st: Shared) {
    if st.scanning.swap(true, Ordering::SeqCst) {
        st.rescan_pending.store(true, Ordering::SeqCst);
        return;
    }
    tokio::task::spawn_blocking(move || {
        let result = {
            let mut db = st.db.lock().unwrap();
            let exclude = scan_exclusions(&st, &db);
            scan::scan(&mut db, &st.library, &exclude)
        };
        match result {
            Ok(r) => {
                eprintln!(
                    "photorx: scanned {} photos in {} folders ({} ms){}",
                    r.photos,
                    r.folders,
                    r.millis,
                    if r.newly_missing > 0 {
                        format!(", {} now missing", r.newly_missing)
                    } else {
                        String::new()
                    }
                );
                let mut last = st.last_scan.lock().unwrap();
                let changed = r.added > 0
                    || r.moved > 0
                    || r.newly_missing > 0
                    || last
                        .as_ref()
                        .is_none_or(|l| l.folders != r.folders || l.photos != r.photos);
                if changed {
                    st.generation.fetch_add(1, Ordering::SeqCst);
                }
                *st.excluded_at.lock().unwrap() = r.excluded_at.clone();
                *last = Some(r);
            }
            Err(e) => eprintln!("photorx: scan failed: {e:#}"),
        }
        st.scanning.store(false, Ordering::SeqCst);
        if st.rescan_pending.swap(false, Ordering::SeqCst) {
            start_scan(st.clone());
        }
        start_headers(st);
    });
}

/// Run the header pass on a blocking thread, unless it is already running.
/// A scan starts it; anything the scan found new or changed gets read.
pub fn start_headers(st: Shared) {
    if st.reading_headers.swap(true, Ordering::SeqCst) {
        return;
    }
    tokio::task::spawn_blocking(move || {
        match crate::headers::run(&st) {
            // New capture dates can reorder a folder.
            Ok(n) if n > 0 => {
                st.generation.fetch_add(1, Ordering::SeqCst);
            }
            Ok(_) => {}
            Err(e) => eprintln!("photorx: header pass failed: {e:#}"),
        }
        st.reading_headers.store(false, Ordering::SeqCst);
    });
}

// ---------------------------------------------------------------------------
// Errors

/// An error response: a status and a short message.
struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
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
    /// The library folder's own name, for the top of the folder tree.
    library: String,
    /// The library is on a read-only mount (SPEC 2.1).
    library_read_only: bool,
    scanning: bool,
    last_scan: Option<scan::Report>,
    photos: i64,
    /// Photos whose EXIF and fingerprint are not read yet.
    headers_pending: i64,
    /// See `AppState::generation`.
    generation: u64,
}

async fn status(State(st): State<Shared>) -> ApiResult<Json<Status>> {
    let (photos, headers_pending): (i64, i64) = st.db.lock().unwrap().query_row(
        "SELECT count(*), count(*) FILTER (WHERE header_at IS NULL)
         FROM photos WHERE missing_since IS NULL",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(Json(Status {
        library: st
            .library
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Library".into()),
        library_read_only: st.library_read_only,
        scanning: st.scanning.load(Ordering::SeqCst),
        last_scan: st.last_scan.lock().unwrap().clone(),
        photos,
        headers_pending,
        generation: st.generation.load(Ordering::SeqCst),
    }))
}

async fn rescan(State(st): State<Shared>) -> StatusCode {
    start_scan(st);
    StatusCode::ACCEPTED
}

#[derive(Serialize)]
struct Folder {
    id: i64,
    path: String,
    parent: Option<i64>,
    /// Photos directly in this folder.
    count: i64,
}

/// Every folder with its direct photo count. The frontend builds the tree
/// and the totals; a flat list is simpler to page and cache.
async fn folders(State(st): State<Shared>) -> ApiResult<Json<Vec<Folder>>> {
    let db = st.db.lock().unwrap();
    let mut q = db.prepare(
        "SELECT f.id, f.path, f.parent_id,
                (SELECT count(*) FROM photos p WHERE p.folder_id = f.id AND p.missing_since IS NULL)
         FROM folders f ORDER BY f.path",
    )?;
    let rows = q
        .query_map([], |r| {
            Ok(Folder {
                id: r.get(0)?,
                path: r.get(1)?,
                parent: r.get(2)?,
                count: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(rows))
}

#[derive(Serialize)]
struct Photo {
    id: i64,
    name: String,
    kind: String,
    #[serde(flatten)]
    decision: db::Decision,
}

/// The photos in one folder, by name. Phase 0 returns them all at once
/// (a 10,000-photo folder is about 400 KB of JSON); cursor paging comes with
/// the virtualized grid (SPEC 5).
async fn folder_photos(
    State(st): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Vec<Photo>>> {
    let db = st.db.lock().unwrap();
    let mut q = db.prepare(
        "SELECT p.id, p.name, p.kind,
                coalesce(d.flag, 0), coalesce(d.rating, 0), d.color
         FROM photos p
         LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
         WHERE p.folder_id = ?1 AND p.missing_since IS NULL
         ORDER BY p.taken_at IS NULL, p.taken_at, p.name",
    )?;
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
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(rows))
}

/// The settings, and what the backups and export cards show.
#[derive(Serialize)]
struct SettingsView {
    settings: crate::settings::Settings,
    backups: BackupsView,
    export: ExportView,
}

#[derive(Serialize)]
struct ExportView {
    /// The export folder in effect, as a full path.
    dir: String,
    /// It is the default, `<data>/exports`.
    default: bool,
    /// The same folder relative to home, where the folder browser starts
    /// (None when it lies outside home).
    rel: Option<String>,
    /// Whether there is a home folder to browse at all.
    can_browse: bool,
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

fn settings_view(st: &AppState, settings: crate::settings::Settings) -> SettingsView {
    let dir = crate::backup::dir(&st.data);
    let out = export_dir(st, &settings);
    let rel = st
        .home
        .as_deref()
        .filter(|h| out.starts_with(h))
        .map(|h| browse::relative(h, &out));
    let export = ExportView {
        dir: out.to_string_lossy().into_owned(),
        default: settings.export_dir.is_none(),
        rel,
        can_browse: st.home.is_some(),
    };
    SettingsView {
        export,
        settings,
        backups: BackupsView {
            dir: dir.to_string_lossy().into_owned(),
            keep: crate::backup::KEEP,
            files: crate::backup::list(&dir),
        },
    }
}

async fn get_settings(State(st): State<Shared>) -> ApiResult<Json<SettingsView>> {
    let settings = crate::settings::load(&st.db.lock().unwrap())?;
    Ok(Json(settings_view(&st, settings)))
}

/// The export folder in effect: the setting, or `<data>/exports`.
fn export_dir(st: &AppState, settings: &crate::settings::Settings) -> PathBuf {
    settings
        .export_dir
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| st.data.join("exports"))
}

/// May photoRx export here? (SPEC 2.1, D-36.) Not into the data folder's
/// top level, and not into a folder that holds library photos: the scan
/// leaves the export folder out, which would hide them, and the library's
/// own files are never written. A new or photo-free folder inside the
/// library is fine; photoRx only ever adds new files there. `path` must
/// be canonical; it need not exist yet (a folder about to be made).
fn writable_target(st: &AppState, path: &std::path::Path) -> Result<(), ApiError> {
    if path == st.data {
        return Err(bad(
            "choose a folder other than photoRx's data folder itself",
        ));
    }
    if let Some(rel) = library_folder(st, path)?
        && holds_photos(st, &rel)?
    {
        return Err(bad(
            "that folder holds photos from the library; choose an empty folder or make a new one",
        ));
    }
    Ok(())
}

/// The library folder `path` is, as a path relative to the library, if it
/// is one: by path, or else by identity on disk, which also finds it
/// through another mount (the glitch and export folders in Phil's
/// container). None for a folder outside the library or not there yet.
fn library_folder(st: &AppState, path: &std::path::Path) -> Result<Option<String>, ApiError> {
    if let Ok(rel) = path.strip_prefix(&st.library) {
        return Ok(Some(rel.to_string_lossy().into_owned()));
    }
    let Some(id) = crate::dirid::of(path) else {
        return Ok(None);
    };
    // The folder list, then the stats with the database free for culling.
    let folders: Vec<String> = {
        let db = st.db.lock().unwrap();
        let mut q = db.prepare_cached("SELECT path FROM folders")?;
        q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?
    };
    Ok(folders
        .into_iter()
        .find(|rel| crate::dirid::of(&st.library.join(rel)) == Some(id)))
}

/// Whether the library folder `rel` ('' for the root) holds any photo that
/// is on disk, at any depth.
fn holds_photos(st: &AppState, rel: &str) -> Result<bool, ApiError> {
    let db = st.db.lock().unwrap();
    let prefix = format!("{rel}/");
    // substr rather than LIKE, so a folder name with % or _ in it matches
    // only itself.
    let any: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM photos WHERE missing_since IS NULL
             AND (?1 = '' OR substr(path, 1, length(?2)) = ?2))",
        rusqlite::params![rel, prefix],
        |r| r.get(0),
    )?;
    Ok(any)
}

/// Change some settings: `{"auto_advance": true}`. `export_dir` arrives
/// as a folder from the browser (relative to home), or null for the
/// default, and is stored as a full path.
async fn patch_settings(
    State(st): State<Shared>,
    Json(mut patch): Json<serde_json::Map<String, serde_json::Value>>,
) -> ApiResult<Json<SettingsView>> {
    if let Some(serde_json::Value::String(rel)) = patch.get("export_dir") {
        let home = st
            .home
            .as_deref()
            .ok_or_else(|| bad("the server has no home folder"))?;
        let dir = browse::resolve(home, rel)
            .filter(|p| p.is_dir())
            .ok_or_else(|| bad("no such folder in your home folder"))?;
        writable_target(&st, &dir)?;
        patch.insert(
            "export_dir".into(),
            serde_json::Value::String(dir.to_string_lossy().into_owned()),
        );
    }
    let settings = crate::settings::update(&mut st.db.lock().unwrap(), &patch)
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    Ok(Json(settings_view(&st, settings)))
}

/// Back up now (replacing today's backup), whatever the setting.
async fn backup_now(State(st): State<Shared>) -> ApiResult<Json<SettingsView>> {
    let data = st.data.clone();
    tokio::task::spawn_blocking(move || crate::backup::run(&data))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?;
    let settings = crate::settings::load(&st.db.lock().unwrap())?;
    Ok(Json(settings_view(&st, settings)))
}

// ---------------------------------------------------------------------------
// Choosing a folder (copied from glitchRx, SPEC D-9)

#[derive(Deserialize)]
struct DirQuery {
    #[serde(default)]
    path: String,
}

fn home(st: &AppState) -> Result<PathBuf, ApiError> {
    st.home.clone().ok_or_else(|| {
        ApiError(
            StatusCode::NOT_FOUND,
            "the server has no home folder".into(),
        )
    })
}

/// The folders inside a folder under home.
async fn list_dirs(
    State(st): State<Shared>,
    Query(q): Query<DirQuery>,
) -> ApiResult<Json<browse::Listing>> {
    let home = home(&st)?;
    tokio::task::spawn_blocking(move || browse::list(&home, &q.path))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or_else(not_found)
}

#[derive(Deserialize)]
struct NewDir {
    /// The folder to make it in, relative to home.
    path: String,
    name: String,
}

/// Make one new, empty folder (only when asked), and list it. A taken name
/// is refused rather than reused, as is one inside a folder of library
/// photos (D-36).
async fn new_dir(
    State(st): State<Shared>,
    Json(req): Json<NewDir>,
) -> ApiResult<Json<browse::Listing>> {
    let home = home(&st)?;
    let name = req.name.trim().to_owned();
    if !browse::plain_name(&name) {
        return Err(bad(
            "a folder name, without slashes, not starting with a dot",
        ));
    }
    let parent = browse::resolve(&home, &req.path).ok_or_else(not_found)?;
    writable_target(&st, &parent.join(&name))?;
    let dir = parent.join(&name);
    std::fs::create_dir(&dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            ApiError(StatusCode::CONFLICT, format!("{name} is already there"))
        }
        std::io::ErrorKind::PermissionDenied => ApiError(
            StatusCode::FORBIDDEN,
            format!("no permission to make a folder in ~/{}", req.path),
        ),
        _ => ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("cannot make {name}: {e}"),
        ),
    })?;
    browse::list(&home, &browse::relative(&home, &dir))
        .map(Json)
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
    if let Some(job) = st.export.lock().unwrap().as_ref()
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

    let settings = crate::settings::load(&st.db.lock().unwrap())?;
    let base = export_dir(&st, &settings);
    if settings.export_dir.is_none() {
        std::fs::create_dir_all(&base).map_err(|e| anyhow::anyhow!("{}: {e}", base.display()))?;
    }
    // Checked before anything is made in it, in case the library moved
    // (a different --root) since the folder was chosen.
    let base = base.canonicalize().map_err(|_| {
        bad(format!(
            "the export folder {} is gone; choose another in Settings",
            base.display()
        ))
    })?;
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
        // A link that leads into the library is caught here.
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
        let conn = st.db.lock().unwrap();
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
    *st.export.lock().unwrap() = Some(job.clone());
    let runner = job.clone();
    let sidecars = req.sidecars;
    tokio::task::spawn_blocking(move || runner.run(photos, sidecars));
    Ok(Json(job.progress()))
}

/// The running or last export, if any.
async fn export_progress(State(st): State<Shared>) -> Json<Option<export::Progress>> {
    Json(st.export.lock().unwrap().as_ref().map(|j| j.progress()))
}

/// Stop after the file being copied now; what is copied stays.
async fn cancel_export(State(st): State<Shared>) -> Json<Option<export::Progress>> {
    let guard = st.export.lock().unwrap();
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
}

async fn photo_detail(
    State(st): State<Shared>,
    Path(id): Path<i64>,
) -> ApiResult<Json<PhotoDetail>> {
    let db = st.db.lock().unwrap();
    let detail = db
        .query_row(
            "SELECT p.id, p.path, p.name, p.kind, p.size,
                    p.taken_at, p.make, p.model, p.lens, p.iso, p.aperture, p.shutter,
                    p.focal_mm, p.width, p.height, p.orientation,
                    coalesce(d.flag, 0), coalesce(d.rating, 0), d.color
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
                    },
                    decision: db::Decision {
                        flag: r.get(16)?,
                        rating: r.get(17)?,
                        color: r.get(18)?,
                    },
                })
            },
        )
        .optional()?
        .ok_or_else(not_found)?;
    Ok(Json(detail))
}

/// Change a photo's flag, stars or color label; returns the result.
async fn update_photo(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(patch): Json<DecisionPatch>,
) -> ApiResult<Json<db::Decision>> {
    patch
        .validate()
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e))?;
    let mut conn = st.db.lock().unwrap();
    let d = db::update_decision(&mut conn, id, &patch, scan::now_ms())
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))?
        .ok_or_else(not_found)?;
    Ok(Json(d))
}

/// A thumbnail or preview, from the cache or rendered now.
async fn thumb(
    State(st): State<Shared>,
    Path((id, tier)): Path<(i64, String)>,
) -> ApiResult<Response> {
    let tier = Tier::parse(&tier).ok_or_else(not_found)?;
    let row: Option<(String, String, Option<Vec<u8>>)> = st
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT path, kind, fingerprint FROM photos WHERE id = ?1 AND missing_since IS NULL",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let (rel, kind, fp) = row.ok_or_else(not_found)?;

    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let st2 = st.clone();
    let bytes = tokio::task::spawn_blocking(move || cached_thumb(&st2, id, &rel, &kind, fp, tier))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| ApiError(StatusCode::UNSUPPORTED_MEDIA_TYPE, format!("{e:#}")))?;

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

/// Look in `cache/thumbs/` under the photo's fingerprint, or render and
/// store it. The cache is keyed by content, so a moved file keeps its
/// thumbnails and a changed file gets new ones.
fn cached_thumb(
    st: &AppState,
    id: i64,
    rel: &str,
    kind: &str,
    fp: Option<Vec<u8>>,
    tier: Tier,
) -> anyhow::Result<Vec<u8>> {
    let src = st.library.join(rel);
    let fp = match fp {
        Some(fp) => fp,
        None => {
            let fp = media::fingerprint(&src)?.to_vec();
            st.db.lock().unwrap().execute(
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
    let file = dir.join(format!("{hex}-{}{THUMB_VERSION}.jpg", tier.suffix()));
    if let Ok(bytes) = std::fs::read(&file) {
        return Ok(bytes);
    }
    let bytes = media::render(&src, kind, tier)?;
    // Write to a temporary name and rename, so a reader never sees half a
    // file. Both are in the data folder, never the library.
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!(
        ".{hex}-{}.{}.tmp",
        tier.suffix(),
        std::process::id()
    ));
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, &file)?;
    Ok(bytes)
}

// ---------------------------------------------------------------------------
// Access token (from glitchRx)

/// Constant-time comparison, so the token cannot be guessed byte by byte
/// from response timings.
fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn cookie_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == TOKEN_COOKIE)
        .map(|(_, v)| v.to_string())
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
const SIGN_IN: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="dark light">
<title>photoRx: sign in</title>
<style>
:root{--bg:#f4efe0;--card:#fbf7ec;--fg:#3c3836;--dim:#928374;--fill:rgb(60 56 54/.07);--accent:#79740e;--on:#fbf7ec}
@media (prefers-color-scheme:dark){:root{--bg:#1d2021;--card:#282828;--fg:#ebdbb2;--fill:rgb(235 219 178/.08);--accent:#b8bb26;--on:#1d2021}}
*{box-sizing:border-box}
body{margin:0;min-height:100dvh;display:grid;place-items:center;padding:24px;background:var(--bg);color:var(--fg);
font:15px/1.4 -apple-system,BlinkMacSystemFont,system-ui,'Segoe UI',Roboto,sans-serif;-webkit-font-smoothing:antialiased}
main{width:min(360px,100%);background:var(--card);border-radius:14px;padding:24px 20px;text-align:center}
h1{font:400 1.4rem Georgia,serif;margin:0 0 4px}
p{color:var(--dim);margin:0 0 18px;font-size:.9rem}
code{white-space:nowrap}
img{width:64px;height:64px;border-radius:14px}
input,button{font:inherit;width:100%;min-height:44px;border:none;border-radius:10px}
input{background:var(--fill);color:var(--fg);padding:0 12px;font-size:16px}
button{margin-top:10px;background:var(--accent);color:var(--on);font-weight:600}
</style></head>
<body><main>
<img src="/apple-touch-icon.png" alt="">
<h1>photoRx</h1>
<p>Paste the access token: the part after <code>?token=</code> in the address <code>photorx serve</code> printed.</p>
<form method="get" action="">
<input name="token" type="password" autocomplete="current-password" autocapitalize="off" spellcheck="false" placeholder="Access token" required autofocus>
<button type="submit">Open</button>
</form>
</main></body></html>
"#;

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
];

async fn check_token(st: &Shared, req: Request, next: Next) -> Response {
    if let Some(token) = &st.token {
        let from_cookie = cookie_token(req.headers()).is_some_and(|t| same_secret(&t, token));
        let public = PUBLIC.contains(&req.uri().path());
        if !from_cookie && !public {
            if query_token(&req).is_some_and(|t| same_secret(&t, token)) {
                let cookie = format!(
                    "{TOKEN_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000"
                );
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
            if wants_html(&req) {
                return (
                    StatusCode::UNAUTHORIZED,
                    [
                        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                        (header::CACHE_CONTROL, "no-store"),
                    ],
                    SIGN_IN,
                )
                    .into_response();
            }
            return (
                StatusCode::UNAUTHORIZED,
                "photorx: access token required. Open the URL printed by `photorx serve` \
                 (it ends in ?token=...).\n",
            )
                .into_response();
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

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
