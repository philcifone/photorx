//! A layout over the API: made, saved over what was read, its photos shown with
//! their edits in the library, and exported beside the photos without touching one.

mod common;

use common::{Server, TOKEN, library};
use serde_json::{Value, json};

#[test]
fn a_layout_is_made_saved_edited_and_exported() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    let ask = |method: &str, path: &str, body: Value| -> (u16, Value) {
        let text = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (status, said) = s.send(method, path, true, &text);
        (
            status,
            said.split_once("\r\n\r\n")
                .and_then(|(_, body)| serde_json::from_str(body).ok())
                .unwrap_or(Value::Null),
        )
    };
    let page = |items: Value| json!({ "v": 1, "w": 2, "h": 3, "dpi": 72, "fill": "#ffffff", "items": items });

    // The first index runs behind the server's back: wait for a photo.
    let start = std::time::Instant::now();
    while ask("GET", "/api/photos/2/edit", Value::Null).0 == 404 && start.elapsed().as_secs() < 30 {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let new = json!({ "page": page(json!([])), "photos": [1, 2] });
    let (status, made) = ask("POST", "/api/layouts", new);
    assert_eq!(status, 200, "{made}");
    let at = format!("/api/layouts/{}", made["id"]);
    // The library's other file is no photo at all.
    let photos = made["photos"].as_array().unwrap();
    let lake = photos.iter().find(|p| p["name"] == "lake.png").unwrap();
    let slot = lake["slot"].as_str().unwrap().to_owned();

    // Saved over what was read, and not over anything else.
    let items = json!([
        { "id": "a", "kind": "photo", "slot": slot, "center": [0.5, 0.5], "size": [0.5, 0.4] },
        { "id": "b", "kind": "text", "color": { "from": "#ff0000", "to": "#0000ff" },
          "words": "Hi", "font": "young-serif", "size": 0.1, "at": [0.1, 0.8], "width": 0.5 },
    ]);
    let save = |base: &Value| {
        ask(
            "PUT",
            &at,
            json!({ "name": "Card", "page": page(items.clone()), "base": base }),
        )
    };
    let (status, saved) = save(&made["updated_at"]);
    assert_eq!(status, 200, "{saved}");
    // Not over an older one; the same sent again is no conflict.
    let old = json!({ "name": "Other", "page": page(json!([])), "base": 1 });
    assert_eq!(ask("PUT", &at, old).0, 409);
    assert_eq!(save(&json!(1)).1, saved);

    // Its photo has the library's edit, as it is now: a new picture, here and on the
    // shelf, when that is made, and when it is taken away.
    let stamps = || {
        let here = ask("GET", &at, Value::Null).1;
        let photos = here["photos"].as_array().unwrap().clone();
        let lake = photos.into_iter().find(|p| p["slot"] == slot.as_str());
        let shelf = ask("GET", "/api/layouts", Value::Null).1;
        (lake.unwrap()["stamp"].clone(), shelf[0]["stamp"].clone())
    };
    let bare = stamps();
    let edit = json!({ "recipe": { "channels": 1, "steps": [], "crop": { "x": 0, "y": 0, "w": 0.25, "h": 1 } }, "state": { "steps": [] } });
    let own = format!("/api/photos/{}/edit", lake["photo_id"]);
    let (status, said) = ask("PUT", &own, edit.clone());
    assert_eq!(status, 200, "{said}");
    let edited = stamps();
    assert!(edited.0 != bare.0 && edited.1 != bare.1);
    let gone = format!("{own}?base={}", said["updated_at"]);
    assert_eq!(ask("DELETE", &gone, Value::Null).0, 204);
    assert_eq!(stamps(), bare);
    assert_eq!(ask("PUT", &own, edit).0, 200);

    // The shelf says which photos are on its page; the size is the edited picture's.
    let listed = ask("GET", "/api/layouts", Value::Null).1;
    assert_eq!(listed[0]["photos"], json!([lake["photo_id"]]));
    let whole = ask(
        "GET",
        &format!("/api/photos/{}", lake["photo_id"]),
        Value::Null,
    )
    .1;
    let (_, size) = ask("GET", &format!("{at}/photos/{slot}/size"), Value::Null);
    assert_eq!(size["h"], whole["height"], "{size}");
    assert_eq!(
        size["w"].as_f64().unwrap(),
        (whole["width"].as_f64().unwrap() / 4.0).round()
    );

    // The same for the photo on no layout; and for one that is not there.
    let of = |id: &Value| ask("GET", &format!("/api/photos/{id}/size"), Value::Null);
    assert_eq!(of(&lake["photo_id"]).1, size);
    assert_eq!(of(&json!(999_999)).0, 404);

    // Placed on another layout it is a picture there; never on itself.
    let outer = json!({ "page": page(json!([])), "layouts": [made["id"]] });
    let (status, outer) = ask("POST", "/api/layouts", outer);
    assert_eq!(status, 200, "{outer}");
    let put = |on: &Value, layout: &Value| {
        ask(
            "POST",
            &format!("/api/layouts/{on}/photos"),
            json!({ "layout": layout }),
        )
        .0
    };
    assert_eq!(put(&made["id"], &outer["id"]), 400);
    assert_eq!(put(&made["id"], &made["id"]), 400);
    let there = format!("/api/layouts/{}", outer["id"]);
    let (_, size) = ask("GET", &format!("{there}/photos/p1/size"), Value::Null);
    assert_eq!(size, json!({ "w": 144, "h": 216 }));
    let items = json!([{ "id": "a", "kind": "photo", "slot": "p1", "center": [0.5, 0.5], "size": [0.4, 0.6] }]);
    let body = json!({ "name": "Outer", "page": page(items), "base": outer["updated_at"] });
    assert_eq!(ask("PUT", &there, body).0, 200);
    let listed = ask("GET", "/api/layouts", Value::Null).1;
    let on = listed
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == outer["id"]);
    assert_eq!(on.unwrap()["photos"], json!([lake["photo_id"]]));
    let (status, said) = ask("POST", &format!("{there}/export"), json!({ "as": "png" }));
    assert_eq!(status, 200, "{said}");

    // Exported, and again over its own file.
    let (status, first) = ask(
        "POST",
        &format!("{at}/export"),
        json!({ "as": "pdf", "beside": true }),
    );
    assert_eq!(status, 200, "{first}");
    assert_eq!(first["files"].as_array().unwrap().len(), 2);
    let (_, again) = ask(
        "POST",
        &format!("{at}/export"),
        json!({ "as": "pdf", "beside": true }),
    );
    assert_eq!(first, again);

    // At another size: laid out for it by the page, a file of its own, and the
    // layout as it was.
    let mut small = page(json!([]));
    (small["w"], small["h"]) = (json!(5), json!(7));
    let mut sized = serde_json::Map::new();
    sized.insert(made["id"].to_string(), small);
    let body = json!({ "as": "jpeg", "size": { "name": "5x7", "pages": sized } });
    let (status, said) = ask("POST", &format!("{at}/export"), body);
    assert_eq!(status, 200, "{said}");
    let said = said["files"][0].as_str().unwrap();
    assert!(said.ends_with("/Card 5x7.jpg"), "{said}");
    let file = tmp.path().join(said.strip_prefix("~/").unwrap());
    assert_eq!(image::image_dimensions(file).unwrap(), (5 * 72, 7 * 72));
    assert_eq!(ask("GET", &at, Value::Null).1["page"]["w"], 2);
    let body = json!({ "as": "jpeg", "size": { "name": "5x7", "pages": {} } });
    assert_eq!(ask("POST", &format!("{at}/export"), body).0, 400);

    // Its pages in another order, never without its own.
    let (inner, other) = (&made["id"], &outer["id"]);
    let export = |pages: Value| {
        let body = json!({ "as": "pdf", "pages": pages });
        ask("POST", &format!("{at}/export"), body)
    };
    assert_eq!(export(json!([other, inner])).0, 200);
    assert_eq!(export(json!([other])).0, 400);

    // Photos and layouts as the pages of one PDF, asked for and then asked after.
    let book = |pages: Value| {
        let body = json!({ "pages": pages, "paper": "letter", "name": "All.pdf" });
        let (status, mut far) = ask("POST", "/api/book", body);
        assert_eq!(status, 200, "{far}");
        while far["link"].is_null() && far["error"].is_null() {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let id = far["id"].as_str().unwrap().to_owned();
            far = ask("GET", &format!("/api/book/{id}"), Value::Null).1;
        }
        far
    };
    let far = book(json!([{ "layout": outer["id"] }, { "photo": lake["photo_id"] }]));
    assert_eq!(
        (&far["done"], &far["pages"]),
        (&json!(2), &json!(2)),
        "{far}"
    );
    let url = far["link"]["url"].as_str().unwrap();
    assert!(url.ends_with("/All.pdf"));
    // The layout at its own 2 by 3 inches, then the photo on paper.
    let (status, file) = s.send("GET", url, true, "");
    assert_eq!(status, 200);
    let own = file
        .find("/MediaBox [0 0 144.00 216.00]")
        .expect("the layout's page");
    let on_paper = file
        .find("[0 0 792.00 612.00]")
        .or(file.find("[0 0 612.00 792.00]"));
    assert!(on_paper.expect("the photo's page") > own);
    let gone = book(json!([{ "photo": 9999 }]));
    assert!(gone["error"].is_string() && gone["link"].is_null());

    // A page with no fill is clear in a PNG and a TIFF.
    let (_, bare) = ask(
        "POST",
        "/api/layouts",
        json!({ "name": "Clear", "page": { "v": 1, "w": 2, "h": 2, "dpi": 72, "items": [] } }),
    );
    for (kind, alpha) in [("png", true), ("tiff", true), ("jpeg", false)] {
        let (status, made) = ask(
            "POST",
            &format!("/api/layouts/{}/export", bare["id"]),
            json!({ "as": kind }),
        );
        assert_eq!(status, 200, "{made}");
        // It is said from the home folder, which here is the test's.
        let said = made["files"][0].as_str().unwrap();
        let file = said
            .strip_prefix("~/")
            .map_or_else(|| said.into(), |rest| tmp.path().join(rest));
        let img = image::open(&file).unwrap();
        assert_eq!(img.color().has_alpha(), alpha, "{kind}");
        assert_eq!(img.to_rgba8()[(9, 9)].0[3] == 0, alpha, "{kind}");
    }

    assert!(matches!(ask("DELETE", &at, Value::Null).0, 200 | 204));
    assert_eq!(ask("GET", &at, Value::Null).0, 404);
}

/// A dupe is one more entry for the same file: its own edit, stars, name and place
/// on a layout, and nothing new on the disk.
#[test]
fn a_dupe_has_an_edit_of_its_own_and_makes_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let args = ["--token-file", token_file.to_str().unwrap()];
    let s = Server::start(tmp.path(), "", &args);
    let ask = |method: &str, path: &str, body: Value| -> (u16, Value) {
        let text = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (status, said) = s.send(method, path, true, &text);
        let body = said.split_once("\r\n\r\n").map_or("", |(_, b)| b);
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    };
    let start = std::time::Instant::now();
    while ask("GET", "/api/photos/2/edit", Value::Null).0 == 404 && start.elapsed().as_secs() < 30 {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let files = || {
        let mut all: Vec<_> = walkdir::WalkDir::new(tmp.path().join("library"))
            .into_iter()
            .map(|e| e.unwrap().path().to_owned())
            .collect();
        all.sort();
        all
    };
    let before = files();
    assert!(before.len() > 1, "the library is where this looks");

    // The other file is no photo at all.
    let lake = (1..3)
        .find(|n| ask("GET", &format!("/api/photos/{n}"), Value::Null).1["name"] == "lake.png")
        .unwrap();
    let photo = format!("/api/photos/{lake}");

    let edit = |x: f64| json!({ "recipe": { "channels": 1, "steps": [], "crop": { "x": x, "y": 0, "w": 0.25, "h": 1 } }, "state": { "steps": [] } });
    let (_, own) = ask("PUT", &format!("{photo}/edit"), edit(0.0));
    ask("PATCH", &photo, json!({ "rating": 3 }));
    let (status, dupe) = ask("POST", &format!("{photo}/dupe"), Value::Null);
    assert_eq!(status, 200, "{dupe}");
    assert_eq!(
        (&dupe["dupe_of"], &dupe["rating"]),
        (&json!(lake), &json!(3))
    );
    assert!(
        dupe["name"].as_str().unwrap().contains("-dupe_1."),
        "{dupe}"
    );
    let at = format!("/api/photos/{}", dupe["id"]);

    // It starts from the photo's edit, and from then on each has its own.
    let (_, mut theirs) = ask("GET", &format!("{at}/edit"), Value::Null);
    assert_eq!(theirs["recipe"], own["recipe"]);
    theirs["recipe"]["crop"]["x"] = json!(0.5);
    theirs["base"] = theirs["updated_at"].clone();
    assert_eq!(ask("PUT", &format!("{at}/edit"), theirs).0, 200);
    ask("PATCH", &at, json!({ "rating": 5 }));
    let (_, still) = ask("GET", &format!("{photo}/edit"), Value::Null);
    assert_eq!(still["recipe"], own["recipe"]);
    assert_eq!(ask("GET", &photo, Value::Null).1["rating"], 3);
    assert_eq!(
        ask("GET", &format!("/api/thumb/{}/g", dupe["id"]), Value::Null).0,
        200
    );

    // The grid's two lists both say whose dupe it is.
    let (_, root) = ask("GET", "/api/folders", Value::Null);
    let (_, below) = ask(
        "GET",
        &format!("/api/folders/{}/below", root["folder"]["id"]),
        Value::Null,
    );
    let rows = below["photos"].as_array().unwrap();
    let row = rows.iter().find(|r| r[0] == dupe["id"]).unwrap();
    assert_eq!(row[12], lake);

    // Exported, it has its own name.
    let (_, said) = ask(
        "POST",
        &format!("{at}/suggest"),
        json!({ "format": "jpeg" }),
    );
    assert!(said["name"].as_str().unwrap().contains("-dupe_1"), "{said}");

    // Only a dupe can be removed; its place on a layout is then an empty one.
    let page = json!({ "v": 1, "w": 2, "h": 3, "dpi": 72, "fill": "#ffffff", "items": [] });
    let (_, made) = ask(
        "POST",
        "/api/layouts",
        json!({ "page": page, "photos": [dupe["id"]] }),
    );
    assert_eq!(ask("DELETE", &format!("{photo}/dupe"), Value::Null).0, 404);
    assert_eq!(ask("DELETE", &format!("{at}/dupe"), Value::Null).0, 204);
    assert_eq!(ask("GET", &at, Value::Null).0, 404);
    let (_, here) = ask("GET", &format!("/api/layouts/{}", made["id"]), Value::Null);
    assert_eq!(here["photos"][0]["missing"], true);
    assert_eq!(files(), before);
}

/// A dupe of a `.phrx` starts from the steps in the file, and is not that file: it is
/// never saved over it, and the file saved again leaves the dupe as it was.
#[test]
fn a_dupe_of_a_project_is_never_saved_over_it() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let args = ["--token-file", token_file.to_str().unwrap()];
    let s = Server::start(tmp.path(), "", &args);
    let ask = |method: &str, path: &str, body: Value| -> (u16, Value) {
        let text = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (status, said) = s.send(method, path, true, &text);
        let body = said.split_once("\r\n\r\n").map_or("", |(_, b)| b);
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    };
    let named = |name: &str| -> i64 {
        let start = std::time::Instant::now();
        loop {
            let id = (1..9)
                .find(|n| ask("GET", &format!("/api/photos/{n}"), Value::Null).1["name"] == name);
            if let Some(id) = id {
                return id;
            }
            assert!(start.elapsed().as_secs() < 30, "{name} is not listed");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    let crop = |x: f64| json!({ "channels": 1, "steps": [], "crop": { "x": x, "y": 0, "w": 0.25, "h": 1 } });
    let at = |id: i64, what: &str| format!("/api/photos/{id}{what}");

    // A project in the library, made by photoRx.
    let lake = named("lake.png");
    let save = json!({ "recipe": crop(0.5), "format": "phrx", "name": "card" });
    let (status, said) = ask("POST", &at(lake, "/save-to"), save);
    assert_eq!(status, 200, "{said}");
    let file = tmp.path().join("library/card.phrx");
    std::fs::copy(tmp.path().join("data/exports/card.phrx"), &file).unwrap();
    ask("POST", "/api/rescan", json!({ "look": "full" }));
    let card = named("card.phrx");
    // Opened in Edit, it may be saved over.
    let own = ask("GET", &at(card, "/edit"), Value::Null).1;
    assert_eq!(own["recipe"]["crop"]["x"], 0.5);
    let over = |id: i64| ask("GET", &at(id, "/last-save"), Value::Null).1;
    assert_eq!(over(card)["file"], "card.phrx");

    let (status, dupe) = ask("POST", &at(card, "/dupe"), Value::Null);
    assert_eq!(status, 200, "{dupe}");
    assert_eq!(dupe["name"], "card-dupe_1.phrx");
    let dupe = dupe["id"].as_i64().unwrap();
    let edit = |id: i64| ask("GET", &at(id, "/edit"), Value::Null).1;
    assert_eq!(edit(dupe)["recipe"]["crop"], own["recipe"]["crop"]);
    assert_eq!(
        s.send("GET", &format!("/api/thumb/{dupe}/g"), true, "").0,
        200
    );

    // Changed, it has nowhere to save over, and the file is as it was.
    let before = std::fs::read(&file).unwrap();
    let new = json!({ "recipe": crop(0.1), "base": edit(dupe)["updated_at"] });
    assert_eq!(ask("PUT", &at(dupe, "/edit"), new).0, 200);
    assert_eq!(over(dupe), Value::Null);
    let (status, _) = ask(
        "POST",
        &at(dupe, "/save-over"),
        json!({ "recipe": crop(0.1) }),
    );
    assert_eq!(status, 400);
    assert_eq!(std::fs::read(&file).unwrap(), before);

    // The project itself still saves over its file, and the dupe keeps its edit.
    let (status, said) = ask(
        "POST",
        &at(card, "/save-over"),
        json!({ "recipe": crop(0.7) }),
    );
    assert_eq!(status, 200, "{said}");
    assert_ne!(std::fs::read(&file).unwrap(), before);
    ask("POST", "/api/rescan", json!({ "look": "full" }));
    assert_eq!(edit(card)["recipe"]["crop"]["x"], 0.7);
    assert_eq!(edit(dupe)["recipe"]["crop"]["x"], 0.1);
}
