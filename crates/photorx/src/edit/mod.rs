//! Edit mode's engine (SPEC section 15, D-45, D-47).
//!
//! An edit is a setlist: glitchRx's TOML list of steps, replayed on the
//! original photo every time, so the library's file is never touched.
//! glitchRx's own steps (levels, curves, HSL, color balance, invert) run in
//! `glitchrx-core`, pinned to a released glitchRx tag; photoRx's own steps
//! (exposure, ...) run in `rx-develop`, a crate shared with glitchRx
//! (D-48), and the two kinds are taken apart and run in order by `steps`.
//!
//! The page is glitchRx's editor, copied (`web/src/editor/`), and speaks
//! glitchRx's JSON (`dto`): a recipe of steps, each with its effect, seed
//! and settings as text.

pub mod develop;
pub mod downloads;
pub mod dto;
pub mod frame;
pub mod jobs;
pub mod kept;
pub mod lens;
pub mod looks;
pub mod part;
pub mod parts;
pub mod phrx;
pub mod save;
pub mod smush;
pub mod steps;
pub mod stop;

use std::sync::Arc;

use anyhow::{Context, Result, bail};
use glitchrx_core::mask::{Area, Original, Pixels, Reads};
use glitchrx_core::raster::to_8;
use glitchrx_core::raster::{Picture, Raster};
use glitchrx_core::recipe::Recipe;
use image::RgbImage;

/// A sample depth both engines run on: `u8` or `u16` (D-60). glitchRx's
/// steps take its `Sample`, photoRx's tools rx-develop's.
pub trait Bits: glitchrx_core::raster::Sample + rx_develop::Sample {}
impl Bits for u8 {}
impl Bits for u16 {}

use dto::RecipeDto;

/// The tools edit mode offers, in the rail's order: the id, photoRx's name
/// and the group it shows in (D-52: light, color, pixel, geometry).
/// glitchRx's Adjust effects run in `glitchrx-core`, the rest are photoRx's
/// own, in `rx-develop` (D-48).
pub const TOOLS: &[(&str, &str, &str)] = &[
    ("exposure", "Exposure", "light"),
    ("lighting", "Lighting", "light"),
    ("levels", "Levels", "light"),
    ("curves", "Curves", "light"),
    ("detaileq", "Detail EQ", "light"),
    ("dehaze", "Dehaze", "light"),
    ("zoneeq", "Zone EQ", "light"),
    ("graymix", "Gray Mix", "color"),
    ("print", "Print", "light"),
    ("toning", "Toning", "color"),
    ("whitebalance", "White balance", "color"),
    ("hsl", "HSL", "color"),
    ("hueeq", "Hue EQ", "color"),
    ("neutralseq", "Neutrals EQ", "color"),
    ("vibrance", "Vibrance", "color"),
    ("balance", "Color balance", "color"),
    ("channelmixer", "Channel mixer", "color"),
    ("invert", "Invert", "color"),
    ("vignette", "Vignette", "light"),
    ("sharpen", "Sharpen and noise", "pixel"),
    ("grain", "Grain", "pixel"),
    ("lens", "Lens", "pixel"),
    ("retouch", "Retouch", "pixel"),
    ("collage", "Collage", "pixel"),
    ("text", "Text", "pixel"),
    ("shape", "Shape", "pixel"),
];

/// glitchRx's invert has an eighth mode, `samples`, a glitch (the audio
/// effect): photoRx offers the seven color modes only (D-47).
pub(crate) const GLITCH_INVERT: &str = "samples";
/// Invert's mode when the page sends none: photoRx's default.
pub(crate) const INVERT_DEFAULT: &str = "negative";

/// glitchRx's placement settings (where a step lands, in bands): a glitch
/// tool, not offered here.
const PLACEMENT: &[&str] = &["region", "hits", "len"];

/// Refuse what edit mode does not offer: another effect, invert's glitch
/// mode, and painted pulls.
fn check(recipe: &Recipe) -> Result<()> {
    for (i, s) in recipe.steps.iter().enumerate() {
        let n = i + 1;
        // The frame's steps and a raw's settings are put there by photoRx
        // itself (edit::frame, edit::develop).
        if frame::is_frame(&s.effect) || develop::is_develop(&s.effect) {
            continue;
        }
        if !TOOLS.iter().any(|t| t.0 == s.effect) {
            bail!("step {n}: `{}` is not one of edit mode's tools", s.effect);
        }
        if s.effect == "invert" && s.params.get("mode").is_none_or(|m| m == GLITCH_INVERT) {
            bail!("step {n}: invert needs one of its color modes");
        }
        if let Some(k) = PLACEMENT.iter().find(|k| s.params.contains_key(**k)) {
            bail!("step {n}: `{k}` is a glitchRx setting");
        }
        // Masks are any tool's (D-64); painted pulls are a glitch.
        if !s.pull.is_empty() {
            bail!("step {n}: pulls are glitchRx's");
        }
    }
    Ok(())
}

/// The page's recipe as a checked core recipe.
pub fn recipe_of(dto: &RecipeDto) -> Result<Recipe> {
    // A smush's kept steps go through everything below as steps do (the
    // whole edit, as an unsmush gives it), then are split off again.
    let mut recipe = dto.to_recipe()?.unsmushed();
    let smush = dto.to_recipe()?.smush;
    // The frame goes last (edit::frame); frame steps from an older page
    // count when it sends no frame.
    let older = frame::take(&mut recipe);
    frame::put(&mut recipe, &dto.frame.unwrap_or(older));
    // A raw's settings, last of all (edit::develop).
    develop::take(&mut recipe)?;
    if let Some(d) = &dto.develop {
        d.check()?;
        develop::put(&mut recipe, &d.upgraded());
    }
    steps::mark_own(&mut recipe);
    // The page leaves out a setting at its default, and photoRx's default
    // for invert (negative, dto.rs) is not glitchRx's (samples, the glitch
    // mode). Write it out, so the setlist renders the same in glitchRx.
    for s in recipe.steps.iter_mut().filter(|s| s.effect == "invert") {
        s.params
            .entry("mode".to_string())
            .or_insert_with(|| INVERT_DEFAULT.to_string());
    }
    check(&recipe)?;
    steps::validate(&recipe)?; // fail fast with a message naming the step
    if let Some(mut s) = smush {
        let kept = s.jams.len();
        s.jams = recipe.steps.drain(..kept).collect();
        recipe.smush = Some(s);
    }
    Ok(recipe)
}

/// The page's recipe as a setlist, written by glitchRx's own writer, so the
/// file is exactly what glitchRx writes.
pub fn setlist_of(dto: &RecipeDto) -> Result<String> {
    Ok(steps::write(&recipe_of(dto)?))
}

/// A saved setlist back as the page's recipe.
pub fn dto_of(setlist: &str) -> Result<RecipeDto> {
    let mut recipe = steps::read(setlist)?;
    let d = develop::take(&mut recipe)?;
    let f = frame::take(&mut recipe);
    let mut dto = RecipeDto::from_recipe(&recipe);
    dto.frame = (!f.is_level()).then_some(f);
    dto.develop = d.filter(|d| !develop::is_plain(d));
    Ok(dto)
}

/// Whether a recipe leaves the photo as it is: no steps, no crop, no canvas, and a
/// raw's settings as shot. A raw so left exports as a raw DNG (D-60).
pub fn is_untouched(recipe: &Recipe) -> bool {
    recipe.crop.is_none()
        && recipe.smush.is_none()
        && recipe.paper.is_none()
        && recipe.steps.iter().all(|s| develop::is_develop(&s.effect))
        && develop::of(recipe).is_ok_and(|d| d.is_as_shot())
}

/// A short name for a setlist, for cache file names: an edited photo's
/// thumbnails are kept apart from its original ones and from older edits.
pub fn hash(setlist: &str) -> String {
    blake3::hash(setlist.as_bytes()).to_hex()[..12].to_string()
}

/// A picture of either depth run through a recipe at that depth: the
/// photo decides the depth (D-60), 16 bits for a raw or a 16-bit file.
pub fn render_picture(
    recipe: &Recipe,
    original: &Picture,
    job: Option<&jobs::Job>,
    scale: f64,
) -> Result<Picture> {
    Ok(match original {
        Picture::Eight(r) => Picture::Eight(render(recipe, r, job, scale)?),
        Picture::Sixteen(r) => Picture::Sixteen(render(recipe, r, job, scale)?),
    })
}

/// Run a recipe on a picture smaller than the photo (previews,
/// thumbnails) or the photo itself: `photo_long` is the photo's long edge
/// at full size, so tools that reach across pixels (sharpening) work at the
/// photo's scale.
/// From a [`kept::Start`], only the steps that changed run.
pub fn run_picture(
    recipe: &Recipe,
    from: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<Picture> {
    let pic = from.picture();
    let (w, h) = pic.size();
    let long = w.max(h) as f64;
    let scale = photo_long.map_or(1.0, |p| (long / p.max(1) as f64).min(1.0));
    if let Some(start) = from.start()
        && let Some(done) = kept::render(recipe, start, scale).context("rendering the edit")?
    {
        return Ok(done);
    }
    render_picture(recipe, pic, None, scale).context("rendering the edit")
}

/// A picture as 8-bit RGB, for the screen (previews, thumbnails, zoom).
pub fn to_rgb8(pic: Picture) -> Result<RgbImage> {
    let (w, h) = pic.size();
    let bytes = match pic {
        Picture::Eight(r) => r.bytes,
        Picture::Sixteen(r) => glitchrx_core::raster::to_8(&r.bytes),
    };
    RgbImage::from_raw(w as u32, h as u32, bytes).context("picture size")
}

/// The picture a recipe's steps start from: the photo the right way up
/// (quarter turns come before anything else, as a camera's orientation tag
/// would), cropped if the crop comes first; or a smush's picture
/// (edit::smush), made on the photo turned as it was then and turned by
/// what it has turned since. `None` when that picture is not held but its
/// steps are, which make it again; a one-way smush cannot do without it.
fn canvas<S: Bits>(recipe: &Recipe, original: &Raster<S>) -> Result<Option<Raster<S>>> {
    let Some(s) = &recipe.smush else {
        return Ok(Some(match frame::turns_of(recipe) {
            0 => recipe.canvas(original),
            turns => recipe.canvas(&frame::turn_raster(original, turns)),
        }));
    };
    let made = frame::turned_size(
        (original.width, original.height),
        frame::smush_turns_of(recipe),
    );
    let at = recipe.canvas_size(made.0, made.1);
    match smush::canvas(s, at)? {
        Some(c) => Ok(Some(frame::turn_raster(&c, frame::after_smush(recipe)))),
        None if s.kept() => Ok(None),
        None => bail!("the smushed picture is missing: open the project it came from again"),
    }
}

/// The original photo as the masks read it, at the canvas's size: what the
/// first step gets (glitchRx's `Recipe::untouched`). Under a smush that
/// keeps its steps it is still the photo; a one-way smush's picture stands
/// in for it.
fn untouched<S: Bits>(recipe: &Recipe, original: &Raster<S>) -> Result<Arc<Original>> {
    let bare = Recipe {
        smush: recipe.smush.clone().filter(|s| !s.kept()),
        ..recipe.clone()
    };
    let c = canvas(&bare, original)?.context("the original photo is missing")?;
    let area = Area::whole(c.width, c.height);
    Ok(Original::new(area, to_8(&c.bytes)))
}

/// The whole run, as glitchRx's `Recipe::render` does it (crop, steps,
/// finish), with photoRx's steps among glitchRx's, at 8 or 16 bits.
/// `scale` is the original's size as a share of the photo's (see
/// `run_picture`).
pub fn render<S: Bits>(
    recipe: &Recipe,
    original: &Raster<S>,
    job: Option<&jobs::Job>,
    scale: f64,
) -> Result<Raster<S>> {
    let size = frame::turned_size((original.width, original.height), frame::turns_of(recipe));
    let mut canvas = match canvas(recipe, original)? {
        Some(c) => c,
        // A smush whose picture is not held: its kept steps make it again,
        // the way up they made it (the photo as given; the call turns it).
        None => {
            if frame::after_smush(recipe) == 0 {
                return render(&recipe.unsmushed(), original, job, scale);
            }
            let picture = render(&smush::top(recipe, size)?, original, None, scale)?;
            frame::turn_raster(&picture, frame::after_smush(recipe))
        }
    };
    // glitchRx's way of saying so: the size this canvas would be at full
    // size, beside its own (its previews do the same).
    let full = |n: usize| ((n as f64 / scale.clamp(1e-3, 1.0)).round() as usize).max(n);
    let units = glitchrx_core::Units {
        full_width: full(canvas.width),
        full_height: full(canvas.height),
        width: canvas.width,
        height: canvas.height,
    };
    let mut steps = steps::prepare_for(recipe, size)?;
    // Groups that blend: the picture going into a group's first step is
    // held, and its result blended over it after its last (glitchRx's
    // `recipe::run_all`, over photoRx's steps as well as glitchRx's).
    let mut spans = recipe.spans_for(size);
    if steps::reads_original(&steps, &spans) {
        steps::give_original(&mut steps, &mut spans, &untouched(recipe, original)?);
    }
    let mut groups = glitchrx_core::group::Runner::new(&spans);
    let total = steps.len();
    let stop = stop::now();
    let cancel = || stop.asked() || job.is_some_and(|j| j.cancelled());
    for (i, step) in steps.iter().enumerate() {
        if let Some(j) = job {
            j.rendered(i, total);
        }
        groups.before(i, &canvas.bytes);
        step.apply(&mut canvas.bytes, &units, &cancel)?;
        groups.after(i, &mut canvas.bytes, &units, &cancel)?;
        if cancel() {
            bail!("the export was cancelled");
        }
    }
    if let Some(j) = job {
        j.rendered(total, total);
    }
    Ok(recipe.finish(canvas, size))
}

/// Where the recipe's geometry steps (Straighten, Perspective) move each
/// pixel of a `w` x `h` photo, as one matrix from photo pixels to result
/// pixels (D-58), for guided upright and the raw's gray point. The crop
/// screen's page works out the same one itself (rx-ui's `tilt`). The
/// steps' own matrices go from result to photo, the first step's
/// outermost (each reads the picture the one before it made); the
/// product, inverted, goes the other way.
pub fn warp_matrix(recipe: &Recipe, w: usize, h: usize) -> Result<rx_develop::geometry::Mat> {
    use rx_develop::geometry::{IDENTITY, invert, mul};
    let mut m = IDENTITY;
    for step in steps::prepare_for(recipe, (w, h))? {
        if let steps::Run::Own {
            tool: rx_develop::Prepared::Warp(warp),
            ..
        } = step
            && !warp.is_identity()
        {
            m = mul(&m, &warp.sampling(w, h));
        }
    }
    invert(&m).context("the geometry flattens the photo")
}

/// The picture as it reaches step `index` (the steps before it run), at
/// `pic`'s size, as 8-bit RGB: what a step's histogram and color picker
/// read.
pub fn step_input(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<RgbImage> {
    if index > recipe.steps.len() {
        bail!("there is no step {}", index + 1);
    }
    // A group cut in half does not blend: inside a group the picture is
    // its steps' own until its last. The photo keeps its turn.
    let mut before = recipe.upto(index);
    frame::keep_turn(recipe, &mut before);
    to_rgb8(run_picture(&before, pic, photo_long)?)
}

/// The picture as step `index` really receives it: the steps before it
/// on the whole photo, uncropped (photoRx crops the finished picture,
/// D-56) and without the frame, whose steps run last. What a spot on the
/// picture as shown is followed back into (`color_at`), and what a step
/// that measures the picture (Zone EQ's map) measures.
pub fn whole_input(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<RgbImage> {
    let whole = Recipe {
        crop: None,
        crop_result: false,
        ..recipe.clone()
    };
    step_input(&whole, index, pic, photo_long)
}

/// A spot on the picture as shown (shares of the edit's result, after the
/// frame and the crop) followed back to a pixel of the whole photo, `w` x
/// `h`, as a step receives it (`whole_input`).
fn spot_in(recipe: &Recipe, w: usize, h: usize, (x, y): (f64, f64)) -> Result<(usize, usize)> {
    let c = recipe.crop.unwrap_or(glitchrx_core::recipe::Crop {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    });
    let rx = (c.x + x.clamp(0.0, 1.0) * c.w) * w as f64;
    let ry = (c.y + y.clamp(0.0, 1.0) * c.h) * h as f64;
    let m = rx_develop::geometry::invert(&warp_matrix(recipe, w, h)?)
        .ok_or_else(|| anyhow::anyhow!("the frame flattens the photo"))?;
    let z = m[2][0] * rx + m[2][1] * ry + m[2][2];
    let px = (m[0][0] * rx + m[0][1] * ry + m[0][2]) / z;
    let py = (m[1][0] * rx + m[1][1] * ry + m[1][2]) / z;
    if !(0.0..w as f64).contains(&px) || !(0.0..h as f64).contains(&py) {
        bail!("that spot is outside the photo");
    }
    Ok((px as usize, py as usize))
}

/// Whether a step works by zones, and so has a map of them.
pub fn has_zones(effect: &str) -> bool {
    matches!(effect, "zoneeq" | "print")
}

/// The map of zones for step `index`, which must be a Zone EQ (D-67) or a
/// Print: where each pixel of the whole photo sits across its zones, 0 to
/// 1, as the step itself measures it.
pub fn zone_map(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<(usize, usize, Vec<f32>)> {
    let step = recipe
        .steps
        .get(index)
        .filter(|s| has_zones(&s.effect))
        .ok_or_else(|| anyhow::anyhow!("step {} has no zones", index + 1))?;
    let input = whole_input(recipe, index, pic, photo_long)?;
    let (w, h) = (input.width() as usize, input.height() as usize);
    let map = if step.effect == "print" {
        rx_develop::print_map(input.as_raw(), w, h)
    } else {
        rx_develop::zone_map(input.as_raw(), w, h, &steps::tool_settings(step))
            .map_err(|e| anyhow::anyhow!("{e}"))?
    };
    Ok((w, h, map))
}

/// Where a spot on the picture as shown sits across the step's zones, in
/// its curve's units (0 to 255), for the pipette.
pub fn zone_at(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
    spot: (f64, f64),
) -> Result<f64> {
    let (w, h, map) = zone_map(recipe, index, pic, photo_long)?;
    let (x, y) = spot_in(recipe, w, h, spot)?;
    Ok(map[y * w + x] as f64 * 255.0)
}

/// How much of the photo sits in each of `bins` places across the zones:
/// the photo's own zones, drawn behind the step's curve.
pub fn zone_spread(map: &[f32], bins: usize) -> Vec<u32> {
    let mut counts = vec![0u32; bins];
    for &z in map {
        counts[((z.clamp(0.0, 1.0) * bins as f32) as usize).min(bins - 1)] += 1;
    }
    counts
}

/// The step's map as it lies on the stage's picture, a gray PNG (black for
/// the deepest zone, white for white), the frame and crop applied as Show
/// clipped's are (`clip_view`).
pub fn zone_png(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<Vec<u8>> {
    let (w, h, map) = zone_map(recipe, index, pic, photo_long)?;
    let gray: Vec<u8> = map
        .iter()
        .flat_map(|&z| {
            let v = (z.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            [v, v, v]
        })
        .collect();
    // The map was measured on the photo already turned (`whole_input`):
    // only the angle, tilts and crop are left to apply.
    let mut unturned = recipe.clone();
    unturned.steps.retain(|s| !frame::is_turn(&s.effect));
    let (vw, vh, view) = clip_view(
        &unturned,
        &Picture::Eight(Raster::new(w, h, gray)),
        photo_long,
    )?;
    let bytes: Vec<u8> = view.iter().map(|&v| (v * 255.0 + 0.5) as u8).collect();
    let img = image::GrayImage::from_raw(vw as u32, vh as u32, bytes).context("map size")?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// The color reaching step `index` at a spot on the picture as shown
/// (shares of the edit's result, after the frame and the crop), for Hue
/// curves' picker (D-67): the spot followed back through the crop and the
/// frame, as the gray-point picker does, and a 5 x 5 square of `pic`'s
/// pixels around it averaged.
pub fn color_at(
    recipe: &Recipe,
    index: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
    (x, y): (f64, f64),
) -> Result<[u8; 3]> {
    let input = whole_input(recipe, index, pic, photo_long)?;
    let (w, h) = (input.width() as usize, input.height() as usize);
    let (cx, cy) = spot_in(recipe, w, h, (x, y))?;
    let mut sum = [0u32; 3];
    let mut n = 0;
    for yy in cy.saturating_sub(2)..=(cy + 2).min(h - 1) {
        for xx in cx.saturating_sub(2)..=(cx + 2).min(w - 1) {
            let p = input.get_pixel(xx as u32, yy as u32).0;
            for (s, v) in sum.iter_mut().zip(p) {
                *s += v as u32;
            }
            n += 1;
        }
    }
    Ok(sum.map(|s| ((s + n / 2) / n) as u8))
}

/// Counts per level (256 each) for red, green, blue and brightness of an
/// 8-bit picture (a step's input, `step_input`), for the levels and curves
/// editors. As glitchRx measures it (its docs.rs): brightness is Rec. 709
/// in integer weights.
pub fn histogram_of(input: &RgbImage) -> [Vec<u32>; 4] {
    let mut h: [Vec<u32>; 4] = std::array::from_fn(|_| vec![0; 256]);
    for p in input.as_raw().chunks_exact(3) {
        h[0][p[0] as usize] += 1;
        h[1][p[1] as usize] += 1;
        h[2][p[2] as usize] += 1;
        let l = (2126 * p[0] as u32 + 7152 * p[1] as u32 + 722 * p[2] as u32 + 5000) / 10000;
        h[3][l as usize] += 1;
    }
    h
}

/// Whose mask the mask view shows: a step's (its index, from 0) or a
/// group's (its number, from 1), as glitchRx's `MaskOf`.
#[derive(Debug, Clone, Copy)]
pub enum MaskOf {
    Step(usize),
    Group(usize),
}

/// A step's (or a group's) mask as it shows while it is painted
/// (glitchRx's mask view, D-64): how much it covers each pixel, 0 to 1, over the picture as it
/// reaches the step, cut by the crop as the finished picture is, so it
/// lies exactly on the stage's picture. Parts switched off are left out,
/// the whole mask is shown even while switched off; a step without a mask
/// covers everything. The frame (turn and tilts) is not applied: while a
/// mask is painted on a turned photo the page shows it without its frame
/// and crop and sends neither (D-64).
pub fn mask_view(
    recipe: &Recipe,
    which: MaskOf,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
) -> Result<(usize, usize, Vec<f32>)> {
    // A group's mask reads the picture going into its first step, as its
    // blend does (glitchrx_core::group::Span).
    let (index, mask) = match which {
        MaskOf::Step(index) => {
            let step = recipe
                .steps
                .get(index)
                .ok_or_else(|| anyhow::anyhow!("there is no step {}", index + 1))?;
            (index, step.mask.as_ref())
        }
        MaskOf::Group(g) => {
            let group = g.checked_sub(1).and_then(|i| recipe.groups.get(i));
            let first = recipe.steps.iter().position(|s| s.group == Some(g));
            let (Some(group), Some(first)) = (group, first) else {
                bail!("there is no group {g} with steps");
            };
            (first, group.mask.as_ref())
        }
    };
    // The steps before it, on the whole photo: photoRx crops last (D-56).
    // The photo keeps its turn.
    let mut before = Recipe {
        crop: None,
        crop_result: false,
        ..recipe.upto(index)
    };
    frame::keep_turn(recipe, &mut before);
    let input = to_rgb8(run_picture(&before, pic, photo_long)?)?;
    let (w, h) = (input.width() as usize, input.height() as usize);
    let coverage = match mask {
        Some(m) => {
            let m = recipe.lists().resolve(m)?.as_drawn();
            let original = match pic.picture() {
                _ if !m.reads_original() => None,
                Picture::Eight(r) => Some(untouched(&before, r)?),
                Picture::Sixteen(r) => Some(untouched(&before, r)?),
            };
            let area = Area::whole(w, h);
            let reads = Reads {
                step: Some(Pixels::new(area, input.as_raw())),
                original: original.as_deref(),
            };
            m.render_area(area, reads, glitchrx_core::recipe::NEVER)?
        }
        None => vec![1.0; w * h],
    };
    Ok(match recipe.result_rect(w, h) {
        Some((x, y, rw, rh)) => {
            let rows = coverage.chunks_exact(w).skip(y).take(rh);
            (
                rw,
                rh,
                rows.flat_map(|row| &row[x..x + rw]).copied().collect(),
            )
        }
        None => (w, h, coverage),
    })
}

/// One of a Collage step's pieces (its number in the setlist), cut out of the
/// picture as it reaches the step, for the page to drag about (glitchRx's
/// `Collage::cutout`): where it lies,
/// as shares of the whole photo (x, y, w, h), and a PNG of it, as large as it
/// is on `pic`, or on a photo `long` pixels on its long edge if that is less:
/// a big one is many megabytes for a phone to fetch. None while its outline covers nothing. Its copies change
/// nothing here.
pub fn cutout(
    recipe: &Recipe,
    index: usize,
    piece: usize,
    pic: &impl kept::Source,
    photo_long: Option<u32>,
    long: Option<u32>,
) -> Result<Option<([f64; 4], Vec<u8>)>> {
    let step = recipe
        .steps
        .get(index)
        .with_context(|| format!("there is no step {}", index + 1))?;
    // As a mask's view: the steps before it, on the whole photo.
    let mut before = Recipe {
        crop: None,
        crop_result: false,
        ..recipe.upto(index)
    };
    frame::keep_turn(recipe, &mut before);
    let input = to_rgb8(run_picture(&before, pic, photo_long)?)?;
    let (w, h) = (input.width() as usize, input.height() as usize);
    // The step alone, made ready: its pieces and outlines looked up.
    let alone = Recipe {
        steps: vec![step.clone()],
        ..before.clone()
    };
    let runs = steps::prepare_for(&alone, (w, h))?;
    let Some(steps::Run::Core(run)) = runs.first() else {
        bail!("step {} is not a collage", index + 1);
    };
    let collage = run
        .collage
        .as_ref()
        .with_context(|| format!("step {} has no pieces", index + 1))?;
    let original = match pic.picture() {
        _ if !collage.reads_original() => None,
        Picture::Eight(r) => Some(untouched(&before, r)?),
        Picture::Sixteen(r) => Some(untouched(&before, r)?),
    };
    let cut = collage.cutout(
        piece,
        input.as_raw(),
        (w, h),
        original.as_deref(),
        glitchrx_core::recipe::NEVER,
    )?;
    let Some((area, mut rgba)) = cut else {
        return Ok(None);
    };
    // The photo is still there under what is clear: out with it, or a small
    // piece is as big a file as the whole photo.
    for px in rgba.chunks_exact_mut(4).filter(|px| px[3] == 0) {
        px.fill(0);
    }
    let img = image::RgbaImage::from_raw(area.w as u32, area.h as u32, rgba)
        .context("the piece's size")?;
    let img = match long {
        Some(long) if (long as usize) < w.max(h) => {
            let k = long as f64 / w.max(h) as f64;
            let side = |v: usize| ((v as f64 * k).round() as u32).max(1);
            shrink_clear(&img, side(area.w), side(area.h))
        }
        _ => img,
    };
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    let place = [
        area.x as f64 / w as f64,
        area.y as f64 / h as f64,
        area.w as f64 / w as f64,
        area.h as f64 / h as f64,
    ];
    Ok(Some((place, out.into_inner())))
}

/// A picture with transparency made smaller. Each pixel counts by how solid it
/// is: averaged plainly, the black of the clear ones darkens the edges.
fn shrink_clear(img: &image::RgbaImage, w: u32, h: u32) -> image::RgbaImage {
    let of = |f: &dyn Fn([u8; 4]) -> [u8; 3]| {
        let px = img.pixels().flat_map(|p| f(p.0)).collect();
        let whole = RgbImage::from_raw(img.width(), img.height(), px).expect("the same size");
        crate::media::shrink_exact(&whole, w, h)
    };
    let solid = of(&|[r, g, b, a]| [r, g, b].map(|v| ((v as u16 * a as u16 + 127) / 255) as u8));
    let alpha = of(&|[.., a]| [a; 3]);
    image::RgbaImage::from_fn(solid.width(), solid.height(), |x, y| {
        let a = alpha.get_pixel(x, y).0[0];
        let full = |v: u8| ((v as u32 * 255 + a as u32 / 2) / (a as u32).max(1)).min(255) as u8;
        let [r, g, b] = solid.get_pixel(x, y).0.map(full);
        image::Rgba(if a == 0 { [0; 4] } else { [r, g, b, a] })
    })
}

/// The raw's clipped areas as they lie on the stage's picture (D-67, Show
/// clipped): `clipped` (rx-raw's map, at the preview's size) moved by the
/// frame's steps and cut by the crop as the finished picture is, the
/// other steps left out. How much each pixel is clipped, 0 to 1.
pub fn clip_view(
    recipe: &Recipe,
    clipped: &Picture,
    photo_long: Option<u32>,
) -> Result<(usize, usize, Vec<f32>)> {
    let frame = Recipe {
        steps: recipe
            .steps
            .iter()
            .filter(|s| frame::is_frame(&s.effect))
            .cloned()
            .collect(),
        ..recipe.clone()
    };
    let img = to_rgb8(run_picture(&frame, clipped, photo_long)?)?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let coverage = img
        .as_raw()
        .chunks_exact(3)
        .map(|p| p[0] as f32 / 255.0)
        .collect();
    Ok((w, h, coverage))
}

/// A mask view as a PNG to lay over the picture: `tint` everywhere, the
/// coverage as its alpha (glitchRx's `mask_png`).
pub fn mask_png(w: usize, h: usize, coverage: &[f32], tint: [u8; 3]) -> Result<Vec<u8>> {
    let mut rgba = Vec::with_capacity(w * h * 4);
    for &c in coverage {
        let a = (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        rgba.extend_from_slice(&[tint[0], tint[1], tint[2], a]);
    }
    let img = image::RgbaImage::from_raw(w as u32, h as u32, rgba).context("mask size")?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raster_of(img: RgbImage) -> Raster {
        let (w, h) = img.dimensions();
        Raster::new(w as usize, h as usize, img.into_raw())
    }

    /// A recipe on an 8-bit picture, as the app runs it.
    fn run_image(recipe: &Recipe, img: RgbImage, photo_long: Option<u32>) -> Result<RgbImage> {
        to_rgb8(run_picture(
            recipe,
            &Picture::Eight(raster_of(img)),
            photo_long,
        )?)
    }

    /// A setlist header, as glitchRx 0.4.2 writes it.
    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    /// Render a setlist on a raster: crop, then every step in order.
    fn render(setlist: &str, original: &Raster) -> Result<Raster> {
        let recipe = steps::read(setlist).context("reading the edit")?;
        super::render(&recipe, original, None, 1.0).context("rendering the edit")
    }

    fn gray(levels: &[u8]) -> Raster {
        let bytes = levels.iter().flat_map(|&v| [v, v, v]).collect();
        Raster::new(levels.len(), 1, bytes)
    }

    #[test]
    fn a_negative_flips_every_value() {
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n"
        );
        let out = render(&setlist, &gray(&[0, 64, 200, 255])).unwrap();
        assert_eq!(
            out.bytes,
            [255, 255, 255, 191, 191, 191, 55, 55, 55, 0, 0, 0]
        );
    }

    #[test]
    fn levels_stretch_and_steps_run_in_order() {
        // Levels pull 50..200 out to 0..255; the invert after it flips that.
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"levels\"\neffect_version = 2\nseed = 1\nblack = 50\nwhite = 200\n\
             \n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 2\nmode = \"negative\"\n"
        );
        let out = render(&setlist, &gray(&[50, 200])).unwrap();
        assert_eq!(out.bytes, [255, 255, 255, 0, 0, 0]);
    }

    #[test]
    fn the_original_is_not_changed() {
        let photo = gray(&[10, 20]);
        let setlist = format!(
            "{HEAD}\n[[step]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n"
        );
        render(&setlist, &photo).unwrap();
        assert_eq!(photo.bytes, [10, 10, 10, 20, 20, 20]);
    }

    #[test]
    fn a_broken_setlist_is_an_error_not_a_panic() {
        assert!(render("not a setlist", &gray(&[0])).is_err());
    }

    fn dto(json: &str) -> RecipeDto {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn only_a_photo_left_as_it_is_is_untouched() {
        let r = |json: &str| recipe_of(&dto(json)).unwrap();
        assert!(is_untouched(&r(r#"{"steps": []}"#)));
        // Raw settings as shot (written or not) change nothing.
        assert!(is_untouched(&r(r#"{"steps": [], "develop": {}}"#)));
        assert!(!is_untouched(&r(
            r#"{"steps": [], "develop": {"exposure": 0.5}}"#
        )));
        assert!(!is_untouched(&r(
            r#"{"steps": [], "develop": {"temperature": 5000}}"#
        )));
        assert!(!is_untouched(&r(
            r#"{"steps": [{"effect": "sharpen", "seed": "0", "params": {"sharpen": "50"}}]}"#
        )));
        assert!(!is_untouched(&r(
            r#"{"steps": [], "crop": {"x": 0.1, "y": 0.1, "w": 0.5, "h": 0.5}}"#
        )));
    }

    #[test]
    fn the_page_s_recipe_becomes_glitchrx_s_setlist() {
        let r = dto(r#"{"steps": [
            {"effect": "levels", "seed": "1", "params": {"black": "20", "opacity": "0.5"}},
            {"effect": "invert", "seed": "2", "params": {"mode": "hue"}}
        ]}"#);
        let text = setlist_of(&r).unwrap();
        assert!(text.contains("format = \"glitchrx-setlist\""));
        let back = dto_of(&text).unwrap();
        assert_eq!(back.steps.len(), 2);
        assert_eq!(
            back.steps[0].params.get("black").map(String::as_str),
            Some("20")
        );
        render(&text, &gray(&[100])).unwrap();
    }

    #[test]
    fn only_edit_mode_s_tools_pass() {
        assert!(setlist_of(&dto(r#"{"steps": [{"effect": "echo", "seed": "1"}]}"#)).is_err());
        let glitch =
            r#"{"steps": [{"effect": "invert", "seed": "1", "params": {"mode": "samples"}}]}"#;
        assert!(setlist_of(&dto(glitch)).is_err());
        assert!(
            setlist_of(&dto(
                r#"{"steps": [{"effect": "levels", "seed": "1", "params": {"black": "999"}}]}"#
            ))
            .is_err()
        );
        let placed = r#"{"steps": [{"effect": "levels", "seed": "1", "params": {"hits": "4"}}]}"#;
        assert!(setlist_of(&dto(placed)).is_err());
    }

    #[test]
    fn exposure_from_the_page_runs_in_order_with_its_opacity() {
        // A stop up, at half opacity, then a negative: photoRx's step
        // among glitchRx's.
        let r = dto(r#"{"steps": [
            {"effect": "exposure", "seed": "0", "params": {"exposure": "1", "opacity": "0.5"}},
            {"effect": "invert", "seed": "1", "params": {"mode": "negative"}}
        ]}"#);
        let text = setlist_of(&r).unwrap();
        assert!(text.contains("owner = \"photorx\""), "{text}");
        let out = render(&text, &gray(&[118])).unwrap();
        // 118 up a stop is 162; half of that over 118 is 140; inverted, 115.
        assert_eq!(out.bytes, [115, 115, 115]);
        // Back for the page, with its settings.
        let back = dto_of(&text).unwrap();
        assert_eq!(back.steps[0].effect, "exposure");
        assert_eq!(back.steps[0].params["exposure"], "1");
    }

    /// Exposure a stop up, masked to the left half by a rectangle (D-64).
    fn left_half_brighter(off: bool) -> Recipe {
        let off = if off { r#", "off": true"# } else { "" };
        recipe_of(&dto(&format!(
            r#"{{"steps": [{{"effect": "exposure", "seed": "0", "params": {{"exposure": "1"}},
                "mask": {{"op": [{{"shape": "rect", "mode": "add",
                    "center": [0.25, 0.5], "size": [0.5, 1.0]}}]{off}}}}}]}}"#
        )))
        .unwrap()
    }

    /// Which columns of a picture's first row the step changed from `was`.
    fn changed_columns(row: &[u8], was: u8) -> Vec<bool> {
        row.chunks_exact(3).map(|p| p[0] != was).collect()
    }

    #[test]
    fn a_masked_step_changes_only_inside_its_mask() {
        for (w, h) in [(40u32, 10u32), (80, 20)] {
            let img = RgbImage::from_pixel(w, h, image::Rgb([118, 118, 118]));
            let out = run_image(&left_half_brighter(false), img.clone(), None).unwrap();
            let row = &out.as_raw()[..w as usize * 3];
            // A stop up inside (118 to 162), untouched outside; the edge
            // between is anti-aliased, so a column either side is left out.
            let half = w as usize / 2;
            assert!(
                row[..(half - 1) * 3].chunks_exact(3).all(|p| p == [162; 3]),
                "{w}: {row:?}"
            );
            assert!(
                row[(half + 1) * 3..].chunks_exact(3).all(|p| p == [118; 3]),
                "{w}: {row:?}"
            );
            // Switched off, the mask is kept but the step shows everywhere.
            let all = run_image(&left_half_brighter(true), img, None).unwrap();
            assert!(
                changed_columns(&all.as_raw()[..w as usize * 3], 118)
                    .iter()
                    .all(|c| *c)
            );
        }
    }

    #[test]
    fn a_mask_lands_in_the_same_place_at_16_bits() {
        let (w, h) = (40usize, 10usize);
        let pic = Picture::Sixteen(Raster::new16(w, h, vec![118 * 257; w * h * 3]));
        let out = to_rgb8(run_picture(&left_half_brighter(false), &pic, None).unwrap()).unwrap();
        let cols = changed_columns(&out.as_raw()[..w * 3], 118);
        assert!(
            cols[..19].iter().all(|c| *c) && cols[21..].iter().all(|c| !*c),
            "{cols:?}"
        );
    }

    /// A group of two steps, one of photoRx's (exposure) and one of
    /// glitchRx's (invert), blended as one through `blend` (a group's
    /// JSON fields), then a loose step after it.
    fn grouped(blend: &str) -> Recipe {
        recipe_of(&dto(&format!(
            r#"{{"groups": [{{"name": "Wash"{blend}}}],
                "steps": [
                  {{"effect": "exposure", "seed": "0", "params": {{"exposure": "1"}}, "group": 1}},
                  {{"effect": "invert", "seed": "1", "params": {{"mode": "negative"}}, "group": 1}},
                  {{"effect": "exposure", "seed": "2", "params": {{"exposure": "0.5"}}}}]}}"#
        )))
        .unwrap()
    }

    /// The left half, as a mask's JSON.
    const LEFT_HALF: &str = r#", "mask": {"op": [{"shape": "rect", "mode": "add",
        "center": [0.25, 0.5], "size": [0.5, 1.0]}]}"#;

    #[test]
    fn a_masked_group_blends_its_steps_as_one() {
        let (w, h) = (40u32, 10u32);
        let img = RgbImage::from_pixel(w, h, image::Rgb([118, 118, 118]));
        let r = grouped(LEFT_HALF);
        let out = run_image(&r, img.clone(), None).unwrap();
        // Inside the mask: both steps, as if there were no group.
        let mut loose = r.clone();
        loose.groups.clear();
        loose.steps.iter_mut().for_each(|s| s.group = None);
        let all = run_image(&loose, img.clone(), None).unwrap();
        // Outside: only the step after the group.
        let mut after = loose.clone();
        after.steps.drain(..2);
        let none = run_image(&after, img, None).unwrap();
        let px = |i: &RgbImage, x: u32| i.get_pixel(x, h / 2).0;
        assert_eq!(px(&out, 2), px(&all, 2));
        assert_eq!(px(&out, w - 3), px(&none, w - 3));
        assert_ne!(px(&all, 2), px(&none, 2), "the group changes something");
        // The setlist keeps the group: read back, it renders the same.
        let back = steps::read(&steps::write(&r)).unwrap();
        assert_eq!(back.groups.len(), 1);
        assert_eq!(back.steps[0].group, Some(1));
        assert_eq!(back.steps[2].group, None);
        // And so does the page's copy.
        let page = dto_of(&steps::write(&r)).unwrap();
        assert_eq!(page.groups, r.groups);
        let marks: Vec<_> = page.steps.iter().map(|s| s.group).collect();
        assert_eq!(marks, [Some(1), Some(1), None]);
    }

    #[test]
    fn a_smush_through_a_masked_group_renders_as_the_steps_did() {
        let img = RgbImage::from_fn(40, 10, |x, _| image::Rgb([(x * 6) as u8, 118, 200]));
        let src = raster_of(img);
        let whole = grouped(LEFT_HALF);
        let want = super::render(&whole, &src, None, 1.0).unwrap();
        // Smushed through the group (its two steps), the loose step below.
        let top = super::render(&whole.upto(2), &src, None, 1.0).unwrap();
        let mut smushed = whole.clone();
        let kept: Vec<_> = smushed.steps.drain(..2).collect();
        smushed.smush = Some(glitchrx_core::smush::Smush::new(
            std::sync::Arc::new(Picture::Eight(top)),
            2,
            kept,
        ));
        assert_eq!(
            super::render(&smushed, &src, None, 1.0).unwrap().bytes,
            want.bytes
        );
        // The group's mask goes with its kept steps: through the setlist
        // and back, the group is still theirs, and unsmushed it renders
        // the same again.
        let back = steps::read(&steps::write(&smushed)).unwrap();
        let s = back.smush.as_ref().unwrap();
        assert_eq!(
            s.jams.iter().map(|j| j.group).collect::<Vec<_>>(),
            [Some(1), Some(1)]
        );
        assert_eq!(back.groups.len(), 1);
        assert!(back.groups[0].mask.is_some());
        let again = super::render(&back.unsmushed(), &src, None, 1.0).unwrap();
        assert_eq!(again.bytes, want.bytes);
    }

    #[test]
    fn a_group_of_glitchrx_steps_renders_as_glitchrx_renders_it() {
        let r = recipe_of(&dto(
            r#"{"groups": [{"opacity": 0.4}],
                "steps": [
                  {"effect": "levels", "seed": "1", "params": {"black": "50", "white": "200"}, "group": 1},
                  {"effect": "invert", "seed": "2", "params": {"mode": "negative"}, "group": 1},
                  {"effect": "curves", "seed": "3", "params": {"points": "0:0/64:52/192:204/255:255"}}]}"#,
        ))
        .unwrap();
        let src = gray(&[0, 40, 90, 118, 160, 210, 255]);
        let ours = super::render(&r, &src, None, 1.0).unwrap();
        let theirs = r.render(&src).unwrap();
        assert_eq!(ours.bytes, theirs.bytes);
        // And the group did blend: not the plain run.
        let mut loose = r.clone();
        loose.groups.clear();
        loose.steps.iter_mut().for_each(|s| s.group = None);
        assert_ne!(
            ours.bytes,
            super::render(&loose, &src, None, 1.0).unwrap().bytes
        );
    }

    #[test]
    fn a_step_inside_a_group_gets_the_steps_before_it_unblended() {
        let img = RgbImage::from_pixel(40, 10, image::Rgb([118, 118, 118]));
        let pic = Picture::Eight(raster_of(img));
        let r = grouped(LEFT_HALF);
        // Step 2 (the invert) receives step 1's own result all over: the
        // group's blend comes only after its last step.
        let input = step_input(&r, 1, &pic, None).unwrap();
        assert_eq!(input.get_pixel(37, 5).0, [162; 3], "a stop up, mask or not");
        // Step 3 receives the blend.
        let blended = step_input(&r, 2, &pic, None).unwrap();
        assert_eq!(blended.get_pixel(37, 5).0, [118; 3], "outside the mask");
    }

    #[test]
    fn the_mask_view_shows_a_group_s_mask() {
        let img = RgbImage::from_pixel(40, 10, image::Rgb([118, 118, 118]));
        let pic = Picture::Eight(raster_of(img));
        let r = grouped(LEFT_HALF);
        let (w, h, m) = mask_view(&r, MaskOf::Group(1), &pic, None).unwrap();
        assert_eq!(m.len(), w * h);
        let row = &m[(h / 2) * w..(h / 2 + 1) * w];
        assert!(row[2] > 0.9 && row[w - 3] < 0.1, "{row:?}");
        // A step in it has no mask of its own: covered all over.
        let (_, _, step) = mask_view(&r, MaskOf::Step(0), &pic, None).unwrap();
        assert!(step.iter().all(|c| *c == 1.0));
        assert!(mask_view(&r, MaskOf::Group(2), &pic, None).is_err());
    }

    /// Three steps (one of photoRx's, two of glitchRx's), and the same
    /// edit smushed through the first two: the steps rendered on `src`
    /// into its picture, kept unless `one_way`.
    fn smushed_pair(src: &Raster, one_way: bool) -> (Recipe, Recipe) {
        let whole = recipe_of(&dto(r#"{"steps": [
                  {"effect": "exposure", "seed": "0", "params": {"exposure": "0.7"}},
                  {"effect": "invert", "seed": "1", "params": {"mode": "negative"}},
                  {"effect": "levels", "seed": "2", "params": {"black": "30", "white": "220"}}]}"#))
        .unwrap();
        let top = super::render(&whole.upto(2), src, None, 1.0).unwrap();
        let jams = if one_way {
            Vec::new()
        } else {
            whole.steps[..2].to_vec()
        };
        let mut smushed = whole.clone();
        smushed.steps.drain(..2);
        smushed.smush = Some(glitchrx_core::smush::Smush::new(
            std::sync::Arc::new(Picture::Eight(top)),
            2,
            jams,
        ));
        (whole, smushed)
    }

    #[test]
    fn a_smush_turns_with_the_photo_held_made_again_or_one_way() {
        let src = Raster::new(3, 2, (0..18).map(|v| (v * 14) as u8).collect());
        // Smushed the way up the photo was (no turn), then turned once:
        // the picture turns as it is read.
        let (whole, _) = smushed_pair(&src, false);
        let want = frame::turn_raster(&super::render(&whole, &src, None, 1.0).unwrap(), 1);
        let turned = |mut r: Recipe| {
            let mut f = frame::take(&mut r);
            f.turns = 1;
            f.smush_turns = Some(0);
            frame::put(&mut r, &f);
            r
        };
        for one_way in [false, true] {
            let smushed = turned(smushed_pair(&src, one_way).1);
            let got = super::render(&smushed, &src, None, 1.0).unwrap();
            assert_eq!((got.width, got.height), (2, 3));
            assert_eq!(got.bytes, want.bytes, "one-way: {one_way}");
        }
        // Not held, the kept steps make it again the way up they made it.
        let mut bare = turned(smushed_pair(&src, false).1);
        bare.smush.as_mut().unwrap().loaded = Default::default();
        assert_eq!(
            super::render(&bare, &src, None, 1.0).unwrap().bytes,
            want.bytes
        );
        // And the frame says so in the file, read back the same.
        let back = steps::read(&steps::write(&bare)).unwrap();
        assert_eq!(
            (frame::turns_of(&back), frame::smush_turns_of(&back)),
            (1, 0)
        );
    }

    /// Named masks and pieces turn with the photo, a smush's kept steps do
    /// not: made again after a turn, a smushed Collage lies where it did.
    #[test]
    fn a_smushed_collage_made_again_after_a_turn_lies_where_it_did() {
        let src = Raster::new(
            48,
            32,
            (0..48 * 32 * 3).map(|i| (i * 7 % 251) as u8).collect(),
        );
        let whole = recipe_of(&dto(r#"{
            "masks": [
                {"name": "A", "op": [{"shape": "rect", "mode": "add", "center": [0.25, 0.3], "size": [0.3, 0.15], "angle": 20},
                    {"shape": "brush", "mode": "add", "stroke": [{"size": 0.1, "hardness": 1, "points": [0.1, 0.2, 0.3, 0.6]}]}]},
                {"name": "B", "op": [{"shape": "path", "mode": "add", "points": [[0.6, 0.2], [0.9, 0.25, 0.92, 0.4], [0.7, 0.6]]}]}],
            "pieces": [{"mask": 1, "center": [0.25, 0.3], "copy": [{"offset": [0.3, 0.35], "flip": true, "angle": 15}]},
                {"mask": 2, "center": [0.7, 0.35], "copy": [{"offset": [-0.4, 0.2], "scale": 0.8}]}],
            "steps": [{"effect": "collage", "seed": "0", "params": {}, "pieces": [1, 2], "order": [[2, 1], [1, 1]]}]}"#))
        .unwrap();
        let made = super::render(&whole, &src, None, 1.0).unwrap();
        assert_ne!(made.bytes, src.bytes);
        let near = |a: &Raster, b: &Raster| {
            let off = a
                .bytes
                .iter()
                .zip(&b.bytes)
                .filter(|(a, b)| a.abs_diff(**b) > 2);
            (a.width, a.height) == (b.width, b.height) && off.count() * 200 < a.bytes.len()
        };
        for turns in 1..4 {
            let want = frame::turn_raster(&made, turns);
            // Turned, not smushed: the lists follow the photo.
            let mut turned = whole.clone();
            frame::turn_lists(&mut turned, turns, (48, 32));
            frame::set_turns(&mut turned, turns);
            assert!(
                near(&super::render(&turned, &src, None, 1.0).unwrap(), &want),
                "{turns}"
            );
            // Smushed before the turn, its picture not held.
            let mut smushed = turned.clone();
            let kept = smushed.steps.drain(..1).collect();
            smushed.smush = Some(glitchrx_core::smush::Smush {
                loaded: Default::default(),
                ..glitchrx_core::smush::Smush::new(
                    std::sync::Arc::new(Picture::Eight(made.clone())),
                    1,
                    kept,
                )
            });
            let mut f = frame::take(&mut smushed);
            (f.turns, f.smush_turns) = (turns, Some(0));
            frame::put(&mut smushed, &f);
            assert!(
                near(&super::render(&smushed, &src, None, 1.0).unwrap(), &want),
                "smushed, {turns}"
            );
        }
    }

    #[test]
    fn letters_stay_upright_as_the_photo_turns() {
        let mut r = recipe_of(&dto(r#"{"masks": [{"name": "A", "op": [{"shape": "text", "mode": "add",
            "words": "Hi", "font": "anton", "size": 0.2, "at": [0.1, 0.15], "width": 0.3}]}], "steps": []}"#))
        .unwrap();
        let first = r.masks.clone();
        let place = |r: &glitchrx_core::Recipe| match &r.masks[0].ops[0].shape {
            glitchrx_core::mask::Shape::Text(t) => t.clone(),
            s => panic!("{s:?}"),
        };
        let (w, h) = (480.0, 320.0);
        let was = place(&r);
        let half = [was.width * w / 2.0, was.height() * was.size * w / 2.0];
        frame::turn_lists(&mut r, 1, (480, 320));
        // Its middle has gone where the photo under it went.
        let t = place(&r);
        let middle = [t.at[0] * h + half[0], t.at[1] * w + half[1]];
        assert!((middle[0] - (h - (was.at[1] * h + half[1]))).abs() < 1e-6);
        assert!((middle[1] - (was.at[0] * w + half[0])).abs() < 1e-6);
        // Round to where it was.
        frame::turn_lists(&mut r, 3, (320, 480));
        assert!((0..2).all(|i| (place(&r).at[i] - was.at[i]).abs() < 1e-9));
        assert_eq!(first[0].ops.len(), r.masks[0].ops.len());
    }

    /// Canvas: round the finished picture, in the setlist and back, and in
    /// nothing a step reads.
    #[test]
    fn a_canvas_goes_round_the_finished_picture_only() {
        let d = dto(
            r##"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "crop_result": true,
            "paper": {"border": [0.5, 0, 0, 0], "color": "#ff0000"},
            "steps": [{"effect": "invert", "seed": "0", "params": {"mode": "negative"}}]}"##,
        );
        let r = recipe_of(&d).unwrap();
        let src = Raster::new(40, 10, vec![10; 40 * 10 * 3]);
        let out = super::render(&r, &src, None, 1.0).unwrap();
        assert_eq!((out.width, out.height), (30, 10));
        assert_eq!(out.bytes[..3], [255, 0, 0]);
        assert_eq!(out.bytes[29 * 3..30 * 3], [245, 245, 245]);
        let back = dto_of(&setlist_of(&d).unwrap()).unwrap();
        assert_eq!(back.paper, d.paper);
        let pic = Picture::Eight(src);
        for img in [
            step_input(&r, 1, &pic, None).unwrap(),
            whole_input(&r, 1, &pic, None).unwrap(),
        ] {
            assert!(img.pixels().all(|p| p.0 == [245, 245, 245]));
        }
        let only = recipe_of(&dto(
            r##"{"paper": {"border": [0.1, 0.1, 0.1, 0.1], "color": "#ffffff"}, "steps": []}"##,
        ));
        assert!(!is_untouched(&only.unwrap()));
    }

    #[test]
    fn a_smushed_edit_renders_as_its_steps_did() {
        let src = gray(&[0, 30, 64, 118, 160, 200, 255]);
        let (whole, smushed) = smushed_pair(&src, false);
        let want = super::render(&whole, &src, None, 1.0).unwrap();
        assert_eq!(
            super::render(&smushed, &src, None, 1.0).unwrap().bytes,
            want.bytes
        );
        // Its picture not held: the kept steps make it again.
        let mut bare = smushed.clone();
        bare.smush.as_mut().unwrap().loaded = Default::default();
        assert_eq!(
            super::render(&bare, &src, None, 1.0).unwrap().bytes,
            want.bytes
        );
        // One-way and not held: nothing to start from, and it says so.
        let (_, mut one_way) = smushed_pair(&src, true);
        assert_eq!(
            super::render(&one_way, &src, None, 1.0).unwrap().bytes,
            want.bytes
        );
        one_way.smush.as_mut().unwrap().loaded = Default::default();
        let e = super::render(&one_way, &src, None, 1.0).unwrap_err();
        assert!(
            format!("{e:#}").contains("smushed picture is missing"),
            "{e:#}"
        );
        // Smushed is never untouched (a raw would go out as its sensor data).
        assert!(!is_untouched(&smushed));
    }

    #[test]
    fn a_smaller_render_starts_from_the_picture_scaled() {
        let img = RgbImage::from_fn(40, 20, |x, _| image::Rgb([(x * 6) as u8; 3]));
        let src = raster_of(img);
        let (whole, smushed) = smushed_pair(&src, false);
        // A preview-sized render of the photo: the smushed picture is shrunk
        // to it, so the two agree closely, if not to the byte.
        let small = src.resize(20, 10);
        let a = super::render(&whole, &small, None, 0.5).unwrap();
        let b = super::render(&smushed, &small, None, 0.5).unwrap();
        assert_eq!((b.width, b.height), (20, 10));
        let worst = a
            .bytes
            .iter()
            .zip(&b.bytes)
            .map(|(x, y)| x.abs_diff(*y))
            .max();
        assert!(worst.unwrap() <= 12, "{worst:?}");
    }

    #[test]
    fn a_smush_with_photorx_steps_in_it_is_saved_and_read_back() {
        let src = gray(&[10, 118, 240]);
        let (_, smushed) = smushed_pair(&src, false);
        let text = steps::write(&smushed);
        assert!(text.contains("[smush]"), "{text}");
        let back = steps::read(&text).unwrap();
        let s = back.smush.as_ref().unwrap();
        assert_eq!(s.picture, smushed.smush.as_ref().unwrap().picture);
        assert_eq!(s.count, 2);
        let effects: Vec<_> = s.jams.iter().map(|j| j.effect.as_str()).collect();
        assert_eq!(effects, ["exposure", "invert"]);
        assert_eq!(back.steps[0].effect, "levels");
        // The page's copy, and back through the page's recipe again.
        let page = dto_of(&text).unwrap();
        let ps = page.smush.as_ref().unwrap();
        assert_eq!(ps.jams.len(), 2);
        assert_eq!(page.steps.len(), 1);
        let again = recipe_of(&page).unwrap();
        assert_eq!(again.smush.as_ref().unwrap().jams, s.jams);
        assert_eq!(again.steps, back.steps);
    }

    /// A Collage's piece for the page: where it lies on the whole photo, crop
    /// or no crop, with its pixels as they reach the step; copies aside.
    #[test]
    fn a_smaller_cutout_keeps_its_color_to_the_edge() {
        // Half of each new pixel is clear: half as solid, the same color.
        let img = image::RgbaImage::from_fn(8, 4, |x, _| {
            image::Rgba(if x % 2 == 0 {
                [200, 40, 10, 255]
            } else {
                [0; 4]
            })
        });
        for px in shrink_clear(&img, 4, 2).pixels() {
            assert!(px.0[3].abs_diff(128) <= 1, "{px:?}");
            for (v, want) in px.0.into_iter().zip([200, 40, 10]) {
                assert!(v.abs_diff(want) <= 2, "{px:?}");
            }
        }
    }

    #[test]
    fn a_cutout_is_the_piece_as_it_reaches_the_step() {
        let pic = Picture::Eight(raster_of(RgbImage::from_fn(40, 20, |x, y| {
            image::Rgb([x as u8 * 5, y as u8 * 9, 7])
        })));
        let recipe = |op: &str, more: &str| {
            recipe_of(
                &serde_json::from_str(&format!(
                    r#"{{"masks": [{{"name": "Cutout", "op": [{op}]}}],
                        "pieces": [{{"mask": 1, "center": [0.5, 0.5], "copy": [{{"offset": [0.3, 0]}}]}}],
                        {more}
                        "steps": [{{"effect": "invert", "seed": "1", "params": {{"mode": "negative"}}}},
                                  {{"effect": "collage", "seed": "1", "params": {{}}, "pieces": [1]}}]}}"#
                ))
                .unwrap(),
            )
            .unwrap()
        };
        let rect = r#"{"shape": "rect", "mode": "add", "center": [0.25, 0.5], "size": [0.25, 0.25], "angle": 0}"#;
        let crop = r#""crop": {"x": 0.25, "y": 0.25, "w": 0.5, "h": 0.5}, "crop_result": true,"#;
        for more in ["", crop] {
            let (place, png) = cutout(&recipe(rect, more), 1, 1, &pic, None, None)
                .unwrap()
                .unwrap();
            assert_eq!(place, [0.125, 0.25, 0.25, 0.5]);
            let img = image::load_from_memory(&png).unwrap().to_rgba8();
            assert_eq!(img.dimensions(), (10, 10));
            // Pixel (5, 5) of the photo, inverted by the step before.
            let [r, _, _, a] = img.get_pixel(0, 0).0;
            assert!(r.abs_diff(255 - 25) <= 1, "{r}");
            assert_eq!(a, 255);
        }
        // Beside an ellipse, within its box, nothing of the photo is left.
        let round = rect.replace("rect", "ellipse");
        let (_, png) = cutout(&recipe(&round, ""), 1, 1, &pic, None, None)
            .unwrap()
            .unwrap();
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(img.get_pixel(0, 0).0, [0; 4]);
        assert_eq!(img.get_pixel(5, 5).0[3], 255);
        // Asked for smaller, it lies in the same place.
        let (place, png) = cutout(&recipe(rect, ""), 1, 1, &pic, None, Some(20))
            .unwrap()
            .unwrap();
        assert_eq!(place, [0.125, 0.25, 0.25, 0.5]);
        let img = image::load_from_memory(&png).unwrap();
        assert_eq!((img.width(), img.height()), (5, 5));
        // Nothing drawn yet: nothing cut out, and no error.
        assert!(
            cutout(&recipe("", ""), 1, 1, &pic, None, None)
                .unwrap()
                .is_none()
        );
        assert!(cutout(&recipe(rect, ""), 0, 1, &pic, None, None).is_err());
        assert!(cutout(&recipe(rect, ""), 1, 2, &pic, None, None).is_err());
        assert!(cutout(&recipe(rect, ""), 2, 1, &pic, None, None).is_err());
    }

    #[test]
    fn the_mask_view_lies_on_the_cropped_picture() {
        // The left half masked; the right three quarters kept by the crop.
        let mut r = left_half_brighter(false);
        r.crop = Some(glitchrx_core::recipe::Crop {
            x: 0.25,
            y: 0.0,
            w: 0.75,
            h: 1.0,
        });
        r.crop_result = true;
        let pic = Picture::Eight(Raster::new(40, 10, vec![118; 40 * 10 * 3]));
        let (w, h, c) = mask_view(&r, MaskOf::Step(0), &pic, None).unwrap();
        assert_eq!((w, h), (30, 10));
        // Covered over the first ten columns (photo columns 10 to 19), then not.
        assert!(
            c[..9].iter().all(|v| *v > 0.99) && c[11..30].iter().all(|v| *v < 0.01),
            "{c:?}"
        );
        // The picture itself, cut the same way, is as wide.
        let out = run_picture(&r, &pic, None).unwrap();
        assert_eq!(out.size(), (30, 10));
        // A step without a mask shows everywhere; a missing step is an error.
        let plain = recipe_of(&dto(
            r#"{"steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"}}]}"#,
        ))
        .unwrap();
        assert!(
            mask_view(&plain, MaskOf::Step(0), &pic, None)
                .unwrap()
                .2
                .iter()
                .all(|v| *v == 1.0)
        );
        assert!(mask_view(&plain, MaskOf::Step(3), &pic, None).is_err());
        let png = mask_png(2, 1, &[0.0, 1.0], [204, 36, 29]).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }

    #[test]
    fn a_mask_is_saved_with_its_step_and_read_back() {
        let r = dto(
            r#"{"steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"},
            "mask": {"invert": true, "op": [{"shape": "radial", "from": [0.5, 0.5], "to": [0.7, 0.5], "feather": 0.02}]}}]}"#,
        );
        let text = setlist_of(&r).unwrap();
        assert!(
            text.contains("owner = \"photorx\"") && text.contains("radial"),
            "{text}"
        );
        let back = dto_of(&text).unwrap();
        let m = back.steps[0].mask.as_ref().expect("the mask");
        assert!(m.invert);
        assert_eq!(m.ops.len(), 1);
        // And a pull, glitchRx's painted glitch, is still not a photo tool.
        let pulled = r#"{"steps": [{"effect": "exposure", "seed": "0", "params": {"exposure": "1"},
            "pull": [{"size": 0.1, "points": [0.1, 0.1, 0.2, 0.2]}]}]}"#;
        assert!(setlist_of(&dto(pulled)).is_err());
    }

    #[test]
    fn a_smaller_picture_is_sharpened_at_the_photo_s_scale() {
        // A hard edge, sharpened with a radius of 2 photo pixels.
        let r = recipe_of(&dto(
            r#"{"steps": [{"effect": "sharpen", "seed": "0", "params": {"sharpen": "200", "radius": "2"}}]}"#,
        ))
        .unwrap();
        let edge = || {
            let px = (0..40).flat_map(|x| if x < 20 { [100u8; 3] } else { [150; 3] });
            RgbImage::from_raw(40, 1, px.collect()).unwrap()
        };
        let overshoot = |img: RgbImage| img.as_raw()[20 * 3] as i32 - 150;
        // As the photo itself, and as a picture an eighth of its size, where
        // two photo pixels are a quarter of one: barely anything.
        let full = overshoot(run_image(&r, edge(), None).unwrap());
        let small = overshoot(run_image(&r, edge(), Some(320)).unwrap());
        assert!(full > 20 && small < full / 4, "{full} {small}");
    }

    #[test]
    fn straightening_keeps_the_size_and_the_middle() {
        // A picture dark on the left, light on the right, turned 10 degrees
        // and tilted:
        // the same size, the middle row still dark then light, and nothing
        // outside the photo (no black) in the corners.
        let r = recipe_of(&dto(
            r#"{"steps": [{"effect": "straighten", "seed": "0", "params": {"angle": "10"}},
                         {"effect": "perspective", "seed": "0", "params": {"vertical": "20"}}]}"#,
        ))
        .unwrap();
        let (w, h) = (60u32, 40u32);
        let px = (0..w * h).flat_map(|i| if i % w < w / 2 { [60u8; 3] } else { [200; 3] });
        let out = run_image(&r, RgbImage::from_raw(w, h, px.collect()).unwrap(), None).unwrap();
        assert_eq!(out.dimensions(), (w, h));
        let at = |x: u32, y: u32| out.get_pixel(x, y).0[0];
        assert!(at(5, h / 2) < 80 && at(w - 6, h / 2) > 180);
        for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
            assert!(at(x, y) >= 55, "({x}, {y}): {}", at(x, y));
        }
    }

    #[test]
    fn the_warp_matrix_says_where_the_render_puts_a_pixel() {
        // One bright pixel near a corner, turned and tilted: the matrix
        // puts it where the rendered picture has it.
        let r = recipe_of(&dto(
            r#"{"steps": [{"effect": "straighten", "seed": "0", "params": {"angle": "8"}},
                         {"effect": "perspective", "seed": "0", "params": {"vertical": "30"}}]}"#,
        ))
        .unwrap();
        let (w, h) = (120u32, 80u32);
        let (px, py) = (40u32, 30u32);
        let mut img = RgbImage::new(w, h);
        img.put_pixel(px, py, image::Rgb([255, 255, 255]));
        let out = run_image(&r, img, None).unwrap();
        let brightest = out
            .enumerate_pixels()
            .max_by_key(|(_, _, p)| p.0[0])
            .map(|(x, y, _)| (x as f64 + 0.5, y as f64 + 0.5))
            .unwrap();
        let m = warp_matrix(&r, w as usize, h as usize).unwrap();
        let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
        let d = m[2][0] * x + m[2][1] * y + m[2][2];
        let at = (
            (m[0][0] * x + m[0][1] * y + m[0][2]) / d,
            (m[1][0] * x + m[1][1] * y + m[1][2]) / d,
        );
        assert!(
            (at.0 - brightest.0).abs() < 1.5 && (at.1 - brightest.1).abs() < 1.5,
            "matrix {at:?}, render {brightest:?}"
        );
        // Without geometry, nothing moves.
        let none = recipe_of(&dto(r#"{"steps": []}"#)).unwrap();
        assert_eq!(
            warp_matrix(&none, 10, 10).unwrap(),
            rx_develop::geometry::IDENTITY
        );
    }

    #[test]
    fn a_crop_frames_the_finished_picture() {
        // The right half kept, after a negative over the whole photo
        // (D-56: photoRx crops the result).
        let r = recipe_of(&dto(
            r#"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "crop_result": true,
            "steps": [{"effect": "invert", "seed": "1", "params": {"mode": "negative"}}]}"#,
        ))
        .unwrap();
        let (w, h) = (40u32, 10u32);
        let px = (0..w * h).flat_map(|i| if i % w < w / 2 { [0u8; 3] } else { [200; 3] });
        let out = run_image(&r, RgbImage::from_raw(w, h, px.collect()).unwrap(), None).unwrap();
        assert_eq!(out.dimensions(), (w / 2, h));
        assert!(out.pixels().all(|p| p.0 == [55, 55, 55]));
        // Saved and read back, the crop is kept.
        let back = dto_of(&setlist_of(&dto(r#"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "crop_result": true, "steps": []}"#)).unwrap()).unwrap();
        assert_eq!(back.crop.map(|c| c.x), Some(0.5));
        assert!(back.crop_result);
    }

    #[test]
    fn a_new_invert_step_is_a_negative() {
        // As the page sends a step left at its default: no mode at all.
        let fresh = r#"{"steps": [{"effect": "invert", "seed": "1"}]}"#;
        let setlist = setlist_of(&dto(fresh)).unwrap();
        assert!(setlist.contains(r#"mode = "negative""#), "{setlist}");
    }

    #[test]
    fn the_effect_list_is_edit_mode_s() {
        let list = dto::effects();
        let ids: Vec<_> = list.iter().map(|e| e.id).collect();
        assert_eq!(ids, TOOLS.iter().map(|t| t.0).collect::<Vec<_>>());
        // photoRx's own tools under the names rx-develop gives them.
        for t in TOOLS.iter().filter(|t| steps::is_own(t.0)) {
            assert_eq!(rx_develop::lookup(t.0).unwrap().name, t.1);
        }
        let exposure = list.iter().find(|e| e.id == "exposure").unwrap();
        assert_eq!(exposure.group, "light");
        assert_eq!(exposure.params[0].kind, "float");
        let invert = list.iter().find(|e| e.id == "invert").unwrap();
        let mode = invert.params.iter().find(|p| p.name == "mode").unwrap();
        assert_eq!(mode.choices.unwrap().len(), 7);
        assert_eq!(mode.default, "negative");
        assert_eq!(invert.name, "Invert");
        // No word of glitchRx's audio mode.
        assert!(!invert.summary.contains("sample"));
        assert!(!mode.help.contains("sample"));
        // No placement: every setting is the tool's own.
        assert!(list.iter().all(|e| e.params.iter().all(|p| !p.placement)));
    }

    #[test]
    fn a_histogram_measures_what_reaches_the_step() {
        let r = recipe_of(&dto(
            r#"{"steps": [{"effect": "invert", "seed": "1", "params": {"mode": "negative"}}]}"#,
        ))
        .unwrap();
        let img = RgbImage::from_raw(2, 1, vec![0, 0, 0, 0, 0, 0]).unwrap();
        // Before the invert: two black pixels; after it: two white ones.
        let pic = Picture::Eight(raster_of(img));
        let histogram = |i| step_input(&r, i, &pic, None).map(|img| histogram_of(&img));
        assert_eq!(histogram(0).unwrap()[3][0], 2);
        assert_eq!(histogram(1).unwrap()[3][255], 2);
        assert!(histogram(2).is_err());
    }

    #[test]
    fn the_clipped_view_takes_the_crop_but_not_the_steps() {
        // Clipped on the right half; an invert step must not flip it, and
        // a crop to the right half leaves only clipped.
        let img = RgbImage::from_fn(20, 10, |x, _| {
            image::Rgb(if x < 10 { [0; 3] } else { [255; 3] })
        });
        let pic = Picture::Eight(raster_of(img));
        let r = recipe_of(&dto(
            r#"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "crop_result": true,
                "steps": [{"effect": "invert", "seed": "1", "params": {"mode": "negative"}}]}"#,
        ))
        .unwrap();
        let (w, h, c) = clip_view(&r, &pic, None).unwrap();
        assert_eq!((w, h), (10, 10));
        assert!(c.iter().all(|&v| v == 1.0));
    }

    #[test]
    fn zone_eq_s_map_is_read_where_the_spot_is_and_shown_through_the_crop() {
        // Dark left half, light right half; Zone EQ, cropped to the right
        // three quarters.
        let img = RgbImage::from_fn(40, 20, |x, _| {
            image::Rgb(if x < 20 { [40; 3] } else { [200; 3] })
        });
        let pic = Picture::Eight(raster_of(img));
        let r = recipe_of(&dto(
            r#"{"crop": {"x": 0.25, "y": 0, "w": 0.75, "h": 1}, "crop_result": true,
                "steps": [{"effect": "zoneeq", "seed": "0", "params": {"zones": "0:128/255:128"}}]}"#,
        ))
        .unwrap();
        // A sixth across what is shown is the original's 3/8: dark; five
        // sixths across, light.
        let dark = zone_at(&r, 0, &pic, None, (1.0 / 6.0, 0.5)).unwrap();
        let light = zone_at(&r, 0, &pic, None, (5.0 / 6.0, 0.5)).unwrap();
        assert!(dark < 100.0 && light > 200.0, "{dark} {light}");
        // The map as shown has the crop's size.
        let png = zone_png(&r, 0, &pic, None).unwrap();
        let shown = image::load_from_memory(&png).unwrap();
        assert_eq!((shown.width(), shown.height()), (30, 20));
        // Print's own zones, by lightness: gray 40 is in I, gray 200 in VIII.
        let mut print = r.clone();
        print.steps[0].effect = "print".into();
        let zone = |x: f64| zone_at(&print, 0, &pic, None, (x, 0.5)).unwrap() / 25.5;
        assert!((zone(1.0 / 6.0) - 1.6).abs() < 0.3 && (zone(5.0 / 6.0) - 8.1).abs() < 0.3);
        // No step with zones: refused.
        assert!(zone_map(&recipe_of(&dto(r#"{"steps": []}"#)).unwrap(), 0, &pic, None).is_err());
    }

    #[test]
    fn a_color_is_read_at_the_right_place_in_a_cropped_photo() {
        // Four bands, 10 px each: red, green, blue, white. The crop shows
        // the right half (blue, white); a quarter of the way across what
        // is shown is blue, not white.
        let bands = [[200, 0, 0], [0, 200, 0], [0, 0, 200], [250, 250, 250]];
        let img = RgbImage::from_fn(40, 10, |x, _| image::Rgb(bands[x as usize / 10]));
        let pic = Picture::Eight(raster_of(img));
        let r = recipe_of(&dto(
            r#"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "crop_result": true, "steps": []}"#,
        ))
        .unwrap();
        assert_eq!(
            color_at(&r, 0, &pic, None, (0.25, 0.5)).unwrap(),
            [0, 0, 200]
        );
        assert_eq!(
            color_at(&r, 0, &pic, None, (0.75, 0.5)).unwrap(),
            [250, 250, 250]
        );
    }

    #[test]
    fn a_color_is_read_where_it_reaches_the_step() {
        let r = recipe_of(&dto(
            r#"{"steps": [{"effect": "invert", "seed": "1", "params": {"mode": "negative"}}]}"#,
        ))
        .unwrap();
        // Left half blue, right half orange, 20 x 10.
        let img = RgbImage::from_fn(20, 10, |x, _| {
            image::Rgb(if x < 10 {
                [30, 60, 200]
            } else {
                [230, 120, 20]
            })
        });
        let pic = Picture::Eight(raster_of(img));
        assert_eq!(
            color_at(&r, 0, &pic, None, (0.2, 0.5)).unwrap(),
            [30, 60, 200]
        );
        assert_eq!(
            color_at(&r, 0, &pic, None, (0.8, 0.5)).unwrap(),
            [230, 120, 20]
        );
        // After the invert, the left is the blue's negative.
        assert_eq!(
            color_at(&r, 1, &pic, None, (0.2, 0.5)).unwrap(),
            [225, 195, 55]
        );
        // A crop to the right half: its middle is orange.
        let cropped = recipe_of(&dto(
            r#"{"crop": {"x": 0.5, "y": 0, "w": 0.5, "h": 1}, "steps": []}"#,
        ))
        .unwrap();
        assert_eq!(
            color_at(&cropped, 0, &pic, None, (0.5, 0.5)).unwrap(),
            [230, 120, 20]
        );
    }
}
