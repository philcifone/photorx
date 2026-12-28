//! JSON shapes exchanged with the edit-mode page: glitchRx's own, copied
//! from glitchRx v0.4.2 (`crates/glitchrx-serve/src/dto.rs`, D-9), the
//! release photoRx pins, so the editor copied from glitchRx's page talks to
//! photoRx unchanged. photoRx's changes are marked "photoRx:". When the
//! two apps share an editor package (D-48), this moves there.
//!
//! glitchRx's note: the GUI speaks JSON, not TOML. These types translate
//! between the two and keep one quirk out of the frontend: **seeds travel
//! as strings**. A step seed is a full `u64`, and JavaScript numbers lose
//! precision above 2^53, so a seed sent as a JSON number could silently
//! change on the way back.

use std::collections::BTreeMap;

use glitchrx_core::collage::Piece;
use glitchrx_core::effects::{self, EffectInfo, REGISTRY};
use glitchrx_core::group::Group;
use glitchrx_core::mask::{Listed, Mask};
use glitchrx_core::params::Kind;
use glitchrx_core::recipe::Crop;
use glitchrx_core::{Encoding, Recipe, Result, Step};
use serde::{Deserialize, Serialize};

/// A recipe as the GUI holds it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecipeDto {
    /// Recipe-wide sample encoding; a step may override it in its params.
    #[serde(default)]
    pub encoding: Encoding,
    #[serde(default = "one")]
    pub channels: usize,
    /// The canvas the steps run on (see `Recipe::work_size`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_size: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scale_back: bool,
    /// The photo's file name, recorded in saved recipes (`Recipe::source`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The part of the photo kept, as shares of it (see `Recipe::crop`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    /// The crop frames the finished picture (`Recipe::crop_result`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub crop_result: bool,
    /// The paper the finished picture lies on (`Recipe::paper`): Canvas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<glitchrx_core::paper::Paper>,
    /// photoRx: the turn and tilts the crop screen sets (edit::frame).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<super::frame::Frame>,
    /// photoRx: a raw's development settings (edit::develop); none for a
    /// raw as shot, and for every other photo. Settings the page sends
    /// without a version are the current developing's (a setlist's table
    /// without one is version 1's).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "current_develop"
    )]
    pub develop: Option<super::develop::Develop>,
    /// Groups of steps (`Recipe::groups`, glitchRx 0.10.0); a step names
    /// its own with `group`, counted from 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    /// The steps at the top pressed into one picture (`Recipe::smush`,
    /// 0.16.0, edit::smush); `steps` are the steps below it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smush: Option<SmushDto>,
    /// The setlist's named masks and pieces (`[[mask]]`, `[[piece]]`),
    /// which steps and mask parts name by number, from 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masks: Vec<Listed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<Piece>,
    #[serde(default)]
    pub steps: Vec<StepDto>,
}

/// A smush (`glitchrx_core::smush::Smush`): its picture by fingerprint,
/// held by the server; how many steps went in; the kept ones.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SmushDto {
    pub picture: String,
    pub count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jams: Vec<StepDto>,
}

/// The page's raw settings. The page says their version; one from before
/// version 3, still open in a browser, does not, and means version 2 (not
/// 1, as a setlist's bare table does, whose Highlights ran the other way).
fn current_develop<'de, D: serde::Deserializer<'de>>(
    de: D,
) -> std::result::Result<Option<super::develop::Develop>, D::Error> {
    let Some(mut v) = Option::<serde_json::Value>::deserialize(de)? else {
        return Ok(None);
    };
    if let Some(table) = v.as_object_mut() {
        table
            .entry("version")
            .or_insert_with(|| super::develop::UNRECORDED.into());
    }
    serde_json::from_value(v)
        .map(Some)
        .map_err(serde::de::Error::custom)
}

fn one() -> usize {
    1
}

/// The last part of a path-like name (either slash), at most 255 bytes.
fn source_name(s: &str) -> String {
    let name = s.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let mut end = name.len().min(255);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

impl Default for RecipeDto {
    fn default() -> Self {
        RecipeDto {
            encoding: Encoding::default(),
            channels: 1,
            work_size: None,
            scale_back: false,
            source: None,
            crop: None,
            crop_result: false,
            paper: None,
            frame: None,
            develop: None,
            groups: Vec::new(),
            smush: None,
            masks: Vec::new(),
            pieces: Vec::new(),
            steps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StepDto {
    pub effect: String,
    /// Absent means "this build's version" (a step made in the GUI).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_version: Option<u32>,
    pub seed: SeedText,
    /// The jam's own name (D-82); absent shows the effect's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Parameter overrides as text; defaults are omitted. Also carries the
    /// step keys `encoding`, `channels` and `opacity`.
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    /// Where the result shows; absent means everywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Mask>,
    /// A pull step's strokes and pins, in the order made (SPEC 8.2, D-68);
    /// absent for every other step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pull: Vec<glitchrx_core::pull::Mark>,
    /// Pins sent apart, as pages before D-68 did (a tab left open across
    /// an update): read only, and run after the strokes, as they were then.
    #[serde(default, skip_serializing)]
    pub pin: Vec<glitchrx_core::pull::Pin>,
    /// A collage step's pieces, their places in the setlist's `pieces`, from
    /// 1; and how their copies lie, the bottom one first: a piece, and which
    /// of its copies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<[usize; 2]>,
    /// A text step's words (`Step::text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<glitchrx_core::text::Lettering>,
    /// A shape step's shape (`Step::shape`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<glitchrx_core::shape::Drawn>,
    /// The group the step is in (`Step::group`): its place in `groups`,
    /// counted from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<usize>,
}

/// A seed that is written as a JSON string but also accepted as a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedText(pub u64);

impl Serialize for SeedText {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for SeedText {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Num(u64),
            Text(String),
        }
        match Raw::deserialize(d)? {
            Raw::Num(n) => Ok(SeedText(n)),
            Raw::Text(t) => {
                t.trim().parse().map(SeedText).map_err(|_| {
                    serde::de::Error::custom(format!("seed `{t}` is not a whole number"))
                })
            }
        }
    }
}

impl RecipeDto {
    /// The page's steps as core steps (the steps, or a smush's kept ones).
    fn core_steps(steps: &[StepDto]) -> Result<Vec<Step>> {
        steps
            .iter()
            .map(|s| {
                // photoRx: its own tools (rx-develop) are not glitchRx's
                // effects; edit::steps checks them.
                let version = match effects::lookup(&s.effect) {
                    Ok(info) => info.version,
                    Err(e) => super::steps::own_version(&s.effect).ok_or(e)?,
                };
                let mut step = Step {
                    effect: s.effect.clone(),
                    effect_version: s.effect_version.unwrap_or(version),
                    seed: s.seed.0,
                    // Blank means no name of its own.
                    name: s
                        .name
                        .as_deref()
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                        .map(str::to_string),
                    params: s.params.clone(),
                    mask: s.mask.clone(),
                    pull: s
                        .pull
                        .iter()
                        .cloned()
                        .chain(s.pin.iter().cloned().map(Into::into))
                        .collect(),
                    pieces: s.pieces.clone(),
                    order: s.order.clone(),
                    text: s.text.clone(),
                    shape: s.shape.clone(),
                    group: s.group,
                };
                step.upgrade(); // an older step keeps its picture (D-56)
                Ok(step)
            })
            .collect::<Result<Vec<_>>>()
    }

    /// Build and validate a core recipe.
    pub fn to_recipe(&self) -> Result<Recipe> {
        let steps = Self::core_steps(&self.steps)?;
        let smush = match &self.smush {
            Some(s) => Some(glitchrx_core::smush::Smush {
                picture: s.picture.clone(),
                count: s.count,
                jams: Self::core_steps(&s.jams)?,
                loaded: Default::default(),
            }),
            None => None,
        };
        let r = Recipe {
            encoding: self.encoding,
            channels: self.channels,
            work_size: self.work_size,
            scale_back: self.scale_back,
            // A name only: anything with a folder in it is cut to its last part.
            source: self
                .source
                .as_deref()
                .map(source_name)
                .filter(|s| !s.is_empty()),
            crop: self.crop,
            crop_result: self.crop_result,
            paper: self.paper.clone(),
            groups: self
                .groups
                .iter()
                .map(|g| Group {
                    // Blank means no name of its own.
                    name: g
                        .name
                        .as_deref()
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                        .map(str::to_string),
                    ..g.clone()
                })
                .collect(),
            smush,
            masks: self.masks.clone(),
            pieces: self.pieces.clone(),
            steps,
            ..Recipe::default()
        };
        // photoRx: checked by edit::recipe_of (edit::steps::validate), which
        // knows photoRx's own tools as well as glitchRx's.
        Ok(r)
    }

    pub fn from_recipe(r: &Recipe) -> RecipeDto {
        RecipeDto {
            encoding: r.encoding,
            channels: r.channels,
            work_size: r.work_size,
            scale_back: r.scale_back,
            source: r.source.clone(),
            crop: r.crop,
            crop_result: r.crop_result,
            paper: r.paper.clone(),
            frame: None,   // edit::dto_of fills it
            develop: None, // and this
            groups: r.groups.clone(),
            masks: r.masks.clone(),
            pieces: r.pieces.clone(),
            smush: r.smush.as_ref().map(|s| SmushDto {
                picture: s.picture.clone(),
                count: s.count,
                jams: s.jams.iter().map(StepDto::from_step).collect(),
            }),
            steps: r.steps.iter().map(StepDto::from_step).collect(),
        }
    }
}

impl StepDto {
    /// A core step as the page holds it.
    pub fn from_step(s: &Step) -> StepDto {
        StepDto {
            effect: s.effect.clone(),
            effect_version: Some(s.effect_version),
            seed: SeedText(s.seed),
            name: s.name.clone(),
            params: s.params.clone(),
            mask: s.mask.clone(),
            pull: s.pull.clone(),
            pin: Vec::new(),
            pieces: s.pieces.clone(),
            order: s.order.clone(),
            text: s.text.clone(),
            shape: s.shape.clone(),
            group: s.group,
        }
    }
}

/// The effect registry, for building the step editor.
#[derive(Debug, Serialize)]
pub struct EffectDto {
    pub id: &'static str,
    /// photoRx: the tool's plain name (Levels, Color balance), shown where
    /// glitchRx shows the id.
    pub name: &'static str,
    pub version: u32,
    /// Picker section: "audio", "data", "filter", "pixel" or "adjust". Pixel and adjust effects ignore
    /// the encoding and channels.
    pub group: &'static str,
    /// The Audacity effect this one follows.
    pub audacity: &'static str,
    pub summary: &'static str,
    pub details: &'static str,
    /// Draws random numbers inside each window (see `EffectInfo`).
    pub random_within: bool,
    /// A scaled preview cannot match; render exactly when idle.
    pub exact_preview: bool,
    /// Drawn by hand (`pull`): the step holds strokes, has no placement and
    /// no seed, and the GUI edits it in its own mode (SPEC 8.2).
    pub strokes: bool,
    /// What single values of a choice setting do (invert's modes), for
    /// More info: `param`, `value`, `text`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<NoteDto>,
    pub params: Vec<ParamDto>,
    /// How steps from older versions become current (D-56), for recipes
    /// the GUI kept in the browser.
    pub upgrades: Vec<UpgradeDto>,
    /// Tabs that each keep their own values (Color balance, Hue and
    /// saturation, Curves, Levels): the editor shows one tab's settings at
    /// a time and dots the changed ones. As glitchRx's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabs: Option<TabsDto>,
}

#[derive(Debug, Serialize)]
pub struct TabsDto {
    pub names: &'static [&'static str],
    /// The tab whose settings keep their plain names; the others' are
    /// `TAB_NAME`.
    pub master: Option<&'static str>,
    pub params: &'static [&'static str],
    /// Several tabs selected at once, edited together.
    pub multi: bool,
}

#[derive(Debug, Serialize)]
pub struct NoteDto {
    pub param: &'static str,
    pub value: &'static str,
    pub text: &'static str,
}

#[derive(Debug, Serialize)]
pub struct UpgradeDto {
    pub to: u32,
    pub fill: BTreeMap<&'static str, &'static str>,
    /// The old parameter whose choice the values move into, and its
    /// default (`glitchrx_core::effects::IntoTabs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub into_tabs: Option<IntoTabsDto>,
}

#[derive(Debug, Serialize)]
pub struct IntoTabsDto {
    pub by: &'static str,
    pub default: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ParamDto {
    pub name: &'static str,
    /// `int`, `float`, `size`, `region` or `choice`; photoRx's own add
    /// `hue-curve` and `brightness-curve` (rx-develop's curves: across the
    /// hue circle or the brightness, 128 no change).
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<&'static [&'static str]>,
    /// photoRx: text of its own for rx-develop's numbers.
    pub default: std::borrow::Cow<'static, str>,
    pub help: &'static str,
    /// True for the shared placement parameters (`region`, `hits`, `len`),
    /// which the UI tucks away under "placement".
    pub placement: bool,
}

/// photoRx: the effects as glitchRx lists them, for the tools edit mode
/// offers only (`super::TOOLS`), in that order, and invert without its
/// glitch mode (`samples`), a negative first.
pub fn effects() -> Vec<EffectDto> {
    super::TOOLS
        .iter()
        .map(
            |&(id, name, group)| match REGISTRY.iter().find(|e| e.id == id) {
                Some(e) => core_dto(e, name, group),
                None => own_dto(
                    rx_develop::lookup(id).expect("every tool is glitchRx's or photoRx's"),
                    group,
                ),
            },
        )
        .collect()
}

/// photoRx: the tabs of its own tools. The channel mixer's are the channel
/// being made, each with a slider for what goes into it (`blue_green`: the
/// green that goes into the blue).
fn own_tabs(id: &str) -> Option<TabsDto> {
    (id == "channelmixer").then_some(TabsDto {
        names: &["red", "green", "blue"],
        master: None,
        params: &["red", "green", "blue"],
        multi: false,
    })
}

/// photoRx: one of its own tools (rx-develop) as glitchRx lists an effect.
fn own_dto(t: &'static rx_develop::ToolInfo, group: &'static str) -> EffectDto {
    EffectDto {
        id: t.id,
        name: t.name,
        version: t.version,
        group,
        audacity: "",
        summary: t.summary,
        details: t.details,
        random_within: false,
        exact_preview: false,
        strokes: false,
        notes: Vec::new(),
        // Choices first (Lens's From the camera), then numbers, curves
        // and texts (Retouch's spots).
        params: t
            .choices
            .iter()
            .map(|c| ParamDto {
                name: c.name,
                kind: "choice",
                min: None,
                max: None,
                choices: Some(c.choices),
                default: c.choices[0].into(),
                help: c.help,
                placement: false,
            })
            .chain(t.params.iter().map(|p| ParamDto {
                name: p.name,
                kind: if p.int { "int" } else { "float" },
                min: Some(p.min),
                max: Some(p.max),
                choices: None,
                default: p.default.to_string().into(),
                help: p.help,
                placement: false,
            }))
            .chain(t.curves.iter().map(|c| ParamDto {
                name: c.name,
                kind: match c.across {
                    rx_develop::Across::Hue => "hue-curve",
                    rx_develop::Across::Brightness => "brightness-curve",
                    rx_develop::Across::Zones => "zone-curve",
                    rx_develop::Across::Lightness => "print-curve",
                    rx_develop::Across::Detail => "detail-curve",
                },
                min: None,
                max: None,
                choices: None,
                default: rx_develop::FLAT_CURVE.into(),
                help: c.help,
                placement: false,
            }))
            // A hidden text (Lens's profile) is the server's own: not shown.
            .chain(
                t.texts
                    .iter()
                    .filter(|x| x.kind != "hidden")
                    .map(|x| ParamDto {
                        name: x.name,
                        kind: x.kind,
                        min: None,
                        max: None,
                        choices: None,
                        default: "".into(),
                        help: x.help,
                        placement: false,
                    }),
            )
            .collect(),
        upgrades: Vec::new(),
        tabs: own_tabs(t.id),
    }
}

/// glitchRx's effect, for the tools it lends edit mode, with photoRx's name
/// and group (D-52) for it.
fn core_dto(e: &EffectInfo, name: &'static str, group: &'static str) -> EffectDto {
    let own = e.params.len();
    EffectDto {
        id: e.id,
        name,
        version: e.version,
        group,
        audacity: e.audacity,
        // photoRx: invert's words without its audio mode.
        summary: if e.id == "invert" {
            INVERT_SUMMARY
        } else {
            e.summary
        },
        details: e.details,
        random_within: e.random_within,
        exact_preview: e.exact_preview,
        strokes: e.strokes,
        notes: e
            .notes
            .iter()
            .filter(|n| !(e.id == "invert" && n.value == super::GLITCH_INVERT))
            .map(|n| NoteDto {
                param: n.param,
                value: n.value,
                text: n.text,
            })
            .collect(),
        upgrades: e
            .upgrades
            .iter()
            .map(|u| UpgradeDto {
                to: u.to,
                fill: u.fill.iter().copied().collect(),
                into_tabs: u.into_tabs.map(|i| IntoTabsDto {
                    by: i.by,
                    default: i.default,
                }),
            })
            .collect(),
        tabs: e.tabs.map(|t| TabsDto {
            names: t.names,
            master: t.master,
            params: t.params,
            multi: t.multi,
        }),
        // photoRx: the effect's own settings only. glitchRx's
        // placement (region, bands of hits) is a glitch tool;
        // where an edit shows is a mask's job (0.8.0).
        params: e
            .all_params()
            .into_iter()
            .take(own)
            .enumerate()
            .map(|(i, p)| {
                let (kind, min, max, choices) = match p.kind {
                    Kind::Int { min, max } => ("int", Some(min as f64), Some(max as f64), None),
                    Kind::Float { min, max } => ("float", Some(min), Some(max), None),
                    Kind::Size => ("size", None, None, None),
                    Kind::Region => ("region", None, None, None),
                    // photoRx: invert's color modes only.
                    Kind::Choice(_) if e.id == "invert" && p.name == "mode" => {
                        ("choice", None, None, Some(INVERT_MODES))
                    }
                    Kind::Choice(c) => ("choice", None, None, Some(c)),
                    Kind::Set(c) => ("set", None, None, Some(c)),
                    Kind::Curve => ("curve", None, None, None),
                    Kind::EqCurve => ("eq-curve", None, None, None),
                    // glitchRx's Vocoder and the like; photoRx lists none
                    // of them, but the match names every kind as glitchRx's does.
                    Kind::Picture => ("picture", None, None, None),
                    Kind::Sound => ("sound", None, None, None),
                };
                ParamDto {
                    name: p.name,
                    kind,
                    min,
                    max,
                    choices,
                    default: if e.id == "invert" && p.name == "mode" {
                        super::INVERT_DEFAULT.into()
                    } else {
                        p.default.into()
                    },
                    help: if e.id == "invert" && p.name == "mode" {
                        INVERT_MODE_HELP
                    } else {
                        p.help
                    },
                    placement: i >= own,
                }
            })
            .collect(),
    }
}

/// photoRx: invert's summary and mode help, which in glitchRx also speak
/// of the audio (samples) mode it leaves out.
const INVERT_SUMMARY: &str = "Invert the colors, in one of seven ways.";
const INVERT_MODE_HELP: &str = "how the colors are inverted";

/// photoRx: invert's seven color modes (D-47); glitchRx's eighth,
/// `samples`, is the glitch.
const INVERT_MODES: &[&str] = &[
    "negative",
    "linear",
    "value",
    "hue",
    "saturation",
    "lightness",
    "solarize",
];
