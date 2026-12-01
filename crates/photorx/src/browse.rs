//! Browsing folders on the server, for choosing where exports go (SPEC
//! D-30). Copied from glitchRx's `browse.rs` (SPEC D-9), folders only.
//!
//! Browsing is confined to the server user's home folder. Paths from the
//! browser are relative to home and use `/`. They are resolved with
//! `canonicalize`, which follows symlinks and removes `..`, and the result
//! must still lie inside the (canonical) home. That one check covers
//! `../../etc`, absolute paths and symlinks pointing outside.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Listing {
    /// This folder, relative to home (`""` for home itself).
    pub path: String,
    /// The folder above, or `None` at home.
    pub parent: Option<String>,
    pub dirs: Vec<Entry>,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    pub name: String,
    /// Relative to home.
    pub path: String,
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

/// List the folders inside a root-relative folder. Hidden ones (dot
/// names) are skipped, and so are links leading outside the root.
pub fn list(root: &Path, rel: &str) -> Option<Listing> {
    let dir = resolve(root, rel)?;
    if !dir.is_dir() {
        return None;
    }
    let mut dirs = Vec::new();
    for entry in fs::read_dir(&dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(real) = entry.path().canonicalize() else {
            continue;
        };
        if real.starts_with(root) && real.is_dir() {
            dirs.push(Entry {
                path: relative(root, &dir.join(&name)),
                name,
            });
        }
    }
    dirs.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.name.cmp(&b.name))
    });
    let parent = (dir != root).then(|| relative(root, dir.parent().unwrap_or(root)));
    Some(Listing {
        path: relative(root, &dir),
        parent,
        dirs,
    })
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
            resolve(&root, "/Pictures").is_some(),
            "a leading slash is relative"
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
}
