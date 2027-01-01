//! Marks files (SPEC 3.7): what photoRx knows about a library's photos that
//! the photos do not hold themselves, and its layouts, in one readable JSON file. Forgetting a
//! library writes one first, so that it can all be put back.
//!
//! Putting back takes as long as the library takes to be read again: photos
//! are told by path and size once a scan has seen them, and by fingerprint
//! once the header pass has. Until then what is left to place is in a small
//! database beside the index ([`RESTORING`]), so it survives a restart. It is
//! shaped as an index is, and [`share::merge_marks`] reads it as one: a
//! restored mark follows the same rule as a merged one, and never takes the
//! place of a newer. Layouts come at the end, when it is known which of their
//! photos there are.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::config::{Config, Library};
use crate::db::{self, OWNER};
use crate::{edit, settings, share, view};

/// The version of the file, its first key. 2: with layouts.
pub const VERSION: u32 = 2;
/// The folder in the data folder that keeps them.
pub const FOLDER: &str = "forgotten";
/// What is still to be put back, in the library's folder.
const RESTORING: &str = "restoring.db";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marks {
    /// [`VERSION`].
    pub photorx_marks: u32,
    /// The library's folder. The paths below start from it.
    pub library: PathBuf,
    /// UTC.
    pub written: String,
    #[serde(default)]
    pub excluded: Vec<String>,
    #[serde(default)]
    pub import_dir: Option<String>,
    /// The libraries inside it.
    #[serde(default)]
    pub libraries: Vec<Inside>,
    /// Those with marks, and those on a layout.
    pub photos: Vec<Photo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layouts: Vec<Layout>,
}

/// A layout, as the database holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    /// For another layout here that has this one on it.
    pub id: i64,
    /// The library inside this one that it was made in, if any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub library: String,
    pub name: String,
    pub page: String,
    pub created: i64,
    pub changed: i64,
    pub photos: Vec<OnLayout>,
    /// The files it was exported to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saved: Vec<Exported>,
}

/// A photo on a layout, one of `photos` by its path, or another layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnLayout {
    pub slot: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// Which of its dupes, by number; none for the photo itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dupe: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exported {
    pub path: String,
    pub size: i64,
    pub mtime_ns: i64,
    pub saved_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Inside {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_dir: Option<String>,
}

/// One photo's marks. What it does not have is left out of the file. Times
/// are Unix milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Photo {
    /// In full, for a project opened from outside the library.
    pub path: String,
    /// A dupe of the photo at that path, which comes before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dupe: Option<Dupe>,
    pub size: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// 1 picked, -1 rejected.
    #[serde(skip_serializing_if = "is_zero")]
    pub flag: i64,
    #[serde(skip_serializing_if = "is_zero")]
    pub stars: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// When one of the above last changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    /// When the keywords in the photo's own file were read in, which is done
    /// once: one taken off since does not come back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords_read: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<Edit>,
    /// The files its edit was saved to.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub saved: Vec<Saved>,
}

/// Which dupe of its photo one is, and when it was made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dupe {
    pub number: i64,
    pub made: i64,
}

/// An edit, as the database holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub setlist: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    pub changed: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    pub path: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<String>,
    #[serde(default)]
    pub with_setlist: bool,
    pub size: i64,
    pub mtime_ns: i64,
    pub saved_at: i64,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

impl Photo {
    /// Whether there is anything here to miss: not a photo whose marks were
    /// all taken off again.
    fn marked(&self) -> bool {
        self.flag != 0
            || self.stars != 0
            || self.label.is_some()
            || self.title.is_some()
            || self.caption.is_some()
            || self.notes.is_some()
            || self.edit.is_some()
            || !self.keywords.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Writing

/// Everything in the database of `library`, which must be one with a database
/// of its own.
pub fn gather(conn: &Connection, cfg: &Config, library: &Library) -> Result<Marks> {
    let import_dir = |at: &str| -> Result<Option<String>> {
        let kept: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE owner_id = ?1 AND key = ?2",
                params![OWNER, settings::import_key(at)],
                |r| r.get(0),
            )
            .optional()?;
        Ok(kept.and_then(|v| serde_json::from_str(&v).ok()).flatten())
    };
    let mut libraries = Vec::new();
    for l in cfg.libraries.iter().filter(|l| l.folder == library.folder) {
        if !l.inside.is_empty() {
            libraries.push(Inside {
                path: l.inside.clone(),
                import_dir: import_dir(&l.inside)?,
            });
        }
    }

    let mut photos: Vec<Photo> = Vec::new();
    let mut at: HashMap<i64, usize> = HashMap::new();
    {
        let mut q = conn.prepare(
            "SELECT p.id, p.path, p.size, lower(hex(p.fingerprint)), p.keywords_read,
                    coalesce(d.flag, 0), coalesce(d.rating, 0), d.color, d.title, d.caption,
                    d.notes, d.updated_at, e.setlist, e.state, e.updated_at, p.dupe_no, p.first_seen
             FROM photos p
             LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?1
             LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?1
             WHERE p.id IN (SELECT photo_id FROM decisions UNION SELECT photo_id FROM edits
                            UNION SELECT photo_id FROM photo_keywords
                            UNION SELECT photo_id FROM written
                            UNION SELECT photo_id FROM layout_photos
                            UNION SELECT id FROM photos WHERE dupe_of IS NOT NULL
                            UNION SELECT dupe_of FROM photos WHERE dupe_of IS NOT NULL)
             ORDER BY p.path, p.dupe_no",
        )?;
        let mut rows = q.query([OWNER])?;
        while let Some(r) = rows.next()? {
            at.insert(r.get(0)?, photos.len());
            let setlist: Option<String> = r.get(12)?;
            photos.push(Photo {
                path: r.get(1)?,
                dupe: match r.get(15)? {
                    Some(number) => Some(Dupe {
                        number,
                        made: r.get(16)?,
                    }),
                    None => None,
                },
                size: r.get(2)?,
                fingerprint: r.get::<_, Option<String>>(3)?.filter(|f| !f.is_empty()),
                keywords_read: r.get(4)?,
                flag: r.get(5)?,
                stars: r.get(6)?,
                label: r.get(7)?,
                title: r.get(8)?,
                caption: r.get(9)?,
                notes: r.get(10)?,
                changed: r.get(11)?,
                edit: match setlist {
                    Some(setlist) => Some(Edit {
                        setlist,
                        state: r.get(13)?,
                        changed: r.get(14)?,
                    }),
                    None => None,
                },
                ..Photo::default()
            });
        }
    }
    let mut q = conn.prepare(
        "SELECT pk.photo_id, k.path FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id
         WHERE pk.owner_id = ?1 ORDER BY k.path",
    )?;
    let mut rows = q.query([OWNER])?;
    while let Some(r) = rows.next()? {
        if let Some(&i) = at.get(&r.get(0)?) {
            photos[i].keywords.push(r.get(1)?);
        }
    }
    let mut q = conn.prepare(
        "SELECT photo_id, path, kind, settings, with_setlist, size, mtime_ns, saved_at
         FROM written ORDER BY path",
    )?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        if let Some(&i) = at.get(&r.get(0)?) {
            photos[i].saved.push(Saved {
                path: r.get(1)?,
                kind: r.get(2)?,
                settings: r.get(3)?,
                with_setlist: r.get(4)?,
                size: r.get(5)?,
                mtime_ns: r.get(6)?,
                saved_at: r.get(7)?,
            });
        }
    }
    Ok(Marks {
        photorx_marks: VERSION,
        library: library.path.clone(),
        written: crate::lists::utc_stamp(crate::scan::now_ms()),
        excluded: settings::excluded(conn)?,
        import_dir: import_dir("")?,
        libraries,
        photos,
        layouts: layouts(conn)?,
    })
}

fn layouts(conn: &Connection) -> Result<Vec<Layout>> {
    let mut all: Vec<Layout> = conn
        .prepare("SELECT id, library, name, page, created_at, updated_at FROM layouts ORDER BY id")?
        .query_map([], |r| {
            Ok(Layout {
                id: r.get(0)?,
                library: r.get(1)?,
                name: r.get(2)?,
                page: r.get(3)?,
                created: r.get(4)?,
                changed: r.get(5)?,
                photos: Vec::new(),
                saved: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut photos = conn.prepare(
        "SELECT l.slot, p.path, l.from_layout, p.dupe_no
         FROM layout_photos l LEFT JOIN photos p ON p.id = l.photo_id
         WHERE l.layout_id = ?1 ORDER BY l.rowid",
    )?;
    let mut saved = conn.prepare(
        "SELECT path, size, mtime_ns, saved_at FROM layout_files WHERE layout_id = ?1 ORDER BY path",
    )?;
    for l in &mut all {
        l.photos = photos
            .query_map([l.id], |r| {
                Ok(OnLayout {
                    slot: r.get(0)?,
                    photo: r.get(1)?,
                    layout: r.get(2)?,
                    dupe: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        l.saved = saved
            .query_map([l.id], |r| {
                Ok(Exported {
                    path: r.get(0)?,
                    size: r.get(1)?,
                    mtime_ns: r.get(2)?,
                    saved_at: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(all)
}

/// Whether `marks` has every mark there is in the database, counted apart from
/// [`gather`].
pub fn complete(conn: &Connection, marks: &Marks) -> Result<bool> {
    let rows = |table: &str| -> Result<usize> {
        let sql = format!("SELECT count(*) FROM {table}");
        Ok(conn.query_row(&sql, [], |r| r.get::<_, i64>(0))? as usize)
    };
    let p = &marks.photos;
    Ok(
        rows("decisions")? == p.iter().filter(|p| p.changed.is_some()).count()
            && rows("edits")? == p.iter().filter(|p| p.edit.is_some()).count()
            && rows("photo_keywords")? == p.iter().map(|p| p.keywords.len()).sum::<usize>()
            && rows("photos WHERE dupe_of IS NOT NULL")?
                == p.iter().filter(|p| p.dupe.is_some()).count()
            && rows("layouts")? == marks.layouts.len()
            && rows("layout_photos")?
                == marks.layouts.iter().map(|l| l.photos.len()).sum::<usize>(),
    )
}

/// Write a marks file into `<data>/forgotten/`, and read it back: it is not
/// written until what is on the disk says the same as the database.
pub fn write(data: &Path, marks: &Marks) -> Result<PathBuf> {
    let dir = data.join(FOLDER);
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let library = marks.library.file_name().unwrap_or_default();
    let library = edit::save::sanitize_name(&library.to_string_lossy().to_lowercase());
    let library = match library.trim_start_matches('.') {
        "" => "library",
        l => l,
    };
    let name = format!("{library}-library-{}", crate::backup::today());
    let mut text = serde_json::to_vec_pretty(marks)?;
    text.push(b'\n');
    // A name of its own: an earlier file is never written over.
    let file = loop {
        let file = share::free(&dir, &name, "json");
        match edit::save::write_new(&file, &text) {
            Ok(()) => break file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e).with_context(|| format!("writing {}", file.display())),
        }
    };
    // The folder too, so the name is there after a power cut.
    if let Ok(d) = std::fs::File::open(&dir) {
        let _ = d.sync_all();
    }
    match read(&file) {
        Ok(back) if back == *marks => Ok(file),
        other => {
            let _ = std::fs::remove_file(&file);
            match other {
                Err(e) => Err(e.context("reading the saved file back")),
                Ok(_) => bail!("the saved file did not read back as it was written"),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Reading

pub fn read(file: &Path) -> Result<Marks> {
    let text = std::fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    parse(&text)
}

/// Read a marks file, which may come from anywhere: another computer, or a
/// text editor.
pub fn parse(text: &[u8]) -> Result<Marks> {
    #[derive(Deserialize)]
    struct Kind {
        photorx_marks: u32,
    }
    let kind: Kind =
        serde_json::from_slice(text).context("not a file photoRx saved from a library")?;
    if kind.photorx_marks > VERSION {
        bail!("this file was written by a newer photoRx; update photoRx");
    }
    let mut marks: Marks = serde_json::from_slice(text).context("a damaged file")?;
    marks.excluded = settings::clean_excluded(&marks.excluded).map_err(|e| anyhow::anyhow!(e))?;
    let sane = |p: &str| !p.split('/').any(|part| part == "..");
    if !marks
        .photos
        .iter()
        .all(|p| !p.path.is_empty() && sane(&p.path))
        || !marks.libraries.iter().all(|l| sane(&l.path))
    {
        bail!("a damaged file: a path in it leads outside the library");
    }
    for l in &marks.layouts {
        crate::layout::Page::read(&l.page)
            .with_context(|| format!("a damaged file: the layout {}", l.name))?;
    }
    Ok(marks)
}

/// A marks file, for the list in Settings.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listed {
    pub name: String,
    /// The folder of the library it is of.
    pub library: PathBuf,
    pub written: String,
    /// Photos with marks in it, and how many of those have an edit.
    pub photos: usize,
    pub edits: usize,
    pub layouts: usize,
    pub excluded: Vec<String>,
    /// The libraries inside it.
    pub libraries: Vec<String>,
}

pub fn listed(name: String, m: &Marks) -> Listed {
    Listed {
        name,
        library: m.library.clone(),
        written: m.written.clone(),
        photos: m.photos.iter().filter(|p| p.marked()).count(),
        edits: m.photos.iter().filter(|p| p.edit.is_some()).count(),
        layouts: m.layouts.len(),
        excluded: m.excluded.clone(),
        libraries: m.libraries.iter().map(|l| l.path.clone()).collect(),
    }
}

/// The marks files there are, the newest first. Other files are left out.
pub fn list(data: &Path) -> Vec<Listed> {
    let mut out: Vec<Listed> = std::fs::read_dir(data.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let marks = name.ends_with(".json").then(|| read(&e.path()).ok())??;
            Some(listed(name, &marks))
        })
        .collect();
    out.sort_by(|a, b| (&b.written, &b.name).cmp(&(&a.written, &a.name)));
    out
}

/// The marks file of this name: one in the folder, never a path out of it.
pub fn file(data: &Path, name: &str) -> Option<PathBuf> {
    let plain = !name.contains(['/', '\\']) && !name.starts_with('.') && name.ends_with(".json");
    let file = data.join(FOLDER).join(name);
    (plain && file.is_file()).then_some(file)
}

// ---------------------------------------------------------------------------
// Putting back

/// How far putting back has come, or how it went.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    /// The marks file's name.
    pub file: String,
    pub photos: usize,
    pub found: usize,
    /// Once it is over: the photos that were not found, by path.
    pub missing: Option<Vec<String>>,
}

/// Get ready to put the marks of `file` back into the library whose database
/// is in `home`. `at` is where the marks' library is in that index.
pub fn begin(home: &Path, file: &str, marks: &Marks, at: &str) -> Result<()> {
    std::fs::create_dir_all(home)?;
    let into = home.join(RESTORING);
    if into.exists() {
        bail!("marks are still being put back into this library");
    }
    let tmp = home.join("restoring.partial");
    clear(&tmp);
    {
        let mut conn = db::open(&tmp)?;
        db::ensure_root_folder(&conn)?;
        let tx = conn.transaction()?;
        for (key, value) in [("file", file), ("at", at)] {
            tx.execute(
                "INSERT INTO settings (owner_id, key, value) VALUES (?1, ?2, ?3)",
                params![OWNER, key, value],
            )?;
        }
        let total = marks.photos.iter().filter(|p| p.marked()).count();
        tx.execute(
            "INSERT INTO settings (owner_id, key, value) VALUES (?1, 'total', ?2)",
            params![OWNER, total.to_string()],
        )?;
        for p in &marks.photos {
            add(&tx, p, at)?;
        }
        add_layouts(&tx, &marks.layouts, at)?;
        tx.commit()?;
        // One file, to be renamed into place whole.
        conn.execute_batch("PRAGMA journal_mode = DELETE")?;
    }
    std::fs::rename(&tmp, &into)?;
    Ok(())
}

/// Remove a database and what SQLite keeps beside it.
fn clear(db: &Path) {
    for end in ["", "-wal", "-shm", "-journal"] {
        let mut name = db.as_os_str().to_owned();
        name.push(end);
        let _ = std::fs::remove_file(name);
    }
}

fn add(tx: &Connection, p: &Photo, at: &str) -> Result<()> {
    let path = match db::is_loose(&p.path) {
        true => p.path.clone(),
        false => view::full(at, &p.path),
    };
    let print = p.fingerprint.as_deref().and_then(unhex);
    if let Some(d) = &p.dupe {
        let of: Option<i64> = tx
            .query_row(
                "SELECT id FROM photos WHERE path = ?1 AND dupe_of IS NULL",
                [&path],
                |r| r.get(0),
            )
            .optional()?;
        // Its photo is taken out of a file someone edited: nothing to add it to.
        let Some(of) = of else { return Ok(()) };
        let id = db::add_dupe(tx, of, Some(d.number), d.made)?;
        return add_marks(tx, id, p);
    }
    // The same path twice, in a file someone edited: the first counts.
    let added = tx.execute(
        "INSERT OR IGNORE INTO photos (folder_id, path, name, kind, size, mtime_ns, fingerprint,
                                       first_seen, last_seen, keywords_read)
         SELECT id, ?1, ?2, '', ?3, 0, ?4, 0, 0, ?5 FROM folders WHERE path = ''",
        params![
            path,
            path.rsplit('/').next().unwrap_or(&path),
            p.size,
            print,
            p.keywords_read
        ],
    )?;
    if added == 0 {
        return Ok(());
    }
    add_marks(tx, tx.last_insert_rowid(), p)
}

/// What the file says of the photo, for its row `id`.
fn add_marks(tx: &Connection, id: i64, p: &Photo) -> Result<()> {
    if let Some(changed) = p.changed {
        tx.execute(
            "INSERT INTO decisions (owner_id, photo_id, flag, rating, color, title, caption,
                                    notes, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                OWNER,
                id,
                p.flag.clamp(-1, 1),
                p.stars.clamp(0, 5),
                p.label.as_deref().filter(|l| db::COLORS.contains(l)),
                p.title,
                p.caption,
                p.notes,
                changed
            ],
        )?;
    }
    if let Some(e) = &p.edit {
        tx.execute(
            "INSERT INTO edits (owner_id, photo_id, setlist, state, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![OWNER, id, e.setlist, e.state, e.changed],
        )?;
    }
    db::add_keywords(tx, id, &p.keywords)?;
    for s in &p.saved {
        db::record_written(
            tx,
            &db::Written {
                path: s.path.clone(),
                photo_id: id,
                kind: s.kind.clone(),
                settings: s.settings.clone(),
                with_setlist: s.with_setlist,
                size: s.size,
                mtime_ns: s.mtime_ns,
                saved_at: s.saved_at,
            },
        )?;
    }
    Ok(())
}

fn add_layouts(tx: &Connection, layouts: &[Layout], at: &str) -> Result<()> {
    for l in layouts {
        tx.execute(
            "INSERT OR IGNORE INTO layouts (id, library, name, page, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                l.id,
                view::full(at, &l.library),
                l.name,
                l.page,
                l.created,
                l.changed
            ],
        )?;
    }
    for l in layouts {
        for p in &l.photos {
            let path = p.photo.as_ref().map(|p| match db::is_loose(p) {
                true => p.clone(),
                false => view::full(at, p),
            });
            tx.execute(
                "INSERT OR IGNORE INTO layout_photos
                     (layout_id, slot, photo_id, from_layout)
                 VALUES (?1, ?2, (SELECT id FROM photos WHERE path = ?3 AND dupe_no IS ?5),
                         (SELECT id FROM layouts WHERE id = ?4))",
                params![l.id, p.slot, path, p.layout, p.dupe],
            )?;
        }
        for f in &l.saved {
            tx.execute(
                "INSERT OR IGNORE INTO layout_files (path, layout_id, size, mtime_ns, saved_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![f.path, l.id, f.size, f.mtime_ns, f.saved_at],
            )?;
        }
    }
    Ok(())
}

/// The layouts, once no more of their photos will turn up. One that did not is
/// kept in the index as missing, so its layout names it, and has it again should
/// it come back.
fn put_layouts(tx: &Connection) -> Result<()> {
    let lost: Vec<(i64, String)> = tx
        .prepare(
            "SELECT id, path FROM i.photos
             WHERE id IN (SELECT coalesce(p.dupe_of, p.id) FROM i.layout_photos l
                          JOIN i.photos p ON p.id = l.photo_id)
               AND id NOT IN (SELECT inner_id FROM pair)",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, path) in lost {
        // A project from outside the library: its folder's row is '/'.
        let folder = match db::is_loose(&path) {
            true => db::LOOSE_FOLDER,
            false => path.rsplit_once('/').map_or("", |(f, _)| f),
        };
        if db::is_loose(&path) {
            tx.execute(
                "INSERT INTO main.folders (path, parent_id, last_seen)
                 SELECT ?1, NULL, 0 WHERE NOT EXISTS (SELECT 1 FROM main.folders WHERE path = ?1)",
                [folder],
            )?;
        } else {
            db::ensure_folder(tx, folder)?;
        }
        let added = tx.execute(
            "INSERT OR IGNORE INTO main.photos (folder_id, path, name, kind, size, mtime_ns,
                 fingerprint, first_seen, last_seen, missing_since, keywords_read)
             SELECT f.id, p.path, p.name, p.kind, p.size, 0, p.fingerprint, 0, 0, ?3, p.keywords_read
             FROM i.photos p JOIN main.folders f ON f.path = ?2 WHERE p.id = ?1",
            params![id, folder, crate::scan::now_ms()],
        )?;
        // Another photo is at that path now: this one's place stays empty.
        if added > 0 {
            tx.execute(
                "INSERT INTO pair VALUES (?1, ?2)",
                [id, tx.last_insert_rowid()],
            )?;
        }
    }
    share::pair_dupes(tx)?;
    share::bring_layouts(tx, "")?;
    // Its photos' rows go with the rest of the file.
    tx.execute_batch("DELETE FROM i.layouts")?;
    Ok(())
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    (0..32)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok())
        .collect()
}

/// Where in the index the marks waiting to be put back belong.
pub fn place(home: &Path) -> Result<String> {
    let conn = Connection::open_with_flags(
        home.join(RESTORING),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    Ok(
        conn.query_row("SELECT value FROM settings WHERE key = 'at'", [], |r| {
            r.get(0)
        })?,
    )
}

/// Whether marks are waiting to be put back into the library in `home`.
pub fn waiting(home: &Path) -> bool {
    home.join(RESTORING).is_file()
}

/// Put back the marks of the photos that are there by now. With `last`, there
/// is nothing more to wait for: say which were not found, and be done.
pub fn put_back(index: &Path, home: &Path, last: bool) -> Result<Progress> {
    let file = home.join(RESTORING);
    let mut conn = db::open(index)?;
    conn.execute("ATTACH ?1 AS i", [file.to_string_lossy()])?;
    let progress = put_back_some(&mut conn, last)?;
    conn.execute("DETACH i", [])?;
    if last {
        clear(&file);
    }
    Ok(progress)
}

fn put_back_some(conn: &mut Connection, last: bool) -> Result<Progress> {
    let kept = |conn: &Connection, key: &str| -> Result<String> {
        Ok(
            conn.query_row("SELECT value FROM i.settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })?,
        )
    };
    let (name, at) = (kept(conn, "file")?, kept(conn, "at")?);
    let total: usize = kept(conn, "total")?.parse()?;

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    pair(&tx)?;
    // Its file's own keywords, read in anew, are not marks: the photo gets
    // those it had. Unless someone has been at it since.
    tx.execute(
        "DELETE FROM main.photo_keywords WHERE photo_id IN
             (SELECT outer_id FROM pair JOIN i.photos p ON p.id = inner_id
              WHERE p.keywords_read IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM main.decisions d WHERE d.photo_id = outer_id))",
        [],
    )?;
    tx.execute_batch(
        "DROP TABLE IF EXISTS temp.placed;
         CREATE TEMP TABLE placed AS SELECT inner_id AS id FROM pair;",
    )?;
    // A photo on one that was not found is named as such below, and has its marks
    // here as a missing one.
    if last {
        put_layouts(&tx)?;
    }
    share::merge_marks(&tx)?;
    // Placed once: a mark taken off again after this is not put back twice.
    for table in ["decisions", "edits", "photo_keywords", "written"] {
        tx.execute(
            &format!("DELETE FROM i.{table} WHERE photo_id IN (SELECT id FROM placed)"),
            [],
        )?;
    }
    // One on a layout is looked for again at the end, when the layouts come; its
    // file's keywords stay as they are by then.
    tx.execute_batch(
        "UPDATE i.photos SET keywords_read = NULL WHERE id IN (SELECT id FROM placed);
         DELETE FROM i.photos WHERE id IN (SELECT id FROM placed)
             AND id NOT IN (SELECT photo_id FROM i.layout_photos WHERE photo_id IS NOT NULL)
             AND id NOT IN (SELECT d.dupe_of FROM i.photos d
                            JOIN i.layout_photos l ON l.photo_id = d.id WHERE d.dupe_of IS NOT NULL);",
    )?;
    tx.execute_batch("DROP TABLE placed")?;

    let left: Vec<String> = tx
        .prepare(
            // The folder's path and the name: a dupe is called by its own.
            "SELECT rtrim(p.path, replace(p.path, '/', '')) || p.name FROM i.photos p
             WHERE EXISTS (SELECT 1 FROM i.edits e WHERE e.photo_id = p.id)
                OR EXISTS (SELECT 1 FROM i.photo_keywords k WHERE k.photo_id = p.id)
                OR EXISTS (SELECT 1 FROM i.decisions d WHERE d.photo_id = p.id
                           AND (flag <> 0 OR rating <> 0 OR color IS NOT NULL
                                OR title IS NOT NULL OR caption IS NOT NULL
                                OR notes IS NOT NULL))
             ORDER BY p.path",
        )?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let progress = Progress {
        file: name,
        photos: total,
        found: total.saturating_sub(left.len()),
        missing: last.then(|| {
            left.iter()
                .map(|p| view::short(&at, p).unwrap_or(p).to_string())
                .collect()
        }),
    };
    if last {
        tx.execute(
            "INSERT OR REPLACE INTO main.settings (owner_id, key, value)
             VALUES (?1, 'restored', ?2)",
            params![OWNER, serde_json::to_string(&progress)?],
        )?;
    }
    tx.commit()?;
    Ok(progress)
}

/// Fill `temp.pair` with the photos of `i` that are here: at their path, with
/// their size; or anywhere, by fingerprint.
fn pair(tx: &Connection) -> Result<()> {
    tx.execute_batch(share::PAIR)?;
    // Projects from outside the library have no scan to find them.
    let loose: Vec<(String, i64)> = tx
        .prepare("SELECT path, size FROM i.photos WHERE substr(path, 1, 1) = '/'")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (path, size) in loose {
        if let Ok((now, mtime_ns)) = edit::save::stamp(Path::new(&path))
            && now == size
        {
            let name = path.rsplit('/').next().unwrap_or(&path);
            db::open_loose(tx, &path, name, size, mtime_ns)?;
        }
    }
    tx.execute(
        "INSERT INTO pair SELECT p.id, o.id FROM i.photos p
         CROSS JOIN main.photos o ON o.path = p.path AND o.size = p.size
         WHERE o.missing_since IS NULL AND o.dupe_of IS NULL AND p.dupe_of IS NULL
           AND (o.fingerprint IS NULL OR p.fingerprint IS NULL OR o.fingerprint = p.fingerprint)",
        [],
    )?;
    // Copies have one fingerprint: one of the same name first, and each photo
    // here is given to one.
    let candidates: Vec<(i64, i64)> = tx
        .prepare(
            "SELECT p.id, o.id FROM i.photos p
             CROSS JOIN main.photos o ON o.fingerprint = p.fingerprint
             WHERE o.missing_since IS NULL AND o.dupe_of IS NULL AND p.dupe_of IS NULL
               AND p.id NOT IN (SELECT inner_id FROM pair)
               AND o.id NOT IN (SELECT outer_id FROM pair)
             ORDER BY o.name <> p.name, p.id, o.id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let (mut from, mut to) = (HashSet::new(), HashSet::new());
    for (a, b) in candidates {
        if !from.contains(&a) && !to.contains(&b) {
            from.insert(a);
            to.insert(b);
            tx.execute("INSERT INTO pair VALUES (?1, ?2)", [a, b])?;
        }
    }
    share::pair_dupes(tx)
}

/// How the last one went, until the page says it was read.
pub fn restored(conn: &Connection) -> Result<Option<Progress>> {
    let kept: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE owner_id = ?1 AND key = 'restored'",
            [OWNER],
            |r| r.get(0),
        )
        .optional()?;
    Ok(kept.and_then(|v| serde_json::from_str(&v).ok()))
}

pub fn restored_read(conn: &Connection) -> Result<()> {
    conn.execute(
        "DELETE FROM settings WHERE owner_id = ?1 AND key = 'restored'",
        [OWNER],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
