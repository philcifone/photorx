//! Settings that follow the user between devices (SPEC D-23): how culling
//! behaves, whether backups run. Display preferences (theme, info panel)
//! are per device and stay in the browser.
//!
//! Stored as one row per key in the `settings` table, values as JSON. A
//! setting nobody has changed is not stored, so changing a default in a
//! later version reaches everyone who never touched it.

use anyhow::Result;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::db::OWNER;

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
    /// What a double tap does in the loupe (D-34).
    pub double_tap: DoubleTap,
    /// Folders left out of the library (D-38), relative to it: never
    /// scanned, their photos hidden, their decisions kept.
    pub excluded: Vec<String>,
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
            double_tap: DoubleTap::Pick,
            excluded: Vec::new(),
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

/// The settings, defaults filled in for anything not stored.
pub fn load(conn: &Connection) -> Result<Settings> {
    let mut q = conn.prepare("SELECT key, value FROM settings WHERE owner_id = ?1")?;
    let mut merged = match serde_json::to_value(Settings::default())? {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    for row in q.query_map([OWNER], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (key, value) = row?;
        // A value that no longer parses or has the wrong type (a hand edit,
        // a type change) falls back to its default, alone, rather than
        // failing every request or resetting the other settings.
        let Ok(v) = serde_json::from_str::<Value>(&value) else {
            continue;
        };
        if !merged.contains_key(&key) {
            continue; // from a newer version, or retired: kept in the table
        }
        let mut trial = merged.clone();
        trial.insert(key.clone(), v.clone());
        if serde_json::from_value::<Settings>(Value::Object(trial)).is_ok() {
            merged.insert(key, v);
        }
    }
    Ok(serde_json::from_value(Value::Object(merged)).unwrap_or_default())
}

/// Apply a partial update, `{"auto_advance": true}`, and return the result.
/// Unknown keys and wrongly typed values are refused, so a typo is an error
/// rather than a setting that silently does nothing.
pub fn update(conn: &mut Connection, patch: &Map<String, Value>) -> Result<Settings, String> {
    let current = load(conn).map_err(|e| e.to_string())?;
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
    // Immediate: read, then write (see db::update_decision).
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    for k in patch.keys() {
        tx.execute(
            "INSERT INTO settings (owner_id, key, value) VALUES (?1, ?2, ?3)
             ON CONFLICT (owner_id, key) DO UPDATE SET value = excluded.value",
            params![OWNER, k, merged[k].to_string()],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(next)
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

    #[test]
    fn defaults_then_updates() {
        let mut c = open_in_memory().unwrap();
        assert_eq!(load(&c).unwrap(), Settings::default());
        let s = update(&mut c, &patch(json!({"auto_advance": true}))).unwrap();
        assert!(s.auto_advance && s.backups);
        assert_eq!(load(&c).unwrap(), s);
        // Only what was changed is stored.
        let n: i64 = c
            .query_row("SELECT count(*) FROM settings", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn double_tap_takes_only_known_actions() {
        let mut c = open_in_memory().unwrap();
        assert_eq!(load(&c).unwrap().double_tap, DoubleTap::Pick);
        let s = update(&mut c, &patch(json!({"double_tap": "star3"}))).unwrap();
        assert_eq!(s.double_tap, DoubleTap::Star3);
        assert!(update(&mut c, &patch(json!({"double_tap": "star6"}))).is_err());
        assert!(update(&mut c, &patch(json!({"double_tap": "Green"}))).is_err());
        assert_eq!(load(&c).unwrap().double_tap, DoubleTap::Star3);
    }

    #[test]
    fn refuses_unknown_keys_and_wrong_types() {
        let mut c = open_in_memory().unwrap();
        assert!(update(&mut c, &patch(json!({"auto_advanc": true}))).is_err());
        assert!(update(&mut c, &patch(json!({"backups": "yes"}))).is_err());
        assert_eq!(load(&c).unwrap(), Settings::default());
    }

    #[test]
    fn a_damaged_value_falls_back_to_its_default() {
        let c = open_in_memory().unwrap();
        c.execute(
            "INSERT INTO settings (owner_id, key, value)
             VALUES (1, 'backups', 'not json'), (1, 'auto_advance', 'true')",
            [],
        )
        .unwrap();
        let s = load(&c).unwrap();
        assert!(s.backups && s.auto_advance);
        // Wrong type: only that setting falls back.
        c.execute(
            "UPDATE settings SET value = '\"yes\"' WHERE key = 'backups'",
            [],
        )
        .unwrap();
        let s = load(&c).unwrap();
        assert!(s.backups && s.auto_advance);
    }
}
