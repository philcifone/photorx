use super::*;

fn page(items: &str, more: &str) -> Page {
    Page::read(&format!(
        r##"{{"v":1,"w":4,"h":2,"dpi":100,"fill":"#ffffff"{more},"items":[{items}]}}"##
    ))
    .unwrap()
}

/// Left half red, right half blue.
fn two() -> RgbImage {
    RgbImage::from_fn(600, 400, |x, _| {
        image::Rgb(if x < 300 { [200, 0, 0] } else { [0, 0, 200] })
    })
}

fn make(p: &Page) -> RgbImage {
    full(p, &mut |_, _| Ok(Some(two()))).unwrap()
}

const PHOTO: &str = r#""kind":"photo","slot":"p1","center":[0.5,0.5]"#;

#[test]
fn a_page_is_its_inches_times_its_dpi() {
    assert_eq!(make(&page("", "")).dimensions(), (400, 200));
}

#[test]
fn a_photo_fills_its_frame_and_nothing_else() {
    let img = make(&page(&format!(r#"{{{PHOTO},"size":[0.5,0.25]}}"#), ""));
    // 200 x 100 in the middle of 400 x 200.
    assert_eq!(img.get_pixel(99, 100).0, [255; 3]);
    assert_eq!(img.get_pixel(100, 50).0, [200, 0, 0]);
    assert_eq!(img.get_pixel(299, 149).0, [0, 0, 200]);
    assert_eq!(img.get_pixel(300, 100).0, [255; 3]);
    assert_eq!(img.get_pixel(200, 150).0, [255; 3]);
}

#[test]
fn a_photo_is_cropped_flipped_and_turned() {
    let left = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.25,0.25],"crop":[0,0,0.5,0.75]}}"#),
        "",
    ));
    assert_eq!(left.get_pixel(240, 100).0, [200, 0, 0]);
    let flip = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.5,0.25],"flip":true}}"#),
        "",
    ));
    assert_eq!(flip.get_pixel(110, 100).0, [0, 0, 200]);
    // A quarter turn clockwise: the left goes to the top.
    let turned = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.4,0.2],"angle":90}}"#),
        "",
    ));
    assert_eq!(turned.get_pixel(200, 40).0, [200, 0, 0]);
    assert_eq!(turned.get_pixel(200, 160).0, [0, 0, 200]);
    assert_eq!(turned.get_pixel(130, 100).0, [255; 3]);
}

#[test]
fn a_cutout_shows_only_what_is_inside_it() {
    let cut = r#""cut":{"shape":"path","points":[[0,0],[0.25,0],[0.25,1],[0,1]]}"#;
    let img = make(&page(&format!(r#"{{{PHOTO},"size":[0.6,0.4],{cut}}}"#), ""));
    assert_eq!(img.get_pixel(100, 100).0, [200, 0, 0]);
    assert_eq!(img.get_pixel(170, 100).0, [255; 3]);
    let flip = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.6,0.4],"flip":true,{cut}}}"#),
        "",
    ));
    assert_eq!(flip.get_pixel(100, 100).0, [255; 3]);
    assert_eq!(flip.get_pixel(300, 100).0, [200, 0, 0]);
}

#[test]
fn a_photo_is_flipped_top_to_bottom_with_its_cutout() {
    // Upper half red, lower half blue.
    let tall = RgbImage::from_fn(600, 400, |_, y| {
        image::Rgb(if y < 200 { [200, 0, 0] } else { [0, 0, 200] })
    });
    let draw = |more: &str| {
        let p = page(
            &format!(r#"{{{PHOTO},"size":[0.6,0.4],"flip_v":true{more}}}"#),
            "",
        );
        full(&p, &mut |_, _| Ok(Some(tall.clone()))).unwrap()
    };
    // 240 x 160 in the middle of 400 x 200.
    let img = draw("");
    assert_eq!(img.get_pixel(200, 30).0, [0, 0, 200]);
    assert_eq!(img.get_pixel(200, 170).0, [200, 0, 0]);
    // Only the photo's top quarter shows, now at the foot.
    let cut = draw(r#","cut":{"shape":"path","points":[[0,0],[1,0],[1,0.25],[0,0.25]]}"#);
    assert_eq!(cut.get_pixel(200, 30).0, [255; 3]);
    assert_eq!(cut.get_pixel(200, 170).0, [200, 0, 0]);
}

#[test]
fn a_thing_shows_through_as_one() {
    let half = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.5,0.25],"opacity":0.5}}"#),
        "",
    ));
    let [r, g, b] = half.get_pixel(110, 100).0;
    assert!(r.abs_diff(228) < 2 && g.abs_diff(128) < 2 && b.abs_diff(128) < 2);
    // Black inside, a wide white border over it: in the border none of the inside shows.
    let shape = r##"{"kind":"shape","shape":"rect","center":[0.5,0.5],"size":[0.4,0.3],"fill":"#000000","line":0.05,"line_color":"#ffffff","opacity":0.5}"##;
    let img = make(&page(shape, ""));
    assert!(img.get_pixel(200, 100).0[0].abs_diff(128) < 2);
    // Its left side is at 120, its border 20 wide about that.
    assert_eq!(img.get_pixel(125, 100).0, [255; 3]);
    assert_eq!(img.get_pixel(115, 100).0, [255; 3]);
    let none = make(&page(
        &format!(r#"{{{PHOTO},"size":[0.5,0.25],"opacity":0}}"#),
        "",
    ));
    assert_eq!(none.get_pixel(110, 100).0, [255; 3]);
    let wrong = r#"{"v":1,"w":4,"h":2,"dpi":100,"items":[{"kind":"photo","slot":"p1","center":[0.5,0.5],"size":[0.5,0.25],"opacity":2}]}"#;
    assert!(Page::read(wrong).is_err());
}

#[test]
fn a_gradient_runs_its_length_about_its_middle() {
    let g = |more: &str| {
        let mut p = page("", "");
        p.fill = serde_json::from_str(&format!(r##"{{"from":"#000000","to":"#ffffff"{more}}}"##))
            .unwrap();
        make(&p)
    };
    let whole = g("");
    assert!(whole.get_pixel(5, 0).0[0] < 3 && whole.get_pixel(5, 199).0[0] > 252);
    assert!((126..=129).contains(&whole.get_pixel(5, 100).0[0]));
    let short = g(r#","len":0.2,"mid":0.75"#);
    assert_eq!(short.get_pixel(5, 125).0[0], 0);
    assert!((125..=133).contains(&short.get_pixel(5, 150).0[0]));
    assert_eq!(short.get_pixel(5, 175).0[0], 255);
    // Turned a quarter: from right to left.
    let across = g(r#","turn":90"#);
    assert!(across.get_pixel(0, 9).0[0] > 252 && across.get_pixel(399, 9).0[0] < 3);
}

#[test]
fn words_and_shapes_take_any_fill_and_turn() {
    let fill = r##"{"from":"#ff0000","to":"#0000ff","turn":-90}"##;
    let words = format!(
        r#"{{"kind":"text","words":"HHHHHH","font":"outfit","size":0.1,"at":[0.1,0.3],"width":0.8,"color":{fill}}}"#
    );
    let img = make(&page(&words, ""));
    let ink: Vec<_> = img
        .enumerate_pixels()
        .filter(|(_, _, p)| p.0[1] < 10)
        .collect();
    assert!(ink.len() > 500);
    let (l, r) = (
        ink.iter().min_by_key(|p| p.0).unwrap(),
        ink.iter().max_by_key(|p| p.0).unwrap(),
    );
    assert!(l.2.0[0] > r.2.0[0] && l.2.0[2] < r.2.0[2]);
    let shape = r##"{"kind":"shape","shape":"rect","center":[0.5,0.5],"size":[0.4,0.1],"angle":90,"fill":"#00ff00","line":0.02,"line_color":"#000000"}"##;
    let img = make(&page(shape, ""));
    assert_eq!(img.get_pixel(200, 40).0, [0, 255, 0]);
    assert_eq!(img.get_pixel(200, 20).0, [0, 0, 0]);
    assert_eq!(img.get_pixel(260, 100).0, [255; 3]);
}

#[test]
fn bleed_carries_a_photo_past_the_cut_and_marks_it() {
    let img = make(&page(
        r#"{"kind":"photo","slot":"p1","center":[0.5,0.5],"size":[1,0.5]}"#,
        r#","bleed":true"#,
    ));
    // Each side: 25 px of paper for the marks, 13 of bleed.
    assert_eq!(img.dimensions(), (400 + 2 * 38, 200 + 2 * 38));
    assert_eq!(img.get_pixel(26, 100).0, [200, 0, 0]);
    assert_eq!(img.get_pixel(23, 100).0, [255; 3]);
    assert_eq!(img.get_pixel(38, 5).0, [0; 3]);
    assert_eq!(img.get_pixel(5, 38).0, [0; 3]);
}

#[test]
fn what_cannot_be_drawn_is_not_kept() {
    let read = |s: &str| Page::read(s).map(|_| ()).unwrap_err().to_string();
    assert!(read(r##"{"v":2,"w":4,"h":2,"dpi":100,"fill":"#ffffff"}"##).contains("newer"));
    assert!(read(r##"{"v":1,"w":400,"h":2,"dpi":100,"fill":"#ffffff"}"##).contains("60 inches"));
    assert!(
        read(
            r##"{"v":1,"w":4,"h":2,"dpi":100,"fill":"#ffffff","items":[{"kind":"photo","slot":"a","center":[0,0],"size":[1,1],"crop":[0.5,0,0.6,1]}]}"##
        )
        .contains("frame")
    );
}

#[test]
fn a_pdf_has_its_pages_and_where_things_start() {
    let (a, b) = (page("", ""), page("", r#","bleed":true"#));
    let out = crate::pdf::book(&[leaf(&a, vec![1, 2, 3], (4, 2)), leaf(&b, vec![4], (4, 2))]);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("/Count 2") && text.contains("[0 0 288.00 144.00]"));
    assert!(text.contains("/TrimBox [27.00 27.00 315.00 171.00]"));
    let table = text.rfind("xref\n0 10").unwrap();
    assert!(table > 0);
    let at: usize = {
        let tail = String::from_utf8_lossy(&out[out.len() - 40..]).into_owned();
        let n = tail.split("startxref\n").nth(1).unwrap();
        n.lines().next().unwrap().parse().unwrap()
    };
    assert_eq!(&out[at..at + 4], b"xref");
}

#[test]
fn a_page_with_no_fill_is_clear_where_nothing_lies() {
    let half = r##"{"kind":"shape","shape":"rect","center":[0.25,0.5],"size":[0.5,0.5],"fill":"#ff0000"}"##;
    let mut p = page(half, "");
    p.fill = None;
    // In what cannot be clear, white.
    assert_eq!(make(&p).get_pixel(300, 100).0, [255; 3]);
    let clear = full_clear(&p, &mut |_, _| Ok(None)).unwrap();
    assert_eq!(clear.get_pixel(300, 100).0[3], 0);
    assert_eq!(clear.get_pixel(100, 100).0, [255, 0, 0, 255]);
    // An edge half covered keeps its color whole: no white or black in it.
    let edge = page(&half.replace("0.25,", "0.25125,"), "");
    let edge = full_clear(&Page { fill: None, ..edge }, &mut |_, _| Ok(None)).unwrap();
    let thin = edge.pixels().find(|p| (1..255).contains(&p.0[3])).unwrap();
    assert_eq!(&thin.0[..3], &[255, 0, 0]);
    // Both kinds of file come back as they were.
    for (bytes, kind) in [
        (png(&clear).unwrap(), image::ImageFormat::Png),
        (tiff(&clear).unwrap(), image::ImageFormat::Tiff),
    ] {
        let back = image::load_from_memory_with_format(&bytes, kind).unwrap();
        assert!(back.color().has_alpha());
        assert_eq!(back.to_rgba8(), clear);
    }
    // With its bleed, the marks are solid on a clear sheet.
    p.bleed = true;
    let sheet = full_clear(&p, &mut |_, _| Ok(None)).unwrap();
    assert_eq!(sheet.get_pixel(0, 0).0[3], 0);
    assert!(sheet.pixels().any(|p| p.0 == [0, 0, 0, 255]));
}
