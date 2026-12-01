//! Keeping the index current without a rescan button (SPEC 3.4).
//!
//! - inotify, through the `notify` crate, reports changes under the library.
//!   Events are debounced: an import of a thousand files waits until things
//!   go quiet, then triggers one stat-only scan (milliseconds to seconds).
//! - A periodic scan every 15 minutes catches what inotify cannot see:
//!   network filesystems, changes made while a watch limit was hit.
//!
//! Reads are not changes. Making a thumbnail opens a library file, which
//! inotify reports as an access event; counting those would make every
//! scan trigger another, forever. Only creates, writes, renames, removals
//! and attribute changes count.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::event::{EventKind, MetadataKind, ModifyKind};
use notify::{RecursiveMode, Watcher};

use crate::api::{self, Shared};

/// Quiet time after the last event before scanning.
const SETTLE: Duration = Duration::from_millis(1500);
/// Scan at the latest this long after the first event, even if events keep
/// coming (a long copy shows up in stages rather than only at the end).
const MAX_WAIT: Duration = Duration::from_secs(10);
/// The safety-net scan.
pub const PERIODIC: Duration = Duration::from_secs(15 * 60);

/// Whether an event means the library changed (not just that it was read).
/// `ours` are folders photoRx writes to that may sit inside the library
/// (the data folder, the export folder): changes there are not the
/// library's.
fn is_change(kind: &EventKind, paths: &[PathBuf], ours: &[PathBuf]) -> bool {
    let relevant = !matches!(
        kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(MetadataKind::AccessTime))
    );
    relevant && !paths.iter().all(|p| ours.iter().any(|o| p.starts_with(o)))
}

/// Start watching the library. Returns the watcher, which must be kept
/// alive (dropping it stops the watch), or None if watching failed, in
/// which case the periodic scan is all there is.
pub fn start(st: Shared, rt: tokio::runtime::Handle) -> Option<notify::RecommendedWatcher> {
    let (tx, rx) = mpsc::channel();
    let mut watcher = match notify::recommended_watcher(tx) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("photorx: cannot watch for changes ({e}); rescanning every 15 minutes");
            return None;
        }
    };
    if let Err(e) = watcher.watch(&st.library, RecursiveMode::Recursive) {
        // Usually the inotify watch limit on a big library. Raise it with
        // sysctl fs.inotify.max_user_watches.
        eprintln!(
            "photorx: cannot watch the library ({e}); rescanning every 15 minutes. \
             If the library is large, raise fs.inotify.max_user_watches."
        );
        return None;
    }
    std::thread::Builder::new()
        .name("photorx-watch".into())
        .spawn(move || {
            // Waiting for the first event of a burst.
            while let Ok(first) = rx.recv() {
                let Ok(ev) = first else { continue };
                // Read each time: the export folder is found by the scan.
                let mut ours = st.excluded_at.lock().unwrap().clone();
                ours.push(st.data.clone());
                if !is_change(&ev.kind, &ev.paths, &ours) {
                    continue;
                }
                // Then until it settles, or MAX_WAIT.
                let started = Instant::now();
                loop {
                    let left = MAX_WAIT.saturating_sub(started.elapsed());
                    if left.is_zero() {
                        break;
                    }
                    match rx.recv_timeout(SETTLE.min(left)) {
                        Ok(_) => continue,
                        Err(mpsc::RecvTimeoutError::Timeout) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
                let _guard = rt.enter();
                api::start_scan(st.clone());
            }
        })
        .ok()?;
    Some(watcher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{AccessKind, CreateKind};

    #[test]
    fn reads_are_not_changes() {
        let data = &[
            PathBuf::from("/lib/.photorx"),
            PathBuf::from("/lib/exports"),
        ][..];
        let file = vec![PathBuf::from("/lib/a.jpg")];
        assert!(!is_change(&EventKind::Access(AccessKind::Any), &file, data));
        assert!(!is_change(
            &EventKind::Modify(ModifyKind::Metadata(MetadataKind::AccessTime)),
            &file,
            data
        ));
        assert!(is_change(&EventKind::Create(CreateKind::File), &file, data));
        // Our own files inside the library are not library changes.
        let ours = vec![PathBuf::from("/lib/.photorx/cache/x.jpg")];
        assert!(!is_change(
            &EventKind::Create(CreateKind::File),
            &ours,
            data
        ));
        // Nor are exports landing in the export folder inside it (D-36).
        let export = vec![PathBuf::from("/lib/exports/2026/a.jpg")];
        assert!(!is_change(
            &EventKind::Create(CreateKind::File),
            &export,
            data
        ));
    }
}
