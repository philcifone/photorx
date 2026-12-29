//! Browsing folders on the server, for choosing where exports go (SPEC
//! D-30). Copied from glitchRx's `browse.rs` (SPEC D-9), folders only.
//!
//! Browsing is confined to **places**: the server user's home folder, plus
//! the folders listed as `browse` in `config.toml` (0.14.0 slice 5, D-76),
//! which only someone at the server (or the desktop app's own window) can
//! change; the drives connected to the computer (drives.rs), unless
//! `hide_drives` is set there; and the open library, which the token reaches
//! anyway. Paths from the browser use `/`: relative to home
//! (`Pictures/2024`), or in full when they lie in another place
//! (`/gamehenge/photography/2024`). They are resolved with `canonicalize`,
//! which follows symlinks and removes `..`, and the result must still lie
//! inside a (canonical) place. That one check covers `../../etc`, paths
//! outside and symlinks pointing outside.
//!
//! Import's folder is chosen inside the library instead, wherever that is:
//! [`Places::only`], with the library as its one place.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Listing {
    /// This folder (`""` for home itself).
    pub path: String,
    /// The folder above, or `None` at the top of a place.
    pub parent: Option<String>,
    /// The top of the place this folder is in (`""` for home, or for the
    /// one place of [`Places::only`]).
    pub root: String,
    pub dirs: Vec<Entry>,
    /// Every place, to jump between them: home first (or the one place).
    pub places: Vec<Entry>,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    pub name: String,
    pub path: String,
}

/// The folders the browser may open: home, and the `browse` list, each
/// canonical.
#[derive(Debug, Clone, Default)]
pub struct Places {
    /// The place whose paths are relative: home, or the one of `only`.
    pub home: Option<PathBuf>,
    /// What the page calls it.
    home_name: String,
    pub extra: Vec<PathBuf>,
    /// The open library and the connected drives, by the names they show
    /// under. Their paths are taken as given: asking after one that does
    /// not answer would hold up all the others.
    pub drives: Vec<(String, PathBuf)>,
}

impl Places {
    /// Home and the folders listed (ones that are missing are left out).
    pub fn new(home: Option<PathBuf>, listed: &[PathBuf]) -> Places {
        let mut extra: Vec<PathBuf> = Vec::new();
        for p in listed {
            if let Some(real) = crate::reach::folder(p, crate::reach::BRIEF)
                && !extra.contains(&real)
                && home.as_ref() != Some(&real)
            {
                extra.push(real);
            }
        }
        Places {
            home,
            home_name: "Home".into(),
            extra,
            drives: Vec::new(),
        }
    }

    /// One folder (canonical) and nothing else, neither home nor the
    /// `browse` list. Paths are relative to it, `""` being itself.
    pub fn only(root: PathBuf, name: String) -> Places {
        Places {
            home: Some(root),
            home_name: name,
            extra: Vec::new(),
            drives: Vec::new(),
        }
    }

    /// Add the open library (`library`, last seen there) and the connected
    /// drives, those that are not places already.
    pub fn with_drives(mut self, library: Option<PathBuf>, drives: Vec<PathBuf>) -> Places {
        for d in library.into_iter().chain(drives) {
            let known = self.home.as_ref().is_some_and(|h| d.starts_with(h))
                || self.extra.contains(&d)
                || self.drives.iter().any(|(_, p)| *p == d);
            if !known {
                let name = d.file_name().unwrap_or(d.as_os_str());
                self.drives.push((name.to_string_lossy().into_owned(), d));
            }
        }
        // Two of one name go by their paths.
        let names: Vec<String> = self.drives.iter().map(|(n, _)| n.clone()).collect();
        for (n, p) in &mut self.drives {
            if names.iter().filter(|m| *m == n).count() > 1 {
                *n = p.to_string_lossy().into_owned();
            }
        }
        self
    }

    /// Any place to browse at all.
    pub fn any(&self) -> bool {
        self.home.is_some() || !self.extra.is_empty() || !self.drives.is_empty()
    }

    /// The place holding a canonical path: home when it is there (so paths
    /// under home keep their short form), else the innermost listed one.
    fn root_of(&self, real: &Path) -> Option<&Path> {
        if let Some(h) = self.home.as_deref().filter(|h| real.starts_with(h)) {
            return Some(h);
        }
        self.extra
            .iter()
            .chain(self.drives.iter().map(|(_, p)| p))
            .filter(|r| real.starts_with(r))
            .max_by_key(|r| r.components().count())
            .map(|r| r.as_path())
    }

    /// A browser path to a canonical folder inside a place: `None` when it
    /// is missing, unreadable or outside every place. The browser is not
    /// told which, so it cannot probe for what lies outside.
    pub fn resolve(&self, path: &str) -> Option<PathBuf> {
        if path.starts_with('/') {
            let real = Path::new(path).canonicalize().ok()?;
            return self.root_of(&real).is_some().then_some(real);
        }
        resolve(self.home.as_deref()?, path)
    }

    /// The browser's form of a canonical path inside a place: relative to
    /// home, or in full; `None` outside every place.
    pub fn wire(&self, real: &Path) -> Option<String> {
        let root = self.root_of(real)?;
        Some(if Some(root) == self.home.as_deref() {
            relative(root, real)
        } else {
            real.to_string_lossy().into_owned()
        })
    }

    /// List the folders inside a folder in a place. Hidden ones (dot
    /// names) are skipped, and so are links leading outside its place.
    pub fn list(&self, path: &str) -> Option<Listing> {
        let dir = self.resolve(path)?;
        if !dir.is_dir() {
            return None;
        }
        let root = self.root_of(&dir)?.to_path_buf();
        let mut dirs = Vec::new();
        for entry in fs::read_dir(&dir).ok()?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let Ok(real) = entry.path().canonicalize() else {
                continue;
            };
            if real.starts_with(&root)
                && real.is_dir()
                && let Some(path) = self.wire(&dir.join(&name))
            {
                dirs.push(Entry { path, name });
            }
        }
        dirs.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.name.cmp(&b.name))
        });
        let parent = (dir != root)
            .then(|| dir.parent().and_then(|p| self.wire(p)))
            .flatten();
        let mut places = Vec::new();
        if self.home.is_some() {
            places.push(Entry {
                name: self.home_name.clone(),
                path: String::new(),
            });
        }
        for r in &self.extra {
            places.push(Entry {
                name: r.to_string_lossy().into_owned(),
                path: r.to_string_lossy().into_owned(),
            });
        }
        for (name, p) in &self.drives {
            places.push(Entry {
                name: name.clone(),
                path: p.to_string_lossy().into_owned(),
            });
        }
        Some(Listing {
            path: self.wire(&dir)?,
            parent,
            root: self.wire(&root)?,
            dirs,
            places,
        })
    }
}

/// The server user's home folder, from `$HOME`, canonical.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .and_then(|p| p.canonicalize().ok())
}

/// Resolve a home-relative path to a canonical absolute path inside
/// `root`. `None` when it is missing, unreadable or outside; the browser is
/// not told which, so it cannot probe for what lies outside.
pub fn resolve(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.trim_start_matches('/');
    let joined = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let real = joined.canonicalize().ok()?;
    real.starts_with(root).then_some(real)
}

/// The root-relative form of a canonical path inside `root`, with `/`.
pub fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// A name typed for a new folder: one plain path component, not hidden.
pub fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && name.trim() == name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confined_to_root() {
        let tmp = std::env::temp_dir().join(format!("photorx-browse-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = tmp.join("home");
        fs::create_dir_all(root.join("Pictures/b")).unwrap();
        fs::create_dir_all(root.join(".config")).unwrap();
        fs::create_dir_all(tmp.join("outside")).unwrap();
        fs::write(root.join("file.txt"), b"x").unwrap();
        let root = root.canonicalize().unwrap();

        let places = Places::new(Some(root.clone()), &[]);
        let list = |_: &Path, p: &str| places.list(p);
        let top = list(&root, "").unwrap();
        assert_eq!(top.parent, None);
        let names: Vec<_> = top.dirs.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Pictures"], "folders only, no dot folders");

        let sub = list(&root, "Pictures").unwrap();
        assert_eq!(sub.parent.as_deref(), Some(""));
        assert_eq!(sub.dirs[0].path, "Pictures/b");

        assert!(resolve(&root, "../outside").is_none());
        assert!(resolve(&root, "Pictures/../../outside").is_none());
        assert!(
            places.resolve("/Pictures").is_none(),
            "a leading slash is a full path, and /Pictures is no place"
        );
        assert!(
            resolve(&root, "/Pictures").is_some(),
            "home-relative, as before"
        );
        assert!(resolve(&root, "missing").is_none());

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(tmp.join("outside"), root.join("link")).unwrap();
            assert!(resolve(&root, "link").is_none());
            assert_eq!(list(&root, "").unwrap().dirs.len(), 1);
        }

        assert!(plain_name("2026-05-25 picks"));
        for bad in ["", ".hidden", "a/b", "..", " padded", "a\\b"] {
            assert!(!plain_name(bad), "{bad:?}");
        }
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn one_place_alone_leaves_home_out() {
        let tmp = std::env::temp_dir().join(format!("photorx-only-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("photography/ALL UPLOADS/2026")).unwrap();
        fs::create_dir_all(tmp.join("private")).unwrap();
        let tmp = tmp.canonicalize().unwrap();
        let places = Places::only(tmp.join("photography"), "photography".into());

        let top = places.list("").unwrap();
        assert_eq!((top.path.as_str(), top.root.as_str()), ("", ""));
        assert_eq!(top.parent, None, "nothing above it");
        assert_eq!(top.dirs[0].path, "ALL UPLOADS");
        let names: Vec<_> = top.places.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["photography"], "no Home");

        let year = places.list("ALL UPLOADS/2026").unwrap();
        assert_eq!(year.parent.as_deref(), Some("ALL UPLOADS"));

        assert!(places.resolve("../private").is_none());
        let private = tmp.join("private").to_string_lossy().into_owned();
        assert!(places.resolve(&private).is_none());
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn listed_places_open_and_nothing_else() {
        let tmp = std::env::temp_dir().join(format!("photorx-places-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let home = tmp.join("home");
        let photos = tmp.join("pool/photography");
        fs::create_dir_all(home.join("Pictures")).unwrap();
        fs::create_dir_all(photos.join("2024")).unwrap();
        fs::create_dir_all(tmp.join("pool/private")).unwrap();
        let home = home.canonicalize().unwrap();
        let photos = photos.canonicalize().unwrap();
        let places = Places::new(Some(home.clone()), &[photos.clone(), tmp.join("missing")]);
        assert_eq!(
            places.extra,
            std::slice::from_ref(&photos),
            "a missing folder is left out"
        );

        // The listed folder opens, in full, with home and itself as places.
        let p = photos.to_string_lossy().into_owned();
        let top = places.list(&p).unwrap();
        assert_eq!(top.path, p);
        assert_eq!(top.root, p);
        assert_eq!(top.parent, None, "nothing above a place");
        assert_eq!(top.dirs[0].path, format!("{p}/2024"));
        let names: Vec<_> = top.places.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(names, ["", p.as_str()]);
        let sub = places.list(&format!("{p}/2024")).unwrap();
        assert_eq!(sub.parent.as_deref(), Some(p.as_str()));

        // Beside it, above it and through `..`: refused.
        let pool = photos.parent().unwrap().to_string_lossy().into_owned();
        assert!(places.resolve(&format!("{pool}/private")).is_none());
        assert!(places.resolve(&pool).is_none());
        assert!(places.resolve(&format!("{p}/../private")).is_none());
        assert!(places.resolve("/").is_none());
        // Home keeps its short form, even written in full.
        let full_home = format!("{}/Pictures", home.display());
        assert_eq!(
            places.wire(&places.resolve(&full_home).unwrap()).unwrap(),
            "Pictures"
        );
        fs::remove_dir_all(&tmp).unwrap();
    }
}
