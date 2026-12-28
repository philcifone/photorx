//! The frame (D-58, `docs/briefs/geometry.md`, Phil, 2026-12-04): the
//! turn and the two tilts the crop screen sets. They belong to the crop,
//! not to the step list, so a setlist keeps them in a table of photoRx's
//! own beside glitchRx's `[crop]`:
//!
//! ```toml
//! [frame]
//! turns = 1          # quarter turns, clockwise, 0 to 3
//! smush_turns = 0    # the turns a smushed picture was made at
//! angle = 3.5        # degrees, clockwise
//! vertical = -20     # -100 to 100
//! horizontal = 0     # (a zero is left out)
//! ```
//!
//! **Quarter turns** (Phil, 2026-12-19) are not a move of the finished
//! picture like the rest: they say which way up the photo is, as a
//! camera's orientation tag does, so they apply first, as the photo is
//! read, before any step (`render` turns the picture it is given). Every
//! step, mask, spot, the angle, the tilts and the crop then work on the
//! photo the right way up, as it is shown; the page moves masks, spots
//! and the crop along when the turn changes. In memory the turn is a
//! marker step (`turn`) at the end of the recipe that runs as nothing, as
//! a raw's settings are (edit::develop).
//!
//! **A smushed picture** (edit::smush) was made on the photo the way up it
//! was then: `smush_turns` (left out when the same as `turns`). A turn
//! since turns the picture as it is read, by the difference, as it turns
//! the photo, so a smush turns whether or not its steps were kept (a
//! one-way smush's picture is only in its project, as it was made). The
//! smushed steps' masks stay as they were made; the page turns them by
//! the difference when they come back (Unsmush). The setlist's named masks
//! and pieces turn with the photo at once, as steps below the smush may use
//! them too, so they are turned back when the smush is made again
//! ([`turn_lists`]).
//!
//! Where they apply (option A of the brief): on the finished picture,
//! after every step and before the crop cuts it, so the crop screen frames
//! the result as a whole, as photoRx's crop already does (D-56).
//!
//! In memory the frame is two of photoRx's steps (rx-develop's perspective
//! and straighten) at the end of the recipe, so rendering needs nothing
//! new. They are put there when a setlist is read and taken out again when
//! it is written: the file and the page only ever see `[frame]`. An older
//! edit that kept them as steps (before 0.6.0 shipped) is converted on read.
//!
//! glitchRx's core does not know `[frame]`; `edit::steps` takes it out
//! before the core reads the rest, as it takes out photoRx's steps.
//! glitchRx does not read photoRx's setlists (D-65).

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use glitchrx_core::mask::Shape;
use glitchrx_core::raster::Raster;
use glitchrx_core::recipe::{Recipe, Step};
use serde::{Deserialize, Serialize};

/// The table's name in a setlist.
pub const TABLE: &str = "frame";
/// The rx-develop tools that carry the frame in memory.
const STRAIGHTEN: &str = "straighten";
const PERSPECTIVE: &str = "perspective";
/// The marker step carrying the quarter turns in memory, and its setting.
pub const TURN: &str = "turn";
const TURNS: &str = "turns";
const SMUSH_TURNS: &str = "smush";

/// The turn and tilts. Zero is level; a level frame is not written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// Quarter turns, clockwise, 0 to 3: which way up the photo is.
    #[serde(default, skip_serializing_if = "is_zero_turns")]
    pub turns: u8,
    /// The quarter turns a smushed picture was made at, when not `turns`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smush_turns: Option<u8>,
    /// Degrees, clockwise, -45 to 45.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub angle: f64,
    /// Tilt up and down, -100 to 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub vertical: f64,
    /// Tilt side to side, -100 to 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub horizontal: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn is_zero_turns(v: &u8) -> bool {
    *v == 0
}

impl Frame {
    pub fn is_level(&self) -> bool {
        *self == Frame::default()
    }
}

/// Whether a step is one the frame is carried by, the turn's marker
/// included.
pub fn is_frame(effect: &str) -> bool {
    effect == STRAIGHTEN || effect == PERSPECTIVE || effect == TURN
}

/// Whether a step is the turn's marker.
pub fn is_turn(effect: &str) -> bool {
    effect == TURN
}

/// The quarter turns a recipe's photo starts with (0 to 3), from its
/// marker step, wherever it is.
pub fn turns_of(recipe: &Recipe) -> u8 {
    recipe
        .steps
        .iter()
        .find(|s| is_turn(&s.effect))
        .and_then(|s| s.params.get(TURNS))
        .and_then(|v| v.parse::<u8>().ok())
        .map_or(0, |t| t % 4)
}

/// The quarter turns a recipe's smushed picture was made at (0 to 3):
/// its own when recorded, else the photo's.
pub fn smush_turns_of(recipe: &Recipe) -> u8 {
    recipe
        .steps
        .iter()
        .find(|s| is_turn(&s.effect))
        .and_then(|s| s.params.get(SMUSH_TURNS))
        .and_then(|v| v.parse::<u8>().ok())
        .map_or_else(|| turns_of(recipe), |t| t % 4)
}

/// The quarter turns, clockwise, a recipe's smushed picture is turned as
/// it is read: the photo's turn since the picture was made.
pub fn after_smush(recipe: &Recipe) -> u8 {
    (turns_of(recipe) + 4 - smush_turns_of(recipe)) % 4
}

/// Give `to` (a recipe cut from `from`: the steps up to one) the turn of
/// `from`, which was cut away with the steps after it: the steps before
/// any point still run on the photo the right way up.
pub fn keep_turn(from: &Recipe, to: &mut Recipe) {
    to.steps.retain(|s| !is_turn(&s.effect));
    if let Some(m) = from.steps.iter().find(|s| is_turn(&s.effect)) {
        to.steps.push(m.clone());
    }
}

/// Turn a recipe's named masks and pieces `turns` quarters clockwise, as the
/// page does when the photo turns (its `turnLists`): places move, and lengths,
/// shares of the longer side, stay. Letters stay upright: the middle of their
/// box moves. `size` is the photo's before the turn.
pub fn turn_lists(recipe: &mut Recipe, turns: u8, mut size: (usize, usize)) {
    let at = |[x, y]: [f64; 2]| [1.0 - y, x];
    let flat = |points: &mut Vec<f64>| {
        for p in points.chunks_exact_mut(2) {
            [p[0], p[1]] = at([p[0], p[1]]);
        }
    };
    for _ in 0..turns % 4 {
        let (w, h) = (size.0.max(1) as f64, size.1.max(1) as f64);
        size = (size.1, size.0);
        for op in recipe.masks.iter_mut().flat_map(|m| &mut m.ops) {
            match &mut op.shape {
                Shape::Brush { strokes } => strokes.iter_mut().for_each(|s| flat(&mut s.points)),
                Shape::Linear { from, to } | Shape::Radial { from, to, .. } => {
                    (*from, *to) = (at(*from), at(*to));
                }
                // About its center by a quarter: its sides trade places.
                Shape::Rect { center, size, .. } | Shape::Ellipse { center, size, .. } => {
                    *center = at(*center);
                    size.swap(0, 1);
                }
                // A smooth point's handle is a place too.
                Shape::Path { points, .. } => points.iter_mut().for_each(flat),
                Shape::Text(t) => {
                    let half = t.width * w.max(h) / 2.0;
                    let down = t.height() * t.size * w.max(h) / 2.0;
                    let [x, y] = at([t.at[0] + half / w, t.at[1] + down / h]);
                    t.at = [x - half / h, y - down / w];
                }
                Shape::Color { pins, .. } => pins.iter_mut().for_each(|p| p.at = at(p.at)),
                Shape::Brightness { .. }
                | Shape::Mask { .. }
                | Shape::Piece { .. }
                | Shape::Found(_) => {}
            }
        }
        for piece in &mut recipe.pieces {
            piece.center = at(piece.center);
            for copy in &mut piece.copies {
                // A distance, not a place: only its direction turns.
                copy.offset = [-copy.offset[1], copy.offset[0]];
                // Left to right is now top to bottom: a flip and half a turn.
                if copy.flip {
                    copy.angle = (copy.angle + 180.0) % 360.0;
                }
            }
        }
    }
}

/// Set a recipe's quarter turns to `turns` alone (no smushed picture's).
pub fn set_turns(recipe: &mut Recipe, turns: u8) {
    recipe.steps.retain(|s| !is_turn(&s.effect));
    put_turn(recipe, turns % 4, None);
}

/// A photo `w` x `h` after `turns` quarter turns.
pub fn turned_size((w, h): (usize, usize), turns: u8) -> (usize, usize) {
    if turns % 2 == 1 { (h, w) } else { (w, h) }
}

/// A picture turned `turns` quarter turns clockwise.
pub fn turn_raster<S: Copy>(r: &Raster<S>, turns: u8) -> Raster<S> {
    let (w, h) = (r.width, r.height);
    let (tw, th) = turned_size((w, h), turns);
    if turns.is_multiple_of(4) {
        return Raster {
            width: w,
            height: h,
            bytes: r.bytes.clone(),
        };
    }
    let mut out = Vec::with_capacity(r.bytes.len());
    // Each pixel of the turned picture, row by row, read from where it was.
    for ty in 0..th {
        for tx in 0..tw {
            let (x, y) = from_turned((tx, ty), (w, h), turns);
            let i = (y * w + x) * 3;
            out.extend_from_slice(&r.bytes[i..i + 3]);
        }
    }
    Raster {
        width: tw,
        height: th,
        bytes: out,
    }
}

/// Where pixel `(tx, ty)` of the turned picture was in the photo, `w` x
/// `h`, before `turns` quarter turns clockwise.
fn from_turned((tx, ty): (usize, usize), (w, h): (usize, usize), turns: u8) -> (usize, usize) {
    match turns % 4 {
        1 => (ty, h - 1 - tx),
        2 => (w - 1 - tx, h - 1 - ty),
        3 => (w - 1 - ty, tx),
        _ => (tx, ty),
    }
}

/// A rectangle of the turned picture (x, y, width, height), as the
/// rectangle of the photo, `w` x `h`, it was before the turn: what to read
/// for a part of the turned picture.
pub fn rect_before_turn(
    (x, y, rw, rh): (usize, usize, usize, usize),
    (w, h): (usize, usize),
    turns: u8,
) -> (usize, usize, usize, usize) {
    match turns % 4 {
        1 => (y, h - x - rw, rh, rw),
        2 => (w - x - rw, h - y - rh, rw, rh),
        3 => (w - y - rh, x, rh, rw),
        _ => (x, y, rw, rh),
    }
}

/// Take the frame's steps out of a recipe, wherever they are, and return
/// the frame they made. If an older edit has more than one of a kind, the
/// first counts (the crop screen only ever set the first).
pub fn take(recipe: &mut Recipe) -> Frame {
    let mut f = Frame::default();
    let (mut turned, mut tilted) = (false, false);
    let num = |s: &Step, k: &str| {
        s.params
            .get(k)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    f.turns = turns_of(recipe);
    let made = smush_turns_of(recipe);
    f.smush_turns = (made != f.turns).then_some(made);
    for s in recipe.steps.iter().filter(|s| is_frame(&s.effect)) {
        if s.effect == STRAIGHTEN && !turned {
            f.angle = num(s, "angle");
            turned = true;
        } else if s.effect == PERSPECTIVE && !tilted {
            f.vertical = num(s, "vertical");
            f.horizontal = num(s, "horizontal");
            tilted = true;
        }
    }
    recipe.steps.retain(|s| !is_frame(&s.effect));
    f
}

/// Put the frame at the end of a recipe as steps: the tilts first, then
/// the turn, so the horizon is leveled on the corrected picture; then the
/// quarter turns' marker, which `render` reads before any step.
pub fn put(recipe: &mut Recipe, f: &Frame) {
    let step = |effect: &str, params: &[(&str, f64)]| {
        let mut p: BTreeMap<String, String> = params
            .iter()
            .filter(|(_, v)| *v != 0.0)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        p.insert(super::steps::OWNER_KEY.into(), super::steps::OWNER.into());
        Step {
            effect: effect.into(),
            effect_version: super::steps::own_version(effect).unwrap_or(1),
            seed: 0,
            name: None,
            params: p,
            mask: None,
            pull: Vec::new(),
            pieces: Vec::new(),
            order: Vec::new(),
            text: None,
            shape: None,
            group: None,
        }
    };
    if f.vertical != 0.0 || f.horizontal != 0.0 {
        recipe.steps.push(step(
            PERSPECTIVE,
            &[("vertical", f.vertical), ("horizontal", f.horizontal)],
        ));
    }
    if f.angle != 0.0 {
        recipe.steps.push(step(STRAIGHTEN, &[("angle", f.angle)]));
    }
    put_turn(recipe, f.turns % 4, f.smush_turns.map(|t| t % 4));
}

/// Push the quarter turns' marker, when there is anything to say.
fn put_turn(recipe: &mut Recipe, turns: u8, smush: Option<u8>) {
    let smush = smush.filter(|&t| t != turns);
    if turns == 0 && smush.is_none() {
        return;
    }
    let mut params = BTreeMap::from([
        (
            super::steps::OWNER_KEY.to_string(),
            super::steps::OWNER.to_string(),
        ),
        (TURNS.to_string(), turns.to_string()),
    ]);
    if let Some(t) = smush {
        params.insert(SMUSH_TURNS.into(), t.to_string());
    }
    recipe.steps.push(Step {
        effect: TURN.into(),
        effect_version: 1,
        seed: 0,
        name: None,
        params,
        mask: None,
        pull: Vec::new(),
        pieces: Vec::new(),
        order: Vec::new(),
        text: None,
        shape: None,
        group: None,
    });
}

/// Read a setlist's `[frame]` table.
pub fn from_value(v: toml::Value) -> Result<Frame> {
    let f: Frame = v.try_into().context("the frame")?;
    if f.turns > 3 || f.smush_turns.is_some_and(|t| t > 3) {
        anyhow::bail!("the frame: quarter turns are 0 to 3");
    }
    Ok(f)
}

/// The `[frame]` table as setlist text, or nothing for a level frame.
pub fn to_text(f: &Frame) -> Result<String> {
    if f.is_level() {
        return Ok(String::new());
    }
    Ok(format!("\n[{TABLE}]\n{}", toml::to_string(f)?))
}

/// The frame's matrix from photo pixels to result pixels for a `w` x `h`
/// photo, as `edit::warp_matrix` works it out from the frame's steps (the
/// tilts, then the turn), but for any values, not only the dials' steps:
/// guided upright searches between them.
pub fn matrix(f: &Frame, w: usize, h: usize) -> Option<rx_develop::geometry::Mat> {
    use rx_develop::geometry::{Warp, invert, mul};
    let tilts = Warp {
        angle: 0.0,
        vertical: f.vertical / 100.0,
        horizontal: f.horizontal / 100.0,
    };
    let turn = Warp {
        angle: f.angle,
        vertical: 0.0,
        horizontal: 0.0,
    };
    invert(&mul(&tilts.sampling(w, h), &turn.sampling(w, h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_is_the_rendered_warps() {
        let f = Frame {
            angle: 2.5,
            vertical: 18.0,
            horizontal: -7.0,
            ..Default::default()
        };
        let mut r = Recipe::default();
        put(&mut r, &f);
        let want = crate::edit::warp_matrix(&r, 1800, 1200).unwrap();
        let got = matrix(&f, 1800, 1200).unwrap();
        for (a, b) in want.iter().flatten().zip(got.iter().flatten()) {
            assert!((a - b).abs() < 1e-9 * a.abs().max(1.0), "{want:?} {got:?}");
        }
    }
    use crate::edit::{dto::RecipeDto, dto_of, recipe_of, setlist_of, steps};

    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    fn dto(json: &str) -> RecipeDto {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_frame_is_saved_as_its_own_table_not_as_steps() {
        let d = dto(r#"{"frame": {"angle": 3.5, "vertical": -20},
            "steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#);
        let text = setlist_of(&d).unwrap();
        assert!(
            text.contains("[frame]\nangle = 3.5\nvertical = -20.0\n"),
            "{text}"
        );
        assert!(
            !text.contains("straighten") && !text.contains("perspective"),
            "{text}"
        );
        // Read back: the same frame, and only the real steps in the list.
        let back = dto_of(&text).unwrap();
        assert_eq!(back.frame, d.frame);
        let ids: Vec<_> = back.steps.iter().map(|s| s.effect.as_str()).collect();
        assert_eq!(ids, ["exposure"]);
    }

    #[test]
    fn the_frame_runs_last_tilts_then_turn() {
        let text = format!(
            "{HEAD}\n[frame]\nangle = 2\nhorizontal = 10\n\
             \n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1\n"
        );
        let r = steps::read(&text).unwrap();
        let ids: Vec<_> = r.steps.iter().map(|s| s.effect.as_str()).collect();
        assert_eq!(ids, ["exposure", "perspective", "straighten"]);
    }

    #[test]
    fn an_older_edit_s_geometry_steps_become_its_frame() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"straighten\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nangle = 3\n\
             \n[[jam]]\neffect = \"perspective\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nvertical = 20\n\
             \n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1\n"
        );
        let d = dto_of(&text).unwrap();
        assert_eq!(
            d.frame,
            Some(Frame {
                angle: 3.0,
                vertical: 20.0,
                horizontal: 0.0,
                ..Default::default()
            })
        );
        assert_eq!(d.steps.len(), 1);
        // Saved again, it is written the new way.
        assert!(setlist_of(&d).unwrap().contains("[frame]"));
    }

    #[test]
    fn a_level_frame_writes_nothing_and_an_unknown_setting_is_refused() {
        let d = dto(r#"{"frame": {"angle": 0}, "steps": []}"#);
        assert!(!setlist_of(&d).unwrap().contains("frame"));
        let bad = format!("{HEAD}\n[frame]\nroll = 2\n");
        assert!(steps::read(&bad).is_err());
    }

    #[test]
    fn quarter_turns_are_saved_in_the_frame_and_run_first() {
        let d = dto(r#"{"frame": {"turns": 1},
            "steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#);
        let text = setlist_of(&d).unwrap();
        assert!(text.contains("[frame]\nturns = 1\n"), "{text}");
        assert!(!text.contains("effect = \"turn\""), "{text}");
        let back = dto_of(&text).unwrap();
        assert_eq!(back.frame.map(|f| f.turns), Some(1));
        assert_eq!(back.steps.len(), 1);
        // In memory, a marker at the end that the turn is read from.
        let r = steps::read(&text).unwrap();
        assert_eq!(turns_of(&r), 1);
        assert_eq!(r.steps.last().map(|s| s.effect.as_str()), Some(TURN));
        // Out of range is refused.
        assert!(steps::read(&format!("{HEAD}\n[frame]\nturns = 4\n")).is_err());
    }

    /// A picture whose every pixel says where it is: (x, y, 0).
    fn numbered(w: usize, h: usize) -> Raster {
        let bytes = (0..h)
            .flat_map(|y| (0..w).flat_map(move |x| [x as u8, y as u8, 0]))
            .collect();
        Raster::new(w, h, bytes)
    }

    fn at(r: &Raster, x: usize, y: usize) -> (u8, u8) {
        let i = (y * r.width + x) * 3;
        (r.bytes[i], r.bytes[i + 1])
    }

    #[test]
    fn a_turn_moves_each_pixel_where_a_clockwise_turn_would() {
        let p = numbered(3, 2);
        let one = turn_raster(&p, 1);
        assert_eq!((one.width, one.height), (2, 3));
        // Clockwise: the bottom-left corner comes to the top left.
        assert_eq!(at(&one, 0, 0), (0, 1));
        assert_eq!(at(&one, 1, 0), (0, 0));
        assert_eq!(at(&one, 1, 2), (2, 0));
        let two = turn_raster(&p, 2);
        assert_eq!(at(&two, 0, 0), (2, 1));
        let three = turn_raster(&p, 3);
        assert_eq!((three.width, three.height), (2, 3));
        assert_eq!(at(&three, 0, 0), (2, 0));
        // Four turns, or one each way, are no turn.
        assert_eq!(turn_raster(&turn_raster(&one, 2), 1).bytes, p.bytes);
        assert_eq!(turn_raster(&one, 3).bytes, p.bytes);
    }

    #[test]
    fn a_part_of_the_turned_photo_is_the_turned_part_of_the_photo() {
        // What the zoomed view relies on: cut the part from where it was,
        // turn it, and it is the turned photo's part.
        let p = numbered(7, 5);
        for turns in 0..4 {
            let whole = turn_raster(&p, turns);
            for rect in [(0, 0, 2, 3), (1, 2, 3, 2), (2, 1, 1, 1)] {
                let (x, y, w, h) = rect;
                if x + w > whole.width || y + h > whole.height {
                    continue;
                }
                let want = whole.crop(x, y, w, h);
                let (bx, by, bw, bh) = rect_before_turn(rect, (7, 5), turns);
                let got = turn_raster(&p.crop(bx, by, bw, bh), turns);
                assert_eq!(
                    (got.width, got.height, &got.bytes),
                    (want.width, want.height, &want.bytes),
                    "turns {turns}, rect {rect:?}"
                );
            }
        }
    }

    #[test]
    fn the_steps_run_on_the_photo_turned() {
        // A step's input is the turned photo, so a mask's shares are of it.
        let d = dto(r#"{"frame": {"turns": 1}, "steps": [
            {"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#);
        let r = recipe_of(&d).unwrap();
        let p = numbered(3, 2);
        let out = crate::edit::render(&r, &p, None, 1.0).unwrap();
        assert_eq!((out.width, out.height), (2, 3));
        let pic = glitchrx_core::raster::Picture::Eight(p);
        let input = crate::edit::step_input(&r, 0, &pic, None).unwrap();
        assert_eq!(input.dimensions(), (2, 3));
        assert_eq!(input.get_pixel(1, 2).0[..2], [2, 0]);
    }

    /// Where a matrix takes a point (the projective divide).
    fn apply(m: &rx_develop::geometry::Mat, (x, y): (f64, f64)) -> (f64, f64) {
        let z = m[2][0] * x + m[2][1] * y + m[2][2];
        (
            (m[0][0] * x + m[0][1] * y + m[0][2]) / z,
            (m[1][0] * x + m[1][1] * y + m[1][2]) / z,
        )
    }

    #[test]
    fn after_a_clockwise_turn_a_vertical_tilt_is_a_horizontal_one() {
        // The page moves the tilts with a turn (lib/turn.ts): a photo
        // tilted, then turned, is the turned photo tilted the other way:
        // clockwise, vertical v becomes horizontal v, horizontal h becomes
        // vertical -h.
        let (w, h) = (1800.0, 1200.0);
        let turn = |(x, y): (f64, f64), hh: f64| (hh - y, x); // clockwise, continuous
        for (before, after) in [
            (
                Frame {
                    vertical: 20.0,
                    ..Frame::default()
                },
                Frame {
                    horizontal: 20.0,
                    ..Frame::default()
                },
            ),
            (
                Frame {
                    horizontal: 15.0,
                    ..Frame::default()
                },
                Frame {
                    vertical: -15.0,
                    ..Frame::default()
                },
            ),
        ] {
            let m1 = matrix(&before, w as usize, h as usize).unwrap();
            let m2 = matrix(&after, h as usize, w as usize).unwrap();
            for p in [
                (100.0, 80.0),
                (1700.0, 90.0),
                (900.0, 600.0),
                (200.0, 1100.0),
            ] {
                let a = turn(apply(&m1, p), h);
                let b = apply(&m2, turn(p, h));
                assert!(
                    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6,
                    "{before:?} -> {after:?} at {p:?}: {a:?} against {b:?}"
                );
            }
        }
    }
}
