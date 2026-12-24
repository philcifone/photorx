//! A part of an edit rendered alone (Phil, 2026-12-05,
//! `docs/briefs/zoomed-speed.md`): the zoomed view's patch is what is on
//! screen at full resolution, and rendering the whole photo for it threw
//! away about 95% of the work. Here only that part is rendered, with the
//! same pixels as the whole render would have there.
//!
//! **Plan.** Each step says how far it reaches (rx-develop's `Reach`):
//!
//! - a pixel at a time (exposure, curves, colour, glitchRx's tone tools
//!   without a mask; Vignette and Grain, told where the part sits, since
//!   0.14.0): the part needs only itself;
//! - a margin (sharpening, noise, Detail EQ): the part grows by it;
//! - a move (the frame's straighten and perspective): the part is mapped
//!   back to where it reads from;
//! - the whole picture (a mask, Zone EQ, Dehaze, glitchRx's glitch steps).
//!
//! Working backward from the wanted part, each step after the last
//! whole-picture one says what part of its input it needs. The steps up to
//! that last one run on the whole picture once and are kept (the
//! **prefix**), so while a later step's slider moves only the part is
//! rendered; with no such step, a raw develops just the part from its
//! sensor (rx-raw's `render_part`).
//!
//! **Groups** (0.16.0): a group that blends lays its result over the
//! picture going into its first step, which a part cannot hold for steps
//! that ran on the whole. So a blending group's last step counts as
//! reaching the whole picture: the group runs inside the prefix, and the
//! prefix never ends partway into one.
//!
//! **When it does not apply** (the caller renders the whole, as before): a
//! crop before the steps or a work size (glitchRx projects), so the
//! canvas is not the photo pixel for pixel.

use anyhow::{Result, bail};
use glitchrx_core::Recipe;
use glitchrx_core::group::{Runner, Span};
use glitchrx_core::params::Units;
use glitchrx_core::raster::Raster;
use rx_develop::{Prepared, Reach, Rect};

use super::Bits;
use super::steps::Run;

/// glitchRx's steps that change each pixel on its own, whatever its
/// neighbours, and measure nothing of the picture (checked against their
/// sources at the pinned tag).
const PIXEL_CORE: &[&str] = &["levels", "curves", "hsl", "balance", "invert"];

/// What one step needs of its input for a part of its output.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Need {
    Pixel,
    Margin(usize),
    Warp(rx_develop::geometry::Warp),
    Whole,
}

/// How far a step reaches, on a canvas `full` in size at full resolution.
fn need_of(run: &Run, full: (usize, usize)) -> Need {
    match run {
        Run::Nothing => Need::Pixel,
        Run::Own { tool, mask, .. } => {
            if tool.is_identity() {
                Need::Pixel
            } else if mask.is_some() {
                // A mask is drawn over the whole picture (and may read it).
                Need::Whole
            } else if let Prepared::Warp(w) = tool {
                Need::Warp(*w)
            } else {
                match tool.reach(full, 1.0) {
                    Reach::Pixel => Need::Pixel,
                    Reach::Margin(m) => Need::Margin(m),
                    Reach::Whole => Need::Whole,
                }
            }
        }
        Run::Core(p) => {
            // One window over the whole picture, no mask, no pull.
            let units = Units::full(full.0, full.1);
            let windows = p.placement.windows(&units, p.frame(), p.seed);
            let all = windows.len() == 1 && windows[0] == (0..units.len());
            if PIXEL_CORE.contains(&p.info.id) && p.mask.is_none() && p.pull.is_none() && all {
                Need::Pixel
            } else {
                Need::Whole
            }
        }
    }
}

/// How a part is rendered: the steps up to `prefix` (if any) on the whole
/// picture, then each later step on the part `rects[i]` of its input,
/// making `rects[i + 1]`; the last is the part wanted, in canvas pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub prefix: Option<usize>,
    pub rects: Vec<Rect>,
    needs: Vec<Need>,
    /// The groups that blend, all within the prefix.
    spans: Vec<Span>,
}

impl Plan {
    /// The part of the picture the later steps start from: of the source
    /// (a raw's sensor, a photo's pixels) when there is no prefix, else of
    /// the prefix's picture.
    pub fn start(&self) -> Rect {
        self.rects[0]
    }

    /// The first step run on the part.
    fn first(&self) -> usize {
        self.prefix.map_or(0, |k| k + 1)
    }
}

/// Grow `r` by `m` within a `w` x `h` picture.
fn grow(r: Rect, m: usize, (w, h): (usize, usize)) -> Rect {
    let (x0, y0) = (r.0.saturating_sub(m), r.1.saturating_sub(m));
    let (x1, y1) = ((r.0 + r.2 + m).min(w), (r.1 + r.3 + m).min(h));
    (x0, y0, x1 - x0, y1 - y0)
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
    let mut needs: Vec<Need> = runs.iter().map(|r| need_of(r, full)).collect();
    // A blending group's blend reads the whole picture going into it.
    let spans = recipe.spans_for(full);
    for s in &spans {
        needs[s.end - 1] = Need::Whole;
    }
    let prefix = needs.iter().rposition(|n| *n == Need::Whole);
    let first = prefix.map_or(0, |k| k + 1);
    // Backward from the part wanted: each step's input part.
    let mut rects = vec![want];
    for need in needs[first..].iter().rev() {
        let after = rects[0];
        let before = match need {
            Need::Pixel => after,
            Need::Margin(m) => grow(after, *m, full),
            Need::Warp(warp) => warp.source_rect(after, full),
            Need::Whole => unreachable!("after the last whole-picture step"),
        };
        rects.insert(0, before);
    }
    Some(Plan {
        prefix,
        rects,
        needs,
        spans,
    })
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
fn cut<S: Bits>(part: Raster<S>, from: Rect, r: Rect) -> Raster<S> {
    if from == r {
        return part;
    }
    let (ox, oy) = (r.0 - from.0, r.1 - from.1);
    let bytes = (0..r.3)
        .flat_map(|y| {
            let i = ((oy + y) * from.2 + ox) * 3;
            part.bytes[i..i + r.2 * 3].to_vec()
        })
        .collect();
    Raster {
        width: r.2,
        height: r.3,
        bytes,
    }
}

/// The steps after the prefix on `start`, the part `plan.start()` of their
/// input: the part wanted, as the whole render would have it there.
pub fn finish<S: Bits>(
    runs: &[Run],
    plan: &Plan,
    start: Raster<S>,
    full: (usize, usize),
) -> Result<Raster<S>> {
    if (start.width, start.height) != (plan.rects[0].2, plan.rects[0].3) {
        bail!("the part given is not the part planned");
    }
    let mut part = start;
    let first = plan.first();
    let stop = super::stop::now();
    for (i, run) in runs.iter().enumerate().skip(first) {
        if stop.asked() {
            bail!("nobody waits for this render any more");
        }
        let (from, to) = (plan.rects[i - first], plan.rects[i - first + 1]);
        match plan.needs[i] {
            Need::Warp(warp) => {
                let bytes = warp.apply_part(&part.bytes, from, to, full);
                part = Raster {
                    width: to.2,
                    height: to.3,
                    bytes,
                };
            }
            Need::Pixel | Need::Margin(_) => {
                run.apply_part(
                    &mut part.bytes,
                    part.width,
                    part.height,
                    (from.0, from.1),
                    full,
                )?;
                part = cut(part, from, to);
            }
            Need::Whole => bail!("a whole-picture step after the prefix"),
        }
    }
    Ok(part)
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
        let src = photo(160, 120);
        let full = (src.width, src.height);
        let whole = crate::edit::render(recipe, &src, None, 1.0).unwrap();
        let runs = steps::prepare_for(recipe, full).unwrap();
        let plan = plan(recipe, &runs, full, out).expect("a plan");
        assert_eq!(plan.prefix, prefix, "{recipe:?}");
        let base = super::prefix(&runs, &plan, &src).unwrap();
        let s = plan.start();
        let got = finish(&runs, &plan, base.crop(s.0, s.1, s.2, s.3), full).unwrap();
        // Against the finished picture's own pixels (a result crop moves
        // the part).
        let (ww, wh) = (whole.width, whole.height);
        let want = cut(whole, (0, 0, ww, wh), out);
        assert_eq!(got.bytes, want.bytes, "{recipe:?}");
    }

    #[test]
    fn a_blending_group_runs_inside_the_prefix() {
        let out = (50, 30, 40, 50);
        let mut r = read(format!(
            "{HEAD}{}{}{}",
            step("exposure", "exposure = 0.5\n"),
            step("levels", "black = 20\nwhite = 230\n"),
            step("sharpen", "sharpen = 120\n"),
        ));
        r.groups.push(glitchrx_core::group::Group {
            opacity: 0.5,
            ..Default::default()
        });
        r.steps[0].group = Some(1);
        r.steps[1].group = Some(1);
        // The group's blend needs the picture going into it: the prefix
        // runs through its last step.
        agrees(&r, out, Some(1));
        // A group that does not blend changes nothing in the plan.
        r.groups[0].opacity = 1.0;
        agrees(&r, out, None);
    }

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
