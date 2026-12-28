//! photoRx's own steps among glitchRx's (SPEC 15.4, 15.5, D-48).
//!
//! A setlist is glitchRx's format, and glitchRx's reader refuses an effect
//! it does not know. So photoRx's steps (exposure, white balance, ...)
//! travel as ordinary `[[jam]]` entries marked `owner = "photorx"`, and
//! photoRx takes the setlist apart itself: glitchRx's steps go to
//! `glitchrx-core` exactly as glitchRx would read and run them, photoRx's
//! go to `rx-develop`, and the two kinds run in the setlist's order on the
//! same raster.
//!
//! Each photoRx step is held as a `glitchrx_core::Step` all the same (an
//! effect id, a version, settings as text), so glitchRx's writer writes it
//! and a setlist from photoRx reads exactly like one from glitchRx.

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use glitchrx_core::Units;
use glitchrx_core::group::Span;
use glitchrx_core::mask::{Area, Lists, Mask, Original, Shape, composite_at};
use glitchrx_core::recipe::{Cancel, Prepared, Recipe, Step};
use glitchrx_core::{shape, text};

/// The key that marks a step as photoRx's, and its value.
pub const OWNER_KEY: &str = "owner";
pub const OWNER: &str = "photorx";
/// Every step's blend over its input (glitchRx's `opacity`, D-47).
const OPACITY_KEY: &str = "opacity";
/// glitchRx's longest step name (its `recipe::MAX_NAME`, not exported).
const MAX_NAME: usize = 60;

/// Whether the effect is one of photoRx's tools.
pub fn is_own(effect: &str) -> bool {
    rx_develop::lookup(effect).is_some()
        || super::develop::is_develop(effect)
        || super::frame::is_turn(effect)
}

/// The version of a photoRx tool, for a step the page sent without one.
pub fn own_version(effect: &str) -> Option<u32> {
    if super::develop::is_develop(effect) {
        return Some(rx_raw::VERSION);
    }
    if super::frame::is_turn(effect) {
        return Some(1);
    }
    rx_develop::lookup(effect).map(|t| t.version)
}

/// Mark photoRx's steps as photoRx's, so the setlist says whose they are
/// (glitchRx can show them locked without knowing the tool).
pub fn mark_own(recipe: &mut Recipe) {
    for s in recipe.steps.iter_mut().filter(|s| is_own(&s.effect)) {
        s.params.insert(OWNER_KEY.to_string(), OWNER.to_string());
    }
}

/// The recipe without photoRx's steps: what glitchRx itself can read. A
/// smush's kept steps lose theirs too.
fn core_part(recipe: &Recipe) -> Recipe {
    let theirs = |steps: &[Step]| -> Vec<Step> {
        steps
            .iter()
            .filter(|s| !is_own(&s.effect))
            .cloned()
            .collect()
    };
    let mut r = Recipe {
        steps: theirs(&recipe.steps),
        ..recipe.clone()
    };
    if let Some(s) = &mut r.smush {
        s.jams = theirs(&s.jams);
    }
    r
}

/// How a step's result is laid over the picture it got: how much of it,
/// and where.
#[derive(Clone)]
pub struct Over {
    pub opacity: f64,
    /// Where the result shows, its named masks looked up; none (or switched
    /// off): all over.
    pub mask: Option<Mask>,
    /// The original photo, for a mask that reads it ([`give_original`]).
    pub original: Option<Arc<Original>>,
}

impl Over {
    /// True if the result is laid over the input rather than kept whole.
    pub fn blends(&self) -> bool {
        self.mask.is_some() || self.opacity < 1.0
    }

    /// Lay `after` over `before`, both the whole canvas.
    fn lay<S: super::Bits>(
        &self,
        before: &[S],
        after: &mut [S],
        units: &Units,
        cancel: Cancel<'_>,
    ) -> Result<()> {
        // Masks read the picture at 8 bits (a brightness range), so a mask
        // is the same at both depths, as in glitchRx.
        let coverage = match &self.mask {
            Some(m) => Some(m.for_step(
                units.width,
                units.height,
                before,
                self.original.as_deref(),
                cancel,
            )?),
            None => None,
        };
        composite_at(
            before,
            after,
            coverage.as_deref().map(|m| m.as_slice()),
            self.opacity,
        );
        Ok(())
    }
}

/// A step ready to run.
pub enum Run {
    /// glitchRx's, which lays its own result over its input.
    Core(Box<Prepared>),
    /// One of glitchRx's tone tools ([`TONE`]), without its opacity and
    /// mask, which are here: so a part of the picture can run alone.
    Tone { step: Box<Prepared>, over: Over },
    /// One of photoRx's tools (D-64).
    Own {
        tool: rx_develop::Prepared,
        over: Over,
    },
    /// A raw's settings (edit::develop) or the quarter turns
    /// (edit::frame): they shape the picture the steps start from, so
    /// there is nothing to run here.
    Nothing,
}

/// glitchRx's steps that change each pixel on its own, whatever its
/// neighbours, and measure nothing of the picture, words and shapes drawn on
/// it among them (checked against their sources at the pinned tag).
const TONE: &[&str] = &[
    "levels",
    "curves",
    "hsl",
    "balance",
    "invert",
    text::ID,
    shape::ID,
];

impl Run {
    /// Run the step on raster bytes measured by `units`, blending it over
    /// its input through its mask at its opacity, as glitchRx's steps
    /// blend (its `Prepared::apply`).
    pub fn apply<S: super::Bits>(
        &self,
        bytes: &mut [S],
        units: &Units,
        cancel: Cancel<'_>,
    ) -> Result<()> {
        let over = match self {
            Run::Nothing => return Ok(()),
            Run::Core(p) => return Ok(p.apply(bytes, units, cancel)?),
            Run::Own { tool, .. } if tool.is_identity() => return Ok(()),
            Run::Tone { over, .. } | Run::Own { over, .. } => over,
        };
        let before = over.blends().then(|| bytes.to_vec());
        match self {
            Run::Tone { step, .. } => step.apply(bytes, units, cancel)?,
            Run::Own { tool, .. } => {
                // How big this raster is beside the photo, for tools that
                // reach across pixels (a preview is smaller).
                let scale = units.width as f64 / units.full_width.max(1) as f64;
                tool.apply(bytes, units.width, units.height, scale);
            }
            Run::Core(_) | Run::Nothing => unreachable!("returned above"),
        }
        match before {
            Some(before) => over.lay(&before, bytes, units, cancel),
            None => Ok(()),
        }
    }

    /// The step's tool alone, not laid over its input yet, on a part of the
    /// canvas (`width` x `height`, its corner at `at`, of a canvas `full` in
    /// size, at full resolution), for `edit::part`: only for a step that
    /// reaches no further than a margin.
    pub fn apply_part<S: super::Bits>(
        &self,
        bytes: &mut [S],
        width: usize,
        height: usize,
        at: (usize, usize),
        full: (usize, usize),
    ) -> Result<()> {
        match self {
            Run::Nothing => {}
            // Words or a shape, in their place on the whole canvas.
            Run::Tone { step, .. } if step.info.id == text::ID => {
                if let Some(t) = &step.text {
                    t.draw(bytes, &Area::part(full, (at.0, at.1, width, height)));
                }
            }
            Run::Tone { step, .. } if step.info.id == shape::ID => {
                if let Some(d) = &step.shape {
                    d.draw(bytes, &Area::part(full, (at.0, at.1, width, height)));
                }
            }
            // glitchRx's tone tools, whole-picture windows: the part is a
            // picture of its own to them.
            Run::Tone { step, .. } => step.apply(bytes, &Units::full(width, height), &|| false)?,
            Run::Own { tool, .. } => {
                if !tool.is_identity() {
                    tool.apply_part(bytes, width, height, at, full, 1.0);
                }
            }
            Run::Core(p) => bail!("{} cannot run on a part", p.info.id),
        }
        Ok(())
    }

    /// True if its mask or one of its pieces reads the original photo.
    pub fn reads_original(&self) -> bool {
        match self {
            Run::Nothing => false,
            Run::Core(p) => p.reads_original(),
            Run::Tone { over, .. } | Run::Own { over, .. } => {
                over.mask.as_ref().is_some_and(Mask::reads_original)
            }
        }
    }
}

/// True if a step or a group reads the original photo, so it must be made
/// and given ([`give_original`]) before they run.
pub fn reads_original(runs: &[Run], spans: &[Span]) -> bool {
    runs.iter().any(Run::reads_original)
        || spans
            .iter()
            .any(|s| s.mask.as_ref().is_some_and(Mask::reads_original))
}

/// True if a step or a group among them uses one of the setlist's named
/// masks or pieces.
pub fn uses_lists(recipe: &Recipe) -> bool {
    let names = |m: &Option<Mask>| {
        m.iter()
            .flat_map(|m| &m.ops)
            .any(|op| matches!(op.shape, Shape::Mask { .. } | Shape::Piece { .. }))
    };
    let kept = recipe.smush.iter().flat_map(|s| &s.jams);
    recipe
        .steps
        .iter()
        .chain(kept)
        .any(|s| !s.pieces.is_empty() || names(&s.mask))
        || recipe.groups.iter().any(|g| names(&g.mask))
}

/// Hand the original photo (`edit::untouched`), at the size they will run
/// at, to every step and group.
pub fn give_original(runs: &mut [Run], spans: &mut [Span], original: &Arc<Original>) {
    for r in runs {
        match r {
            Run::Nothing => {}
            Run::Core(p) => p.original = Some(original.clone()),
            Run::Tone { over, .. } | Run::Own { over, .. } => {
                over.original = Some(original.clone());
            }
        }
    }
    for s in spans {
        s.original = Some(original.clone());
    }
}

/// A photoRx step's tool settings: without the settings every step has
/// (whose it is, its opacity).
pub(crate) fn tool_settings(step: &Step) -> BTreeMap<String, String> {
    step.params
        .iter()
        .filter(|(k, _)| *k != OWNER_KEY && *k != OPACITY_KEY)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Check one of photoRx's steps and make it ready to run. `frame` moves
/// its mask onto a canvas cropped before the steps (a glitchRx project's
/// crop); photoRx's own crop comes after them, so it has none. `lists` are
/// the setlist's named masks and pieces, which its mask may use.
fn prepare_own(
    step: &Step,
    lists: Lists<'_>,
    frame: Option<&glitchrx_core::mask::Frame>,
) -> Result<Run> {
    if super::develop::is_develop(&step.effect) {
        super::develop::check_step(step)?;
        return Ok(Run::Nothing);
    }
    // The quarter turns' marker: `render` turns the photo before the steps
    // (edit::frame), so there is nothing to run here.
    if super::frame::is_turn(&step.effect) {
        return Ok(Run::Nothing);
    }
    let tool = rx_develop::lookup(&step.effect).ok_or_else(|| {
        anyhow!(
            "`{}` is a photoRx tool this build does not know",
            step.effect
        )
    })?;
    if step.effect_version != tool.version {
        bail!(
            "{} was made with version {}, this build has version {}",
            tool.name,
            step.effect_version,
            tool.version
        );
    }
    if step.params.get(OWNER_KEY).is_some_and(|o| o != OWNER) {
        bail!(
            "{} is photoRx's tool, not {}'s",
            tool.name,
            step.params[OWNER_KEY]
        );
    }
    if let Some(n) = &step.name
        && (n.trim().is_empty() || n.chars().count() > MAX_NAME || n.chars().any(char::is_control))
    {
        bail!("a step's name is one line of at most {MAX_NAME} characters");
    }
    // Painted pulls are a glitch (glitchRx's D-64), not a photo tool.
    if !step.pull.is_empty() {
        bail!("{}: pulls are glitchRx's", tool.name);
    }
    // Checked even while switched off, as glitchRx does.
    let mask = step
        .mask
        .as_ref()
        .map(|m| lists.resolve(m))
        .transpose()
        .map_err(|e| anyhow!("{}: {e}", tool.name))?
        .filter(|m| !m.off)
        .map(|m| match frame {
            Some(f) => m.reframed(f),
            None => m,
        });
    let opacity = step.opacity()?;
    let ready = rx_develop::prepare(&step.effect, &tool_settings(step))?;
    Ok(Run::Own {
        tool: ready,
        over: Over {
            opacity,
            mask,
            original: None,
        },
    })
}

/// Check a whole recipe: glitchRx's steps and settings as glitchRx checks
/// them, photoRx's as `rx-develop` does.
pub fn validate(recipe: &Recipe) -> Result<()> {
    core_part(recipe).validate()?;
    // A smush's kept steps first, numbered as they will be once unsmushed.
    let kept = recipe.smush.iter().flat_map(|s| &s.jams);
    for (i, s) in kept.chain(&recipe.steps).enumerate() {
        if is_own(&s.effect) {
            prepare_own(s, recipe.lists(), None).with_context(|| format!("step {}", i + 1))?;
        }
    }
    Ok(())
}

/// One of glitchRx's steps as photoRx runs it. A tone tool's opacity and
/// mask are lifted out of it; one that works on 16-bit samples itself lays
/// its result over its input just as [`Over`] does.
fn of_core(mut step: Prepared) -> Run {
    let wide = step.sixteen() || [text::ID, shape::ID].contains(&step.info.id);
    if !TONE.contains(&step.info.id) || !wide {
        return Run::Core(Box::new(step));
    }
    let over = Over {
        opacity: std::mem::replace(&mut step.opacity, 1.0),
        mask: step.mask.take(),
        original: None,
    };
    Run::Tone {
        step: Box::new(step),
        over,
    }
}

/// Every step built for a photo of `photo` pixels, in the setlist's order.
pub fn prepare_for(recipe: &Recipe, photo: (usize, usize)) -> Result<Vec<Run>> {
    let mut core = core_part(recipe).prepare_for(photo)?.into_iter();
    let frame = recipe.mask_frame(photo);
    // A crop made after the steps (photoRx's): what a vignette frames.
    let kept = recipe
        .crop
        .filter(|_| recipe.crop_result)
        .map(|c| (c.x, c.y, c.w, c.h));
    recipe
        .steps
        .iter()
        .map(|s| {
            if is_own(&s.effect) {
                let mut run = prepare_own(s, recipe.lists(), frame.as_ref())?;
                if let (
                    Run::Own {
                        tool: rx_develop::Prepared::Vignette(v),
                        ..
                    },
                    Some(area),
                ) = (&mut run, kept)
                {
                    v.within(area);
                }
                Ok(run)
            } else {
                let step = core
                    .next()
                    .expect("one prepared step for each of glitchRx's");
                Ok(of_core(step))
            }
        })
        .collect()
}

/// Read a setlist with photoRx's steps among glitchRx's: photoRx's are
/// taken out, the rest read by glitchRx's own reader (its version checks
/// and upgrades), then photoRx's are put back in their places.
pub fn read(text: &str) -> Result<Recipe> {
    let mut table: toml::Table = toml::from_str(text).context("not a setlist")?;
    // photoRx's frame, kept beside the crop (edit::frame).
    let frame = table
        .remove(super::frame::TABLE)
        .map(super::frame::from_value)
        .transpose()?;
    // A raw's settings (edit::develop).
    let develop = table
        .remove(super::develop::TABLE)
        .map(super::develop::from_value)
        .transpose()?;
    let mut own: Vec<(usize, Step)> = Vec::new();
    for key in ["jam", "step"] {
        let Some(toml::Value::Array(steps)) = table.get_mut(key) else {
            continue;
        };
        let mut kept = Vec::new();
        for (i, v) in std::mem::take(steps).into_iter().enumerate() {
            let marked = v.get(OWNER_KEY).and_then(|o| o.as_str()) == Some(OWNER);
            let known = v.get("effect").and_then(|e| e.as_str()).is_some_and(is_own);
            if marked || known {
                let step: Step = v.try_into().with_context(|| format!("step {}", i + 1))?;
                own.push((i, step));
            } else {
                kept.push(v);
            }
        }
        *steps = kept;
    }
    // And among a smush's kept steps (0.16.0), which glitchRx's reader
    // checks as it checks the rest.
    let mut kept_own: Vec<(usize, Step)> = Vec::new();
    if let Some(toml::Value::Array(jams)) = table
        .get_mut("smush")
        .and_then(|s| s.as_table_mut())
        .and_then(|s| s.get_mut("jam"))
    {
        let mut kept = Vec::new();
        for (i, v) in std::mem::take(jams).into_iter().enumerate() {
            let marked = v.get(OWNER_KEY).and_then(|o| o.as_str()) == Some(OWNER);
            let known = v.get("effect").and_then(|e| e.as_str()).is_some_and(is_own);
            if marked || known {
                let step: Step = v
                    .try_into()
                    .with_context(|| format!("smushed step {}", i + 1))?;
                kept_own.push((i, step));
            } else {
                kept.push(v);
            }
        }
        *jams = kept;
    }
    let rest = toml::to_string(&table).context("re-writing the setlist")?;
    let mut recipe = Recipe::from_toml(&rest)?;
    for (i, step) in own {
        prepare_own(&step, recipe.lists(), None).with_context(|| format!("step {}", i + 1))?;
        recipe.steps.insert(i.min(recipe.steps.len()), step);
    }
    for (i, step) in &kept_own {
        prepare_own(step, recipe.lists(), None)
            .with_context(|| format!("smushed step {}", i + 1))?;
    }
    if let Some(s) = &mut recipe.smush {
        for (i, step) in kept_own {
            s.jams.insert(i.min(s.jams.len()), step);
        }
    }
    // The frame goes last, as steps; an older edit's own frame steps
    // (wherever they were) are taken up into it.
    let older = super::frame::take(&mut recipe);
    super::frame::put(&mut recipe, &frame.unwrap_or(older));
    if let Some(d) = develop {
        super::develop::put(&mut recipe, &d);
    }
    Ok(recipe)
}

/// A recipe as setlist text: glitchRx's writer for the steps, then the
/// frame as its own table (edit::frame). Every setlist photoRx writes
/// (saved edits, projects, exports, cache names) goes through here.
pub fn write(recipe: &Recipe) -> String {
    let mut r = recipe.clone();
    // A raw's settings were checked when they came in; an unreadable step
    // here would be photoRx's own bug, and writes as shot.
    let d = super::develop::take(&mut r).ok().flatten();
    let f = super::frame::take(&mut r);
    // A frame is three plain numbers; writing them cannot fail.
    r.to_toml()
        + &super::frame::to_text(&f).unwrap_or_default()
        + &d.map(|d| super::develop::to_text(&d).unwrap_or_default())
            .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str =
        "format = \"glitchrx-setlist\"\nversion = 10\nencoding = \"u8\"\nchannels = 3\n";

    /// glitchRx's pixelsort has a setting called `order`, as a Collage step
    /// has a list called that: a project with either opens (glitchrx-core
    /// v0.12.0 on; its alphas refused the first).
    #[test]
    fn a_glitchrx_setlist_with_pixelsort_s_order_opens() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"pixelsort\"\neffect_version = 1\nseed = 5\norder = \"descending\"\n"
        );
        let r = read(&text).unwrap();
        assert_eq!(r.steps[0].params["order"], "descending");
        assert_eq!(read(&write(&r)).unwrap(), r);
    }

    /// A step's settings sit beside its own fields in a file (`name`,
    /// `mask`, `order`...), so a setting named as one of them would be lost
    /// or refused, as glitchRx's pixelsort's `order` once was: every setting
    /// of every photoRx tool comes back.
    #[test]
    fn every_setting_of_photorx_s_tools_survives_a_file() {
        for tool in rx_develop::TOOLS {
            let names = (tool.params.iter().map(|p| p.name))
                .chain(tool.curves.iter().map(|c| c.name))
                .chain(tool.choices.iter().map(|c| c.name))
                .chain(tool.texts.iter().map(|t| t.name));
            for name in names {
                let mut r = read(&format!(
                    "{HEAD}\n[[jam]]\neffect = \"{}\"\neffect_version = {}\nseed = 0\nowner = \"photorx\"\n",
                    tool.id, tool.version
                ))
                .unwrap();
                // Straighten and Perspective are read into the frame, which
                // keeps none here; a step of their own is what a file held.
                r.steps.truncate(1);
                if r.steps.is_empty() {
                    continue;
                }
                // Only the file is under test, so any word will do.
                r.steps[0].params.insert(name.into(), "x".into());
                let back: Recipe = toml::from_str(&r.to_toml())
                    .unwrap_or_else(|e| panic!("{} {name}: {e}", tool.id));
                assert_eq!(back.steps, r.steps, "{} {name}", tool.id);
            }
        }
    }

    #[test]
    fn photorx_steps_keep_their_place_among_glitchrx_s() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"invert\"\neffect_version = 2\nseed = 1\nmode = \"negative\"\n\
             \n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\nexposure = 1.5\n\
             \n[[jam]]\neffect = \"levels\"\neffect_version = 2\nseed = 3\nblack = 10\n"
        );
        let r = read(&text).unwrap();
        let ids: Vec<_> = r.steps.iter().map(|s| s.effect.as_str()).collect();
        assert_eq!(ids, ["invert", "exposure", "levels"]);
        validate(&r).unwrap();
        // Written back by glitchRx's writer, it reads the same.
        let again = read(&r.to_toml()).unwrap();
        assert_eq!(again.steps, r.steps);
        assert!(r.to_toml().contains("owner = \"photorx\""));
    }

    #[test]
    fn an_unknown_photorx_tool_is_refused_by_name() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"glow\"\neffect_version = 1\nseed = 0\nowner = \"photorx\"\n"
        );
        let e = format!("{:#}", read(&text).unwrap_err());
        assert!(e.contains("photoRx tool this build does not know"), "{e}");
        let bad = format!(
            "{HEAD}\n[[jam]]\neffect = \"exposure\"\neffect_version = 1\nseed = 0\nexposure = 12\n"
        );
        assert!(read(&bad).is_err());
    }

    /// glitchrx-core 0.11.0's tabs: an older Color balance or Hue and
    /// saturation step read by photoRx moves into the tab it targeted, and
    /// the setlist is written back as version 14.
    #[test]
    fn an_old_tabbed_step_moves_into_its_tab() {
        let text = format!(
            "{HEAD}\n[[jam]]\neffect = \"balance\"\neffect_version = 2\nseed = 0\ntones = \"shadows\"\nred = 10\n\
             \n[[jam]]\neffect = \"hsl\"\neffect_version = 2\nseed = 0\nrange = \"reds+blues\"\nsaturation = 30\n"
        );
        let r = read(&text).unwrap();
        let p = |i: usize, k: &str| r.steps[i].params.get(k).map(String::as_str);
        assert_eq!(p(0, "shadows_red"), Some("10"));
        assert_eq!((p(0, "tones"), p(0, "red")), (None, None));
        assert_eq!(p(1, "reds_saturation"), Some("30"));
        assert_eq!(p(1, "blues_saturation"), Some("30"));
        assert_eq!(p(1, "range"), None);
        assert!(write(&r).contains("version = 14"));
    }

    /// A raw's setlist as glitchRx 0.7.0 writes it (version 12, its
    /// `[develop]` table, a glitch step), as written by its command line.
    #[test]
    fn a_glitchrx_0_7_raw_setlist_keeps_its_develop_settings() {
        let text = "format = \"glitchrx-setlist\"\nversion = 12\nencoding = \"u8\"\n\
                    channels = 1\ndepth = 16\nsource = \"DSCF0734.RAF\"\n\n\
                    [develop]\nversion = 1\ntemperature = 4800.0\nexposure = 0.5\n\n\
                    [[jam]]\neffect = \"echo\"\neffect_version = 1\nseed = 627405149472732430\n";
        let r = read(text).unwrap();
        let d = super::super::develop::of(&r).unwrap();
        assert_eq!((d.temperature, d.exposure), (Some(4800.0), 0.5));
        assert_eq!(r.steps.iter().filter(|s| s.effect == "echo").count(), 1);
    }
}
