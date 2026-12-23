//! Export: copy the photo files in the current view to a folder (SPEC D-25,
//! D-30). The library is only read; every write lands in the chosen
//! folder, which must lie outside the library.
//!
//! Never overwrites. A name that is taken is either the same photo already
//! copied (same size: skipped) or a different file (copied as `name-2.jpg`).
//! The name is claimed with `create_new`, which the filesystem checks and
//! creates in one step, so even two exports running at once cannot both
//! take it; only then is the photo copied into the empty file we made.
//!
//! The copy itself is `std::fs::copy`, which on Linux asks the kernel to
//! copy (`copy_file_range`). On ZFS with block cloning, btrfs and XFS that
//! can be a clone sharing the same blocks, near-instant and taking no space
//! until one side changes; anywhere else it is an ordinary copy.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use crate::sound::{Finally, Hold};
use serde::Serialize;

/// What happened to one file.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Copied under its own name.
    Copied(PathBuf),
    /// Its name was taken by a different file; copied as `name-2.ext`.
    Renamed(PathBuf),
    /// The same file (by size) is already there under this name.
    Skipped(PathBuf),
}

impl Outcome {
    pub fn path(&self) -> &Path {
        match self {
            Outcome::Copied(p) | Outcome::Renamed(p) | Outcome::Skipped(p) => p,
        }
    }
}

/// `name.ext` with `-n` before the extension: `DSCF0042-2.RAF`.
fn numbered(name: &str, n: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{stem}-{n}.{ext}"),
        _ => format!("{name}-{n}"),
    }
}

/// Claim `path` (create it, empty, only if nothing is there), then copy
/// `src` into it, keeping the photo's modification time. A failed copy
/// removes the half-written file, which only we ever had.
fn claim_and_copy(src: &Path, path: &Path) -> io::Result<bool> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(f) => drop(f),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(e),
    }
    let result = fs::copy(src, path).and_then(|_| {
        let modified = fs::metadata(src)?.modified()?;
        File::options()
            .write(true)
            .open(path)?
            .set_modified(modified)
    });
    match result {
        Ok(()) => Ok(true),
        Err(e) => {
            let _ = fs::remove_file(path);
            Err(e)
        }
    }
}

/// Copy one photo into `dir` as `name`, never replacing anything.
pub fn copy_photo(src: &Path, dir: &Path, name: &str) -> io::Result<Outcome> {
    let size = fs::metadata(src)?.len();
    for n in 1..=9_999 {
        let candidate = dir.join(if n == 1 {
            name.to_owned()
        } else {
            numbered(name, n)
        });
        if claim_and_copy(src, &candidate)? {
            return Ok(if n == 1 {
                Outcome::Copied(candidate)
            } else {
                Outcome::Renamed(candidate)
            });
        }
        // Taken. The same photo copied before (a rerun) is left alone.
        let there = fs::symlink_metadata(&candidate)?;
        if there.is_file() && there.len() == size {
            return Ok(Outcome::Skipped(candidate));
        }
    }
    Err(io::Error::other(format!("no free name for {name}")))
}

/// The photo's sidecar in the library, if it has one: darktable's
/// `name.ext.xmp` first, then `name.xmp`. Returns its path and the suffix
/// rule: true for the `name.ext.xmp` form.
pub fn find_sidecar(photo: &Path) -> Option<(PathBuf, bool)> {
    let name = photo.file_name()?.to_string_lossy().into_owned();
    let stem = photo.file_stem()?.to_string_lossy().into_owned();
    for (base, full) in [(&name, true), (&stem, false)] {
        for ext in ["xmp", "XMP"] {
            let p = photo.with_file_name(format!("{base}.{ext}"));
            if p.is_file() {
                return Some((p, full));
            }
        }
    }
    None
}

/// Copy a sidecar next to the copied photo, named to match it (so a photo
/// copied as `name-2.jpg` gets `name-2.jpg.xmp`). If that name is taken
/// the sidecar is skipped: renaming it would break the pair.
pub fn copy_sidecar(sidecar: &Path, full_form: bool, photo_copy: &Path) -> io::Result<bool> {
    let ext = sidecar.extension().unwrap_or_default().to_string_lossy();
    let base = if full_form {
        photo_copy.file_name()
    } else {
        photo_copy.file_stem()
    };
    let Some(base) = base else { return Ok(false) };
    let dest = photo_copy.with_file_name(format!("{}.{ext}", base.to_string_lossy()));
    claim_and_copy(sidecar, &dest)
}

// ---------------------------------------------------------------------------
// The running export, which the GUI follows.

/// One export: what is to be copied, and the counts so far.
pub struct Job {
    pub dest: PathBuf,
    pub total: usize,
    pub done: AtomicUsize,
    pub copied: AtomicUsize,
    pub renamed: AtomicUsize,
    pub skipped: AtomicUsize,
    pub sidecars: AtomicUsize,
    pub bytes: AtomicU64,
    pub errors: Mutex<Vec<String>>,
    pub cancel: AtomicBool,
    pub finished: AtomicBool,
}

/// The job as the GUI sees it.
#[derive(Serialize)]
pub struct Progress {
    pub dest: String,
    pub total: usize,
    pub done: usize,
    pub copied: usize,
    pub renamed: usize,
    pub skipped: usize,
    pub sidecars: usize,
    pub bytes: u64,
    /// The first few failures, "name: reason".
    pub errors: Vec<String>,
    pub failed: usize,
    pub cancelled: bool,
    pub finished: bool,
}

/// Failures listed in the progress; the rest are only counted.
const ERRORS_SHOWN: usize = 20;

impl Job {
    pub fn new(dest: PathBuf, total: usize) -> Job {
        Job {
            dest,
            total,
            done: AtomicUsize::new(0),
            copied: AtomicUsize::new(0),
            renamed: AtomicUsize::new(0),
            skipped: AtomicUsize::new(0),
            sidecars: AtomicUsize::new(0),
            bytes: AtomicU64::new(0),
            errors: Mutex::new(Vec::new()),
            cancel: AtomicBool::new(false),
            finished: AtomicBool::new(false),
        }
    }

    pub fn progress(&self) -> Progress {
        let errors = self.errors.hold();
        Progress {
            dest: self.dest.to_string_lossy().into_owned(),
            total: self.total,
            done: self.done.load(Ordering::Relaxed),
            copied: self.copied.load(Ordering::Relaxed),
            renamed: self.renamed.load(Ordering::Relaxed),
            skipped: self.skipped.load(Ordering::Relaxed),
            sidecars: self.sidecars.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            errors: errors.iter().take(ERRORS_SHOWN).cloned().collect(),
            failed: errors.len(),
            cancelled: self.cancel.load(Ordering::Relaxed),
            finished: self.finished.load(Ordering::Relaxed),
        }
    }

    /// Copy `photos` (library paths, `None` for a photo gone missing, with
    /// its name), one at a time, until done or cancelled.
    pub fn run(&self, photos: Vec<(String, Option<PathBuf>)>, sidecars: bool) {
        // Over on any way out, or no other export could ever start.
        let _over = Finally(|| self.finished.store(true, Ordering::Relaxed));
        let started = std::time::Instant::now();
        for (name, src) in photos {
            if self.cancel.load(Ordering::Relaxed) {
                break;
            }
            let result = match &src {
                None => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "missing from the library",
                )),
                Some(src) => copy_photo(src, &self.dest, &name),
            };
            match result {
                Ok(outcome) => {
                    let counter = match &outcome {
                        Outcome::Copied(_) => &self.copied,
                        Outcome::Renamed(_) => &self.renamed,
                        Outcome::Skipped(_) => &self.skipped,
                    };
                    counter.fetch_add(1, Ordering::Relaxed);
                    if !matches!(outcome, Outcome::Skipped(_))
                        && let Ok(m) = fs::metadata(outcome.path())
                    {
                        self.bytes.fetch_add(m.len(), Ordering::Relaxed);
                    }
                    if sidecars
                        && let Some(src) = &src
                        && let Some((xmp, full)) = find_sidecar(src)
                    {
                        match copy_sidecar(&xmp, full, outcome.path()) {
                            Ok(true) => {
                                self.sidecars.fetch_add(1, Ordering::Relaxed);
                            }
                            Ok(false) => {}
                            Err(e) => self.fail(&xmp.to_string_lossy(), &e),
                        }
                    }
                }
                Err(e) => self.fail(&name, &e),
            }
            self.done.fetch_add(1, Ordering::Relaxed);
        }
        tracing::info!(
            photos = self.done.load(Ordering::Relaxed),
            bytes = self.bytes.load(Ordering::Relaxed),
            failed = self.errors.hold().len(),
            cancelled = self.cancel.load(Ordering::Relaxed),
            ms = started.elapsed().as_millis() as u64,
            "exported to {}",
            self.dest.display()
        );
    }

    fn fail(&self, what: &str, e: &io::Error) {
        let name = what.rsplit('/').next().unwrap_or(what);
        tracing::warn!("could not export {name}: {e}");
        self.errors.hold().push(format!("{name}: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("photorx-export-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("lib")).unwrap();
        fs::create_dir_all(d.join("out")).unwrap();
        d
    }

    #[test]
    fn never_overwrites() {
        let d = scratch("names");
        let (lib, out) = (d.join("lib"), d.join("out"));
        fs::write(lib.join("a.jpg"), b"photo a").unwrap();

        let first = copy_photo(&lib.join("a.jpg"), &out, "a.jpg").unwrap();
        assert_eq!(first, Outcome::Copied(out.join("a.jpg")));
        // Again: the same file is there, so nothing happens.
        let again = copy_photo(&lib.join("a.jpg"), &out, "a.jpg").unwrap();
        assert_eq!(again, Outcome::Skipped(out.join("a.jpg")));

        // A different file under that name stays as it was; ours is a-2.
        fs::write(out.join("b.jpg"), b"someone else's").unwrap();
        fs::write(lib.join("b.jpg"), b"photo b").unwrap();
        let other = copy_photo(&lib.join("b.jpg"), &out, "b.jpg").unwrap();
        assert_eq!(other, Outcome::Renamed(out.join("b-2.jpg")));
        assert_eq!(fs::read(out.join("b.jpg")).unwrap(), b"someone else's");
        assert_eq!(fs::read(out.join("b-2.jpg")).unwrap(), b"photo b");
        // And a rerun finds b-2 already there.
        let rerun = copy_photo(&lib.join("b.jpg"), &out, "b.jpg").unwrap();
        assert_eq!(rerun, Outcome::Skipped(out.join("b-2.jpg")));

        assert_eq!(numbered("DSCF0042.RAF", 3), "DSCF0042-3.RAF");
        assert_eq!(numbered("noext", 2), "noext-2");
        assert_eq!(numbered(".hidden", 2), ".hidden-2");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn keeps_the_modification_time() {
        let d = scratch("mtime");
        let src = d.join("lib/a.jpg");
        fs::write(&src, b"x").unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        File::options()
            .write(true)
            .open(&src)
            .unwrap()
            .set_modified(old)
            .unwrap();
        copy_photo(&src, &d.join("out"), "a.jpg").unwrap();
        assert_eq!(
            fs::metadata(d.join("out/a.jpg"))
                .unwrap()
                .modified()
                .unwrap(),
            old
        );
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn sidecars_follow_the_photo() {
        let d = scratch("xmp");
        let (lib, out) = (d.join("lib"), d.join("out"));
        fs::write(lib.join("a.RAF"), b"raw").unwrap();
        fs::write(lib.join("a.RAF.xmp"), b"<xmp/>").unwrap();
        fs::write(lib.join("b.jpg"), b"jpeg").unwrap();
        fs::write(lib.join("b.xmp"), b"<xmp/>").unwrap();
        fs::write(lib.join("c.jpg"), b"none").unwrap();

        let (x, full) = find_sidecar(&lib.join("a.RAF")).unwrap();
        assert!(full);
        // The photo went in as a-2.RAF, so the sidecar is a-2.RAF.xmp.
        assert!(copy_sidecar(&x, full, &out.join("a-2.RAF")).unwrap());
        assert!(out.join("a-2.RAF.xmp").is_file());
        // Never over an existing one.
        assert!(!copy_sidecar(&x, full, &out.join("a-2.RAF")).unwrap());

        let (x, full) = find_sidecar(&lib.join("b.jpg")).unwrap();
        assert!(!full);
        assert!(copy_sidecar(&x, full, &out.join("b.jpg")).unwrap());
        assert!(out.join("b.xmp").is_file());

        assert!(find_sidecar(&lib.join("c.jpg")).is_none());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_job_counts_and_reports() {
        let d = scratch("job");
        let (lib, out) = (d.join("lib"), d.join("out"));
        fs::write(lib.join("a.jpg"), b"aaaa").unwrap();
        fs::write(lib.join("b.jpg"), b"bb").unwrap();
        fs::write(out.join("b.jpg"), b"bb").unwrap(); // already exported
        let job = Job::new(out.clone(), 3);
        job.run(
            vec![
                ("a.jpg".into(), Some(lib.join("a.jpg"))),
                ("b.jpg".into(), Some(lib.join("b.jpg"))),
                ("gone.jpg".into(), None),
            ],
            true,
        );
        let p = job.progress();
        assert!(p.finished && !p.cancelled);
        assert_eq!((p.done, p.copied, p.skipped, p.failed), (3, 1, 1, 1));
        assert_eq!(p.bytes, 4);
        assert!(p.errors[0].starts_with("gone.jpg: "));
        fs::remove_dir_all(&d).unwrap();
    }
}
