//! Finding photos by words (0.11.0, `docs/briefs/finding-things.md`).
//!
//! The Find sheet's search field: every word must match somewhere in a
//! photo's file name and folder, its title, caption and notes, its
//! keywords, its camera or its lens. A word matches inside a field
//! (`x100` finds `X100V`), without regard to case. `"quoted words"` match
//! together, and a word or quote after a minus (`-blur`) leaves out the
//! photos that have it.
//!
//! The other parts of the sheet (file type, camera, lens, date) filter on
//! the page, from the photo lists, which carry the camera and lens for
//! that (see [`camera_name`]); only the words need what the grid does not
//! load, so only they are matched here.

use anyhow::Result;
use rusqlite::{Connection, params};

/// A search, read from what was typed.
#[derive(Debug, Default, PartialEq)]
pub struct Terms {
    /// Each must be found, in lower case.
    pub want: Vec<String>,
    /// None may be found.
    pub not: Vec<String>,
}

impl Terms {
    /// Read words, `"quoted words"` and `-excluded` ones. An unclosed quote
    /// runs to the end.
    pub fn parse(q: &str) -> Terms {
        let mut t = Terms::default();
        let mut chars = q.chars().peekable();
        loop {
            while chars.next_if(|c| c.is_whitespace()).is_some() {}
            let Some(&c) = chars.peek() else { break };
            let not = c == '-';
            if not {
                chars.next();
            }
            let mut term = String::new();
            if chars.next_if_eq(&'"').is_some() {
                for c in chars.by_ref() {
                    if c == '"' {
                        break;
                    }
                    term.push(c);
                }
            } else {
                while let Some(c) = chars.next_if(|c| !c.is_whitespace()) {
                    term.push(c);
                }
            }
            let term = term.trim().to_lowercase();
            if term.is_empty() {
                continue; // a lone minus, or empty quotes
            }
            if not {
                t.not.push(term);
            } else {
                t.want.push(term);
            }
        }
        t
    }

    pub fn is_empty(&self) -> bool {
        self.want.is_empty() && self.not.is_empty()
    }

    /// Whether a photo's text (lower case) matches.
    pub fn matches(&self, text: &str) -> bool {
        self.want.iter().all(|w| text.contains(w.as_str()))
            && !self.not.iter().any(|w| text.contains(w.as_str()))
    }
}

/// The camera as people name it, from the file's make and model: "FUJIFILM
/// X100V", "Canon EOS 6D" (Canon's model already says Canon), "Apple
/// iPhone 17 Pro Max". None when the file names neither.
pub fn camera_name(make: Option<&str>, model: Option<&str>) -> Option<String> {
    match (clean(make), clean(model)) {
        (None, None) => None,
        (Some(one), None) | (None, Some(one)) => Some(one.to_string()),
        (Some(make), Some(model)) => {
            // "NIKON CORPORATION" makes a "NIKON D850": the model says it.
            let first = make.split_whitespace().next().unwrap_or(make);
            if model.to_lowercase().starts_with(&first.to_lowercase()) {
                Some(model.to_string())
            } else {
                Some(format!("{make} {model}"))
            }
        }
    }
}

/// A text from a file's header, without padding; None when empty.
fn clean(s: Option<&str>) -> Option<&str> {
    s.map(|s| s.trim_matches(|c: char| c.is_whitespace() || c == '\0'))
        .filter(|s| !s.is_empty())
}

/// Where to look: one folder's own photos, or a folder and every folder
/// below it ("" with `below` is the whole library).
pub struct Scope<'a> {
    pub folder_id: i64,
    /// In full, as the index has it.
    pub folder_path: &'a str,
    /// The library that is open (view.rs): the names of the folders above
    /// it are not searched.
    pub view: &'a str,
    pub below: bool,
}

/// The photos in `scope` that match `terms`, by id (no order).
pub fn search(conn: &Connection, owner: i64, scope: &Scope, terms: &Terms) -> Result<Vec<i64>> {
    // The folder range is BELOW_FROM's (api.rs): "dir/" up to "dir0".
    let where_scope = if scope.below {
        "(?1 = '' OR f.path = ?1 OR (f.path >= ?1 || '/' AND f.path < ?1 || '0'))"
    } else {
        "p.folder_id = ?1"
    };
    let sql = format!(
        "SELECT p.id, p.path, p.make, p.model, p.lens, d.title, d.caption, d.notes,
                (SELECT group_concat(k.path, char(10)) FROM photo_keywords pk
                   JOIN keywords k ON k.id = pk.keyword_id
                  WHERE pk.photo_id = p.id AND pk.owner_id = ?2)
         FROM photos p
         JOIN folders f ON f.id = p.folder_id
         LEFT JOIN decisions d ON d.photo_id = p.id AND d.owner_id = ?2
         WHERE p.missing_since IS NULL AND f.path <> '/' AND {where_scope}"
    );
    let mut q = conn.prepare(&sql)?;
    let mut rows = if scope.below {
        q.query(params![scope.folder_path, owner])?
    } else {
        q.query(params![scope.folder_id, owner])?
    };
    let mut found = Vec::new();
    let mut text = String::new();
    while let Some(r) = rows.next()? {
        text.clear();
        let path: String = r.get(1)?;
        let (make, model): (Option<String>, Option<String>) = (r.get(2)?, r.get(3)?);
        text.push_str(crate::view::short(scope.view, &path).unwrap_or(&path));
        // The make and model as the file has them, and as named.
        for part in [
            make.clone(),
            model.clone(),
            camera_name(make.as_deref(), model.as_deref()),
        ]
        .into_iter()
        .flatten()
        {
            text.push('\n');
            text.push_str(&part);
        }
        for i in 4..=8 {
            if let Some(s) = r.get::<_, Option<String>>(i)? {
                text.push('\n');
                text.push_str(&s);
            }
        }
        if terms.matches(&text.to_lowercase()) {
            found.push(r.get(0)?);
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_quotes_and_minus() {
        let t = Terms::parse(r#"  Red door "Old Town" -blur -"test shot" - "" x-t5 "#);
        assert_eq!(t.want, ["red", "door", "old town", "x-t5"]);
        assert_eq!(t.not, ["blur", "test shot"]);
        assert!(Terms::parse("   ").is_empty());
        // An unclosed quote runs to the end.
        assert_eq!(Terms::parse(r#""at the beach"#).want, ["at the beach"]);
    }

    #[test]
    fn every_word_must_match_and_none_left_out() {
        let t = Terms::parse("door red -blur");
        assert!(t.matches("2024/red-door.jpg\nfujifilm"));
        assert!(!t.matches("2024/red-door-blur.jpg"));
        assert!(!t.matches("2024/door.jpg"));
    }

    #[test]
    fn cameras_are_named_once() {
        assert_eq!(
            camera_name(Some("FUJIFILM"), Some("X100V")).unwrap(),
            "FUJIFILM X100V"
        );
        assert_eq!(
            camera_name(Some("Canon"), Some("Canon EOS 6D")).unwrap(),
            "Canon EOS 6D"
        );
        assert_eq!(
            camera_name(Some("NIKON CORPORATION"), Some("NIKON D850")).unwrap(),
            "NIKON D850"
        );
        assert_eq!(
            camera_name(Some("Apple\0"), Some(" iPhone 17 Pro ")).unwrap(),
            "Apple iPhone 17 Pro"
        );
        assert_eq!(camera_name(None, Some("X-T5")).unwrap(), "X-T5");
        assert_eq!(camera_name(Some(""), None), None);
    }

    #[test]
    fn searches_names_texts_keywords_and_cameras_in_scope() {
        let conn = crate::db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO folders (id, path, parent_id, last_seen) VALUES
                 (1, '', NULL, 0), (2, 'trips', 1, 0), (3, 'trips/june', 2, 0);
             INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns,
                                 first_seen, last_seen, missing_since, make, model, lens) VALUES
                 (10, 2, 'trips/door.jpg', 'door.jpg', 'jpeg', 1, 0, 0, 0, NULL, 'FUJIFILM', 'X100V', NULL),
                 (11, 3, 'trips/june/a.jpg', 'a.jpg', 'jpeg', 1, 0, 0, 0, NULL, 'Canon', 'Canon EOS 6D', 'EF50mm f/1.4 USM'),
                 (12, 3, 'trips/june/b.jpg', 'b.jpg', 'jpeg', 1, 0, 0, 0, NULL, NULL, NULL, NULL),
                 (13, 3, 'trips/june/gone.jpg', 'gone.jpg', 'jpeg', 1, 0, 0, 0, 9, NULL, NULL, NULL);
             INSERT INTO decisions (photo_id, title, caption, updated_at) VALUES
                 (11, 'Red Door', 'At the beach', 0);
             INSERT INTO keywords (id, path) VALUES (1, 'travel/Lisbon');
             INSERT INTO photo_keywords (photo_id, keyword_id) VALUES (12, 1);",
        )
        .unwrap();
        let all = Scope {
            folder_id: 1,
            folder_path: "",
            view: "",
            below: true,
        };
        let find = |scope: &Scope, q: &str| {
            let mut ids = search(&conn, crate::db::OWNER, scope, &Terms::parse(q)).unwrap();
            ids.sort();
            ids
        };
        assert_eq!(find(&all, "door"), [10, 11]); // a file name, a title
        assert_eq!(find(&all, "door -fujifilm"), [11]);
        assert_eq!(find(&all, "\"at the beach\""), [11]);
        assert_eq!(find(&all, "lisbon"), [12]); // a keyword
        assert_eq!(find(&all, "x100"), [10]); // inside a model name
        assert_eq!(find(&all, "ef50"), [11]); // a lens
        assert_eq!(find(&all, "june"), [11, 12]); // a folder; the missing one left out
        // One folder's own photos, not those below it.
        let trips = Scope {
            folder_id: 2,
            folder_path: "trips",
            view: "",
            below: false,
        };
        assert_eq!(find(&trips, "jpg"), [10]);
        let below = Scope {
            folder_id: 2,
            folder_path: "trips",
            view: "",
            below: true,
        };
        assert_eq!(find(&below, "jpg"), [10, 11, 12]);
    }
}
