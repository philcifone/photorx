use super::*;

fn index(dir: &Path, name: &str) -> (PathBuf, Connection) {
    let home = dir.join(name);
    std::fs::create_dir_all(&home).unwrap();
    let conn = db::open(&home.join(db::DB_FILE)).unwrap();
    db::ensure_root_folder(&conn).unwrap();
    (home, conn)
}

/// A photo as the scan and the header pass leave it, `print` its contents.
fn photo(c: &Connection, id: i64, path: &str, size: i64, print: u8) {
    let folder = path.rsplit_once('/').map_or("", |(f, _)| f);
    db::ensure_folder(c, folder).unwrap();
    c.execute(
        "INSERT INTO photos (id, folder_id, path, name, kind, size, mtime_ns, fingerprint,
                             first_seen, last_seen, header_at, keywords_read)
         SELECT ?1, id, ?2, ?3, 'jpeg', ?4, 1, ?5, 1, 1, 1, 1 FROM folders WHERE path = ?6",
        params![
            id,
            path,
            path.rsplit('/').next().unwrap(),
            size,
            vec![print; 32],
            folder
        ],
    )
    .unwrap();
}

fn change(c: &mut Connection, id: i64, patch: serde_json::Value, at: i64) {
    let patch: db::DecisionPatch = serde_json::from_value(patch).unwrap();
    db::update_decision(c, id, &patch, at).unwrap().unwrap();
}

/// What `id` has, all of it, to compare.
fn all(c: &Connection, id: i64) -> (String, db::Described, Option<db::Edit>, Vec<db::Written>) {
    let d: String = c
        .query_row(
            "SELECT flag || ' ' || rating || ' ' || coalesce(color, '-') || ' ' || updated_at
             FROM decisions WHERE photo_id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()
        .unwrap()
        .unwrap_or_default();
    let mut written = db::written_for(c, id).unwrap();
    for w in &mut written {
        w.photo_id = 0; // another row in another index
    }
    let edit = db::edit(c, id).unwrap();
    (d, db::described(c, id).unwrap(), edit, written)
}

fn library() -> (Config, Library) {
    let mut cfg = Config::default();
    let l = |path: &str, inside: &str| Library {
        path: path.into(),
        folder: String::new(),
        inside: inside.into(),
        removed: false,
    };
    cfg.libraries = vec![
        l("/pictures/Photography", ""),
        l("/pictures/Photography/up", "up"),
    ];
    let own = cfg.libraries[0].clone();
    (cfg, own)
}

#[test]
fn everything_comes_back() {
    let tmp = tempfile::tempdir().unwrap();
    let (_, mut old) = index(tmp.path(), "old");
    photo(&old, 1, "a.jpg", 10, 1);
    photo(&old, 2, "up/b.jpg", 20, 2);
    photo(&old, 3, "up/c.jpg", 30, 3);
    photo(&old, 4, "plain.jpg", 40, 4);
    let words = serde_json::json!({"flag": 1, "rating": 4, "color": "green", "title": "Dawn",
        "caption": "The \"lake\"", "notes": "Print\nit", "keywords_add": ["travel/dc", "Lake"]});
    change(&mut old, 1, words, 100);
    change(&mut old, 2, serde_json::json!({"flag": -1}), 200);
    // Its file has a keyword that was taken off here.
    db::add_keywords(&old, 3, &["from the file".into()]).unwrap();
    change(
        &mut old,
        3,
        serde_json::json!({"keywords_remove": ["from the file"]}),
        300,
    );
    db::set_edit(&old, 2, None, Some(("[[step]]\n", Some("{\"a\":1}"))), 250).unwrap();
    let saved = db::Written {
        path: "/out/b.tif".into(),
        photo_id: 2,
        kind: "tiff".into(),
        settings: Some("{}".into()),
        with_setlist: true,
        size: 5,
        mtime_ns: 6,
        saved_at: 7,
    };
    db::record_written(&old, &saved).unwrap();
    settings::set_excluded(&old, &["up/thumbs".into()]).unwrap();
    old.execute(
        "INSERT INTO settings (key, value) VALUES ('import_dir:up', '\"in\"')",
        [],
    )
    .unwrap();

    let (cfg, own) = library();
    let marks = gather(&old, &cfg, &own).unwrap();
    assert!(complete(&old, &marks).unwrap());
    let paths: Vec<_> = marks.photos.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["a.jpg", "up/b.jpg", "up/c.jpg"]);
    assert_eq!(marks.libraries[0].path, "up");
    assert_eq!(marks.libraries[0].import_dir.as_deref(), Some("in"));
    let file = write(tmp.path(), &marks).unwrap();
    let name = file.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("photography-library-20"), "{name}");
    assert_eq!(read(&file).unwrap(), marks);
    // A second never takes the place of the first.
    assert_ne!(write(tmp.path(), &marks).unwrap(), file);
    let listed = list(tmp.path());
    assert_eq!((listed.len(), listed[0].photos, listed[0].edits), (2, 2, 1));

    // The library read anew: other ids, and one folder renamed since.
    let (home, new) = index(tmp.path(), "new");
    photo(&new, 11, "a.jpg", 10, 1);
    photo(&new, 13, "uploads/c.jpg", 30, 3);
    photo(&new, 14, "plain.jpg", 40, 4);
    for id in [11, 13] {
        db::add_keywords(&new, id, &["from the file".into()]).unwrap();
    }
    begin(&home, name, &marks, "").unwrap();
    assert!(waiting(&home) && begin(&home, name, &marks, "").is_err());
    let index = home.join(db::DB_FILE);
    let p = put_back(&index, &home, false).unwrap();
    assert_eq!((p.photos, p.found, p.missing), (2, 1, None));
    assert_eq!(all(&new, 11), all(&old, 1));
    assert_eq!(all(&new, 13), all(&old, 3));
    // Taken off again meanwhile: not put back a second time.
    let mut new = new;
    change(&mut new, 11, serde_json::json!({"flag": 0}), 400);
    // The last one turns up.
    photo(&new, 12, "uploads/b.jpg", 20, 2);
    let p = put_back(&index, &home, true).unwrap();
    assert_eq!((p.found, p.missing.as_deref()), (2, Some(&[][..])));
    assert_eq!(all(&new, 12), all(&old, 2));
    assert!(all(&new, 11).0.starts_with("0 4 green"));
    assert!(!waiting(&home));
    assert_eq!(restored(&new).unwrap().unwrap().found, 2);
}

#[test]
fn newer_marks_stay_and_what_is_not_found_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let (_, mut old) = index(tmp.path(), "old");
    photo(&old, 1, "a.jpg", 10, 1);
    photo(&old, 2, "gone.jpg", 20, 2);
    // Copies: one fingerprint, a mark each.
    photo(&old, 3, "x/copy.jpg", 30, 3);
    photo(&old, 4, "y/other.jpg", 30, 3);
    change(
        &mut old,
        1,
        serde_json::json!({"flag": 1, "title": "Old"}),
        100,
    );
    for (id, stars) in [(2, 1), (3, 3), (4, 4)] {
        change(&mut old, id, serde_json::json!({ "rating": stars }), 100);
    }
    let (cfg, own) = library();
    let marks = gather(&old, &cfg, &own).unwrap();

    // Now a folder of a library around it.
    let (home, mut new) = index(tmp.path(), "new");
    photo(&new, 1, "Photography/a.jpg", 10, 1);
    photo(&new, 2, "Photography/gone.jpg", 21, 9); // another photo by now
    photo(&new, 3, "Photography/z/other.jpg", 30, 3);
    photo(&new, 4, "Photography/z/copy.jpg", 30, 3);
    change(&mut new, 1, serde_json::json!({"flag": -1}), 500);
    begin(&home, "m.json", &marks, "Photography").unwrap();
    assert_eq!(place(&home).unwrap(), "Photography");
    let p = put_back(&home.join(db::DB_FILE), &home, true).unwrap();
    assert_eq!((p.photos, p.found), (4, 3));
    assert_eq!(p.missing.unwrap(), ["gone.jpg"]);
    assert!(all(&new, 1).0.starts_with("-1 0"));
    assert_eq!(all(&new, 1).1.title.as_deref(), Some("Old"));
    assert_eq!(all(&new, 2).0, "");
    assert!(all(&new, 3).0.starts_with("0 4") && all(&new, 4).0.starts_with("0 3"));
}

#[test]
fn files_from_elsewhere_are_read_with_care() {
    let ok = r#"{"photorx_marks": 1, "library": "/a", "written": "", "photos": PHOTOS}"#;
    let with = |photos: &str| parse(ok.replace("PHOTOS", photos).as_bytes());
    assert_eq!(
        with(r#"[{"path": "a.jpg", "size": 1, "flag": 1}]"#)
            .unwrap()
            .photos
            .len(),
        1
    );
    assert!(with(r#"[{"path": "../a.jpg", "size": 1}]"#).is_err());
    assert!(with(r#"[{"size": 1}]"#).is_err());
    assert!(parse(b"{}").is_err() && parse(b"not json").is_err());
    let newer = parse(br#"{"photorx_marks": 2}"#).unwrap_err();
    assert!(format!("{newer:#}").contains("newer"));

    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join(FOLDER)).unwrap();
    std::fs::write(tmp.path().join("config.json"), "{}").unwrap();
    std::fs::write(tmp.path().join(FOLDER).join("a.json"), "{}").unwrap();
    assert!(file(tmp.path(), "a.json").is_some());
    for no in ["../config.json", "a", ".a.json", "b.json"] {
        assert!(file(tmp.path(), no).is_none(), "{no}");
    }
    assert!(list(tmp.path()).is_empty());
}
