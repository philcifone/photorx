use super::*;
use std::path::Path;

/// Two libraries added apart, `photos` and `photos/up`, a database each.
struct Two {
    tmp: tempfile::TempDir,
    store: Store,
}

const UP: &str = "up/loads";

impl Two {
    fn new() -> Two {
        let tmp = tempfile::tempdir().unwrap();
        let (store, _) = Store::open(tmp.path()).unwrap();
        store
            .update(|c| -> Result<(), String> {
                c.version = 1;
                // The inner first, then the outer.
                for p in ["/photos/up/loads", "/photos"] {
                    c.register(Path::new(p), tmp.path(), &|_, _| false);
                }
                Ok(())
            })
            .unwrap();
        let two = Two { tmp, store };
        let inner = two.inner();
        photo(&inner, 1, "2024/a.jpg");
        photo(&inner, 2, "2024/b.jpg");
        photo(&inner, 3, "only.jpg");
        photo(&inner, 4, "/home/me/loose.phrx");
        two
    }
    fn data(&self) -> &Path {
        self.tmp.path()
    }
    fn inner(&self) -> Connection {
        db::open(&self.data().join(DB_FILE)).unwrap()
    }
    fn outer(&self) -> Connection {
        let home = self.data().join("libraries/2");
        std::fs::create_dir_all(&home).unwrap();
        db::open(&home.join(DB_FILE)).unwrap()
    }
}

/// A photo as a scan and the header pass leave it, its folders too.
fn photo(c: &Connection, id: i64, path: &str) {
    let folder = match path.rsplit_once('/') {
        _ if path.starts_with('/') => "/",
        Some((f, _)) => f,
        None => "",
    };
    if folder == "/" {
        c.execute(
            "INSERT OR IGNORE INTO folders (path, last_seen) VALUES ('/', 0)",
            [],
        )
        .unwrap();
    } else {
        db::ensure_folder(c, folder).unwrap();
    }
    c.execute("UPDATE folders SET mtime_ns = 77 WHERE path = ?1", [folder])
        .unwrap();
    c.execute(
        "INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, first_seen,
                             last_seen, header_at, keywords_read, make)
         SELECT ?1, id, ?2, ?2, 'jpeg', 5, 6, 7, 8, 9, 10, 'Kiev' FROM folders WHERE path = ?3",
        params![id, path, folder],
    )
    .unwrap();
}

fn decide(c: &Connection, id: i64, flag: i64, rating: i64, title: Option<&str>, at: i64) {
    c.execute(
        "INSERT INTO decisions (photo_id, flag, rating, title, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, flag, rating, title, at],
    )
    .unwrap();
}

fn marks(c: &Connection, path: &str) -> (i64, i64, Option<String>) {
    c.query_row(
        "SELECT flag, rating, title FROM decisions d JOIN photos p ON p.id = d.photo_id
         WHERE p.path = ?1",
        [path],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .unwrap()
}

fn one<T: rusqlite::types::FromSql>(c: &Connection, sql: &str) -> T {
    c.query_row(sql, [], |r| r.get(0)).unwrap()
}

#[test]
fn a_new_outer_library_starts_with_what_the_inner_knows() {
    let two = Two::new();
    decide(&two.inner(), 1, 1, 4, None, 5);
    let done = settle(two.data(), &two.store).unwrap();
    assert_eq!((done[0].1.photos, done[0].1.marked), (4, 1));

    let o = two.outer();
    assert_eq!(marks(&o, "up/loads/2024/a.jpg"), (1, 4, None));
    // What was read from the files came along, and the folders with their
    // times and their places in the tree.
    assert_eq!(
        one::<i64>(
            &o,
            "SELECT count(*) FROM photos WHERE header_at = 9 AND make = 'Kiev'"
        ),
        4
    );
    let chain: Vec<(String, Option<String>, Option<i64>)> = o
        .prepare(
            "SELECT f.path, u.path, f.mtime_ns FROM folders f
             LEFT JOIN folders u ON u.id = f.parent_id WHERE f.path <> '/' ORDER BY f.path",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let up = |s: &str| Some(s.to_string());
    assert_eq!(
        chain,
        [
            ("".into(), None, None),
            ("up".into(), up(""), None),
            // Made before the rows came, so read again: it costs one look.
            ("up/loads".into(), up("up"), None),
            ("up/loads/2024".into(), up("up/loads"), Some(77)),
        ]
    );
    // A project from outside the library keeps its own path.
    assert_eq!(
        one::<i64>(
            &o,
            "SELECT count(*) FROM photos WHERE path = '/home/me/loose.phrx'"
        ),
        1
    );

    // The config says so, and nothing is left to do.
    let cfg = two.store.get();
    let inner = cfg.find(Path::new("/photos/up/loads")).unwrap();
    assert_eq!((&inner.folder[..], &inner.inside[..]), ("libraries/2", UP));
    assert!(settle(two.data(), &two.store).unwrap().is_empty());
    assert_eq!(one::<i64>(&o, "SELECT count(*) FROM merged"), 0);
    // The old database is as it was, and copied besides.
    assert_eq!(one::<i64>(&two.inner(), "SELECT count(*) FROM photos"), 4);
    assert!(two.data().join("backups/before-shared-index.db").is_file());
    assert!(two.data().join("config-before-shared-index.toml").is_file());
}

#[test]
fn a_mark_beats_a_blank_and_the_later_of_two_wins() {
    let two = Two::new();
    let (i, o) = (two.inner(), two.outer());
    photo(&o, 11, "up/loads/2024/a.jpg");
    photo(&o, 12, "up/loads/2024/b.jpg");
    photo(&o, 13, "elsewhere.jpg");
    decide(&o, 13, -1, 0, None, 1);
    // a: the inner's is later; the outer alone has a title.
    decide(&i, 1, 1, 5, None, 20);
    decide(&o, 11, -1, 2, Some("Dawn"), 10);
    // b: the outer's is later; the inner alone has stars.
    decide(&i, 2, 1, 3, Some("Old"), 10);
    decide(&o, 12, -1, 0, Some("New"), 20);
    for (c, id, steps, at) in [
        (&i, 1, "in", 9),
        (&o, 11, "out", 3),
        (&i, 2, "in", 3),
        (&o, 12, "out", 9),
    ] {
        c.execute(
            "INSERT INTO edits (photo_id, setlist, updated_at) VALUES (?1, ?2, ?3)",
            params![id, steps, at],
        )
        .unwrap();
    }
    db::add_keywords(&i, 1, &["Travel/DC".into(), "dawn".into()]).unwrap();
    db::add_keywords(&o, 11, &["travel/dc".into(), "lake".into()]).unwrap();

    let done = settle(two.data(), &two.store).unwrap();
    let m = &done[0].1;
    assert_eq!((m.photos, m.marked, m.edits, m.both), (2, 2, 2, 2));
    assert_eq!(
        marks(&o, "up/loads/2024/a.jpg"),
        (1, 5, Some("Dawn".into()))
    );
    assert_eq!(
        marks(&o, "up/loads/2024/b.jpg"),
        (-1, 3, Some("New".into()))
    );
    assert_eq!(marks(&o, "elsewhere.jpg"), (-1, 0, None));
    let edit = |id: i64| db::edit(&o, id).unwrap().unwrap().setlist;
    assert_eq!((edit(11), edit(12)), ("in".into(), "out".into()));
    let words = db::described(&o, 11).unwrap().keywords;
    assert_eq!(words, ["dawn", "lake", "travel/dc"]);
}

#[test]
fn stopped_between_the_database_and_the_config_only_the_config_is_left() {
    let two = Two::new();
    decide(&two.inner(), 1, 1, 0, None, 5);
    let before = two.store.get();
    settle(two.data(), &two.store).unwrap();
    // As if stopped there: the note still in, the config as it was.
    let o = two.outer();
    o.execute("INSERT INTO merged VALUES ('', 1)", []).unwrap();
    o.execute("UPDATE decisions SET flag = -1", []).unwrap();
    two.store
        .update(|c| -> Result<(), String> {
            *c = before;
            Ok(())
        })
        .unwrap();
    let done = settle(two.data(), &two.store).unwrap();
    // Not merged twice: what was changed since stays.
    assert_eq!(done[0].1, Merged::default());
    assert_eq!(marks(&o, "up/loads/2024/a.jpg").0, -1);
    assert_eq!(
        two.store
            .get()
            .find(Path::new("/photos/up/loads"))
            .unwrap()
            .inside,
        UP
    );
}

#[test]
fn without_a_copy_nothing_is_merged() {
    let two = Two::new();
    drop(two.outer());
    // Where the outer's copy would go is a file.
    std::fs::write(two.data().join("libraries/2/backups"), b"in the way").unwrap();
    let before = two.store.get();
    assert!(settle(two.data(), &two.store).is_err());
    assert_eq!(two.store.get(), before);
    assert_eq!(one::<i64>(&two.outer(), "SELECT count(*) FROM photos"), 0);
}

#[test]
fn a_merge_that_fails_leaves_no_copies_behind() {
    let two = Two::new();
    drop(two.outer());
    std::fs::create_dir_all(two.data().join(".merging-123/inner")).unwrap();
    // The outer database turns the marks away.
    two.outer()
        .execute_batch(
            "CREATE TRIGGER no BEFORE INSERT ON photos BEGIN SELECT RAISE(ABORT, 'no'); END",
        )
        .unwrap();
    for _ in 0..2 {
        assert!(settle(two.data(), &two.store).is_err());
    }
    let names = |d: &Path| -> Vec<String> {
        std::fs::read_dir(d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    };
    assert!(names(&two.data().join("backups")).is_empty());
    assert!(names(&two.data().join("libraries/2/backups")).is_empty());
    assert!(
        !names(two.data())
            .iter()
            .any(|n| n.contains("before") || n.contains("merging"))
    );
    // Once it can, it does.
    two.outer().execute_batch("DROP TRIGGER no").unwrap();
    assert_eq!(settle(two.data(), &two.store).unwrap()[0].1.photos, 4);
}

#[test]
fn settings_go_where_they_belong() {
    let two = Two::new();
    let (i, o) = (two.inner(), two.outer());
    settings::set_excluded(&i, &["thumbs".into()]).unwrap();
    settings::set_excluded(&o, &["catalogs".into()]).unwrap();
    i.execute(
        "INSERT INTO settings (key, value) VALUES ('import_dir', '\"2024\"')",
        [],
    )
    .unwrap();
    settle(two.data(), &two.store).unwrap();
    assert_eq!(
        settings::excluded(&o).unwrap(),
        ["catalogs", "up/loads/thumbs"]
    );
    let cfg = two.store.get();
    let inner = settings::load(&o, &cfg, UP).unwrap();
    assert_eq!(
        (inner.excluded, inner.import_dir),
        (vec!["thumbs".into()], Some("2024".into()))
    );
    let outer = settings::load(&o, &cfg, "").unwrap();
    assert_eq!((outer.excluded.len(), outer.import_dir), (2, None));
}

#[test]
fn layouts_come_along_with_their_photos() {
    let two = Two::new();
    let (i, o) = (two.inner(), two.outer());
    let layout = |c: &Connection, id: i64, name: &str| {
        c.execute(
            "INSERT INTO layouts (id, library, name, page, created_at, updated_at)
             VALUES (?1, '', ?2, '{}', 1, 2)",
            params![id, name],
        )
        .unwrap()
    };
    layout(&o, 1, "Outer's");
    layout(&i, 1, "Card");
    layout(&i, 2, "Page");
    i.execute_batch(
        "INSERT INTO layout_photos (layout_id, slot, photo_id, from_layout)
         VALUES (1, 'p1', 3, NULL), (2, 'p1', NULL, 1);
         INSERT INTO layout_files (path, layout_id, size, mtime_ns, saved_at)
         VALUES ('/out/Card.pdf', 1, 1, 1, 1);",
    )
    .unwrap();
    let done = settle(two.data(), &two.store).unwrap();
    assert_eq!(done[0].1.layouts, 2);
    let got: Vec<String> = o
        .prepare(
            "SELECT a.name || ' in ' || a.library || ': ' || coalesce(p.path, f.name) || ' '
                    || coalesce(x.path, '-')
             FROM layouts a JOIN layout_photos l ON l.layout_id = a.id
             LEFT JOIN photos p ON p.id = l.photo_id LEFT JOIN layouts f ON f.id = l.from_layout
             LEFT JOIN layout_files x ON x.layout_id = a.id ORDER BY a.id",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        got,
        [
            "Card in up/loads: up/loads/only.jpg /out/Card.pdf",
            "Page in up/loads: Card -"
        ]
    );
    assert_eq!(one::<i64>(&o, "SELECT count(*) FROM layouts"), 3);
}

#[test]
fn a_folder_left_out_of_the_outer_library_stays_apart() {
    let two = Two::new();
    settings::set_excluded(&two.outer(), &["up".into()]).unwrap();
    assert!(settle(two.data(), &two.store).unwrap().is_empty());
}

#[test]
fn a_rehearsal_says_the_same_and_changes_nothing() {
    let two = Two::new();
    decide(&two.inner(), 1, 1, 0, None, 5);
    drop(two.outer());
    let before = two.store.get();
    let said = rehearse(two.data(), &two.store).unwrap();
    assert_eq!((said[0].2.photos, said[0].2.marked), (4, 1));
    assert_eq!(two.store.get(), before);
    assert_eq!(one::<i64>(&two.outer(), "SELECT count(*) FROM photos"), 0);
    let left: Vec<_> = std::fs::read_dir(two.data())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(
        !left.iter().any(|n| n.to_string_lossy().contains("merging")),
        "{left:?}"
    );
}

#[test]
fn three_deep_all_land_in_the_outermost() {
    let two = Two::new();
    two.store
        .update(|c| -> Result<(), String> {
            c.register(Path::new("/"), two.tmp.path(), &|_, _| false);
            Ok(())
        })
        .unwrap();
    decide(&two.inner(), 1, 1, 0, None, 5);
    drop(two.outer());
    settle(two.data(), &two.store).unwrap();
    settle(two.data(), &two.store).unwrap();
    let cfg = two.store.get();
    let at = |p: &str| {
        let l = cfg.find(Path::new(p)).unwrap();
        (l.folder.clone(), l.inside.clone())
    };
    assert_eq!(at("/photos"), ("libraries/3".into(), "photos".into()));
    assert_eq!(
        at("/photos/up/loads"),
        ("libraries/3".into(), "photos/up/loads".into())
    );
    let top = db::open(&two.data().join("libraries/3").join(DB_FILE)).unwrap();
    assert_eq!(marks(&top, "photos/up/loads/2024/a.jpg").0, 1);
}

/// A column added to `photos` later must be brought along too. (Dupes are made
/// anew: `pair_dupes`.)
#[test]
fn every_column_of_a_photo_is_brought() {
    let c = db::open_in_memory().unwrap();
    let mut have: Vec<String> = c
        .prepare("SELECT name FROM pragma_table_info('photos')")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    have.retain(|n| !["id", "folder_id", "path", "dupe_of", "dupe_no"].contains(&&n[..]));
    have.sort();
    let mut brought: Vec<String> = PHOTO.split(',').map(|n| n.trim().to_string()).collect();
    brought.sort();
    assert_eq!(have, brought);
}

/// Dupes are entries here alone: two libraries' dupes of one photo are all kept,
/// with their marks, and a layout's dupe is still that one.
#[test]
fn dupes_come_along_and_none_takes_the_place_of_another() {
    let two = Two::new();
    let (i, o) = (two.inner(), two.outer());
    photo(&o, 21, "up/loads/2024/a.jpg");
    let (theirs, ours) = (
        db::dupe(&i, 1, 100).unwrap().unwrap(),
        db::dupe(&o, 21, 200).unwrap().unwrap(),
    );
    decide(&i, theirs, 1, 5, Some("theirs"), 5);
    decide(&o, ours, 0, 2, Some("ours"), 9);
    i.execute_batch(&format!(
        "INSERT INTO layouts (id, name, page, created_at, updated_at) VALUES (1, 'Card', '{{}}', 1, 2);
         INSERT INTO layout_photos (layout_id, slot, photo_id) VALUES (1, 'a', {theirs});"
    ))
    .unwrap();
    drop((i, o));
    settle(two.data(), &two.store).unwrap();
    let o = two.outer();
    let all: Vec<(String, i64, String)> = o
        .prepare(
            "SELECT p.name, d.rating, p.path FROM photos p JOIN decisions d ON d.photo_id = p.id
             WHERE p.dupe_of = 21 ORDER BY p.dupe_no",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let at = "up/loads/2024/a.jpg";
    let called = |n: i64| at.replace(".jpg", &format!("-dupe_{n}.jpg"));
    assert_eq!(all, [(called(1), 2, at.into()), (called(2), 5, at.into())]);
    assert_eq!(
        one::<String>(
            &o,
            "SELECT d.title FROM layout_photos l JOIN decisions d USING (photo_id)"
        ),
        "theirs"
    );
}
