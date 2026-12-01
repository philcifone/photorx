//! A folder's identity on disk, as (device, inode), not its path.
//!
//! One folder can be reached by more than one path: in Phil's container
//! the export folder `~/media/photorx` is a writable bind mount of
//! `photography/photorx`, which also appears inside the read-only library
//! mount as `~/media/photography/photorx`. Comparing paths, those are two
//! folders; comparing (device, inode) they are one, because every bind
//! mount of a filesystem reports the same device number and a folder keeps
//! its inode. That is how photoRx knows the export folder is inside the
//! library (D-36), so the scan can leave it out.

use std::path::Path;

/// (device, inode) of a folder.
pub type DirId = (u64, u64);

/// The identity of the folder at `path` (following links), or None if it
/// does not exist or cannot be read.
#[cfg(unix)]
pub fn of(path: &Path) -> Option<DirId> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::metadata(path).ok()?;
    meta.is_dir().then(|| (meta.dev(), meta.ino()))
}

/// Without device and inode numbers, only paths are compared.
#[cfg(not(unix))]
pub fn of(_path: &Path) -> Option<DirId> {
    None
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_the_same_folder() {
        let tmp = std::env::temp_dir().join(format!("photorx-dirid-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("real/inner")).unwrap();
        std::os::unix::fs::symlink(tmp.join("real/inner"), tmp.join("alias")).unwrap();
        assert_eq!(of(&tmp.join("alias")), of(&tmp.join("real/inner")));
        assert_ne!(of(&tmp.join("real")), of(&tmp.join("real/inner")));
        assert_eq!(of(&tmp.join("missing")), None);
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
