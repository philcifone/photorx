//! The open library's drive may go away while photoRx runs, or not be there
//! when it starts: a USB disk pulled out, a NAS that is off (SPEC 3.9).
//!
//! The index, with every star and edit, is in photoRx's data folder and stays
//! open. Nothing is looked for on the drive meanwhile, so no photo is taken
//! for missing; the page says what is wrong, and once the drive is there
//! again the library is looked at and all goes on.
//!
//! Only a page that is open has the drive asked after, so a library nobody
//! looks at leaves its disk alone.

use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::api::{self, Shared};
use crate::sound::Hold;
use crate::{reach, scan};

/// What is wrong with the library's folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Why {
    /// It is not there, or cannot be opened.
    Missing,
    /// It is there and empty, but was not before: the folder a drive is
    /// connected at, without the drive.
    Empty,
    /// It does not answer.
    Silent,
}

/// How often it is asked after.
const EVERY: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Known {
    why: Option<Why>,
    /// When it was last seen to, and since when an answer is waited for.
    seen: Option<Instant>,
    asked: Option<Instant>,
}

#[derive(Default)]
pub struct Presence(Mutex<Known>);

impl Presence {
    /// As last seen. It never waits for the drive.
    pub fn why(&self) -> Option<Why> {
        let k = self.0.hold();
        match k.asked {
            Some(since) if since.elapsed() >= reach::PATIENT => Some(Why::Silent),
            _ => k.why,
        }
    }

    /// What it is found to be; whether it was away and is not now.
    fn found(&self, why: Option<Why>) -> bool {
        let before = self.why();
        *self.0.hold() = Known {
            why,
            seen: Some(Instant::now()),
            asked: None,
        };
        match (before, why) {
            (None, Some(w)) => tracing::warn!("the library is not there ({w:?}); waiting for it"),
            (Some(_), None) => tracing::info!("the library is there again"),
            _ => {}
        }
        before.is_some() && why.is_none()
    }
}

/// Look at the library's folder. `had`: the index has photos in it.
pub fn look(top: &Path, had: impl FnOnce() -> bool) -> Option<Why> {
    let Ok(mut entries) = std::fs::read_dir(top) else {
        return Some(Why::Missing);
    };
    // Hidden files are the desktop's, and may be in the way.
    let any = entries.any(|e| e.is_ok_and(|e| !e.file_name().as_encoded_bytes().starts_with(b".")));
    (!any && had()).then_some(Why::Empty)
}

/// Look now, and wait for it: before a scan, on the scan's own thread.
pub fn check(st: &api::AppState) -> Option<Why> {
    st.presence.0.hold().asked.get_or_insert_with(Instant::now);
    let why = look(&st.library, || had_photos(st));
    st.presence.found(why);
    why
}

/// As last seen, for a page; and have it asked after, if that was a while
/// ago. Back again, the library is looked at for what changed meanwhile.
pub fn ask(st: &Shared) -> Option<Why> {
    if st.without.is_some() {
        return None;
    }
    {
        let mut k = st.presence.0.hold();
        let due = k.asked.is_none() && k.seen.is_none_or(|t| t.elapsed() >= EVERY);
        if due {
            let st2 = st.clone();
            let spawned = std::thread::Builder::new()
                .name("photorx-drive".into())
                .spawn(move || {
                    let why = look(&st2.library, || had_photos(&st2));
                    if st2.presence.found(why) {
                        let all = st2.view.clone();
                        api::request_scan(&st2, all, scan::Look::Quick, api::Why::Back);
                    }
                });
            // Held until here, so the thread cannot be done before this.
            k.asked = spawned.is_ok().then(Instant::now);
        }
    }
    st.presence.why()
}

/// Whether the index has photos in the library. (A project opened from
/// outside it is kept by its full path.)
fn had_photos(st: &api::AppState) -> bool {
    st.db()
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM photos
             WHERE missing_since IS NULL AND substr(path, 1, 1) <> '/')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_without_its_drive_is_told_from_an_empty_library() {
        let dir = std::env::temp_dir().join(format!("photorx-away-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(look(&dir, || true), Some(Why::Missing));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".directory"), "").unwrap();
        assert_eq!(look(&dir, || true), Some(Why::Empty));
        assert_eq!(look(&dir, || false), None, "a new library may be empty");
        std::fs::write(dir.join("a.jpg"), "").unwrap();
        assert_eq!(look(&dir, || true), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
