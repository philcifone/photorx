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
//! where it is; nothing is moved. Two libraries never share a database:
//! paths are stored relative to the library, so two libraries that both
//! hold `2024/IMG_0001.JPG` would otherwise share that photo's decisions.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::sound::Hold;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

pub const CONFIG_FILE: &str = "config.toml";
/// Bumped when the file's meaning changes; older files are read and
/// brought forward, newer ones refused (SPEC 2: versioned formats).
pub const VERSION: u32 = 1;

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
}

impl Config {
    /// The registered library at `path`, if any.
    pub fn find(&self, path: &Path) -> Option<&Library> {
        self.libraries.iter().find(|l| l.path == path)
    }

    /// The folder for `path`'s database, registering the library if it is
    /// new: the data folder itself for the first, then `libraries/2`,
    /// `libraries/3` and on. A number comes back only after its library
    /// was deleted, which empties its folder.
    pub fn register(&mut self, path: &Path) -> String {
        if let Some(l) = self.find(path) {
            return l.folder.clone();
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
            format!("libraries/{next}")
        };
        self.libraries.push(Library {
            path: path.to_path_buf(),
            folder: folder.clone(),
        });
        folder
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
                Ok((c.register(a), c.register(b), c.register(a)))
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
