//! The scanner, phase 0 version: one stat-only walk of the library
//! (SPEC 3.4, step 1). EXIF, background fingerprints and move detection come
//! next; fingerprints are made on demand when a thumbnail is first asked for.
//!
//! The library is only ever read here: `walkdir` lists directories and
//! `metadata` stats files. Nothing is opened for writing.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use rusqlite::{Connection, params};
use walkdir::WalkDir;

/// What a scan found, for the log and `/api/status`.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Report {
    pub folders: u64,
    pub photos: u64,
    /// Photos the index knew about that this scan did not find.
    pub newly_missing: u64,
    /// Paths skipped because they are not valid UTF-8.
    pub skipped: u64,
    pub millis: u64,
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

/// Walk `root` and bring the index in line with it. `exclude` is a path to
/// leave out (the data folder, should it live inside the library).
pub fn scan(conn: &mut Connection, root: &Path, exclude: Option<&Path>) -> Result<Report> {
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
                if exclude.is_some_and(|x| e.path() == x) {
                    return false;
                }
                !(e.file_type().is_dir() && skip_dir(&e.file_name().to_string_lossy()))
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

    report.newly_missing = tx.execute(
        "UPDATE photos SET missing_since = ?1 WHERE last_seen < ?1 AND missing_since IS NULL",
        params![stamp],
    )? as u64;
    tx.commit()?;
    report.millis = started.elapsed().as_millis() as u64;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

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
