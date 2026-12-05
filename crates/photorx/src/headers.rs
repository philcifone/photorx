//! The header pass (SPEC 3.4, step 2): after each scan, read EXIF and make
//! the fingerprint of every photo that has neither yet. The first time it
//! reads a photo after schema 6, it also reads in the keywords already in
//! its file (D-66), once. It runs in the
//! background in batches, so the grid is usable throughout, and it only
//! reads the start (and, for fingerprints, the end) of each file.
//!
//! Once every photo has a fingerprint, move detection no longer has to
//! fall back on modification times (scan.rs, `relink_moves`).

use std::sync::atomic::Ordering;
use std::time::Instant;

use anyhow::Result;
use rusqlite::params;

use crate::api::AppState;
use crate::{db, keywords, media, meta, scan};

/// Photos per batch: big enough to keep the workers busy, small enough
/// that the write lock is held only briefly.
const BATCH: usize = 128;

/// Read headers until none are pending. Returns how many photos were read.
/// Runs on a blocking thread; never more than one at a time (the caller
/// holds `AppState::reading_headers`).
pub fn run(st: &AppState) -> Result<u64> {
    let started = Instant::now();
    let mut done = 0u64;
    // A connection of its own: when the scanner holds the write lock, this
    // pass waits for it without holding up the requests on `st.db`.
    let mut db = db::open(&st.db_file())?;
    loop {
        // The last field: whether the file's keywords are still to be read in.
        #[allow(clippy::type_complexity)]
        let batch: Vec<(i64, String, String, Option<Vec<u8>>, bool)> = {
            let mut q = db.prepare_cached(
                "SELECT id, path, kind, fingerprint, keywords_read IS NULL FROM photos
                 WHERE header_at IS NULL AND missing_since IS NULL LIMIT ?1",
            )?;
            q.query_map([BATCH as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<Result<_, _>>()?
        };
        if batch.is_empty() {
            break;
        }

        // Split the batch over the workers. Each result is (id, fingerprint,
        // meta, and the file's keywords if they were still to be read).
        let workers = st.header_workers.max(1);
        let per = batch.len().div_ceil(workers);
        #[allow(clippy::type_complexity)]
        let results: Vec<(i64, Option<Vec<u8>>, meta::Meta, Option<Vec<String>>)> =
            std::thread::scope(|s| {
                let handles: Vec<_> = batch
                    .chunks(per)
                    .map(|chunk| {
                        s.spawn(move || {
                            chunk
                                .iter()
                                .map(|(id, rel, kind, fp, unread)| {
                                    let path = st.library.join(rel);
                                    let fp = fp.clone().or_else(|| {
                                        media::fingerprint(&path).ok().map(|f| f.to_vec())
                                    });
                                    let words = unread.then(|| keywords::from_file(&path, kind));
                                    (*id, fp, meta::read(&path, kind), words)
                                })
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .flat_map(|h| h.join().unwrap_or_default())
                    .collect()
            });

        // A photo whose file cannot be read still gets header_at, so the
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
        st.headers_read
            .fetch_add(results.len() as u64, Ordering::Relaxed);
    }
    if done > 0 {
        eprintln!(
            "photorx: read headers of {done} photos ({:.1} s)",
            started.elapsed().as_secs_f64()
        );
    }
    Ok(done)
}
