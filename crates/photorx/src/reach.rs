//! Asking the file system something, with a time limit.
//!
//! A network drive whose computer is off does not say so: a request to it
//! waits, for as long as it takes (NFS's usual, `hard`). One look at such a
//! folder would hold up the page that asked. So whatever may lie on another
//! drive is asked on a thread of its own, and given up on after a while.
//! The thread stays until the drive answers; meanwhile nothing more is asked
//! about that path, so they do not pile up.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use crate::sound::Hold;

/// Long enough for a sleeping disk to be read from again.
pub const PATIENT: Duration = Duration::from_secs(10);
/// For what a page shows beside other things.
pub const BRIEF: Duration = Duration::from_secs(2);

/// What is being asked: about which path, since when, and for how long.
type Asking = HashMap<u64, (PathBuf, Instant, Duration)>;

static ASKING: Mutex<Option<Asking>> = Mutex::new(None);

/// `f` about `path`, or None if there is no answer in time.
pub fn ask<T: Send + 'static>(
    path: &Path,
    limit: Duration,
    f: impl FnOnce(&Path) -> T + Send + 'static,
) -> Option<T> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    {
        let mut asking = ASKING.hold();
        let asking = asking.get_or_insert_default();
        // An earlier question about it has had no answer yet, in its time.
        if asking
            .values()
            .any(|(p, since, limit)| p == path && since.elapsed() >= *limit)
        {
            return None;
        }
        asking.insert(n, (path.to_owned(), Instant::now(), limit));
    }
    let done = move || {
        if let Some(a) = ASKING.hold().as_mut() {
            a.remove(&n);
        }
    };
    let (tx, rx) = mpsc::channel();
    let about = path.to_owned();
    let spawned = std::thread::Builder::new()
        .name("photorx-reach".into())
        .spawn(move || {
            let _done = crate::sound::Finally(done);
            let _ = tx.send(f(&about));
        });
    if spawned.is_err() {
        done();
        return None;
    }
    rx.recv_timeout(limit).ok()
}

/// A folder's path without links or `..`; None if it is not there, not a
/// folder, or does not answer.
pub fn folder(path: &Path, limit: Duration) -> Option<PathBuf> {
    ask(path, limit, |p| {
        p.canonicalize().ok().filter(|r| r.is_dir())
    })
    .flatten()
}

/// Which of these are folders that are there. All are asked at once.
pub fn folders(paths: impl IntoIterator<Item = PathBuf>, limit: Duration) -> Vec<PathBuf> {
    let paths: Vec<PathBuf> = paths.into_iter().collect();
    std::thread::scope(|s| {
        let asked: Vec<_> = paths
            .iter()
            .map(|p| s.spawn(move || ask(p, limit, |p| p.is_dir()) == Some(true)))
            .collect();
        let there: Vec<bool> = asked
            .into_iter()
            .map(|t| t.join().unwrap_or(false))
            .collect();
        paths
            .iter()
            .zip(there)
            .filter(|(_, there)| *there)
            .map(|(p, _)| p.clone())
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drive_that_does_not_answer_is_given_up_on_once() {
        let short = Duration::from_millis(30);
        let path = Path::new("/a/silent/drive");
        let (answer, wait) = mpsc::channel::<()>();
        let stuck = ask(path, short, move |_| {
            let _ = wait.recv();
        });
        assert_eq!(stuck, None);
        // Nothing more is asked of it, and nobody waits.
        let start = Instant::now();
        assert_eq!(ask(path, Duration::from_secs(60), |_| 1), None);
        assert!(start.elapsed() < Duration::from_secs(5));
        // Other paths are.
        assert_eq!(ask(Path::new("/"), PATIENT, |p| p.is_dir()), Some(true));
        // It answers: it can be asked again.
        answer.send(()).unwrap();
        let start = Instant::now();
        while ask(path, PATIENT, |_| 1).is_none() {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
