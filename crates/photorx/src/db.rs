//! The SQLite store: the index of what is on disk, and (from phase 2) every
//! decision. One file, `photorx.db`, in the data folder.
//!
//! The schema version lives in `PRAGMA user_version`; `migrate` brings any
//! older database up to date, so old data folders always open (SPEC 2.6).

use std::path::Path;

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Deserializer, Serialize};

/// The database's file name, in the data folder.
pub const DB_FILE: &str = "photorx.db";

/// The schema this build writes. Bump it together with a new entry in
/// `MIGRATIONS`.
pub const SCHEMA_VERSION: i64 = 9;

/// Migrations, in order. Entry `n` takes a database from version `n` to
/// `n + 1`. Never edit a shipped entry; add a new one.
const MIGRATIONS: &[&str] = &[
    // 0 -> 1: the phase 0 index, plus the decisions table so phase 2 does
    // not need a migration of its own. `owner_id` is there for multi-user
    // later (SPEC D-3); everything is owner 1 for now.
    r#"
    CREATE TABLE folders (
        id        INTEGER PRIMARY KEY,
        path      TEXT    NOT NULL UNIQUE,      -- relative to the library; '' is the root
        parent_id INTEGER REFERENCES folders(id),
        last_seen INTEGER NOT NULL              -- scan stamp (unix ms)
    );
    CREATE TABLE photos (
        id            INTEGER PRIMARY KEY,
        folder_id     INTEGER NOT NULL REFERENCES folders(id),
        path          TEXT    NOT NULL UNIQUE,  -- relative to the library
        name          TEXT    NOT NULL,         -- file name, for sorting
        kind          TEXT    NOT NULL,         -- jpeg, raf, cr2, png, webp, tiff, bmp
        size          INTEGER NOT NULL,
        mtime_ns      INTEGER NOT NULL,
        fingerprint   BLOB,                     -- SPEC D-11; NULL until computed
        first_seen    INTEGER NOT NULL,
        last_seen     INTEGER NOT NULL,
        missing_since INTEGER                   -- set when a scan no longer finds it
    );
    CREATE INDEX photos_by_folder ON photos(folder_id, name);
    CREATE INDEX photos_by_fingerprint ON photos(fingerprint);
    CREATE TABLE decisions (
        owner_id   INTEGER NOT NULL DEFAULT 1,
        photo_id   INTEGER NOT NULL REFERENCES photos(id),
        flag       INTEGER NOT NULL DEFAULT 0,  -- -1 reject, 0 none, 1 pick
        rating     INTEGER NOT NULL DEFAULT 0,  -- 0..5
        color      TEXT,                        -- red, yellow, green, blue, purple
        title      TEXT,
        caption    TEXT,
        notes      TEXT,
        updated_at INTEGER NOT NULL,
        PRIMARY KEY (owner_id, photo_id)
    );
    "#,
    // 1 -> 2: what the header pass reads (SPEC 3.4, step 2). header_at is
    // when it ran (NULL: not yet, or the file changed since).
    r#"
    ALTER TABLE photos ADD COLUMN header_at   INTEGER;
    ALTER TABLE photos ADD COLUMN taken_at    TEXT;     -- 'YYYY-MM-DD HH:MM:SS', camera local time
    ALTER TABLE photos ADD COLUMN make        TEXT;
    ALTER TABLE photos ADD COLUMN model       TEXT;
    ALTER TABLE photos ADD COLUMN lens        TEXT;
    ALTER TABLE photos ADD COLUMN iso         INTEGER;
    ALTER TABLE photos ADD COLUMN aperture    REAL;
    ALTER TABLE photos ADD COLUMN shutter     TEXT;     -- '1/250', '2s'
    ALTER TABLE photos ADD COLUMN focal_mm    REAL;
    ALTER TABLE photos ADD COLUMN width       INTEGER;  -- as stored, before orientation
    ALTER TABLE photos ADD COLUMN height      INTEGER;
    ALTER TABLE photos ADD COLUMN orientation INTEGER;
    CREATE INDEX photos_by_folder_date ON photos(folder_id, taken_at, name);
    CREATE INDEX photos_pending_header ON photos(header_at) WHERE header_at IS NULL;
    "#,
    // 2 -> 3: settings that follow the user between devices (SPEC D-23).
    // One row per setting; the value is JSON, so a new setting needs no
    // migration, and one this build does not know is kept, not lost.
    r#"
    CREATE TABLE settings (
        owner_id INTEGER NOT NULL DEFAULT 1,
        key      TEXT    NOT NULL,
        value    TEXT    NOT NULL,             -- JSON
        PRIMARY KEY (owner_id, key)
    );
    "#,
    // 3 -> 4: the camera's burst marker (D-46): a frame's number within a
    // continuous burst, from Fujifilm's maker note. Fujifilm photos are
    // read again to fill it in; the header pass does that in the
    // background, as on the first scan.
    r#"
    ALTER TABLE photos ADD COLUMN seq INTEGER;
    UPDATE photos SET header_at = NULL WHERE make = 'FUJIFILM' AND missing_since IS NULL;
    "#,
    // 4 -> 5: edit mode (SPEC 15.3, D-45). One edit per photo: the steps
    // that render, as a glitchRx setlist (TOML), replayed on the original
    // every time; and the editor's own list (JSON), which also keeps steps
    // switched off. Keyed
    // by photo id like decisions, so a moved file keeps its edit (moves keep
    // the row, D-11).
    r#"
    CREATE TABLE edits (
        owner_id   INTEGER NOT NULL DEFAULT 1,
        photo_id   INTEGER NOT NULL REFERENCES photos(id),
        setlist    TEXT    NOT NULL,
        state      TEXT,                        -- the editor's own list (JSON)
        updated_at INTEGER NOT NULL,
        PRIMARY KEY (owner_id, photo_id)
    );
    -- Files photoRx wrote for an edit (D-54): the only files it may ever
    -- write over (Replace, Save over), and only while unchanged since
    -- (the size and modified time recorded here). Downloads leave no row.
    CREATE TABLE written (
        path       TEXT    PRIMARY KEY,         -- absolute, canonical folder
        photo_id   INTEGER NOT NULL,
        kind       TEXT    NOT NULL,            -- tiff, png, jpeg, webp, avif, setlist
        settings   TEXT,                        -- the encoder settings (JSON)
        with_setlist INTEGER NOT NULL DEFAULT 0,
        size       INTEGER NOT NULL,
        mtime_ns   INTEGER NOT NULL,
        saved_at   INTEGER NOT NULL
    );
    CREATE INDEX written_photo ON written (photo_id, saved_at);
    "#,
    // 5 -> 6: keywords (SPEC 8, D-66). A keyword is a path of levels joined
    // by `/`, kept in the case first written and matched without it; a
    // photo's keywords are rows of `photo_keywords`, keyed by photo id like
    // decisions, so they follow a moved file (D-11). Title, caption and
    // notes were in `decisions` from the start.
    //
    // `keywords_read` is when the keywords already in the photo's file were
    // read in: once (D-66), so a keyword Phil removed never comes back
    // from the file. Every header is read again to fill it in, in the
    // background, as 3 -> 4 did.
    r#"
    CREATE TABLE keywords (
        id   INTEGER PRIMARY KEY,
        path TEXT    NOT NULL UNIQUE COLLATE NOCASE
    );
    CREATE TABLE photo_keywords (
        owner_id   INTEGER NOT NULL DEFAULT 1,
        photo_id   INTEGER NOT NULL REFERENCES photos(id),
        keyword_id INTEGER NOT NULL REFERENCES keywords(id),
        PRIMARY KEY (owner_id, photo_id, keyword_id)
    );
    CREATE INDEX photo_keywords_by_keyword ON photo_keywords (keyword_id);
    ALTER TABLE photos ADD COLUMN keywords_read INTEGER;
    UPDATE photos SET header_at = NULL WHERE missing_since IS NULL;
    "#,
    // 6 -> 7: each folder's modification time when it was last read, so a
    // quick scan can pass over the ones that have not changed (SPEC 3.4).
    // NULL: read it again. -1: it is not there.
    r#"
    ALTER TABLE folders ADD COLUMN mtime_ns INTEGER;
    CREATE INDEX folders_by_parent ON folders(parent_id);
    "#,
    // 7 -> 8: libraries inside this one share this database (SPEC 3.6). A
    // library merged into it, by the folder its own database is in, from the
    // merge until config.toml says so (share.rs). The version is what keeps
    // an older photoRx from opening a shared index as if an inner library
    // were all of it.
    r#"
    CREATE TABLE merged (
        folder    TEXT    PRIMARY KEY,
        merged_at INTEGER NOT NULL
    );
    -- A photo's row goes when the photo is found under a new path, and SQLite
    -- then looks for marks that point at it. Their keys start with the owner,
    -- so without these it reads each table whole, for every photo of a
    -- renamed folder: over a minute for 120,000.
    CREATE INDEX decisions_by_photo ON decisions (photo_id);
    CREATE INDEX edits_by_photo ON edits (photo_id);
    CREATE INDEX photo_keywords_by_photo ON photo_keywords (photo_id);
    "#,
    // 8 -> 9: layouts (SPEC 16). The page is one JSON text with a version of
    // its own (layout.rs), so what a page can hold grows without a migration.
    // Its photos have rows, for what the database must follow: which photo it is.
    r#"
    CREATE TABLE layouts (
        id         INTEGER PRIMARY KEY,
        owner_id   INTEGER NOT NULL DEFAULT 1,
        library    TEXT    NOT NULL DEFAULT '',  -- the folder open then ('': all)
        name       TEXT    NOT NULL,
        page       TEXT    NOT NULL,             -- JSON
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
    CREATE TABLE layout_photos (
        layout_id  INTEGER NOT NULL REFERENCES layouts(id) ON DELETE CASCADE,
        slot       TEXT    NOT NULL,             -- the page names it by this
        photo_id   INTEGER REFERENCES photos(id),
        -- or another layout, placed as a picture; neither once that is deleted
        from_layout INTEGER REFERENCES layouts(id) ON DELETE SET NULL,
        PRIMARY KEY (layout_id, slot)
    );
    CREATE INDEX layout_photos_by_photo ON layout_photos (photo_id);
    -- Pictures exported from a layout, as `written` is for edits: which layout
    -- a picture opens, and which files an export may write over.
    CREATE TABLE layout_files (
        path       TEXT    PRIMARY KEY,
        layout_id  INTEGER NOT NULL REFERENCES layouts(id) ON DELETE CASCADE,
        size       INTEGER NOT NULL,
        mtime_ns   INTEGER NOT NULL,
        saved_at   INTEGER NOT NULL
    );
    CREATE INDEX layout_files_by_layout ON layout_files (layout_id);

    -- Dupes (SPEC 3.10): a photo that is another entry for a file already here,
    -- with an edit, stars and keywords of its own. `dupe_of` is the file's own
    -- row and `dupe_no` its number: DSCF0861-dupe_1. One path may now have
    -- several rows, so the table is made again without UNIQUE on it; the index
    -- below says it for the files' own. AUTOINCREMENT: a removed dupe's id is
    -- never given to another photo, whose pictures a browser may have kept.
    CREATE TABLE photos_new (
        id            INTEGER PRIMARY KEY AUTOINCREMENT,
        folder_id     INTEGER NOT NULL REFERENCES folders(id),
        path          TEXT    NOT NULL,
        name          TEXT    NOT NULL,
        kind          TEXT    NOT NULL,
        size          INTEGER NOT NULL,
        mtime_ns      INTEGER NOT NULL,
        fingerprint   BLOB,
        first_seen    INTEGER NOT NULL,        -- a dupe's: when it was made
        last_seen     INTEGER NOT NULL,
        missing_since INTEGER,
        header_at     INTEGER,
        taken_at      TEXT,
        make          TEXT,
        model         TEXT,
        lens          TEXT,
        iso           INTEGER,
        aperture      REAL,
        shutter       TEXT,
        focal_mm      REAL,
        width         INTEGER,
        height        INTEGER,
        orientation   INTEGER,
        seq           INTEGER,
        keywords_read INTEGER,
        dupe_of       INTEGER REFERENCES photos(id),
        dupe_no       INTEGER
    );
    INSERT INTO photos_new (id, folder_id, path, name, kind, size, mtime_ns, fingerprint,
        first_seen, last_seen, missing_since, header_at, taken_at, make, model, lens, iso,
        aperture, shutter, focal_mm, width, height, orientation, seq, keywords_read)
    SELECT id, folder_id, path, name, kind, size, mtime_ns, fingerprint,
        first_seen, last_seen, missing_since, header_at, taken_at, make, model, lens, iso,
        aperture, shutter, focal_mm, width, height, orientation, seq, keywords_read
    FROM photos;
    DROP TABLE photos;
    ALTER TABLE photos_new RENAME TO photos;
    CREATE INDEX photos_by_folder ON photos(folder_id, name);
    CREATE INDEX photos_by_fingerprint ON photos(fingerprint);
    CREATE INDEX photos_by_folder_date ON photos(folder_id, taken_at, name);
    CREATE INDEX photos_pending_header ON photos(header_at) WHERE header_at IS NULL;
    CREATE UNIQUE INDEX photos_by_path ON photos(path) WHERE dupe_of IS NULL;
    CREATE INDEX photos_by_dupe ON photos(dupe_of);
    -- What is known of the file, its dupes know too: moved, changed, missing or
    -- read again, they follow here, so no other code has to remember them.
    CREATE TRIGGER dupes_follow AFTER UPDATE ON photos
    WHEN new.dupe_of IS NULL AND EXISTS (SELECT 1 FROM photos WHERE dupe_of = new.id)
    BEGIN
        UPDATE photos SET
            folder_id = new.folder_id, path = new.path, kind = new.kind, size = new.size,
            -- The name without its ending (all after the last dot), the number, the ending.
            name = rtrim(rtrim(new.name, replace(new.name, '.', '')), '.') || '-dupe_' || dupe_no
                || substr(new.name, length(rtrim(new.name, replace(new.name, '.', '')))),
            mtime_ns = new.mtime_ns, fingerprint = new.fingerprint, last_seen = new.last_seen,
            missing_since = new.missing_since, header_at = new.header_at,
            taken_at = new.taken_at, make = new.make, model = new.model, lens = new.lens,
            iso = new.iso, aperture = new.aperture, shutter = new.shutter,
            focal_mm = new.focal_mm, width = new.width, height = new.height,
            orientation = new.orientation, seq = new.seq
        WHERE dupe_of = new.id;
    END;
    "#,
];

/// Open (or create) the database and bring it to `SCHEMA_VERSION`.
pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    // WAL lets readers carry on while the scanner writes; NORMAL sync is
    // safe with WAL (a power cut can lose the last commit, never corrupt).
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    )?;
    // The scanner and the header pass write on connections of their own.
    // When one holds the write lock, a writer here waits for it instead of
    // failing at once.
    conn.busy_handler(Some(wait_for_lock))?;
    migrate_file(&mut conn, path)?;
    Ok(conn)
}

/// How a connection waits for another's write lock: try again every 2 ms,
/// for up to 10 s. SQLite's own `busy_timeout` backs off to 100 ms naps,
/// which oversleeps the short gaps between a scan's batches (each holds the
/// lock for milliseconds); checking often gets a save in at the first gap.
fn wait_for_lock(tries: i32) -> bool {
    if tries >= 5_000 {
        return false;
    }
    std::thread::sleep(std::time::Duration::from_millis(2));
    true
}

/// A fresh database in memory, for tests.
#[cfg(test)]
pub fn open_in_memory() -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrate(&mut conn, SCHEMA_VERSION)?;
    Ok(conn)
}

fn version_of(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// Bring the database at `path` up to date, with a copy of it as it was
/// put in `backups/` first. A new database needs none. No copy, no
/// migration: a full disk stops here, with nothing changed.
fn migrate_file(conn: &mut Connection, path: &Path) -> Result<()> {
    let version = version_of(conn)?;
    if version == 0 || version >= SCHEMA_VERSION {
        return migrate(conn, SCHEMA_VERSION);
    }
    let copy = crate::backup::before_schema(path, version + 1);
    tracing::info!(
        from = version,
        to = SCHEMA_VERSION,
        "updating the database; its copy goes to {}",
        copy.display()
    );
    crate::backup::copy_to(path, &copy)
        .context("the database needs an update, and could not be copied first")?;
    migrate(conn, SCHEMA_VERSION).with_context(|| {
        format!(
            "updating the database; a copy of it as it was is at {}",
            copy.display()
        )
    })
}

/// Run the migrations up to version `to` (every one, but in tests). Each
/// is one transaction, so one that fails leaves the database as it found it.
fn migrate(conn: &mut Connection, to: i64) -> Result<()> {
    let version = version_of(conn)?;
    if version > SCHEMA_VERSION {
        bail!(
            "the database is schema version {version}, newer than this build understands \
             ({SCHEMA_VERSION}); use a newer photorx"
        );
    }
    // A table made again (8 -> 9) is dropped while others point at it. SQLite
    // can only be told to let that be outside a transaction; what points where
    // is checked before each step is kept.
    let keys: bool = conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    conn.execute_batch("PRAGMA foreign_keys = OFF")?;
    let done = migrate_steps(conn, version, to);
    if keys {
        conn.execute_batch("PRAGMA foreign_keys = ON")?;
    }
    done
}

fn migrate_steps(conn: &mut Connection, version: i64, to: i64) -> Result<()> {
    /// Rows that point at one that is not there.
    fn astray(conn: &Connection) -> Result<usize> {
        let mut q = conn.prepare("PRAGMA foreign_key_check")?;
        let mut rows = q.query([])?;
        let mut n = 0;
        while rows.next()?.is_some() {
            n += 1;
        }
        Ok(n)
    }
    let before = astray(conn)?;
    let steps = MIGRATIONS.iter().enumerate().take(to as usize);
    for (i, sql) in steps.skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        if astray(&tx)? > before {
            bail!(
                "the update to version {} left a row pointing at nothing",
                i + 1
            );
        }
        // user_version cannot take a bound parameter.
        tx.execute_batch(&format!("PRAGMA user_version = {}", i + 1))?;
        tx.commit()?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Decisions (SPEC D-5): flag, stars, color label. Owner 1 until multi-user.

/// The one owner of every decision for now (SPEC D-3).
pub const OWNER: i64 = 1;

/// The color labels, in key order (6, 7, 8, 9, then purple).
pub const COLORS: [&str; 5] = ["red", "yellow", "green", "blue", "purple"];

/// A photo's culling decisions. A photo with no row has the default: no
/// flag, no stars, no label.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Decision {
    /// -1 reject, 0 none, 1 pick.
    pub flag: i64,
    /// 0 to 5.
    pub rating: i64,
    pub color: Option<String>,
}

/// A change to a decision. Absent fields stay as they are; `color: null`
/// clears the label, and so does `null` or `""` for the texts. Keywords
/// are added and removed by name, so a change to several photos never
/// touches keywords it does not name (D-66).
#[derive(Debug, Default, Deserialize)]
pub struct DecisionPatch {
    pub flag: Option<i64>,
    pub rating: Option<i64>,
    #[serde(default, deserialize_with = "present")]
    pub color: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub title: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub caption: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub notes: Option<Option<String>>,
    #[serde(default)]
    pub keywords_add: Vec<String>,
    #[serde(default)]
    pub keywords_remove: Vec<String>,
}

/// The longest title, caption and notes, in characters.
pub const MAX_TITLE: usize = 200;
pub const MAX_CAPTION: usize = 2_000;
pub const MAX_NOTES: usize = 10_000;
/// The most keywords one change may add or remove, per photo.
pub const MAX_KEYWORDS: usize = 100;

/// What Phil wrote about a photo (SPEC 8): title, caption, notes and
/// keywords. Separate from the culling `Decision`, which the grid loads for
/// every photo; this is loaded for one photo at a time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Described {
    pub title: Option<String>,
    pub caption: Option<String>,
    pub notes: Option<String>,
    /// Sorted without regard to case.
    pub keywords: Vec<String>,
}

/// Tells "field absent" (None) from "field is null" (Some(None)). Serde's
/// default folds both into None; this runs only when the field is present.
fn present<'de, D, T>(d: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

impl DecisionPatch {
    /// Check the values before anything is written.
    pub fn validate(&self) -> std::result::Result<(), String> {
        if let Some(f) = self.flag
            && !(-1..=1).contains(&f)
        {
            return Err(format!("flag must be -1, 0 or 1, not {f}"));
        }
        if let Some(r) = self.rating
            && !(0..=5).contains(&r)
        {
            return Err(format!("rating must be 0 to 5, not {r}"));
        }
        if let Some(Some(c)) = &self.color
            && !COLORS.contains(&c.as_str())
        {
            return Err(format!(
                "color must be one of {COLORS:?} or null, not {c:?}"
            ));
        }
        for (name, text, max) in [
            ("title", &self.title, MAX_TITLE),
            ("caption", &self.caption, MAX_CAPTION),
            ("notes", &self.notes, MAX_NOTES),
        ] {
            if let Some(Some(t)) = text
                && t.chars().count() > max
            {
                return Err(format!("{name} is longer than {max} characters"));
            }
        }
        for list in [&self.keywords_add, &self.keywords_remove] {
            if list.len() > MAX_KEYWORDS {
                return Err(format!("at most {MAX_KEYWORDS} keywords at a time"));
            }
            if let Some(bad) = list.iter().find(|k| crate::keywords::clean(k).is_none()) {
                return Err(format!("{bad:?} is not a keyword"));
            }
        }
        Ok(())
    }

    /// Whether it changes anything `Described` holds.
    pub fn describes(&self) -> bool {
        self.title.is_some()
            || self.caption.is_some()
            || self.notes.is_some()
            || !self.keywords_add.is_empty()
            || !self.keywords_remove.is_empty()
    }
}

/// A text as stored: trimmed at the ends, None when empty.
fn text(t: &Option<String>) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
}

/// Apply a validated patch to a photo's decision and return the result.
/// None when there is no such photo.
pub fn update_decision(
    conn: &mut Connection,
    photo_id: i64,
    patch: &DecisionPatch,
    now_ms: i64,
) -> Result<Option<Decision>> {
    // Immediate: it reads, then writes. A deferred transaction would have
    // to upgrade its read to a write, which fails outright (no waiting)
    // if the scanner committed in between.
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let d = apply_decision(&tx, photo_id, patch, now_ms)?;
    tx.commit()?;
    Ok(d)
}

/// A photo's edit, as saved.
#[derive(Debug, PartialEq)]
pub struct Edit {
    /// The steps that render, as a glitchRx setlist.
    pub setlist: String,
    /// The editor's own list, as it sent it (JSON), if it sent one.
    pub state: Option<String>,
    pub updated_at: i64,
}

/// A photo's edit, or None.
pub fn edit(conn: &Connection, photo_id: i64) -> Result<Option<Edit>> {
    Ok(conn
        .query_row(
            "SELECT setlist, state, updated_at FROM edits WHERE owner_id = 1 AND photo_id = ?1",
            [photo_id],
            |r| {
                Ok(Edit {
                    setlist: r.get(0)?,
                    state: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            },
        )
        .optional()?)
}

/// A file photoRx wrote for an edit (D-54).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub path: String,
    pub photo_id: i64,
    /// The format's name (`tiff`, ...), or `setlist` for one beside it.
    pub kind: String,
    /// The encoder settings it was written with (JSON), for Save over.
    pub settings: Option<String>,
    /// A picture saved with its setlist beside it.
    pub with_setlist: bool,
    pub size: i64,
    pub mtime_ns: i64,
    pub saved_at: i64,
}

fn written_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Written> {
    Ok(Written {
        path: r.get(0)?,
        photo_id: r.get(1)?,
        kind: r.get(2)?,
        settings: r.get(3)?,
        with_setlist: r.get(4)?,
        size: r.get(5)?,
        mtime_ns: r.get(6)?,
        saved_at: r.get(7)?,
    })
}

const WRITTEN_COLS: &str = "path, photo_id, kind, settings, with_setlist, size, mtime_ns, saved_at";

/// Record a file photoRx wrote (or wrote again).
pub fn record_written(conn: &Connection, w: &Written) -> Result<()> {
    conn.execute(
        &format!("INSERT OR REPLACE INTO written ({WRITTEN_COLS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"),
        params![w.path, w.photo_id, w.kind, w.settings, w.with_setlist, w.size, w.mtime_ns, w.saved_at],
    )?;
    Ok(())
}

/// What photoRx wrote at `path`, if it wrote anything there.
pub fn written(conn: &Connection, path: &str) -> Result<Option<Written>> {
    Ok(conn
        .query_row(
            &format!("SELECT {WRITTEN_COLS} FROM written WHERE path = ?1"),
            [path],
            written_row,
        )
        .optional()?)
}

/// The pictures written for a photo's edit, newest first (setlists left out).
pub fn written_for(conn: &Connection, photo_id: i64) -> Result<Vec<Written>> {
    let mut q = conn.prepare_cached(&format!(
        "SELECT {WRITTEN_COLS} FROM written WHERE photo_id = ?1 AND kind != 'setlist' \
         ORDER BY saved_at DESC, rowid DESC LIMIT 20"
    ))?;
    let rows = q.query_map([photo_id], written_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Make a dupe of a photo (SPEC 3.10): another entry for the same file, which
/// is not touched. It starts with all the photo has (edit, flag, stars, label,
/// texts, keywords) and goes its own way from there. A dupe's dupe is one more
/// of the file. None if there is no such photo.
pub fn dupe(conn: &Connection, photo_id: i64, now_ms: i64) -> Result<Option<i64>> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let Some(of) = tx
        .query_row(
            "SELECT coalesce(dupe_of, id) FROM photos WHERE id = ?1",
            [photo_id],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
    else {
        return Ok(None);
    };
    // When it was made is also what tells a file's dupes apart when libraries
    // are merged or put back (share.rs), so no two have the same.
    let now_ms: i64 = tx.query_row(
        "SELECT max(?2, coalesce(max(first_seen), 0) + 1) FROM photos WHERE dupe_of = ?1",
        [of, now_ms],
        |r| r.get(0),
    )?;
    let new = add_dupe(&tx, of, None, now_ms)?;
    tx.execute(
        "UPDATE photos SET keywords_read = (SELECT keywords_read FROM photos WHERE id = ?2)
         WHERE id = ?1",
        [new, photo_id],
    )?;
    for sql in [
        "INSERT INTO decisions (owner_id, photo_id, flag, rating, color, title, caption, notes, updated_at)
         SELECT owner_id, ?1, flag, rating, color, title, caption, notes, ?3
         FROM decisions WHERE photo_id = ?2",
        "INSERT INTO edits (owner_id, photo_id, setlist, state, updated_at)
         SELECT owner_id, ?1, setlist, state, ?3 FROM edits WHERE photo_id = ?2",
        "INSERT INTO photo_keywords (owner_id, photo_id, keyword_id)
         SELECT owner_id, ?1, keyword_id FROM photo_keywords WHERE photo_id = ?2 AND ?3 > 0",
    ] {
        tx.execute(sql, params![new, photo_id, now_ms])?;
    }
    tx.commit()?;
    Ok(Some(new))
}

/// Whether this is a dupe, not its file's own entry: only that one may save to
/// the file.
pub fn is_dupe(conn: &Connection, photo_id: i64) -> Result<bool> {
    Ok(conn
        .prepare_cached("SELECT 1 FROM photos WHERE id = ?1 AND dupe_of IS NOT NULL")?
        .exists([photo_id])?)
}

/// A bare dupe of the file whose own row is `of`, made at `made`: with the
/// number `no` if it is free, else the one after the highest. Everything else
/// comes from the file's row, by the trigger that keeps them alike.
pub fn add_dupe(conn: &Connection, of: i64, no: Option<i64>, made: i64) -> Result<i64> {
    let free = match no {
        Some(no) => !conn
            .prepare_cached("SELECT 1 FROM photos WHERE dupe_of = ?1 AND dupe_no = ?2")?
            .exists([of, no])?,
        None => false,
    };
    let no = match no.filter(|_| free) {
        Some(no) => no,
        None => conn.query_row(
            "SELECT coalesce(max(dupe_no), 0) + 1 FROM photos WHERE dupe_of = ?1",
            [of],
            |r| r.get(0),
        )?,
    };
    let id = conn.query_row(
        "INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen,
                             keywords_read, dupe_of, dupe_no)
         SELECT folder_id, path, name, kind, size, mtime_ns, ?2, last_seen, ?2, id, ?3
         FROM photos WHERE id = ?1 AND dupe_of IS NULL RETURNING id",
        params![of, made, no],
        |r| r.get(0),
    )?;
    conn.execute("UPDATE photos SET name = name WHERE id = ?1", [of])?;
    Ok(id)
}

/// Take a dupe away, with its edit and marks. Its place on a layout stays,
/// empty. The file's own row is never taken: false for one, or no photo.
pub fn undupe(conn: &Connection, photo_id: i64) -> Result<bool> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    if !tx
        .prepare("SELECT 1 FROM photos WHERE id = ?1 AND dupe_of IS NOT NULL")?
        .exists([photo_id])?
    {
        return Ok(false);
    }
    for sql in [
        "DELETE FROM decisions WHERE photo_id = ?1",
        "DELETE FROM edits WHERE photo_id = ?1",
        "DELETE FROM photo_keywords WHERE photo_id = ?1",
        "DELETE FROM written WHERE photo_id = ?1",
        "UPDATE layout_photos SET photo_id = NULL WHERE photo_id = ?1",
        "DELETE FROM photos WHERE id = ?1",
    ] {
        tx.execute(sql, [photo_id])?;
    }
    tx.commit()?;
    Ok(true)
}

/// What came of `set_edit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetEdit {
    /// Saved, or already so: the edit's `updated_at` now (None: no edit).
    Done(Option<i64>),
    /// The photo's edit is not the one the caller read. Nothing is written.
    Changed,
    NoPhoto,
}

/// Save a photo's edit (the setlist and the editor's list), replacing the
/// one before; `None` removes it (the photo is back to its original). The
/// setlist is checked by the caller.
///
/// `base` is the `updated_at` of the edit the caller read and is replacing
/// (None: it had none). If the photo's edit is another by now, or the caller
/// never read it, nothing is written: this is the one place an edit is
/// replaced, so no page, however wrong, can wipe out an edit it has not
/// seen. The same edit sent twice (its first answer was lost) is fine.
pub fn set_edit(
    conn: &Connection,
    photo_id: i64,
    base: Option<i64>,
    new: Option<(&str, Option<&str>)>,
    now_ms: i64,
) -> Result<SetEdit> {
    // Read and written as one, also against another program on this file.
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let conn = &tx;
    let known: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM photos WHERE id = ?1)",
        [photo_id],
        |r| r.get(0),
    )?;
    if !known {
        return Ok(SetEdit::NoPhoto);
    }
    let old = edit(conn, photo_id)?;
    let stamp = old.as_ref().map(|e| e.updated_at);
    if old
        .as_ref()
        .map(|e| (e.setlist.as_str(), e.state.as_deref()))
        == new
    {
        return Ok(SetEdit::Done(stamp));
    }
    if stamp != base {
        return Ok(SetEdit::Changed);
    }
    // Always a new stamp, whatever the clock does: it names the edit.
    let now_ms = stamp.map_or(now_ms, |s| now_ms.max(s + 1));
    match new {
        Some((setlist, state)) => conn.execute(
            "INSERT INTO edits (owner_id, photo_id, setlist, state, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT (owner_id, photo_id)
             DO UPDATE SET setlist = ?2, state = ?3, updated_at = ?4",
            params![photo_id, setlist, state, now_ms],
        )?,
        None => conn.execute(
            "DELETE FROM edits WHERE owner_id = 1 AND photo_id = ?1",
            [photo_id],
        )?,
    };
    tx.commit()?;
    Ok(SetEdit::Done(new.map(|_| now_ms)))
}

/// Several changes at once, all or none: a stack's files are decided
/// together (D-22), so a failure never leaves half a stack changed. Each
/// photo has its own patch, since undoing a stack puts back what each file
/// was, which may differ. None if any photo is unknown (nothing changes).
pub fn update_decisions(
    conn: &mut Connection,
    changes: &[(i64, DecisionPatch)],
    now_ms: i64,
) -> Result<Option<Vec<(i64, Decision)>>> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut out = Vec::with_capacity(changes.len());
    for (id, patch) in changes {
        match apply_decision(&tx, *id, patch, now_ms)? {
            Some(d) => out.push((*id, d)),
            None => return Ok(None), // dropped: rolls back
        }
    }
    tx.commit()?;
    Ok(Some(out))
}

/// One photo's change inside a transaction; None if there is no such photo.
fn apply_decision(
    tx: &rusqlite::Transaction<'_>,
    photo_id: i64,
    patch: &DecisionPatch,
    now_ms: i64,
) -> Result<Option<Decision>> {
    let exists: Option<i64> = tx
        .query_row("SELECT id FROM photos WHERE id = ?1", [photo_id], |r| {
            r.get(0)
        })
        .optional()?;
    if exists.is_none() {
        return Ok(None);
    }
    let mut d: Decision = tx
        .query_row(
            "SELECT flag, rating, color FROM decisions WHERE owner_id = ?1 AND photo_id = ?2",
            params![OWNER, photo_id],
            |r| {
                Ok(Decision {
                    flag: r.get(0)?,
                    rating: r.get(1)?,
                    color: r.get(2)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default();
    if let Some(f) = patch.flag {
        d.flag = f;
    }
    if let Some(r) = patch.rating {
        d.rating = r;
    }
    if let Some(c) = &patch.color {
        d.color = c.clone();
    }
    tx.execute(
        "INSERT INTO decisions (owner_id, photo_id, flag, rating, color, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (owner_id, photo_id) DO UPDATE SET
             flag = excluded.flag, rating = excluded.rating,
             color = excluded.color, updated_at = excluded.updated_at",
        params![OWNER, photo_id, d.flag, d.rating, d.color, now_ms],
    )?;
    for (column, value) in [
        ("title", &patch.title),
        ("caption", &patch.caption),
        ("notes", &patch.notes),
    ] {
        if let Some(v) = value {
            tx.execute(
                &format!(
                    "UPDATE decisions SET {column} = ?3 WHERE owner_id = ?1 AND photo_id = ?2"
                ),
                params![OWNER, photo_id, text(v)],
            )?;
        }
    }
    add_keywords(tx, photo_id, &patch.keywords_add)?;
    remove_keywords(tx, photo_id, &patch.keywords_remove)?;
    Ok(Some(d))
}

// ---------------------------------------------------------------------------
// Keywords (SPEC 8, D-66)

/// The keyword's id, made if it is new. `path` is already clean.
fn keyword_id(conn: &Connection, path: &str) -> Result<i64> {
    conn.execute("INSERT OR IGNORE INTO keywords (path) VALUES (?1)", [path])?;
    Ok(
        conn.query_row("SELECT id FROM keywords WHERE path = ?1", [path], |r| {
            r.get(0)
        })?,
    )
}

/// Give a photo keywords (as typed: cleaned here; ones that clean to
/// nothing are skipped). One it has already is left as it is.
pub fn add_keywords(conn: &Connection, photo_id: i64, keywords: &[String]) -> Result<()> {
    for k in keywords.iter().filter_map(|k| crate::keywords::clean(k)) {
        let id = keyword_id(conn, &k)?;
        conn.execute(
            "INSERT OR IGNORE INTO photo_keywords (owner_id, photo_id, keyword_id) VALUES (?1, ?2, ?3)",
            params![OWNER, photo_id, id],
        )?;
    }
    Ok(())
}

/// Take keywords off a photo: exactly those named (case aside), never the
/// ones under them. A keyword no photo has any more is dropped.
pub fn remove_keywords(conn: &Connection, photo_id: i64, keywords: &[String]) -> Result<()> {
    if keywords.is_empty() {
        return Ok(());
    }
    for k in keywords.iter().filter_map(|k| crate::keywords::clean(k)) {
        conn.execute(
            "DELETE FROM photo_keywords WHERE owner_id = ?1 AND photo_id = ?2
             AND keyword_id = (SELECT id FROM keywords WHERE path = ?3)",
            params![OWNER, photo_id, k],
        )?;
    }
    prune_keywords(conn)
}

/// Drop keywords no photo has.
fn prune_keywords(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM keywords WHERE id NOT IN (SELECT keyword_id FROM photo_keywords)",
        [],
    )?;
    Ok(())
}

/// What Phil wrote about a photo (all empty for a photo with nothing).
pub fn described(conn: &Connection, photo_id: i64) -> Result<Described> {
    let mut d: Described = conn
        .query_row(
            "SELECT title, caption, notes FROM decisions WHERE owner_id = ?1 AND photo_id = ?2",
            params![OWNER, photo_id],
            |r| {
                Ok(Described {
                    title: r.get(0)?,
                    caption: r.get(1)?,
                    notes: r.get(2)?,
                    keywords: Vec::new(),
                })
            },
        )
        .optional()?
        .unwrap_or_default();
    let mut q = conn.prepare_cached(
        "SELECT k.path FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id
         WHERE pk.owner_id = ?1 AND pk.photo_id = ?2 ORDER BY k.path COLLATE NOCASE",
    )?;
    d.keywords = q
        .query_map(params![OWNER, photo_id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(d)
}

/// The keywords read from a photo's file, taken in once (D-66): added to
/// what the photo has, and the photo marked so it is never done again.
pub fn read_in_keywords(
    conn: &Connection,
    photo_id: i64,
    keywords: &[String],
    now_ms: i64,
) -> Result<()> {
    add_keywords(conn, photo_id, keywords)?;
    conn.execute(
        "UPDATE photos SET keywords_read = ?2 WHERE id = ?1",
        params![photo_id, now_ms],
    )?;
    Ok(())
}

/// A keyword and how many photos have it (photos still on disk).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeywordCount {
    pub path: String,
    pub count: i64,
}

/// Every keyword, sorted without regard to case, with its count. A parent
/// that no photo has itself (only its children) is not listed. In a library
/// inside another (`view`), only its own photos and their keywords.
pub fn keyword_counts(conn: &Connection, view: &str) -> Result<Vec<KeywordCount>> {
    let mut q = conn.prepare_cached(&format!(
        "SELECT k.path, sum(p.missing_since IS NULL) FROM keywords k
         JOIN photo_keywords pk ON pk.keyword_id = k.id AND pk.owner_id = ?1
         JOIN photos p ON p.id = pk.photo_id
         WHERE {}
         GROUP BY k.id ORDER BY k.path COLLATE NOCASE",
        crate::view::sql("p.path", "?2")
    ))?;
    let rows = q.query_map(params![OWNER, view], |r| {
        Ok(KeywordCount {
            path: r.get(0)?,
            count: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The photos (still on disk) that have `path` or a keyword under it: a
/// keyword in the filter (`travel` shows `travel/dc` too).
pub fn photos_with_keyword(conn: &Connection, path: &str) -> Result<Vec<i64>> {
    let tree: Vec<i64> = keyword_tree(conn, path)?
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let mut q = conn.prepare_cached(
        "SELECT pk.photo_id FROM photo_keywords pk JOIN photos p ON p.id = pk.photo_id
         WHERE pk.owner_id = ?1 AND pk.keyword_id = ?2 AND p.missing_since IS NULL",
    )?;
    let mut ids = std::collections::BTreeSet::new();
    for k in tree {
        for id in q.query_map(params![OWNER, k], |r| r.get::<_, i64>(0))? {
            ids.insert(id?);
        }
    }
    Ok(ids.into_iter().collect())
}

/// A keyword and which of some photos have it (a selection's keywords).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeywordHolders {
    pub path: String,
    pub ids: Vec<i64>,
}

/// The keywords on any of `ids`, sorted without regard to case, each with
/// the photos among `ids` that have it: what the selection sheet shows as
/// "on all" and "on 3 of 7".
pub fn keywords_of(conn: &Connection, ids: &[i64]) -> Result<Vec<KeywordHolders>> {
    let mut q = conn.prepare_cached(
        "SELECT k.path FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id
         WHERE pk.owner_id = ?1 AND pk.photo_id = ?2",
    )?;
    // Keyed by the folded path, as the keywords table matches them.
    let mut by: std::collections::BTreeMap<String, KeywordHolders> = Default::default();
    let mut seen = std::collections::HashSet::new();
    for &id in ids {
        if !seen.insert(id) {
            continue;
        }
        let paths = q.query_map(params![OWNER, id], |r| r.get::<_, String>(0))?;
        for path in paths {
            let path = path?;
            by.entry(path.to_ascii_lowercase())
                .or_insert_with(|| KeywordHolders { path, ids: vec![] })
                .ids
                .push(id);
        }
    }
    Ok(by.into_values().collect())
}

/// The keywords at `path` and under it (`travel`, `travel/dc`, ...), with
/// their ids.
fn keyword_tree(conn: &Connection, path: &str) -> Result<Vec<(i64, String)>> {
    // `/` sorts just before `0`: a range on the children, then the keyword
    // itself; `like` would treat `_` and `%` in names as wildcards.
    let mut q = conn.prepare_cached(
        "SELECT id, path FROM keywords WHERE path = ?1 COLLATE NOCASE
         OR (lower(path) >= lower(?1) || '/' AND lower(path) < lower(?1) || '0')",
    )?;
    let rows = q.query_map([path], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Rename a keyword everywhere, the keywords under it with it
/// (`travel/balitmore` to `travel/baltimore`). Renaming onto a keyword
/// that exists merges the two. Returns how many keywords changed; zero
/// when there is no such keyword. Both names are already clean.
///
/// In a library inside another (`view`), only its own photos change: those
/// outside it, which the page does not show, keep the old name.
pub fn rename_keyword(conn: &mut Connection, view: &str, from: &str, to: &str) -> Result<usize> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let tree = keyword_tree(&tx, from)?;
    let mut changed = 0;
    for (id, path) in &tree {
        let (here, elsewhere) = keyword_used(&tx, view, *id)?;
        if elsewhere && !here {
            continue;
        }
        changed += 1;
        // The part below `from`, kept as it is.
        let rest = &path[from.len()..];
        let new = format!("{to}{rest}");
        let target: Option<i64> = tx
            .query_row(
                "SELECT id FROM keywords WHERE path = ?1 AND id != ?2",
                params![new, id],
                |r| r.get(0),
            )
            .optional()?;
        // Used outside the view too: that one stays, for the photos there.
        // (A name changed only in its capitals is one keyword all the same.)
        if elsewhere && !new.eq_ignore_ascii_case(path) {
            let to = keyword_id(&tx, &new)?;
            tx.execute(
                &format!(
                    "INSERT OR IGNORE INTO photo_keywords (owner_id, photo_id, keyword_id)
                     SELECT owner_id, photo_id, ?3 FROM photo_keywords
                     WHERE keyword_id = ?1 AND {}",
                    in_view("?2")
                ),
                params![id, view, to],
            )?;
            take_keyword_off(&tx, view, *id)?;
            continue;
        }
        match target {
            // A merge: the photos move to the keyword that exists.
            Some(t) => {
                tx.execute(
                    "INSERT OR IGNORE INTO photo_keywords (owner_id, photo_id, keyword_id)
                     SELECT owner_id, photo_id, ?2 FROM photo_keywords WHERE keyword_id = ?1",
                    params![id, t],
                )?;
                tx.execute("DELETE FROM photo_keywords WHERE keyword_id = ?1", [id])?;
                tx.execute("DELETE FROM keywords WHERE id = ?1", [id])?;
            }
            None => {
                tx.execute(
                    "UPDATE keywords SET path = ?2 WHERE id = ?1",
                    params![id, new],
                )?;
            }
        }
    }
    tx.commit()?;
    Ok(changed)
}

/// SQL: whether `photo_id` is a photo of the open library, `param`.
fn in_view(param: &str) -> String {
    format!(
        "photo_id IN (SELECT id FROM photos WHERE {})",
        crate::view::sql("path", param)
    )
}

/// Whether photos in the view have a keyword, and photos outside it.
fn keyword_used(conn: &Connection, view: &str, id: i64) -> Result<(bool, bool)> {
    if view.is_empty() {
        return Ok((true, false));
    }
    let any = |not: &str| {
        conn.query_row(
            &format!(
                "SELECT EXISTS (SELECT 1 FROM photo_keywords
                                WHERE keyword_id = ?1 AND {not} {})",
                in_view("?2")
            ),
            params![id, view],
            |r| r.get(0),
        )
    };
    Ok((any("")?, any("NOT")?))
}

/// Take one keyword off the view's photos.
fn take_keyword_off(conn: &Connection, view: &str, id: i64) -> Result<()> {
    conn.execute(
        &format!(
            "DELETE FROM photo_keywords WHERE keyword_id = ?1 AND {}",
            in_view("?2")
        ),
        params![id, view],
    )?;
    Ok(())
}

/// Take a keyword, and the keywords under it, off every photo; in a library
/// inside another (`view`), off its own. Returns how many keywords went.
pub fn delete_keyword(conn: &mut Connection, view: &str, path: &str) -> Result<usize> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let tree = keyword_tree(&tx, path)?;
    let mut gone = 0;
    for (id, _) in &tree {
        let (here, elsewhere) = keyword_used(&tx, view, *id)?;
        if elsewhere {
            take_keyword_off(&tx, view, *id)?;
            gone += usize::from(here);
            continue;
        }
        tx.execute("DELETE FROM photo_keywords WHERE keyword_id = ?1", [id])?;
        tx.execute("DELETE FROM keywords WHERE id = ?1", [id])?;
        gone += 1;
    }
    tx.commit()?;
    Ok(gone)
}

/// The folder row that holds projects opened from outside the library
/// (D-86): a `.phrx` double-clicked on the Desktop, say. Its path, `/`, is
/// no library-relative path (those never start with `/`), and the photos
/// under it carry absolute paths, which `library.join` leaves as they are.
/// The scan, the folder tree, the grid and Find all leave this folder and
/// its photos alone.
pub const LOOSE_FOLDER: &str = "/";

/// Is this photo path one of the loose projects (absolute, D-86)?
pub fn is_loose(path: &str) -> bool {
    path.starts_with('/')
}

/// A `.phrx` is the work, as any document is: once its file is another
/// version than the one photoRx last read or wrote (saved on another
/// computer, copied over), the changes held here for the old one are
/// dropped, and the file's own steps open. True if they were.
///
/// `written` has the version last read or written, so photoRx's own save is
/// no change, and changes made after it stay. A file only touched (a copy or
/// a sync gave it a new time) is the same version: a zip's last bytes hold
/// a checksum of everything in it, and the fingerprint reads them.
///
/// `abs` is the file, `size` and `mtime_ns` as it is on disk now; called
/// before the photo's row takes them.
pub fn follow_project(
    conn: &Connection,
    photo_id: i64,
    abs: &str,
    size: i64,
    mtime_ns: i64,
) -> Result<bool> {
    // A dupe's edit is its own, and was never the file's.
    if edit(conn, photo_id)?.is_none() || is_dupe(conn, photo_id)? {
        return Ok(false);
    }
    let (row_size, row_mtime, print): (i64, i64, Option<Vec<u8>>) = conn.query_row(
        "SELECT size, mtime_ns, fingerprint FROM photos WHERE id = ?1",
        [photo_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let record = written(conn, abs)?;
    let known = record
        .as_ref()
        .map_or((row_size, row_mtime), |w| (w.size, w.mtime_ns));
    if known == (size, mtime_ns) {
        return Ok(false);
    }
    // The fingerprint is the known version's only if the row is.
    if known == (row_size, row_mtime)
        && size == row_size
        && let Some(print) = print
        && crate::media::fingerprint(Path::new(abs)).is_ok_and(|now| now[..] == print[..])
    {
        if let Some(w) = record {
            record_written(conn, &Written { mtime_ns, ..w })?;
        }
        return Ok(false);
    }
    conn.execute(
        "DELETE FROM edits WHERE owner_id = 1 AND photo_id = ?1",
        [photo_id],
    )?;
    tracing::info!(
        photo = photo_id,
        "{abs} changed on disk: its own steps open"
    );
    Ok(true)
}

/// The project at `path` (as its photo row has it) was just written from
/// photo `from`'s edit. If that is another photo (Save over, from the raw it
/// was made of), the project is what was written: changes held here for its
/// older version are dropped.
pub fn project_written(conn: &Connection, path: &str, from: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM edits WHERE owner_id = 1 AND photo_id IN
             (SELECT id FROM photos WHERE path = ?1 AND id <> ?2 AND dupe_of IS NULL)",
        params![path, from],
    )?;
    Ok(())
}

/// The id of a project opened from outside the library (D-86), the row
/// made the first time. `abs` is canonical. Opened again after it changed
/// on disk (saved elsewhere, copied over), the row takes the new size and
/// time, and the file's own steps open (`follow_project`). A new or changed row waits for the
/// header pass (camera, date, size), as a scanned photo does.
pub fn open_loose(
    conn: &Connection,
    abs: &str,
    name: &str,
    size: i64,
    mtime_ns: i64,
) -> Result<i64> {
    debug_assert!(is_loose(abs));
    let now = crate::scan::now_ms();
    conn.execute(
        "INSERT INTO folders (path, parent_id, last_seen)
         SELECT ?1, NULL, 0 WHERE NOT EXISTS (SELECT 1 FROM folders WHERE path = ?1)",
        [LOOSE_FOLDER],
    )?;
    let folder: i64 = conn.query_row(
        "SELECT id FROM folders WHERE path = ?1",
        [LOOSE_FOLDER],
        |r| r.get(0),
    )?;
    let known: Option<(i64, i64, i64)> = conn
        .query_row(
            "SELECT id, size, mtime_ns FROM photos WHERE path = ?1 AND dupe_of IS NULL",
            [abs],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    match known {
        Some((id, s, m)) if s == size && m == mtime_ns => Ok(id),
        Some((id, _, _)) => {
            follow_project(conn, id, abs, size, mtime_ns)?;
            conn.execute(
                "UPDATE photos SET size = ?2, mtime_ns = ?3, fingerprint = NULL,
                        header_at = NULL, last_seen = ?4, missing_since = NULL
                 WHERE id = ?1",
                params![id, size, mtime_ns, now],
            )?;
            Ok(id)
        }
        None => {
            conn.execute(
                "INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
                 VALUES (?1, ?2, ?3, 'phrx', ?4, ?5, ?6, ?6)",
                params![folder, abs, name, size, mtime_ns, now],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }
}

/// The library's top folder (path `''`), written if it is not there yet.
pub fn ensure_root_folder(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO folders (path, parent_id, last_seen)
         SELECT '', NULL, 0 WHERE NOT EXISTS (SELECT 1 FROM folders WHERE path = '')",
        [],
    )?;
    Ok(())
}

/// A folder's row, and those of the folders above it, written if they are
/// not there yet: a library inside this one may be opened before any scan
/// has come to it. Their times stay unknown, so the next scan reads them.
pub fn ensure_folder(conn: &Connection, path: &str) -> Result<()> {
    ensure_root_folder(conn)?;
    let mut above = String::new();
    for name in path.split('/').filter(|p| !p.is_empty()) {
        let here = crate::view::full(&above, name);
        conn.execute(
            "INSERT INTO folders (path, parent_id, last_seen)
             SELECT ?1, (SELECT id FROM folders WHERE path = ?2), 0
             WHERE NOT EXISTS (SELECT 1 FROM folders WHERE path = ?1)",
            params![here, above],
        )?;
        above = here;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project opened from outside the library (D-86) keeps one row,
    /// reused while it is unchanged; changed on disk, the edit made here
    /// is dropped so the file's own steps open.
    #[test]
    fn a_loose_project_keeps_its_row() {
        let conn = open_in_memory().unwrap();
        ensure_root_folder(&conn).unwrap();
        let path = "/home/me/Desktop/edit.phrx";
        let id = open_loose(&conn, path, "edit.phrx", 100, 5).unwrap();
        assert_eq!(open_loose(&conn, path, "edit.phrx", 100, 5).unwrap(), id);
        set_edit(&conn, id, None, Some(("[[step]]", None)), 1).unwrap();
        assert!(edit(&conn, id).unwrap().is_some());
        // Unchanged: the edit stays.
        open_loose(&conn, path, "edit.phrx", 100, 5).unwrap();
        assert!(edit(&conn, id).unwrap().is_some());
        // Saved over somewhere else: the same row, the edit gone.
        assert_eq!(open_loose(&conn, path, "edit.phrx", 120, 9).unwrap(), id);
        assert!(edit(&conn, id).unwrap().is_none());
        // One folder for them all, apart from the library's.
        let other = open_loose(&conn, "/tmp/b.phrx", "b.phrx", 1, 1).unwrap();
        let folders: i64 = conn
            .query_row(
                "SELECT count(DISTINCT folder_id) FROM photos WHERE id IN (?1, ?2)",
                [id, other],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(folders, 1);
        assert!(is_loose(path) && !is_loose("Trips/a.jpg"));
    }

    /// Saved over from the raw, a project is what was saved; saved from its
    /// own edit, it keeps what is changed after.
    #[test]
    fn a_project_written_from_another_photo_drops_its_own_changes() {
        let conn = open_in_memory().unwrap();
        ensure_root_folder(&conn).unwrap();
        let path = "/home/me/Desktop/edit.phrx";
        let raw = open_loose(&conn, "/home/me/raw", "raw", 1, 1).unwrap();
        let project = open_loose(&conn, path, "edit.phrx", 100, 5).unwrap();
        for id in [raw, project] {
            set_edit(&conn, id, None, Some(("[[step]]", None)), 1).unwrap();
        }
        project_written(&conn, path, project).unwrap();
        assert!(edit(&conn, project).unwrap().is_some());
        project_written(&conn, path, raw).unwrap();
        assert!(edit(&conn, project).unwrap().is_none());
        assert!(edit(&conn, raw).unwrap().is_some());
    }

    #[test]
    fn the_top_folder_is_written_once() {
        let conn = open_in_memory().unwrap();
        ensure_root_folder(&conn).unwrap();
        ensure_root_folder(&conn).unwrap();
        let n: i64 = conn
            .query_row("SELECT count(*) FROM folders WHERE path = ''", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(n, 1);
    }

    /// A database with photos 1 to `n` in the root folder.
    fn with_photos(n: i64) -> Connection {
        let conn = open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO folders (id, path, parent_id, last_seen) VALUES (1, '', NULL, 0)",
            [],
        )
        .unwrap();
        for id in 1..=n {
            conn.execute(
                "INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
                 VALUES (?1, 1, ?2, ?2, 'jpeg', 1, 1, 0, 0)",
                params![id, format!("p{id}.jpg")],
            )
            .unwrap();
        }
        conn
    }

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn keywords_of(conn: &Connection, id: i64) -> Vec<String> {
        described(conn, id).unwrap().keywords
    }

    #[test]
    fn keywords_are_added_cleaned_and_matched_without_case() {
        let mut conn = with_photos(2);
        let patch = DecisionPatch {
            keywords_add: words(&["Travel / Baltimore", "museum", "MUSEUM", "  "]),
            ..Default::default()
        };
        update_decision(&mut conn, 1, &patch, 1).unwrap();
        assert_eq!(keywords_of(&conn, 1), ["museum", "Travel/Baltimore"]);
        // The second photo gets the same keyword row, in its first case.
        add_keywords(&conn, 2, &words(&["travel/baltimore"])).unwrap();
        assert_eq!(keywords_of(&conn, 2), ["Travel/Baltimore"]);
        let n: i64 = conn
            .query_row("SELECT count(*) FROM keywords", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);
    }

    #[test]
    fn removing_the_last_use_drops_the_keyword() {
        let mut conn = with_photos(1);
        add_keywords(&conn, 1, &words(&["a", "a/b"])).unwrap();
        let patch = DecisionPatch {
            keywords_remove: words(&["A"]),
            ..Default::default()
        };
        update_decision(&mut conn, 1, &patch, 1).unwrap();
        // Only `a` itself, never what is under it.
        assert_eq!(keywords_of(&conn, 1), ["a/b"]);
        let paths: Vec<String> = conn
            .prepare("SELECT path FROM keywords")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(paths, ["a/b"]);
    }

    #[test]
    fn texts_are_trimmed_and_cleared() {
        let mut conn = with_photos(1);
        let set = DecisionPatch {
            title: Some(Some("  The museum  ".into())),
            caption: Some(Some("Upstairs.".into())),
            ..Default::default()
        };
        update_decision(&mut conn, 1, &set, 1).unwrap();
        let d = described(&conn, 1).unwrap();
        assert_eq!(
            (d.title.as_deref(), d.caption.as_deref(), d.notes),
            (Some("The museum"), Some("Upstairs."), None)
        );
        // A flag change leaves the texts alone; "" clears one.
        let flag = DecisionPatch {
            flag: Some(1),
            title: Some(Some(" ".into())),
            ..Default::default()
        };
        update_decision(&mut conn, 1, &flag, 2).unwrap();
        let d = described(&conn, 1).unwrap();
        assert_eq!((d.title, d.caption.as_deref()), (None, Some("Upstairs.")));
    }

    #[test]
    fn a_patch_is_checked_first() {
        let long = DecisionPatch {
            title: Some(Some("x".repeat(MAX_TITLE + 1))),
            ..Default::default()
        };
        assert!(long.validate().is_err());
        let bad = DecisionPatch {
            keywords_add: words(&["/"]),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
        let ok = DecisionPatch {
            keywords_add: words(&["a/b"]),
            notes: Some(None),
            ..Default::default()
        };
        assert!(ok.validate().is_ok() && ok.describes());
    }

    #[test]
    fn keywords_of_says_which_photos_have_each() {
        let conn = with_photos(3);
        add_keywords(&conn, 1, &["DC".into(), "museum".into()]).unwrap();
        add_keywords(&conn, 2, &["dc".into()]).unwrap();
        add_keywords(&conn, 3, &["art".into()]).unwrap();
        let got = super::keywords_of(&conn, &[1, 2, 2]).unwrap();
        assert_eq!(
            got,
            vec![
                KeywordHolders {
                    path: "DC".into(),
                    ids: vec![1, 2]
                },
                KeywordHolders {
                    path: "museum".into(),
                    ids: vec![1]
                },
            ]
        );
    }

    #[test]
    fn a_keyword_finds_the_photos_under_it_too() {
        let conn = with_photos(4);
        add_keywords(&conn, 1, &["travel".into()]).unwrap();
        add_keywords(&conn, 2, &["Travel/DC".into()]).unwrap();
        add_keywords(&conn, 3, &["travelogue".into()]).unwrap();
        add_keywords(&conn, 4, &["travel/dc/museum".into(), "travel".into()]).unwrap();
        assert_eq!(photos_with_keyword(&conn, "travel").unwrap(), vec![1, 2, 4]);
        assert_eq!(photos_with_keyword(&conn, "travel/dc").unwrap(), vec![2, 4]);
        assert!(photos_with_keyword(&conn, "nowhere").unwrap().is_empty());
    }

    #[test]
    fn rename_moves_the_children_and_merges() {
        let mut conn = with_photos(3);
        add_keywords(&conn, 1, &words(&["balitmore", "balitmore/inner harbor"])).unwrap();
        add_keywords(&conn, 2, &words(&["baltimore", "x_y"])).unwrap();
        add_keywords(&conn, 3, &words(&["balitmorex", "xay"])).unwrap();
        assert_eq!(
            rename_keyword(&mut conn, "", "Balitmore", "baltimore").unwrap(),
            2
        );
        assert_eq!(
            keywords_of(&conn, 1),
            ["baltimore", "baltimore/inner harbor"]
        );
        assert_eq!(keywords_of(&conn, 2), ["baltimore", "x_y"]);
        // A keyword that only starts the same is not under it, and `_` is
        // not a wildcard.
        assert_eq!(keywords_of(&conn, 3), ["balitmorex", "xay"]);
        assert_eq!(delete_keyword(&mut conn, "", "x_y").unwrap(), 1);
        assert_eq!(keywords_of(&conn, 2), ["baltimore"]);
        assert_eq!(keywords_of(&conn, 3), ["balitmorex", "xay"]);
        let counts = keyword_counts(&conn, "").unwrap();
        let baltimore = counts.iter().find(|c| c.path == "baltimore").unwrap();
        assert_eq!(baltimore.count, 2);
        assert_eq!(rename_keyword(&mut conn, "", "nothing", "else").unwrap(), 0);
    }

    #[test]
    fn missing_photos_keep_keywords_but_do_not_count() {
        let conn = with_photos(2);
        add_keywords(&conn, 1, &words(&["dc"])).unwrap();
        add_keywords(&conn, 2, &words(&["dc"])).unwrap();
        conn.execute("UPDATE photos SET missing_since = 5 WHERE id = 2", [])
            .unwrap();
        assert_eq!(
            keyword_counts(&conn, "").unwrap(),
            [KeywordCount {
                path: "dc".into(),
                count: 1
            }]
        );
        assert_eq!(keywords_of(&conn, 2), ["dc"]);
    }

    #[test]
    fn keywords_from_the_file_are_read_in_once() {
        let conn = with_photos(1);
        read_in_keywords(&conn, 1, &words(&["DC", "travel"]), 7).unwrap();
        let read: Option<i64> = conn
            .query_row("SELECT keywords_read FROM photos WHERE id = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(read, Some(7));
        assert_eq!(keywords_of(&conn, 1), ["DC", "travel"]);
    }

    #[test]
    fn creates_and_reopens() {
        let dir = std::env::temp_dir().join(format!("photorx-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.db");
        drop(open(&path).unwrap());
        let conn = open(&path).unwrap();
        let v: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, SCHEMA_VERSION);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A row in every table each version added, as that version wrote them.
    const ROWS: &[&str] = &[
        "INSERT INTO folders (id, path, last_seen) VALUES (1, '', 1);
         INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
           VALUES (7, 1, 'a.raf', 'a.raf', 'raf', 5, 1, 1, 1);
         INSERT INTO decisions (photo_id, flag, rating, color, title, caption, notes, updated_at)
           VALUES (7, 1, 4, 'green', 'Dawn', 'The lake', 'Print it', 9);",
        "UPDATE photos SET header_at = 2, make = 'FUJIFILM', taken_at = '2026-01-02 03:04:05';",
        "INSERT INTO settings (key, value) VALUES ('backups', 'false');",
        "UPDATE photos SET seq = 3;",
        "INSERT INTO edits (photo_id, setlist, state, updated_at) VALUES (7, 'steps', '{}', 9);
         INSERT INTO written (path, photo_id, kind, size, mtime_ns, saved_at)
           VALUES ('/x/a.tif', 7, 'tiff', 1, 2, 3);",
        "INSERT INTO keywords (id, path) VALUES (1, 'travel/dc');
         INSERT INTO photo_keywords (photo_id, keyword_id) VALUES (7, 1);",
        "UPDATE folders SET mtime_ns = 5;",
        "INSERT INTO merged (folder, merged_at) VALUES ('libraries/2', 9);",
        "INSERT INTO layouts (id, name, page, created_at, updated_at) VALUES (3, 'Card', '{}', 1, 2);
         INSERT INTO layout_photos (layout_id, slot, photo_id) VALUES (3, 'a', 7);
         INSERT INTO layout_files (path, layout_id, size, mtime_ns, saved_at)
           VALUES ('/x/card.jpg', 3, 1, 2, 3);",
    ];

    /// The database as version `v` left it, rows and all.
    fn old_database(path: &Path, v: i64) {
        let mut conn = Connection::open(path).unwrap();
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .unwrap();
        for i in 1..=v {
            migrate(&mut conn, i).unwrap();
            conn.execute_batch(ROWS[i as usize - 1]).unwrap();
        }
    }

    #[test]
    fn every_past_version_comes_through_with_its_data() {
        // A new migration needs its rows here.
        assert_eq!(ROWS.len() as i64, SCHEMA_VERSION);
        for v in 1..=SCHEMA_VERSION {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join(DB_FILE);
            old_database(&path, v);
            let conn = open(&path).unwrap();
            assert_eq!(version_of(&conn).unwrap(), SCHEMA_VERSION);
            let has = |sql: &str| {
                let n: i64 = conn.query_row(sql, [], |r| r.get(0)).unwrap();
                assert_eq!(n, 1, "from version {v}: {sql}");
            };
            has(
                "SELECT count(*) FROM photos p JOIN folders f ON f.id = p.folder_id
                 WHERE p.id = 7 AND p.path = 'a.raf'",
            );
            has(
                "SELECT count(*) FROM decisions WHERE photo_id = 7 AND flag = 1 AND rating = 4
                 AND color = 'green' AND title = 'Dawn' AND caption = 'The lake'
                 AND notes = 'Print it'",
            );
            if v >= 2 {
                has("SELECT count(*) FROM photos WHERE taken_at = '2026-01-02 03:04:05'");
            }
            if v >= 3 {
                has("SELECT count(*) FROM settings WHERE key = 'backups' AND value = 'false'");
            }
            if v >= 4 {
                has("SELECT count(*) FROM photos WHERE seq = 3");
            }
            if v >= 5 {
                has("SELECT count(*) FROM edits WHERE photo_id = 7 AND setlist = 'steps'");
                has("SELECT count(*) FROM written WHERE path = '/x/a.tif' AND photo_id = 7");
            }
            if v >= 6 {
                has(
                    "SELECT count(*) FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id
                     WHERE pk.photo_id = 7 AND k.path = 'travel/dc'",
                );
            }
            if v >= 7 {
                has("SELECT count(*) FROM folders WHERE mtime_ns = 5");
            }
            if v >= 8 {
                has("SELECT count(*) FROM merged WHERE folder = 'libraries/2'");
            }
            // The copy: the database as it was; none when nothing changed.
            let copy = crate::backup::before_schema(&path, v + 1);
            assert_eq!(copy.exists(), v < SCHEMA_VERSION);
            if copy.exists() {
                let old = Connection::open(&copy).unwrap();
                assert_eq!(version_of(&old).unwrap(), v);
                let title: String = old
                    .query_row("SELECT title FROM decisions", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(title, "Dawn");
            }
        }
    }

    #[test]
    fn a_failed_migration_changes_nothing_and_says_where_the_copy_is() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(DB_FILE);
        old_database(&path, 5);
        // In the way of 5 -> 6, which makes this table.
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE photo_keywords (x)")
            .unwrap();
        let err = format!("{:#}", open(&path).unwrap_err());
        assert!(err.contains("before-schema-6.db"), "{err}");
        let conn = Connection::open(&path).unwrap();
        assert_eq!(version_of(&conn).unwrap(), 5);
        let half: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'keywords'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(half, 0);
        assert!(tmp.path().join("backups/before-schema-6.db").exists());
    }

    #[test]
    fn written_files_are_remembered_newest_first() {
        let conn = open_in_memory().unwrap();
        let w = |path: &str, kind: &str, at: i64| Written {
            path: path.into(),
            photo_id: 7,
            kind: kind.into(),
            settings: None,
            with_setlist: false,
            size: 1,
            mtime_ns: 2,
            saved_at: at,
        };
        record_written(&conn, &w("/x/a-edit.tif", "tiff", 1)).unwrap();
        record_written(&conn, &w("/x/a-edit.setlist.toml", "setlist", 1)).unwrap();
        record_written(&conn, &w("/x/a-edit.jpg", "jpeg", 2)).unwrap();
        let list = written_for(&conn, 7).unwrap();
        assert_eq!(
            list.iter().map(|w| w.path.as_str()).collect::<Vec<_>>(),
            ["/x/a-edit.jpg", "/x/a-edit.tif"]
        );
        // Written again: one row, newer.
        record_written(&conn, &w("/x/a-edit.tif", "tiff", 3)).unwrap();
        assert_eq!(written_for(&conn, 7).unwrap()[0].path, "/x/a-edit.tif");
        assert!(written(&conn, "/x/a-edit.setlist.toml").unwrap().is_some());
        assert!(written(&conn, "/x/other.tif").unwrap().is_none());
    }

    #[test]
    fn an_edit_is_kept_replaced_and_removed() {
        let conn = open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO folders (id, path, last_seen) VALUES (1, '', 0);
             INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
             VALUES (7, 1, 'a.jpg', 'a.jpg', 'jpeg', 1, 0, 0, 0);",
        )
        .unwrap();
        assert_eq!(edit(&conn, 7).unwrap(), None);
        let set = |base, new, now| set_edit(&conn, 7, base, new, now).unwrap();
        assert_eq!(set(None, Some(("one", None)), 10), SetEdit::Done(Some(10)));
        let two = Some(("two", Some("{}")));
        assert_eq!(set(Some(10), two, 20), SetEdit::Done(Some(20)));
        // Sent again, its answer lost: the same edit, under the same stamp.
        assert_eq!(set(Some(10), two, 25), SetEdit::Done(Some(20)));
        // From someone who read an older edit, or none: refused.
        for stale in [None, Some(10), Some(21)] {
            assert_eq!(set(stale, Some(("three", None)), 30), SetEdit::Changed);
            assert_eq!(set(stale, None, 30), SetEdit::Changed);
        }
        let e = edit(&conn, 7).unwrap().unwrap();
        assert_eq!(
            (e.setlist.as_str(), e.state.as_deref(), e.updated_at),
            ("two", Some("{}"), 20)
        );
        // A clock set back still gives a new stamp.
        assert_eq!(
            set(Some(20), Some(("four", None)), 5),
            SetEdit::Done(Some(21))
        );
        assert_eq!(set(Some(21), None, 30), SetEdit::Done(None));
        assert_eq!(edit(&conn, 7).unwrap(), None);
        // Removed elsewhere: an edit made on top of it does not bring it back.
        assert_eq!(set(Some(21), two, 40), SetEdit::Changed);
        // No such photo: nothing is written.
        assert_eq!(
            set_edit(&conn, 8, None, Some(("x", None)), 40).unwrap(),
            SetEdit::NoPhoto
        );
    }

    #[test]
    fn several_changes_are_all_or_none() {
        let mut conn = with_photo();
        conn.execute(
            "INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
             VALUES (2, 1, 'a.raf', 'a.raf', 'raf', 1, 0, 0, 0)",
            [],
        )
        .unwrap();
        let pick = || DecisionPatch {
            flag: Some(1),
            ..Default::default()
        };
        let done = update_decisions(&mut conn, &[(1, pick()), (2, pick())], 5)
            .unwrap()
            .unwrap();
        assert!(done.iter().all(|(_, d)| d.flag == 1));

        // One unknown photo: nothing changes, not even the known one.
        let reject = DecisionPatch {
            flag: Some(-1),
            ..Default::default()
        };
        assert!(
            update_decisions(&mut conn, &[(1, reject), (99, pick())], 6)
                .unwrap()
                .is_none()
        );
        let flag: i64 = conn
            .query_row("SELECT flag FROM decisions WHERE photo_id = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(flag, 1);
    }

    /// An in-memory database with one folder and one photo (id 1).
    fn with_photo() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, SCHEMA_VERSION).unwrap();
        conn.execute_batch(
            "INSERT INTO folders (id, path, last_seen) VALUES (1, '', 0);
             INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
             VALUES (1, 1, 'a.jpg', 'a.jpg', 'jpeg', 1, 0, 0, 0);",
        )
        .unwrap();
        conn
    }

    fn patch(json: &str) -> DecisionPatch {
        let p: DecisionPatch = serde_json::from_str(json).unwrap();
        p.validate().unwrap();
        p
    }

    #[test]
    fn decisions_merge_and_clear() {
        let mut conn = with_photo();
        let d = update_decision(&mut conn, 1, &patch(r#"{"flag": 1}"#), 10)
            .unwrap()
            .unwrap();
        assert_eq!(
            d,
            Decision {
                flag: 1,
                rating: 0,
                color: None
            }
        );
        // Absent fields are kept.
        let d = update_decision(
            &mut conn,
            1,
            &patch(r#"{"color": "green", "rating": 3}"#),
            11,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            d,
            Decision {
                flag: 1,
                rating: 3,
                color: Some("green".into())
            }
        );
        // null clears the label; the rest stays.
        let d = update_decision(&mut conn, 1, &patch(r#"{"color": null}"#), 12)
            .unwrap()
            .unwrap();
        assert_eq!(
            d,
            Decision {
                flag: 1,
                rating: 3,
                color: None
            }
        );
        // No such photo.
        assert!(
            update_decision(&mut conn, 99, &patch("{}"), 13)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn decision_values_are_checked() {
        for bad in [
            r#"{"flag": 2}"#,
            r#"{"rating": 6}"#,
            r#"{"color": "orange"}"#,
        ] {
            let p: DecisionPatch = serde_json::from_str(bad).unwrap();
            assert!(p.validate().is_err(), "{bad}");
        }
    }
}
