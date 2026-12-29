//! A library inside another library: one database, one set of marks (SPEC
//! 3.6), asked of the real program.

mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{Server, TOKEN};
use serde_json::{Value, json};

struct Nested {
    tmp: tempfile::TempDir,
}

impl Nested {
    /// `library` with `up` in it, which is to be a library too.
    fn new() -> Nested {
        let tmp = tempfile::tempdir().unwrap();
        let n = Nested { tmp };
        std::fs::create_dir_all(n.dir().join("data")).unwrap();
        for (i, name) in ["top.png", "up/a.png", "up/deep/b.png", "else/c.png"]
            .iter()
            .enumerate()
        {
            let file = n.outer().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            let img = image::RgbImage::from_pixel(64, 40 + i as u32, image::Rgb([90, 120, 60]));
            img.save(file).unwrap();
        }
        n
    }
    fn dir(&self) -> PathBuf {
        self.tmp.path().canonicalize().unwrap()
    }
    fn outer(&self) -> PathBuf {
        self.dir().join("library")
    }
    fn inner(&self) -> PathBuf {
        self.outer().join("up")
    }
    fn open(&self, root: &Path) -> Open {
        let more = [format!("--token={TOKEN}")];
        let s = Server::open(&self.dir(), Some(root), "info", &[&more[0]]);
        let open = Open(s, self.dir().join("stderr"));
        open.scanned();
        open
    }
    /// Without `--root`: the library chosen before, or none.
    fn start(&self) -> Open {
        let token = format!("--token={TOKEN}");
        Open(
            Server::open(&self.dir(), None, "info", &[&token]),
            self.dir().join("stderr"),
        )
    }
    fn stderr(&self) -> String {
        std::fs::read_to_string(self.dir().join("stderr")).unwrap()
    }
}

/// The server, and the file its log goes to.
struct Open(Server, PathBuf);

impl Open {
    fn json(&self, method: &str, path: &str, body: Value) -> (u16, Value) {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (code, text) = self.0.send(method, path, true, &body);
        let body = text.split_once("\r\n\r\n").map_or("", |(_, b)| b);
        (code, serde_json::from_str(body).unwrap_or(body.into()))
    }
    fn get(&self, path: &str) -> Value {
        let (code, v) = self.json("GET", path, Value::Null);
        assert_eq!(code, 200, "{path}: {v}");
        v
    }
    /// Until the scan it started with is over.
    fn scanned(&self) {
        self.until("the first scan", |s| {
            let s = s.get("/api/status");
            !s["last_scan"].is_null() && s["scanning"] == false
        });
    }
    fn until(&self, what: &str, done: impl Fn(&Open) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "waiting: {what}: {}",
                self.get("/api/status")
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    /// Its answer to a change it starts again for, once it is back.
    fn again(&self, method: &str, path: &str, body: Value) -> Value {
        let before = self.starts();
        let (code, v) = self.json(method, path, body);
        assert!(code < 300, "{path}: {v}");
        self.restarted(before);
        v
    }
    /// How often it started, by its log: a restart keeps the process.
    fn starts(&self) -> usize {
        let log = std::fs::read_to_string(&self.1).unwrap();
        log.matches(" started ").count()
    }
    /// Until it started again, and scanned. Nothing is asked of it meanwhile:
    /// the old one may still answer, or be gone in the middle of it.
    fn restarted(&self, before: usize) {
        let start = Instant::now();
        while self.starts() == before {
            assert!(start.elapsed() < Duration::from_secs(20), "no restart");
            std::thread::sleep(Duration::from_millis(20));
        }
        self.0.up();
        self.scanned();
    }
    fn library(&self) -> Value {
        self.get("/api/settings")["library"].clone()
    }
    /// Why the library's folder is not there, or null.
    fn away(&self) -> Value {
        self.get("/api/status")["away"]["why"].clone()
    }
    fn total(&self) -> i64 {
        self.get("/api/status")["photos"].as_i64().unwrap()
    }
    /// The photos at the top of the open library, by name.
    fn top(&self) -> Vec<Value> {
        let id = &self.get("/api/folders")["folder"]["id"];
        let v = self.get(&format!("/api/folders/{id}/photos"));
        v.as_array().unwrap().clone()
    }
    fn mark(&self, id: &Value, change: Value) {
        let mut change = change;
        change["id"] = id.clone();
        let (code, v) = self.json("PATCH", "/api/photos", json!([change]));
        assert_eq!(code, 200, "{v}");
    }
}

/// The library folder, as it was: nothing in it is ever changed.
fn files(dir: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let m = e.metadata().unwrap();
        out.push((e.path(), m.len(), m.modified().unwrap()));
        if m.is_dir() {
            out.extend(files(&e.path()));
        }
    }
    out.sort();
    out
}

#[test]
fn an_outer_library_added_later_shares_the_inner_ones_marks() {
    let n = Nested::new();
    let before = files(&n.outer());
    let s = n.open(&n.inner());
    assert_eq!(s.total(), 2);
    let a = s.top()[0].clone();
    assert_eq!(a["name"], "a.png");
    s.mark(
        &a["id"],
        json!({"flag": 1, "rating": 4, "keywords_add": ["lake"]}),
    );
    drop(s);

    // The outer one: the inner's marks are there, and one made here...
    let s = n.open(&n.outer());
    assert_eq!(s.total(), 4);
    let up = s.get("/api/folders")["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"] == "up")
        .cloned()
        .unwrap();
    let photos = s.get(&format!("/api/folders/{}/photos", up["id"]));
    assert_eq!(
        (&photos[0]["flag"], &photos[0]["rating"]),
        (&json!(1), &json!(4))
    );
    s.mark(&photos[0]["id"], json!({"rating": 5}));
    s.mark(
        &s.top()[0]["id"],
        json!({"flag": -1, "keywords_add": ["lake", "city"]}),
    );
    drop(s);

    // ... is there in the inner one, which shows only its own.
    let s = n.open(&n.inner());
    let tree = s.get("/api/folders");
    assert_eq!(
        (&tree["folder"]["path"], &tree["folder"]["parent"]),
        (&json!(""), &Value::Null)
    );
    assert_eq!(tree["children"][0]["path"], "deep");
    assert_eq!(
        (s.total(), &s.get("/api/status")["library"]),
        (2, &json!("up"))
    );
    let a = &s.top()[0];
    assert_eq!((&a["flag"], &a["rating"]), (&json!(1), &json!(5)));
    assert_eq!(s.get(&format!("/api/photos/{}", a["id"]))["path"], "a.png");
    let words = s.get("/api/keywords");
    assert_eq!(words, json!([{"path": "lake", "count": 1}]));
    // Nothing above it: neither by number nor by name.
    let root = tree["folder"]["id"].as_i64().unwrap();
    let find = |q: &str| s.get(&format!("/api/search?q={q}&folder={root}&below=true"));
    assert_eq!(find("deep").as_array().unwrap().len(), 1);
    assert_eq!(find("up"), json!([]));
    let below =
        s.0.send("GET", &format!("/api/folders/{root}/below"), true, "")
            .1;
    assert!(
        below.contains("b.png") && !below.contains("top.png"),
        "{below}"
    );

    // A keyword taken off here stays on the photos outside.
    let (code, _) = s.json("POST", "/api/keywords/delete", json!({"path": "lake"}));
    assert_eq!(code, 200);
    assert_eq!(s.get("/api/keywords"), json!([]));
    drop(s);
    let s = n.open(&n.outer());
    assert_eq!(
        s.get("/api/keywords"),
        json!([{"path": "city", "count": 1}, {"path": "lake", "count": 1}])
    );
    drop(s);
    assert_eq!(files(&n.outer()), before);
}

#[test]
fn removing_one_of_the_two_never_takes_the_shared_database() {
    let n = Nested::new();
    let s = n.open(&n.outer());
    s.mark(&s.top()[0]["id"], json!({"flag": 1}));
    drop(s);

    // The outer one removed, from inside the inner one.
    let s = n.open(&n.inner());
    assert_eq!(s.total(), 2);
    let known = |p: &Path| json!({"known": p.to_str().unwrap()});
    let (code, v) = s.json("DELETE", "/api/library", known(&n.outer()));
    assert_eq!(code, 200, "{v}");
    assert_eq!(v["library"]["others"], json!([]));
    assert_eq!((s.total(), s.top().len()), (2, 1));
    drop(s);

    // Added again, it has its marks.
    let s = n.open(&n.outer());
    assert_eq!((s.total(), &s.top()[0]["flag"]), (4, &json!(1)));
    // And the inner one removed from the outer.
    let (code, v) = s.json("DELETE", "/api/library", known(&n.inner()));
    assert_eq!((code, &v["library"]["others"]), (200, &json!([])));
    assert_eq!(s.top()[0]["flag"], 1);
    drop(s);
    let s = n.open(&n.outer());
    assert_eq!((s.total(), &s.top()[0]["flag"]), (4, &json!(1)));
}

#[test]
fn excluded_folders_are_one_list_and_never_a_library() {
    let n = Nested::new();
    drop(n.open(&n.outer()));
    let s = n.open(&n.inner());
    let (code, v) = s.json("PATCH", "/api/settings", json!({"excluded": ["deep"]}));
    assert_eq!((code, &v["settings"]["excluded"]), (200, &json!(["deep"])));
    s.until("deep to go", |s| s.total() == 1);
    drop(s);

    let s = n.open(&n.outer());
    let list = |s: &Open| s.get("/api/settings")["settings"]["excluded"].clone();
    assert_eq!((s.total(), list(&s)), (3, json!(["up/deep"])));
    let ask = |l: Value| s.json("PATCH", "/api/settings", json!({ "excluded": l }));
    let (code, why) = ask(json!(["up/deep", "up"]));
    assert_eq!(code, 409, "{why}");
    assert!(why.as_str().unwrap().contains("up is a library too"));
    assert_eq!(ask(json!(["up/deep", "else"])).0, 200);
    drop(s);

    // The inner one sees its part, and taking it back leaves the rest.
    let s = n.open(&n.inner());
    assert_eq!(list(&s), json!(["deep"]));
    assert_eq!(
        s.json("PATCH", "/api/settings", json!({"excluded": []})).0,
        200
    );
    s.until("deep to come back", |s| s.total() == 2);
    drop(s);
    let s = n.open(&n.outer());
    assert_eq!((s.total(), list(&s)), (3, json!(["else"])));
}

/// A folder that scans pass over is no part of the outer index: its photos
/// would go missing with the outer library's next scan.
#[test]
fn a_hidden_folder_keeps_a_database_of_its_own() {
    let n = Nested::new();
    let hidden = n.outer().join(".private");
    std::fs::rename(n.outer().join("else"), &hidden).unwrap();
    drop(n.open(&n.outer()));
    assert_eq!(n.open(&hidden).total(), 1);
    assert!(
        n.dir().join("data/libraries/2/photorx.db").is_file(),
        "{}",
        n.stderr()
    );
}

#[test]
fn a_library_inside_follows_its_folder_when_that_is_renamed() {
    let n = Nested::new();
    drop(n.open(&n.outer()));
    let s = n.open(&n.inner());
    s.mark(&s.top()[0]["id"], json!({"flag": 1}));
    s.json("PATCH", "/api/settings", json!({"excluded": ["deep"]}));
    s.until("deep to go", |s| s.total() == 1);
    drop(s);

    let s = n.open(&n.outer());
    let now = n.outer().join("up-2024");
    std::fs::rename(n.inner(), &now).unwrap();
    s.until("the rename to be seen", |s| {
        s.get("/api/status")["renamed"] != json!([])
    });
    let said = json!([{"from": "up", "to": "up-2024", "photos": 2}]);
    assert_eq!(s.get("/api/status")["renamed"], said);
    assert_eq!(s.json("POST", "/api/renamed/read", Value::Null).0, 204);
    assert_eq!(s.get("/api/status")["renamed"], json!([]));
    let settings = s.get("/api/settings");
    assert_eq!(
        settings["library"]["others"][0]["path"],
        now.to_str().unwrap()
    );
    assert_eq!(settings["settings"]["excluded"], json!(["up-2024/deep"]));
    s.until("deep to go again", |s| s.total() == 3);
    drop(s);

    let s = n.open(&now);
    assert_eq!((s.total(), &s.top()[0]["flag"]), (1, &json!(1)));
}

/// The library that is open, chosen in Settings, renamed under it; then again
/// while photoRx is off.
#[test]
fn the_open_library_is_found_again_under_its_new_name() {
    let n = Nested::new();
    drop(n.open(&n.outer()));
    let s = n.open(&n.outer());
    s.mark(&s.top()[0]["id"], json!({"flag": -1}));
    drop(s);
    let config = n.dir().join("data/config.toml");
    drop(n.open(&n.inner()));
    let text = std::fs::read_to_string(&config).unwrap();
    let chosen = |p: &Path| format!("library = {:?}", p.to_str().unwrap());
    let text = text.replace(&chosen(&n.outer()), &chosen(&n.inner()));
    std::fs::write(&config, text).unwrap();

    let start = || n.start();
    let library = |s: &Open| {
        // Starting again, it does not answer for a moment.
        let ask = || s.get("/api/settings")["library"]["path"].clone();
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).unwrap_or(Value::Null)
    };
    let s = start();
    s.scanned();
    s.mark(&s.top()[0]["id"], json!({"rating": 3}));
    let (second, third) = (n.outer().join("up 2"), n.outer().join("up 3"));
    std::fs::rename(n.inner(), &second).unwrap();
    s.until("the new name", |s| library(s) == second.to_str().unwrap());
    s.scanned();
    assert_eq!((s.total(), &s.top()[0]["rating"]), (2, &json!(3)));
    let said = &s.get("/api/status")["renamed"];
    assert_eq!(said[0], json!({"from": "up", "to": "up 2", "photos": 2}));
    drop(s);

    std::fs::rename(&second, &third).unwrap();
    let s = start();
    s.until("the newer name", |s| library(s) == third.to_str().unwrap());
    s.scanned();
    assert_eq!((s.total(), &s.top()[0]["rating"]), (2, &json!(3)));
    drop(s);
    assert_eq!(n.open(&n.outer()).total(), 4);
}

#[test]
fn a_forgotten_library_is_put_back_from_its_marks() {
    let n = Nested::new();
    let elsewhere = n.dir().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    drop(n.open(&elsewhere)); // so that the library is not the first
    let s = n.open(&n.outer());
    s.mark(&s.top()[0]["id"], json!({"flag": 1, "notes": "Print it"}));
    drop(s);
    let s = n.open(&n.inner());
    s.mark(
        &s.top()[0]["id"],
        json!({"rating": 5, "keywords_add": ["lake"]}),
    );
    s.until("the headers", |s| {
        let id = &s.top()[0]["id"];
        s.get(&format!("/api/photos/{id}"))["width"] == 64
    });
    drop(s);

    let s = n.open(&elsewhere);
    let known = |p: &Path| json!({"known": p.to_str().unwrap()});
    let forget = |p: &Path| s.json("POST", "/api/library/forget", known(p));
    let index = n.dir().join("data/libraries/2/photorx.db");
    // Not before it is removed, nor while one inside uses it.
    assert_eq!(forget(&n.outer()).0, 400);
    let (_, v) = s.json("DELETE", "/api/library", known(&n.outer()));
    assert_eq!(v["library"]["removed"][0]["used_by"], json!(["up"]));
    let (code, why) = forget(&n.outer());
    assert_eq!(
        (code, why),
        (409, json!("up still uses its stars and edits"))
    );
    s.json("DELETE", "/api/library", known(&n.inner()));
    assert!(index.is_file());
    let (code, v) = forget(&n.outer());
    assert_eq!(code, 200, "{v}");
    assert!(!index.exists());
    let name = v["marks"]["name"].as_str().unwrap().to_string();
    assert_eq!(
        (&v["marks"]["photos"], &v["marks"]["libraries"]),
        (&json!(2), &json!([]))
    );
    assert_eq!(v["settings"]["library"]["removed"], json!([]));
    assert_eq!(s.get("/api/marks")[0]["name"], name.as_str());
    let text = s.0.send("GET", &format!("/api/marks/{name}"), true, "").1;
    assert!(text.contains("Print it") && text.contains("attachment"));
    drop(s);

    // Its folder renamed since, and added again: found by what is in them.
    std::fs::rename(n.inner(), n.outer().join("renamed")).unwrap();
    let s = n.open(&n.outer());
    assert_eq!(s.top()[0]["flag"], 0);
    let ask = json!({ "name": name });
    assert_eq!(s.json("POST", "/api/marks/restore", ask).0, 202);
    s.until("the marks", |s| {
        s.get("/api/status")["restoring"]["missing"] == json!([])
    });
    assert_eq!(s.get("/api/status")["restoring"]["found"], 2);
    assert_eq!(s.top()[0]["flag"], 1);
    assert_eq!(
        s.get("/api/keywords"),
        json!([{"path": "lake", "count": 1}])
    );
    assert_eq!(s.json("POST", "/api/restored/read", Value::Null).0, 204);
    assert_eq!(s.get("/api/status")["restoring"], Value::Null);
}

#[test]
fn a_first_library_is_chosen_on_the_page() {
    let n = Nested::new();
    for d in ["else/deeper", "trash", ".hidden"] {
        std::fs::create_dir_all(n.outer().join(d)).unwrap();
    }
    std::fs::copy(n.outer().join("top.png"), n.outer().join("trash/x.png")).unwrap();
    let before = files(&n.outer());
    let s = n.start();
    s.scanned();
    let l = s.library();
    assert_eq!((&l["state"], &l["others"]), (&json!("none"), &json!([])));
    assert_eq!(s.total(), 0);
    assert!(!n.dir().join("data/photorx.db").exists());

    // What is in it, a folder at a time.
    let v = s.get("/api/library/look?path=library");
    assert_eq!(
        (&v["name"], &v["known"]),
        (&json!("library"), &json!(false))
    );
    let dirs: Vec<_> = v["dirs"].as_array().unwrap().iter().collect();
    let names: Vec<_> = dirs.iter().map(|d| (&d["path"], &d["more"])).collect();
    let (yes, no) = (json!(true), json!(false));
    assert_eq!(
        names,
        [
            (&json!("else"), &yes),
            (&json!("trash"), &no),
            (&json!("up"), &yes)
        ]
    );
    let v = s.get("/api/library/look?path=library&at=up");
    assert_eq!(v["dirs"][0]["path"], "up/deep");
    for no in ["path=library&at=..", "path=/etc", "path=data", "path=nope"] {
        let (code, _) = s.json("GET", &format!("/api/library/look?{no}"), Value::Null);
        assert_eq!(code, 400, "{no}");
    }

    // A library inside cannot be in a folder left out.
    let bad = json!({"path": "library", "excluded": ["up"], "inside": ["up/deep"]});
    assert_eq!(s.json("POST", "/api/library", bad).0, 400);
    assert_eq!(s.library()["state"], "none");

    let add = json!({"path": "library", "excluded": ["trash", "else"], "inside": ["up"]});
    s.again("POST", "/api/library", add);
    let l = s.library();
    assert_eq!(
        (&l["state"], &l["name"]),
        (&json!("open"), &json!("library"))
    );
    assert_eq!(
        (&l["others"][0]["name"], &l["others"][0]["inside"]),
        (&json!("up"), &json!("library"))
    );
    assert_eq!(s.total(), 3);
    assert_eq!(
        s.get("/api/settings")["settings"]["excluded"],
        json!(["else", "trash"])
    );
    assert!(!n.dir().join("data/no-library").exists());
    assert_eq!(files(&n.outer()), before);

    // One inside it shares its scan, so has nothing to choose.
    let v = s.get("/api/library/look?path=library/up/deep");
    assert_eq!(v["inside"], "library");
    let v = s.get("/api/library/look?path=library");
    assert_eq!(
        (&v["known"], &v["dirs"][2]["library"]),
        (&json!(true), &json!(true))
    );
    let (code, _) = s.json(
        "POST",
        "/api/library",
        json!({"path": "library/up/deep", "excluded": ["x"]}),
    );
    assert_eq!(code, 400);

    // The one in use is taken off: the next one opens, then none is left,
    // and what was chosen is offered again.
    let known = |p: PathBuf| json!({ "known": p });
    s.again("DELETE", "/api/library", known(n.outer()));
    assert_eq!((s.library()["name"].clone(), s.total()), (json!("up"), 2));
    s.again("DELETE", "/api/library", known(n.inner()));
    let l = s.library();
    assert_eq!(
        (&l["state"], &l["removed"][0]["name"]),
        (&json!("none"), &json!("library"))
    );
    let v = s.get("/api/library/look?path=library");
    assert_eq!(v["excluded"], json!(["else", "trash"]));
}

#[test]
fn a_library_that_was_moved_is_found_again() {
    let n = Nested::new();
    let s = n.start();
    s.again(
        "POST",
        "/api/library",
        json!({"path": "library", "inside": ["up"]}),
    );
    s.mark(&s.top()[0]["id"], json!({"rating": 3}));
    drop(s);
    let now = n.dir().join("moved");
    std::fs::rename(n.outer(), &now).unwrap();
    std::fs::create_dir_all(n.dir().join("wrong")).unwrap();

    let s = n.start();
    // Its index opens all the same, with every photo in it.
    let l = s.library();
    assert_eq!(
        (&l["state"], &l["name"]),
        (&json!("open"), &json!("library"))
    );
    assert_eq!(l["others"][0]["lost"], true);
    s.until("the folder to be missed", |s| s.away() == "missing");
    assert_eq!((s.total(), &s.top()[0]["rating"]), (4, &json!(3)));
    let find = |p: &str| json!({"known": n.outer(), "path": p});
    let (code, why) = s.json("POST", "/api/library/moved", find("wrong"));
    assert_eq!(
        (code, why),
        (400, json!("none of library's photos are in wrong"))
    );
    s.again("POST", "/api/library/moved", find("moved"));
    let l = s.library();
    assert_eq!((&l["state"], &l["name"]), (&json!("open"), &json!("moved")));
    assert_eq!(l["others"][0]["path"], json!(now.join("up")));
    assert_eq!((s.total(), &s.top()[0]["rating"]), (4, &json!(3)));
    drop(s);

    // A drive that is late: all goes on by itself once it is there.
    std::fs::rename(&now, n.outer()).unwrap();
    let s = n.start();
    s.until("the drive to be missed", |s| s.away() == "missing");
    std::fs::rename(n.outer(), &now).unwrap();
    s.until("the drive", |s| s.away().is_null());
    s.scanned();
    assert_eq!(
        (s.library()["state"].clone(), s.total()),
        (json!("open"), 4)
    );
}

#[test]
fn without_its_drive_a_library_keeps_every_photo() {
    let n = Nested::new();
    let s = n.start();
    s.again("POST", "/api/library", json!({"path": "library"}));
    let photo = s.top()[0].clone();
    s.mark(&photo["id"], json!({"rating": 5}));
    let total = s.total();

    // Pulled out while photoRx runs: the folder it was connected at stays,
    // empty.
    let real = n.dir().join("elsewhere");
    std::fs::rename(n.outer(), &real).unwrap();
    std::fs::create_dir(n.outer()).unwrap();
    s.until("the drive to be missed", |s| s.away() == "empty");
    // Asked to look, it finds nothing gone.
    assert_eq!(
        s.json("POST", "/api/rescan", json!({"look": "full"})).0,
        202
    );
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(s.total(), total);
    assert_eq!(
        s.get("/api/library/kept"),
        json!(1),
        "read back and counted"
    );
    // A photo can still be judged; its file says why it does not open.
    s.mark(&photo["id"], json!({"rating": 2}));
    let (code, why) = s.json(
        "GET",
        &format!("/api/photos/{}/raw", photo["id"]),
        Value::Null,
    );
    assert_eq!(code, 503, "{why}");
    drop(s);

    // The same when photoRx starts without it.
    let s = n.start();
    s.until("the drive to be missed", |s| s.away() == "empty");
    assert_eq!((s.total(), &s.top()[0]["rating"]), (total, &json!(2)));

    // Back, with a photo more.
    std::fs::remove_dir(n.outer()).unwrap();
    std::fs::rename(&real, n.outer()).unwrap();
    std::fs::copy(
        n.outer().join(photo["name"].as_str().unwrap()),
        n.outer().join("new.png"),
    )
    .unwrap();
    s.until("the new photo", |s| {
        s.away().is_null() && s.total() == total + 1
    });
    assert_eq!(s.library()["others"], json!([]));
}

#[test]
fn a_marks_file_is_put_back_as_its_library_is_added_again() {
    let n = Nested::new();
    std::fs::create_dir_all(n.dir().join("other")).unwrap();
    let s = n.start();
    s.again(
        "POST",
        "/api/library",
        json!({"path": "library", "excluded": ["else"], "inside": ["up"]}),
    );
    s.mark(&s.top()[0]["id"], json!({"rating": 3}));
    s.again("POST", "/api/library", json!({"path": "other"}));
    for p in [n.inner(), n.outer()] {
        s.json("DELETE", "/api/library", json!({ "known": p }));
    }
    let (code, _) = s.json("POST", "/api/library/forget", json!({"known": n.outer()}));
    assert_eq!(code, 200);
    let v = s.get("/api/library/look?path=library");
    let m = &v["marks"][0];
    assert_eq!(
        (&m["photos"], &m["excluded"]),
        (&json!(1), &json!(["else"]))
    );
    s.again(
        "POST",
        "/api/library",
        json!({"path": "library", "excluded": m["excluded"], "inside": m["libraries"], "restore": m["name"]}),
    );
    s.until("the marks", |s| {
        s.get("/api/status")["restoring"]["missing"] == json!([])
    });
    assert_eq!((s.total(), &s.top()[0]["rating"]), (3, &json!(3)));
}
