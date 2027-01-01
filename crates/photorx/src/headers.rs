//! The header pass (SPEC 3.4, step 2): after each scan, read EXIF and make
//! the fingerprint of every photo that has neither yet. The first time it
//! reads a photo after schema 6, it also reads in the keywords already in
//! its file (D-66), once. It runs in the
//! background in batches, so the grid is usable throughout, and it only
//! reads the start (and, for fingerprints, the end) of each file.
//!
//! Once every photo has a fingerprint, move detection no longer has to
//! fall back on modification times (scan.rs, `relink_moves`).

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use anyhow::{Result, anyhow};
use rusqlite::params;

use crate::api::AppState;
use crate::{db, keywords, media, meta, scan, sound, view};

/// Photos per batch: big enough to keep the workers busy, small enough
/// that the write lock is held only briefly.
const BATCH: usize = 128;

/// What is read from one file: what its header says, and its keywords if
/// they were still to be read in.
type Read = (meta::Meta, Option<Vec<String>>);

/// Read one photo's header, and its keywords if `unread`.
fn read_file(path: &Path, kind: &str, unread: bool) -> Read {
    let words = unread.then(|| keywords::from_file(path, kind));
    (meta::read(path, kind), words)
}

/// Read headers until none are pending. Returns how many photos were read.
/// Runs on a blocking thread; never more than one at a time (the caller
/// holds `AppState::reading_headers`).
pub fn run(st: &AppState) -> Result<u64> {
    pass(
        &st.db_file(),
        &st.library,
        &st.view,
        st.header_workers,
        &st.headers_read,
        read_file,
    )
}

/// Whether any photo of the open library still waits to be read.
pub fn pending(conn: &rusqlite::Connection, view: &str) -> Result<bool> {
    Ok(conn.query_row(
        &format!(
            "SELECT EXISTS (SELECT 1 FROM photos WHERE header_at IS NULL
                            AND missing_since IS NULL AND {})",
            view::sql("path", "?1")
        ),
        [view],
        |r| r.get(0),
    )?)
}

/// The pass itself, with the reader named so a test can break it.
fn pass(
    db_file: &Path,
    library: &Path,
    view: &str,
    workers: usize,
    total: &AtomicU64,
    read: impl Fn(&Path, &str, bool) -> Read + Sync,
) -> Result<u64> {
    let read = &read;
    let started = Instant::now();
    let mut done = 0u64;
    // A connection of its own: when the scanner holds the write lock, this
    // pass waits for it without holding up the requests on `st.db`.
    let mut db = db::open(db_file)?;
    // Only the open library's photos, if it is inside another (view.rs).
    // Going up by id, the others are passed over once, not once a batch;
    // from the start again at the end, for what a scan changed meanwhile.
    let mut from = 0i64;
    loop {
        // The last field: whether the file's keywords are still to be read in.
        #[allow(clippy::type_complexity)]
        let batch: Vec<(i64, String, String, Option<Vec<u8>>, bool)> = {
            let mut q = db.prepare_cached(&format!(
                "SELECT id, path, kind, fingerprint, keywords_read IS NULL FROM photos
                 WHERE header_at IS NULL AND missing_since IS NULL AND dupe_of IS NULL AND id > ?2
                   AND (substr(path, 1, 1) = '/' OR {})
                 ORDER BY id LIMIT ?1",
                view::sql("path", "?3")
            ))?;
            q.query_map(params![BATCH as i64, from, view], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<Result<_, _>>()?
        };
        let Some(last) = batch.last() else {
            if from == 0 {
                break;
            }
            from = 0;
            continue;
        };
        from = last.0;

        // Split the batch over the workers. Each result is (id, fingerprint,
        // meta, and the file's keywords if they were still to be read).
        let per = batch.len().div_ceil(workers.max(1));
        #[allow(clippy::type_complexity)]
        let results: Vec<(i64, Option<Vec<u8>>, meta::Meta, Option<Vec<String>>)> =
            std::thread::scope(|s| -> Result<_> {
                let handles: Vec<_> = batch
                    .chunks(per)
                    .map(|chunk| {
                        s.spawn(move || {
                            chunk
                                .iter()
                                .map(|(id, rel, kind, fp, unread)| {
                                    let path = library.join(rel);
                                    let fp = fp.clone().or_else(|| {
                                        media::fingerprint(&path).ok().map(|f| f.to_vec())
                                    });
                                    // A file that breaks its reader is passed
                                    // over: an empty header, its keywords
                                    // still unread.
                                    let (m, words) =
                                        sound::survive(&format!("reading {rel}"), || {
                                            read(&path, kind, *unread)
                                        })
                                        .unwrap_or_default();
                                    (*id, fp, m, words)
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                // A worker lost all the same ends the pass: its photos,
                // unmarked, would otherwise come round again forever.
                let mut all = Vec::with_capacity(batch.len());
                for h in handles {
                    all.extend(h.join().map_err(|p| {
                        anyhow!("a header reader panicked: {}", sound::reason(&*p))
                    })?);
                }
                Ok(all)
            })?;

        // Not read because the drive is gone: they are read once it is back.
        if results.iter().any(|(_, fp, ..)| fp.is_none())
            && crate::away::look(library, || true).is_some()
        {
            break;
        }

        // A photo whose file cannot be read (or broke its reader) still gets header_at, so the
        // pass does not retry it forever; a rescan that sees the file
        // change clears it again.
        let now = scan::now_ms();
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        {
            let mut up = tx.prepare(
                "UPDATE photos SET header_at = ?2, fingerprint = coalesce(?3, fingerprint),
                        taken_at = ?4, make = ?5, model = ?6, lens = ?7, iso = ?8,
                        aperture = ?9, shutter = ?10, focal_mm = ?11,
                        width = ?12, height = ?13, orientation = ?14, seq = ?15
                 WHERE id = ?1",
            )?;
            for (id, fp, m, words) in &results {
                up.execute(params![
                    id,
                    now,
                    fp,
                    m.taken_at,
                    m.make,
                    m.model,
                    m.lens,
                    m.iso,
                    m.aperture,
                    m.shutter,
                    m.focal_mm,
                    m.width,
                    m.height,
                    m.orientation,
                    m.seq
                ])?;
                if let Some(words) = words {
                    db::read_in_keywords(&tx, *id, words, now)?;
                }
            }
        }
        tx.commit()?;
        done += results.len() as u64;
        total.fetch_add(results.len() as u64, Ordering::Relaxed);
    }
    if done > 0 {
        let ms = started.elapsed().as_millis() as u64;
        tracing::info!(photos = done, ms, "read headers");
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_breaks_its_reader_is_passed_over_once() {
        let tmp = tempfile::tempdir().unwrap();
        let lib = tmp.path().join("library");
        std::fs::create_dir_all(&lib).unwrap();
        let file = tmp.path().join("photorx.db");
        let conn = db::open(&file).unwrap();
        conn.execute(
            "INSERT INTO folders (id, path, last_seen) VALUES (1, '', 1)",
            [],
        )
        .unwrap();
        for name in ["a.jpg", "bad.jpg", "c.jpg"] {
            std::fs::write(lib.join(name), name).unwrap();
            conn.execute(
                "INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen)
                 VALUES (1, ?1, ?1, 'jpeg', 5, 1, 1, 1)",
                [name],
            )
            .unwrap();
        }
        let tries = AtomicU64::new(0);
        let read = |path: &Path, _: &str, _: bool| -> Read {
            if path.ends_with("bad.jpg") {
                tries.fetch_add(1, Ordering::SeqCst);
                panic!("mangled");
            }
            let m = meta::Meta {
                make: Some("Ok".into()),
                ..Default::default()
            };
            (m, Some(vec!["seen".into()]))
        };
        let total = AtomicU64::new(0);
        // One worker, so the bad file shares its thread with the others.
        assert_eq!(pass(&file, &lib, "", 1, &total, read).unwrap(), 3);
        // The others are read; the bad one is marked, its keywords not.
        let one = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(one("SELECT count(*) FROM photos WHERE make = 'Ok'"), 2);
        assert_eq!(
            one(
                "SELECT count(*) FROM photos WHERE name = 'bad.jpg' AND make IS NULL
                 AND header_at IS NOT NULL AND fingerprint IS NOT NULL AND keywords_read IS NULL"
            ),
            1
        );
        // Not tried again until a scan sees it change.
        assert_eq!(pass(&file, &lib, "", 1, &total, read).unwrap(), 0);
        assert_eq!(tries.load(Ordering::SeqCst), 1);
    }
}
