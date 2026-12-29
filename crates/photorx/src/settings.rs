//! Settings that follow the user between devices (SPEC D-23): how culling
//! behaves, whether backups run. Display preferences (theme, info panel)
//! are per device and stay in the browser.
//!
//! Two homes (D-41): what describes a library (`LIBRARY_KEYS`: its
//! excluded folders) is kept in that library's database, one row per key
//! in the `settings` table, values as JSON; everything else is the user's
//! and lives in `config.toml`'s `[settings]`, the same for every library.
//! A setting nobody has changed is not stored, so changing a default in a
//! later version reaches everyone who never touched it.

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::config::Config;
use crate::db::OWNER;
use crate::view;

/// Settings kept with each library, in its database. The rest are in
/// `config.toml`.
const LIBRARY_KEYS: &[&str] = &["excluded", "import_dir"];

fn library_key(k: &str) -> bool {
    LIBRARY_KEYS.contains(&k)
}

/// Every setting, with its default. Field names are the stored keys and
/// the JSON the GUI sees; renaming one needs a migration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Move to the next photo after a flag, star or color.
    pub auto_advance: bool,
    /// Make a daily copy of the database (SPEC D-24).
    pub backups: bool,
    /// Where exports go (SPEC D-30): an absolute path inside the server
    /// user's home, outside the library. None: `<data>/exports`.
    pub export_dir: Option<String>,
    /// Where the desktop app saves downloads (0.14.0, D-74): an absolute
    /// path inside the home folder. None: the system's Downloads folder.
    /// A browser keeps its own download folder and never reads this.
    pub downloads_dir: Option<String>,
    /// What a double tap does in the loupe (D-34).
    pub double_tap: DoubleTap,
    /// Folders left out of the library (D-38), relative to it: never
    /// scanned, their photos hidden, their decisions kept.
    pub excluded: Vec<String>,
    /// The grid's order (0.4.0; option A, Phil, 2026-12-01: a setting
    /// that follows you, under Culling).
    pub order: Order,
    /// The file kinds whose thumbnails wear a label (0.4.0; Phil,
    /// 2026-12-01: top right, over the photo, one switch per kind).
    /// The projects by default (GLRX, PHRX, SNRX), since a project and
    /// its export look alike.
    pub labels: Vec<String>,
    /// Show the files of one shot (same folder, same name, any type: a RAF
    /// and its JPEG) as one cell, decided together (D-22, D-46).
    pub stacks: bool,
    /// Show frames shot in a quick run as one cell, opened into compare
    /// (D-46).
    pub bursts: bool,
    /// What Export saves an edit as, on every device. None until chosen, and
    /// the app saves nothing until it is.
    pub save_format: Option<SaveFormat>,
    /// What the canvas's size is shown in.
    pub paper_unit: PaperUnit,
    /// The folder Import makes a shoot's folder in, relative to the library:
    /// the last one used. None: the library itself.
    pub import_dir: Option<String>,
}

/// Inches or centimeters; any other value is refused.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaperUnit {
    #[default]
    In,
    Cm,
}

/// A format Export can save, by its extension-like name ("phrx", "jpeg").
/// Stored as that name; any other value is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SaveFormat {
    Phrx,
    Tiff,
    Png,
    Jpeg,
    Webp,
    Avif,
    Dng,
}

/// The order photos are listed in: by capture date, oldest or newest
/// first (Phil, 2026-12-01: date only; a name order was tried and taken
/// out before release). Photos with no capture date go last either way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    #[default]
    Oldest,
    Newest,
}

impl Order {
    /// The ORDER BY clause over `photos p`: one of two fixed strings,
    /// never built from what the browser sent.
    pub fn sql(self) -> &'static str {
        match self {
            Order::Oldest => "p.taken_at IS NULL, p.taken_at, p.name, p.id",
            Order::Newest => "p.taken_at IS NULL, p.taken_at DESC, p.name DESC, p.id DESC",
        }
    }
}

/// The double tap's action (D-34): a flag, a star rating or a color label.
/// It toggles, like the key it stands for. Stored as its name ("star3");
/// any other value is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoubleTap {
    Pick,
    Reject,
    Star1,
    Star2,
    Star3,
    Star4,
    Star5,
    Red,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            // Off: marking a photo stays put unless asked (Shift advances
            // once). Phil's call to flip.
            auto_advance: false,
            backups: true,
            export_dir: None,
            downloads_dir: None,
            double_tap: DoubleTap::Pick,
            excluded: Vec::new(),
            order: Order::Oldest,
            labels: vec!["glrx".into(), "phrx".into(), "snrx".into()],
            stacks: true,
            bursts: true,
            save_format: None,
            paper_unit: PaperUnit::In,
            import_dir: None,
        }
    }
}

/// Tidy a list of excluded folders: each a relative path inside the
/// library ("2024/trip", no leading or trailing slash, no "." or ".."),
/// sorted, and none inside another (excluding a folder covers its
/// subfolders). The library itself cannot be excluded.
pub fn clean_excluded(paths: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for p in paths {
        let p = p.trim_matches('/');
        if p.is_empty() {
            return Err("the library itself cannot be excluded".into());
        }
        if p.split('/').any(|c| c.is_empty() || c == "." || c == "..") || p.contains('\0') {
            return Err(format!("not a folder in the library: {p}"));
        }
        out.push(p.to_string());
    }
    out.sort();
    out.dedup();
    // Sorted, a folder comes right before the folders inside it.
    let mut kept: Vec<String> = Vec::new();
    for p in out {
        if !kept.last().is_some_and(|k| p.starts_with(&format!("{k}/"))) {
            kept.push(p);
        }
    }
    Ok(kept)
}

/// What is stored, from both homes, as JSON values by key, for the library
/// at `view` in the index: its folders are relative to it.
fn stored(conn: &Connection, cfg: &Config, view: &str) -> Result<Vec<(String, Value)>> {
    let mut out = Vec::new();
    for (k, v) in &cfg.settings {
        // Import's folder was kept for all libraries at once before 0.19.2:
        // that one serves until this library has its own.
        if (!library_key(k) || k == "import_dir")
            && let Ok(mut v) = serde_json::to_value(v)
        {
            // It was relative to the outer library, if this one is inside.
            if k == "import_dir" && !view.is_empty() {
                match v.as_str().and_then(|d| view::short(view, d)) {
                    Some(d) => v = d.into(),
                    None => continue,
                }
            }
            out.push((k.clone(), v));
        }
    }
    let mine = import_key(view);
    let mut q = conn.prepare("SELECT key, value FROM settings WHERE owner_id = ?1")?;
    for row in q.query_map([OWNER], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (mut key, value) = row?;
        // Import's folder is each library's own, relative to it.
        if key == mine {
            key = "import_dir".into();
        } else if key == "import_dir" {
            continue;
        }
        // A value that no longer parses (a hand edit) is left out, so it
        // falls back to its default below.
        if library_key(&key)
            && let Ok(mut v) = serde_json::from_str::<Value>(&value)
        {
            // One list for all who share the index; this library's part.
            if key == "excluded"
                && let Ok(all) = serde_json::from_value::<Vec<String>>(v.clone())
            {
                v = all
                    .iter()
                    .filter_map(|e| view::short(view, e))
                    .filter(|e| !e.is_empty())
                    .collect();
            }
            out.push((key, v));
        }
    }
    Ok(out)
}

/// The key Import's folder is kept under, for the library at `view` in the
/// index.
pub fn import_key(view: &str) -> String {
    match view {
        "" => "import_dir".into(),
        v => format!("import_dir:{v}"),
    }
}

/// Every excluded folder of the index, in full.
pub fn excluded(conn: &Connection) -> Result<Vec<String>> {
    let v: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE owner_id = ?1 AND key = 'excluded'",
            [OWNER],
            |r| r.get(0),
        )
        .optional()?;
    Ok(v.and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default())
}

/// Replace them, tidied (`clean_excluded`).
pub fn set_excluded(conn: &Connection, all: &[String]) -> Result<(), String> {
    let all = clean_excluded(all)?;
    set(conn, "excluded", &serde_json::json!(all)).map_err(|e| e.to_string())
}

/// Import's folder for the library at `view`, unless it has one.
pub fn keep_import_dir(conn: &Connection, view: &str, dir: Option<&str>) -> rusqlite::Result<()> {
    if let Some(dir) = dir {
        conn.execute(
            "INSERT OR IGNORE INTO settings (owner_id, key, value) VALUES (?1, ?2, ?3)",
            params![OWNER, import_key(view), serde_json::json!(dir).to_string()],
        )?;
    }
    Ok(())
}

fn set(conn: &Connection, key: &str, value: &Value) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO settings (owner_id, key, value) VALUES (?1, ?2, ?3)
         ON CONFLICT (owner_id, key) DO UPDATE SET value = excluded.value",
        params![OWNER, key, value.to_string()],
    )?;
    Ok(())
}

/// The settings of the library at `view` in the index, defaults filled in
/// for anything not stored.
pub fn load(conn: &Connection, cfg: &Config, view: &str) -> Result<Settings> {
    let mut merged = match serde_json::to_value(Settings::default())? {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    for (key, v) in stored(conn, cfg, view)? {
        if !merged.contains_key(&key) {
            continue; // from a newer version, or retired: kept where it is
        }
        // A value with the wrong type (a hand edit, a type change) falls
        // back to its default, alone, rather than failing every request or
        // resetting the other settings.
        let mut trial = merged.clone();
        trial.insert(key.clone(), v.clone());
        if serde_json::from_value::<Settings>(Value::Object(trial)).is_ok() {
            merged.insert(key, v);
        }
    }
    Ok(serde_json::from_value(Value::Object(merged)).unwrap_or_default())
}

/// Apply a partial update, `{"auto_advance": true}`, and return the result:
/// library settings into the database, the rest into `cfg` (which the
/// caller writes). Unknown keys and wrongly typed values are refused, so a
/// typo is an error rather than a setting that silently does nothing.
pub fn update(
    conn: &mut Connection,
    cfg: &mut Config,
    view: &str,
    patch: &Map<String, Value>,
) -> Result<Settings, String> {
    let current = load(conn, cfg, view).map_err(|e| e.to_string())?;
    let mut merged = match serde_json::to_value(&current) {
        Ok(Value::Object(m)) => m,
        _ => return Err("settings are not an object".into()),
    };
    for (k, v) in patch {
        if !merged.contains_key(k) {
            return Err(format!("unknown setting: {k}"));
        }
        merged.insert(k.clone(), v.clone());
    }
    let next: Settings = serde_json::from_value(Value::Object(merged.clone()))
        .map_err(|e| format!("bad setting value: {e}"))?;
    if let Some(k) = next
        .labels
        .iter()
        .find(|k| !crate::scan::KINDS.contains(&k.as_str()))
    {
        return Err(format!("labels: unknown file kind {k}"));
    }
    // Immediate: read, then write (see db::update_decision).
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    for k in patch.keys() {
        if k == "excluded" {
            // The rest of the index's list stays as it is.
            let mut all = excluded(&tx).map_err(|e| e.to_string())?;
            all.retain(|e| !view::within(view, e));
            all.extend(next.excluded.iter().map(|e| view::full(view, e)));
            set_excluded(&tx, &all)?;
        } else if library_key(k) {
            set(&tx, &import_key(view), &merged[k]).map_err(|e| e.to_string())?;
        } else {
            match toml::Value::try_from(&merged[k]) {
                // null (the export folder's default) has no TOML form: the
                // setting is simply not stored.
                Ok(v) if !merged[k].is_null() => {
                    cfg.settings.insert(k.clone(), v);
                }
                _ => {
                    cfg.settings.remove(k);
                }
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(next)
}

/// Bring a 0.2 data folder's settings across (D-41): before, all of them
/// were rows in the database. Those that now live in `config.toml` are
/// copied there; the rows stay, unused, so an older photoRx still finds
/// them.
pub fn adopt(conn: &Connection, cfg: &mut Config) -> Result<()> {
    let mut q = conn.prepare("SELECT key, value FROM settings WHERE owner_id = ?1")?;
    for row in q.query_map([OWNER], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (key, value) = row?;
        if library_key(&key) {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<Value>(&value)
            && !v.is_null()
            && let Ok(t) = toml::Value::try_from(&v)
        {
            cfg.settings.insert(key, t);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excluded_folders_are_tidied() {
        let given = ["iphone/", "/photoprism", "iphone/2019", "a b", "iphone"].map(String::from);
        assert_eq!(
            clean_excluded(&given).unwrap(),
            vec!["a b", "iphone", "photoprism"]
        );
        for bad in ["", "/", "a/../b", "a//b", "./a"] {
            assert!(clean_excluded(&[bad.to_string()]).is_err(), "{bad}");
        }
    }
    use crate::db::open_in_memory;
    use serde_json::json;

    fn patch(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn rows(c: &Connection) -> i64 {
        c.query_row("SELECT count(*) FROM settings", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn defaults_then_updates_each_in_its_home() {
        let mut c = open_in_memory().unwrap();
        let mut cfg = Config::default();
        assert_eq!(load(&c, &cfg, "").unwrap(), Settings::default());
        let s = update(&mut c, &mut cfg, "", &patch(json!({"auto_advance": true}))).unwrap();
        assert!(s.auto_advance && s.backups);
        assert_eq!(load(&c, &cfg, "").unwrap(), s);
        // Only what was changed is stored, and in config.toml.
        assert_eq!(cfg.settings.len(), 1);
        assert_eq!(rows(&c), 0);
        // Excluded folders belong to the library: its database.
        let s = update(&mut c, &mut cfg, "", &patch(json!({"excluded": ["a"]}))).unwrap();
        assert_eq!(s.excluded, vec!["a"]);
        assert_eq!((cfg.settings.len(), rows(&c)), (1, 1));
        // Another library (database) starts with none, same preferences.
        let other = open_in_memory().unwrap();
        let s = load(&other, &cfg, "").unwrap();
        assert!(s.auto_advance && s.excluded.is_empty());
        // null (the default export folder) removes the stored value.
        // Labels name known kinds only.
        assert!(
            update(
                &mut c,
                &mut cfg,
                "",
                &patch(json!({"labels": ["glrx", "zip"]}))
            )
            .is_err()
        );
        let s = update(
            &mut c,
            &mut cfg,
            "",
            &patch(json!({"labels": ["raf", "glrx"]})),
        )
        .unwrap();
        assert_eq!(s.labels, ["raf", "glrx"]);

        update(&mut c, &mut cfg, "", &patch(json!({"export_dir": "/x"}))).unwrap();
        assert!(cfg.settings.contains_key("export_dir"));
        let s = update(&mut c, &mut cfg, "", &patch(json!({"export_dir": null}))).unwrap();
        assert_eq!(s.export_dir, None);
        assert!(!cfg.settings.contains_key("export_dir"));
    }

    #[test]
    fn older_settings_are_brought_across() {
        let c = open_in_memory().unwrap();
        c.execute_batch(
            "INSERT INTO settings (owner_id, key, value) VALUES
                 (1, 'auto_advance', 'true'), (1, 'double_tap', '\"red\"'),
                 (1, 'export_dir', 'null'), (1, 'excluded', '[\"iphone\"]');",
        )
        .unwrap();
        let mut cfg = Config::default();
        adopt(&c, &mut cfg).unwrap();
        assert_eq!(cfg.settings.len(), 2);
        let s = load(&c, &cfg, "").unwrap();
        assert!(s.auto_advance);
        assert_eq!(s.double_tap, DoubleTap::Red);
        assert_eq!(s.excluded, vec!["iphone"]);
    }

    #[test]
    fn the_save_format_is_blank_until_chosen() {
        let mut c = open_in_memory().unwrap();
        let mut cfg = Config::default();
        assert_eq!(load(&c, &cfg, "").unwrap().save_format, None);
        let s = update(&mut c, &mut cfg, "", &patch(json!({"save_format": "phrx"}))).unwrap();
        assert_eq!(s.save_format, Some(SaveFormat::Phrx));
        // The user's, not the library's: in config.toml.
        assert_eq!((cfg.settings.len(), rows(&c)), (1, 0));
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"save_format": "gif"}))).is_err());
        assert_eq!(load(&c, &cfg, "").unwrap(), s);
        // And blank again.
        update(&mut c, &mut cfg, "", &patch(json!({"save_format": null}))).unwrap();
        assert!(cfg.settings.is_empty());
    }

    #[test]
    fn a_canvas_is_in_inches_until_told() {
        let mut c = open_in_memory().unwrap();
        let mut cfg = Config::default();
        assert_eq!(load(&c, &cfg, "").unwrap().paper_unit, PaperUnit::In);
        let s = update(&mut c, &mut cfg, "", &patch(json!({"paper_unit": "cm"}))).unwrap();
        assert_eq!(s.paper_unit, PaperUnit::Cm);
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"paper_unit": "feet"}))).is_err());
    }

    #[test]
    fn double_tap_takes_only_known_actions() {
        let mut c = open_in_memory().unwrap();
        let mut cfg = Config::default();
        assert_eq!(load(&c, &cfg, "").unwrap().double_tap, DoubleTap::Pick);
        let s = update(&mut c, &mut cfg, "", &patch(json!({"double_tap": "star3"}))).unwrap();
        assert_eq!(s.double_tap, DoubleTap::Star3);
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"double_tap": "star6"}))).is_err());
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"double_tap": "Green"}))).is_err());
        assert_eq!(load(&c, &cfg, "").unwrap().double_tap, DoubleTap::Star3);
    }

    #[test]
    fn refuses_unknown_keys_and_wrong_types() {
        let mut c = open_in_memory().unwrap();
        let mut cfg = Config::default();
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"auto_advanc": true}))).is_err());
        assert!(update(&mut c, &mut cfg, "", &patch(json!({"backups": "yes"}))).is_err());
        assert_eq!(load(&c, &cfg, "").unwrap(), Settings::default());
    }

    #[test]
    fn a_damaged_value_falls_back_to_its_default() {
        let c = open_in_memory().unwrap();
        c.execute(
            "INSERT INTO settings (owner_id, key, value) VALUES (1, 'excluded', 'not json')",
            [],
        )
        .unwrap();
        let mut cfg = Config::default();
        cfg.settings.insert("auto_advance".into(), true.into());
        // Wrong type: only that setting falls back.
        cfg.settings.insert("backups".into(), "yes".into());
        let s = load(&c, &cfg, "").unwrap();
        assert!(s.backups && s.auto_advance && s.excluded.is_empty());
    }
}
