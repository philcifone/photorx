//! Database backups (SPEC D-24): a consistent copy of `photorx.db` into
//! `<data>/backups/`, once a day while the server runs, and on demand
//! (`photorx backup`, or the settings menu).
//!
//! The copy is made with SQLite's `VACUUM INTO` on a separate read-only
//! connection. In WAL mode a reader sees one fixed snapshot and never
//! blocks writers, so culling carries on during a backup, and the copy is
//! a complete, compacted database, not a file copy caught mid-write.
//!
//! These protect against a damaged database. They live on the same disk,
//! so they do not protect against losing it; that is the user's own
//! off-machine backup, which should include this folder.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

/// Daily copies kept; older ones are deleted.
pub const KEEP: usize = 14;
const PREFIX: &str = "photorx-";
const SUFFIX: &str = ".db";
/// The copies made before a schema change, one per version moved to.
const BEFORE: &str = "before-schema-";

/// The backups folder inside a data folder.
pub fn dir(data: &Path) -> PathBuf {
    data.join("backups")
}

/// One backup file, for the settings card.
#[derive(Debug, Clone, Serialize)]
pub struct BackupFile {
    pub name: String,
    pub bytes: u64,
    /// When it was written (unix ms).
    pub at: u64,
}

/// Today's local date, "YYYY-MM-DD", from the C library (which knows the
/// time zone), so a backup is named after the day the user sees.
pub fn today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as libc::time_t;
    // SAFETY: localtime_r writes only into `tm`, which we own.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&now, &mut tm).is_null() };
    if !ok {
        return "0000-00-00".into();
    }
    format!(
        "{:04}-{:02}-{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday
    )
}

/// Where the copy goes that is made before the database at `db` moves to
/// schema `version` (db.rs). Not named as the daily backups are, so
/// pruning never takes it.
pub fn before_schema(db: &Path, version: i64) -> PathBuf {
    dir(db.parent().unwrap_or(Path::new(""))).join(format!("{BEFORE}{version}{SUFFIX}"))
}

/// Copy the database at `db` to `out`, replacing `out` if it exists. The
/// copy is written beside `out` first and renamed into place, so `out` is
/// never a half-written file.
pub fn copy_to(db: &Path, out: &Path) -> Result<()> {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    let tmp = out.with_extension("db.partial");
    let _ = std::fs::remove_file(&tmp); // left by a crash; VACUUM INTO needs it absent
    let conn = Connection::open_with_flags(
        db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("opening {}", db.display()))?;
    conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])
        .with_context(|| format!("writing {}", tmp.display()))?;
    drop(conn);
    std::fs::rename(&tmp, out).with_context(|| format!("writing {}", out.display()))?;
    Ok(())
}

/// Make today's backup (replacing an earlier one from today), then delete
/// all but the newest KEEP. Returns the file written.
pub fn run(data: &Path) -> Result<PathBuf> {
    let out = dir(data).join(format!("{PREFIX}{}{SUFFIX}", today()));
    copy_to(&data.join("photorx.db"), &out)?;
    prune(&dir(data), KEEP)?;
    Ok(out)
}

/// Whether today's backup exists yet.
pub fn done_today(data: &Path) -> bool {
    dir(data)
        .join(format!("{PREFIX}{}{SUFFIX}", today()))
        .exists()
}

/// The backups, newest first. Only files named like ours are listed, so
/// anything else the user keeps in the folder is left alone.
pub fn list(dir: &Path) -> Vec<BackupFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<BackupFile> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            if !(name.starts_with(PREFIX) && name.ends_with(SUFFIX)) {
                return None;
            }
            let meta = e.metadata().ok()?;
            let at = meta
                .modified()
                .ok()?
                .duration_since(UNIX_EPOCH)
                .ok()?
                .as_millis() as u64;
            Some(BackupFile {
                name,
                bytes: meta.len(),
                at,
            })
        })
        .collect();
    // Names carry the date, so they sort by age.
    files.sort_by(|a, b| b.name.cmp(&a.name));
    files
}

/// Delete all but the newest `keep` backups.
fn prune(dir: &Path, keep: usize) -> Result<()> {
    for old in list(dir).into_iter().skip(keep) {
        std::fs::remove_file(dir.join(&old.name))
            .with_context(|| format!("removing old backup {}", old.name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("photorx-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_backup_is_a_working_database_with_the_data() {
        let data = temp("copy");
        let db = crate::db::open(&data.join("photorx.db")).unwrap();
        db.execute(
            "INSERT INTO settings (key, value) VALUES ('backups', 'false')",
            [],
        )
        .unwrap();
        // The live connection stays open, as in the server.
        let out = run(&data).unwrap();
        assert!(done_today(&data));
        let copy = Connection::open(&out).unwrap();
        let v: String = copy
            .query_row(
                "SELECT value FROM settings WHERE key = 'backups'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(v, "false");
        // Running again the same day replaces, not adds.
        run(&data).unwrap();
        assert_eq!(list(&dir(&data)).len(), 1);
        drop(db);
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn keeps_the_newest_and_leaves_other_files_alone() {
        let d = temp("prune");
        for day in 1..=16 {
            std::fs::write(d.join(format!("photorx-2026-11-{day:02}.db")), b"x").unwrap();
        }
        std::fs::write(d.join("notes.txt"), b"mine").unwrap();
        prune(&d, KEEP).unwrap();
        let left = list(&d);
        assert_eq!(left.len(), KEEP);
        assert_eq!(left[0].name, "photorx-2026-11-16.db");
        assert_eq!(left[KEEP - 1].name, "photorx-2026-11-03.db");
        assert!(d.join("notes.txt").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn today_looks_like_a_date() {
        let t = today();
        assert_eq!(t.len(), 10);
        assert_eq!(&t[4..5], "-");
    }
}
