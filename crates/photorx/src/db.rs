//! The SQLite store: the index of what is on disk, and (from phase 2) every
//! decision. One file, `photorx.db`, in the data folder.
//!
//! The schema version lives in `PRAGMA user_version`; `migrate` brings any
//! older database up to date, so old data folders always open (SPEC 2.6).

use std::path::Path;

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Deserializer, Serialize};

/// The database's file name, in the data folder.
pub const DB_FILE: &str = "photorx.db";

/// The schema this build writes. Bump it together with a new entry in
/// `MIGRATIONS`.
pub const SCHEMA_VERSION: i64 = 5;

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
    migrate(&mut conn)?;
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
    migrate(&mut conn)?;
    Ok(conn)
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > SCHEMA_VERSION {
        bail!(
            "the database is schema version {version}, newer than this build understands \
             ({SCHEMA_VERSION}); use a newer photorx"
        );
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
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
/// clears the label.
#[derive(Debug, Default, Deserialize)]
pub struct DecisionPatch {
    pub flag: Option<i64>,
    pub rating: Option<i64>,
    #[serde(default, deserialize_with = "present")]
    pub color: Option<Option<String>>,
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
        Ok(())
    }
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

/// Save a photo's edit (the setlist and the editor's list), replacing the
/// one before; `None` removes it (the photo is back to its original). False
/// if there is no such photo. The setlist is checked by the caller.
pub fn set_edit(
    conn: &Connection,
    photo_id: i64,
    edit: Option<(&str, Option<&str>)>,
    now_ms: i64,
) -> Result<bool> {
    let known: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM photos WHERE id = ?1)",
        [photo_id],
        |r| r.get(0),
    )?;
    if !known {
        return Ok(false);
    }
    match edit {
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
    Ok(true)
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
    Ok(Some(d))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(set_edit(&conn, 7, Some(("one", None)), 10).unwrap());
        assert!(set_edit(&conn, 7, Some(("two", Some("{}"))), 20).unwrap());
        let e = edit(&conn, 7).unwrap().unwrap();
        assert_eq!(
            (e.setlist.as_str(), e.state.as_deref(), e.updated_at),
            ("two", Some("{}"), 20)
        );
        assert!(set_edit(&conn, 7, None, 30).unwrap());
        assert_eq!(edit(&conn, 7).unwrap(), None);
        // No such photo: nothing is written.
        assert!(!set_edit(&conn, 8, Some(("x", None)), 40).unwrap());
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
        migrate(&mut conn).unwrap();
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
