//! HTTP routes and the access token (SPEC 5 and 6).
//!
//! The token guard is glitchRx's (`crates/glitchrx-serve/src/api.rs`), kept
//! behaviorally identical: a cookie, or `?token=` once, which sets the
//! cookie and redirects to the clean URL.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::db::{self, DecisionPatch};
use crate::media::{self, Tier};
use crate::{assets, scan};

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

/// Run a scan on a blocking thread, unless one is already running.
pub fn start_scan(st: Shared) {
    if st.scanning.swap(true, Ordering::SeqCst) {
        st.rescan_pending.store(true, Ordering::SeqCst);
        return;
    }
    tokio::task::spawn_blocking(move || {
        // The data folder may sit inside the library; never index it.
        let exclude = st.data.canonicalize().ok();
        let result = {
            let mut db = st.db.lock().unwrap();
            scan::scan(&mut db, &st.library, exclude.as_deref())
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

/// The settings, and what the backups card shows.
#[derive(Serialize)]
struct SettingsView {
    settings: crate::settings::Settings,
    backups: BackupsView,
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
    SettingsView {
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

/// Change some settings: `{"auto_advance": true}`.
async fn patch_settings(
    State(st): State<Shared>,
    Json(patch): Json<serde_json::Map<String, serde_json::Value>>,
) -> ApiResult<Json<SettingsView>> {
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
