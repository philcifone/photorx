//! The folder tree, served one level at a time (SPEC 5).
//!
//! A big library has a big tree: 168,000 folders made an 11 MB list, sent
//! in full on every change. Instead the server keeps the tree in memory,
//! with each folder's photo count and the total below it, and the browser
//! asks for one folder and its children at a time, as folders are opened.
//!
//! The index is rebuilt from the database when what it shows may have
//! changed (the change counters in `AppState` moved). A rebuild reads two
//! small tables once, about 0.1 s for 168,000 folders and 590,000 photos,
//! on a read-only connection of its own, so it never holds up anything
//! else. While a scan commits batch after batch it is rebuilt at most every
//! `REBUILD_WHILE_SCANNING`, so the tree fills in at a steady pace.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use crate::view;

pub const REBUILD_WHILE_SCANNING: Duration = Duration::from_secs(2);

/// One folder, as the browser sees it.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Folder {
    pub id: i64,
    /// Relative to the library that is open; "" is its top.
    pub path: String,
    pub parent: Option<i64>,
    /// Photos directly in this folder.
    pub count: i64,
    /// Photos here and in every folder below.
    pub total: i64,
    /// Subfolders that hold photos somewhere below them (the others are
    /// not shown).
    pub subfolders: usize,
}

/// A snapshot of the whole tree.
pub struct Index {
    folders: HashMap<i64, Folder>,
    /// Shown children of each folder: those with photos somewhere below.
    children: HashMap<i64, Vec<i64>>,
    root: Option<i64>,
    /// The change counters it was built at, and when.
    pub key: (u64, u64),
    pub built: Instant,
}

impl Index {
    /// Read the tree from the database at `db`: the folder `view` and all
    /// below it (view.rs), "" for everything.
    pub fn build(db: &Path, view: &str, key: (u64, u64)) -> Result<Index> {
        let conn = Connection::open_with_flags(
            db,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        Self::from_conn(&conn, view, key)
    }

    pub fn from_conn(conn: &Connection, view: &str, key: (u64, u64)) -> Result<Index> {
        let mut folders: HashMap<i64, Folder> = HashMap::new();
        let mut root = None;
        {
            // Not the folder of projects opened from outside (D-86).
            let mut q = conn.prepare(&format!(
                "SELECT id, path, parent_id FROM folders WHERE path <> '/' AND {}",
                view::sql("path", "?1")
            ))?;
            let mut rows = q.query([view])?;
            while let Some(r) = rows.next()? {
                let path: String = r.get(1)?;
                let Some(path) = view::short(view, &path) else {
                    continue;
                };
                let f = Folder {
                    id: r.get(0)?,
                    path: path.to_string(),
                    // What is above the library that is open is not its own.
                    parent: if path.is_empty() { None } else { r.get(2)? },
                    count: 0,
                    total: 0,
                    subfolders: 0,
                };
                if f.path.is_empty() {
                    root = Some(f.id);
                }
                folders.insert(f.id, f);
            }
        }
        {
            let mut q = conn.prepare(
                "SELECT folder_id, count(*) FROM photos
                 WHERE missing_since IS NULL GROUP BY folder_id",
            )?;
            let mut rows = q.query([])?;
            while let Some(r) = rows.next()? {
                if let Some(f) = folders.get_mut(&r.get::<_, i64>(0)?) {
                    f.count = r.get(1)?;
                    f.total = f.count;
                }
            }
        }

        // Totals, bottom up: a folder's path is always longer than its
        // parent's, so going from the longest paths to the shortest adds
        // every folder to its parent after its own subfolders.
        let mut order: Vec<(usize, i64)> = folders.values().map(|f| (f.path.len(), f.id)).collect();
        order.sort_unstable_by(|a, b| b.cmp(a));
        let mut children: HashMap<i64, Vec<i64>> = HashMap::new();
        for (_, id) in order {
            let (parent, total) = {
                let f = &folders[&id];
                (f.parent, f.total)
            };
            let Some(parent) = parent else { continue };
            if total == 0 {
                continue; // nothing to show below it
            }
            if let Some(p) = folders.get_mut(&parent) {
                p.total += total;
                p.subfolders += 1;
                children.entry(parent).or_default().push(id);
            }
        }
        Ok(Index {
            folders,
            children,
            root,
            key,
            built: Instant::now(),
        })
    }

    pub fn root(&self) -> Option<&Folder> {
        self.root.and_then(|id| self.folders.get(&id))
    }

    pub fn get(&self, id: i64) -> Option<&Folder> {
        self.folders.get(&id)
    }

    /// The shown subfolders of a folder, in no particular order (the
    /// browser sorts them by name, as people read numbers).
    pub fn children(&self, id: i64) -> Vec<&Folder> {
        self.children
            .get(&id)
            .map(|ids| ids.iter().filter_map(|c| self.folders.get(c)).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn totals_add_up_and_empty_branches_hide() {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO folders (id, path, parent_id, last_seen) VALUES
                 (1, '', NULL, 0), (2, 'a', 1, 0), (3, 'a/b', 2, 0),
                 (4, 'empty', 1, 0), (5, 'empty/deeper', 4, 0), (6, 'c', 1, 0);
             INSERT INTO photos (folder_id, path, name, kind, size, mtime_ns, first_seen, last_seen, missing_since) VALUES
                 (2, 'a/1.jpg', '1.jpg', 'jpeg', 1, 0, 0, 0, NULL),
                 (3, 'a/b/2.jpg', '2.jpg', 'jpeg', 1, 0, 0, 0, NULL),
                 (3, 'a/b/3.jpg', '3.jpg', 'jpeg', 1, 0, 0, 0, NULL),
                 (6, 'c/gone.jpg', 'gone.jpg', 'jpeg', 1, 0, 0, 0, 5);",
        )
        .unwrap();
        let ix = Index::from_conn(&conn, "", (0, 0)).unwrap();
        let root = ix.root().unwrap();
        assert_eq!((root.total, root.count, root.subfolders), (3, 0, 1));
        let kids: Vec<_> = ix.children(1).iter().map(|f| f.path.clone()).collect();
        assert_eq!(kids, vec!["a"]); // "empty" holds nothing; c's photo is missing
        let a = ix.get(2).unwrap();
        assert_eq!((a.count, a.total, a.subfolders), (1, 3, 1));
        assert!(ix.children(4).is_empty());

        // The library `a`, inside: its own tree, and nothing above it.
        let ix = Index::from_conn(&conn, "a", (0, 0)).unwrap();
        let root = ix.root().unwrap();
        assert_eq!((root.id, &root.path[..], root.parent), (2, "", None));
        assert_eq!((root.count, root.total), (1, 3));
        assert_eq!(ix.children(2)[0].path, "b");
        assert!(ix.get(1).is_none() && ix.get(6).is_none());
    }
}
