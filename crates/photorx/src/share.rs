//! One index for a library and the libraries inside it (SPEC 3.6).
//!
//! Two libraries that were added apart, and turn out to be one inside the
//! other, have a database each. [`settle`], at every start, finds such
//! pairs and moves what the inner one's holds into the outer one's:
//!
//! 1. a copy of both databases, and of `config.toml`;
//! 2. one transaction in the outer database, reading the inner one from
//!    its copy: the photos the outer has not seen yet, then the marks
//!    (flags, stars, labels, texts, keywords, edits) and the layouts, then a
//!    note that this library is in;
//! 3. `config.toml`, saying the inner library shares the outer database.
//!
//! Photos are paired by path: the inner library's, with the folder it is in
//! put before it. The inner database stays where it was, unused.
//!
//! Stopped during 2, SQLite undoes it, and the next start begins again;
//! between 2 and 3, the note says only 3 is left. An outer library that is
//! new starts this way with all its inner ones know, so its first scan reads
//! only the rest.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::backup;
use crate::config::{CONFIG_FILE, Library, Store};
use crate::db::{self, DB_FILE, OWNER};
use crate::{settings, view};

/// What one merge moved.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Merged {
    /// Photos the outer index did not have.
    pub photos: usize,
    /// Photos with a flag, stars, a label or a text.
    pub marked: usize,
    pub edits: usize,
    /// Photos marked, or edited, in both.
    pub both: usize,
    pub layouts: usize,
}

/// A library with a database of its own, inside another that has one too.
struct Pair {
    inner: Library,
    outer: Library,
    /// Where the inner one is in the outer one.
    inside: String,
}

/// The pairs still to merge, innermost outer library last, so a library in
/// a library in a library arrives in the outermost.
fn pairs(data: &Path, store: &Store) -> Result<Vec<Pair>> {
    let own: Vec<Library> = store
        .get()
        .libraries
        .into_iter()
        .filter(|l| l.inside.is_empty())
        .collect();
    let mut out = Vec::new();
    for inner in &own {
        // The outermost that holds it, and does not leave it out.
        let mut outers: Vec<(&Library, String)> = own
            .iter()
            .filter_map(|o| Some((o, o.holds(&inner.path)?)))
            .collect();
        outers.sort_by_key(|(o, _)| o.path.components().count());
        for (outer, inside) in outers {
            if left_out(data, outer, &inside)? {
                continue;
            }
            out.push(Pair {
                inner: inner.clone(),
                outer: outer.clone(),
                inside,
            });
            break;
        }
    }
    Ok(out)
}

/// Whether a library leaves a folder out, because it is excluded (D-38) or
/// one that scans pass over (a hidden one). Added as a library, such a folder
/// has a database of its own: the outer index would lose its photos.
pub fn left_out(data: &Path, outer: &Library, inside: &str) -> Result<bool> {
    if inside.split('/').any(crate::scan::skip_dir) {
        return Ok(true);
    }
    let excluded = excluded_of(data, outer)?;
    Ok(excluded.iter().any(|e| view::within(e, inside)))
}

/// The folders left out of a library that may not be open.
pub fn excluded_of(data: &Path, library: &Library) -> Result<Vec<String>> {
    let file = data.join(&library.folder).join(DB_FILE);
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let conn = Connection::open_with_flags(
        &file,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(settings::excluded(&conn).unwrap_or_default())
}

/// Merge every library inside another that still has a database of its own.
/// One that cannot be is left as it was, and said in the log.
pub fn settle(data: &Path, store: &Store) -> Result<Vec<(Library, Merged)>> {
    Scratch::sweep(data);
    let mut done = Vec::new();
    // The outer databases copied, and the config, for this round.
    let mut copied: Vec<String> = Vec::new();
    for p in pairs(data, store)? {
        let mut made = Vec::new();
        match settle_one(data, store, &p, &mut copied, &mut made) {
            Ok(m) => done.push((p.inner, m)),
            Err(e) => {
                // Nothing changed, so nothing to go back to: a merge that
                // fails at every start must not leave a copy each time.
                for f in made {
                    let _ = std::fs::remove_file(f);
                }
                return Err(e.context(format!(
                    "bringing {} into {}",
                    p.inner.path.display(),
                    p.outer.path.display()
                )));
            }
        }
    }
    Ok(done)
}

/// Merge one pair. The copies it makes go in `made`.
fn settle_one(
    data: &Path,
    store: &Store,
    p: &Pair,
    copied: &mut Vec<String>,
    made: &mut Vec<PathBuf>,
) -> Result<Merged> {
    let mut copy = |folder: &str| -> Result<PathBuf> {
        let home = data.join(folder);
        let out = free(&home.join("backups"), "before-shared-index", "db");
        made.push(out.clone());
        backup::copy_to(&home.join(DB_FILE), &out)
            .with_context(|| format!("copying {} first", home.join(DB_FILE).display()))?;
        Ok(out)
    };
    let from = data.join(&p.inner.folder).join(DB_FILE);
    let into = data.join(&p.outer.folder).join(DB_FILE);
    let mut merged = Merged::default();
    // Already in, if it was stopped before the config said so.
    if from.is_file() && !(into.is_file() && noted(&into, &p.inner.folder)?) {
        if into.is_file() && !copied.contains(&p.outer.folder) {
            copy(&p.outer.folder)?;
        }
        let from = copy(&p.inner.folder)?;
        let config = data.join(CONFIG_FILE);
        if copied.is_empty() && config.is_file() {
            let out = free(data, "config-before-shared-index", "toml");
            made.push(out.clone());
            std::fs::copy(&config, out).context("copying config.toml first")?;
        }
        merged = merge_file(data, &from, &into, &p.inside, Some(&p.inner.folder))?;
        // From here on, the copies are the way back.
        made.clear();
        copied.push(p.outer.folder.clone());
    }
    store
        .update(|c| -> Result<(), String> {
            for l in &mut c.libraries {
                if l.folder == p.inner.folder {
                    l.inside = view::full(&p.inside, &l.inside);
                    l.folder = p.outer.folder.clone();
                }
            }
            Ok(())
        })
        .map_err(|e| anyhow::anyhow!(e))?;
    if into.is_file() {
        // The config says it now. (A folder's name may be used again.)
        db::open(&into)?.execute("DELETE FROM merged", [])?;
    }
    Ok(merged)
}

/// What `settle` would do, tried on copies that are then deleted: nothing
/// there changes.
pub fn rehearse(data: &Path, store: &Store) -> Result<Vec<(Library, Library, Merged)>> {
    let mut out = Vec::new();
    // Beside the databases: the system's temporary folder may be in memory.
    let tmp = Scratch::new(data)?;
    for (i, p) in pairs(data, store)?.into_iter().enumerate() {
        let from = data.join(&p.inner.folder).join(DB_FILE);
        let into = data.join(&p.outer.folder).join(DB_FILE);
        let (a, b) = (
            tmp.0.join(format!("{i}-from.db")),
            tmp.0
                .join(format!("{}.db", p.outer.folder.replace('/', "-"))),
        );
        let mut merged = Merged::default();
        if from.is_file() {
            backup::copy_to(&from, &a)?;
            if into.is_file() && !b.exists() {
                backup::copy_to(&into, &b)?;
            }
            merged = merge_file(data, &a, &b, &p.inside, None)?;
        }
        out.push((p.inner, p.outer, merged));
    }
    Ok(out)
}

/// A folder of photoRx's own in the data folder, gone when done with.
struct Scratch(PathBuf);

impl Scratch {
    /// Take away what one that was killed left behind.
    fn sweep(data: &Path) {
        for e in std::fs::read_dir(data).into_iter().flatten().flatten() {
            let name = e.file_name();
            if let Some(pid) = name.to_str().and_then(|n| n.strip_prefix(".merging-"))
                && pid.parse::<u32>().is_ok()
            {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }

    fn new(data: &Path) -> Result<Scratch> {
        let dir = data.join(format!(".merging-{}", std::process::id()));
        std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `dir/NAME.EXT`, or `NAME-2.EXT` and so on: a file not there yet.
pub fn free(dir: &Path, name: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{name}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{name}-{n}.{ext}")))
        .find(|p| !p.exists())
        .expect("numbers do not run out")
}

/// Whether the outer database says the library of `folder` is in it.
fn noted(into: &Path, folder: &str) -> Result<bool> {
    let conn = db::open(into)?;
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM merged WHERE folder = ?1)",
        [folder],
        |r| r.get(0),
    )?)
}

/// Bring the database `from`, whose library is the folder `inside` of
/// `into`'s, into it: all or nothing. `from` is only read.
fn merge_file(
    data: &Path,
    from: &Path,
    into: &Path,
    inside: &str,
    note: Option<&str>,
) -> Result<Merged> {
    // A copy brought up to date, so its tables are the ones below.
    let tmp = Scratch::new(data)?;
    let work = tmp.0.join("inner").join(DB_FILE);
    std::fs::create_dir_all(tmp.0.join("inner"))?;
    std::fs::copy(from, &work).with_context(|| format!("copying {}", from.display()))?;
    db::open(&work)?
        .execute_batch("PRAGMA journal_mode = DELETE")
        .ok();

    if let Some(home) = into.parent() {
        std::fs::create_dir_all(home)?;
    }
    let mut conn = db::open(into)?;
    db::ensure_folder(&conn, inside)?;
    conn.execute("ATTACH ?1 AS i", [work.to_string_lossy()])?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let photos = bring_photos(&tx, inside)?;
    pair_by_path(&tx, inside)?;
    let layouts = bring_layouts(&tx, inside)?;
    let mut merged = merge_marks(&tx)?;
    (merged.photos, merged.layouts) = (photos, layouts);
    merge_settings(&tx, inside)?;
    if let Some(folder) = note {
        tx.execute(
            "INSERT OR REPLACE INTO merged (folder, merged_at) VALUES (?1, ?2)",
            params![folder, crate::scan::now_ms()],
        )?;
    }
    tx.commit()?;
    conn.execute("DETACH i", [])?;
    Ok(merged)
}

/// The columns of `photos` a merge copies: all but its number and folder.
const PHOTO: &str = "name, kind, size, mtime_ns, fingerprint, first_seen, last_seen,
     missing_since, header_at, taken_at, make, model, lens, iso, aperture, shutter,
     focal_mm, width, height, orientation, seq, keywords_read";

/// An inner path in full, in SQL; ?1 is where the inner library is. A
/// project opened from outside any library has an absolute one already.
fn in_full(path: &str) -> String {
    format!(
        "CASE WHEN substr({path}, 1, 1) = '/' THEN {path}
              WHEN {path} = '' THEN ?1 ELSE ?1 || '/' || {path} END"
    )
}

/// The folders and photos of `i` that are not in the index yet, as `i` has
/// them: what was read from the files is not read again.
fn bring_photos(tx: &Transaction, inside: &str) -> Result<usize> {
    let (f, up, p) = (in_full("f.path"), in_full("u.path"), in_full("p.path"));
    // Their times too, so a quick scan passes over what has not changed.
    tx.execute(
        &format!(
            "INSERT INTO main.folders (path, parent_id, last_seen, mtime_ns)
             SELECT {f}, NULL, f.last_seen, f.mtime_ns FROM i.folders f
             WHERE NOT EXISTS (SELECT 1 FROM main.folders m WHERE m.path = {f})"
        ),
        [inside],
    )?;
    tx.execute_batch("CREATE TEMP TABLE above (path TEXT PRIMARY KEY, up TEXT)")?;
    tx.execute(
        &format!(
            "INSERT INTO above SELECT {f}, {up} FROM i.folders f
             JOIN i.folders u ON u.id = f.parent_id"
        ),
        [inside],
    )?;
    tx.execute(
        "UPDATE main.folders SET parent_id =
             (SELECT m.id FROM above a JOIN main.folders m ON m.path = a.up
              WHERE a.path = folders.path)
         WHERE parent_id IS NULL AND path IN (SELECT path FROM above)",
        [],
    )?;
    tx.execute_batch("DROP TABLE above")?;
    Ok(tx.execute(
        &format!(
            "INSERT INTO main.photos (folder_id, path, {PHOTO})
             SELECT m.id, {p}, p.name, p.kind, p.size, p.mtime_ns, {rest}
             FROM i.photos p
             JOIN i.folders f ON f.id = p.folder_id
             JOIN main.folders m ON m.path = {f}
             WHERE p.dupe_of IS NULL
               AND NOT EXISTS (SELECT 1 FROM main.photos o WHERE o.path = {p})",
            rest = PHOTO
                .split_once("mtime_ns,")
                .expect("in the list")
                .1
                .split(',')
                .map(|c| format!("p.{}", c.trim()))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        [inside],
    )?)
}

/// Fill `temp.pair` with each photo of `i` (`inner_id`) and the same one here
/// (`outer_id`), told by its path.
fn pair_by_path(tx: &Transaction, inside: &str) -> Result<()> {
    tx.execute_batch(PAIR)?;
    tx.execute(
        &format!(
            "INSERT INTO pair SELECT p.id, o.id FROM i.photos p
             CROSS JOIN main.photos o ON o.path = {} AND o.dupe_of IS NULL
             WHERE p.dupe_of IS NULL",
            in_full("p.path")
        ),
        [inside],
    )?;
    pair_dupes(tx)
}

/// Add to `temp.pair` the dupes of the photos in it. One that is here already
/// (made at the same moment, of the same file) is that one; any other is made
/// here too, so that two libraries' dupes of a photo are all kept.
pub fn pair_dupes(tx: &Connection) -> Result<()> {
    let dupes: Vec<(i64, i64, i64, i64)> = tx
        .prepare(
            "SELECT d.id, outer_id, d.dupe_no, d.first_seen
             FROM i.photos d JOIN pair ON inner_id = d.dupe_of
             WHERE d.id NOT IN (SELECT inner_id FROM pair)
             ORDER BY d.dupe_of, d.dupe_no",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, of, no, made) in dupes {
        let here: Option<i64> = tx
            .query_row(
                "SELECT id FROM main.photos WHERE dupe_of = ?1 AND first_seen = ?2",
                [of, made],
                |r| r.get(0),
            )
            .optional()?;
        let here = match here {
            Some(here) => here,
            None => db::add_dupe(tx, of, Some(no), made)?,
        };
        tx.execute("INSERT INTO pair VALUES (?1, ?2)", [id, here])?;
    }
    Ok(())
}

/// The table `merge_marks` reads.
pub const PAIR: &str = "DROP TABLE IF EXISTS temp.pair;
     CREATE TEMP TABLE pair (inner_id INTEGER PRIMARY KEY, outer_id INTEGER NOT NULL);";

/// Bring the layouts of `i`, all of them, as new ones: their photos those of
/// `temp.pair`, and a layout placed on another the one it is here. `inside` is
/// where the library of `i` is. How many.
pub fn bring_layouts(tx: &Connection, inside: &str) -> Result<usize> {
    let all: Vec<(i64, String)> = tx
        .prepare("SELECT id, library FROM i.layouts ORDER BY id")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    tx.execute_batch(
        "DROP TABLE IF EXISTS temp.laid;
         CREATE TEMP TABLE laid (inner_id INTEGER PRIMARY KEY, outer_id INTEGER NOT NULL);",
    )?;
    for (id, library) in &all {
        tx.execute(
            "INSERT INTO main.layouts (owner_id, library, name, page, created_at, updated_at)
             SELECT owner_id, ?2, name, page, created_at, updated_at FROM i.layouts WHERE id = ?1",
            params![id, view::full(inside, library)],
        )?;
        tx.execute(
            "INSERT INTO laid VALUES (?1, ?2)",
            [*id, tx.last_insert_rowid()],
        )?;
    }
    tx.execute_batch(
        "INSERT INTO main.layout_photos
             (layout_id, slot, photo_id, from_layout)
         SELECT laid.outer_id, l.slot,
                (SELECT outer_id FROM pair WHERE inner_id = l.photo_id),
                (SELECT f.outer_id FROM laid f WHERE f.inner_id = l.from_layout)
         FROM i.layout_photos l JOIN laid ON laid.inner_id = l.layout_id ORDER BY l.rowid;

         INSERT INTO main.layout_files (path, layout_id, size, mtime_ns, saved_at)
         SELECT f.path, laid.outer_id, f.size, f.mtime_ns, f.saved_at
         FROM i.layout_files f JOIN laid ON laid.inner_id = f.layout_id WHERE true
         ON CONFLICT (path) DO UPDATE
             SET layout_id = excluded.layout_id, size = excluded.size,
                 mtime_ns = excluded.mtime_ns, saved_at = excluded.saved_at
             WHERE excluded.saved_at > layout_files.saved_at;

         DROP TABLE temp.laid;",
    )?;
    Ok(all.len())
}

/// Bring the marks of the photos in `temp.pair` from `i` into the index. A
/// mark beats a blank; where both have one, the later change wins, for the
/// flag, the stars, the label and each text on its own. Of two edits, the
/// later. Keywords are added together.
pub fn merge_marks(tx: &Transaction) -> Result<Merged> {
    let count = |sql: &str| -> Result<usize> {
        Ok(tx.query_row(sql, [], |r| r.get::<_, i64>(0))? as usize)
    };
    const MARKED: &str = "(d.flag <> 0 OR d.rating <> 0 OR d.color IS NOT NULL
         OR d.title IS NOT NULL OR d.caption IS NOT NULL OR d.notes IS NOT NULL)";
    let marked = count(&format!(
        "SELECT count(*) FROM i.decisions d JOIN pair ON inner_id = d.photo_id WHERE {MARKED}"
    ))?;
    let edits = count("SELECT count(*) FROM i.edits e JOIN pair ON inner_id = e.photo_id")?;
    let both = count(&format!(
        "SELECT count(*) FROM pair WHERE
           (EXISTS (SELECT 1 FROM i.decisions d WHERE d.photo_id = inner_id AND {MARKED})
            AND EXISTS (SELECT 1 FROM main.decisions d WHERE d.photo_id = outer_id AND {MARKED}))
           OR (EXISTS (SELECT 1 FROM i.edits WHERE photo_id = inner_id)
               AND EXISTS (SELECT 1 FROM main.edits WHERE photo_id = outer_id))"
    ))?;

    // One rule for each column, `blank` being its nothing.
    let pick = |col: &str, blank: &str| {
        format!(
            "{col} = CASE WHEN d.{col} IS {blank} THEN decisions.{col}
                          WHEN decisions.{col} IS {blank} THEN d.{col}
                          WHEN d.updated_at > decisions.updated_at THEN d.{col}
                          ELSE decisions.{col} END"
        )
    };
    tx.execute(
        &format!(
            "UPDATE main.decisions SET {}, {}, {}, {}, {}, {},
                    updated_at = max(d.updated_at, decisions.updated_at)
             FROM i.decisions d JOIN pair ON inner_id = d.photo_id
             WHERE decisions.photo_id = outer_id AND decisions.owner_id = d.owner_id",
            pick("flag", "0"),
            pick("rating", "0"),
            pick("color", "NULL"),
            pick("title", "NULL"),
            pick("caption", "NULL"),
            pick("notes", "NULL"),
        ),
        [],
    )?;
    tx.execute_batch(
        "INSERT OR IGNORE INTO main.decisions
             (owner_id, photo_id, flag, rating, color, title, caption, notes, updated_at)
         SELECT d.owner_id, outer_id, d.flag, d.rating, d.color, d.title, d.caption, d.notes, d.updated_at
         FROM i.decisions d JOIN pair ON inner_id = d.photo_id;

         INSERT INTO main.edits (owner_id, photo_id, setlist, state, updated_at)
         SELECT e.owner_id, outer_id, e.setlist, e.state, e.updated_at
         FROM i.edits e JOIN pair ON inner_id = e.photo_id WHERE true
         ON CONFLICT (owner_id, photo_id) DO UPDATE
             SET setlist = excluded.setlist, state = excluded.state,
                 updated_at = excluded.updated_at
             WHERE excluded.updated_at > edits.updated_at;

         INSERT INTO main.written
             (path, photo_id, kind, settings, with_setlist, size, mtime_ns, saved_at)
         SELECT w.path, outer_id, w.kind, w.settings, w.with_setlist, w.size, w.mtime_ns, w.saved_at
         FROM i.written w JOIN pair ON inner_id = w.photo_id WHERE true
         ON CONFLICT (path) DO UPDATE
             SET photo_id = excluded.photo_id, kind = excluded.kind,
                 settings = excluded.settings, with_setlist = excluded.with_setlist,
                 size = excluded.size, mtime_ns = excluded.mtime_ns,
                 saved_at = excluded.saved_at
             WHERE excluded.saved_at > written.saved_at;

         INSERT OR IGNORE INTO main.keywords (path)
         SELECT DISTINCT k.path FROM i.keywords k
         JOIN i.photo_keywords pk ON pk.keyword_id = k.id JOIN pair ON inner_id = pk.photo_id;
         INSERT OR IGNORE INTO main.photo_keywords (owner_id, photo_id, keyword_id)
         SELECT pk.owner_id, outer_id, m.id
         FROM i.photo_keywords pk JOIN pair ON inner_id = pk.photo_id
         JOIN i.keywords k ON k.id = pk.keyword_id
         JOIN main.keywords m ON m.path = k.path;

         -- Keywords already read from the file once are not read again: one
         -- taken off since would come back (D-66).
         UPDATE main.photos SET keywords_read = p.keywords_read
         FROM i.photos p JOIN pair ON inner_id = p.id
         WHERE photos.id = outer_id AND photos.keywords_read IS NULL
           AND p.keywords_read IS NOT NULL;

         DROP TABLE temp.pair;",
    )?;
    Ok(Merged {
        photos: 0,
        marked,
        edits,
        both,
        layouts: 0,
    })
}

/// The inner library's own settings: its excluded folders join the index's
/// list, and Import's folder stays its own.
fn merge_settings(tx: &Transaction, inside: &str) -> Result<()> {
    let one = |key: &str| -> Result<Option<String>> {
        Ok(tx
            .query_row(
                "SELECT value FROM i.settings WHERE owner_id = ?1 AND key = ?2",
                params![OWNER, key],
                |r| r.get(0),
            )
            .optional()?)
    };
    if let Some(v) = one("excluded")?
        && let Ok(mine) = serde_json::from_str::<Vec<String>>(&v)
    {
        let mut all = settings::excluded(tx)?;
        all.extend(mine.iter().map(|e| view::full(inside, e)));
        settings::set_excluded(tx, &all).map_err(|e| anyhow::anyhow!(e))?;
    }
    if let Some(v) = one("import_dir")? {
        tx.execute(
            "INSERT OR IGNORE INTO main.settings (owner_id, key, value) VALUES (?1, ?2, ?3)",
            params![OWNER, settings::import_key(inside), v],
        )?;
    }
    // And those of libraries inside it.
    let mut q = tx.prepare(
        "SELECT substr(key, 12), value FROM i.settings
         WHERE owner_id = ?1 AND substr(key, 1, 11) = 'import_dir:'",
    )?;
    let deeper: Vec<(String, String)> = q
        .query_map([OWNER], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (at, v) in deeper {
        tx.execute(
            "INSERT OR IGNORE INTO main.settings (owner_id, key, value) VALUES (?1, ?2, ?3)",
            params![OWNER, settings::import_key(&view::full(inside, &at)), v],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
