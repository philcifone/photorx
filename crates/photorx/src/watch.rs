//! Keeping the index current without a rescan button (SPEC 3.4).
//!
//! - inotify, through the `notify` crate, reports changes in the library.
//!   Each folder is watched as the scan first reads it (`Watch::add`, from
//!   the scan's `entering` hook), so a big library is walked once, not
//!   once to scan and again to watch, and photoRx answers from the first
//!   second rather than after every folder is watched.
//! - Events are gathered until things go quiet, then only the folders they
//!   touched are rescanned (`api::request_changes`): milliseconds, however
//!   big the library.
//! - A full scan now and then catches what inotify cannot see: changes on
//!   network filesystems, changes while photoRx was not running, folders
//!   past the kernel's watch limit. How often depends on how long a full
//!   scan takes (`safety_interval`).
//!
//! Reads are not changes. Making a thumbnail opens a library file, which
//! inotify reports as an access event; counting those would make every
//! scan trigger another, forever. Only creates, writes, renames, removals
//! and attribute changes count.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::event::{EventKind, MetadataKind, ModifyKind};
use notify::{RecursiveMode, Watcher};

use crate::api::{self, Shared};
use crate::sound::Hold;

/// Quiet time after the last event before scanning.
const SETTLE: Duration = Duration::from_millis(1500);
/// Scan at the latest this long after the first event, even if events keep
/// coming (a long copy shows up in stages rather than only at the end).
const MAX_WAIT: Duration = Duration::from_secs(10);

/// How long after a full scan to run the next one. A small library is
/// rescanned every 15 minutes, as before; a big one less often, so the
/// safety net never keeps the disks busy more than about 5% of the time:
/// 20 times as long as the last full scan took, up to once a day. (A scan
/// of 30 minutes means the next one 10 hours later.)
pub fn safety_interval(last_full: Duration) -> Duration {
    (last_full * 20).clamp(Duration::from_secs(15 * 60), Duration::from_secs(24 * 3600))
}

/// Whether an event means the library changed (not just that it was read).
fn is_change(kind: &EventKind, paths: &[PathBuf], data: &Path) -> bool {
    let relevant = !matches!(
        kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(MetadataKind::AccessTime))
    );
    // Changes inside the data folder (if it sits in the library) are ours.
    relevant && !paths.iter().all(|p| p.starts_with(data))
}

pub type Events = mpsc::Receiver<notify::Result<notify::Event>>;

/// The inotify watches, one per folder.
pub struct Watch {
    watcher: Mutex<Option<notify::RecommendedWatcher>>,
    /// The kernel's limit on watches was reached; folders beyond it rely on
    /// the safety-net scan.
    limit_hit: AtomicBool,
}

impl Watch {
    /// Set up watching, returning the watches and the events they will
    /// report (for `listen`). If inotify is not available, the watches do
    /// nothing and the safety-net scan is all there is.
    pub fn new() -> (Watch, Events) {
        let (tx, rx) = mpsc::channel();
        let watcher = match notify::recommended_watcher(tx) {
            Ok(w) => Some(w),
            Err(e) => {
                eprintln!("photorx: cannot watch for changes ({e}); relying on periodic scans");
                None
            }
        };
        let watch = Watch {
            watcher: Mutex::new(watcher),
            limit_hit: AtomicBool::new(false),
        };
        (watch, rx)
    }

    /// Watch one folder (not its subfolders: each gets its own call).
    /// Watching a folder twice is harmless; one that is gone is ignored.
    pub fn add(&self, dir: &Path) {
        if self.limit_hit.load(Ordering::Relaxed) {
            return;
        }
        let mut guard = self.watcher.hold();
        let Some(w) = guard.as_mut() else { return };
        if let Err(e) = w.watch(dir, RecursiveMode::NonRecursive)
            && matches!(e.kind, notify::ErrorKind::MaxFilesWatch)
        {
            self.limit_hit.store(true, Ordering::Relaxed);
            eprintln!(
                "photorx: reached the kernel's limit on watched folders; changes in the \
                 rest show up at the next periodic scan. Raise fs.inotify.max_user_watches \
                 (on the host, for a container) to watch them all."
            );
        }
    }
}

/// Turn events into rescans, on a thread of its own, for the life of the
/// server.
pub fn listen(st: Shared, events: Events) {
    let spawned = std::thread::Builder::new()
        .name("photorx-watch".into())
        .spawn(move || {
            // Waiting for the first change of a burst.
            while let Ok(first) = events.recv() {
                let mut changed = HashSet::new();
                if !gather(&st, first, &mut changed) {
                    continue;
                }
                // Then until changes stop for SETTLE, or MAX_WAIT. Only
                // changes count as activity: reads (a thumbnail being
                // made, the header pass opening every file) arrive by the
                // thousand and would otherwise keep the wait going.
                let started = Instant::now();
                let mut last_change = started;
                loop {
                    let quiet = SETTLE.saturating_sub(last_change.elapsed());
                    let left = MAX_WAIT.saturating_sub(started.elapsed());
                    if quiet.is_zero() || left.is_zero() {
                        break;
                    }
                    match events.recv_timeout(quiet.min(left)) {
                        Ok(ev) => {
                            if gather(&st, ev, &mut changed) {
                                last_change = Instant::now();
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
                api::request_changes(&st, changed.into_iter().collect());
            }
        });
    if let Err(e) = spawned {
        eprintln!("photorx: cannot watch for changes ({e}); relying on periodic scans");
    }
}

/// Add the library paths an event says changed, relative to the library,
/// and say whether it was a change at all. An event that says the kernel
/// dropped some (its queue overflowed) asks for everything: "" is the root.
fn gather(st: &Shared, ev: notify::Result<notify::Event>, out: &mut HashSet<String>) -> bool {
    let Ok(ev) = ev else { return false };
    if ev.need_rescan() {
        out.insert(String::new());
        return true;
    }
    if !is_change(&ev.kind, &ev.paths, &st.data) {
        return false;
    }
    for p in &ev.paths {
        if let Ok(rel) = p.strip_prefix(&st.library)
            && let Some(rel) = rel.to_str()
            && !rel.is_empty()
            && !p.starts_with(&st.data)
        {
            out.insert(rel.to_string());
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{AccessKind, CreateKind};

    #[test]
    fn reads_are_not_changes() {
        let data = Path::new("/lib/.photorx");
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
    }

    #[test]
    fn big_libraries_are_rescanned_less_often() {
        let min = |m: u64| Duration::from_secs(m * 60);
        assert_eq!(safety_interval(Duration::from_millis(200)), min(15));
        assert_eq!(safety_interval(min(30)), min(600));
        assert_eq!(safety_interval(min(200)), min(24 * 60));
    }
}
