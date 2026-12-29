//! A library inside a library (SPEC 3.6). The two share one index, the
//! outer one's: its paths start at the outer library's top folder. The
//! inner library is a **view** of it, the paths under one folder, and this
//! module is the arithmetic between the two ways to write a path:
//!
//! - in full, as the index has it: `ALL UPLOADS/2024/a.jpg`;
//! - short, as the open library has it: `2024/a.jpg`, for the view
//!   `ALL UPLOADS`.
//!
//! The view of a library that is not inside another is `""`, and the two
//! are the same. Everything the page sees is short; the scanner, the index
//! and the thumbnails only know the full one.

/// A short path in full.
pub fn full(view: &str, short: &str) -> String {
    match (view, short) {
        ("", s) => s.to_string(),
        (v, "") => v.to_string(),
        (v, s) => format!("{v}/{s}"),
    }
}

/// A full path in short: None outside the view. The view itself is `""`.
pub fn short<'a>(view: &str, full: &'a str) -> Option<&'a str> {
    if view.is_empty() || full == view {
        return Some(if full == view { "" } else { full });
    }
    full.strip_prefix(view)?.strip_prefix('/')
}

/// Whether `path` is `folder`, or somewhere below it.
pub fn within(folder: &str, path: &str) -> bool {
    short(folder, path).is_some()
}

/// SQL: whether the column `path` is `param`'s folder or below it. The
/// paths below "dir" run from "dir/" up to, not including, "dir0" ('0' is
/// the character after '/'): a range the path's index answers at once,
/// where LIKE would read every row and take '_' and '%' for wildcards.
pub fn sql(path: &str, param: &str) -> String {
    format!(
        "({param} = '' OR {path} = {param} OR ({path} >= {param} || '/' AND {path} < {param} || '0'))"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_go_in_and_out_of_a_view() {
        for (view, s, f) in [
            ("", "", ""),
            ("", "a/b.jpg", "a/b.jpg"),
            ("up", "", "up"),
            ("up", "a/b.jpg", "up/a/b.jpg"),
        ] {
            assert_eq!(full(view, s), f);
            assert_eq!(short(view, f), Some(s));
        }
        // Names that only start alike are not inside.
        for outside in ["", "upper/a.jpg", "up-2", "other/up"] {
            assert_eq!(short("up", outside), None, "{outside}");
        }
        assert!(within("a", "a/b") && within("", "a") && !within("a/b", "a"));
    }

    #[test]
    fn the_sql_agrees() {
        let c = rusqlite::Connection::open_in_memory().unwrap();
        let sql = format!("SELECT {}", sql("?1", "?2"));
        for view in ["", "up", "a_b"] {
            for path in ["up", "up/a", "up-2/a", "upper", "axb/c", "a_b/c", "up0"] {
                let got: bool = c.query_row(&sql, [path, view], |r| r.get(0)).unwrap();
                assert_eq!(got, within(view, path), "{path} in {view}");
            }
        }
    }
}
