//! The scanner, phase 0 version: one stat-only walk of the library
//! (SPEC 3.4, step 1). EXIF, background fingerprints and move detection come
//! next; fingerprints are made on demand when a thumbnail is first asked for.
//!
//! The library is only ever read here: `walkdir` lists directories and
//! `metadata` stats files. Nothing is opened for writing.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use rusqlite::{Connection, Transaction, params};
use walkdir::WalkDir;

use crate::dirid::{self, DirId};
use crate::media;

/// What a scan found, for the log and `/api/status`.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Report {
    pub folders: u64,
    pub photos: u64,
    /// Photos the index knew about that this scan did not find.
    pub newly_missing: u64,
    /// Photos found under a new path and relinked to their old row, so
    /// their decisions followed them (a rename or a move).
    pub moved: u64,
    /// Photos seen for the first time.
    pub added: u64,
    /// Paths skipped because they are not valid UTF-8.
    pub skipped: u64,
    pub millis: u64,
    /// Folders left out because they are excluded (the export folder,
    /// found inside the library), by their path in the library. The
    /// watcher ignores changes there. Not shown in /api/status.
    #[serde(skip)]
    pub excluded_at: Vec<PathBuf>,
}

/// Folders the scan leaves out: by path (the data folder), or by identity
/// on disk (the export folder, however it is mounted; D-36).
#[derive(Debug, Default)]
pub struct Exclude {
    pub paths: Vec<PathBuf>,
    pub ids: Vec<DirId>,
}

/// The kind of photo a file name names, or None for files we do not list.
pub fn kind_of(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match ext.as_str() {
        "jpg" | "jpeg" => "jpeg",
        "raf" => "raf",
        "cr2" => "cr2",
        "png" => "png",
        "webp" => "webp",
        "tif" | "tiff" => "tiff",
        "bmp" => "bmp",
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

/// Walk `root` and bring the index in line with it, leaving out the
/// folders in `exclude` (the data and export folders, should they live
/// inside the library).
pub fn scan(conn: &mut Connection, root: &Path, exclude: &Exclude) -> Result<Report> {
    let started = Instant::now();
    // Every row this scan touches gets this stamp; rows left with an older
    // one were not found. Millisecond resolution, and never equal to the
    // previous scan's because a scan takes longer than a millisecond.
    let stamp = now_ms();
    let mut report = Report::default();
    let tx = conn.transaction()?;

    // Folder ids by relative path. walkdir yields a directory before its
    // contents, so a parent is always known before its children.
    let mut folder_ids: HashMap<String, i64> = HashMap::new();
    let mut excluded_at: Vec<PathBuf> = Vec::new();
    {
        let mut upsert_folder = tx.prepare(
            "INSERT INTO folders (path, parent_id, last_seen) VALUES (?1, ?2, ?3)
             ON CONFLICT (path) DO UPDATE SET parent_id = excluded.parent_id,
                                              last_seen = excluded.last_seen
             RETURNING id",
        )?;
        // A file whose size and mtime are unchanged keeps its fingerprint
        // (and so its cached thumbnails); a changed file loses it.
        let mut upsert_photo = tx.prepare(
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
        )?;

        let walker = WalkDir::new(root)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 0 {
                    return true;
                }
                if !e.file_type().is_dir() {
                    return true;
                }
                if skip_dir(&e.file_name().to_string_lossy()) {
                    return false;
                }
                // One stat per folder (not per file), only when there is
                // something to compare with.
                let excluded = exclude.paths.iter().any(|x| e.path() == x)
                    || (!exclude.ids.is_empty()
                        && dirid::of(e.path()).is_some_and(|id| exclude.ids.contains(&id)));
                if excluded {
                    excluded_at.push(e.path().to_path_buf());
                }
                !excluded
            });

        for entry in walker {
            // An unreadable directory is skipped, not fatal.
            let Ok(entry) = entry else { continue };
            let Ok(rel) = entry.path().strip_prefix(root) else {
                continue;
            };
            let Some(rel) = rel.to_str() else {
                report.skipped += 1;
                continue;
            };

            if entry.file_type().is_dir() {
                let parent = Path::new(rel)
                    .parent()
                    .and_then(|p| p.to_str())
                    .and_then(|p| folder_ids.get(p).copied());
                let parent = if rel.is_empty() { None } else { parent };
                let id: i64 = upsert_folder.query_row(params![rel, parent, stamp], |r| r.get(0))?;
                folder_ids.insert(rel.to_string(), id);
                report.folders += 1;
                continue;
            }

            if !entry.file_type().is_file() {
                continue; // symlinks and specials are not followed
            }
            let name = entry.file_name().to_string_lossy();
            let Some(kind) = kind_of(&name) else { continue };
            let folder = Path::new(rel)
                .parent()
                .and_then(|p| p.to_str())
                .and_then(|p| folder_ids.get(p).copied());
            let (Some(folder), Ok(meta)) = (folder, entry.metadata()) else {
                continue;
            };
            let mtime_ns = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);
            upsert_photo.execute(params![
                folder,
                rel,
                name.as_ref(),
                kind,
                meta.len() as i64,
                mtime_ns,
                stamp
            ])?;
            report.photos += 1;
        }
    }

    tx.execute(
        "UPDATE photos SET missing_since = ?1 WHERE last_seen < ?1 AND missing_since IS NULL",
        params![stamp],
    )?;
    report.moved = relink_moves(&tx, root, stamp)?;
    report.added = tx.query_row(
        "SELECT count(*) FROM photos WHERE first_seen = ?1 AND missing_since IS NULL",
        params![stamp],
        |r| r.get::<_, i64>(0),
    )? as u64;
    report.newly_missing = tx.query_row(
        "SELECT count(*) FROM photos WHERE missing_since = ?1",
        params![stamp],
        |r| r.get::<_, i64>(0),
    )? as u64;
    tx.commit()?;
    report.excluded_at = excluded_at;
    report.millis = started.elapsed().as_millis() as u64;
    Ok(report)
}

/// Reconcile (SPEC 3.4, step 4): a file that appeared in this scan and
/// matches a photo that is missing is that photo, renamed or moved. The old
/// row (its id, and so its decisions) takes the new path, and the row the
/// walk just made for the new path is dropped.
///
/// The match: same size, then the fingerprint if the old row has one (only
/// files that were ever shown have one), otherwise the same modification
/// time to the nanosecond, which `mv` and renames keep. A file matching a
/// photo that is still on disk is a duplicate and is left alone, since only
/// missing rows are candidates.
fn relink_moves(tx: &Transaction, root: &Path, stamp: i64) -> Result<u64> {
    struct Missing {
        id: i64,
        size: i64,
        mtime_ns: i64,
        fingerprint: Option<Vec<u8>>,
    }
    let missing: Vec<Missing> = tx
        .prepare(
            "SELECT id, size, mtime_ns, fingerprint FROM photos WHERE missing_since IS NOT NULL",
        )?
        .query_map([], |r| {
            Ok(Missing {
                id: r.get(0)?,
                size: r.get(1)?,
                mtime_ns: r.get(2)?,
                fingerprint: r.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    if missing.is_empty() {
        return Ok(0);
    }

    // Rows the walk created in this scan: new paths.
    #[allow(clippy::type_complexity)]
    let fresh: Vec<(i64, i64, String, String, String, i64, i64)> = tx
        .prepare(
            "SELECT id, folder_id, path, name, kind, size, mtime_ns
             FROM photos WHERE first_seen = ?1 AND missing_since IS NULL",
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

    let mut taken = HashSet::new();
    let mut moved = 0;
    for (new_id, folder_id, path, name, kind, size, mtime_ns) in fresh {
        // Computed at most once per new file, and only when needed.
        let mut new_fp: Option<Option<Vec<u8>>> = None;
        let mut hit: Option<&Missing> = None;
        for m in missing
            .iter()
            .filter(|m| m.size == size && !taken.contains(&m.id))
        {
            let same = match &m.fingerprint {
                Some(old_fp) => {
                    let fp = new_fp.get_or_insert_with(|| {
                        media::fingerprint(&root.join(&path))
                            .ok()
                            .map(|f| f.to_vec())
                    });
                    fp.as_ref() == Some(old_fp)
                }
                None => m.mtime_ns == mtime_ns,
            };
            if same {
                hit = Some(m);
                break;
            }
        }
        let Some(old) = hit else { continue };
        taken.insert(old.id);
        // The new row has no decisions yet (it is minutes old at most), so
        // dropping it loses nothing. It must go first: paths are unique.
        tx.execute("DELETE FROM photos WHERE id = ?1", [new_id])?;
        tx.execute(
            "UPDATE photos SET folder_id = ?2, path = ?3, name = ?4, kind = ?5,
                    mtime_ns = ?6, last_seen = ?7, missing_since = NULL
             WHERE id = ?1",
            params![old.id, folder_id, path, name, kind, mtime_ns, stamp],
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
            // Distinct stamps even on a fast machine.
            std::thread::sleep(std::time::Duration::from_millis(2));
            scan(&mut self.conn, &self.root, &Exclude::default()).unwrap()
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
    fn export_folder_is_left_out_by_identity() {
        // The export folder inside the library, reached from outside it
        // through a link, as Phil's container reaches it through a second
        // bind mount: matched by (device, inode), so never indexed (D-36).
        let mut f = Fixture::new("exportskip");
        f.write("a.jpg", "photo a");
        fs::create_dir(f.root.join("exports")).unwrap();
        f.write("exports/a.jpg", "a copy");
        let alias = f.root.with_extension("alias");
        let _ = fs::remove_file(&alias);
        std::os::unix::fs::symlink(f.root.join("exports"), &alias).unwrap();
        let exclude = Exclude {
            paths: vec![],
            ids: vec![dirid::of(&alias).unwrap()],
        };
        let r = scan(&mut f.conn, &f.root, &exclude).unwrap();
        fs::remove_file(&alias).unwrap();
        assert_eq!(r.photos, 1);
        assert_eq!(f.id_of("exports/a.jpg"), None);
        assert_eq!(r.excluded_at, vec![f.root.join("exports")]);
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
    fn kinds() {
        assert_eq!(kind_of("DSCF5390.RAF"), Some("raf"));
        assert_eq!(kind_of("_MG_1013.CR2"), Some("cr2"));
        assert_eq!(kind_of("a.JPEG"), Some("jpeg"));
        assert_eq!(kind_of("a.tif"), Some("tiff"));
        assert_eq!(kind_of("a.xmp"), None);
        assert_eq!(kind_of("noext"), None);
    }
}
