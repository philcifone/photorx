//! Import: copy photos from a camera's card into the library (SPEC 2, the
//! exception to "the library's files are never changed").
//!
//! The card is only read. photoRx may ask the desktop's disk service
//! (UDisks) to mount it, read-only, and to unmount it again (Eject).
//!
//! In the library, Import only adds files. Each is written under a hidden
//! name of photoRx's own (`.photorx-import-*`), read back and compared, and
//! only then given its real name, in one step that fails if the name is
//! taken. So a photo that can be seen is a whole photo, whatever happened,
//! and nothing that was there is ever replaced. The scanner finds the new
//! files as it finds any others: Import tells the index nothing.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::sound::{Finally, Hold};

/// The start of a copy's name until it is checked. Hidden, so the scanner
/// never lists one.
const HIDDEN: &str = ".photorx-import-";
/// Left free on the library's disk, whatever is asked for.
const SPARE: u64 = 1 << 30;

// ---------------------------------------------------------------------------
// Finding a card.

/// A drive that may be a camera's card.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// Its short device name ("sde1"), which the page asks for it by.
    pub id: String,
    pub device: PathBuf,
    pub label: Option<String>,
    pub size: u64,
    /// Where it is mounted, if it is.
    pub mount: Option<PathBuf>,
}

/// The removable drives with a camera's file system, from `lsblk`'s JSON.
/// Hard disks in USB cases do not call themselves removable, and are left
/// out; so is anything that is not FAT or exFAT, which every camera writes.
fn drives_in(json: &str) -> Vec<Drive> {
    fn walk(v: &serde_json::Value, out: &mut Vec<Drive>) {
        let text = |k: &str| v[k].as_str().filter(|s| !s.is_empty());
        let on = |k: &str| v[k].as_bool() == Some(true);
        if let (Some(id), Some(device)) = (text("name"), text("path"))
            // A laptop's own card slot says hotplug, not removable.
            && (on("rm") || (on("hotplug") && id.starts_with("mmcblk")))
            && matches!(text("fstype"), Some("vfat" | "exfat"))
        {
            out.push(Drive {
                id: id.to_owned(),
                device: device.into(),
                label: text("label").map(str::to_owned),
                size: v["size"].as_u64().unwrap_or(0),
                mount: v["mountpoints"]
                    .as_array()
                    .and_then(|m| m.iter().find_map(|p| p.as_str()))
                    .map(PathBuf::from),
            });
        }
        for c in v["children"].as_array().into_iter().flatten() {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
        for d in v["blockdevices"].as_array().into_iter().flatten() {
            walk(d, &mut out);
        }
    }
    out
}

/// The cards in this computer: mounted ones with a camera's DCIM folder,
/// and, where photoRx can mount them, ones that are not mounted yet.
#[cfg(target_os = "linux")]
pub fn drives() -> Vec<Drive> {
    let Ok(out) = Command::new("lsblk")
        .args(["-J", "-b", "-o"])
        .arg("NAME,PATH,RM,HOTPLUG,FSTYPE,LABEL,SIZE,MOUNTPOINTS")
        .output()
    else {
        return Vec::new();
    };
    let mut found = drives_in(&String::from_utf8_lossy(&out.stdout));
    let can_mount = Path::new("/usr/bin/udisksctl").exists();
    found.retain(|d| match &d.mount {
        Some(m) => m.join("DCIM").is_dir(),
        None => can_mount,
    });
    found
}

/// A Mac mounts every card by itself, under /Volumes.
#[cfg(not(target_os = "linux"))]
pub fn drives() -> Vec<Drive> {
    fs::read_dir("/Volumes")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("DCIM").is_dir())
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Drive {
                id: name.clone(),
                device: e.path(),
                label: Some(name),
                size: 0,
                mount: Some(e.path()),
            }
        })
        .collect()
}

fn disk_service(what: &[&str], device: &Path) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let out = Command::new("udisksctl")
        .args(what)
        .arg("--no-user-interaction")
        .arg("-b")
        .arg(device)
        .output();
    #[cfg(not(target_os = "linux"))]
    let out = Command::new("diskutil").args(what).arg(device).output();
    match out {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_owned()),
        Err(e) => Err(e.to_string()),
    }
}

/// Where the card is mounted, mounting it read-only if it is not yet.
pub fn mounted(drive: &Drive) -> Result<PathBuf, String> {
    if let Some(m) = &drive.mount {
        return Ok(m.clone());
    }
    disk_service(&["mount", "-o", "ro"], &drive.device)
        .map_err(|e| format!("could not open the card: {e}"))?;
    if let Some(m) = drives()
        .into_iter()
        .find(|d| d.id == drive.id)
        .and_then(|d| d.mount)
    {
        return Ok(m);
    }
    // Mounted, but `drives` leaves it out: no DCIM. As it was, then.
    let _ = eject(&drive.device);
    Err("no camera photos on it: there is no DCIM folder".into())
}

/// Unmount a card, so that it can be taken out.
pub fn eject(device: &Path) -> Result<(), String> {
    disk_service(&["unmount"], device)
}

// ---------------------------------------------------------------------------
// What is on it.

/// Whether the library has a photo of the card's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Known {
    New,
    /// In the library now, wherever it is and whatever it is called.
    Here,
    /// Was in the library once, and has gone.
    Before,
}

/// One photo or video on the card.
#[derive(Debug, Clone, Serialize)]
pub struct Shot {
    /// Its path on the card.
    pub path: String,
    pub name: String,
    pub size: u64,
    /// None for a video, which photoRx copies but does not show.
    pub kind: Option<&'static str>,
    /// When it was taken, "2026-12-26 18:04:11".
    pub taken: String,
    pub known: Known,
}

/// The library's photos by size: each one's file, its fingerprint if it has
/// been worked out, and whether it is there now.
pub type BySize = HashMap<u64, Vec<(PathBuf, Option<Vec<u8>>, bool)>>;

fn video(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| {
        ["mov", "mp4", "m4v", "avi", "mts", "m2ts"].contains(&e.to_ascii_lowercase().as_str())
    })
}

/// The date and time, UTC, of seconds since 1970, as `Shot::taken` has it.
fn clock(secs: i64) -> String {
    let (days, s) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (
        doy - (153 * mp + 2) / 5 + 1,
        if mp < 10 { mp + 3 } else { mp - 9 },
    );
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// A card opened: what is on it, filled in as it is read.
pub struct Card {
    pub drive: Drive,
    pub root: PathBuf,
    pub shots: Mutex<Vec<Shot>>,
    /// Files found, before any was looked into.
    pub total: AtomicUsize,
    pub read: AtomicBool,
    /// The fingerprints made so far, by path: what is on a card does not
    /// change, and reading it is slow.
    prints: Mutex<HashMap<String, Vec<u8>>>,
}

impl Card {
    pub fn new(drive: Drive, root: PathBuf) -> Card {
        Card {
            drive,
            root,
            shots: Mutex::new(Vec::new()),
            total: AtomicUsize::new(0),
            read: AtomicBool::new(false),
            prints: Mutex::default(),
        }
    }

    /// Read the card: every photo and video in its DCIM folder, and which
    /// ones the library has.
    pub fn look(&self, library: &BySize) {
        let _done = Finally(|| self.read.store(true, Ordering::Relaxed));
        let mut files = Vec::new();
        list(&self.root, "DCIM", 0, &mut files);
        self.total.store(files.len(), Ordering::Relaxed);
        let next = AtomicUsize::new(0);
        // A few at once: a card answers small reads slowly.
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if let Some(shot) = self.shot(path, library) {
                            self.shots.hold().push(shot);
                        }
                    }
                });
            }
        });
        self.shots
            .hold()
            .sort_by(|a, b| (&a.taken, &a.path).cmp(&(&b.taken, &b.path)));
    }

    /// The card again, compared with the library as it is now: what is on it
    /// was read already, and cannot have changed.
    pub fn again(&self, library: &BySize) -> Card {
        let mut shots = self.shots.hold().clone();
        for s in &mut shots {
            s.known = known(|| self.print(&s.path), s.size, library);
        }
        Card {
            drive: self.drive.clone(),
            root: self.root.clone(),
            total: AtomicUsize::new(shots.len()),
            shots: Mutex::new(shots),
            read: AtomicBool::new(true),
            prints: Mutex::new(self.prints.hold().clone()),
        }
    }

    fn print(&self, path: &str) -> Option<Vec<u8>> {
        if let Some(p) = self.prints.hold().get(path) {
            return Some(p.clone());
        }
        let print = crate::media::fingerprint(&self.root.join(path))
            .ok()?
            .to_vec();
        self.prints.hold().insert(path.to_owned(), print.clone());
        Some(print)
    }

    /// An import is over: all it was given but what is left is in the library.
    pub fn copied(&self, given: &[(String, u64)], left: &[(String, u64)]) {
        let left: HashSet<_> = left.iter().map(|f| &f.0).collect();
        let done: HashSet<_> = given
            .iter()
            .map(|f| &f.0)
            .filter(|p| !left.contains(p))
            .collect();
        for s in self.shots.hold().iter_mut() {
            if done.contains(&s.path) {
                s.known = Known::Here;
            }
        }
    }

    fn shot(&self, path: &str, library: &BySize) -> Option<Shot> {
        let abs = self.root.join(path);
        let m = fs::metadata(&abs).ok()?;
        let name = path.rsplit('/').next()?.to_owned();
        let kind = crate::scan::kind_of(&name);
        let taken = kind
            .and_then(|k| crate::meta::read(&abs, k).taken_at)
            .unwrap_or_else(|| {
                let t = m.modified().ok();
                let t = t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
                clock(t.map_or(0, |d| d.as_secs() as i64))
            });
        Some(Shot {
            known: known(|| self.print(path), m.len(), library),
            path: path.to_owned(),
            name,
            size: m.len(),
            kind,
            taken,
        })
    }

    /// The file on the card the page calls `path`, if it was listed: nothing
    /// else on the drive can be asked for.
    pub fn find(&self, path: &str) -> Option<Shot> {
        self.shots.hold().iter().find(|s| s.path == path).cloned()
    }
}

/// The photos and videos under `rel`. Links and hidden files are passed by.
fn list(root: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(dir) = fs::read_dir(root.join(rel)) else {
        return;
    };
    for e in dir.flatten() {
        let (Ok(t), Ok(name)) = (e.file_type(), e.file_name().into_string()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let path = format!("{rel}/{name}");
        if t.is_dir() && depth < 4 {
            list(root, &path, depth + 1, out);
        } else if t.is_file() && (crate::scan::kind_of(&name).is_some() || video(&name)) {
            out.push(path);
        }
    }
}

/// The test that follows a moved file: its size first, then its fingerprint,
/// worked out only when a size matches.
fn known(print: impl FnOnce() -> Option<Vec<u8>>, size: u64, library: &BySize) -> Known {
    let Some(same) = library.get(&size) else {
        return Known::New;
    };
    let Some(print) = print() else {
        return Known::New;
    };
    let mut before = false;
    for (path, theirs, there) in same {
        let equal = match theirs {
            Some(t) => t[..] == print[..],
            None => *there && crate::media::fingerprint(path).is_ok_and(|t| t[..] == print[..]),
        };
        if equal && *there {
            return Known::Here;
        }
        before |= equal;
    }
    if before { Known::Before } else { Known::New }
}

// ---------------------------------------------------------------------------
// Copying.

/// Why an import stopped before its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stopped {
    /// By the user.
    Asked,
    /// The card is gone.
    Card,
    /// No room left in the library.
    Full,
}

/// Why one file was not copied.
#[derive(Debug)]
enum Failed {
    Stop(Stopped),
    File(String),
}

/// Open for reading without marking the file as read: on a card that is
/// mounted for writing, even that would be a change to it.
fn open_quietly(path: &Path) -> io::Result<File> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let quiet = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOATIME)
            .open(path);
        // Only a file's owner may ask for that.
        if let Ok(f) = quiet {
            return Ok(f);
        }
    }
    File::open(path)
}

fn hash_of(mut f: File) -> io::Result<blake3::Hash> {
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0; 1 << 20];
    loop {
        match f.read(&mut buf)? {
            0 => return Ok(h.finalize()),
            n => h.update(&buf[..n]),
        };
    }
}

/// Ask for the file to be read from the disk next time, not from memory.
/// Only a request: ZFS keeps its own cache and does not promise it.
fn forget(f: &File) {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: a plain call on a descriptor that is open for its length.
        unsafe { libc::posix_fadvise(f.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    }
    #[cfg(not(target_os = "linux"))]
    let _ = f;
}

/// Give a finished copy its real name, only if nothing has it. False when
/// the name is taken.
fn name_it(from: &Path, to: &Path) -> io::Result<bool> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
        let (a, b) = (c(from)?, c(to)?);
        // SAFETY: two strings that end in a zero byte and outlive the call.
        let r = unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                a.as_ptr(),
                libc::AT_FDCWD,
                b.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        if r == 0 {
            return Ok(true);
        }
        let e = io::Error::last_os_error();
        if e.kind() == io::ErrorKind::AlreadyExists {
            return Ok(false);
        }
        // A file system without it (NFS): a link, which also never replaces.
    }
    match fs::hard_link(from, to) {
        Ok(()) => {
            fs::remove_file(from)?;
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// A name's first part and the rest: "DSCF0042" and ".RAF" (or ".RAF.xmp"),
/// so that a photo, its JPEG and its sidecar can be numbered together.
fn split(name: &str) -> (&str, &str) {
    match name.find('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    }
}

/// `DSCF0042.RAF`, then `DSCF0042-2.RAF`, `DSCF0042-3.RAF`.
fn numbered(name: &str, n: u32) -> String {
    let (stem, rest) = split(name);
    if n == 1 {
        name.to_owned()
    } else {
        format!("{stem}-{n}{rest}")
    }
}

/// Room left on the disk that holds `dir`, for this user.
pub fn room(dir: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs fills the struct, which is only read when it says so.
    unsafe {
        let mut s: libc::statvfs = std::mem::zeroed();
        (libc::statvfs(c.as_ptr(), &mut s) == 0).then(|| s.f_bavail * s.f_frsize)
    }
}

/// Whether `bytes` fit with something to spare; if not, how much is missing.
pub fn fits(dir: &Path, bytes: u64) -> Result<(), u64> {
    match room(dir) {
        Some(free) if free < bytes + SPARE => Err(bytes + SPARE - free),
        _ => Ok(()),
    }
}

/// One of an import's folders.
#[derive(Clone)]
pub struct Place {
    /// In full, and as the library calls it.
    pub dest: PathBuf,
    pub folder: String,
    /// The files that go there, as paths on the card.
    pub files: HashSet<String>,
}

/// One import. Only one runs at a time, on the server: a page can close and
/// come back to it, and any device can see it.
pub struct Job {
    /// The new photos' folders: one, or one for each month.
    pub places: Vec<Place>,
    pub card_size: u64,
    pub total: usize,
    pub total_bytes: u64,
    pub copied: AtomicUsize,
    /// Already in the folder, byte for byte.
    pub skipped: AtomicUsize,
    pub bytes: AtomicU64,
    pub current: Mutex<String>,
    pub errors: Mutex<Vec<(String, String)>>,
    /// In the library, whole and named, and not in its index yet: their
    /// paths there.
    pub landed: Mutex<Vec<String>>,
    /// Not copied yet: (path on the card, size).
    pub left: Mutex<Vec<(String, u64)>>,
    pub stopped: Mutex<Option<Stopped>>,
    pub cancel: AtomicBool,
    pub finished: AtomicBool,
}

/// The job as the page sees it.
#[derive(Serialize)]
pub struct Progress {
    pub folders: Vec<String>,
    pub total: usize,
    pub total_bytes: u64,
    pub copied: usize,
    pub skipped: usize,
    pub bytes: u64,
    pub current: String,
    pub left: usize,
    /// (name, why) of files that could not be copied.
    pub errors: Vec<(String, String)>,
    pub stopped: Option<Stopped>,
    pub finished: bool,
}

impl Job {
    pub fn new(places: Vec<Place>, card_size: u64, files: Vec<(String, u64)>) -> Job {
        Job {
            places,
            card_size,
            total: files.len(),
            total_bytes: files.iter().map(|f| f.1).sum(),
            copied: AtomicUsize::new(0),
            skipped: AtomicUsize::new(0),
            bytes: AtomicU64::new(0),
            current: Mutex::default(),
            errors: Mutex::default(),
            landed: Mutex::default(),
            left: Mutex::new(files),
            stopped: Mutex::new(None),
            cancel: AtomicBool::new(false),
            finished: AtomicBool::new(false),
        }
    }

    /// The same import, for what this one did not get to.
    pub fn again(&self) -> Job {
        let mut j = Job::new(
            self.places.clone(),
            self.card_size,
            self.left.hold().clone(),
        );
        j.total = self.total;
        j.total_bytes = self.total_bytes;
        for (new, old) in [(&j.copied, &self.copied), (&j.skipped, &self.skipped)] {
            new.store(old.load(Ordering::Relaxed), Ordering::Relaxed);
        }
        j.bytes
            .store(self.bytes.load(Ordering::Relaxed), Ordering::Relaxed);
        j
    }

    pub fn progress(&self) -> Progress {
        Progress {
            folders: self.places.iter().map(|p| p.folder.clone()).collect(),
            total: self.total,
            total_bytes: self.total_bytes,
            copied: self.copied.load(Ordering::Relaxed),
            skipped: self.skipped.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            current: self.current.hold().clone(),
            left: self.left.hold().len(),
            errors: self.errors.hold().clone(),
            stopped: *self.stopped.hold(),
            finished: self.finished.load(Ordering::Relaxed),
        }
    }

    /// Copy what is left from the card at `root`, until done or stopped. The
    /// caller sets `finished`, whatever happens here.
    pub fn run(&self, root: &Path) {
        let started = std::time::Instant::now();
        for p in &self.places {
            sweep(&p.dest);
        }
        let mut left = self.left.hold().clone();
        let mut failed = Vec::new();
        // One shot's files together: a RAF, its JPEG and their sidecars.
        while let Some(first) = left.first().cloned() {
            let key = |p: &str| {
                let (dir, name) = p.rsplit_once('/').unwrap_or(("", p));
                (dir.to_owned(), split(name).0.to_owned())
            };
            let this = key(&first.0);
            let (group, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|f| key(&f.0) == this);
            left = rest;
            match self.shot(root, &group) {
                Ok(()) => {}
                Err(Failed::Stop(why)) => {
                    *self.stopped.hold() = Some(why);
                    let mut all = group;
                    all.extend(left);
                    left = all;
                    break;
                }
                Err(Failed::File(why)) => {
                    let name = first.0.rsplit('/').next().unwrap_or(&first.0);
                    tracing::warn!("could not import {name}: {why}");
                    self.errors.hold().push((name.to_owned(), why));
                    failed.extend(group);
                }
            }
            *self.left.hold() = failed.iter().chain(&left).cloned().collect();
        }
        *self.left.hold() = failed.into_iter().chain(left).collect();
        tracing::info!(
            copied = self.copied.load(Ordering::Relaxed),
            bytes = self.bytes.load(Ordering::Relaxed),
            failed = self.errors.hold().len(),
            stopped = ?*self.stopped.hold(),
            ms = started.elapsed().as_millis() as u64,
            "imported to {}",
            self.places
                .iter()
                .map(|p| p.folder.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// Copy one shot's files, all of them checked before any is named, then
    /// name them with one number.
    fn shot(&self, root: &Path, group: &[(String, u64)]) -> Result<(), Failed> {
        // Together in one folder, the first file's.
        let place = |p: &&Place| group.first().is_some_and(|f| p.files.contains(&f.0));
        let Some(place) = self.places.iter().find(place) else {
            return Err(Failed::File("it has no folder to go to".into()));
        };
        let mut made = Vec::new();
        let result = self.shot_into(root, place, group, &mut made);
        // What was not named goes: only our own hidden files, never shown.
        for (tmp, ..) in &made {
            let _ = fs::remove_file(tmp);
        }
        result
    }

    fn shot_into(
        &self,
        root: &Path,
        place: &Place,
        group: &[(String, u64)],
        made: &mut Vec<(PathBuf, String, blake3::Hash, u64)>,
    ) -> Result<(), Failed> {
        let dest = &place.dest;
        let landed = |name: String| self.landed.hold().push(format!("{}/{name}", place.folder));
        for (path, size) in group {
            let src = root.join(path);
            let name = path.rsplit('/').next().unwrap_or(path).to_owned();
            *self.current.hold() = name.clone();
            let tmp = dest.join(format!("{HIDDEN}{}-{}", std::process::id(), made.len()));
            // A copy that does not match gets one more try.
            let mut hash = self.checked(root, &src, &tmp)?;
            if hash.is_none() {
                hash = self.checked(root, &src, &tmp)?;
            }
            let Some(hash) = hash else {
                let _ = fs::remove_file(&tmp);
                return Err(Failed::File(
                    "it came off the card differently each time".into(),
                ));
            };
            made.push((tmp, name, hash, *size));
        }
        // Sidecars, which the card's list does not show.
        for (path, _) in group {
            for xmp in sidecars(&root.join(path)) {
                let name = xmp.file_name().unwrap_or_default().to_string_lossy();
                if made.iter().any(|m| m.1 == name) {
                    continue;
                }
                let tmp = dest.join(format!("{HIDDEN}{}-{}", std::process::id(), made.len()));
                if let Some(hash) = self.checked(root, &xmp, &tmp)? {
                    made.push((tmp, name.into_owned(), hash, 0));
                }
            }
        }
        'number: for n in 1..=9_999 {
            // Free for every file of the shot, or taken by that very file.
            let mut same = Vec::new();
            for (_, name, hash, _) in made.iter() {
                let to = dest.join(numbered(name, n));
                match fs::symlink_metadata(&to) {
                    Err(_) => same.push(false),
                    Ok(m)
                        if m.is_file() && File::open(&to).and_then(hash_of).ok() == Some(*hash) =>
                    {
                        same.push(true);
                    }
                    Ok(_) => continue 'number,
                }
            }
            for ((tmp, name, _, size), same) in made.iter().zip(same) {
                if same {
                    if *size > 0 {
                        self.skipped.fetch_add(1, Ordering::Relaxed);
                    }
                    landed(numbered(name, n));
                    continue;
                }
                // Taken since we looked, by another program: the next free
                // number, for this one alone.
                let mut k = n;
                while !name_it(tmp, &dest.join(numbered(name, k))).map_err(full_or)? {
                    k += 1;
                }
                if *size > 0 {
                    self.copied.fetch_add(1, Ordering::Relaxed);
                }
                landed(numbered(name, k));
            }
            return Ok(());
        }
        Err(Failed::File("no free name for it".into()))
    }

    /// Copy `src` to `tmp`, then read the copy back. None when the two
    /// differ.
    fn checked(&self, root: &Path, src: &Path, tmp: &Path) -> Result<Option<blake3::Hash>, Failed> {
        // A read that fails: is it this file, or has the card gone?
        let from_card = |e: io::Error| {
            if fs::read_dir(root.join("DCIM")).is_ok_and(|mut d| d.next().is_some()) {
                Failed::File(format!("the card could not be read: {e}"))
            } else {
                Failed::Stop(Stopped::Card)
            }
        };
        let was = self.bytes.load(Ordering::Relaxed);
        let result = (|| {
            let mut from = open_quietly(src).map_err(from_card)?;
            let modified = from.metadata().and_then(|m| m.modified());
            let _ = fs::remove_file(tmp); // our own, from a first try
            let mut to = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(tmp)
                .map_err(full_or)?;
            let mut h = blake3::Hasher::new();
            let mut buf = vec![0; 1 << 20];
            loop {
                if self.cancel.load(Ordering::Relaxed) {
                    return Err(Failed::Stop(Stopped::Asked));
                }
                let n = from.read(&mut buf).map_err(from_card)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
                to.write_all(&buf[..n]).map_err(full_or)?;
                self.bytes.fetch_add(n as u64, Ordering::Relaxed);
            }
            if let Ok(t) = modified {
                to.set_modified(t).map_err(full_or)?;
            }
            to.sync_all().map_err(full_or)?;
            forget(&to);
            drop(to);
            let hash = h.finalize();
            let back = File::open(tmp).and_then(hash_of).map_err(full_or)?;
            Ok((back == hash).then_some(hash))
        })();
        if !matches!(result, Ok(Some(_))) {
            self.bytes.store(was, Ordering::Relaxed);
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

/// A failure on the library's side.
fn full_or(e: io::Error) -> Failed {
    match e.raw_os_error() {
        Some(libc::ENOSPC | libc::EDQUOT) => Failed::Stop(Stopped::Full),
        _ => Failed::File(format!("the copy could not be written: {e}")),
    }
}

/// `DSCF0042.RAF.xmp` and `DSCF0042.xmp` beside a photo.
fn sidecars(photo: &Path) -> Vec<PathBuf> {
    let name = photo.file_name().and_then(OsStr::to_str).unwrap_or("");
    let stem = photo.file_stem().and_then(OsStr::to_str).unwrap_or("");
    let mut seen = HashSet::new();
    [name, stem]
        .iter()
        .flat_map(|b| ["xmp", "XMP"].map(|e| photo.with_file_name(format!("{b}.{e}"))))
        .filter(|p| p.is_file())
        // On a card, .xmp and .XMP are the same file.
        .filter(|p| seen.insert(p.to_string_lossy().to_lowercase()))
        .collect()
}

/// Copies a crash left half made, a day old or more (another photoRx may be
/// at work on a newer one). Only our own hidden names.
fn sweep(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = e
            .metadata()
            .ok()
            .filter(|m| m.is_file())
            // Its change time, as its modified time is the photo's.
            .map(|m| std::os::unix::fs::MetadataExt::ctime(&m))
            .is_some_and(|t| t < crate::scan::now_ms() / 1000 - 86_400);
        if old && e.file_name().to_string_lossy().starts_with(HIDDEN) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Thumbnails read from a card at a time. A card answers one thing at a time:
/// more would only wait, and hold up a copy.
pub const LOOKS: u32 = 3;

/// The server's part: the cards opened, and the running or last import.
pub struct Desk {
    /// A thumbnail takes one, or all of them while an import copies (so one
    /// at a time); Eject takes them all, to wait for the last read.
    pub looks: Arc<tokio::sync::Semaphore>,
    pub cards: Mutex<HashMap<String, Arc<Card>>>,
    /// Unmounted by Eject, and still in the reader.
    pub ejected: Mutex<HashSet<String>>,
    pub job: Mutex<Option<Arc<Job>>>,
}

impl Default for Desk {
    fn default() -> Self {
        Desk {
            looks: Arc::new(tokio::sync::Semaphore::new(LOOKS as usize)),
            cards: Mutex::default(),
            ejected: Mutex::default(),
            job: Mutex::default(),
        }
    }
}

impl Desk {
    /// Whether an import is copying into this folder, or into the one this
    /// is in (a path in the library).
    pub fn copying_into(&self, rel: &str) -> bool {
        self.busy()
            && self.job.hold().as_ref().is_some_and(|j| {
                j.places.iter().any(|p| {
                    rel.strip_prefix(&p.folder)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                })
            })
    }

    pub fn busy(&self) -> bool {
        self.job
            .hold()
            .as_ref()
            .is_some_and(|j| !j.finished.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file under `dir`: its bytes and when it was last changed.
    fn all(dir: &Path) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                out.extend(all(&e.path()));
            } else {
                let t = e.metadata().unwrap().modified().unwrap();
                out.push((e.path(), fs::read(e.path()).unwrap(), t));
            }
        }
        out.sort();
        out
    }

    struct Setup {
        _tmp: tempfile::TempDir,
        card: PathBuf,
        dest: PathBuf,
    }

    fn setup(files: &[(&str, &str)]) -> Setup {
        let tmp = tempfile::tempdir().unwrap();
        let (card, dest) = (tmp.path().join("card"), tmp.path().join("lib/shoot"));
        fs::create_dir_all(card.join("DCIM/100_FUJI")).unwrap();
        fs::create_dir_all(&dest).unwrap();
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        for (n, text) in files {
            let p = card.join("DCIM/100_FUJI").join(n);
            fs::write(&p, text).unwrap();
            let f = File::options().write(true).open(&p).unwrap();
            f.set_modified(old).unwrap();
        }
        Setup {
            _tmp: tmp,
            card,
            dest,
        }
    }

    fn place(dest: &Path, files: &[(String, u64)]) -> Place {
        Place {
            dest: dest.to_owned(),
            folder: "shoot".into(),
            files: files.iter().map(|f| f.0.clone()).collect(),
        }
    }

    impl Setup {
        fn job(&self, names: &[&str]) -> Job {
            let files: Vec<(String, u64)> = names
                .iter()
                .map(|n| {
                    let p = format!("DCIM/100_FUJI/{n}");
                    let size = fs::metadata(self.card.join(&p)).map_or(1, |m| m.len());
                    (p, size)
                })
                .collect();
            Job::new(vec![place(&self.dest, &files)], 0, files)
        }

        fn names(&self) -> Vec<String> {
            all(&self.dest)
                .into_iter()
                .map(|f| f.0.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        }
    }

    #[test]
    fn a_pair_keeps_one_number_and_nothing_is_replaced() {
        let s = setup(&[
            ("DSCF1.RAF", "raw one"),
            ("DSCF1.JPG", "jpeg one"),
            ("DSCF1.RAF.xmp", "notes"),
            ("DSCF2.RAF", "raw two"),
        ]);
        // Another camera's DSCF1.JPG is there already.
        fs::write(s.dest.join("DSCF1.JPG"), "someone else's").unwrap();
        let (card, there) = (all(&s.card), all(&s.dest));
        let j = s.job(&["DSCF1.RAF", "DSCF1.JPG", "DSCF2.RAF"]);
        j.run(&s.card);
        let p = j.progress();
        assert!(p.stopped.is_none() && p.errors.is_empty());
        assert_eq!((p.copied, p.skipped, p.left, p.bytes), (3, 0, 0, 27));
        assert_eq!(
            s.names(),
            [
                "DSCF1-2.JPG",
                "DSCF1-2.RAF",
                "DSCF1-2.RAF.xmp",
                "DSCF1.JPG",
                "DSCF2.RAF"
            ]
        );
        assert_eq!(all(&s.card), card, "the card changed");
        assert!(there.iter().all(|f| all(&s.dest).contains(f)));
        let raw = all(&s.dest)
            .into_iter()
            .find(|f| f.0.ends_with("DSCF2.RAF"));
        assert_eq!(raw.unwrap().2, card.last().unwrap().2, "its date");

        // The same again finds everything there, and adds nothing.
        let was = all(&s.dest);
        let j = s.job(&["DSCF1.RAF", "DSCF1.JPG", "DSCF2.RAF"]);
        j.run(&s.card);
        assert_eq!((j.progress().copied, j.progress().skipped), (0, 3));
        assert_eq!(all(&s.dest), was);
    }

    #[test]
    fn stopped_leaves_no_half_copy_and_knows_what_is_left() {
        let s = setup(&[("A.JPG", "aa"), ("B.JPG", "bb")]);
        let j = s.job(&["A.JPG", "B.JPG"]);
        j.cancel.store(true, Ordering::Relaxed);
        j.run(&s.card);
        assert_eq!(j.progress().stopped, Some(Stopped::Asked));
        assert_eq!((j.progress().left, s.names().len()), (2, 0));

        // Carried on, with the card gone, then back.
        let away = s.card.with_file_name("away");
        fs::rename(&s.card, &away).unwrap();
        let j = j.again();
        j.run(&s.card);
        assert_eq!(j.progress().stopped, Some(Stopped::Card));
        assert_eq!((j.progress().left, s.names().len()), (2, 0));
        fs::rename(&away, &s.card).unwrap();
        let j = j.again();
        j.run(&s.card);
        let p = j.progress();
        assert_eq!((p.stopped, p.copied, p.left, p.total), (None, 2, 0, 2));
        assert_eq!(s.names(), ["A.JPG", "B.JPG"]);
    }

    #[test]
    fn months_go_to_folders_of_their_own() {
        let s = setup(&[("A.RAF", "aa"), ("A.JPG", "a"), ("B.JPG", "bb")]);
        let june = s.dest.with_file_name("june");
        fs::create_dir(&june).unwrap();
        let files = s.job(&["A.RAF", "A.JPG", "B.JPG"]).left.hold().clone();
        let places = vec![place(&june, &files[..2]), place(&s.dest, &files[2..])];
        let j = Job::new(places, 0, files);
        j.cancel.store(true, Ordering::Relaxed);
        j.run(&s.card);
        // Carried on, each still goes to its own.
        let j = j.again();
        j.run(&s.card);
        assert_eq!((j.progress().copied, j.progress().left), (3, 0));
        assert_eq!(s.names(), ["B.JPG"]);
        assert_eq!(all(&june).len(), 2);
    }

    #[test]
    fn one_bad_file_does_not_stop_the_rest() {
        let s = setup(&[("A.JPG", "aa"), ("B.JPG", "bb")]);
        let j = s.job(&["GONE.JPG", "B.JPG"]);
        j.run(&s.card);
        let p = j.progress();
        assert_eq!((p.copied, p.left, p.errors.len()), (1, 1, 1));
        assert_eq!(p.errors[0].0, "GONE.JPG");
        assert_eq!(s.names(), ["B.JPG"]);
    }

    #[test]
    fn a_name_is_only_ever_given_once() {
        let s = setup(&[]);
        let (a, b, to) = (s.dest.join("a"), s.dest.join("b"), s.dest.join("to"));
        fs::write(&a, "a").unwrap();
        fs::write(&b, "b").unwrap();
        assert!(name_it(&a, &to).unwrap());
        assert!(!name_it(&b, &to).unwrap());
        assert_eq!((fs::read(&to).unwrap(), b.exists()), (b"a".to_vec(), true));
    }

    #[test]
    fn a_card_is_read_and_compared_with_the_library() {
        let s = setup(&[
            ("NEW.JPG", "new photo"),
            ("HERE.JPG", "in it now"),
            ("GONE.JPG", "was once!"),
            ("CLIP.MOV", "a video"),
            ("NOTES.TXT", "not a photo"),
            (".HIDDEN.JPG", "x"),
        ]);
        let print = |n: &str| {
            let p = s.card.join("DCIM/100_FUJI").join(n);
            crate::media::fingerprint(&p).unwrap().to_vec()
        };
        // All nine bytes: the size alone does not tell them apart. HERE's
        // fingerprint is not worked out yet, so its file is asked.
        let copy = s.dest.join("other-name.jpg");
        fs::write(&copy, "in it now").unwrap();
        let library = HashMap::from([(
            9,
            vec![
                (copy, None, true),
                (PathBuf::from("/gone"), Some(print("GONE.JPG")), false),
            ],
        )]);
        let drive = Drive {
            id: "sde1".into(),
            device: "/dev/sde1".into(),
            label: None,
            size: 0,
            mount: None,
        };
        let c = Card::new(drive, s.card.clone());
        c.look(&library);
        let got: Vec<_> = c
            .shots
            .hold()
            .iter()
            .map(|s| (s.name.clone(), s.known, s.kind))
            .collect();
        assert_eq!(
            got,
            [
                ("CLIP.MOV".into(), Known::New, None),
                ("GONE.JPG".into(), Known::Before, Some("jpeg")),
                ("HERE.JPG".into(), Known::Here, Some("jpeg")),
                ("NEW.JPG".into(), Known::New, Some("jpeg")),
            ]
        );
        assert_eq!(c.shots.hold()[0].taken, "2020-09-13 12:26:40");
        assert!(c.find("DCIM/100_FUJI/NOTES.TXT").is_none());
        // Imported, and then compared again with a library that lost it.
        let new = vec![("DCIM/100_FUJI/NEW.JPG".to_owned(), 9)];
        c.copied(&new, &new);
        assert_eq!(c.find(&new[0].0).unwrap().known, Known::New);
        c.copied(&new, &[]);
        assert_eq!(c.find(&new[0].0).unwrap().known, Known::Here);
        assert_eq!(c.again(&library).find(&new[0].0).unwrap().known, Known::New);
        assert!(c.find("../lib/shoot/other-name.jpg").is_none());
    }

    #[test]
    fn only_a_cameras_drives_are_offered() {
        let json = r#"{"blockdevices":[
          {"name":"sda","path":"/dev/sda","rm":false,"hotplug":true,"fstype":null,"size":7,"mountpoints":[],
           "children":[{"name":"sda1","path":"/dev/sda1","rm":false,"hotplug":true,"fstype":"exfat","label":"disk","size":7,"mountpoints":["/mnt/x"]}]},
          {"name":"sde","path":"/dev/sde","rm":true,"hotplug":true,"fstype":null,"size":64,"mountpoints":[],
           "children":[{"name":"sde1","path":"/dev/sde1","rm":true,"hotplug":true,"fstype":"exfat","label":null,"size":63,"mountpoints":[]}]},
          {"name":"mmcblk0p1","path":"/dev/mmcblk0p1","rm":false,"hotplug":true,"fstype":"vfat","label":"FUJI","size":5,"mountpoints":["/run/media/a/FUJI"]},
          {"name":"sdf1","path":"/dev/sdf1","rm":true,"hotplug":true,"fstype":"ext4","label":null,"size":5,"mountpoints":[null]}]}"#;
        let d = drives_in(json);
        assert_eq!(
            d.iter().map(|d| &d.id[..]).collect::<Vec<_>>(),
            ["sde1", "mmcblk0p1"]
        );
        assert_eq!(d[0].mount, None);
        assert_eq!(d[1].mount.as_deref(), Some(Path::new("/run/media/a/FUJI")));
        assert!(drives_in("not json").is_empty());
    }
}
