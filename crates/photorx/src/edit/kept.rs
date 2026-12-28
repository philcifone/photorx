//! What renders of the photo being edited leave behind, so a slider that
//! moves step 8 does not run steps 1 to 7 again (glitchRx's `RenderCache`,
//! D-26 there; photoRx reran every step until 0.18.0).
//!
//! For the last few canvases (a photo, at a size, with its raw settings and
//! turns) it keeps the picture the steps start from and the picture after
//! some of them, each known by the steps that made it. A render finds the
//! first step that differs, starts from the nearest picture kept before it,
//! and runs the rest. A step only ever sees the picture the one before it
//! left, so the result is the same bytes as running them all (tested).
//!
//! **Which pictures.** Copying a picture takes a moment too, so one is kept
//! only when the steps since the last one kept took longer than
//! [`WORTH`]: in a list of quick steps none is, and none is missed.
//!
//! **Memory.** At most [`MAX_BYTES`] over all, the canvas used longest ago
//! dropped first. This is only for pictures of preview size; the zoomed
//! view keeps its own (`AppState::prefixes`).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use glitchrx_core::collage::Piece;
use glitchrx_core::group::{self, Span};
use glitchrx_core::mask::{Mask, Original};
use glitchrx_core::raster::{Picture, Raster};
use glitchrx_core::recipe::{Crop, Recipe, Step};

use super::steps::Run;
use super::{Bits, develop, frame, part, steps};
use crate::sound::Hold;

/// Work worth a copy of the picture: about what copying one costs, twice
/// over.
const WORTH: Duration = Duration::from_millis(6);
/// Canvases kept: the small one a slider drags, the full preview behind the
/// histograms and mask views, and one more (a crop's, the last photo's).
const MAX_CANVASES: usize = 4;
/// All pictures together. One of a raw at 2048 px is 17 MB, a JPEG's half.
const MAX_BYTES: usize = 256 << 20;

/// The picture an edit's steps start from, and where renders of it are kept.
#[derive(Clone)]
pub struct Start {
    pub pic: Arc<Picture>,
    /// The photo, its size here and its raw settings: all that decides `pic`.
    pub key: String,
    pub kept: Arc<Kept>,
}

/// What the functions of `edit` render from: a plain picture, or one whose
/// renders are kept ([`Start`]).
pub trait Source {
    fn picture(&self) -> &Picture;
    fn start(&self) -> Option<&Start> {
        None
    }
}

impl Source for Picture {
    fn picture(&self) -> &Picture {
        self
    }
}

impl Source for Start {
    fn picture(&self) -> &Picture {
        &self.pic
    }
    fn start(&self) -> Option<&Start> {
        Some(self)
    }
}

/// The renders kept, for the whole app (`AppState::kept`).
pub struct Kept {
    inner: Mutex<Inner>,
    /// [`WORTH`], but in tests nothing, so every picture is kept.
    worth: Duration,
}

impl Default for Kept {
    fn default() -> Self {
        Kept {
            inner: Mutex::default(),
            worth: WORTH,
        }
    }
}

#[derive(Default)]
struct Inner {
    /// Start pictures by key, with the photo's color profile. Newest last.
    starts: Vec<(String, Arc<Picture>, Option<Vec<u8>>)>,
    /// Newest last.
    canvases: Vec<Canvas>,
}

/// A canvas and the steps last run on it.
#[derive(Clone)]
struct Canvas {
    key: String,
    /// The picture before the first step.
    first: Arc<Picture>,
    /// The original photo as masks read it, once one has: the same one each
    /// time, so a mask drawn from it is found again too.
    original: Option<Arc<Original>>,
    steps: Vec<Done>,
}

/// A step that ran, and the picture after it if it was kept.
#[derive(Clone)]
struct Done {
    key: StepKey,
    after: Option<Arc<Picture>>,
}

/// What decides a step's result, given the picture before it: the step
/// (its name and its group's number change nothing), its mask with the named
/// masks and pieces it uses in their places, a collage's pieces and
/// their outlines, the blend of the group that ends with it, and for a vignette, the crop it
/// frames.
pub type StepKey = (
    Step,
    Option<Mask>,
    Vec<(Piece, Mask)>,
    Option<Span>,
    Option<Crop>,
);

pub fn bytes_of(p: &Picture) -> usize {
    match p {
        Picture::Eight(r) => r.bytes.len(),
        Picture::Sixteen(r) => r.bytes.len() * 2,
    }
}

impl Kept {
    /// The start picture for `key`, made and kept if it is not here.
    pub fn start(
        self: &Arc<Self>,
        key: String,
        make: impl FnOnce() -> Result<(Picture, Option<Vec<u8>>)>,
    ) -> Result<(Start, Option<Vec<u8>>)> {
        let found = {
            let mut inner = self.inner.hold();
            let at = inner.starts.iter().position(|s| s.0 == key);
            at.map(|i| {
                let s = inner.starts.remove(i);
                inner.starts.push(s.clone());
                (s.1, s.2)
            })
        };
        let (pic, icc) = match found {
            Some(f) => f,
            None => {
                let (pic, icc) = make()?;
                let pic = Arc::new(pic);
                let mut inner = self.inner.hold();
                inner.starts.retain(|s| s.0 != key);
                inner.starts.push((key.clone(), pic.clone(), icc.clone()));
                inner.trim();
                (pic, icc)
            }
        };
        let start = Start {
            pic,
            key,
            kept: self.clone(),
        };
        Ok((start, icc))
    }

    /// The canvas kept for `key`, moved to the newest place. Pictures are
    /// shared, not copied, so the lock is held for a moment only.
    fn canvas(&self, key: &str) -> Option<Canvas> {
        let mut inner = self.inner.hold();
        let i = inner.canvases.iter().position(|c| c.key == key)?;
        let c = inner.canvases.remove(i);
        inner.canvases.push(c.clone());
        Some(c)
    }

    fn put(&self, canvas: Canvas) {
        let mut inner = self.inner.hold();
        inner.canvases.retain(|c| c.key != canvas.key);
        inner.canvases.push(canvas);
        inner.trim();
    }
}

impl Inner {
    fn bytes(&self) -> usize {
        // A start and a canvas often share one picture: counted once.
        let mut seen: Vec<*const Picture> = Vec::new();
        let kept = self.canvases.iter().flat_map(|c| {
            std::iter::once(&c.first).chain(c.steps.iter().filter_map(|s| s.after.as_ref()))
        });
        self.starts
            .iter()
            .map(|s| &s.1)
            .chain(kept)
            .filter(|p| {
                let at = Arc::as_ptr(p);
                let new = !seen.contains(&at);
                seen.push(at);
                new
            })
            .map(|p| bytes_of(p))
            .sum()
    }

    /// Down to the limits, the oldest first; the newest always stays.
    fn trim(&mut self) {
        while self.starts.len() > MAX_CANVASES {
            self.starts.remove(0);
        }
        while self.canvases.len() > MAX_CANVASES {
            self.canvases.remove(0);
        }
        while self.bytes() > MAX_BYTES {
            if self.canvases.len() > 1 {
                self.canvases.remove(0);
            } else if self.starts.len() > 1 {
                self.starts.remove(0);
            } else {
                // One long list: its later pictures go, which only makes
                // changes to its last steps slower.
                let last = self
                    .canvases
                    .first_mut()
                    .and_then(|c| c.steps.iter_mut().rfind(|s| s.after.is_some()));
                match last {
                    Some(s) => s.after = None,
                    None => return,
                }
            }
        }
    }
}

/// A depth's pictures in and out of a [`Picture`].
pub trait Deep: Bits {
    fn wrap(r: Raster<Self>) -> Picture;
    fn open(p: &Picture) -> Option<&Raster<Self>>;
}
impl Deep for u8 {
    fn wrap(r: Raster<u8>) -> Picture {
        Picture::Eight(r)
    }
    fn open(p: &Picture) -> Option<&Raster<u8>> {
        match p {
            Picture::Eight(r) => Some(r),
            Picture::Sixteen(_) => None,
        }
    }
}
impl Deep for u16 {
    fn wrap(r: Raster<u16>) -> Picture {
        Picture::Sixteen(r)
    }
    fn open(p: &Picture) -> Option<&Raster<u16>> {
        match p {
            Picture::Sixteen(r) => Some(r),
            Picture::Eight(_) => None,
        }
    }
}

/// Render `recipe` from `start`, using and keeping what it can. `None` when
/// it cannot be done here (a smushed picture the server let go), so the
/// caller renders the plain way.
pub fn render(recipe: &Recipe, start: &Start, scale: f64) -> Result<Option<Picture>> {
    match &*start.pic {
        Picture::Eight(r) => run(recipe, r, start, scale),
        Picture::Sixteen(r) => run(recipe, r, start, scale),
    }
}

fn run<S: Deep>(
    recipe: &Recipe,
    original: &Raster<S>,
    start: &Start,
    scale: f64,
) -> Result<Option<Picture>> {
    let turns = frame::turns_of(recipe);
    let size = frame::turned_size((original.width, original.height), turns);
    // Everything that decides the canvas or how the steps are prepared,
    // apart from the steps themselves. A crop of the result cuts the
    // finished picture only, so it is no part of the canvas: moving it, or a
    // view that leaves it off, starts from the same pictures.
    let bare = Recipe {
        steps: Vec::new(),
        groups: Vec::new(),
        smush: None,
        // These are in the keys of the steps that use them.
        masks: Vec::new(),
        pieces: Vec::new(),
        crop: recipe.crop.filter(|_| !recipe.crop_result),
        crop_result: false,
        // Round the finished picture, as the crop of it is.
        paper: None,
        ..recipe.clone()
    };
    let key = format!(
        "{}|{turns}|{}|{:?}|{scale}|{}",
        start.key,
        frame::after_smush(recipe),
        recipe.smush.as_ref().map(|s| (&s.picture, s.kept())),
        steps::write(&bare),
    );
    // The markers (raw settings, the turn) run nothing and are in the keys
    // above; left among the steps, they would sit in different places for
    // the whole list and for a part of it (`frame::keep_turn`).
    let mut recipe = recipe.clone();
    let markers: Vec<Step> = recipe
        .steps
        .iter()
        .filter(|s| is_marker(s))
        .cloned()
        .collect();
    recipe.steps.retain(|s| !is_marker(s));

    let mut canvas = match start.kept.canvas(&key) {
        Some(c) => c,
        None => {
            let plain =
                turns == 0 && recipe.smush.is_none() && recipe.canvas_size(size.0, size.1) == size;
            let first = if plain {
                start.pic.clone()
            } else {
                // `super::canvas` reads the turn from its marker.
                let mut with = recipe.clone();
                with.steps.extend(markers.iter().cloned());
                match super::canvas(&with, original)? {
                    Some(c) => Arc::new(S::wrap(c)),
                    None => return Ok(None),
                }
            };
            Canvas {
                key,
                first,
                original: None,
                steps: Vec::new(),
            }
        }
    };
    let mut runs = steps::prepare_for(&recipe, size)?;
    let mut spans = recipe.spans_for(size);
    let keys = keys(&recipe, &spans);
    // After the keys, which tell one original from another by the canvas's.
    if steps::reads_original(&runs, &spans) {
        let original = match &canvas.original {
            Some(o) => o.clone(),
            None => {
                let mut with = recipe.clone();
                with.steps.extend(markers);
                super::untouched(&with, original)?
            }
        };
        steps::give_original(&mut runs, &mut spans, &original);
        canvas.original = Some(original);
    }

    // How many of the steps are those kept.
    let same = canvas
        .steps
        .iter()
        .zip(&keys)
        .take_while(|(done, key)| done.key == **key)
        .count();
    // The picture after the first `n` steps, if kept.
    let after = |c: &Canvas, n: usize| match n {
        0 => Some(c.first.clone()),
        n => c.steps[n - 1].after.clone(),
    };
    // Start after as many as can be: from a kept picture and, inside a group
    // that blends, with the picture going into it kept too.
    let (from, pic, before) = (0..=same)
        .rev()
        .find_map(|n| {
            let pic = after(&canvas, n)?;
            match group::inside(&spans, n) {
                Some(s) => Some((n, pic, Some(after(&canvas, s.start)?))),
                None => Some((n, pic, None)),
            }
        })
        .expect("the first picture is always kept");
    let open = |p: &Arc<Picture>| S::open(p).expect("one depth for a canvas").clone();
    let mut pic = open(&pic);
    let mut held = before.map(|p| open(&p));

    // A list that is the start of the one kept (a histogram, a mask view)
    // changes nothing in it.
    let extends = same < keys.len();
    if extends {
        canvas.steps.truncate(same);
    }
    let full = |n: usize| ((n as f64 / scale.clamp(1e-3, 1.0)).round() as usize).max(n);
    let units = glitchrx_core::Units {
        full_width: full(pic.width),
        full_height: full(pic.height),
        width: pic.width,
        height: pic.height,
    };
    let stop = super::stop::now();
    let mut since = Duration::ZERO;
    for (i, (key, step)) in keys.into_iter().zip(&runs).enumerate().skip(from) {
        let t = Instant::now();
        if group::starting(&spans, i).is_some() {
            held = Some(pic.clone());
        }
        let ran = if stop.asked() {
            Err(glitchrx_core::Error::Cancelled.into())
        } else {
            Run::apply(step, &mut pic.bytes, &units, &|| stop.asked())
        };
        let ran = match (ran, group::ending(&spans, i), &held) {
            (Ok(()), Some(s), Some(before)) => s
                .composite(&before.bytes, &mut pic.bytes, &units, &|| stop.asked())
                .map_err(anyhow::Error::from),
            (ran, ..) => ran,
        };
        if let Err(e) = ran {
            // Stopped (or failed) here: the steps that ran are still good.
            start.kept.put(canvas);
            return Err(e);
        }
        if group::ending(&spans, i).is_some() {
            held = None;
        }
        since += t.elapsed();
        if i >= canvas.steps.len() {
            canvas.steps.push(Done { key, after: None });
        }
        // Not after the last step: that is the picture being changed.
        if since >= start.kept.worth && i + 1 < runs.len() {
            let done = &mut canvas.steps[i];
            if done.after.is_none() {
                done.after = Some(Arc::new(S::wrap(pic.clone())));
            }
            since = Duration::ZERO;
        }
    }
    start.kept.put(canvas);
    Ok(Some(S::wrap(recipe.finish(pic, size))))
}

/// What decides each step's result, with the blending groups `spans`
/// (before they are given an original photo).
pub fn keys(recipe: &Recipe, spans: &[Span]) -> Vec<StepKey> {
    // A crop of the result matters to a vignette alone.
    let result_crop = recipe.crop.filter(|_| recipe.crop_result);
    recipe
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            // How a collage's copies lie, by its own count of its pieces:
            // their numbers in the setlist change nothing.
            let at = |n: usize| s.pieces.iter().position(|p| *p == n).unwrap_or(n);
            let plain = Step {
                name: None,
                group: None,
                pieces: Vec::new(),
                order: s.order.iter().map(|&[p, c]| [at(p), c]).collect(),
                mask: None,
                ..s.clone()
            };
            // One that cannot be looked up was refused before this.
            let lists = recipe.lists();
            let mask = s.mask.as_ref().and_then(|m| lists.resolve(m).ok());
            let pieces = s.pieces.iter().filter_map(|n| part::piece_of(recipe, *n));
            let framed = result_crop.filter(|_| s.effect == "vignette");
            (
                plain,
                mask,
                pieces.collect(),
                group::ending(spans, i).cloned(),
                framed,
            )
        })
        .collect()
}

/// A step that only carries a setting of the photo's (it runs nothing).
fn is_marker(s: &Step) -> bool {
    develop::is_develop(&s.effect) || frame::is_turn(&s.effect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::{recipe_of, run_picture, step_input};

    fn recipe(json: &str) -> Recipe {
        recipe_of(&serde_json::from_str(json).unwrap()).unwrap()
    }

    fn pictures() -> [Picture; 2] {
        let (w, h) = (240, 160);
        let at = |i: usize| ((i * 7919) ^ (i / 97 * 31)) % 256;
        [
            Picture::Eight(Raster::new(
                w,
                h,
                (0..w * h * 3).map(|i| at(i) as u8).collect(),
            )),
            Picture::Sixteen(Raster::new16(
                w,
                h,
                (0..w * h * 3).map(|i| (at(i) * 257) as u16).collect(),
            )),
        ]
    }

    fn start(pic: &Picture, kept: &Arc<Kept>) -> Start {
        kept.start("photo".into(), || Ok((pic.clone(), None)))
            .unwrap()
            .0
    }

    /// Every picture kept, however quick the step.
    fn keep_all() -> Arc<Kept> {
        Arc::new(Kept {
            worth: Duration::ZERO,
            ..Kept::default()
        })
    }

    const LISTS: &[&str] = &[
        r#"{"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"}},
            {"effect":"hsl","seed":"1","params":{"saturation":"30"}},
            {"effect":"detaileq","seed":"1","params":{"detail":"0:128/90:190/255:128"}},
            {"effect":"exposure","seed":"1","params":{"exposure":"0.4"}}]}"#,
        // The last step changed, then the second, then a step fewer.
        r#"{"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"}},
            {"effect":"hsl","seed":"1","params":{"saturation":"30"}},
            {"effect":"detaileq","seed":"1","params":{"detail":"0:128/90:190/255:128"}},
            {"effect":"exposure","seed":"1","params":{"exposure":"-0.4"}}]}"#,
        r#"{"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"}},
            {"effect":"hsl","seed":"1","params":{"saturation":"-30"}},
            {"effect":"detaileq","seed":"1","params":{"detail":"0:128/90:190/255:128"}},
            {"effect":"exposure","seed":"1","params":{"exposure":"-0.4"}}]}"#,
        r#"{"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"}},
            {"effect":"exposure","seed":"1","params":{"exposure":"-0.4"}}]}"#,
        // In a group that blends, whose opacity then changes.
        r#"{"groups":[{"opacity":0.5}],"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"},"group":1},
            {"effect":"exposure","seed":"1","params":{"exposure":"-0.4"},"group":1},
            {"effect":"hsl","seed":"1","params":{"saturation":"-30"}}]}"#,
        r#"{"groups":[{"opacity":0.8}],"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"},"group":1},
            {"effect":"exposure","seed":"1","params":{"exposure":"0.4"},"group":1},
            {"effect":"hsl","seed":"1","params":{"saturation":"-30"}}]}"#,
        // Turned, and cropped.
        r#"{"frame":{"turns":1},"crop":{"x":0.1,"y":0.1,"w":0.5,"h":0.6},"steps": [
            {"effect":"zoneeq","seed":"1","params":{"zones":"0:128/90:190/255:128"}},
            {"effect":"vignette","seed":"1","params":{"amount":"-50"}}]}"#,
    ];

    #[test]
    fn a_render_from_what_was_kept_is_the_render_from_scratch() {
        for pic in &pictures() {
            let kept = keep_all();
            // Twice round, so every list also follows a different one.
            for json in LISTS.iter().chain(LISTS.iter().rev()) {
                let r = recipe(json);
                let s = start(pic, &kept);
                let plain = run_picture(&r, pic, Some(2000)).unwrap();
                assert!(run_picture(&r, &s, Some(2000)).unwrap() == plain, "{json}");
                // As it reaches each step, from the same pictures.
                for i in 0..r.steps.len() {
                    let want = step_input(&r, i, pic, Some(2000)).unwrap();
                    assert!(
                        step_input(&r, i, &s, Some(2000)).unwrap() == want,
                        "{json} {i}"
                    );
                }
            }
        }
    }

    /// A setlist's named mask, piece or the original photo they read: a
    /// change to one is a change to every step that uses it, and to no
    /// other.
    #[test]
    fn a_changed_named_mask_or_piece_is_noticed() {
        let list = |low: &str, dx: &str| {
            let json = format!(
                r#"{{"masks":[{{"name":"Bright","op":[{{"shape":"brightness","mode":"add","low":{low},"high":0.9,"soft":0.1,"refine":0.02}}]}},
                     {{"name":"Shape","op":[{{"shape":"ellipse","mode":"add","center":[0.3,0.3],"size":[0.3,0.2]}}]}}],
                 "pieces":[{{"mask":2,"center":[0.3,0.3],"copy":[{{"offset":[{dx},0.2]}}]}}],
                 "steps":[{{"effect":"exposure","seed":"1","params":{{"exposure":"0.4"}}}},
                     {{"effect":"exposure","seed":"1","params":{{"exposure":"0.9"}},"mask":{{"op":[{{"shape":"mask","mode":"add","mask":1}}]}}}},
                     {{"effect":"levels","seed":"1","params":{{"black":"30"}},"mask":{{"op":[{{"shape":"piece","mode":"add","piece":1,"which":"copy"}}]}}}},
                     {{"effect":"hsl","seed":"1","params":{{"saturation":"-30"}}}}]}}"#
            );
            recipe(&json)
        };
        for pic in &pictures() {
            let kept = keep_all();
            let mut seen = Vec::new();
            for (low, dx) in [
                ("0.2", "0.3"),
                ("0.6", "0.3"),
                ("0.6", "0.1"),
                ("0.2", "0.3"),
            ] {
                let r = list(low, dx);
                let plain = run_picture(&r, pic, Some(2000)).unwrap();
                let from_kept = run_picture(&r, &start(pic, &kept), Some(2000)).unwrap();
                assert!(from_kept == plain, "{low} {dx}");
                assert_eq!(kept.inner.hold().canvases.len(), 1, "one canvas for all");
                seen.push(plain);
            }
            assert!(seen[0] != seen[1] && seen[1] != seen[2] && seen[0] == seen[3]);
        }
    }

    #[test]
    fn another_photo_or_size_never_gets_these_pictures() {
        let [a, _] = &pictures();
        let kept = keep_all();
        let r = recipe(LISTS[0]);
        run_picture(&r, &start(a, &kept), Some(2000)).unwrap();
        let Picture::Eight(ra) = a else {
            unreachable!()
        };
        let b = Picture::Eight(Raster::new(
            ra.width,
            ra.height,
            ra.bytes.iter().map(|v| 255 - v).collect(),
        ));
        let sb = kept
            .start("other".into(), || Ok((b.clone(), None)))
            .unwrap()
            .0;
        assert!(
            run_picture(&r, &sb, Some(2000)).unwrap() == run_picture(&r, &b, Some(2000)).unwrap()
        );
    }

    /// A render given up on at any point leaves nothing wrong behind it.
    #[test]
    fn a_stopped_render_does_not_change_the_next() {
        let [pic, _] = &pictures();
        for list in LISTS {
            let r = recipe(list);
            let whole = run_picture(&r, pic, Some(2000)).unwrap();
            let kept = keep_all();
            let waiter = crate::edit::stop::Waiter::new();
            let stop = waiter.stop();
            drop(waiter);
            let stopped = stop.during(|| run_picture(&r, &start(pic, &kept), Some(2000)));
            assert!(stopped.is_err() || r.steps.is_empty());
            assert!(run_picture(&r, &start(pic, &kept), Some(2000)).unwrap() == whole);
        }
    }

    #[test]
    fn it_stays_within_its_limits() {
        let mut inner = Inner::default();
        let big = || {
            Arc::new(Picture::Eight(Raster::new(
                4096,
                4096,
                vec![0; 4096 * 4096 * 3],
            )))
        };
        for i in 0..MAX_CANVASES + 3 {
            inner.canvases.push(Canvas {
                key: i.to_string(),
                first: big(),
                original: None,
                steps: vec![],
            });
            inner.trim();
        }
        assert!(inner.canvases.len() <= MAX_CANVASES);
        assert!(inner.bytes() <= MAX_BYTES);
        assert_eq!(
            inner.canvases.last().unwrap().key,
            (MAX_CANVASES + 2).to_string()
        );
    }
}
