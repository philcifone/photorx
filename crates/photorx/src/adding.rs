//! Adding a library: what its folder holds, for the page to show, and what
//! the page chose there, written down before the first scan (SPEC 3.8).
//!
//! Excluding a folder before the scan is what saves the time: the scan
//! reads the list as it starts, and never goes in. So the choices go into
//! the new library's database first, and into `config.toml` last; photoRx
//! then starts again with it, as when switching.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use rusqlite::params;
use serde::Serialize;

use crate::config::{Config, Library, Store};
use crate::db::{self, DB_FILE};
use crate::scan::skip_dir;
use crate::{marks, reach, settings, share, view};

/// A folder someone may add, or one inside it.
#[derive(Debug, Serialize)]
pub struct Look {
    pub name: String,
    pub path: PathBuf,
    /// It is a library already.
    pub known: bool,
    /// The library it is inside, whose index it would share.
    pub inside: Option<String>,
    /// Folders left out before, when it was a library.
    pub excluded: Vec<String>,
    /// Marks files of this folder, the newest first.
    pub marks: Vec<marks::Listed>,
    pub dirs: Vec<Dir>,
}

#[derive(Debug, Serialize)]
pub struct Dir {
    pub name: String,
    /// From the top of the folder to add.
    pub path: String,
    /// There are folders in it (or so many files that nobody looked).
    pub more: bool,
    /// It is a library already.
    pub library: bool,
    /// A folder deeper in it is one.
    pub holds: bool,
}

/// How many names are read to learn whether a folder has folders in it: one
/// with tens of thousands of photos is slow to list over a network.
const PEEK: usize = 500;

/// The folder `at` inside `top`, which is canonical. `at` is "" for `top`.
pub fn look(cfg: &Config, data: &Path, top: &Path, at: &str) -> Result<Look> {
    let known = cfg.listed().any(|l| l.path == top);
    let would_be = as_registered(cfg, data, top);
    let own = cfg.find(top).filter(|l| l.inside.is_empty());
    let listed: Vec<String> = cfg.listed().filter_map(|l| holds(top, &l.path)).collect();
    let mut dirs: Vec<Dir> = folders(&inside(top, at)?)?
        .into_iter()
        .map(|name| {
            let path = view::full(at, &name);
            Dir {
                more: has_folders(&top.join(&path)),
                library: listed.contains(&path),
                holds: listed.iter().any(|l| *l != path && view::within(&path, l)),
                name,
                path,
            }
        })
        .collect();
    dirs.sort_by_cached_key(|d| (d.name.to_lowercase(), d.name.clone()));
    let first = at.is_empty();
    Ok(Look {
        name: name_of(top),
        path: top.to_path_buf(),
        known,
        inside: (!would_be.inside.is_empty()).then(|| name_of(&would_be.top())),
        excluded: match own {
            Some(l) if first => share::excluded_of(data, l)?,
            _ => Vec::new(),
        },
        marks: if first {
            let all = marks::list(data);
            all.into_iter()
                .filter(|m| m.library == top)
                .map(|mut m| {
                    // Those that are still there, to be libraries again.
                    m.libraries.retain(|l| inside(top, l).is_ok());
                    m
                })
                .collect()
        } else {
            Vec::new()
        },
        dirs,
    })
}

/// What was chosen on the page.
#[derive(Debug, Default)]
pub struct Choices {
    /// Folders in it never to be scanned.
    pub excluded: Vec<String>,
    /// Folders in it that are to be libraries too.
    pub inside: Vec<String>,
    /// A marks file to put back.
    pub restore: Option<String>,
}

/// Add the library at `top` (canonical) and choose it. Nothing in `top` is
/// written to.
pub fn add(store: &Store, data: &Path, top: &Path, choices: &Choices) -> Result<()> {
    let cfg = store.get();
    let entry = as_registered(&cfg, data, top);
    let excluded = settings::clean_excluded(&choices.excluded).map_err(|e| anyhow!(e))?;
    let left_out = |p: &str| excluded.iter().any(|e| view::within(e, p));
    let chosen = !excluded.is_empty() || !choices.inside.is_empty();
    if chosen && !entry.inside.is_empty() {
        bail!(
            "it is inside {}, which is indexed already",
            name_of(&entry.top())
        );
    }
    for l in cfg.listed() {
        if holds(top, &l.path).is_some_and(|p| left_out(&p)) {
            bail!(
                "{} is a library too; remove it from the libraries first",
                name_of(&l.path)
            );
        }
    }
    for p in &choices.inside {
        inside(top, p)?;
        if p.is_empty() || p.split('/').any(skip_dir) || left_out(p) {
            bail!("{p}: not a folder that can be a library here");
        }
    }
    let marks = match &choices.restore {
        Some(name) => {
            let file = marks::file(data, name).ok_or_else(|| anyhow!("no marks file {name}"))?;
            Some((name, marks::read(&file)?))
        }
        None => None,
    };

    let home = data.join(&entry.folder);
    std::fs::create_dir_all(&home)?;
    if entry.inside.is_empty() {
        let conn = db::open(&home.join(DB_FILE))?;
        settings::set_excluded(&conn, &excluded).map_err(|e| anyhow!(e))?;
        if let Some((_, m)) = &marks {
            let kept = m.libraries.iter();
            let kept = kept.filter(|l| choices.inside.contains(&l.path));
            let all = kept.map(|l| (l.path.as_str(), &l.import_dir));
            for (at, dir) in all.chain([("", &m.import_dir)]) {
                settings::keep_import_dir(&conn, at, dir.as_deref())?;
            }
        }
    }
    if let Some((name, m)) = &marks {
        marks::begin(&home, name, m, &entry.inside)?;
    }
    store
        .update(|c| -> Result<(), String> {
            // The entry its choices were written for: registered anew, it
            // would get another folder, since this one is there by now.
            c.libraries.retain(|l| l.path != top);
            c.libraries.push(entry.clone());
            for p in &choices.inside {
                c.register(&top.join(p), data, &|l, at| {
                    share::left_out(data, l, at).unwrap_or(true)
                });
            }
            c.library = Some(top.to_path_buf());
            Ok(())
        })
        .map_err(|e| anyhow!(e))
}

/// The folder of the library at `known` is somewhere else now: `to`
/// (canonical). For one inside another, that is where the outer one went.
/// Every library that was in the folder goes along.
pub fn moved(store: &Store, data: &Path, known: &Path, to: &Path) -> Result<()> {
    let cfg = store.get();
    let l = cfg
        .find(known)
        .ok_or_else(|| anyhow!("not a library photoRx knows"))?;
    let from = l.top();
    // A drive that does not answer counts as not there.
    if reach::folder(&from, reach::PATIENT).is_some() {
        bail!("{} is still there", from.display());
    }
    if cfg.find(to).is_some() {
        bail!("{} is already in your library", name_of(to));
    }
    let index = data.join(&l.folder).join(DB_FILE);
    if index.is_file() {
        let conn = db::open(&index)?;
        // The wrong folder would only lose sight of every photo until it is
        // put right; still, it is easy to see.
        let some: Vec<String> = conn
            .prepare(
                "SELECT path FROM photos WHERE missing_since IS NULL ORDER BY random() LIMIT 200",
            )?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if !some.is_empty() && !some.iter().any(|p| to.join(p).is_file()) {
            bail!("none of {}'s photos are in {}", name_of(&from), name_of(to));
        }
        // The files photoRx wrote in it are still its own (moves.rs).
        if let (Some(from), Some(to)) = (from.to_str(), to.to_str()) {
            conn.execute(
                "UPDATE OR IGNORE written SET path = ?2 || substr(path, length(?1) + 1)
                 WHERE substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![from, to],
            )?;
        }
    }
    store
        .update(|c| -> Result<(), String> {
            let paths = c.libraries.iter_mut().map(|l| &mut l.path);
            for p in paths.chain(c.library.as_mut()) {
                if let Ok(rest) = p.strip_prefix(&from) {
                    // `join("")` would leave a slash at the end.
                    *p = to.components().chain(rest.components()).collect();
                }
            }
            Ok(())
        })
        .map_err(|e| anyhow!(e))
}

/// The library `path` would become if it were added now.
fn as_registered(cfg: &Config, data: &Path, path: &Path) -> Library {
    cfg.clone().register(path, data, &|l, at| {
        share::left_out(data, l, at).unwrap_or(true)
    })
}

/// Where `path` is inside `top`; None if it is not, or is `top` itself.
fn holds(top: &Path, path: &Path) -> Option<String> {
    let top = Library {
        path: top.to_path_buf(),
        folder: String::new(),
        inside: String::new(),
        removed: false,
    };
    top.holds(path)
}

/// The folder `at` inside `top`, as the scan would reach it: no `..`, no
/// links on the way.
fn inside(top: &Path, at: &str) -> Result<PathBuf> {
    let dir = if at.is_empty() {
        top.to_path_buf()
    } else {
        top.join(at)
    };
    match dir.canonicalize() {
        Ok(real) if real == dir && real.is_dir() => Ok(real),
        _ => bail!("{at}: not a folder in {}", name_of(top)),
    }
}

/// The names of the folders in `dir` that a scan goes into.
fn folders(dir: &Path) -> Result<Vec<String>> {
    Ok(std::fs::read_dir(dir)?
        .flatten()
        .filter(is_folder)
        .filter_map(|e| e.file_name().into_string().ok())
        .collect())
}

fn is_folder(e: &std::fs::DirEntry) -> bool {
    e.file_type().is_ok_and(|t| t.is_dir()) && !e.file_name().to_str().is_none_or(skip_dir)
}

fn has_folders(dir: &Path) -> bool {
    let Ok(names) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut seen = 0;
    for e in names.flatten() {
        seen += 1;
        if seen > PEEK || is_folder(&e) {
            return true;
        }
    }
    false
}

fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}
