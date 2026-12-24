//! The scanner (SPEC 3.4, step 1): stat-only walks that bring the index in
//! line with the library on disk.
//!
//! Built for big libraries (hundreds of thousands of photos in as many
//! folders, on disks where one full scan takes half an hour):
//!
//! - It runs on a database connection of its own, so the app keeps
//!   answering throughout (WAL lets readers carry on while it writes). It
//!   reads a batch of folders from disk first and then writes them in one
//!   quick transaction, so the write lock is held for milliseconds however
//!   slow the disk, and a decision saved mid-scan barely waits.
//! - It walks breadth first, so the top of the folder tree shows up within
//!   seconds and fills in downward.
//! - It can cover part of the library (a `Scope`): one folder, or a folder
//!   and everything below it, for the changes the watcher reports.
//!
//! The library is only ever read here: `read_dir` lists folders and
//! `metadata` stats files. Nothing is opened for writing.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};

use crate::media;

/// Folders read from disk are written in a batch once they hold this many
/// rows, or this much time has passed, whichever comes first.
const BATCH_ROWS: usize = 2_000;
const BATCH_TIME: Duration = Duration::from_millis(200);
/// Rows per transaction at most, for a folder of very many photos.
const BIG_FOLDER: usize = 5_000;

/// What a scan found, for the log and `/api/status`.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Report {
    /// Whether it covered the whole library.
    pub full: bool,
    pub folders: u64,
    pub photos: u64,
    /// Photos the index knew about that this scan did not find.
    pub newly_missing: u64,
    /// Photos found under a new path and relinked to their old row, so
    /// their decisions followed them (a rename or a move).
    pub moved: u64,
    /// Photos seen for the first time.
    pub added: u64,
    /// Photos that were missing and are back (a folder included again, a
    /// drive mounted again).
    pub restored: u64,
    /// Paths skipped because they are not valid UTF-8.
    pub skipped: u64,
    pub millis: u64,
}

/// Which part of the library a scan covers. Paths are relative to the
/// library root, with `/` between folders; "" is the root.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// A folder and everything below it. `Tree("")` is a full scan.
    Tree(String),
    /// One folder's own photos, not its subfolders.
    Folder(String),
}

impl Scope {
    /// The whole library.
    pub fn all() -> Self {
        Scope::Tree(String::new())
    }

    fn path(&self) -> &str {
        match self {
            Scope::Tree(p) | Scope::Folder(p) => p,
        }
    }
}

/// What the caller wants to hear about during a scan. Each method has a
/// default that does nothing, so `&mut ()` serves where nothing does.
pub trait Hooks {
    /// Leave this folder (an absolute path) and everything in it out.
    fn skip(&self, _dir: &Path) -> bool {
        false
    }
    /// About to read this folder. The watcher starts watching it here,
    /// before the read, so no change made after the read goes unseen.
    fn entering(&mut self, _dir: &Path) {}
    /// A batch was committed; the totals so far.
    fn committed(&mut self, _folders: u64, _photos: u64) {}
}

impl Hooks for () {}

/// The kind of photo a file name names, or None for files we do not list.
/// Every kind `kind_of` gives, as the database and the GUI name them.
pub const KINDS: &[&str] = &[
    "jpeg", "raf", "cr2", "dng", "png", "webp", "avif", "tiff", "bmp", "psd", "glrx", "phrx",
    "snrx",
];

pub fn kind_of(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match ext.as_str() {
        "jpg" | "jpeg" => "jpeg",
        "raf" => "raf",
        "cr2" => "cr2",
        // Adobe's open raw format: phones and some cameras write it (D-60).
        "dng" => "dng",
        "png" => "png",
        "webp" => "webp",
        "tif" | "tiff" => "tiff",
        "bmp" => "bmp",
        "avif" => "avif",
        // Photoshop, and its large-document variant.
        "psd" | "psb" => "psd",
        // glitchRx projects, shown by their finished picture (D-26).
        "glrx" => "glrx",
        // photoRx projects (D-57): shown the same way, and open in edit mode.
        "phrx" => "phrx",
        // scanRx's film frames: shown by their positive's preview, and
        // edited from the positive.
        "snrx" => "snrx",
        _ => return None,
    })
}

/// Directories never worth descending into: hidden ones, and the
/// thumbnail folders some NAS systems scatter around.
fn skip_dir(name: &str) -> bool {
    name.starts_with('.') || name == "@eaDir" || name == "#recycle"
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The folder a relative path is in ("" for the root's own entries).
fn parent_of(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(p, _)| p)
}

/// Whether `path` is the folder `dir` or inside it. "" holds everything.
fn within(path: &str, dir: &str) -> bool {
    dir.is_empty()
        || path == dir
        || (path.len() > dir.len() && path.starts_with(dir) && path.as_bytes()[dir.len()] == b'/')
}

/// Sort the scopes and drop the ones another covers.
pub fn simplify(mut scopes: Vec<Scope>) -> Vec<Scope> {
    scopes.sort();
    scopes.dedup();
    let trees: Vec<String> = scopes
        .iter()
        .filter_map(|s| match s {
            Scope::Tree(p) => Some(p.clone()),
            Scope::Folder(_) => None,
        })
        .collect();
    scopes.retain(|s| {
        !trees.iter().any(|t| match s {
            Scope::Tree(p) => p != t && within(p, t),
            Scope::Folder(p) => within(p, t),
        })
    });
    scopes
}

/// Turn paths the watcher saw change into scopes. A path that is a folder
/// now, or was one in the index, is rescanned whole: it may be new,
/// renamed or gone. Any other path is a file, so its folder is rescanned.
pub fn resolve(conn: &Connection, root: &Path, changed: &[String]) -> Result<Vec<Scope>> {
    let mut known = conn.prepare_cached("SELECT 1 FROM folders WHERE path = ?1")?;
    let mut out = Vec::with_capacity(changed.len());
    for rel in changed {
        let is_dir = fs::symlink_metadata(root.join(rel)).is_ok_and(|m| m.is_dir());
        if is_dir || known.exists([rel])? {
            out.push(Scope::Tree(rel.clone()));
        } else {
            out.push(Scope::Folder(parent_of(rel).to_string()));
        }
    }
    Ok(simplify(out))
}

/// Bring the index in line with the disk, for the given parts of the
/// library. Photos in a scope that are no longer found are marked missing,
/// never deleted, and moves are relinked (SPEC 3.4, steps 1 and 4).
pub fn scan(
    conn: &Connection,
    root: &Path,
    scopes: &[Scope],
    hooks: &mut dyn Hooks,
) -> Result<Report> {
    let started = Instant::now();
    let scopes = simplify(scopes.to_vec());
    let mut s = Scanner {
        conn,
        root,
        // Every row this scan touches gets this stamp; rows in its scopes
        // left with an older one were not found. Millisecond resolution,
        // and never equal to the previous scan's, which took longer.
        stamp: now_ms(),
        hooks,
        report: Report {
            full: scopes == [Scope::all()],
            ..Report::default()
        },
        ids: HashMap::new(),
        pending: Vec::new(),
        pending_rows: 0,
        last_flush: Instant::now(),
    };
    let result = s.run(&scopes);
    if result.is_err() && !conn.is_autocommit() {
        let _ = conn.execute_batch("ROLLBACK");
    }
    result?;
    let mut report = s.report;
    report.millis = started.elapsed().as_millis() as u64;
    Ok(report)
}

/// One scan's working state.
struct Scanner<'a> {
    conn: &'a Connection,
    root: &'a Path,
    stamp: i64,
    hooks: &'a mut dyn Hooks,
    report: Report,
    /// Folder ids by relative path: parents for the folders below them.
    ids: HashMap<String, i64>,
    /// Folders read from disk and not yet written, and their rows.
    pending: Vec<Listing>,
    pending_rows: usize,
    last_flush: Instant,
}

/// One folder as read from disk, waiting to be written.
struct Listing {
    rel: String,
    photos: Vec<Found>,
}

struct Found {
    rel: String,
    name: String,
    kind: &'static str,
    size: i64,
    mtime_ns: i64,
}

impl Scanner<'_> {
    fn run(&mut self, scopes: &[Scope]) -> Result<()> {
        // Missing photos in the scopes now, to tell how many come back.
        let missing_before = self.count_missing(scopes, i64::MAX)?;
        for scope in scopes {
            let rel = scope.path();
            if self.left_out(rel) || !self.root.join(rel).is_dir() {
                continue; // gone: only the missing marks below apply
            }
            match scope {
                Scope::Folder(_) => {
                    if let Some((listing, _)) = self.visit(rel) {
                        self.push(listing)?;
                    }
                }
                Scope::Tree(_) => {
                    // Breadth first: every folder at one depth before any
                    // below it.
                    let mut queue = VecDeque::from([rel.to_string()]);
                    while let Some(rel) = queue.pop_front() {
                        if let Some((listing, children)) = self.visit(&rel) {
                            self.push(listing)?;
                            queue.extend(children);
                        }
                    }
                }
            }
        }
        self.flush()?;

        // Reconcile, in one short transaction of its own.
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let stamp = self.stamp;
        for scope in scopes {
            let sql = format!(
                "UPDATE photos SET missing_since = ?1
                 WHERE last_seen < ?1 AND missing_since IS NULL AND {}",
                in_scope(scope)
            );
            self.conn
                .prepare_cached(&sql)?
                .execute(params![stamp, scope.path()])?;
        }
        let moved = relink_moves(self.conn, self.root, stamp, &|p| self.left_out(p))?;
        self.report.moved = moved;
        self.report.added = self.conn.query_row(
            "SELECT count(*) FROM photos WHERE first_seen = ?1 AND missing_since IS NULL",
            [stamp],
            |r| r.get::<_, i64>(0),
        )? as u64;
        self.report.newly_missing = self.conn.query_row(
            "SELECT count(*) FROM photos WHERE missing_since = ?1",
            [stamp],
            |r| r.get::<_, i64>(0),
        )? as u64;
        // Those missing before and not now came back, or moved (counted
        // apart, by `relink_moves`).
        let still_missing = self.count_missing(scopes, stamp)?;
        self.report.restored = missing_before
            .saturating_sub(still_missing)
            .saturating_sub(self.report.moved);
        self.conn.execute_batch("COMMIT")?;
        Ok(())
    }

    /// Photos in the scopes that went missing before `before`.
    fn count_missing(&self, scopes: &[Scope], before: i64) -> Result<u64> {
        let mut n = 0;
        for scope in scopes {
            let sql = format!(
                "SELECT count(*) FROM photos
                 WHERE missing_since IS NOT NULL AND missing_since < ?1 AND {}",
                in_scope(scope)
            );
            n += self
                .conn
                .prepare_cached(&sql)?
                .query_row(params![before, scope.path()], |r| r.get::<_, i64>(0))?
                as u64;
        }
        Ok(n)
    }

    /// Whether a scope lies in a folder the scan never enters (hidden, a
    /// NAS thumbnail folder, or one the caller skips).
    fn left_out(&self, rel: &str) -> bool {
        let mut abs = self.root.to_path_buf();
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            abs.push(part);
            if skip_dir(part) || self.hooks.skip(&abs) {
                return true;
            }
        }
        false
    }

    /// Read one folder from disk (no database): its photos, and its
    /// subfolders (relative paths, by name). None if it cannot be read.
    fn visit(&mut self, rel: &str) -> Option<(Listing, Vec<String>)> {
        let abs = self.root.join(rel);
        self.hooks.entering(&abs);
        // An unreadable folder is passed over, not fatal; its photos are
        // then marked missing, as if it were gone.
        let entries = fs::read_dir(&abs).ok()?;
        self.report.folders += 1;

        let mut children = Vec::new();
        let mut photos = Vec::new();
        for entry in entries.flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                self.report.skipped += 1;
                continue;
            };
            // The type comes with the listing on most filesystems, so this
            // costs no extra disk access. Symlinks are neither, and are
            // not followed.
            let Ok(ft) = entry.file_type() else { continue };
            let child = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            if ft.is_dir() {
                if !skip_dir(&name) && !self.hooks.skip(&entry.path()) {
                    children.push(child);
                }
                continue;
            }
            if !ft.is_file() {
                continue;
            }
            let Some(kind) = kind_of(&name) else { continue };
            let Ok(meta) = entry.metadata() else { continue };
            let mtime_ns = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);
            photos.push(Found {
                rel: child,
                name,
                kind,
                size: meta.len() as i64,
                mtime_ns,
            });
        }
        self.report.photos += photos.len() as u64;
        // Natural order is the browser's job; this only keeps the walk the
        // same from scan to scan.
        children.sort();
        let listing = Listing {
            rel: rel.to_string(),
            photos,
        };
        Some((listing, children))
    }

    /// Queue a folder for writing; write the queue if it is big or old
    /// enough.
    fn push(&mut self, listing: Listing) -> Result<()> {
        self.pending_rows += 1 + listing.photos.len();
        self.pending.push(listing);
        if self.pending_rows >= BATCH_ROWS || self.last_flush.elapsed() >= BATCH_TIME {
            self.flush()?;
        }
        Ok(())
    }

    /// Write the queued folders and their photos. The disk was read
    /// beforehand, so the write lock is held only for the writing itself:
    /// a few milliseconds per batch, however slow the disk.
    fn flush(&mut self) -> Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        // IMMEDIATE takes the write lock now, so the batch never has to
        // upgrade a read to a write (which can fail outright under WAL).
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let mut written = 0;
        for listing in std::mem::take(&mut self.pending) {
            let id = self.folder_id(&listing.rel)?;
            for p in &listing.photos {
                if p.kind == "phrx" {
                    self.follow_project(p)?;
                }
                // A file whose size and mtime are unchanged keeps its
                // fingerprint (and so its cached thumbnails); a changed
                // file loses it.
                self.conn
                    .prepare_cached(
                        "INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
                         ON CONFLICT (path) DO UPDATE SET
                             folder_id = excluded.folder_id,
                             kind = excluded.kind,
                             fingerprint = CASE WHEN photos.size = excluded.size
                                                 AND photos.mtime_ns = excluded.mtime_ns
                                                THEN photos.fingerprint END,
                             header_at = CASE WHEN photos.size = excluded.size
                                               AND photos.mtime_ns = excluded.mtime_ns
                                              THEN photos.header_at END,
                             size = excluded.size,
                             mtime_ns = excluded.mtime_ns,
                             last_seen = excluded.last_seen,
                             missing_since = NULL",
                    )?
                    .execute(params![id, p.rel, p.name, p.kind, p.size, p.mtime_ns, self.stamp])?;
                written += 1;
                // Even a folder of 200,000 photos lets others in now and
                // then. (Part of it may show before the rest; only then.)
                if written % BIG_FOLDER == 0 {
                    self.conn.execute_batch("COMMIT; BEGIN IMMEDIATE")?;
                }
            }
        }
        self.conn.execute_batch("COMMIT")?;
        self.pending_rows = 0;
        self.last_flush = Instant::now();
        self.hooks
            .committed(self.report.folders, self.report.photos);
        Ok(())
    }

    /// A project whose file is another version now opens as saved there.
    fn follow_project(&self, p: &Found) -> Result<()> {
        let id: Option<i64> = self
            .conn
            .query_row("SELECT id FROM photos WHERE path = ?1", [&p.rel], |r| {
                r.get(0)
            })
            .optional()?;
        if let Some(id) = id {
            let abs = self.root.join(&p.rel);
            crate::db::follow_project(self.conn, id, &abs.to_string_lossy(), p.size, p.mtime_ns)?;
        }
        Ok(())
    }

    /// The id of a folder, writing it (and any ancestors not yet written in
    /// this scan) first. Breadth first, a folder's parent was always
    /// written before it.
    fn folder_id(&mut self, rel: &str) -> Result<i64> {
        if let Some(&id) = self.ids.get(rel) {
            return Ok(id);
        }
        let parent = match rel {
            "" => None,
            _ => Some(self.folder_id(parent_of(rel))?),
        };
        let id: i64 = self
            .conn
            .prepare_cached(
                "INSERT INTO folders (path, parent_id, last_seen) VALUES (?1, ?2, ?3)
                 ON CONFLICT (path) DO UPDATE SET parent_id = excluded.parent_id,
                                                  last_seen = excluded.last_seen
                 RETURNING id",
            )?
            .query_row(params![rel, parent, self.stamp], |r| r.get(0))?;
        self.ids.insert(rel.to_string(), id);
        Ok(id)
    }
}

/// The SQL condition for "this photo is in the scope", with the scope's
/// path as ?2. A folder's descendants are the paths from "dir/" up to (not
/// including) "dir0": '0' is the character after '/'.
fn in_scope(scope: &Scope) -> &'static str {
    match scope {
        // The whole library, but never a project opened from outside it
        // (an absolute path, db::LOOSE_FOLDER): no scan sees those files.
        Scope::Tree(p) if p.is_empty() => "?2 = '' AND substr(path, 1, 1) <> '/'",
        Scope::Tree(_) => {
            "folder_id IN (SELECT id FROM folders
                           WHERE path = ?2 OR (path >= ?2 || '/' AND path < ?2 || '0'))"
        }
        Scope::Folder(_) => "folder_id = (SELECT id FROM folders WHERE path = ?2)",
    }
}

/// Reconcile (SPEC 3.4, step 4): a file that appeared in this scan and
/// matches a photo that is missing is that photo, renamed or moved. The old
/// row (its id, and so its decisions) takes the new path, and the row the
/// scan just made for the new path is dropped.
///
/// The match: same size, then the fingerprint if the old row has one (only
/// files that were ever shown have one), otherwise the same modification
/// time to the nanosecond, which `mv` and renames keep. A file matching a
/// photo that is still on disk is a duplicate and is left alone, since only
/// missing rows are candidates.
///
/// Candidates are looked up in hash maps, so relinking a renamed folder of 200,000
/// photos is as quick as one.
///
/// Photos in folders the scan leaves out (`left_out`: an excluded folder,
/// D-38) are missing only because they are not looked at; their files are
/// still there, so they are never candidates.
fn relink_moves(
    conn: &Connection,
    root: &Path,
    stamp: i64,
    left_out: &dyn Fn(&str) -> bool,
) -> Result<u64> {
    #[allow(clippy::type_complexity)]
    let fresh: Vec<(i64, i64, String, String, String, i64, i64)> = conn
        .prepare(
            "SELECT p.id, p.folder_id, p.path, p.name, p.kind, p.size, p.mtime_ns
             FROM photos p
             WHERE p.first_seen = ?1 AND p.missing_since IS NULL
               AND substr(p.path, 1, 1) <> '/'
             ORDER BY p.id",
        )?
        .query_map([stamp], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    if fresh.is_empty() {
        return Ok(0);
    }

    // Missing photos, by size, then by fingerprint where they have one and
    // by mtime where they do not. Each list is reversed, so popping takes
    // the oldest row first.
    #[derive(Default)]
    struct BySize {
        by_fp: HashMap<Vec<u8>, Vec<i64>>,
        by_mtime: HashMap<i64, Vec<i64>>,
    }
    let mut missing: HashMap<i64, BySize> = HashMap::new();
    {
        let mut q = conn.prepare(
            "SELECT p.id, p.size, p.mtime_ns, p.fingerprint, p.folder_id, f.path
             FROM photos p JOIN folders f ON f.id = p.folder_id
             WHERE p.missing_since IS NOT NULL ORDER BY p.id DESC",
        )?;
        let mut rows = q.query([])?;
        // Whether each folder is left out, worked out once per folder.
        let mut folder_left_out: HashMap<i64, bool> = HashMap::new();
        while let Some(r) = rows.next()? {
            let (id, size, mtime): (i64, i64, i64) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let folder: i64 = r.get(4)?;
            let out = match folder_left_out.get(&folder) {
                Some(&out) => out,
                None => {
                    let out = left_out(&r.get::<_, String>(5)?);
                    folder_left_out.insert(folder, out);
                    out
                }
            };
            if out {
                continue;
            }
            let entry = missing.entry(size).or_default();
            match r.get::<_, Option<Vec<u8>>>(3)? {
                Some(fp) => entry.by_fp.entry(fp).or_default().push(id),
                None => entry.by_mtime.entry(mtime).or_default().push(id),
            }
        }
    }
    if missing.is_empty() {
        return Ok(0);
    }

    let mut moved = 0;
    for (new_id, folder_id, path, name, kind, size, mtime_ns) in fresh {
        let Some(bucket) = missing.get_mut(&size) else {
            continue;
        };
        // The fingerprint reads the file, so only when a candidate has one.
        let mut old = None;
        if !bucket.by_fp.is_empty()
            && let Ok(fp) = media::fingerprint(&root.join(&path))
        {
            old = bucket.by_fp.get_mut(fp.as_slice()).and_then(Vec::pop);
        }
        if old.is_none() {
            old = bucket.by_mtime.get_mut(&mtime_ns).and_then(Vec::pop);
        }
        let Some(old) = old else { continue };
        // The new row has no decisions yet (it is this scan's), so dropping
        // it loses nothing. It must go first: paths are unique.
        conn.execute("DELETE FROM photos WHERE id = ?1", [new_id])?;
        conn.execute(
            "UPDATE photos SET folder_id = ?2, path = ?3, name = ?4, kind = ?5,
                    mtime_ns = ?6, last_seen = ?7, missing_since = NULL
             WHERE id = ?1",
            params![old, folder_id, path, name, kind, mtime_ns, stamp],
        )?;
        moved += 1;
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use std::fs;
    use std::path::PathBuf;
    use walkdir::WalkDir;

    /// A scratch library and an in-memory index. Files hold text, not
    /// images: the scanner only stats them.
    struct Fixture {
        root: PathBuf,
        conn: Connection,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("photorx-scan-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("sub")).unwrap();
            Fixture {
                root,
                conn: db::open_in_memory().unwrap(),
            }
        }
        fn write(&self, rel: &str, body: &str) {
            fs::write(self.root.join(rel), body).unwrap();
        }
        fn scan(&mut self) -> Report {
            self.scan_part(&[Scope::all()])
        }
        fn scan_part(&mut self, scopes: &[Scope]) -> Report {
            // Distinct stamps even on a fast machine.
            std::thread::sleep(std::time::Duration::from_millis(2));
            scan(&self.conn, &self.root, scopes, &mut ()).unwrap()
        }
        fn mkdir(&self, rel: &str) {
            fs::create_dir_all(self.root.join(rel)).unwrap();
        }
        fn id_of(&self, rel: &str) -> Option<i64> {
            self.conn
                .query_row(
                    "SELECT id FROM photos WHERE path = ?1 AND missing_since IS NULL",
                    [rel],
                    |r| r.get(0),
                )
                .ok()
        }
        fn pick(&mut self, id: i64) {
            let patch: db::DecisionPatch = serde_json::from_str(r#"{"flag": 1}"#).unwrap();
            db::update_decision(&mut self.conn, id, &patch, 0).unwrap();
        }
        fn flag(&self, id: i64) -> i64 {
            self.conn
                .query_row(
                    "SELECT flag FROM decisions WHERE photo_id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .unwrap_or(0)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = set_read_only(&self.root, false);
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// chmod the whole tree read-only (or back), to prove the scanner never
    /// needs to write to the library.
    fn set_read_only(dir: &Path, ro: bool) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        for e in WalkDir::new(dir).contents_first(!ro) {
            let e = e?;
            let mode = match (e.file_type().is_dir(), ro) {
                (true, true) => 0o555,
                (true, false) => 0o755,
                (false, true) => 0o444,
                (false, false) => 0o644,
            };
            fs::set_permissions(e.path(), fs::Permissions::from_mode(mode))?;
        }
        Ok(())
    }

    /// A project saved on another computer opens as saved there; one only
    /// copied, or saved by photoRx itself, keeps what was changed since. A
    /// photo's edit lives only here, so its file changing never drops it.
    #[test]
    fn a_project_saved_elsewhere_loses_the_edit_held_here() {
        let mut f = Fixture::new("project");
        for rel in ["p.phrx", "sub/p.phrx", "a.jpg"] {
            f.write(rel, "version 1");
        }
        f.scan();
        let ids = ["p.phrx", "sub/p.phrx", "a.jpg"].map(|r| f.id_of(r).unwrap());
        let held = |f: &Fixture| ids.map(|id| db::edit(&f.conn, id).unwrap().is_some());
        for id in ids {
            db::set_edit(&f.conn, id, None, Some(("[[step]]", None)), 1).unwrap();
            let fp = media::fingerprint(&f.root.join("p.phrx")).unwrap();
            f.conn
                .execute(
                    "UPDATE photos SET fingerprint = ?1 WHERE id = ?2",
                    params![fp, id],
                )
                .unwrap();
        }
        // Copied over by the same version: a new time, nothing else.
        std::thread::sleep(Duration::from_millis(5));
        f.write("p.phrx", "version 1");
        f.scan();
        assert_eq!(held(&f), [true; 3]);
        // Save over from here, then changed again: that change stays.
        f.write("p.phrx", "version 2, saved here");
        let path = f.root.join("p.phrx");
        let (size, mtime_ns) = crate::edit::save::stamp(&path).unwrap();
        let record = db::Written {
            path: path.to_string_lossy().into_owned(),
            photo_id: ids[0],
            kind: "phrx".into(),
            settings: None,
            with_setlist: false,
            size,
            mtime_ns,
            saved_at: 1,
        };
        db::record_written(&f.conn, &record).unwrap();
        f.scan();
        assert_eq!(held(&f), [true; 3]);
        // Another version from elsewhere: only that file's edit goes, not
        // the one of the same name in another folder.
        f.write("p.phrx", "version 3, from the print computer");
        f.write("a.jpg", "another picture");
        f.scan();
        assert_eq!(held(&f), [false, true, true]);
    }

    /// A project opened from outside the library (D-86) is no file the
    /// scan can see: a whole-library scan neither marks it missing nor
    /// takes it for a moved photo.
    #[test]
    fn a_loose_project_is_left_alone() {
        let mut f = Fixture::new("loose");
        f.write("a.jpg", "photo a");
        f.scan();
        let loose =
            db::open_loose(&f.conn, "/elsewhere/Desktop/edit.phrx", "edit.phrx", 7, 1).unwrap();
        f.write("sub/b.jpg", "photo b");
        let r = f.scan();
        assert_eq!(r.newly_missing, 0);
        let missing: Option<i64> = f
            .conn
            .query_row(
                "SELECT missing_since FROM photos WHERE id = ?1",
                [loose],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(missing, None);
        // Not in the folder tree either.
        let folder: i64 = f
            .conn
            .query_row("SELECT folder_id FROM photos WHERE id = ?1", [loose], |r| {
                r.get(0)
            })
            .unwrap();
        let index = crate::folders::Index::from_conn(&f.conn, (0, 0)).unwrap();
        assert!(index.get(folder).is_none());
    }

    #[test]
    fn rename_keeps_decisions() {
        let mut f = Fixture::new("rename");
        f.write("a.jpg", "photo a");
        f.scan();
        let id = f.id_of("a.jpg").unwrap();
        f.pick(id);
        fs::rename(f.root.join("a.jpg"), f.root.join("b.jpg")).unwrap();
        let r = f.scan();
        assert_eq!((r.moved, r.newly_missing), (1, 0));
        assert_eq!(f.id_of("b.jpg"), Some(id));
        assert_eq!(f.flag(id), 1);
    }

    #[test]
    fn move_to_another_folder_keeps_decisions() {
        let mut f = Fixture::new("move");
        f.write("a.jpg", "photo a");
        f.scan();
        let id = f.id_of("a.jpg").unwrap();
        f.pick(id);
        fs::rename(f.root.join("a.jpg"), f.root.join("sub/a.jpg")).unwrap();
        assert_eq!(f.scan().moved, 1);
        assert_eq!(f.id_of("sub/a.jpg"), Some(id));
        assert_eq!(f.flag(id), 1);
    }

    #[test]
    fn move_is_confirmed_by_fingerprint_when_known() {
        let mut f = Fixture::new("fp");
        f.write("a.jpg", "photo a");
        f.scan();
        let id = f.id_of("a.jpg").unwrap();
        let fp = media::fingerprint(&f.root.join("a.jpg")).unwrap().to_vec();
        f.conn
            .execute(
                "UPDATE photos SET fingerprint = ?1 WHERE id = ?2",
                params![fp, id],
            )
            .unwrap();
        // A copy and delete (new mtime), same bytes: still the same photo.
        fs::remove_file(f.root.join("a.jpg")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        f.write("sub/c.jpg", "photo a");
        assert_eq!(f.scan().moved, 1);
        assert_eq!(f.id_of("sub/c.jpg"), Some(id));
        // Same size, different bytes: not the same photo.
        fs::remove_file(f.root.join("sub/c.jpg")).unwrap();
        f.write("d.jpg", "photo b");
        let r = f.scan();
        assert_eq!((r.moved, r.newly_missing), (0, 1));
        assert_ne!(f.id_of("d.jpg"), Some(id));
    }

    #[test]
    fn delete_then_restore_brings_decisions_back() {
        let mut f = Fixture::new("restore");
        f.write("a.jpg", "photo a");
        f.scan();
        let id = f.id_of("a.jpg").unwrap();
        f.pick(id);
        // Gone (say, a drive unmounted)...
        fs::remove_file(f.root.join("a.jpg")).unwrap();
        let r = f.scan();
        assert_eq!(r.newly_missing, 1);
        assert_eq!(f.id_of("a.jpg"), None);
        // ...missing, not forgotten: the decision row is still there.
        assert_eq!(f.flag(id), 1);
        // Back at the same path: the same row, decisions and all.
        f.write("a.jpg", "photo a");
        f.scan();
        assert_eq!(f.id_of("a.jpg"), Some(id));
        assert_eq!(f.flag(id), 1);
    }

    #[test]
    fn duplicate_is_a_new_photo() {
        let mut f = Fixture::new("dup");
        f.write("a.jpg", "photo a");
        f.scan();
        let id = f.id_of("a.jpg").unwrap();
        f.pick(id);
        fs::copy(f.root.join("a.jpg"), f.root.join("sub/a-copy.jpg")).unwrap();
        let r = f.scan();
        assert_eq!((r.moved, r.added), (0, 1));
        let copy = f.id_of("sub/a-copy.jpg").unwrap();
        assert_ne!(copy, id);
        assert_eq!((f.flag(id), f.flag(copy)), (1, 0));
    }

    #[test]
    fn scans_a_read_only_library() {
        let mut f = Fixture::new("ro");
        f.write("a.jpg", "photo a");
        f.write("sub/b.png", "photo b");
        set_read_only(&f.root, true).unwrap();
        let r = f.scan();
        assert_eq!(r.photos, 2);
        assert!(media::fingerprint(&f.root.join("sub/b.png")).is_ok());
    }

    #[test]
    fn a_folder_scope_leaves_the_rest_alone() {
        let mut f = Fixture::new("folder-scope");
        f.write("a.jpg", "photo a");
        f.write("sub/b.jpg", "photo b");
        f.scan();
        fs::remove_file(f.root.join("a.jpg")).unwrap();
        fs::remove_file(f.root.join("sub/b.jpg")).unwrap();
        f.write("sub/c.jpg", "photo c, new");
        // Only sub/ is looked at: a.jpg is still believed present.
        let r = f.scan_part(&[Scope::Folder("sub".into())]);
        assert_eq!((r.added, r.newly_missing, r.full), (1, 1, false));
        assert!(f.id_of("a.jpg").is_some());
        assert!(f.id_of("sub/c.jpg").is_some());
        // The full scan catches up.
        assert_eq!(f.scan().newly_missing, 1);
    }

    #[test]
    fn a_tree_scope_finds_new_folders_and_lost_ones() {
        let mut f = Fixture::new("tree-scope");
        f.mkdir("sub/old/deep");
        f.write("sub/old/deep/a.jpg", "photo a");
        f.scan();
        // A new nested folder, and the old one gone.
        f.mkdir("sub/new/deeper");
        f.write("sub/new/deeper/b.jpg", "photo b");
        fs::remove_dir_all(f.root.join("sub/old")).unwrap();
        let r = f.scan_part(&[Scope::Tree("sub/new".into()), Scope::Tree("sub/old".into())]);
        assert_eq!((r.added, r.newly_missing), (1, 1));
        assert!(f.id_of("sub/new/deeper/b.jpg").is_some());
    }

    #[test]
    fn a_renamed_folder_keeps_its_decisions() {
        let mut f = Fixture::new("rename-folder");
        f.mkdir("sub/2024");
        f.write("sub/2024/a.jpg", "photo a");
        f.write("sub/2024/b.jpg", "photo b");
        f.scan();
        let a = f.id_of("sub/2024/a.jpg").unwrap();
        f.pick(a);
        fs::rename(f.root.join("sub/2024"), f.root.join("sub/2024 trip")).unwrap();
        // As the watcher reports it: the old path and the new one.
        let changed = vec!["sub/2024".to_string(), "sub/2024 trip".to_string()];
        let scopes = resolve(&f.conn, &f.root, &changed).unwrap();
        assert_eq!(
            scopes,
            vec![
                Scope::Tree("sub/2024".into()),
                Scope::Tree("sub/2024 trip".into())
            ]
        );
        let r = f.scan_part(&scopes);
        assert_eq!((r.moved, r.newly_missing), (2, 0));
        assert_eq!(f.id_of("sub/2024 trip/a.jpg"), Some(a));
        assert_eq!(f.flag(a), 1);
    }

    #[test]
    fn a_file_change_resolves_to_its_folder() {
        let mut f = Fixture::new("resolve");
        f.write("sub/a.jpg", "photo a");
        f.scan();
        let changed = vec![
            "sub/a.jpg".to_string(),
            "sub/gone.jpg".to_string(),
            "b.jpg".to_string(),
        ];
        assert_eq!(
            resolve(&f.conn, &f.root, &changed).unwrap(),
            vec![Scope::Folder("".into()), Scope::Folder("sub".into())]
        );
        // A folder covers its own files, and the root covers everything.
        assert_eq!(
            simplify(vec![
                Scope::Folder("sub".into()),
                Scope::Tree("sub".into()),
                Scope::Folder("subway".into()),
            ]),
            vec![Scope::Tree("sub".into()), Scope::Folder("subway".into())]
        );
        assert_eq!(
            simplify(vec![Scope::Tree("x/y".into()), Scope::all()]),
            vec![Scope::all()]
        );
    }

    /// Hooks that skip one folder and count commits.
    struct Counting {
        skip: PathBuf,
        entered: Vec<PathBuf>,
        commits: u32,
    }
    impl Hooks for Counting {
        fn skip(&self, dir: &Path) -> bool {
            dir == self.skip
        }
        fn entering(&mut self, dir: &Path) {
            self.entered.push(dir.to_path_buf());
        }
        fn committed(&mut self, _: u64, _: u64) {
            self.commits += 1;
        }
    }

    #[test]
    fn hooks_skip_and_hear_about_folders() {
        let f = Fixture::new("hooks");
        f.mkdir("sub/private");
        f.mkdir(".hidden");
        f.write("sub/private/x.jpg", "secret");
        f.write(".hidden/y.jpg", "hidden");
        f.write("sub/a.jpg", "photo a");
        let mut h = Counting {
            skip: f.root.join("sub/private"),
            entered: vec![],
            commits: 0,
        };
        let r = scan(&f.conn, &f.root, &[Scope::all()], &mut h).unwrap();
        assert_eq!((r.photos, r.folders), (1, 2));
        // Breadth first, root first; never the skipped or hidden folder.
        assert_eq!(h.entered, vec![f.root.clone(), f.root.join("sub")]);
        assert!(h.commits >= 1);
    }

    /// Hooks that leave out one folder, as an exclusion does.
    struct Excluding(PathBuf);
    impl Hooks for Excluding {
        fn skip(&self, dir: &Path) -> bool {
            dir == self.0
        }
    }

    #[test]
    fn an_excluded_folder_keeps_its_decisions_and_its_photos() {
        let mut f = Fixture::new("exclude");
        f.mkdir("sub/deep");
        f.write("sub/deep/a.jpg", "photo a");
        f.scan();
        let id = f.id_of("sub/deep/a.jpg").unwrap();
        f.pick(id);
        // Excluded: hidden (missing), decision kept.
        let mut out = Excluding(f.root.join("sub"));
        std::thread::sleep(std::time::Duration::from_millis(2));
        let r = scan(&f.conn, &f.root, &[Scope::Tree("sub".into())], &mut out).unwrap();
        assert_eq!(r.newly_missing, 1);
        assert_eq!(f.id_of("sub/deep/a.jpg"), None);
        // A copy elsewhere with the same size and mtime is not a move of
        // it: the original is still on disk, only not looked at.
        let copy = f.root.join("b.jpg");
        fs::copy(f.root.join("sub/deep/a.jpg"), &copy).unwrap();
        let mtime = fs::metadata(f.root.join("sub/deep/a.jpg"))
            .unwrap()
            .modified()
            .unwrap();
        fs::File::options()
            .write(true)
            .open(&copy)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let r = scan(&f.conn, &f.root, &[Scope::all()], &mut out).unwrap();
        assert_eq!((r.added, r.moved), (1, 0));
        // Included again: the same photo, decision and all.
        let r = f.scan_part(&[Scope::Tree("sub".into())]);
        assert_eq!((r.newly_missing, r.restored), (0, 1));
        assert_eq!(f.id_of("sub/deep/a.jpg"), Some(id));
        assert_eq!(f.flag(id), 1);
    }

    #[test]
    fn kinds() {
        assert_eq!(kind_of("DSCF5390.RAF"), Some("raf"));
        assert_eq!(kind_of("_MG_1013.CR2"), Some("cr2"));
        assert_eq!(kind_of("IMG_2019.dng"), Some("dng"));
        assert_eq!(kind_of("a.JPEG"), Some("jpeg"));
        assert_eq!(kind_of("a.tif"), Some("tiff"));
        assert_eq!(kind_of("IMG_1-glitch.GLRX"), Some("glrx"));
        assert_eq!(kind_of("DSCF0042-edit.phrx"), Some("phrx"));
        assert_eq!(kind_of("test-5-4.SNRX"), Some("snrx"));
        for name in [
            "a.jpg", "a.raf", "a.cr2", "a.png", "a.webp", "a.avif", "a.tif", "a.bmp", "a.psd",
            "a.psb", "a.glrx",
        ] {
            assert!(KINDS.contains(&kind_of(name).unwrap()), "{name}");
        }
        assert_eq!(kind_of("a.xmp"), None);
        assert_eq!(kind_of("noext"), None);
    }
}
