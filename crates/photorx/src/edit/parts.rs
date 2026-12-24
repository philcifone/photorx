//! What renders of a part of an edit (`edit::part`) leave behind for the
//! next, as `edit::kept` does for whole pictures: the part after some of its
//! steps, so a slider that moves step 8 does not run steps 1 to 7 on it
//! again. And the parts of the original photo that masks read.
//!
//! A part kept is found again by the photo, the steps that made it, and its
//! place: one that holds the part a step needs now will do, since a pixel is
//! the same whichever part it was rendered in. The zoomed view asks for the
//! screen and then for tiles around it (docs/briefs/zoom-prefetch.md), so
//! several are kept, up to [`MAX_BYTES`], the one used longest ago dropped
//! first.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use glitchrx_core::mask::Original;
use glitchrx_core::raster::{Picture, Raster};

use super::kept::{Deep, StepKey, bytes_of};
use super::part::{Plan, Rect, holds};
use crate::sound::Hold;

/// Work worth a copy of a part (see `edit::kept`; a part is smaller, and
/// its slow steps are as slow for each pixel).
const WORTH: Duration = Duration::from_millis(4);
/// All the parts kept together: the screen at 100% and the tiles around it.
const MAX_BYTES: usize = 192 << 20;
/// Parts of originals kept.
const MAX_ORIGINALS: usize = 16;

/// A picture kept: after how many steps, and the part of the canvas it is.
#[derive(Clone)]
pub struct Piece {
    pub after: usize,
    pub rect: Rect,
    pub pic: Arc<Picture>,
}

/// What a render leaves as it goes (`edit::part::finish_from`).
pub struct Left {
    pub pieces: Vec<Piece>,
    /// [`WORTH`], but in tests nothing, so every part is kept.
    pub worth: Duration,
}

impl Default for Left {
    fn default() -> Self {
        Left {
            pieces: Vec::new(),
            worth: WORTH,
        }
    }
}

impl Left {
    /// What a render that starts from `found` has already.
    pub fn from(found: Option<&Found>) -> Left {
        Left {
            pieces: found.map_or_else(Vec::new, |f| f.good.clone()),
            ..Left::default()
        }
    }

    /// Keep the part `rect` of the picture after `after` steps, once.
    pub fn keep<S: Deep>(&mut self, after: usize, rect: Rect, pic: &Raster<S>) {
        if !self.pieces.iter().any(|p| p.after == after) {
            let pic = Arc::new(S::wrap(pic.clone()));
            self.pieces.push(Piece { after, rect, pic });
        }
    }
}

/// One render's.
struct Render {
    photo: String,
    steps: Vec<StepKey>,
    pieces: Vec<Piece>,
}

/// Where a render can start: after `piece.after` steps, inside a blending
/// group with the picture that went into it.
pub struct Found {
    pub piece: Piece,
    pub held: Option<Piece>,
    /// All that render's parts up to there: still good.
    good: Vec<Piece>,
}

/// The parts kept, for the whole app (`AppState::parts`). Newest last.
#[derive(Default)]
pub struct Parts {
    renders: Mutex<Vec<Render>>,
    originals: Mutex<Vec<(String, Arc<Original>)>>,
}

impl Parts {
    /// The latest place in `plan` that a kept part lets a render of `steps`
    /// on `photo` start from.
    pub fn find(&self, photo: &str, steps: &[StepKey], plan: &Plan) -> Option<Found> {
        let mut renders = self.renders.hold();
        let mut best: Option<(usize, Found)> = None;
        for (at, r) in renders.iter().enumerate().filter(|(_, r)| r.photo == photo) {
            let same = r.steps.iter().zip(steps).take_while(|(a, b)| a == b);
            let same = same.count();
            let piece_at = |n: usize| {
                let need = plan.after(n)?;
                let mut pieces = r.pieces.iter();
                pieces.find(|p| p.after == n && holds(p.rect, need))
            };
            let found = (0..=same).rev().find_map(|n| {
                let piece = piece_at(n)?.clone();
                let held = match glitchrx_core::group::inside(&plan.spans, n) {
                    Some(s) => Some(piece_at(s.start)?.clone()),
                    None => None,
                };
                let good = r.pieces.iter().filter(|p| p.after <= n);
                let good = good.cloned().collect();
                Some(Found { piece, held, good })
            });
            if let Some(f) = found
                && best
                    .as_ref()
                    .is_none_or(|(_, b)| f.piece.after >= b.piece.after)
            {
                best = Some((at, f));
            }
        }
        let (at, found) = best?;
        // Used: the newest now.
        let r = renders.remove(at);
        renders.push(r);
        Some(found)
    }

    /// Keep what a render of `steps` left.
    pub fn put(&self, photo: &str, steps: Vec<StepKey>, left: Left) {
        let pieces = left.pieces;
        if pieces.is_empty() {
            return;
        }
        let mut renders = self.renders.hold();
        // Parts this render has too, or that a changed step made and these
        // stand in for.
        renders.retain_mut(|old| {
            old.photo != photo || {
                old.pieces.retain(|o| {
                    !pieces
                        .iter()
                        .any(|p| p.after == o.after && holds(p.rect, o.rect))
                });
                !old.pieces.is_empty()
            }
        });
        renders.push(Render {
            photo: photo.to_string(),
            steps,
            pieces,
        });
        // The newest first, as many as fit; a picture that two renders
        // share is counted twice, which only drops them sooner.
        let mut total = 0;
        let mut keep: Vec<bool> = renders
            .iter()
            .rev()
            .map(|r| {
                total += r.pieces.iter().map(|p| bytes_of(&p.pic)).sum::<usize>();
                total <= MAX_BYTES
            })
            .collect();
        renders.retain(|_| keep.pop().unwrap_or(false));
    }

    /// The part of an original photo kept as `key`, or the one `make` gives.
    pub fn original(
        &self,
        key: String,
        make: impl FnOnce() -> anyhow::Result<Arc<Original>>,
    ) -> anyhow::Result<Arc<Original>> {
        let mut kept = self.originals.hold();
        if let Some(i) = kept.iter().position(|(k, _)| *k == key) {
            let o = kept.remove(i);
            kept.push(o.clone());
            return Ok(o.1);
        }
        drop(kept);
        let made = make()?;
        let mut kept = self.originals.hold();
        kept.push((key, made.clone()));
        if kept.len() > MAX_ORIGINALS {
            kept.remove(0);
        }
        Ok(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::{kept, part, recipe_of, render, steps};
    use glitchrx_core::recipe::Recipe;

    fn photo() -> Raster<u8> {
        let (w, h) = (200, 150);
        let at = |i: usize| (((i * 7919) ^ (i / 97 * 31)) % 256) as u8;
        Raster::new(w, h, (0..w * h * 3).map(at).collect())
    }

    /// A zoomed render as `api::part_patch` makes one, every part kept;
    /// also how many steps it did not run again.
    fn zoomed(parts: &Parts, r: &Recipe, src: &Raster<u8>, out: Rect) -> (Raster<u8>, usize) {
        let full = (src.width, src.height);
        let runs = steps::prepare_for(r, full).unwrap();
        let plan = part::plan(r, &runs, full, out).expect("a plan");
        let keys = kept::keys(r, &plan.spans);
        let found = parts.find("photo", &keys, &plan);
        let (from, start) = match &found {
            Some(f) => {
                let pic = u8::open(&f.piece.pic).unwrap();
                let need = plan.need(f.piece.after);
                (f.piece.after, part::cut(pic, f.piece.rect, need))
            }
            None => {
                let s = plan.start();
                let base = part::prefix(&runs, &plan, src).unwrap();
                (plan.first(), base.crop(s.0, s.1, s.2, s.3))
            }
        };
        let mut left = Left::from(found.as_ref());
        left.worth = Duration::ZERO;
        let held = found.as_ref().and_then(|f| f.held.as_ref());
        let done = part::finish_from(&runs, &plan, from, start, held, full, &mut left).unwrap();
        parts.put("photo", keys, left);
        (u8::open(&done).unwrap().clone(), from)
    }

    /// Edits, moves of the view and tiles beside it, one after another:
    /// each is the part of the render from scratch, and a change to the last
    /// step runs only that step.
    #[test]
    fn a_part_from_what_was_kept_is_the_part_from_scratch() {
        const BRIGHT: &str =
            r#"{"op":[{"shape":"brightness","mode":"add","low":0.2,"high":0.8,"soft":0.1}]}"#;
        let list = |a: i32, b: i32, c: i32, group: &str| {
            let json = format!(
                r#"{{"groups":[{group}],"steps":[
                    {{"effect":"sharpen","seed":"1","params":{{"sharpen":"{a}"}}}},
                    {{"effect":"exposure","seed":"1","params":{{"exposure":"0.4"}},"mask":{BRIGHT},"group":1}},
                    {{"effect":"sharpen","seed":"1","params":{{"sharpen":"{b}"}},"mask":{BRIGHT},"group":1}},
                    {{"effect":"exposure","seed":"1","params":{{"exposure":"0.{c}"}},"group":1}},
                    {{"effect":"hsl","seed":"1","params":{{"saturation":"-{c}"}}}}]}}"#
            );
            recipe_of(&serde_json::from_str(&json).unwrap()).unwrap()
        };
        let half = r#"{"opacity":0.5}"#;
        let masked = format!(r#"{{"mask":{BRIGHT}}}"#);
        let (view, beside) = ((60, 40, 50, 40), (110, 40, 50, 40));
        let src = photo();
        let parts = Parts::default();
        // The list, the view, and the first step expected to run.
        let runs = [
            (list(50, 60, 20, half), view, 0),
            (list(50, 60, 30, half), view, 3),
            (list(50, 60, 30, half), beside, 0),
            (list(50, 60, 40, half), view, 3),
            // Part of the view: it is held by the one kept.
            (list(50, 60, 10, half), (70, 50, 20, 20), 3),
            (list(50, 90, 10, half), view, 2),
            // The group's own mask reads the picture going into it.
            (list(50, 90, 10, &masked), view, 3),
            (list(80, 90, 10, &masked), view, 0),
            (list(50, 90, 10, "{}"), view, 0),
        ];
        for (i, (r, out, first)) in runs.iter().enumerate() {
            let whole = render(r, &src, None, 1.0).unwrap();
            let (got, from) = zoomed(&parts, r, &src, *out);
            assert!(
                got.bytes == whole.crop(out.0, out.1, out.2, out.3).bytes,
                "{i}"
            );
            assert_eq!(from, *first, "{i}");
        }
    }

    #[test]
    fn it_stays_within_its_limit() {
        let parts = Parts::default();
        for i in 0..6 {
            let mut left = Left::default();
            left.keep(
                1,
                (0, 0, 4096, 4096),
                &Raster::new(4096, 4096, vec![0u8; 4096 * 4096 * 3]),
            );
            parts.put(&i.to_string(), Vec::new(), left);
        }
        let kept = parts.renders.hold();
        assert_eq!(
            kept.iter().map(|r| r.photo.as_str()).collect::<Vec<_>>(),
            ["2", "3", "4", "5"]
        );
    }
}
