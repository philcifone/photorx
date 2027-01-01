//! Photos and folders renamed or moved on disk (SPEC 3.4, step 4).
//!
//! To a scan, a renamed file is one gone and one new. This pairs them: the
//! row the photo has had all along, with its id and so its marks, takes the
//! new path, and the row the scan just made for that path goes.
//!
//! Two passes, because one of them may have to open files. [`plan`] only
//! reads the index, and says which files it cannot tell apart without their
//! fingerprints; the scanner reads those with the database let go, and plans
//! again. [`apply`] then writes, touching no photo.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};

use crate::db::OWNER;
use crate::{keywords, settings, view};

/// Fingerprints read for a plan, by row; None for a file that would not
/// open.
pub type Prints = HashMap<i64, Option<Vec<u8>>>;

/// A row the scan made for a path it had not seen.
struct Fresh {
    id: i64,
    folder_id: i64,
    path: String,
    name: String,
    kind: String,
    size: i64,
    mtime_ns: i64,
    first_seen: i64,
    print: Option<Vec<u8>>,
}

/// A missing photo that one of them may be.
struct Missing {
    id: i64,
    path: String,
    print: Option<Vec<u8>>,
    /// The time from which a row can be its new path: anything since it was
    /// last seen, if it went missing now; else this scan's.
    from: i64,
    taken: bool,
}

/// Which new row is which missing photo.
#[derive(Default)]
pub struct Plan {
    moves: Vec<(Fresh, i64, String)>,
    /// Files to be read before the rest can be told: their rows and paths.
    pub unread: Vec<(i64, String)>,
}

/// A photo that moved: its row, and its paths.
pub struct Move {
    pub id: i64,
    pub from: String,
    pub to: String,
}

/// A folder that is the same under another name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Renamed {
    pub from: String,
    pub to: String,
    pub photos: u64,
}

/// Pair the new rows with the missing photos.
///
/// A photo whose name, size and modification time (to the nanosecond, which
/// renames and `mv` keep) are those of one missing photo and no other is that
/// one: a renamed folder is known without a file in it being opened, copies
/// in it by their place. Of the rest, one of the same size whose fingerprint is the same; and one that
/// never had a fingerprint taken, by its size and time. A file matching a
/// photo that is still on disk is a duplicate, and left alone: only missing
/// rows are candidates.
///
/// The file may have appeared before this scan: in one that was stopped (or
/// died with the server) before it could tell that the old path was gone, or
/// in a change looked at while this scan ran. So for a photo first found
/// missing now, any row newer than the last sight of it will do, unless it
/// has been judged, edited or duped since: that one is a photo of its own by now.
///
/// Photos in folders the scan leaves out (`left_out`: an excluded folder,
/// D-38, that is still there) are missing only because they are not looked
/// at, so they are never candidates.
pub fn plan(
    conn: &Connection,
    stamp: i64,
    prints: &Prints,
    left_out: &dyn Fn(&str) -> bool,
) -> Result<Plan> {
    let mut plan = Plan::default();
    let fresh = fresh(conn, stamp, prints)?;
    if fresh.is_empty() {
        return Ok(plan);
    }
    let mut missing: Vec<Missing> = Vec::new();
    // Where in `missing` they are, the oldest rows first.
    type Key = (i64, i64, String);
    let mut by_name: HashMap<Key, Vec<usize>> = HashMap::new();
    let mut by_print: HashMap<i64, HashMap<Vec<u8>, Vec<usize>>> = HashMap::new();
    let mut by_time: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    {
        // Only sizes some new file has: an index may hold very many photos
        // that are missing.
        let sizes: HashSet<i64> = fresh.iter().map(|f| f.size).collect();
        let mut q = conn.prepare(
            "SELECT p.id, p.size, p.mtime_ns, p.fingerprint, p.folder_id, f.path, p.path, p.name,
                    CASE WHEN p.missing_since = ?1 THEN p.last_seen + 1 ELSE ?1 END
             FROM photos p JOIN folders f ON f.id = p.folder_id
             WHERE p.missing_since IS NOT NULL AND p.dupe_of IS NULL ORDER BY p.id",
        )?;
        let mut rows = q.query([stamp])?;
        // Whether each folder is left out, worked out once per folder.
        let mut out: HashMap<i64, bool> = HashMap::new();
        while let Some(r) = rows.next()? {
            let (size, mtime): (i64, i64) = (r.get(1)?, r.get(2)?);
            if !sizes.contains(&size) {
                continue;
            }
            let folder: i64 = r.get(4)?;
            let out = match out.get(&folder) {
                Some(&o) => o,
                None => {
                    let o = left_out(&r.get::<_, String>(5)?);
                    out.insert(folder, o);
                    o
                }
            };
            if out {
                continue;
            }
            let i = missing.len();
            let print: Option<Vec<u8>> = r.get(3)?;
            by_name.entry((size, mtime, r.get(7)?)).or_default().push(i);
            match &print {
                Some(p) => by_print
                    .entry(size)
                    .or_default()
                    .entry(p.clone())
                    .or_default()
                    .push(i),
                None => by_time.entry((size, mtime)).or_default().push(i),
            }
            missing.push(Missing {
                id: r.get(0)?,
                path: r.get(6)?,
                print,
                from: r.get(8)?,
                taken: false,
            });
        }
    }
    if missing.is_empty() {
        return Ok(plan);
    }
    let next = |missing: &[Missing], list: Option<&Vec<usize>>, f: &Fresh| -> Option<usize> {
        list?
            .iter()
            .copied()
            .find(|&i| !missing[i].taken && f.first_seen >= missing[i].from)
    };

    // By name first, for all of them: what is certain is not given away to
    // another file with the same contents.
    let mut rest = Vec::new();
    for f in fresh {
        let one = match by_name.get(&(f.size, f.mtime_ns, f.name.clone())) {
            Some(list) if list.len() == 1 => next(&missing, Some(list), &f),
            _ => None,
        };
        let differs = |i: usize| match (&f.print, &missing[i].print) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        match one.filter(|&i| !differs(i)) {
            Some(i) => {
                missing[i].taken = true;
                plan.moves.push((f, missing[i].id, missing[i].path.clone()));
            }
            None => rest.push(f),
        }
    }
    // Copies share a name, size and time. In a folder that moved as a whole,
    // the one at the same place in it is the one.
    let folders = folders_moved(&plan.moves);
    for f in rest {
        let twin = was_at(&folders, &f.path).and_then(|path| {
            by_name
                .get(&(f.size, f.mtime_ns, f.name.clone()))?
                .iter()
                .copied()
                .find(|&i| {
                    let m = &missing[i];
                    let same = match (&f.print, &m.print) {
                        (Some(a), Some(b)) => a == b,
                        _ => true,
                    };
                    m.path == path && !m.taken && f.first_seen >= m.from && same
                })
        });
        if let Some(i) = twin {
            missing[i].taken = true;
            plan.moves.push((f, missing[i].id, missing[i].path.clone()));
            continue;
        }
        let prints_here = by_print.get(&f.size);
        let mut old = None;
        if let Some(prints_here) = prints_here {
            match &f.print {
                Some(p) => old = next(&missing, prints_here.get(p), &f),
                None if !prints.contains_key(&f.id) => {
                    if prints_here
                        .values()
                        .any(|list| next(&missing, Some(list), &f).is_some())
                    {
                        plan.unread.push((f.id, f.path));
                        continue;
                    }
                }
                None => {}
            }
        }
        let old = old.or_else(|| next(&missing, by_time.get(&(f.size, f.mtime_ns)), &f));
        if let Some(i) = old {
            missing[i].taken = true;
            plan.moves.push((f, missing[i].id, missing[i].path.clone()));
        }
    }
    Ok(plan)
}

/// The folders these moves are of: the new path of each and its old one, as
/// far up as they differ. None for a new folder that got photos from several.
fn folders_moved(moves: &[(Fresh, i64, String)]) -> HashMap<String, Option<String>> {
    let mut out: HashMap<String, Option<String>> = HashMap::new();
    for (f, _, from) in moves {
        let (mut old, mut new) = (from.as_str(), f.path.as_str());
        while let (Some((a, x)), Some((b, y))) = (old.rsplit_once('/'), new.rsplit_once('/'))
            && x == y
        {
            (old, new) = (a, b);
        }
        // Only a file of another name, or one in the top folder.
        if new == f.path {
            continue;
        }
        match out.get_mut(new) {
            Some(had) => {
                if had.as_deref() != Some(old) {
                    *had = None;
                }
            }
            None => {
                out.insert(new.to_string(), Some(old.to_string()));
            }
        }
    }
    out
}

/// Where a file was before the folder it is in moved.
fn was_at(folders: &HashMap<String, Option<String>>, path: &str) -> Option<String> {
    let mut up = path;
    while let Some((folder, _)) = up.rsplit_once('/') {
        if let Some(old) = folders.get(folder) {
            return Some(format!("{}{}", old.as_deref()?, &path[folder.len()..]));
        }
        up = folder;
    }
    None
}

/// The new rows, their fingerprints filled in from those just read.
fn fresh(conn: &Connection, stamp: i64, prints: &Prints) -> Result<Vec<Fresh>> {
    // When the photos that went missing in this scan were last seen.
    let since = since(conn, stamp)?;
    let mut q = conn.prepare(
        "SELECT p.id, p.folder_id, p.path, p.name, p.kind, p.size, p.mtime_ns, p.first_seen,
                p.fingerprint
         FROM photos p
         WHERE p.first_seen >= min(?1, ?2) AND p.missing_since IS NULL
           AND substr(p.path, 1, 1) <> '/' AND p.dupe_of IS NULL
           AND NOT EXISTS (SELECT 1 FROM photos x WHERE x.dupe_of = p.id)
           AND NOT EXISTS (SELECT 1 FROM decisions d WHERE d.photo_id = p.id)
           AND NOT EXISTS (SELECT 1 FROM edits e WHERE e.photo_id = p.id)
         ORDER BY p.id",
    )?;
    let rows = q.query_map([since, stamp], |r| {
        let id = r.get(0)?;
        let print: Option<Vec<u8>> = r.get(8)?;
        Ok(Fresh {
            id,
            folder_id: r.get(1)?,
            path: r.get(2)?,
            name: r.get(3)?,
            kind: r.get(4)?,
            size: r.get(5)?,
            mtime_ns: r.get(6)?,
            first_seen: r.get(7)?,
            print: print.or_else(|| prints.get(&id).cloned().flatten()),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// From when a row can be the new path of a photo found missing in the scan
/// `stamp`.
fn since(conn: &Connection, stamp: i64) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT coalesce(min(last_seen) + 1, ?1) FROM photos WHERE missing_since = ?1",
        [stamp],
        |r| r.get(0),
    )?)
}

/// Give the photos their new paths.
pub fn apply(conn: &Connection, root: &Path, stamp: i64, plan: Plan) -> Result<Vec<Move>> {
    let mut moved = Vec::with_capacity(plan.moves.len());
    let mut drop_new = conn.prepare("DELETE FROM photos WHERE id = ?1")?;
    let mut keep = conn.prepare(
        "UPDATE photos SET folder_id = ?2, path = ?3, name = ?4, kind = ?5,
                mtime_ns = ?6, last_seen = ?7, missing_since = NULL
         WHERE id = ?1",
    )?;
    for (new, old, from) in plan.moves {
        // The new row has no marks yet, so dropping it loses nothing but
        // keywords given to it since. It must go first: paths are unique.
        keep_keywords(conn, new.id, old, &root.join(&new.path), &new.kind)?;
        // A layout may have taken it by its new row already.
        conn.execute(
            "UPDATE layout_photos SET photo_id = ?2 WHERE photo_id = ?1",
            [new.id, old],
        )?;
        drop_new.execute([new.id])?;
        keep.execute(params![
            old,
            new.folder_id,
            new.path,
            new.name,
            new.kind,
            new.mtime_ns,
            stamp
        ])?;
        moved.push(Move {
            id: old,
            from,
            to: new.path,
        });
    }
    Ok(moved)
}

/// Take the keywords off a row about to be dropped, giving `old` those that
/// are not simply its file's: `old` has read those in already, and one
/// removed since must not come back (D-66).
fn keep_keywords(conn: &Connection, new: i64, old: i64, file: &Path, kind: &str) -> Result<()> {
    let given: Vec<(i64, String)> = conn
        .prepare_cached(
            "SELECT k.id, k.path FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id
             WHERE pk.photo_id = ?1",
        )?
        .query_map([new], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    if given.is_empty() {
        return Ok(());
    }
    let in_file = keywords::from_file(file, kind);
    for (id, word) in given {
        if !in_file.iter().any(|w| w.eq_ignore_ascii_case(&word)) {
            conn.execute(
                "INSERT OR IGNORE INTO photo_keywords (photo_id, keyword_id) VALUES (?1, ?2)",
                [old, id],
            )?;
        }
    }
    conn.execute("DELETE FROM photo_keywords WHERE photo_id = ?1", [new])?;
    Ok(())
}

/// Which of the folders in `gone` have only changed their name: every photo
/// that was in one is now in one other folder, which is new, at the same
/// place below it.
pub fn renamed(
    conn: &Connection,
    stamp: i64,
    gone: &[String],
    moves: &[Move],
) -> Result<Vec<Renamed>> {
    let since = since(conn, stamp)?.min(stamp);
    let mut out: Vec<Renamed> = Vec::new();
    'gone: for from in gone.iter().filter(|g| !g.is_empty()) {
        let mut to: Option<&str> = None;
        let mut ids = HashSet::new();
        for m in moves {
            let Some(rest) = view::short(from, &m.from) else {
                continue;
            };
            let Some(new) = m.to.strip_suffix(rest).and_then(|n| n.strip_suffix('/')) else {
                continue 'gone;
            };
            if to.is_some_and(|t| t != new) || view::within(new, from) {
                continue 'gone;
            }
            to = Some(new);
            ids.insert(m.id);
        }
        let Some(to) = to else { continue };
        let left: bool = conn.query_row(
            &format!(
                "SELECT EXISTS (SELECT 1 FROM photos WHERE missing_since = ?1 AND {})",
                view::sql("path", "?2")
            ),
            params![stamp, from],
            |r| r.get(0),
        )?;
        // Photos it had before make it a folder of its own.
        let own = conn
            .prepare(&format!(
                "SELECT id FROM photos WHERE missing_since IS NULL AND dupe_of IS NULL
                   AND first_seen < ?1 AND {}",
                view::sql("path", "?2")
            ))?
            .query_map(params![since, to], |r| r.get::<_, i64>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .any(|id| !ids.contains(&id));
        if !left && !own {
            out.push(Renamed {
                from: from.clone(),
                to: to.to_string(),
                photos: ids.len() as u64,
            });
        }
    }
    // One inside another came along with it.
    let all = out.clone();
    out.retain(|r| {
        !all.iter()
            .any(|a| a.from != r.from && view::within(&a.from, &r.from))
    });
    Ok(out)
}

/// A path under one of the renamed folders, as it is now.
pub fn follow(renamed: &[Renamed], path: &str) -> Option<String> {
    renamed
        .iter()
        .find_map(|r| view::short(&r.from, path).map(|rest| view::full(&r.to, rest)))
}

/// What the index keeps by a folder's name follows it: the excluded folders,
/// Import's folder, and the files photoRx wrote there. (The libraries inside
/// are in `config.toml`: api.rs.)
pub fn follow_names(conn: &Connection, root: &Path, renamed: &[Renamed]) -> Result<()> {
    if renamed.is_empty() {
        return Ok(());
    }
    let mut all = untold(conn)?;
    all.extend(renamed.iter().cloned());
    tell(conn, &all)?;
    let list = settings::excluded(conn)?;
    let new: Vec<String> = list
        .iter()
        .map(|e| follow(renamed, e).unwrap_or_else(|| e.clone()))
        .collect();
    if new != list {
        settings::set_excluded(conn, &new).map_err(|e| anyhow::anyhow!(e))?;
    }

    // `import_dir`, and `import_dir:VIEW` for a library inside.
    let kept: Vec<(String, String)> = conn
        .prepare("SELECT key, value FROM settings WHERE owner_id = ?1 AND key LIKE 'import_dir%'")?
        .query_map([OWNER], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (key, value) in kept {
        let at = key.strip_prefix("import_dir:").unwrap_or("");
        let Ok(Some(dir)) = serde_json::from_str::<Option<String>>(&value) else {
            continue;
        };
        let now = |p: &str| follow(renamed, p).unwrap_or_else(|| p.to_string());
        let (new_at, new_dir) = (now(at), now(&view::full(at, &dir)));
        if new_at == at && new_dir == view::full(at, &dir) {
            continue;
        }
        conn.execute(
            "DELETE FROM settings WHERE owner_id = ?1 AND key = ?2",
            params![OWNER, key],
        )?;
        if let Some(dir) = view::short(&new_at, &new_dir) {
            conn.execute(
                "INSERT OR REPLACE INTO settings (owner_id, key, value) VALUES (?1, ?2, ?3)",
                params![
                    OWNER,
                    settings::import_key(&new_at),
                    serde_json::json!(dir).to_string()
                ],
            )?;
        }
    }

    for r in renamed {
        let (from, to) = (root.join(&r.from), root.join(&r.to));
        let (Some(from), Some(to)) = (from.to_str(), to.to_str()) else {
            continue;
        };
        conn.execute(
            "UPDATE OR IGNORE written SET path = ?2 || substr(path, length(?1) + 1)
             WHERE path >= ?1 || '/' AND path < ?1 || '0'",
            params![from, to],
        )?;
        conn.execute(
            "UPDATE OR IGNORE layout_files SET path = ?2 || substr(path, length(?1) + 1)
             WHERE path >= ?1 || '/' AND path < ?1 || '0'",
            params![from, to],
        )?;
        conn.execute(
            "UPDATE layouts SET library = ?2 || substr(library, length(?1) + 1)
             WHERE library = ?1 OR (library >= ?1 || '/' AND library < ?1 || '0')",
            params![r.from, r.to],
        )?;
    }
    Ok(())
}

/// The renames nobody has been told of yet.
pub fn untold(conn: &Connection) -> Result<Vec<Renamed>> {
    let kept: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE owner_id = ?1 AND key = 'renamed'",
            [OWNER],
            |r| r.get(0),
        )
        .optional()?;
    Ok(kept
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default())
}

/// Keep them, or none: the notice was read.
pub fn tell(conn: &Connection, renamed: &[Renamed]) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (owner_id, key, value) VALUES (?1, 'renamed', ?2)",
        params![OWNER, serde_json::to_string(renamed)?],
    )?;
    Ok(())
}
