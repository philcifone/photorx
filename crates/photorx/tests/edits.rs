//! A saved edit is replaced only by someone who has read it.

mod common;

use common::{Server, TOKEN, library};

#[test]
fn an_edit_never_read_is_never_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    // The first scan runs behind the server's back: wait for a photo.
    let edit = |x: f64, base: &str| {
        format!(
            r#"{{"recipe":{{"channels":1,"steps":[],"crop":{{"x":{x},"y":0,"w":0.25,"h":1}}}},"state":{{"steps":[]}}{base}}}"#
        )
    };
    let put = |body: &str| s.send("PUT", "/api/photos/1/edit", true, body);
    let start = std::time::Instant::now();
    let (mut status, mut said) = put(&edit(0.1, ""));
    while status == 404 && start.elapsed().as_secs() < 30 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        (status, said) = put(&edit(0.1, ""));
    }
    assert_eq!(status, 200, "{said}");
    let stamp = |said: &str| -> i64 {
        let at = said.find(r#""updated_at":"#).unwrap() + 13;
        said[at..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .unwrap()
    };
    let first = stamp(&said);

    // A page that never read it (or one from before this rule), and an old
    // one: both refused, whether they save, save nothing, or remove.
    let nothing = r#"{"recipe":{"channels":1,"steps":[]},"state":null}"#;
    assert_eq!(put(&edit(0.2, "")).0, 409);
    assert_eq!(put(&edit(0.2, r#","base":null"#)).0, 409);
    assert_eq!(put(&edit(0.2, r#","base":5"#)).0, 409);
    assert_eq!(put(nothing).0, 409);
    assert_eq!(s.send("DELETE", "/api/photos/1/edit", true, "").0, 409);
    let (_, now) = s.send("GET", "/api/photos/1/edit", true, "");
    assert!(now.contains(r#""x":0.1"#), "{now}");
    assert_eq!(stamp(&now), first);

    // One that did read it replaces it; its second try changes nothing.
    let next = edit(0.3, &format!(r#","base":{first}"#));
    let (status, said) = put(&next);
    assert_eq!(status, 200, "{said}");
    let second = stamp(&said);
    assert!(second > first);
    assert_eq!(stamp(&put(&next).1), second);
    let gone = format!("/api/photos/1/edit?base={second}");
    assert_eq!(s.send("DELETE", &gone, true, "").0, 204);
}

/// A raw's look goes by the developing its edit was made with. An edit saved
/// before that was recorded must be told apart from a new one, or a new
/// default look would change every old photo.
#[test]
fn an_edit_of_a_raw_says_which_look_it_has() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    // Never decoded here: the name is enough to be a raw.
    std::fs::remove_file(tmp.path().join("library/broken.png")).unwrap();
    std::fs::write(tmp.path().join("library/a.dng"), b"a raw, by its name").unwrap();
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    let get = |id: u32| s.send("GET", &format!("/api/photos/{id}/edit"), true, "");
    let start = std::time::Instant::now();
    while get(2).0 != 200 || !(get(1).1 + &get(2).1).contains("developing") {
        assert!(start.elapsed().as_secs() < 30, "{:?} {:?}", get(1), get(2));
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let (raw, png) = if get(1).1.contains("developing") {
        (1, 2)
    } else {
        (2, 1)
    };
    assert!(!get(png).1.contains("developing"), "only a raw has a look");
    let new = format!(r#""developing":{}"#, rx_raw::VERSION);
    assert!(get(raw).1.contains(&new), "no edit: today's look");

    let put = |body: &str| s.send("PUT", &format!("/api/photos/{raw}/edit"), true, body);
    // As shot, whichever look: nothing to keep.
    let plain = r#"{"recipe":{"channels":1,"steps":[],"develop":{"version":3}},"state":null}"#;
    assert_eq!(put(plain).0, 200);
    assert!(get(raw).1.contains(r#""updated_at":null"#));
    // An edit that does not say is an old one.
    let old =
        r#"{"recipe":{"channels":1,"steps":[],"crop":{"x":0,"y":0,"w":0.5,"h":1}},"state":null}"#;
    assert_eq!(put(old).0, 200);
    let said = get(raw).1;
    assert!(said.contains(r#""developing":2"#), "{said}");
}

/// A glitchRx project is glitchRx's to edit: photoRx saves and exports no edit
/// of one, but still clears one, and still exports the picture as it is.
#[test]
fn a_glitchrx_project_is_not_edited() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    // The kind goes by the name; nothing here has to read the file.
    std::fs::write(tmp.path().join("library/z.glrx"), b"not read").unwrap();
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    // Its number is whichever the first scan gave it.
    let start = std::time::Instant::now();
    let id = loop {
        let found = (1..=20).find(|id| {
            let (status, said) = s.send("GET", &format!("/api/photos/{id}"), true, "");
            status == 200 && said.contains("z.glrx")
        });
        if let Some(id) = found {
            break id;
        }
        assert!(start.elapsed().as_secs() < 30, "the scan never found it");
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let at = format!("/api/photos/{id}/edit");
    let crop = r#"{"recipe":{"channels":1,"steps":[],"crop":{"x":0,"y":0,"w":0.5,"h":1}}}"#;
    let (status, said) = s.send("PUT", &at, true, crop);
    assert_eq!(status, 403, "{said}");
    assert!(said.contains("glitchRx"), "{said}");
    // Only switched-off steps: nothing renders, but it is an edit.
    let off = r#"{"recipe":{"channels":1,"steps":[]},"state":{"steps":[1]}}"#;
    assert_eq!(s.send("PUT", &at, true, off).0, 403);
    // Nothing to keep, and removing: both allowed.
    let nothing = r#"{"recipe":{"channels":1,"steps":[]},"state":null}"#;
    assert_eq!(s.send("PUT", &at, true, nothing).0, 200);
    assert_eq!(s.send("DELETE", &at, true, "").0, 204);
}

/// An export's own size is for that file alone, and Save over makes it again.
#[test]
fn an_export_is_made_at_the_size_asked_for() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let out = tmp.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    let start = std::time::Instant::now();
    let id = loop {
        let found = (1..=20).find(|id| {
            let (status, said) = s.send("GET", &format!("/api/photos/{id}"), true, "");
            status == 200 && said.contains("lake.png")
        });
        if let Some(id) = found {
            break id;
        }
        assert!(start.elapsed().as_secs() < 30, "the scan never found it");
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let recipe = r#""recipe":{"channels":1,"steps":[]}"#;
    let save = |name: &str, more: &str| {
        let body = format!(r#"{{{recipe},"format":"png","folder":"out","name":"{name}"{more}}}"#);
        s.send("POST", &format!("/api/photos/{id}/save-to"), true, &body)
    };
    let size = |name: &str| image::image_dimensions(out.join(name)).unwrap();

    // The photo is 64 x 48. A tenth of an inch at 320 dpi is 32 pixels.
    let (status, said) = save("small", r#","print":{"inches":0.1,"dpi":320}"#);
    assert_eq!(status, 200, "{said}");
    assert_eq!(size("small.png"), (32, 24));
    let over = format!("/api/photos/{id}/save-over");
    let (status, said) = s.send("POST", &over, true, &format!("{{{recipe}}}"));
    assert_eq!(status, 200, "{said}");
    assert_eq!(size("small.png"), (32, 24));

    // The next one does not remember it, and none is made larger.
    assert_eq!(save("whole", "").0, 200);
    assert_eq!(size("whole.png"), (64, 48));
    assert_eq!(save("large", r#","print":{"inches":10,"dpi":300}"#).0, 200);
    assert_eq!(size("large.png"), (64, 48));
}
