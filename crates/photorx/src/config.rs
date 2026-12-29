//! photoRx's config file, `<data>/config.toml` (SPEC 3.3, D-41): which
//! library is chosen, every library photoRx has opened and where its
//! database lives, and the settings that follow the user between devices.
//!
//! ```toml
//! version = 1
//! library = "/home/phil/Pictures"
//! browse = ["/gamehenge/photography"]
//!
//! [settings]
//! auto_advance = true
//!
//! [[libraries]]
//! path = "/home/phil/Pictures"
//! folder = ""
//!
//! [[libraries]]
//! path = "/home/phil/media/iphone"
//! folder = "libraries/2"
//! ```
//!
//! As glitchRx keeps its `config.toml` (its SPEC D-45), except that this
//! one lives in the data folder rather than `~/.config`: a test server
//! with its own `--data` then never touches the real settings, and the
//! data folder stays the one thing to back up or move.
//!
//! Each library has a folder of its own for its database and backups
//! (`folder`, relative to the data folder). The first library's is the
//! data folder itself, so a data folder from 0.2 keeps its `photorx.db`
//! where it is; nothing is moved.
//!
//! A library inside another shares the outer one's database (SPEC 3.6): the
//! same `folder`, and `inside` says where it is below the top of it. Two
//! libraries apart never share one: paths are stored relative to the top
//! folder, so two that both hold `2024/IMG_0001.JPG` would otherwise share
//! that photo's decisions.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::sound::Hold;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const CONFIG_FILE: &str = "config.toml";
/// Bumped when the file's meaning changes; older files are read and
/// brought forward, newer ones refused (SPEC 2: versioned formats).
///
/// 2 (0.20.0): libraries that share a database (`inside`), and removed ones.
pub const VERSION: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    /// The library chosen in Settings. `--root` overrides it for a run,
    /// without changing it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<PathBuf>,
    /// Folders beyond home that the folder browser may open (D-76), in
    /// full: `browse = ["/gamehenge/photography"]`. Set here, by whoever
    /// runs the server, or from the desktop app's own window; never from a
    /// page with only the token.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub browse: Vec<PathBuf>,
    /// Do not offer the drives connected to the computer (drives.rs) in the
    /// folder browser. Set as `browse` is.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hide_drives: bool,
    /// The desktop app's server listens on the network, not only on this
    /// computer (0.15.0, D-83): Settings' Open to other devices, set only
    /// from the app's own window. Read by `photorx serve --desktop`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub open_to_other_devices: bool,
    /// Settings that follow the user (settings.rs), only those changed
    /// from their defaults. Before `libraries`: TOML wants plain tables
    /// before arrays of tables.
    pub settings: toml::Table,
    /// Every library photoRx has opened.
    pub libraries: Vec<Library>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Library {
    /// The library's folder, canonical.
    pub path: PathBuf,
    /// Its database and backups, relative to the data folder ("" for the
    /// data folder itself).
    pub folder: String,
    /// Where it is inside the library whose database that is, with `/`;
    /// empty for a library with a database of its own.
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub inside: String,
    /// Taken off the list; its database is kept, for when it comes back or
    /// for the libraries inside it that share it.
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub removed: bool,
}

impl Library {
    /// The folder the paths in its database start from: its own, or the
    /// outer library's.
    pub fn top(&self) -> PathBuf {
        let up = self.inside.split('/').filter(|p| !p.is_empty()).count();
        self.path
            .ancestors()
            .nth(up)
            .unwrap_or(&self.path)
            .to_path_buf()
    }

    /// Where `path` is inside this library, as `inside` writes it; None if
    /// it is not, or is the library itself.
    pub fn holds(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(&self.path).ok()?;
        // Names that are not text cannot be written in the config, nor
        // found in the index.
        let parts: Option<Vec<&str>> = rel.components().map(|c| c.as_os_str().to_str()).collect();
        Some(parts?.join("/")).filter(|p| !p.is_empty())
    }
}

impl Config {
    /// The registered library at `path`, if any.
    pub fn find(&self, path: &Path) -> Option<&Library> {
        self.libraries.iter().find(|l| l.path == path)
    }

    /// The libraries on the list.
    pub fn listed(&self) -> impl Iterator<Item = &Library> {
        self.libraries.iter().filter(|l| !l.removed)
    }

    /// The library at `path`, registered if it is new, and back on the list
    /// if it had been removed. Inside one that is known, it shares that
    /// one's database, unless the folder is left out of it (`left_out`,
    /// asked with the outer library and where the folder is in it). Else it
    /// gets a database: in the data folder itself for the first, then in
    /// `libraries/2`, `libraries/3` and on, never a folder that is there
    /// already (a merged library's stays, share.rs).
    pub fn register(
        &mut self,
        path: &Path,
        data: &Path,
        left_out: &dyn Fn(&Library, &str) -> bool,
    ) -> Library {
        if let Some(l) = self.libraries.iter_mut().find(|l| l.path == path) {
            l.removed = false;
            return l.clone();
        }
        let outer = self
            .libraries
            .iter()
            .filter(|l| l.inside.is_empty())
            .filter_map(|l| Some((l, l.holds(path)?)))
            .find(|(l, inside)| !left_out(l, inside));
        if let Some((outer, inside)) = outer {
            let new = Library {
                path: path.to_path_buf(),
                folder: outer.folder.clone(),
                inside,
                removed: false,
            };
            self.libraries.push(new.clone());
            return new;
        }
        let folder = if self.libraries.is_empty() {
            String::new()
        } else {
            let next = self
                .libraries
                .iter()
                .filter_map(|l| l.folder.strip_prefix("libraries/")?.parse::<u32>().ok())
                .max()
                .unwrap_or(1)
                + 1;
            (next..)
                .map(|n| format!("libraries/{n}"))
                .find(|f| !data.join(f).exists())
                .expect("numbers do not run out")
        };
        let new = Library {
            path: path.to_path_buf(),
            folder,
            inside: String::new(),
            removed: false,
        };
        self.libraries.push(new.clone());
        new
    }

    /// The libraries that share a database, but for the one at `path`.
    pub fn sharing<'a>(
        &'a self,
        folder: &'a str,
        path: &'a Path,
    ) -> impl Iterator<Item = &'a Library> {
        self.listed()
            .filter(move |l| l.folder == folder && l.path != path)
    }

    /// Take a library off the list. One inside another is only a name, and
    /// goes; one with a database of its own stays known, removed.
    pub fn remove(&mut self, path: &Path) {
        self.libraries
            .retain(|l| l.path != path || l.inside.is_empty());
        for l in self.libraries.iter_mut().filter(|l| l.path == path) {
            l.removed = true;
        }
    }
}

/// Delete what photoRx made for one library (D-42): its database, the
/// SQLite files beside it, and its backups, in `home` (its folder in the
/// data folder). Only files named as photoRx names them are removed:
/// anything else someone put there stays, and so does the folder then.
/// Never the library's photos, which are elsewhere and only ever read.
/// Returns how many files went.
pub fn delete_library_files(home: &Path) -> Result<usize> {
    let mut gone = 0;
    let mut remove = |p: PathBuf| -> Result<()> {
        match std::fs::remove_file(&p) {
            Ok(()) => {
                gone += 1;
                Ok(())
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e).with_context(|| format!("deleting {}", p.display())),
        }
    };
    let db = home.join(crate::db::DB_FILE);
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut name = db.clone().into_os_string();
        name.push(suffix);
        remove(PathBuf::from(name))?;
    }
    let backups = crate::backup::dir(home);
    for b in crate::backup::list(&backups) {
        remove(backups.join(&b.name))?;
    }
    // And the copies made before schema changes.
    for version in 1..=crate::db::SCHEMA_VERSION {
        remove(crate::backup::before_schema(&db, version))?;
    }
    // And before a merge (share.rs), and marks half put back (marks.rs).
    for e in std::fs::read_dir(&backups).into_iter().flatten().flatten() {
        let name = e.file_name();
        if let Some(name) = name.to_str()
            && name.starts_with("before-shared-index")
            && name.ends_with(".db")
        {
            remove(e.path())?;
        }
    }
    for name in ["restoring.db", "restoring.partial"] {
        remove(home.join(name))?;
    }
    // Empty folders go too (remove_dir refuses a folder with anything in
    // it), but never the data folder itself: the first library's home.
    let _ = std::fs::remove_dir(&backups);
    if home.parent().and_then(Path::file_name) == Some(std::ffi::OsStr::new("libraries")) {
        let _ = std::fs::remove_dir(home);
    }
    Ok(gone)
}

/// The config file, loaded, and written back on each change.
pub struct Store {
    file: PathBuf,
    values: Mutex<Config>,
}

impl Store {
    /// Load `<data>/config.toml`. A missing file is a new (or 0.2) data
    /// folder: `created` says so, so the caller can bring older settings
    /// across. A file that does not parse stops photoRx rather than being
    /// replaced, since it says which database belongs to which library.
    pub fn open(data: &Path) -> Result<(Store, bool)> {
        let file = data.join(CONFIG_FILE);
        let (mut values, created) = match std::fs::read_to_string(&file) {
            Ok(text) => (
                toml::from_str::<Config>(&text).with_context(|| {
                    format!(
                        "{}: not a photoRx config file; fix or remove it",
                        file.display()
                    )
                })?,
                false,
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Config::default(), true),
            Err(e) => return Err(e).with_context(|| format!("reading {}", file.display())),
        };
        if values.version > VERSION {
            bail!(
                "{} was written by a newer photoRx (version {}); update photoRx",
                file.display(),
                values.version
            );
        }
        values.version = VERSION;
        Ok((
            Store {
                file,
                values: Mutex::new(values),
            },
            created,
        ))
    }

    pub fn get(&self) -> Config {
        self.values.hold().clone()
    }

    /// Change the config and write it, if `f` succeeds. The file is
    /// written beside the old one and renamed over it, so it is never
    /// half written.
    pub fn update<T, E: From<String>>(
        &self,
        f: impl FnOnce(&mut Config) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut values = self.values.hold();
        let mut next = values.clone();
        let out = f(&mut next)?;
        if next != *values {
            write(&self.file, &next).map_err(|e| E::from(format!("{e:#}")))?;
            *values = next;
        }
        Ok(out)
    }
}

fn write(file: &Path, values: &Config) -> Result<()> {
    let text = toml::to_string(values).context("writing the config")?;
    let tmp = file.with_extension("toml.partial");
    std::fs::write(
        &tmp,
        format!("# photoRx's settings, written by photoRx (SPEC D-41).\n{text}"),
    )
    .with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, file).with_context(|| format!("writing {}", file.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_get_folders_of_their_own_and_survive_a_reload() {
        let tmp = tempfile::tempdir().unwrap();
        let (store, created) = Store::open(tmp.path()).unwrap();
        assert!(created);
        let a = Path::new("/photos/a");
        let b = Path::new("/photos/b");
        let folders = store
            .update(|c| -> Result<_, String> {
                c.library = Some(a.into());
                c.settings.insert("auto_advance".into(), true.into());
                let mut add = |p| c.register(p, tmp.path(), &|_, _| false).folder;
                Ok((add(a), add(b), add(a)))
            })
            .unwrap();
        assert_eq!(
            folders,
            (String::new(), "libraries/2".into(), String::new())
        );

        let (again, created) = Store::open(tmp.path()).unwrap();
        assert!(!created);
        let c = again.get();
        assert_eq!(c, store.get());
        assert_eq!(c.version, VERSION);
        assert_eq!(c.find(b).unwrap().folder, "libraries/2");

        // A failed change writes nothing.
        let r: Result<(), String> = again.update(|c| {
            c.library = None;
            Err("no".into())
        });
        assert!(r.is_err());
        assert_eq!(
            Store::open(tmp.path()).unwrap().0.get().library,
            Some(a.into())
        );
    }

    #[test]
    fn a_library_inside_another_shares_its_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let mut c = Config::default();
        let out = |l: &Library, inside: &str| l.path == Path::new("/photos") && inside == "out";
        let add = |c: &mut Config, p: &str| c.register(Path::new(p), tmp.path(), &out);
        add(&mut c, "/first");
        let top = add(&mut c, "/photos");
        assert_eq!((&top.folder[..], &top.inside[..]), ("libraries/2", ""));
        let up = add(&mut c, "/photos/up/2024");
        assert_eq!((&up.folder[..], &up.inside[..]), ("libraries/2", "up/2024"));
        assert_eq!(up.top(), Path::new("/photos"));
        assert_eq!(top.top(), Path::new("/photos"));
        // A name that starts the same is not inside; nor is a folder left out.
        assert_eq!(add(&mut c, "/photos-old").folder, "libraries/3");
        std::fs::create_dir_all(tmp.path().join("libraries/4")).unwrap();
        // Never a folder that is there: a merged library's old database.
        assert_eq!(add(&mut c, "/photos/out").folder, "libraries/5");

        // One inside goes; one with a database stays known, and comes back.
        c.remove(Path::new("/photos/up/2024"));
        c.remove(Path::new("/photos"));
        assert!(c.find(Path::new("/photos/up/2024")).is_none());
        assert!(c.find(Path::new("/photos")).unwrap().removed);
        assert_eq!(c.listed().count(), 3);
        assert_eq!(add(&mut c, "/photos/up").folder, "libraries/2");
        assert!(!add(&mut c, "/photos").removed);
    }

    #[test]
    fn deleting_a_library_takes_only_what_photorx_made() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("libraries/2");
        std::fs::create_dir_all(home.join("backups")).unwrap();
        for f in [
            "photorx.db",
            "photorx.db-wal",
            "photorx.db-shm",
            "backups/photorx-2026-12-01.db",
            "backups/photorx-2026-11-30.db",
            "backups/before-schema-6.db",
        ] {
            std::fs::write(home.join(f), b"x").unwrap();
        }
        assert_eq!(delete_library_files(&home).unwrap(), 6);
        assert!(!home.exists()); // emptied, so removed

        // Someone else's file stays, and so does its folder.
        std::fs::create_dir_all(home.join("backups")).unwrap();
        std::fs::write(home.join("photorx.db"), b"x").unwrap();
        std::fs::write(home.join("backups/notes.txt"), b"mine").unwrap();
        assert_eq!(delete_library_files(&home).unwrap(), 1);
        assert!(home.join("backups/notes.txt").exists());

        // The first library lives in the data folder itself: the folder
        // and everything shared in it stay.
        let data = tmp.path();
        std::fs::write(data.join("photorx.db"), b"x").unwrap();
        std::fs::write(data.join(CONFIG_FILE), b"version = 1").unwrap();
        std::fs::create_dir_all(data.join("cache")).unwrap();
        assert_eq!(delete_library_files(data).unwrap(), 1);
        assert!(data.join(CONFIG_FILE).exists() && data.join("cache").exists());
    }

    #[test]
    fn a_damaged_or_newer_file_stops_photorx() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join(CONFIG_FILE), "library = [").unwrap();
        assert!(Store::open(tmp.path()).is_err());
        std::fs::write(tmp.path().join(CONFIG_FILE), "version = 99").unwrap();
        assert!(Store::open(tmp.path()).is_err());
    }
}
