// Shapes shared with the server (see crates/glitchrx-serve/src/dto.rs).

export type ParamKind = 'int' | 'float' | 'size' | 'region' | 'choice' | 'set' | 'curve' | 'eq-curve' | 'hue-curve' | 'brightness-curve' | 'zone-curve' | 'detail-curve' | 'spots';

export interface ParamInfo {
  name: string;
  kind: ParamKind;
  min?: number;
  max?: number;
  choices?: string[];
  default: string;
  help: string;
  /** Shared placement parameter (region, hits, len). */
  placement: boolean;
}

/** Picker section. Pixel effects work on whole pixels: no encoding or channels. */
// photoRx: its tool groups (D-52): light, color, pixel, geometry.
export type EffectGroup = 'audio' | 'data' | 'filter' | 'pixel' | 'adjust' | 'light' | 'color' | 'geometry';

/** What one value of a choice setting does; More info shows the one picked. */
export interface ChoiceNote {
  param: string;
  value: string;
  text: string;
}

export interface EffectInfo {
  id: string;
  /** photoRx: the tool's plain name (Color balance), shown for the id. */
  name?: string;
  group: EffectGroup;
  version: number;
  summary: string;
  details: string;
  /** What single values of a choice setting do (invert's modes, D-84). */
  notes?: ChoiceNote[];
  /** The Audacity effect this one follows. */
  audacity: string;
  /** Draws random numbers inside each window, so the seed matters even with hits=0. */
  random_within: boolean;
  /** A scaled preview cannot match the export; render exactly when idle. */
  exact_preview: boolean;
  /** Drawn by hand (pull): strokes instead of placement and seed (D-64). */
  strokes?: boolean;
  params: ParamInfo[];
  /** How steps from older versions become current (D-56), oldest first. */
  upgrades?: Upgrade[];
  /** Tabs that each keep their own values (Color balance, Hue and
   *  saturation, Curves, Levels); see lib/tabs.ts. */
  tabs?: Tabs;
}

/** How a step from an older version becomes current. The server upgrades
 *  every step before the page sees it; this is the registry's word only. */
export interface Upgrade {
  to: number;
  fill: Record<string, string>;
  /** The old choice (`tones`, `range`, `channel`) whose tab the values move into. */
  into_tabs?: { by: string; default: string };
}

/** An adjustment's tabs: the master's settings under their plain names,
 *  the others' as `TAB_NAME` (`shadows_red`, `reds_hue`, `red_points`). */
export interface Tabs {
  names: string[];
  master: string | null;
  params: string[];
  /** Several tabs selected at once, edited together (Hue and saturation's colors). */
  multi: boolean;
}

export interface DocInfo {
  id: string;
  name: string;
  /** Root-relative path when opened from the server; null for uploads. */
  path: string | null;
  /** Upright size in pixels. */
  width: number;
  height: number;
  format: 'jpeg' | 'png' | 'tiff';
  /** EXIF orientation that was applied (1 = none). */
  orientation: number;
  has_icc: boolean;
  /** The color profile's name, if it has one. */
  profile: string | null;
  /** An AVIF export keeps these colors (no profile, sRGB or Display P3). */
  avif_keeps_profile: boolean;
  file_len: number;
  /** Raw RGB bytes the effects work on. */
  raw_len: number;
  /** Recipes on the server made on this photo, newest first. */
  recipes?: SavedRecipe[];
  /** Opened from a project (.glrx): its file name; `name` is the original's. */
  project?: string | null;
  /** The project's recipe, when one was just opened. */
  recipe?: RecipeDto;
}

/** A recipe file in the library or export folder on the server. */
export interface SavedRecipe {
  place: 'library' | 'export';
  /** Relative to that folder. */
  path: string;
  name: string;
  /** Seconds since 1970. */
  modified: number;
  /** The photo it was made on, when the recipe says. */
  source: string | null;
}

/** A sample encoding (Audacity's Import Raw Data choices). */
export interface EncodingInfo {
  id: string;
  /** Bytes per sample. */
  bytes: number;
  describe: string;
}

export interface ServerConfig {
  /** Running in the desktop app: native Open and Save dialogs. */
  desktop: boolean;
  /** Saved presets are available on this server. */
  presets: boolean;
  /** The Settings sheet can choose library and export folders. */
  settings: boolean;
  version: string;
  /** The page build the server serves now (empty without one). */
  build?: string;
  browse: boolean;
  root_name: string | null;
  max_preview_side: number;
  encodings: EncodingInfo[];
}

/**
 * How many interleaved channels the samples form: mono, stereo, or three
 * (with 8-bit samples, one per color, so R, G and B are processed alone).
 */
export type Channels = 1 | 2 | 3;

/** How a mask operation combines with the mask so far. */
export type MaskMode = 'add' | 'subtract' | 'intersect';

/** One stroke of a brush component. */
export interface Stroke {
  /** Take back this brush's own paint instead of adding to it. */
  erase?: boolean;
  /** Diameter as a share of the picture's longer side. */
  size: number;
  hardness: number;
  /** Flat x, y list, as fractions of the picture. */
  points: number[];
}

/**
 * One mask component (see crates/glitchrx-core/src/mask.rs). Positions are
 * fractions of the picture (x of the width, y of the height); sizes are
 * fractions of its longer side.
 */
export type MaskOp = MaskCommon &
  (
    | { shape: 'brush'; stroke: Stroke[] }
    | { shape: 'linear'; from: [number, number]; to: [number, number] }
    /** A circle: centre `from`, edge through `to`. Hard-edged unless `hardness` < 1. */
    | { shape: 'radial'; from: [number, number]; to: [number, number]; hardness?: number }
    /** A rectangle: centre (fractions), size (shares of the longer side), clockwise turn in degrees. */
    | { shape: 'rect'; center: [number, number]; size: [number, number]; angle?: number }
    /** A closed pen outline: [x, y] corners and [x, y, hx, hy] smooth points (see lib/shapes.ts). */
    | { shape: 'path'; points: number[][] }
    | { shape: 'brightness'; low: number; high: number; soft: number }
  );

/** What every mask component has besides its shape. */
export interface MaskCommon {
  mode: MaskMode;
  /** How strongly it counts, 0..1 (default 1). */
  opacity?: number;
  /** Blur of its edges, as a share of the longer side (default 0). */
  feather?: number;
  /** Switched off: kept, but the mask is drawn without it (D-75). */
  off?: boolean;
}

export type MaskShape = MaskOp['shape'];

/** Where a step's result shows. The server omits empty and default fields. */
export interface Mask {
  invert?: boolean;
  /** Switched off: kept, but the step shows everywhere (D-73). */
  off?: boolean;
  op?: MaskOp[];
}

/** A step as sent to the server. Seeds are strings: they are full u64s. */
export interface StepDto {
  effect: string;
  effect_version?: number;
  seed: string;
  /** The jam's own name (D-82); absent shows the effect's. */
  name?: string;
  /** Effect parameters, plus the step keys encoding, channels and opacity. */
  params: Record<string, string>;
  mask?: Mask;
  /** A pull step's strokes and pins, in the order made (D-64, D-68). */
  pull?: PullMark[];
}

/** One thing drawn on a pull step: a stroke or a pin (it has `from`). */
export type PullMark = PullStroke | PullPin;

/**
 * One pull pin (see crates/glitchrx-core/src/pull.rs): the point at `from`
 * picked up and put down at `to`, as shares of the whole photo.
 */
export interface PullPin {
  /** Brush diameter, as a share of the photo's longer side. */
  size: number;
  from: [number, number];
  to: [number, number];
}

/** One pull stroke (see crates/glitchrx-core/src/pull.rs). */
export interface PullStroke {
  /** Brush diameter, as a share of the photo's longer side. */
  size: number;
  /** 0 to 1: how far the pixels at the centre follow the finger. */
  strength: number;
  /** Flat x, y list, as shares of the whole photo (like masks, D-52). */
  points: number[];
  /**
   * The brush it was drawn with (D-68): strokes of one brush share their
   * size and strength, and are resized together. Absent on strokes from
   * before brushes; each of those is a brush of its own.
   */
  brush?: number;
}

export interface RecipeDto {
  /** Recipe-wide encoding and channels; a step may override them in its params. */
  encoding: string;
  channels: Channels;
  /** The longest side of the canvas the steps run on (none: full size). */
  work_size?: number;
  /** Enlarge the result back to full size, with hard pixel edges. */
  scale_back?: boolean;
  /** The part of the photo kept, before anything else. */
  crop?: Crop;
  /** The crop frames the finished picture instead (D-69). */
  crop_result?: boolean;
  /** photoRx: the turn and tilts the crop screen sets (D-58), applied to
   *  the finished picture before the crop. Left out when level. */
  frame?: Frame;
  /** photoRx: a raw's raw settings (D-60), applied to the sensor's data
   *  before the steps. Left out while the raw is as shot. */
  develop?: Develop;
  /** The photo's file name, recorded in saved recipes. */
  source?: string;
  /** Groups of steps (0.16.0); a step names its own with `group`, from 1. */
  groups?: GroupDto[];
  steps: WireStep[];
  /** The steps at the top pressed into one picture (0.16.0, see SmushDto). */
  smush?: SmushDto;
}

/**
 * A smush as sent and saved (0.16.0, glitchRx 0.10.0's): the picture the
 * server holds (its fingerprint), how many steps went into it, and the
 * ones kept, which can come back (none: one-way). Kept steps number their
 * groups with the steps below, from the top.
 */
export interface SmushDto {
  picture: string;
  count: number;
  jams?: WireStep[];
}

/** A crop: shares (0 to 1) of the photo's width and height. */
/** photoRx: the frame (D-58): degrees clockwise, and tilts of -100 to 100;
 *  and quarter turns, clockwise, 0 to 3, which apply first, as the photo
 *  is read (lib/turn.ts). A setting at zero is left out. */
export interface Frame {
  turns?: number;
  /** The turns a smushed picture was made at, when not `turns` (the
   *  server turns the picture by the difference as it reads it). */
  smush_turns?: number;
  angle?: number;
  vertical?: number;
  horizontal?: number;
}

/** The crop screen's dials. The turns have buttons of their own. */
export type FrameSetting = Exclude<keyof Frame, 'turns' | 'smush_turns'>;

/** photoRx: a raw's raw settings (D-60, rx-raw's `Develop`): exposure in
 *  stops (-5 to 5); highlights, shadows, whites and blacks -100 to 100,
 *  plus brighter (developing version 2; version 1's highlights ran the
 *  other way, and the server upgrades it). `version` is the developing
 *  that made them; a setting at zero is left out. */
export interface Develop {
  version?: number;
  /** Kelvin, 2000 to 15000; left out for the camera's own. */
  temperature?: number;
  /** Green (-100) to magenta (100); left out for the camera's own. */
  tint?: number;
  exposure?: number;
  highlights?: number;
  shadows?: number;
  /** -100 to 100 (D-67): where the brightest tones land. */
  whites?: number;
  /** -100 to 100: how deep the darkest tones go. */
  blacks?: number;
  /** A tone curve (D-67), the Curves step's text, last in the raw's tone;
   *  left out when it changes nothing. */
  curve?: string;
  /** Rebuild clipped channels from the ones that did not clip (D-67). */
  rebuild_highlights?: boolean;
  /** 0 to 100 (D-67): brightness noise (grain) cleaned. */
  noise?: number;
  /** 0 to 100: color noise (blotches) cleaned. */
  color_noise?: number;
  /** -100 to 100 (D-67): haze taken away, or with a minus added. */
  dehaze?: number;
  /** -100 to 100: more color in muted colors, sparing strong ones and skin. */
  vibrance?: number;
  /** -100 to 100: more or less color everywhere alike. */
  saturation?: number;
  /** 0 to 100: fine detail brought out, last of all. */
  sharpen?: number;
}

export type RawSetting =
  | 'temperature'
  | 'tint'
  | 'exposure'
  | 'highlights'
  | 'shadows'
  | 'whites'
  | 'blacks'
  | 'noise'
  | 'color_noise'
  | 'dehaze'
  | 'vibrance'
  | 'saturation'
  | 'sharpen';

/** A raw's white balance: kelvin and tint. */
export interface RawWhite {
  temperature: number;
  tint: number;
}

export interface Crop {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A step in the editor: the DTO plus UI-only fields. */
export interface StepState extends StepDto {
  /** Stable key for Svelte's keyed each-blocks. */
  uid: string;
  /** Disabled steps stay in the stack but are left out of the render. */
  enabled: boolean;
  /** The group this step is in: a preset's or the user's own (see groups.ts). */
  group?: string;
  /** Its number among steps of the same effect (echo-0, echo-1; see stepnames.ts). */
  n?: number;
}

/**
 * Steps added from a preset, kept together under its name. `base` is the
 * preset's steps as added, written for its own `encoding` and `channels`.
 */
export interface PresetGroup {
  id: string;
  preset: string;
  encoding: string;
  channels: Channels;
  base: StepDto[];
}

/**
 * A group of steps the user made (0.16.0, from glitchRx): steps kept
 * together under a name, switched off and on as one, and blended as one
 * over the picture they get. Unlike a preset group, it is part of the
 * setlist and saved.
 */
export interface JamGroup {
  id: string;
  /** Always set in the app (a new group gets "Group 1" and so on). */
  name: string;
  /** Switched off: its steps are left out of the render, as a step's switch does. */
  off?: boolean;
  /** 0..1; absent for 1. */
  opacity?: number;
  mask?: Mask;
}

/** Either kind of group a step can be in: one per step, one level only. */
export type AnyGroup = PresetGroup | JamGroup;

/** A group in the setlist as sent and saved (`[[group]]`). */
export interface GroupDto {
  name?: string;
  opacity?: number;
  mask?: Mask;
}

/** A step as sent and saved: in a group, its place in `groups`, from 1. */
export interface WireStep extends StepDto {
  group?: number;
}

export interface RecipeState {
  encoding: string;
  channels: Channels;
  /** See RecipeDto. */
  work_size?: number;
  scale_back?: boolean;
  crop?: Crop;
  crop_result?: boolean;
  frame?: Frame;
  develop?: Develop;
  steps: StepState[];
  /**
   * Groups: preset groups (UI only, never sent to the server or saved in
   * recipes) and the user's own (saved, see JamGroup).
   */
  groups?: AnyGroup[];
  /** The smushed steps (0.16.0), above `steps`. */
  smush?: SmushState;
}

/**
 * A smush as the editor holds it: the picture, how many steps went in,
 * its PNG's size, and the steps themselves, which the open page always
 * keeps (so Unsmush works) unless it came one-way from a project.
 */
export interface SmushState {
  picture: string;
  count: number;
  bytes?: number;
  jams: StepState[];
  /**
   * false: a saved project leaves the steps out (one-way once reopened).
   * The open page and the photo's own edit keep them either way.
   */
  keep?: boolean;
}

/** A saved preset, as listed. */
export interface PresetInfo {
  name: string;
  steps: number;
  effects: string[];
  /** Seconds since 1970. */
  modified: number;
  /** Why this build cannot use it (an effect version that moved on, say). */
  error?: string;
}

export interface BrowseEntry {
  name: string;
  path: string;
  size: number;
}

export interface Listing {
  path: string;
  parent: string | null;
  dirs: BrowseEntry[];
  files: BrowseEntry[];
}

/** photoRx: 'phrx' is a project (D-57), sent as a format of its own. */
export type ExportFormat = 'tiff' | 'png' | 'jpeg' | 'webp' | 'avif' | 'dng' | 'phrx';

/** An export's format and, for the lossy ones, how to encode it. */
export interface ExportOptions {
  format: ExportFormat;
  /** JPEG, lossy WebP and AVIF, 1 to 100. */
  quality?: number;
  /** WebP: lossless. */
  lossless?: boolean;
  /** AVIF: 1 (slowest, smallest) to 10 (fastest). */
  speed?: number;
  /** photoRx (D-87): include the photo's location with its camera info. */
  location?: boolean;
  /** A project file (.glrx: the original, the recipe and a preview) instead of the picture. */
  project?: boolean;
  /**
   * Save next to the original: over the project the photo was opened from.
   * Save As: update the project already there under that name.
   */
  replace?: boolean;
  /**
   * Save next to original and Save As: what to do when the name is taken,
   * once asked (D-93). Left out, a taken name is a TakenError.
   */
  taken?: 'replace' | 'keep_both';
  /**
   * Download and Save next to original: the name typed in the Export sheet,
   * without the extension. Left out, the server picks the automatic name.
   */
  file_name?: string;
}

/** Where a photo was last saved on the server, for Save over (D-96). */
export interface LastSave {
  /** The file's name, as on disk. */
  file: string;
  /** Its folder, as shown. */
  folder: string;
  format: ExportFormat;
  project: boolean;
}

/** The Settings sheet's folders, relative to the server's home folder. */
export interface FolderSettings {
  library: string | null;
  export: string | null;
  /** Set when --root decides what Open browses (its path, for display). */
  fixed_root?: string | null;
}

/** Folders inside a folder under home, for the folder picker. */
export interface FolderListing {
  path: string;
  parent: string | null;
  dirs: { name: string; path: string }[];
}
