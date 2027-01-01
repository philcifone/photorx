//! The photos in view, out of photoRx (0.14.0, `docs/briefs/release-0.14.0.md`
//! slice 1; SPEC 9): XMP sidecars into the data folder, and lists to
//! download, CSV or JSON.
//!
//! Both say only what photoRx knows about a photo: the decisions, the title,
//! caption and keywords, and what the header pass read. Notes are private
//! and never go out (D-66).
//!
//! Sidecars go to `<data>/xmp/`, mirroring the library, named
//! `<file name>.xmp` (D-4, D-13); never beside the photos. That folder is
//! photoRx's own, so it is kept matching: a photo with nothing to say has
//! its old sidecar there removed.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Component, Path, PathBuf};

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::db::{self, Described};

/// The sidecar format's version (`photorx:Version`).
pub const SIDECAR_VERSION: u32 = 1;
/// The list format's version (`photorx_list` in JSON; SPEC 9 for CSV).
pub const LIST_VERSION: u32 = 1;
/// photoRx's own XMP namespace, for what no standard field says.
const NS: &str = "https://github.com/philcifone/photorx/xmp/1.0/";

/// One photo as the lists and sidecars see it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Listed {
    /// Relative to the library.
    pub path: String,
    pub name: String,
    /// `pick`, `reject`, or None.
    pub flag: Option<&'static str>,
    pub stars: u8,
    pub color: Option<String>,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub keywords: Vec<String>,
    /// `YYYY-MM-DD HH:MM:SS`, the camera's local time.
    pub taken: Option<String>,
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub shutter: Option<String>,
    pub aperture: Option<f64>,
    pub iso: Option<i64>,
    pub focal_mm: Option<f64>,
    /// As shown, after the orientation.
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub edited: bool,
    pub missing: bool,
    /// A dupe: named in a list by `name`, and without a sidecar.
    #[serde(skip)]
    pub dupe: bool,
}

/// The photos `ids`, in that order; ids not in the library are left out.
pub fn load(conn: &Connection, ids: &[i64]) -> Result<Vec<Listed>> {
    let mut q = conn.prepare_cached(
        "SELECT p.path, p.name, p.missing_since IS NOT NULL, p.taken_at, p.make, p.model,
                p.lens, p.shutter, p.aperture, p.iso, p.focal_mm, p.width, p.height,
                p.orientation, coalesce(d.flag, 0), coalesce(d.rating, 0), d.color,
                e.photo_id IS NOT NULL, p.dupe_of IS NOT NULL
         FROM photos p
         LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
         LEFT JOIN edits e ON e.photo_id = p.id AND e.owner_id = ?2
         WHERE p.id = ?1",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let row = q
            .query_row(params![id, db::OWNER], |r| {
                let (w, h): (Option<i64>, Option<i64>) = (r.get(11)?, r.get(12)?);
                // EXIF orientations 5 to 8 turn the picture a quarter.
                let turned = matches!(r.get::<_, Option<i64>>(13)?, Some(5..=8));
                let flag: i64 = r.get(14)?;
                Ok(Listed {
                    path: r.get(0)?,
                    name: r.get(1)?,
                    missing: r.get(2)?,
                    taken: r.get(3)?,
                    camera: crate::find::camera_name(
                        r.get::<_, Option<String>>(4)?.as_deref(),
                        r.get::<_, Option<String>>(5)?.as_deref(),
                    ),
                    lens: r
                        .get::<_, Option<String>>(6)?
                        .filter(|l| !l.trim().is_empty()),
                    shutter: r.get(7)?,
                    aperture: r.get(8)?,
                    iso: r.get(9)?,
                    focal_mm: r.get(10)?,
                    width: if turned { h } else { w },
                    height: if turned { w } else { h },
                    flag: match flag {
                        1 => Some("pick"),
                        -1 => Some("reject"),
                        _ => None,
                    },
                    stars: r.get::<_, i64>(15)?.clamp(0, 5) as u8,
                    color: r.get(16)?,
                    edited: r.get(17)?,
                    dupe: r.get(18)?,
                    ..Listed::default()
                })
            })
            .optional()?;
        if let Some(mut l) = row {
            let d = db::described(conn, id)?;
            l.title = d.title.filter(|t| !t.is_empty());
            l.caption = d.caption.filter(|c| !c.is_empty());
            l.keywords = d.keywords;
            out.push(l);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// XMP sidecars

/// The sidecar for `l`, or None when it has nothing to say.
pub fn sidecar(l: &Listed) -> Option<String> {
    let mut props = String::new();
    if l.stars > 0 {
        let _ = writeln!(props, "   <xmp:Rating>{}</xmp:Rating>", l.stars);
    }
    if let Some(c) = &l.color {
        let _ = writeln!(props, "   <xmp:Label>{}</xmp:Label>", crate::xmp::escape(c));
    }
    if let Some(f) = l.flag {
        let n = if f == "pick" { 1 } else { -1 };
        let _ = writeln!(props, "   <photorx:Flag>{n}</photorx:Flag>");
    }
    // Title, caption and keywords as an export carries them (xmp.rs).
    let described = Described {
        title: l.title.clone(),
        caption: l.caption.clone(),
        notes: None,
        keywords: l.keywords.clone(),
    };
    props.push_str(&crate::xmp::properties(&described, &|_| false));
    if props.is_empty() {
        return None;
    }
    Some(format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"photoRx {version}\">\n \
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n  \
         <rdf:Description rdf:about=\"\"\n    \
         xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"\n    \
         xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n    \
         xmlns:lr=\"http://ns.adobe.com/lightroom/1.0/\"\n    \
         xmlns:photorx=\"{NS}\">\n   \
         <photorx:Version>{SIDECAR_VERSION}</photorx:Version>\n\
         {props}  </rdf:Description>\n </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>\n",
        version = env!("CARGO_PKG_VERSION"),
    ))
}

/// What writing sidecars did.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct SidecarCounts {
    /// Sidecars written (new or brought up to date).
    pub written: usize,
    /// Old sidecars of ours removed: the photo has nothing to say now.
    pub removed: usize,
    /// Photos with nothing to say and no sidecar.
    pub empty: usize,
    /// Photos whose file is missing: left alone.
    pub missing: usize,
    /// The first few failures, "path: reason".
    pub errors: Vec<String>,
}

/// Where `rel`'s sidecar goes under `root`; None for a path that would
/// leave it (an absolute path or `..`), which the index never holds.
fn sidecar_path(root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = Path::new(rel);
    if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    let mut name = rel.file_name()?.to_os_string();
    name.push(".xmp");
    Some(root.join(rel).with_file_name(name))
}

/// Write `text` to `path` whole: into a hidden file beside it, then renamed
/// over it, so a reader sees the old sidecar or the new one, never half.
fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Failures listed; the rest are only counted in `written` falling short.
const ERRORS_SHOWN: usize = 20;

/// Write the sidecars of `photos` under `root` (`<data>/xmp`).
pub fn write_sidecars(root: &Path, photos: &[Listed]) -> SidecarCounts {
    let mut n = SidecarCounts::default();
    // A sidecar is of a file, and says what the photo itself has.
    for l in photos.iter().filter(|l| !l.dupe) {
        if l.missing {
            n.missing += 1;
            continue;
        }
        let Some(path) = sidecar_path(root, &l.path) else {
            continue;
        };
        let result = match sidecar(l) {
            // Unchanged: left as it is, so its date says when it last changed.
            Some(text) if fs::read_to_string(&path).ok().as_deref() == Some(&text) => {
                n.written += 1;
                Ok(())
            }
            Some(text) => write_whole(&path, &text).map(|()| n.written += 1),
            None => match fs::remove_file(&path) {
                Ok(()) => {
                    n.removed += 1;
                    Ok(())
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    n.empty += 1;
                    Ok(())
                }
                Err(e) => Err(e),
            },
        };
        if let Err(e) = result
            && n.errors.len() < ERRORS_SHOWN
        {
            n.errors.push(format!("{}: {e}", l.path));
        }
    }
    n
}

// ---------------------------------------------------------------------------
// Lists

/// The columns, in order (SPEC 9; version 1). A later version only adds.
pub const COLUMNS: [&str; 19] = [
    "path", "name", "flag", "stars", "color", "title", "caption", "keywords", "taken", "camera",
    "lens", "shutter", "aperture", "iso", "focal_mm", "width", "height", "edited", "missing",
];

/// One CSV field, quoted when it must be (RFC 4180).
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// A number without a trailing `.0` (`5.6`, `23`).
fn num(v: f64) -> String {
    let s = format!("{v}");
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

/// The photos as CSV: a header row, then one row per photo.
pub fn csv(photos: &[Listed]) -> String {
    let mut out = COLUMNS.join(",");
    out.push_str("\r\n");
    for l in photos {
        let opt = |v: &Option<String>| v.clone().unwrap_or_default();
        let fields = [
            l.path.clone(),
            l.name.clone(),
            l.flag.unwrap_or("").to_string(),
            l.stars.to_string(),
            opt(&l.color),
            opt(&l.title),
            opt(&l.caption),
            l.keywords.join("; "),
            opt(&l.taken),
            opt(&l.camera),
            opt(&l.lens),
            opt(&l.shutter),
            l.aperture.map(num).unwrap_or_default(),
            l.iso.map(|v| v.to_string()).unwrap_or_default(),
            l.focal_mm.map(num).unwrap_or_default(),
            l.width.map(|v| v.to_string()).unwrap_or_default(),
            l.height.map(|v| v.to_string()).unwrap_or_default(),
            l.edited.to_string(),
            l.missing.to_string(),
        ];
        let row: Vec<String> = fields.iter().map(|f| csv_field(f)).collect();
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    out
}

/// The photos as JSON: `{"photorx_list": 1, "exported": ..., "photos": [...]}`.
pub fn json(photos: &[Listed], exported: &str) -> String {
    #[derive(Serialize)]
    struct List<'a> {
        photorx_list: u32,
        exported: &'a str,
        photos: &'a [Listed],
    }
    serde_json::to_string_pretty(&List {
        photorx_list: LIST_VERSION,
        exported,
        photos,
    })
    .unwrap_or_default()
}

/// A Unix time in milliseconds as UTC, `2026-12-06T18:20:05Z`. Days to a
/// date by Howard Hinnant's `civil_from_days`, which needs no calendar
/// library: shift the era to start in March, so the leap day falls last.
pub fn utc_stamp(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo() -> Listed {
        Listed {
            path: "Trips/2026/DSCF0001.RAF".into(),
            name: "DSCF0001.RAF".into(),
            flag: Some("pick"),
            stars: 3,
            color: Some("green".into()),
            title: Some("Gate, \"north\"".into()),
            keywords: vec!["travel/dc".into(), "night".into()],
            aperture: Some(5.6),
            focal_mm: Some(23.0),
            ..Listed::default()
        }
    }

    #[test]
    fn a_sidecar_says_the_decisions_and_never_notes() {
        let s = sidecar(&photo()).unwrap();
        for want in [
            "<xmp:Rating>3</xmp:Rating>",
            "<xmp:Label>green</xmp:Label>",
            "<photorx:Flag>1</photorx:Flag>",
            "<photorx:Version>1</photorx:Version>",
            "Gate, &quot;north&quot;",
            "<rdf:li>travel|dc</rdf:li>",
        ] {
            assert!(s.contains(want), "{want} missing from\n{s}");
        }
        assert!(!s.contains("Notes"));
        // A photo with nothing to say has no sidecar.
        assert_eq!(sidecar(&Listed::default()), None);
    }

    #[test]
    fn sidecars_mirror_the_library_and_follow_the_photo() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("xmp");
        let mut p = photo();
        let n = write_sidecars(&root, std::slice::from_ref(&p));
        assert_eq!(n.written, 1);
        let file = root.join("Trips/2026/DSCF0001.RAF.xmp");
        assert!(fs::read_to_string(&file).unwrap().contains("Rating>3<"));
        // Nothing to say now: our old sidecar goes.
        p = Listed {
            path: p.path,
            ..Listed::default()
        };
        let n = write_sidecars(&root, std::slice::from_ref(&p));
        assert_eq!((n.written, n.removed), (0, 1));
        assert!(!file.exists());
        // A missing photo is left alone; a path out of the folder is refused.
        p.missing = true;
        assert_eq!(write_sidecars(&root, &[p]).missing, 1);
        assert_eq!(sidecar_path(&root, "../x.jpg"), None);
        assert_eq!(sidecar_path(&root, "/etc/x.jpg"), None);
    }

    #[test]
    fn lists_read_as_csv_and_json() {
        let csv = csv(&[photo()]);
        let mut lines = csv.lines();
        assert_eq!(lines.next().unwrap(), COLUMNS.join(","));
        assert_eq!(
            lines.next().unwrap(),
            "Trips/2026/DSCF0001.RAF,DSCF0001.RAF,pick,3,green,\"Gate, \"\"north\"\"\",,\
             travel/dc; night,,,,,5.6,,23,,,false,false"
        );
        let v: serde_json::Value = serde_json::from_str(&json(&[photo()], "2026-12-06")).unwrap();
        assert_eq!(v["photorx_list"], 1);
        assert_eq!(v["photos"][0]["keywords"][1], "night");
        assert_eq!(v["photos"][0]["color"], "green");
        assert!(v["photos"][0]["caption"].is_null());
        // Every column is a field of the JSON too, by the same name.
        let fields = v["photos"][0].as_object().unwrap();
        assert!(COLUMNS.iter().all(|c| fields.contains_key(*c)));
        assert_eq!(fields.len(), COLUMNS.len());
    }

    #[test]
    fn utc_stamps_read_as_dates() {
        assert_eq!(utc_stamp(0), "1970-01-01T00:00:00Z");
        // 2024-02-29, a leap day, at 12:34:56.
        assert_eq!(utc_stamp(1_709_210_096_000), "2024-02-29T12:34:56Z");
        assert_eq!(utc_stamp(1_796_515_200_000), "2026-12-06T00:00:00Z");
    }

    #[test]
    fn load_reads_the_database_in_the_order_asked() {
        let conn = db::open_in_memory().unwrap();
        let folder: i64 = conn
            .query_row(
                "INSERT INTO folders (path, last_seen) VALUES ('', 0) RETURNING id",
                [],
                |r| r.get(0),
            )
            .unwrap();
        for (id, name, orientation) in [(1, "a.jpg", 1), (2, "b.jpg", 6)] {
            conn.execute(
                "INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen,
                 last_seen, width, height, orientation)
                 VALUES (?1, ?2, ?3, ?3, 'jpeg', 1, 0, 0, 0, 600, 400, ?4)",
                params![id, folder, name, orientation],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO decisions (photo_id, flag, rating, notes, updated_at)
             VALUES (2, -1, 0, 'private', 0)",
            [],
        )
        .unwrap();
        let l = load(&conn, &[2, 9, 1]).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].name.as_str(), l[0].flag), ("b.jpg", Some("reject")));
        // Turned a quarter: shown taller than wide.
        assert_eq!((l[0].width, l[0].height), (Some(400), Some(600)));
        assert_eq!((l[1].width, l[1].height), (Some(600), Some(400)));
    }
}
