//! Signing a browser in with `?token=`.

mod common;

use common::{Server, TOKEN, library};

/// The sign-in cookie is Secure when the browser came over HTTPS, as a proxy
/// in front says; over plain HTTP it is not, or a browser would refuse it and
/// nobody on the LAN could sign in. (From glitchRx.)
#[test]
fn the_sign_in_cookie_is_secure_over_https() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    let cases: &[(Option<&str>, bool)] = &[
        (None, false),
        (Some("http"), false),
        (Some("https"), true),
        (Some("HTTPS"), true),
        // Through several proxies: the browser's own side comes first.
        (Some("https, http"), true),
        (Some("http, https"), false),
        (Some(""), false),
    ];
    assert_eq!(s.send("GET", "/api/status", false, "").0, 401);
    let mut names = Vec::new();
    for (proto, secure) in cases {
        let proto = proto.map(|p| format!("X-Forwarded-Proto: {p}"));
        let headers: Vec<&str> = proto.as_deref().into_iter().collect();
        let (status, said) = s.ask("GET", &format!("/?token={TOKEN}"), &headers, "");
        assert_eq!(status, 303, "{said}");
        let set: Vec<&str> = said
            .lines()
            .filter_map(|l| l.strip_prefix("set-cookie: "))
            .collect();
        assert_eq!(set.len(), 1, "{said}");
        assert_eq!(set[0].ends_with("; Secure"), *secure, "{proto:?}: {set:?}");
        // Its own name over HTTPS, and the server takes it back.
        let cookie = set[0].split(';').next().unwrap();
        assert_eq!(cookie.starts_with("__Secure-"), *secure, "{cookie}");
        let back = format!("Cookie: {cookie}");
        assert_eq!(s.ask("GET", "/api/status", &[&back], "").0, 200);
        names.push(cookie.split('=').next().unwrap().to_string());
    }
    // Both at once, as a browser used both ways sends them, one out of date.
    let both = format!("Cookie: {}=old; {}={TOKEN}", names[2], names[0]);
    assert_eq!(s.ask("GET", "/api/status", &[&both], "").0, 200);
    let neither = format!("Cookie: {}=old", names[2]);
    assert_eq!(s.ask("GET", "/api/status", &[&neither], "").0, 401);
}

/// The sign-in page says so when a token did not fit, and does not on a first visit.
#[test]
fn the_sign_in_page_says_a_token_was_wrong() {
    let tmp = tempfile::tempdir().unwrap();
    library(tmp.path());
    let token_file = tmp.path().join("token");
    std::fs::write(&token_file, TOKEN).unwrap();
    let s = Server::start(
        tmp.path(),
        "",
        &["--token-file", token_file.to_str().unwrap()],
    );
    let page = ["Accept: text/html"];
    let (status, first) = s.ask("GET", "/", &page, "");
    assert_eq!(status, 401);
    assert!(first.contains("Access token") && !first.contains("not the right one"));
    let (status, again) = s.ask("GET", "/?token=nope", &page, "");
    assert_eq!(status, 401);
    assert!(again.contains("not the right one"), "{again}");
}
