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
//! - A quick look (`Look::Quick`) reads only the folders whose modification
//!   time has changed since they were last read, and it looks at several at
//!   once: a library that did not change costs one question per folder.
//! - It walks breadth first, so the top of the folder tree shows up within
//!   seconds and fills in downward.
//! - It can cover part of the library (a `Scope`): one folder, or a folder
//!   and everything below it, for the changes the watcher reports.
//! - Such a change does not wait for a full scan under way: the full scan
//!   pauses between two folders while it is looked at (`Hooks::changes`).
//! - It can be stopped. What it found stays; nothing is marked missing,
//!   since it did not look everywhere.
//!
//! The library is only ever read here: `read_dir` lists folders and
//! `metadata` stats files. Nothing is opened for writing.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};

use crate::{media, moves};

/// Folders read from disk are written in a batch once they hold this many
/// rows, or this much time has passed, whichever comes first.
const BATCH_ROWS: usize = 2_000;
const BATCH_TIME: Duration = Duration::from_millis(200);
/// Rows per transaction at most, for a folder of very many photos.
const BIG_FOLDER: usize = 5_000;
/// Folders looked at together, and how many of them at any one moment.
const CHUNK: usize = 128;
const AT_ONCE: usize = 16;
/// How long after a change a folder's time, or a photo's, says for certain
/// that there was no other (`time_to_keep`).
const FOLDER_SETTLES: Duration = Duration::from_secs(3);
const FILE_SETTLES: Duration = Duration::from_secs(60);
/// Kept as the time of a folder that is not there (or is left out).
const GONE: i64 = -1;

/// How closely a scan looks.
#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    /// Into the folders whose modification time has changed since they
    /// were read, so into nothing when nothing was added, removed or
    /// renamed. A photo written over in place does not show.
    #[default]
    Quick,
    /// Into every folder, at every photo's size and time.
    Full,
}

/// What a scan found, for the log and `/api/status`.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Report {
    /// Whether it set out to cover the whole library.
    pub full: bool,
    pub look: Look,
    /// It was stopped before the end.
    pub stopped: bool,
    pub folders: u64,
    /// The folders it read, rather than knowing them by their time.
    pub read: u64,
    /// The photos in those.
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
    /// Folders found again whole under another name.
    pub renamed: Vec<moves::Renamed>,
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
    /// How many folders the index has in the part about to be scanned.
    fn known(&mut self, _folders: u64) {}
    /// Folders were looked at; the totals so far.
    fn committed(&mut self, _folders: u64, _photos: u64) {}
    /// A batch was written to the index.
    fn wrote(&mut self) {}
    /// Give up here (asked every few folders).
    fn stopped(&self) -> bool {
        false
    }
    /// The library is still there (asked before anything is marked missing):
    /// a drive pulled out halfway loses no photos.
    fn there(&self) -> bool {
        true
    }
    /// Changes elsewhere should be looked at now (asked every few folders).
    fn waiting(&self) -> bool {
        false
    }
    /// Look at them, with scans of their own on this connection. Nothing
    /// of the scan they interrupt is half written.
    fn changes(&mut self, _conn: &Connection) {}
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
pub fn skip_dir(name: &str) -> bool {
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
    look: Look,
    hooks: &mut dyn Hooks,
) -> Result<Report> {
    let started = Instant::now();
    let scopes = simplify(scopes.to_vec());
    let mut s = Scanner::new(conn, root, look, hooks);
    s.report.full = scopes == [Scope::all()];
    let result = s.run(&scopes);
    if result.is_err() && !conn.is_autocommit() {
        let _ = conn.execute_batch("ROLLBACK");
    }
    result?;
    let mut report = s.report;
    report.millis = started.elapsed().as_millis() as u64;
    Ok(report)
}

/// List files photoRx has just put in the library itself (an import), and
/// the folders it made for them, without looking at anything else there.
/// One that was in the library before and is gone is that photo again. How
/// many photos were listed.
pub fn land(
    conn: &Connection,
    root: &Path,
    folders: &[String],
    files: &[String],
    hooks: &mut dyn Hooks,
) -> Result<u64> {
    let mut s = Scanner::new(conn, root, Look::Quick, hooks);
    let result = s.land(folders, files);
    if result.is_err() && !conn.is_autocommit() {
        let _ = conn.execute_batch("ROLLBACK");
    }
    result
}

/// The time of a scan, which every row it touches gets: later than any
/// other's, however soon it follows.
fn new_stamp() -> i64 {
    static LAST: AtomicI64 = AtomicI64::new(0);
    let now = now_ms();
    let last = LAST
        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |l| Some(now.max(l + 1)))
        .unwrap_or(0);
    now.max(last + 1)
}

/// Do `f` to every item, some at a time: over a network each answer is
/// waited for, and the waits can overlap. The results are in the items'
/// order.
fn at_once<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if items.len() < 3 {
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while let Some(item) = {
            let i = next.fetch_add(1, Ordering::Relaxed);
            items.get(i).map(|item| (i, item))
        } {
            done.push((item.0, f(item.1)));
        }
        done
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..AT_ONCE.min(items.len()))
            .map(|_| s.spawn(work))
            .collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, r)| r).collect()
}

fn ns(t: std::io::Result<SystemTime>) -> i64 {
    t.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

/// One scan's working state.
struct Scanner<'a> {
    conn: &'a Connection,
    root: &'a Path,
    look: Look,
    stamp: i64,
    hooks: &'a mut dyn Hooks,
    report: Report,
    /// Folder ids by relative path: parents for the folders below them.
    ids: HashMap<String, i64>,
    /// The scope's folders as the index has them.
    known: HashMap<String, Known>,
    /// Folders read from disk and not yet written, and their rows.
    pending: Vec<Listing>,
    pending_rows: usize,
    last_flush: Instant,
    /// Photos seen for the first time.
    fresh: u64,
    // What waits for the end, when moves can be told from losses. A scan
    // that is stopped leaves it undone; the folders are then not known as
    // read, so the next scan reads them again.
    /// Folders some of whose photos were not found.
    lost_in: Vec<i64>,
    /// Folders that are not there, and whether that is certain (rather than
    /// that they could not be read).
    gone: Vec<(String, bool)>,
    /// Folders whose times may be kept once the above is written.
    later: Vec<(i64, Option<i64>)>,
    /// Whether the folders left out are on the disk, as asked about.
    out_there: RefCell<HashMap<PathBuf, bool>>,
}

/// A folder as the index has it.
#[derive(Default)]
struct Known {
    /// Its modification time when it was last read; none if it must be
    /// read again whatever its time says.
    mtime_ns: Option<i64>,
    /// Its subfolders' paths, not those known to be gone.
    children: Vec<String>,
}

/// One folder as read from disk, waiting to be written.
struct Listing {
    rel: String,
    photos: Vec<Found>,
    /// All of the folder was read, not only these files.
    whole: bool,
    /// Its time to keep, if it can be relied on.
    mtime_ns: Option<i64>,
    /// A subfolder the index has was not there.
    lost_folder: bool,
}

struct Found {
    rel: String,
    name: String,
    kind: &'static str,
    size: i64,
    mtime_ns: i64,
}

/// What `read_folder` finds: the photos, the subfolders' paths, how many
/// names it could not read, and whether it is sure to have seen everything.
struct Read {
    photos: Vec<Found>,
    children: Vec<String>,
    skipped: u64,
    sure: bool,
}

/// Read one folder from disk (no database). None if it cannot be read.
fn read_folder(root: &Path, rel: &str) -> Option<Read> {
    let entries = fs::read_dir(root.join(rel)).ok()?;
    let mut out = Read {
        photos: Vec::new(),
        children: Vec::new(),
        skipped: 0,
        sure: true,
    };
    for entry in entries {
        let Ok(entry) = entry else {
            out.sure = false;
            continue;
        };
        let Ok(name) = entry.file_name().into_string() else {
            out.skipped += 1;
            continue;
        };
        // The type comes with the listing on most filesystems, so this
        // costs no extra disk access. Symlinks are neither, and are
        // not followed.
        let Ok(ft) = entry.file_type() else {
            out.sure = false;
            continue;
        };
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if ft.is_dir() {
            if !skip_dir(&name) {
                out.children.push(child);
            }
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        let Some(kind) = kind_of(&name) else { continue };
        let Ok(meta) = entry.metadata() else {
            out.sure = false;
            continue;
        };
        out.photos.push(Found {
            rel: child,
            name,
            kind,
            size: meta.len() as i64,
            mtime_ns: ns(meta.modified()),
        });
    }
    // Natural order is the browser's job; this only keeps the walk the
    // same from scan to scan.
    out.children.sort();
    Some(out)
}

/// The time to keep for a folder just read: none while it, or a photo in
/// it, changed a moment ago. The clock may not tell that change from the
/// next one, and a file still being written changes without its folder's
/// time showing it.
fn time_to_keep(folder: i64, read: &Read) -> Option<i64> {
    let now = now_ms() * 1_000_000;
    let near = |t: i64, by: Duration| (now - t).abs() < by.as_nanos() as i64;
    let moving =
        near(folder, FOLDER_SETTLES) || read.photos.iter().any(|p| near(p.mtime_ns, FILE_SETTLES));
    (read.sure && !moving && folder > 0).then_some(folder)
}

/// The SQL condition for "this folder, or one below it", its path as ?1.
/// The library itself does not hold the folder of loose projects.
const FOLDERS_IN: &str = "CASE WHEN ?1 = '' THEN substr(path, 1, 1) <> '/'
     ELSE path = ?1 OR (path >= ?1 || '/' AND path < ?1 || '0') END";

impl<'a> Scanner<'a> {
    fn new(
        conn: &'a Connection,
        root: &'a Path,
        look: Look,
        hooks: &'a mut dyn Hooks,
    ) -> Scanner<'a> {
        Scanner {
            conn,
            root,
            look,
            // Every row this scan touches gets this stamp; photos it looked
            // for that are left with an older one were not found.
            stamp: new_stamp(),
            hooks,
            report: Report {
                look,
                ..Report::default()
            },
            ids: HashMap::new(),
            known: HashMap::new(),
            pending: Vec::new(),
            pending_rows: 0,
            last_flush: Instant::now(),
            fresh: 0,
            lost_in: Vec::new(),
            gone: Vec::new(),
            later: Vec::new(),
            out_there: RefCell::default(),
        }
    }

    fn run(&mut self, scopes: &[Scope]) -> Result<()> {
        // Missing photos in the scopes now, to tell how many come back.
        let missing_before = self.count_missing(scopes, i64::MAX)?;
        'scopes: for scope in scopes {
            let rel = scope.path();
            self.learn(scope)?;
            if self.left_out(rel) {
                self.gone.push((rel.to_string(), true));
                continue;
            }
            // Breadth first: every folder at one depth before any below it.
            let mut queue = VecDeque::from([rel.to_string()]);
            while !queue.is_empty() {
                if self.hooks.stopped() {
                    self.report.stopped = true;
                    break 'scopes;
                }
                if self.hooks.waiting() {
                    self.flush()?;
                    self.hooks.changes(self.conn);
                }
                let some: Vec<String> = queue.drain(..queue.len().min(CHUNK)).collect();
                self.visit(scope, some, &mut queue)?;
            }
        }
        self.flush()?;
        if !self.report.stopped && !self.hooks.there() {
            self.report.stopped = true;
        }
        if !self.report.stopped {
            self.reconcile(scopes)?;
        }
        if self.fresh > 0 {
            // Without those that turned out to be moves.
            self.report.added = self.conn.query_row(
                "SELECT count(*) FROM photos
                 WHERE first_seen = ?1 AND missing_since IS NULL AND dupe_of IS NULL",
                [self.stamp],
                |r| r.get::<_, i64>(0),
            )? as u64;
        }
        // Those missing before and not now came back, or moved (counted
        // apart, moves.rs).
        let still_missing = self.count_missing(scopes, self.stamp)?;
        self.report.restored = missing_before
            .saturating_sub(still_missing)
            .saturating_sub(self.report.moved);
        Ok(())
    }

    /// Mark what was not found, and tell the moves from the losses: in one
    /// short transaction, once everything has been looked at.
    ///
    /// Telling them may take reading files, and nothing else can be saved
    /// while a transaction is open. So if it does, what was marked is undone,
    /// the files are read, and it is done again knowing them.
    fn reconcile(&mut self, scopes: &[Scope]) -> Result<()> {
        let stamp = self.stamp;
        let mut prints = moves::Prints::new();
        let (lost, moved) = loop {
            self.conn.execute_batch("BEGIN IMMEDIATE")?;
            let lost = self.mark(scopes)?;
            if lost == 0 && self.fresh == 0 {
                break (lost, Vec::new());
            }
            let plan = moves::plan(self.conn, stamp, &prints, &|p| self.leaves_out(p))?;
            if plan.unread.is_empty() {
                break (lost, moves::apply(self.conn, self.root, stamp, plan)?);
            }
            self.conn.execute_batch("ROLLBACK")?;
            if !self.read_prints(plan.unread, &mut prints)? {
                self.report.stopped = true;
                return Ok(());
            }
        };
        self.report.moved = moved.len() as u64;
        let gone: Vec<String> = self
            .gone
            .iter()
            .filter(|(_, certain)| *certain)
            .map(|(rel, _)| rel.clone())
            .collect();
        self.report.renamed = moves::renamed(self.conn, stamp, &gone, &moved)?;
        moves::follow_names(self.conn, self.root, &self.report.renamed)?;
        if lost > 0 {
            self.report.newly_missing = self.conn.query_row(
                "SELECT count(*) FROM photos WHERE missing_since = ?1 AND dupe_of IS NULL",
                [stamp],
                |r| r.get::<_, i64>(0),
            )? as u64;
        }
        self.conn.execute_batch("COMMIT")?;
        Ok(())
    }

    /// Read the fingerprints of these files, several at a time, with the
    /// database let go. False if the scan was stopped meanwhile.
    fn read_prints(
        &mut self,
        files: Vec<(i64, String)>,
        prints: &mut moves::Prints,
    ) -> Result<bool> {
        let root = self.root;
        for some in files.chunks(CHUNK) {
            if self.hooks.stopped() {
                return Ok(false);
            }
            if self.hooks.waiting() {
                self.hooks.changes(self.conn);
            }
            let read = at_once(some, |(id, rel)| {
                let print = media::fingerprint(&root.join(rel)).ok();
                (*id, print.map(|p| p.to_vec()))
            });
            prints.extend(read);
        }
        Ok(true)
    }

    /// Whether photos in this folder are missing only because the scan does
    /// not look at them. Not if the folder left out is itself gone: then it
    /// was renamed or moved, or a folder it is in was.
    fn leaves_out(&self, rel: &str) -> bool {
        let mut abs = self.root.to_path_buf();
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            abs.push(part);
            if skip_dir(part) || self.hooks.skip(&abs) {
                if let Some(&there) = self.out_there.borrow().get(&abs) {
                    return there;
                }
                let there = !matches!(fs::symlink_metadata(&abs),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound);
                self.out_there.borrow_mut().insert(abs, there);
                return there;
            }
        }
        false
    }

    /// Mark the photos that were not found missing, and keep the times that
    /// waited for it. How many.
    fn mark(&self, scopes: &[Scope]) -> Result<usize> {
        let stamp = self.stamp;
        let mut lost = 0;
        // A full look read every folder it could: anything else is lost.
        let trees = scopes
            .iter()
            .filter(|s| self.look == Look::Full && matches!(s, Scope::Tree(_)))
            .cloned();
        let gone = self.gone.iter().map(|(rel, _)| Scope::Tree(rel.clone()));
        for scope in trees.chain(gone) {
            let sql = format!(
                "UPDATE photos SET missing_since = ?1
                 WHERE last_seen < ?1 AND missing_since IS NULL AND {}",
                in_scope(&scope)
            );
            lost += self
                .conn
                .prepare_cached(&sql)?
                .execute(params![stamp, scope.path()])?;
        }
        for id in &self.lost_in {
            lost += self
                .conn
                .prepare_cached(
                    "UPDATE photos SET missing_since = ?1
                     WHERE folder_id = ?2 AND last_seen < ?1 AND missing_since IS NULL",
                )?
                .execute(params![stamp, id])?;
        }
        // Read from the start should they come back, whatever their times.
        for (rel, certain) in &self.gone {
            self.conn
                .prepare_cached(&format!(
                    "UPDATE folders SET mtime_ns = NULL WHERE mtime_ns IS NOT NULL AND {FOLDERS_IN}"
                ))?
                .execute([rel])?;
            if *certain && !rel.is_empty() {
                self.conn
                    .prepare_cached("UPDATE folders SET mtime_ns = ?2 WHERE path = ?1")?
                    .execute(params![rel, GONE])?;
            }
        }
        for (id, mtime_ns) in &self.later {
            self.keep_time(*id, *mtime_ns)?;
        }
        Ok(lost)
    }

    fn keep_time(&self, folder: i64, mtime_ns: Option<i64>) -> Result<()> {
        self.conn
            .prepare_cached("UPDATE folders SET mtime_ns = ?2 WHERE id = ?1")?
            .execute(params![folder, mtime_ns])?;
        Ok(())
    }

    /// `land`'s work.
    fn land(&mut self, folders: &[String], files: &[String]) -> Result<u64> {
        let mut listings: Vec<Listing> = Vec::new();
        for rel in folders
            .iter()
            .map(String::as_str)
            .chain(files.iter().map(|f| parent_of(f)))
        {
            if !listings.iter().any(|l| l.rel == rel) {
                listings.push(Listing {
                    rel: rel.to_string(),
                    photos: Vec::new(),
                    whole: false,
                    mtime_ns: None,
                    lost_folder: false,
                });
            }
        }
        for rel in files {
            let name = rel.rsplit('/').next().unwrap_or(rel);
            // A sidecar, or gone again already.
            let (Some(kind), Ok(meta)) = (kind_of(name), fs::metadata(self.root.join(rel))) else {
                continue;
            };
            if let Some(l) = listings.iter_mut().find(|l| l.rel == parent_of(rel)) {
                l.photos.push(Found {
                    rel: rel.clone(),
                    name: name.to_string(),
                    kind,
                    size: meta.len() as i64,
                    mtime_ns: ns(meta.modified()),
                });
            }
        }
        self.pending = listings;
        let listed = self.pending.iter().map(|l| l.photos.len() as u64).sum();
        self.flush()?;
        if self.fresh > 0 {
            let mut prints = moves::Prints::new();
            loop {
                self.conn.execute_batch("BEGIN IMMEDIATE")?;
                let plan = moves::plan(self.conn, self.stamp, &prints, &|p| self.leaves_out(p))?;
                if plan.unread.is_empty() {
                    moves::apply(self.conn, self.root, self.stamp, plan)?;
                    self.conn.execute_batch("COMMIT")?;
                    break;
                }
                self.conn.execute_batch("ROLLBACK")?;
                if !self.read_prints(plan.unread, &mut prints)? {
                    break;
                }
            }
        }
        Ok(listed)
    }

    /// Photos in the scopes that went missing before `before`.
    fn count_missing(&self, scopes: &[Scope], before: i64) -> Result<u64> {
        let mut n = 0;
        for scope in scopes {
            let sql = format!(
                "SELECT count(*) FROM photos
                 WHERE missing_since IS NOT NULL AND missing_since < ?1 AND dupe_of IS NULL AND {}",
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

    /// Read what the index has of a scope's folders.
    fn learn(&mut self, scope: &Scope) -> Result<()> {
        self.known.clear();
        let which = match scope {
            Scope::Tree(_) => FOLDERS_IN,
            Scope::Folder(_) => {
                "(path = ?1 OR parent_id = (SELECT id FROM folders WHERE path = ?1))
                 AND substr(path, 1, 1) <> '/'"
            }
        };
        let mut q = self
            .conn
            .prepare_cached(&format!("SELECT path, mtime_ns FROM folders WHERE {which}"))?;
        let mut rows = q.query([scope.path()])?;
        while let Some(r) = rows.next()? {
            let (path, mtime_ns): (String, Option<i64>) = (r.get(0)?, r.get(1)?);
            if mtime_ns == Some(GONE) {
                continue;
            }
            if path != scope.path() {
                let parent = self.known.entry(parent_of(&path).to_string()).or_default();
                parent.children.push(path.clone());
            }
            self.known.entry(path).or_default().mtime_ns = mtime_ns;
        }
        for k in self.known.values_mut() {
            k.children.sort();
        }
        // Those the scan will come to: the index still has the folders below
        // one that is gone or left out.
        let mut folders = 0;
        let mut next = vec![scope.path()];
        while let Some(rel) = next.pop() {
            let Some(k) = self.known.get(rel) else {
                continue;
            };
            if !rel.is_empty() && self.hooks.skip(&self.root.join(rel)) {
                continue;
            }
            folders += 1;
            next.extend(k.children.iter().map(String::as_str));
        }
        self.hooks.known(folders);
        Ok(())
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

    /// Look at some folders, and queue the ones below them. A quick look
    /// reads only those whose modification time is not the one kept: a file
    /// or folder added, removed or renamed changes it.
    fn visit(
        &mut self,
        scope: &Scope,
        folders: Vec<String>,
        queue: &mut VecDeque<String>,
    ) -> Result<()> {
        let root = self.root;
        // The time first: a change made while a folder is read then shows
        // as a newer time than the one kept.
        let times = at_once(&folders, |rel| {
            let abs = root.join(rel);
            // The library itself may be a link; nothing in it is followed.
            let meta = if rel.is_empty() {
                fs::metadata(&abs)
            } else {
                fs::symlink_metadata(&abs)
            };
            match meta {
                Ok(m) if m.is_dir() => Ok(ns(m.modified())),
                Ok(_) => Err(true),
                Err(e) => Err(e.kind() == std::io::ErrorKind::NotFound),
            }
        });
        // One folder alone is always read: it was asked about by name.
        let quick = self.look == Look::Quick && matches!(scope, Scope::Tree(_));
        let mut to_read = Vec::new();
        for (rel, time) in folders.iter().zip(&times) {
            let Ok(time) = time else { continue };
            // Watched before it is read, so no change goes unseen.
            self.hooks.entering(&root.join(rel));
            if !quick || self.known.get(rel).and_then(|k| k.mtime_ns) != Some(*time) {
                to_read.push(rel);
            }
        }
        let mut read: HashMap<&String, Option<Read>> = to_read
            .iter()
            .copied()
            .zip(at_once(&to_read, |rel| read_folder(root, rel)))
            .collect();

        for (rel, time) in folders.iter().zip(times) {
            let time = match time {
                Ok(t) => t,
                Err(certain) => {
                    self.gone.push((rel.clone(), certain));
                    continue;
                }
            };
            let known = self.known.remove(rel).unwrap_or_default();
            let Some(found) = read.remove(rel) else {
                // As it was: its subfolders are the ones it had.
                self.report.folders += 1;
                for child in known.children {
                    if self.hooks.skip(&root.join(&child)) {
                        self.gone.push((child, true));
                    } else {
                        queue.push_back(child);
                    }
                }
                continue;
            };
            // An unreadable folder is passed over, not fatal; its photos are
            // then marked missing, as if it were gone.
            let Some(found) = found else {
                self.gone.push((rel.clone(), false));
                continue;
            };
            self.report.folders += 1;
            self.report.read += 1;
            self.report.skipped += found.skipped;
            self.report.photos += found.photos.len() as u64;
            let mtime_ns = time_to_keep(time, &found);
            let there: HashSet<&String> = found.children.iter().collect();
            let lost: Vec<String> = known
                .children
                .iter()
                .filter(|c| !there.contains(c))
                .cloned()
                .collect();
            let had: HashSet<&String> = known.children.iter().collect();
            for child in &found.children {
                if self.hooks.skip(&root.join(child)) {
                    if had.contains(child) {
                        self.gone.push((child.clone(), true));
                    }
                } else if matches!(scope, Scope::Tree(_)) || !had.contains(child) {
                    // One folder alone still brings in what is new in it.
                    queue.push_back(child.clone());
                }
            }
            let lost_folder = !lost.is_empty();
            // Not there, unless the listing was cut short.
            self.gone.extend(lost.into_iter().map(|c| (c, found.sure)));
            self.pending_rows += 1 + found.photos.len();
            self.pending.push(Listing {
                rel: rel.clone(),
                photos: found.photos,
                whole: true,
                mtime_ns,
                lost_folder,
            });
            if self.pending_rows >= BATCH_ROWS || self.last_flush.elapsed() >= BATCH_TIME {
                self.flush()?;
            }
        }
        self.hooks
            .committed(self.report.folders, self.report.photos);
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
                let first_seen: i64 = self
                    .conn
                    .prepare_cached(
                        "INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
                         ON CONFLICT (path) WHERE dupe_of IS NULL DO UPDATE SET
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
                             missing_since = NULL
                         RETURNING first_seen",
                    )?
                    .query_row(
                        params![id, p.rel, p.name, p.kind, p.size, p.mtime_ns, self.stamp],
                        |r| r.get(0),
                    )?;
                if first_seen == self.stamp {
                    self.fresh += 1;
                }
                written += 1;
                // Even a folder of 200,000 photos lets others in now and
                // then. (Part of it may show before the rest; only then.)
                if written % BIG_FOLDER == 0 {
                    self.conn.execute_batch("COMMIT; BEGIN IMMEDIATE")?;
                }
            }
            if !listing.whole {
                self.keep_time(id, None)?;
                continue;
            }
            // Its time is kept only when nothing about it waits for the end
            // of the scan: a folder taken for read is not looked into again.
            let lost_photos: bool = self
                .conn
                .prepare_cached(
                    "SELECT EXISTS (SELECT 1 FROM photos WHERE folder_id = ?1
                                    AND last_seen < ?2 AND missing_since IS NULL)",
                )?
                .query_row(params![id, self.stamp], |r| r.get(0))?;
            if lost_photos {
                self.lost_in.push(id);
            }
            if lost_photos || listing.lost_folder {
                self.keep_time(id, None)?;
                self.later.push((id, listing.mtime_ns));
            } else {
                self.keep_time(id, listing.mtime_ns)?;
            }
        }
        self.conn.execute_batch("COMMIT")?;
        self.pending_rows = 0;
        self.last_flush = Instant::now();
        self.hooks.wrote();
        Ok(())
    }

    /// A project whose file is another version now opens as saved there.
    fn follow_project(&self, p: &Found) -> Result<()> {
        let id: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM photos WHERE path = ?1 AND dupe_of IS NULL",
                [&p.rel],
                |r| r.get(0),
            )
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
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
            scan(&self.conn, &self.root, scopes, Look::Full, &mut ()).unwrap()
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
        let index = crate::folders::Index::from_conn(&f.conn, "", (0, 0)).unwrap();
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

    /// A dupe is an entry for the same file: it follows a move, is lost and found
    /// with it, is never taken for a new or a moved photo, and keeps its own marks.
    #[test]
    fn a_dupe_follows_its_file() {
        let mut f = Fixture::new("dupe");
        f.write("a.b.RAF", "photo a");
        f.scan();
        let id = f.id_of("a.b.RAF").unwrap();
        db::set_edit(&f.conn, id, None, Some(("[[step]]", None)), 1).unwrap();
        let one = db::dupe(&f.conn, id, 5).unwrap().unwrap();
        // A dupe of the dupe is the file's second.
        let two = db::dupe(&f.conn, one, 5).unwrap().unwrap();
        f.pick(one);
        assert_eq!(db::edit(&f.conn, two).unwrap().unwrap().setlist, "[[step]]");
        let row = |f: &Fixture, id: i64| -> (String, String, bool, Option<i64>) {
            let sql =
                "SELECT path, name, missing_since IS NOT NULL, dupe_of FROM photos WHERE id = ?1";
            f.conn
                .query_row(sql, [id], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                })
                .unwrap()
        };
        assert_eq!(row(&f, one).1, "a.b-dupe_1.RAF");
        assert_eq!(row(&f, two).1, "a.b-dupe_2.RAF");

        fs::rename(f.root.join("a.b.RAF"), f.root.join("sub/c.RAF")).unwrap();
        let r = f.scan();
        assert_eq!((r.moved, r.newly_missing, r.added), (1, 0, 0));
        for (id, name) in [(one, "c-dupe_1.RAF"), (two, "c-dupe_2.RAF")] {
            let of = row(&f, id).3.unwrap();
            assert_eq!(
                row(&f, id),
                ("sub/c.RAF".into(), name.into(), false, Some(of))
            );
        }
        assert_eq!((f.flag(id), f.flag(one), f.flag(two)), (0, 1, 0));

        fs::rename(f.root.join("sub/c.RAF"), f.root.join("away")).unwrap();
        assert_eq!(f.scan().newly_missing, 1);
        assert!(row(&f, one).2);
        fs::rename(f.root.join("away"), f.root.join("sub/c.RAF")).unwrap();
        assert_eq!(f.scan().restored, 1);
        assert!(!row(&f, one).2);

        // The file's own row cannot be taken, and a number is not used twice
        // while a later one is there.
        assert!(!db::undupe(&f.conn, id).unwrap());
        assert!(db::undupe(&f.conn, one).unwrap());
        assert!(db::edit(&f.conn, one).unwrap().is_none());
        let three = db::dupe(&f.conn, id, 5).unwrap().unwrap();
        assert!(three > two);
        assert_eq!(row(&f, three).1, "c-dupe_3.RAF");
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
        f.write("sub/new/deeper/b.jpg", "photo b, longer");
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

    /// A renamed folder is known by its photos' names, sizes and times, no
    /// file opened: here they could not be.
    #[test]
    fn a_renamed_folder_is_known_without_opening_a_photo() {
        use std::os::unix::fs::PermissionsExt;
        let mut f = Fixture::new("rename-unopened");
        f.mkdir("old/deep");
        // The same photo twice, too: told apart by where it is in the folder.
        let at = SystemTime::now() - Duration::from_secs(3600);
        for rel in [
            "old/a.jpg",
            "old/deep/b.jpg",
            "old/copy.jpg",
            "old/deep/copy.jpg",
        ] {
            f.write(
                rel,
                if rel.ends_with("copy.jpg") {
                    "copy"
                } else {
                    rel
                },
            );
            let file = fs::File::open(f.root.join(rel)).unwrap();
            file.set_modified(at).unwrap();
        }
        f.scan();
        let copies = ["old/copy.jpg", "old/deep/copy.jpg"].map(|r| f.id_of(r).unwrap());
        f.conn
            .execute("UPDATE photos SET fingerprint = x'01'", [])
            .unwrap();
        let ids = ["old/a.jpg", "old/deep/b.jpg"].map(|r| f.id_of(r).unwrap());
        for rel in [
            "old/a.jpg",
            "old/deep/b.jpg",
            "old/copy.jpg",
            "old/deep/copy.jpg",
        ] {
            let shut = fs::Permissions::from_mode(0o000);
            fs::set_permissions(f.root.join(rel), shut).unwrap();
        }
        fs::rename(f.root.join("old"), f.root.join("new")).unwrap();
        let r = f.scan();
        assert_eq!((r.moved, r.newly_missing), (4, 0));
        assert_eq!(
            ["new/copy.jpg", "new/deep/copy.jpg"].map(|r| f.id_of(r).unwrap()),
            copies
        );
        assert_eq!(
            ["new/a.jpg", "new/deep/b.jpg"].map(|r| f.id_of(r).unwrap()),
            ids
        );
        assert_eq!(
            r.renamed,
            [moves::Renamed {
                from: "old".into(),
                to: "new".into(),
                photos: 4
            }]
        );
    }

    /// Two photos of the same name, size and time are told apart by their
    /// contents, read with the database let go: a flag set meanwhile stays.
    #[test]
    fn look_alikes_are_told_apart_and_the_database_is_free_meanwhile() {
        let mut f = Fixture::new("look-alikes");
        let file = f.root.with_extension("db");
        let _ = fs::remove_file(&file);
        f.conn = db::open(&file).unwrap();
        let at = SystemTime::now() - Duration::from_secs(3600);
        for dir in ["old/one", "old/two"] {
            f.mkdir(dir);
            f.write(&format!("{dir}/x.jpg"), dir);
            let x = fs::File::open(f.root.join(dir).join("x.jpg")).unwrap();
            x.set_modified(at).unwrap();
        }
        f.write("other.jpg", "another photo");
        f.scan();
        let ids = ["old/one/x.jpg", "old/two/x.jpg"].map(|r| f.id_of(r).unwrap());
        for (id, rel) in ids.iter().zip(["old/one/x.jpg", "old/two/x.jpg"]) {
            let print = media::fingerprint(&f.root.join(rel)).unwrap();
            f.conn
                .execute(
                    "UPDATE photos SET fingerprint = ?2 WHERE id = ?1",
                    params![id, print],
                )
                .unwrap();
        }
        // Renamed so that the order they are found in is the other way round.
        fs::rename(f.root.join("old"), f.root.join("new")).unwrap();
        fs::rename(f.root.join("new/one"), f.root.join("new/z")).unwrap();

        /// Saves a flag over a connection of its own whenever it is asked
        /// if anything waits, as a request would.
        struct Saves(PathBuf, i64, std::cell::Cell<u32>);
        impl Hooks for Saves {
            fn waiting(&self) -> bool {
                let c = Connection::open(&self.0).unwrap();
                c.busy_timeout(Duration::ZERO).unwrap();
                c.execute(
                    "INSERT INTO decisions (photo_id, flag, updated_at) VALUES (?1, 1, 1)
                     ON CONFLICT DO UPDATE SET flag = 1",
                    [self.1],
                )
                .unwrap();
                self.2.set(self.2.get() + 1);
                false
            }
        }
        let other = f.id_of("other.jpg").unwrap();
        let mut saves = Saves(file.clone(), other, Default::default());
        std::thread::sleep(Duration::from_millis(2));
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut saves).unwrap();
        assert_eq!((r.moved, r.newly_missing), (2, 0));
        assert_eq!(f.id_of("new/z/x.jpg"), Some(ids[0]));
        assert_eq!(f.id_of("new/two/x.jpg"), Some(ids[1]));
        assert_eq!(f.flag(other), 1);
        // Not the same folder by another name: one in it changed its own.
        assert!(r.renamed.is_empty());
        for end in ["", "-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{end}", file.display()));
        }
    }

    #[test]
    fn what_is_kept_by_a_folders_name_follows_it() {
        let mut f = Fixture::new("names-follow");
        f.mkdir("trip/thumbs");
        f.mkdir("kept");
        for rel in ["trip/a.jpg", "trip/thumbs/t.jpg", "kept/k.jpg", "sub/s.jpg"] {
            f.write(rel, rel);
        }
        // Looked at once, then excluded.
        f.scan();
        let thumb = f.id_of("trip/thumbs/t.jpg").unwrap();
        f.pick(thumb);
        crate::settings::set_excluded(&f.conn, &["trip/thumbs".into(), "sub".into()]).unwrap();
        for (key, dir) in [
            ("import_dir", "trip"),
            ("import_dir:trip", "in"),
            ("import_dir:kept", ""),
        ] {
            f.conn
                .execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)",
                    [key, &format!("{dir:?}")],
                )
                .unwrap();
        }
        let wrote = |f: &Fixture, rel: &str| f.root.join(rel).to_string_lossy().into_owned();
        f.conn
            .execute(
                "INSERT INTO written (path, photo_id, kind, size, mtime_ns, saved_at)
                 VALUES (?1, ?2, 'tiff', 1, 1, 1)",
                params![wrote(&f, "trip/a.tif"), thumb],
            )
            .unwrap();
        struct Without(Vec<PathBuf>);
        impl Hooks for Without {
            fn skip(&self, dir: &Path) -> bool {
                self.0.iter().any(|d| d == dir)
            }
        }
        let mut hooks = Without(["trip/thumbs", "sub"].map(|d| f.root.join(d)).into());
        let mut scan = |f: &Fixture| {
            std::thread::sleep(Duration::from_millis(2));
            scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut hooks).unwrap()
        };
        assert_eq!(scan(&f).newly_missing, 2);

        fs::rename(f.root.join("trip"), f.root.join("trip-2")).unwrap();
        let r = scan(&f);
        assert_eq!((r.renamed.len(), r.renamed[0].photos), (1, 2));
        assert_eq!(
            crate::settings::excluded(&f.conn).unwrap(),
            ["sub", "trip-2/thumbs"]
        );
        // The photo in the excluded folder is the same one, flag and all.
        assert_eq!(f.id_of("trip-2/thumbs/t.jpg"), Some(thumb));
        let mut q = f
            .conn
            .prepare("SELECT key, value FROM settings WHERE key LIKE 'import%' ORDER BY key")
            .unwrap();
        let dirs: Vec<(String, String)> = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let dir = |k: &str, v: &str| (k.to_string(), v.to_string());
        assert_eq!(
            dirs,
            [
                dir("import_dir", "\"trip-2\""),
                dir("import_dir:kept", "\"\""),
                dir("import_dir:trip-2", "\"in\""),
            ]
        );
        let path: String = f
            .conn
            .query_row("SELECT path FROM written", [], |r| r.get(0))
            .unwrap();
        assert_eq!(path, wrote(&f, "trip-2/a.tif"));
    }

    /// Photos put into a folder that was there are no rename of theirs.
    #[test]
    fn a_folder_emptied_into_another_is_not_renamed() {
        let mut f = Fixture::new("emptied");
        f.mkdir("inbox");
        f.mkdir("2024");
        f.write("inbox/a.jpg", "photo a");
        f.write("2024/b.jpg", "photo b, before");
        f.scan();
        fs::rename(f.root.join("inbox/a.jpg"), f.root.join("2024/a.jpg")).unwrap();
        fs::remove_dir(f.root.join("inbox")).unwrap();
        let r = f.scan();
        assert_eq!((r.moved, r.renamed.len()), (1, 0));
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
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut h).unwrap();
        assert_eq!((r.photos, r.folders), (1, 2));
        // Breadth first, root first; never the skipped or hidden folder.
        assert_eq!(h.entered, vec![f.root.clone(), f.root.join("sub")]);
        assert!(h.commits >= 1);
    }

    /// Hooks that, once a folder has been read, do something: change the disk
    /// and have it looked at, or stop. (Folders at one depth are read
    /// together, so it happens before the depth below.)
    type Then<'a> = Box<dyn FnOnce(&Connection) + 'a>;
    struct At<'a> {
        dir: PathBuf,
        here: bool,
        then: Option<Then<'a>>,
        stop: bool,
    }
    impl Hooks for At<'_> {
        fn entering(&mut self, dir: &Path) {
            self.here |= dir == self.dir;
        }
        fn stopped(&self) -> bool {
            self.here && self.stop
        }
        fn waiting(&self) -> bool {
            self.here && self.then.is_some()
        }
        fn changes(&mut self, conn: &Connection) {
            self.then.take().unwrap()(conn);
        }
    }

    #[test]
    fn a_change_does_not_wait_for_the_full_scan() {
        let mut f = Fixture::new("waiting");
        for dir in ["a/deep", "b", "c"] {
            f.mkdir(dir);
        }
        f.write("a/one.jpg", "photo one");
        f.write("b/two.jpg", "photo two!");
        f.scan();
        let (one, two) = (f.id_of("a/one.jpg"), f.id_of("b/two.jpg").unwrap());
        f.pick(two);
        // With "a" and "b" read already, a new folder comes into "a", and a
        // photo goes from "b" to it: seen there and then.
        let (root, seen) = (f.root.clone(), std::cell::Cell::new(false));
        let mut hooks = At {
            dir: f.root.join("b"),
            here: false,
            stop: false,
            then: Some(Box::new(|conn: &Connection| {
                std::thread::sleep(std::time::Duration::from_millis(2));
                fs::create_dir(root.join("a/new")).unwrap();
                fs::write(root.join("a/new/three.jpg"), "photo three").unwrap();
                fs::rename(root.join("b/two.jpg"), root.join("a/new/two.jpg")).unwrap();
                let parts = [Scope::Tree("a/new".into()), Scope::Folder("b".into())];
                let r = scan(conn, &root, &parts, Look::Quick, &mut ()).unwrap();
                assert_eq!((r.added, r.moved, r.full), (1, 1, false));
                seen.set(true);
            })),
        };
        std::thread::sleep(std::time::Duration::from_millis(2));
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut hooks).unwrap();
        drop(hooks);
        assert!(seen.get());
        // And the full scan, done, agrees.
        assert_eq!((r.stopped, r.newly_missing), (false, 0));
        assert_eq!(f.id_of("a/one.jpg"), one);
        assert_eq!(f.id_of("a/new/two.jpg"), Some(two));
        assert!(f.id_of("a/new/three.jpg").is_some());
        assert_eq!(f.flag(two), 1);
        let r = f.scan();
        assert_eq!(
            (r.added, r.moved, r.newly_missing, r.restored),
            (0, 0, 0, 0)
        );
    }

    #[test]
    fn a_stopped_scan_keeps_what_it_found_and_loses_nothing() {
        let mut f = Fixture::new("stopped");
        for dir in ["a", "c/c"] {
            f.mkdir(dir);
        }
        for (rel, body) in [
            ("c/c/x.jpg", "photo x"),
            ("c/c/y.jpg", "photo y.."),
            ("c/c/z.jpg", "photo z...."),
        ] {
            f.write(rel, body);
        }
        f.scan();
        let ids = ["c/c/x.jpg", "c/c/y.jpg"].map(|p| f.id_of(p).unwrap());
        for id in ids {
            f.pick(id);
        }
        // Two are moved to where the scan looks before it is stopped.
        fs::rename(f.root.join("c/c/x.jpg"), f.root.join("a/x.jpg")).unwrap();
        fs::rename(f.root.join("c/c/y.jpg"), f.root.join("a/y.jpg")).unwrap();
        let mut hooks = At {
            dir: f.root.join("a"),
            here: false,
            stop: true,
            then: None,
        };
        std::thread::sleep(std::time::Duration::from_millis(2));
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut hooks).unwrap();
        assert!(r.stopped && r.full);
        assert_eq!((r.added, r.newly_missing, r.moved), (2, 0, 0));
        assert!(f.id_of("c/c/z.jpg").is_some(), "not looked at, not missing");
        // One is judged before the next scan, which finds the old paths gone.
        let judged = f.id_of("a/y.jpg").unwrap();
        f.pick(judged);
        let r = f.scan();
        assert_eq!((r.moved, r.newly_missing), (1, 1));
        assert_eq!(f.id_of("a/x.jpg"), Some(ids[0]), "its old row, moved");
        assert_eq!(f.flag(ids[0]), 1);
        assert_eq!(
            f.id_of("a/y.jpg"),
            Some(judged),
            "a photo of its own by now"
        );
    }

    impl Fixture {
        /// Everything as if last changed long ago, so folder times can be
        /// relied on: photos always then, folders `n` seconds later.
        fn age(&self, n: u64) {
            let then = UNIX_EPOCH + Duration::from_secs(1_600_000_000);
            for e in WalkDir::new(&self.root).contents_first(true) {
                let e = e.unwrap();
                let later = if e.file_type().is_dir() { n } else { 0 };
                let f = fs::File::open(e.path()).unwrap();
                f.set_modified(then + Duration::from_secs(later)).unwrap();
            }
        }
        fn time_of(&self, rel: &str) -> SystemTime {
            fs::metadata(self.root.join(rel))
                .unwrap()
                .modified()
                .unwrap()
        }
        /// Put back a time a change has moved.
        fn set_time(&self, rel: &str, t: SystemTime) {
            let f = fs::File::open(self.root.join(rel)).unwrap();
            f.set_modified(t).unwrap();
        }
        fn quick(&mut self, scopes: &[Scope]) -> Report {
            scan(&self.conn, &self.root, scopes, Look::Quick, &mut ()).unwrap()
        }
        /// Three folders, a photo in each, read and known.
        fn settled(name: &str) -> Self {
            let mut f = Fixture::new(name);
            for dir in ["a", "b/deep"] {
                f.mkdir(dir);
            }
            for (rel, body) in [
                ("a/1.jpg", "one"),
                ("b/2.jpg", "two.."),
                ("b/deep/3.jpg", "three.."),
            ] {
                f.write(rel, body);
            }
            f.age(0);
            let r = f.quick(&[Scope::all()]);
            assert_eq!(
                (r.folders, r.read, r.added),
                (5, 5, 3),
                "the first reads it all"
            );
            f
        }
    }

    #[test]
    fn a_quick_scan_reads_only_what_changed() {
        let mut f = Fixture::settled("quick");
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.folders, r.read, r.newly_missing), (5, 0, 0));
        // A photo more, one gone, and one renamed, in two of the folders.
        let (one, three) = (
            f.id_of("a/1.jpg").unwrap(),
            f.id_of("b/deep/3.jpg").unwrap(),
        );
        f.pick(one);
        f.pick(three);
        fs::rename(f.root.join("a/1.jpg"), f.root.join("a/new name.jpg")).unwrap();
        f.write("a/4.jpg", "four....");
        fs::remove_file(f.root.join("b/deep/3.jpg")).unwrap();
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.folders, r.read), (5, 2));
        assert_eq!((r.added, r.moved, r.newly_missing), (1, 1, 1));
        assert_eq!(f.id_of("a/new name.jpg"), Some(one));
        assert!(f.id_of("b/2.jpg").is_some(), "not looked at, not missing");
        // Both changed a moment ago, so they are read once more.
        assert_eq!(f.quick(&[Scope::all()]).read, 2);
        f.age(1);
        f.quick(&[Scope::all()]);
        assert_eq!(f.quick(&[Scope::all()]).read, 0);
    }

    #[test]
    fn a_quick_scan_follows_folders_that_come_go_and_come_back() {
        let mut f = Fixture::settled("quick-folders");
        let away = f.root.with_extension("away");
        let _ = fs::remove_dir_all(&away);
        let three = f.id_of("b/deep/3.jpg").unwrap();
        f.pick(three);
        // A folder leaves with all in it...
        fs::rename(f.root.join("b"), &away).unwrap();
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.newly_missing, r.folders), (2, 3));
        f.age(1);
        f.quick(&[Scope::all()]);
        assert_eq!(f.quick(&[Scope::all()]).read, 0, "and is not asked after");
        // ...and is back, its own times what they were.
        fs::rename(&away, f.root.join("b")).unwrap();
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.restored, r.added), (2, 0));
        assert_eq!(f.id_of("b/deep/3.jpg"), Some(three));
        // The whole library, too: a share not mounted for a while.
        f.age(2);
        f.quick(&[Scope::all()]);
        fs::rename(&f.root, &away).unwrap();
        assert_eq!(f.quick(&[Scope::all()]).newly_missing, 3);
        fs::rename(&away, &f.root).unwrap();
        assert_eq!(f.quick(&[Scope::all()]).restored, 3);
        // Renamed within it, a folder takes its photos' decisions along.
        fs::rename(f.root.join("b"), f.root.join("c")).unwrap();
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.moved, r.newly_missing, r.added), (2, 0, 0));
        assert_eq!((f.id_of("c/deep/3.jpg"), f.flag(three)), (Some(three), 1));
    }

    #[test]
    fn a_photo_changed_in_place_is_seen_when_its_folder_is_looked_into() {
        let mut f = Fixture::settled("in-place");
        f.conn
            .execute_batch("UPDATE photos SET header_at = 1, fingerprint = x'01'")
            .unwrap();
        let unread = |f: &Fixture| -> i64 {
            let sql = "SELECT count(*) FROM photos WHERE header_at IS NULL";
            f.conn.query_row(sql, [], |r| r.get(0)).unwrap()
        };
        let before = f.time_of("b");
        f.write("b/2.jpg", "two, edited");
        assert_eq!(f.time_of("b"), before, "the folder does not tell");
        assert_eq!(f.quick(&[Scope::all()]).read, 0);
        assert_eq!(unread(&f), 0);
        let r = f.quick(&[Scope::Folder("b".into())]);
        assert_eq!((r.folders, r.read), (1, 1), "it alone");
        assert_eq!(unread(&f), 1);
        // A full look sees them all.
        let a = f.time_of("a");
        f.write("a/1.jpg", "one, edited");
        f.set_time("a", a);
        f.scan();
        assert_eq!(unread(&f), 2);
    }

    #[test]
    fn a_folder_looked_into_brings_its_new_folders() {
        let mut f = Fixture::settled("look-into");
        f.mkdir("b/new/er");
        f.write("b/new/er/9.jpg", "nine");
        fs::remove_dir_all(f.root.join("b/deep")).unwrap();
        let r = f.quick(&[Scope::Folder("b".into())]);
        assert_eq!((r.folders, r.added, r.newly_missing), (3, 1, 1));
        f.age(1);
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.added, r.newly_missing, r.restored), (0, 0, 0));
    }

    /// Keeps what the scan says of how far it will go, and got.
    struct Count {
        known: u64,
        folders: u64,
        out: Option<PathBuf>,
    }
    impl Hooks for Count {
        fn skip(&self, dir: &Path) -> bool {
            self.out.as_deref() == Some(dir)
        }
        fn known(&mut self, folders: u64) {
            self.known = folders;
        }
        fn committed(&mut self, folders: u64, _: u64) {
            self.folders = folders;
        }
    }

    #[test]
    fn progress_counts_only_folders_the_scan_comes_to() {
        let f = Fixture::settled("known");
        let count = |out: Option<&str>| {
            let out = out.map(|o| f.root.join(o));
            let mut c = Count {
                known: 0,
                folders: 0,
                out,
            };
            scan(&f.conn, &f.root, &[Scope::all()], Look::Quick, &mut c).unwrap();
            (c.known, c.folders)
        };
        assert_eq!(count(None), (5, 5));
        // Left out with the folder below it, the first time and after.
        assert_eq!(count(Some("b")), (3, 3));
        assert_eq!(count(Some("b")), (3, 3));
        // Gone from the disk: known only once it was looked for.
        fs::remove_dir_all(f.root.join("a")).unwrap();
        count(Some("b"));
        assert_eq!(count(Some("b")), (2, 2));
    }

    /// Stops a scan once it has looked at some folders.
    struct StopAfter(u64, u64);
    impl Hooks for StopAfter {
        fn stopped(&self) -> bool {
            self.1 >= self.0
        }
        fn committed(&mut self, folders: u64, _: u64) {
            self.1 = folders;
        }
    }

    #[test]
    fn a_stopped_quick_scan_hides_no_loss_from_the_next() {
        let mut f = Fixture::settled("quick-stop");
        let one = f.id_of("a/1.jpg").unwrap();
        f.pick(one);
        // Moved deeper than the scan gets, its old folder read; its time as
        // it was long ago, so it would be relied on.
        fs::rename(f.root.join("a/1.jpg"), f.root.join("b/deep/1.jpg")).unwrap();
        fs::remove_dir_all(f.root.join("sub")).unwrap();
        f.age(1);
        let mut stop = StopAfter(3, 0);
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Quick, &mut stop).unwrap();
        assert!(r.stopped);
        assert_eq!((r.newly_missing, r.moved), (0, 0));
        assert_eq!(f.id_of("a/1.jpg"), Some(one), "not said to be gone");
        let r = f.quick(&[Scope::all()]);
        assert_eq!((r.moved, r.newly_missing), (1, 0));
        assert_eq!(f.id_of("b/deep/1.jpg"), Some(one));
        assert_eq!(f.quick(&[Scope::all()]).read, 0);
    }

    #[test]
    fn landed_photos_are_listed_without_a_scan() {
        let mut f = Fixture::settled("land");
        let one = f.id_of("a/1.jpg").unwrap();
        f.pick(one);
        let print = media::fingerprint(&f.root.join("a/1.jpg"))
            .unwrap()
            .to_vec();
        f.conn
            .execute(
                "UPDATE photos SET fingerprint = ?1 WHERE id = ?2",
                params![print, one],
            )
            .unwrap();
        fs::remove_file(f.root.join("a/1.jpg")).unwrap();
        f.quick(&[Scope::all()]);
        // The folder first, empty; then what comes: a photo, its sidecar, and
        // one the library had and lost, which is that photo again.
        f.mkdir("b/2026_new");
        let new = ["b/2026_new".to_string()];
        assert_eq!(land(&f.conn, &f.root, &new, &[], &mut ()).unwrap(), 0);
        f.write("b/2026_new/x.jpg", "x marks");
        f.write("b/2026_new/x.xmp", "<x/>");
        f.write("b/2026_new/1.jpg", "one");
        let files = ["x.jpg", "x.xmp", "1.jpg"].map(|n| format!("b/2026_new/{n}"));
        assert_eq!(land(&f.conn, &f.root, &[], &files, &mut ()).unwrap(), 2);
        assert!(f.id_of("b/2026_new/x.jpg").is_some());
        assert_eq!((f.id_of("b/2026_new/1.jpg"), f.flag(one)), (Some(one), 1));
        assert!(f.id_of("b/2.jpg").is_some());
        // The scans after it agree.
        let r = f.quick(&[Scope::Tree("b/2026_new".into())]);
        assert_eq!((r.added, r.newly_missing, r.read), (0, 0, 1));
        let r = f.scan();
        assert_eq!((r.added, r.newly_missing, r.moved), (0, 0, 0));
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
        let r = scan(
            &f.conn,
            &f.root,
            &[Scope::Tree("sub".into())],
            Look::Quick,
            &mut out,
        )
        .unwrap();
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
        let r = scan(&f.conn, &f.root, &[Scope::all()], Look::Full, &mut out).unwrap();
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
