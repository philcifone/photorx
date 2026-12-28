//! A part of an edit rendered alone (Phil, 2026-12-05,
//! `docs/briefs/zoomed-speed.md`): the zoomed view's patch is what is on
//! screen at full resolution, and rendering the whole photo for it threw
//! away about 95% of the work. Here only that part is rendered, with the
//! same pixels as the whole render would have there.
//!
//! **Plan.** Each step says how far it reaches (rx-develop's `Reach`):
//!
//! - a pixel at a time (exposure, curves, colour, glitchRx's tone tools;
//!   Vignette and Grain, told where the part sits, since 0.14.0): the part
//!   needs only itself;
//! - a margin (sharpening, noise, Detail EQ): the part grows by it;
//! - a move (the frame's straighten and perspective): the part is mapped
//!   back to where it reads from;
//! - copies of a piece (Collage): the part, and where its copies come from;
//! - the whole picture (Zone EQ, Dehaze, glitchRx's glitch steps).
//!
//! **Masks** (0.18.0) are drawn for the part alone (glitchrx-core's
//! `Mask::render_area`), so a mask makes a step reach only as far as the
//! mask looks around itself. One that reads the original photo is given the
//! part of it that it needs ([`Plan::original`]).
//!
//! Working backward from the wanted part, each step after the last
//! whole-picture one says what part of its input it needs. The steps up to
//! that last one run on the whole picture once and are kept (the
//! **prefix**), so while a later step's slider moves only the part is
//! rendered; with no such step, a raw develops just the part from its
//! sensor (rx-raw's `render_part`).
//!
//! **Groups** (0.16.0): a group that blends lays its result over the
//! picture going into its first step, so that step's part grows to what the
//! blend needs, and is held until the group's last step. The prefix never
//! ends partway into one: it would hold the wrong picture for the blend, so
//! it runs on to the group's end.
//!
//! **When it does not apply** (the caller renders the whole, as before): a
//! crop before the steps or a work size (glitchRx projects), so the
//! canvas is not the photo pixel for pixel.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use glitchrx_core::Recipe;
use glitchrx_core::collage;
use glitchrx_core::group::{self, Runner, Span};
use glitchrx_core::mask::{Area, Mask, MaskOp, Mode, Original, Pixels, Reads, Shape, composite_at};
use glitchrx_core::paper::Laid;
use glitchrx_core::params::Units;
use glitchrx_core::raster::{Picture, Raster, to_8};
use glitchrx_core::{shape, text};
pub use rx_develop::Rect;
use rx_develop::{Prepared, Reach};

use super::Bits;
use super::kept::Deep;
use super::parts::{Left, Piece};
use super::steps::{self, Over, Run};

/// What one step needs of its input for a part of its output.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Need {
    Pixel,
    Margin(usize),
    Warp(rx_develop::geometry::Warp),
    /// Where the copies come from ([`glitchrx_core::collage::Collage::source`]),
    /// and the margin its mask needs.
    Collage(usize),
    Whole,
}

/// How far a step reaches, on a canvas `full` in size at full resolution.
fn need_of(run: &Run, full: (usize, usize)) -> Need {
    // What a mask on the step reads around each pixel of the input.
    let masked = |over: &Over| over.mask.as_ref().map_or(0, |m| m.margin(full));
    let margin = |m: usize| match m {
        0 => Need::Pixel,
        m => Need::Margin(m),
    };
    match run {
        Run::Nothing => Need::Pixel,
        Run::Own { tool, over } => {
            if tool.is_identity() {
                Need::Pixel
            } else if let Prepared::Warp(w) = tool {
                if over.blends() {
                    Need::Whole
                } else {
                    Need::Warp(*w)
                }
            } else {
                match tool.reach(full, 1.0) {
                    Reach::Pixel => margin(masked(over)),
                    Reach::Margin(m) => margin(m.max(masked(over))),
                    Reach::Whole => Need::Whole,
                }
            }
        }
        Run::Tone { step, over } if [text::ID, shape::ID].contains(&step.info.id) => {
            margin(masked(over))
        }
        Run::Tone { step, over } => {
            // One window over the whole picture.
            let units = Units::full(full.0, full.1);
            let windows = step.placement.windows(&units, step.frame(), step.seed);
            if windows.len() == 1 && windows[0] == (0..units.len()) {
                margin(masked(over))
            } else {
                Need::Whole
            }
        }
        Run::Core(p) if p.collage.is_some() => {
            Need::Collage(p.mask.as_ref().map_or(0, |m| m.margin(full)))
        }
        Run::Core(_) => Need::Whole,
    }
}

/// How far past a part the original photo must reach for a mask to be drawn
/// there; none if it does not read it.
fn original_margin(mask: Option<&Mask>, full: (usize, usize)) -> Option<usize> {
    mask.filter(|m| m.reads_original())
        .map(|m| m.original_margin(full))
}

/// A setlist's piece `n` (from 1) and its outline, looked up.
pub fn piece_of(recipe: &Recipe, n: usize) -> Option<(collage::Piece, Mask)> {
    let piece = recipe.pieces.get(n.checked_sub(1)?)?;
    let outline = Mask {
        ops: vec![MaskOp::new(Shape::Mask { mask: piece.mask }, Mode::Add)],
        ..Mask::default()
    };
    Some((piece.clone(), recipe.lists().resolve(&outline).ok()?))
}

/// How a part is rendered: the steps up to `prefix` (if any) on the whole
/// picture, then each later step on the part `rects[i]` of its input,
/// making `rects[i + 1]`; the last is the part wanted, in canvas pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub prefix: Option<usize>,
    pub rects: Vec<Rect>,
    /// The part of the original photo that masks of the steps after the
    /// prefix read, if any does.
    pub original: Option<Rect>,
    needs: Vec<Need>,
    /// The groups that blend, each all within the prefix or all after it.
    pub spans: Vec<Span>,
}

impl Plan {
    /// The part of the picture the later steps start from: of the source
    /// (a raw's sensor, a photo's pixels) when there is no prefix, else of
    /// the prefix's picture.
    pub fn start(&self) -> Rect {
        self.rects[0]
    }

    /// The first step run on the part.
    pub fn first(&self) -> usize {
        self.prefix.map_or(0, |k| k + 1)
    }

    /// The part of the picture after the first `n` steps that the ones after
    /// them need; none within the prefix.
    pub fn after(&self, n: usize) -> Option<Rect> {
        self.rects.get(n.checked_sub(self.first())?).copied()
    }

    /// [`Plan::after`], for a place known to be past the prefix.
    pub fn need(&self, n: usize) -> Rect {
        self.after(n).expect("a place past the prefix")
    }

    /// True if the steps of the prefix read the original photo, all of it.
    pub fn prefix_reads_original(&self, runs: &[Run]) -> bool {
        let n = self.first();
        let within = self.spans.iter().filter(|s| s.end <= n);
        steps::reads_original(&runs[..n], &within.cloned().collect::<Vec<_>>())
    }
}

/// Grow `r` by `m` within a `w` x `h` picture.
fn grow(r: Rect, m: usize, (w, h): (usize, usize)) -> Rect {
    let (x0, y0) = (r.0.saturating_sub(m), r.1.saturating_sub(m));
    let (x1, y1) = ((r.0 + r.2 + m).min(w), (r.1 + r.3 + m).min(h));
    (x0, y0, x1 - x0, y1 - y0)
}

/// True if all of `b` lies in `a`.
pub fn holds(a: Rect, b: Rect) -> bool {
    a.0 <= b.0 && a.1 <= b.1 && a.0 + a.2 >= b.0 + b.2 && a.1 + a.3 >= b.1 + b.3
}

/// The smallest part that holds both.
pub fn both(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.0.min(b.0), a.1.min(b.1));
    let (x1, y1) = ((a.0 + a.2).max(b.0 + b.2), (a.1 + a.3).max(b.1 + b.3));
    (x, y, x1 - x, y1 - y)
}

/// What the part `part` of a canvas shows of the picture on it, in the
/// picture's pixels; none where there is only border.
pub fn on_paper(laid: &Laid, part: Rect) -> Option<Rect> {
    let [left, top, ..] = laid.border;
    let (x, y) = (part.0.max(left), part.1.max(top));
    let x1 = (part.0 + part.2).min(left + laid.photo.0);
    let y1 = (part.1 + part.3).min(top + laid.photo.1);
    (x < x1 && y < y1).then(|| (x - left, y - top, x1 - x, y1 - y))
}

/// Plan the part `out` of the finished picture (in its pixels) of a
/// photo `full` in size, through its prepared steps; None when the
/// canvas is not the photo (see the module comment).
pub fn plan(recipe: &Recipe, runs: &[Run], full: (usize, usize), out: Rect) -> Option<Plan> {
    let (w, h) = full;
    if recipe.crop_rect(w, h) != (0, 0, w, h) || recipe.canvas_size(w, h) != (w, h) {
        return None;
    }
    // The finished picture is the canvas cut by the result crop, if any.
    let (cx, cy) = recipe.result_rect(w, h).map_or((0, 0), |r| (r.0, r.1));
    let want = (out.0 + cx, out.1 + cy, out.2, out.3);
    if want.0 + want.2 > w || want.1 + want.3 > h || want.2 == 0 || want.3 == 0 {
        return None;
    }
    let needs: Vec<Need> = runs.iter().map(|r| need_of(r, full)).collect();
    let spans = recipe.spans_for(full);
    // The prefix runs on to the end of a group it would end inside of.
    let prefix = needs.iter().rposition(|n| *n == Need::Whole).map(|k| {
        let inside = spans.iter().find(|s| s.start <= k && k < s.end);
        inside.map_or(k, |s| s.end - 1)
    });
    let first = prefix.map_or(0, |k| k + 1);
    let mut original: Option<Rect> = None;
    let mut read = |r: Rect| original = Some(original.map_or(r, |o| both(o, r)));
    // Backward from the part wanted: each step's input part.
    let mut rects = vec![want];
    // What the blend of the group being walked through needs of the picture
    // going into it.
    let mut held: Option<Rect> = None;
    for i in (first..runs.len()).rev() {
        let after = rects[0];
        if let Some(s) = group::ending(&spans, i) {
            let mask = s.mask.as_ref();
            held = Some(grow(after, mask.map_or(0, |m| m.margin(full)), full));
            if let Some(m) = original_margin(mask, full) {
                read(grow(after, m, full));
            }
        }
        let mask = match &runs[i] {
            Run::Tone { over, .. } | Run::Own { over, .. } => over.mask.as_ref(),
            Run::Core(p) => p.mask.as_ref(),
            Run::Nothing => None,
        };
        if let Some(m) = original_margin(mask, full) {
            read(grow(after, m, full));
        }
        let mut before = match needs[i] {
            Need::Pixel => after,
            Need::Margin(m) => grow(after, m, full),
            Need::Warp(warp) => warp.source_rect(after, full),
            Need::Collage(m) => {
                let Run::Core(p) = &runs[i] else {
                    unreachable!("a collage is one of glitchRx's steps");
                };
                let c = p.collage.as_ref().expect("a collage with its piece");
                let from = c.source(&Area::part(full, after));
                let from = (from.x, from.y, from.w, from.h);
                for n in &recipe.steps[i].pieces {
                    let outline = piece_of(recipe, *n).map(|(_, outline)| outline);
                    if let Some(m) = original_margin(outline.as_ref(), full) {
                        read(grow(from, m, full));
                    }
                }
                both(from, grow(after, m, full))
            }
            Need::Whole => unreachable!("after the last whole-picture step"),
        };
        if group::starting(&spans, i).is_some()
            && let Some(h) = held.take()
        {
            before = both(before, h);
        }
        rects.insert(0, before);
    }
    Some(Plan {
        prefix,
        rects,
        original,
        needs,
        spans,
    })
}

/// The part `from` of a picture `full` in size, as the masks read it.
fn area(full: (usize, usize), from: Rect) -> Area {
    Area::part(full, from)
}

/// Lay `after`, the part `to` of a step's or a group's result, over
/// `before`, the part `from` of the picture that went into it.
#[allow(clippy::too_many_arguments)]
fn lay<S: Bits>(
    before: &Raster<S>,
    from: Rect,
    after: &mut Raster<S>,
    to: Rect,
    full: (usize, usize),
    mask: Option<&Mask>,
    opacity: f64,
    original: Option<&Original>,
) -> Result<()> {
    let stop = super::stop::now();
    let coverage = match mask {
        Some(m) => {
            // Rounded only for a mask that looks at it.
            let bytes = m.reads_step().then(|| to_8(&before.bytes));
            let reads = Reads {
                step: bytes.as_deref().map(|b| Pixels::new(area(full, from), b)),
                original,
            };
            Some(m.render_area_kept(area(full, to), reads, &|| stop.asked())?)
        }
        None => None,
    };
    let under = cut(before, from, to);
    composite_at(
        &under.bytes,
        &mut after.bytes,
        coverage.as_deref().map(|m| m.as_slice()),
        opacity,
    );
    Ok(())
}

/// The steps up to the plan's prefix, on the whole canvas (the photo at
/// full resolution), as the whole render runs them.
pub fn prefix<S: Bits>(runs: &[Run], plan: &Plan, source: &Raster<S>) -> Result<Raster<S>> {
    let mut canvas = source.clone();
    let units = Units::full(canvas.width, canvas.height);
    if let Some(k) = plan.prefix {
        let mut groups = Runner::new(&plan.spans);
        let stop = super::stop::now();
        let gone = || stop.asked();
        for (i, run) in runs[..=k].iter().enumerate() {
            if gone() {
                bail!("nobody waits for this render any more");
            }
            groups.before(i, &canvas.bytes);
            run.apply(&mut canvas.bytes, &units, &gone)?;
            groups.after(i, &mut canvas.bytes, &units, &gone)?;
        }
    }
    Ok(canvas)
}

/// Cut `r` (in the picture's pixels) from `part`, which holds the part
/// `from` of the same picture.
pub fn cut<S: Bits>(part: &Raster<S>, from: Rect, r: Rect) -> Raster<S> {
    part.crop(r.0 - from.0, r.1 - from.1, r.2, r.3)
}

/// The steps after the prefix on `start`, the part `plan.start()` of their
/// input: the part wanted, as the whole render would have it there.
#[cfg(test)]
pub fn finish<S: Deep>(
    runs: &[Run],
    plan: &Plan,
    start: Raster<S>,
    full: (usize, usize),
) -> Result<Raster<S>> {
    let done = finish_from(
        runs,
        plan,
        plan.first(),
        start,
        None,
        full,
        &mut Left::default(),
    )?;
    Ok(S::open(&done).expect("the depth it started at").clone())
}

/// The steps after the first `begin` on `start`, the part `plan.need(begin)`
/// of the picture those left, to the part wanted. Beginning inside a
/// blending group, `inside` is the picture that went into it. Parts worth
/// keeping for the next render are added to `left` (`edit::parts`).
pub fn finish_from<S: Deep>(
    runs: &[Run],
    plan: &Plan,
    begin: usize,
    start: Raster<S>,
    inside: Option<&Piece>,
    full: (usize, usize),
    left: &mut Left,
) -> Result<Picture> {
    let need = plan.need(begin);
    if (start.width, start.height) != (need.2, need.3) {
        bail!("the part given is not the part planned");
    }
    let mut part = start;
    let first = plan.first();
    let stop = super::stop::now();
    // The picture going into the group being run, and the part it is.
    let mut held: Option<(Raster<S>, Rect)> = match inside {
        Some(p) => {
            let pic = S::open(&p.pic).context("one depth for all parts")?;
            Some((pic.clone(), p.rect))
        }
        None => None,
    };
    let mut since = Duration::ZERO;
    for (i, run) in runs.iter().enumerate().skip(begin) {
        let t = Instant::now();
        if stop.asked() {
            bail!("nobody waits for this render any more");
        }
        let (from, to) = (plan.rects[i - first], plan.rects[i - first + 1]);
        if group::starting(&plan.spans, i).is_some() {
            held = Some((part.clone(), from));
        }
        part = match plan.needs[i] {
            Need::Warp(warp) => Raster {
                width: to.2,
                height: to.3,
                bytes: warp.apply_part(&part.bytes, from, to, full),
            },
            Need::Pixel | Need::Margin(_) => {
                let over = match run {
                    Run::Tone { over, .. } => Some(over),
                    Run::Own { tool, over } if !tool.is_identity() => Some(over),
                    _ => None,
                }
                .filter(|o| o.blends());
                let before = over.map(|_| part.clone());
                run.apply_part(
                    &mut part.bytes,
                    part.width,
                    part.height,
                    (from.0, from.1),
                    full,
                )?;
                let mut after = if from == to {
                    part
                } else {
                    cut(&part, from, to)
                };
                if let (Some(before), Some(o)) = (&before, over) {
                    let (mask, original) = (o.mask.as_ref(), o.original.as_deref());
                    lay(
                        before, from, &mut after, to, full, mask, o.opacity, original,
                    )?;
                }
                after
            }
            Need::Collage(_) => {
                let Run::Core(p) = run else {
                    unreachable!("a collage is one of glitchRx's steps");
                };
                let c = p.collage.as_ref().expect("a collage with its piece");
                let original = p.original.as_deref();
                let mut after = cut(&part, from, to);
                c.draw(
                    &mut after.bytes,
                    &area(full, to),
                    &part.bytes,
                    &area(full, from),
                    original,
                    &|| stop.asked(),
                )?;
                if p.blends() {
                    let mask = p.mask.as_ref();
                    lay(&part, from, &mut after, to, full, mask, p.opacity, original)?;
                }
                after
            }
            Need::Whole => bail!("a whole-picture step after the prefix"),
        };
        if let Some(s) = group::ending(&plan.spans, i)
            && let Some((before, from)) = held.take()
        {
            let (mask, original) = (s.mask.as_ref(), s.original.as_deref());
            lay(
                &before, from, &mut part, to, full, mask, s.opacity, original,
            )?;
        }
        since += t.elapsed();
        // Not after the last step: that is the picture being changed.
        if since >= left.worth && i + 1 < runs.len() {
            // Inside a group, no use without the picture that went into it.
            if let (Some(s), Some((pic, rect))) = (group::inside(&plan.spans, i + 1), &held) {
                left.keep(s.start, *rect, pic);
            }
            left.keep(i + 1, to, &part);
            since = Duration::ZERO;
        }
    }
    Ok(S::wrap(part))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::steps;

    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    /// An 8-bit picture with texture and a hard edge.
    fn photo(w: usize, h: usize) -> Raster<u8> {
        let bytes = (0..w * h)
            .flat_map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                let edge = if x > 0.6 * w as f64 { 70.0 } else { 0.0 };
                [1.0, 1.4, 0.8].map(|k| {
                    (90.0 + 50.0 * (x * 0.3 * k).sin() * (y * 0.2).cos() + edge).clamp(0.0, 255.0)
                        as u8
                })
            })
            .collect();
        Raster::new(w, h, bytes)
    }

    fn step(effect: &str, params: &str) -> String {
        format!("\n[[step]]\neffect = \"{effect}\"\neffect_version = 1\nseed = 1\n{params}")
    }

    fn read(setlist: String) -> Recipe {
        steps::read(&setlist).unwrap()
    }

    /// The part `out` rendered alone and cut from the whole render agree,
    /// and the plan is the one expected.
    fn agrees(recipe: &Recipe, out: Rect, prefix: Option<usize>) {
        agrees_within(recipe, out, prefix, 0);
    }

    /// As [`agrees`], to within `off` levels: a feather's sums differ in
    /// their last bit between a part and the whole.
    fn agrees_within(recipe: &Recipe, out: Rect, prefix: Option<usize>, off: u8) {
        let src = photo(160, 120);
        let full = (src.width, src.height);
        let whole = crate::edit::render(recipe, &src, None, 1.0).unwrap();
        let mut runs = steps::prepare_for(recipe, full).unwrap();
        let mut plan = plan(recipe, &runs, full, out).expect("a plan");
        assert_eq!(plan.prefix, prefix, "{recipe:?}");
        if plan.prefix_reads_original(&runs) {
            let all = Original::new(Area::whole(full.0, full.1), src.bytes.clone());
            steps::give_original(&mut runs, &mut plan.spans, &all);
        }
        let base = super::prefix(&runs, &plan, &src).unwrap();
        // Only the part of the original the plan says it needs.
        if let Some(o) = plan.original {
            let part = Original::new(
                Area::part(full, o),
                cut(&src, (0, 0, full.0, full.1), o).bytes,
            );
            steps::give_original(&mut runs, &mut plan.spans, &part);
        }
        let s = plan.start();
        let got = finish(&runs, &plan, base.crop(s.0, s.1, s.2, s.3), full).unwrap();
        // Against the finished picture's own pixels (a result crop moves
        // the part).
        let want = cut(&whole, (0, 0, whole.width, whole.height), out);
        let most = got
            .bytes
            .iter()
            .zip(&want.bytes)
            .map(|(a, b)| a.abs_diff(*b))
            .max();
        assert!(most <= Some(off), "{most:?} off: {recipe:?}");
        // The part really is changed by the edit, or this shows nothing.
        let plain = cut(&src, (0, 0, full.0, full.1), out);
        assert!((got.width, got.height) != (plain.width, plain.height) || got.bytes != plain.bytes);
    }

    const MASKS: &str = "
[[mask]]
name = \"Bright\"
[[mask.op]]
shape = \"brightness\"
mode = \"add\"
low = 0.4
high = 0.9
soft = 0.1

[[mask]]
name = \"Shape\"
[[mask.op]]
shape = \"path\"
mode = \"add\"
loop = true
points = [[0.1, 0.1], [0.35, 0.15], [0.3, 0.5], [0.1, 0.4]]

[[piece]]
mask = 2
center = [0.2, 0.3]
[[piece.copy]]
offset = [0.25, 0.2]
scale = 1.3
angle = 25.0
flip = true

[[piece]]
mask = 1
center = [0.5, 0.5]
[[piece.copy]]
offset = [0.1, 0.05]
";

    fn masked(op: &str) -> String {
        format!("[[step.mask.op]]\nmode = \"add\"\n{op}\n")
    }

    const BRUSH: &str = "shape = \"brush\"\nfeather = 0.03\n\
        stroke = [{ size = 0.2, hardness = 0.5, points = [0.2, 0.2, 0.7, 0.6] }]";

    /// Masks are drawn for the part alone: each kind of mask, on photoRx's
    /// tools and on glitchRx's, needs no whole picture and looks the same.
    #[test]
    fn a_masked_step_renders_only_its_part() {
        let out = (50, 30, 40, 50);
        let kinds = [
            BRUSH,
            "shape = \"linear\"\nfrom = [0.2, 0.2]\nto = [0.7, 0.6]",
            "shape = \"brightness\"\nlow = 0.3\nhigh = 0.6\nsoft = 0.1\nfeather = 0.01",
            "shape = \"brightness\"\nlow = 0.3\nhigh = 0.6\nsoft = 0.1\noriginal = true",
            "shape = \"ellipse\"\ncenter = [0.4, 0.4]\nsize = [0.4, 0.3]\nrefine = 0.03\ngrow = 0.01",
            "shape = \"mask\"\nmask = 1",
            "shape = \"piece\"\npiece = 1\nwhich = \"both\"\nfeather = 0.01",
        ];
        for kind in kinds {
            let r = read(format!(
                "{HEAD}{MASKS}{}{}{}{}{}",
                step("exposure", "exposure = 0.7\n"),
                step(
                    "curves",
                    "points = \"0:0/128:170/255:255\"\nopacity = 0.8\n"
                ),
                masked(kind),
                step("sharpen", "sharpen = 120\n"),
                masked(kind),
            ));
            agrees_within(&r, out, None, 1);
            // After a step that needs the whole picture, and reads through
            // the same mask in the prefix.
            let r = read(format!(
                "{HEAD}{MASKS}{}{}{}{}",
                step("zoneeq", "zones = \"0:128/90:200/255:128\"\n"),
                masked(kind),
                step("levels", "black = 20\nwhite = 230\n"),
                masked(kind),
            ));
            agrees_within(&r, out, Some(0), 1);
        }
    }

    /// Collage: the part, and where its copies come from.
    #[test]
    fn a_collage_renders_only_its_part() {
        // Over the copy, away from the piece it is a copy of.
        for out in [(55, 40, 40, 50), (90, 60, 30, 30)] {
            let r = read(format!(
                "{HEAD}{MASKS}{}{}{}",
                step("exposure", "exposure = 0.7\n"),
                step("collage", "pieces = [1, 2]\norder = [[2, 1], [1, 1]]\n"),
                step("sharpen", "sharpen = 120\n"),
            ));
            agrees_within(&r, out, None, 1);
        }
    }

    /// A group's blend is made on the part too; the picture going into the
    /// group is held for it.
    #[test]
    fn a_blending_group_renders_only_its_part() {
        let out = (50, 30, 40, 50);
        let mut r = read(format!(
            "{HEAD}{}{}{}{}",
            step("levels", "black = 10\nwhite = 240\n"),
            step("exposure", "exposure = 0.5\n"),
            step("sharpen", "sharpen = 90\n"),
            step("sharpen", "sharpen = 120\n"),
        ));
        r.groups.push(glitchrx_core::group::Group {
            opacity: 0.5,
            ..Default::default()
        });
        r.steps[1].group = Some(1);
        r.steps[2].group = Some(1);
        agrees(&r, out, None);
        // Through a mask that reads the picture going into the group.
        r.groups[0].mask = Some(toml::from_str(BRIGHT).unwrap());
        agrees_within(&r, out, None, 1);
        // A step in it that needs the whole picture: the prefix runs on to
        // the group's end.
        r.steps[1] = read(format!(
            "{HEAD}{}",
            step("zoneeq", "zones = \"0:128/90:200/255:128\"\n")
        ))
        .steps
        .remove(0);
        r.steps[1].group = Some(1);
        agrees_within(&r, out, Some(2), 1);
    }

    const BRIGHT: &str = "[[op]]\nshape = \"brightness\"\nmode = \"add\"\n\
        low = 0.3\nhigh = 0.6\nsoft = 0.1\nfeather = 0.01\n";

    #[test]
    fn a_part_of_an_edit_is_the_same_part_of_the_whole_render() {
        let out = (50, 30, 40, 50);
        // A pixel tool, a margin tool, a glitchRx tone tool.
        let tones = read(format!(
            "{HEAD}{}{}{}",
            step("exposure", "exposure = 0.5\n"),
            step("sharpen", "sharpen = 120\nnoise = 40\n"),
            step("levels", "black = 20\nwhite = 230\n"),
        ));
        agrees(&tones, out, None);
        // A whole-picture step first (Zone EQ): kept as the prefix.
        agrees(
            &read(format!(
                "{HEAD}{}{}",
                step("zoneeq", "zones = \"0:128/90:200/255:128\"\n"),
                step("detaileq", "detail = \"0:128/200:220/255:128\"\n"),
            )),
            out,
            Some(0),
        );
        // The frame at the end: mapped back through the turn.
        agrees(
            &read(format!(
                "{HEAD}{}\n[frame]\nangle = 3.5\nvertical = 20\n",
                step("sharpen", "sharpen = 80\n"),
            )),
            out,
            None,
        );
        // photoRx's crop, which frames the result: the part moves with it.
        let mut cropped = tones.clone();
        cropped.crop = Some(glitchrx_core::recipe::Crop {
            x: 0.2,
            y: 0.1,
            w: 0.6,
            h: 0.7,
        });
        cropped.crop_result = true;
        agrees(&cropped, (10, 20, 40, 30), None);
        // Vignette and Grain (0.14.0, slice 4): a pixel at a time, from
        // where it sits; no prefix, and the vignette framing the crop.
        let mut finish = read(format!(
            "{HEAD}{}{}",
            step("vignette", "amount = -70\nmidpoint = 20\n"),
            step("grain", "amount = 80\nsize = 40\nroughness = 60\n"),
        ));
        agrees(&finish, out, None);
        finish.crop = cropped.crop;
        finish.crop_result = true;
        agrees(&finish, (10, 20, 40, 30), None);
    }

    const WORDS: &str = "words = \"# Hi\\nthere\"\nfont = \"anton\"\nsize = 0.2\n\
        at = [0.3, 0.2]\nwidth = 0.6\n";

    #[test]
    fn words_and_shapes_are_drawn_on_the_part_alone() {
        let text = format!("[step.text]\n{WORDS}color = \"#ff8000\"\n");
        let r = read(format!(
            "{HEAD}{}{}{}{}{}",
            step("sharpen", "sharpen = 90\n"),
            step("text", "opacity = 0.7\n"),
            text,
            step("exposure", "exposure = 0.6\n"),
            masked(&format!("shape = \"text\"\n{WORDS}")),
        ));
        agrees_within(&r, (50, 30, 40, 50), None, 1);
        // A shape, with a border and a gradient, over the part's edge.
        let shape = "[step.shape]\nshape = \"ellipse\"\ncenter = [0.4, 0.4]\nsize = [0.3, 0.5]\n\
                     fill = \"#ff8000\"\nfill_to = \"#102030\"\nline = 0.02\nline_color = \"#ffffff\"\n";
        let r = read(format!(
            "{HEAD}{}{shape}{}",
            step("shape", "opacity = 0.7\n"),
            step("exposure", "exposure = 0.6\n"),
        ));
        agrees_within(&r, (50, 30, 40, 50), None, 1);
        // Nothing typed yet: no step at all.
        let empty = read(format!(
            "{HEAD}{}{}",
            step("exposure", "exposure = 0.6\n"),
            step("text", "")
        ));
        agrees(&empty, (50, 30, 40, 50), None);
    }

    #[test]
    fn a_part_of_a_canvas_is_the_same_part_of_the_whole() {
        use glitchrx_core::paper::Photo;
        let r = read(format!(
            "{HEAD}[paper]\nborder = [0.1, 0.05, 0.2, 0.3]\ncolor = \"#f0e0d0\"\n\
             [[paper.item]]\nkind = \"photo\"\n[[paper.item]]\nkind = \"text\"\n\
             color = \"#102030\"\n{WORDS}"
        ));
        let (src, p) = (photo(160, 120), r.paper.as_ref().unwrap());
        let whole = crate::edit::render(&r, &src, None, 1.0).unwrap();
        assert_eq!((whole.width, whole.height), r.output_size(160, 120));
        let laid = p.printed(160, 120);
        // Within the photo, over its corner, and on the border alone.
        for (part, shows) in [
            ((60, 40, 50, 30), Some((44, 32, 50, 30))),
            ((0, 0, 40, 30), Some((0, 0, 24, 22))),
            ((20, 140, 30, 20), None),
        ] {
            assert_eq!(on_paper(&laid, part), shows);
            let pixels = shows.map(|s| cut(&src, (0, 0, 160, 120), s));
            let photo = pixels.as_ref().zip(shows);
            let photo = photo.map(|(pixels, s)| Photo {
                pixels,
                at: (s.0, s.1),
            });
            let want = whole.crop(part.0, part.1, part.2, part.3);
            assert!(p.draw_part(&laid, part, photo) == want, "{part:?}");
        }
    }

    #[test]
    fn a_crop_before_the_steps_is_rendered_whole() {
        let mut recipe = read(format!("{HEAD}{}", step("exposure", "exposure = 0.5\n")));
        recipe.crop = Some(glitchrx_core::recipe::Crop {
            x: 0.1,
            y: 0.1,
            w: 0.5,
            h: 0.5,
        });
        recipe.crop_result = false;
        let runs = steps::prepare_for(&recipe, (160, 120)).unwrap();
        assert!(plan(&recipe, &runs, (160, 120), (0, 0, 20, 20)).is_none());
    }
}
