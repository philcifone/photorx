// Edit mode's state: the photo being edited, its steps, their undo history,
// the live preview, and saving.
//
// This is glitchRx's App (web/src/lib/app.svelte.ts, glitchRx commit
// ec60229 on its original-effects branch), cut to the step editor, so the
// components copied from glitchRx (../components) call the same members
// and behave the same. What glitchRx does with an open document (masks,
// pulls, crop, zoom, presets, exports) is left out; the methods kept are
// glitchRx's own, word for word where they could be. photoRx's parts are
// marked "photoRx:": a photo from the library in place of glitchRx's
// document, the preview from the server's preview picture, and saving the
// edit a moment after each change, since photoRx keeps edits on the server.
//
// Everything the UI shows is reactive ($state). Components call the methods
// here instead of mutating state themselves, so every edit goes through one
// place that schedules a re-render and records history.

import { delivery } from '../../lib/saved.svelte';
import { work, working } from '../../lib/work.svelte';
import * as api from './api';
import { openEdit, type OpenEdit } from './saves';
import { upgrade } from './upgrade';
import { History } from './history';
import { LatestOnly } from './latest';
import { Background, Cache, around, gap, grid, levelOf, pixels, type Grid } from 'rx-ui/tiles';
import { cropRect, validCrop } from 'rx-ui/crop';
import { LEVEL, isLevel, mul, spinMatrix, tiltMatrix, type Line, type Tilt } from 'rx-ui/tilt';
import { FIT, clampView, geometry, isZoomed, toggle, visible, type Geometry, type Point, type Rect, type View } from './view';
import { usesSamples } from './palette';
import { usesSeed } from './seed';
import { shakeParams } from './shake';
import * as groups from './groups';
import { numberSteps, stepNumber } from './stepnames';
import { CHANNELS_KEY, ENCODING_KEY } from './groups';
import {
  DEFAULT_TOOL,
  afterRemoval,
  cleanTool,
  drawn,
  emptyMask,
  insertOp,
  fromPlain,
  migrateMask,
  newComponent,
  shapeKey,
  pasteOps,
  plainOps,
  photoFrame,
  roundCoord,
  toPhoto,
  withKind,
  type PhotoFrame,
  type ToolState,
} from 'rx-ui/mask';
import { recentered, tidyCopy, type Cutout } from 'rx-ui/collage';
import { letters, newText } from 'rx-ui/letters';
import { insideOf, stepKey, stepsFrom, thingUnder, viewOf, type Inside, type Thing } from 'rx-ui/layers';
import { fileSize, newFigure, opened as openedPaper, paperShares, samePaper, tidied as tidyPaper, type Figure, type Paper } from 'rx-ui/paper';
import { getSettings, updateSettings } from '../../lib/api';
import type { CollageMode, PieceShown } from 'rx-ui/collagehost';
import { addPiece, copyPieces, dropUnused, freeName, listedAs, listsOf, partsIn, pileOf, LISTS, saveMask, savedLists, unlinkMask, useOf, usedOnce, usersOf, withPile, type CopyOf, type Placed } from 'rx-ui/lists';
import { toggleSmooth } from 'rx-ui/shapes';
import type { Light } from 'rx-ui/maskdraw';
import type { Picture } from 'rx-ui/maskcolor';
import { readAlpha, readPicture } from './alpha';
import { curveWithPick, parseCurve, type HueCurve } from './curve';
import { colorless } from './gray';
import { asLook, forLook, withLook, type Look } from './looks';
import { dotsOf, nearestDot, withDot, type DotScale } from './dots';
import { COLOR_NOISE_FROM, developSet } from './develop';
import { storageGet, storageSet } from './storage';
import { DEFAULT_FEATHER, DEFAULT_RADIUS, readSpots, tidy, writeSpots, type Spot } from './spots';
import { placeOf, turnFrame, turnFrameSmushed, turnGroups, turnLists, turnRect, turnSize, turnSteps, turnsBetween, type TurnDir } from './turn';
import type { AnyGroup, Channels, Colored, Crop, EffectInfo, ExportOptions, Frame, FrameSetting, LastSave, ListedMask, Lists, Mask, MaskKind, MaskOp, Piece, PresetGroup, RawSetting, RawWhite, RecipeDto, RecipeState, SmushDto, SmushState, Start, StepState, Stroke, GroupDto, JamGroup, WireStep } from './types';

/** Recipe-wide encoding for new recipes, matching the CLI default. */
export const DEFAULT_ENCODING = 'u8';
/** Step parameter keys that override the recipe's encoding and channels. */
export { ENCODING_KEY, CHANNELS_KEY };
/** Step key for how strongly the result is blended over the step's input. */
export const OPACITY_KEY = 'opacity';
/** The longest name a step may have (D-82 in glitchRx). */
export const MAX_JAM_NAME = 60;
/** How long the region band stays on the preview after a drag ends. */
const REGION_LINGER_MS = 900;
/** photoRx: how long after the last settled change the edit is saved. */
const SAVE_MS = 600;
/** How a save that is tried again says so, until it gets through. */
const NOT_YET = 'Not saved yet';
/** Another device, or another tab, saved an edit of the open photo. */
const ELSEWHERE =
  "This photo's edit was changed somewhere else since it was opened here. That edit is kept, and changes here are not saved. Open the photo again to go on from it.";

let uidCounter = 0;
const newUid = () => `s${Date.now().toString(36)}${(uidCounter++).toString(36)}`;

/** Whether what runs before step `at` uses the named masks or pieces: if not,
 *  a change to one, as it is painted, does not change the picture there. */
const usesLists = (r: RecipeDto, at: number): boolean =>
  [...r.steps.slice(0, at), ...(r.groups ?? []), ...(r.smush?.jams ?? [])].some((s) => !!s.mask?.op?.length || ('pieces' in s && !!s.pieces?.length));

/** A short, typeable seed, like the CLI's. */
export const randomSeed = () => String(Math.floor(Math.random() * 1_000_000));

/** A piece's outline is drawn with the mask tools, which name what they work
 *  on by an id: a step, a group, or this, for the step and the piece's place
 *  among its pieces. */
const OUTLINE = 'outline:';
/** How long a raw is looked at before its masks' thumbnails are worth developing it for. */
const MASKS_WAIT_MS = 1200;
/** How large the pictures masks read are asked for: enough to pick from. */
const PICTURE = { w: 1000, h: 1000 };

const outlineId = (uid: string, i: number) => `${OUTLINE}${i}:${uid}`;
/** The step and the place of the piece whose outline `id` is, if it is one. */
const outlined = (id: string | null): { uid: string; i: number } | null => {
  if (!id?.startsWith(OUTLINE)) return null;
  const [, i, uid] = id.split(':');
  return { uid, i: Number(i) };
};
/** A mask of the setlist's list as the thing being masked: its number there. */
const LISTED = 'listed:';
const listedId = (n: number) => `${LISTED}${n}`;
const listed = (id: string | null): number => (id?.startsWith(LISTED) ? Number(id.slice(LISTED.length)) : 0);

const emptyRecipe = (): RecipeState => ({ encoding: DEFAULT_ENCODING, channels: 1, steps: [] });

/**
 * photoRx: the photo being edited, where glitchRx has its open document.
 * `edited` is when its saved edit last changed (for the grid's thumbnail).
 */
export interface EditPhoto {
  id: number;
  name: string;
  /** A camera raw: opened without developing it (see `dormant`). */
  raw?: boolean;
  /** Its cached preview picture, saved edit included: what the stage shows
   *  until the first render, and the crop screen too. */
  preview?: string;
  /** Its grid thumbnail: small, and most likely on this device already, so
   *  it stands in while `preview` is on its way over a slow connection. */
  small?: string;
}

/** The mask brush's settings (size, hardness, paint or erase, overlay shown). */
const TOOL_KEY = 'photorx.maskTool';

function loadTool(): ToolState {
  try {
    return cleanTool(JSON.parse(storageGet(TOOL_KEY) ?? 'null'));
  } catch {
    return { ...DEFAULT_TOOL };
  }
}

/** Masks from older glitchRx builds (a mask-wide feather, loose strokes) in today's shape. */
function migrated<T extends { mask?: Mask }>(s: T): T {
  return s.mask ? { ...s, mask: migrateMask(s.mask) } : s;
}

/**
 * Each step of the editor's list with its effect's version written in, as
 * it is saved, so a later version can tell an old step from a current one.
 */
function stamped(r: RecipeState, effect: (id: string) => EffectInfo | undefined): RecipeState {
  const stamp = (list: StepState[]) =>
    list.map((s) => (s.effect_version !== undefined ? s : { ...s, effect_version: effect(s.effect)?.version }));
  // And what its masks in Masks read (`savedLists`).
  const lists = r.masks ? { lists_version: LISTS } : {};
  return { ...r, ...lists, steps: stamp(r.steps), ...(r.smush ? { smush: { ...r.smush, jams: stamp(r.smush.jams) } } : {}) };
}

/** The first thing in a saved edit that `fromSaved` would leave out, or
 *  null: a step this build does not have, or a smush that does not read.
 *  Such an edit is not opened, since the next save would drop it. */
function unknownIn(saved: api.SavedEdit, known: (effect: string) => boolean): string | null {
  const { recipe, state } = saved;
  const smush = state?.smush;
  if (smush && !cleanSmush(smush)) return 'a smush';
  const lists: ({ effect: string }[] | undefined)[] = [recipe?.steps, recipe?.smush?.jams, state?.steps, smush?.jams];
  const odd = lists.flatMap((l) => (Array.isArray(l) ? l : [])).find((s) => !known(s.effect));
  return odd ? `a step called ${odd.effect}` : null;
}

/**
 * photoRx: a saved edit in the current shape. The editor's own list
 * (`state`) comes back as it was left, steps switched off included; an
 * edit with only a recipe (written elsewhere) becomes steps, all on.
 * Steps of effects edit mode does not offer are dropped from the list,
 * as glitchRx's `normalize` drops unknown effects.
 */
function fromSaved(saved: api.SavedEdit, effect: (id: string) => EffectInfo | undefined): RecipeState {
  const known = (s: { effect: string }) => !!effect(s.effect);
  const state = saved.state;
  // The crop (D-56) as the server saved it: photoRx always frames the result.
  const c = saved.recipe?.crop;
  const crop = {
    ...(validCrop(c) ? { crop: { ...c }, crop_result: true } : {}),
    // The frame (D-58) is the server's to keep: an older edit's geometry
    // steps come back from it as a frame.
    ...(saved.recipe?.frame ? { frame: { ...saved.recipe.frame } } : {}),
    // The canvas, likewise.
    ...(saved.recipe?.paper ? { paper: saved.recipe.paper } : {}),
    // A raw's raw settings (D-60), likewise the server's. They always say
    // their version, which is the look: an edit that does not gets the one
    // the server says it was made with.
    ...(saved.recipe?.develop
      ? { develop: { ...saved.recipe.develop } }
      : saved.developing
        ? { develop: { version: saved.developing } }
        : {}),
  };
  if (state && Array.isArray(state.steps)) {
    const fresh = (list: StepState[]) =>
      list
        .filter(known)
        .map(migrated)
        .map((s) => upgrade({ ...s, params: { ...(s.params ?? {}) } }, effect(s.effect)))
        .map((s) => ({ ...s, uid: newUid(), enabled: s.enabled !== false }));
    // A smush (0.16.0) as the editor left it; its kept steps come first,
    // as they will after Unsmush, so their groups are tidied with the rest.
    const smush = cleanSmush(state.smush);
    const kept = smush ? fresh(smush.jams) : [];
    const t = groups.tidy([...kept, ...fresh(state.steps)], groups.cleanGroups(state.groups));
    return withSmush({ ...emptyRecipe(), ...crop, ...savedLists(state), ...t }, smush, kept.length);
  }
  // The setlist's own groups (0.16.0), each step pointing at its by number.
  const own = (saved.recipe?.groups ?? []).map((g, i) => jamGroupFrom(g, i));
  const fresh = (list: WireStep[]) =>
    list
      .filter(known)
      .map(migrated)
      .map((s) => upgrade(s, effect(s.effect)))
      .map(({ group: n, ...s }) => {
        const g = n ? own[n - 1]?.id : undefined;
        return { ...s, uid: newUid(), enabled: true, params: { ...s.params }, ...(g ? { group: g } : {}) };
      });
  // A smush the setlist holds (a project's, or a saved edit without the
  // editor's list): its kept steps first, as above.
  const s = saved.recipe?.smush;
  const smush = s ? cleanSmush({ picture: s.picture, count: s.count, jams: [] }) : undefined;
  const kept = smush && s?.jams ? fresh(s.jams) : [];
  const t = groups.tidy([...kept, ...fresh(saved.recipe?.steps ?? [])], own);
  return withSmush({ ...emptyRecipe(), ...crop, ...listsOf(saved.recipe), ...t }, smush, kept.length);
}

/**
 * The recipe with its first `kept` steps moved back into the smush they
 * came from; as it is when there is no smush.
 */
function withSmush(r: RecipeState, smush: SmushState | undefined, kept: number): RecipeState {
  if (!smush) return r;
  return { ...r, steps: r.steps.slice(kept), smush: { ...smush, jams: r.steps.slice(0, kept) } };
}

/** A smush read back from storage (0.16.0), or nothing when it is not one. */
function cleanSmush(v: unknown): SmushState | undefined {
  if (!v || typeof v !== 'object') return undefined;
  const s = v as Partial<SmushState>;
  if (typeof s.picture !== 'string' || !s.picture.startsWith('blake3:')) return undefined;
  if (typeof s.count !== 'number' || !Number.isInteger(s.count) || s.count < 1) return undefined;
  return {
    picture: s.picture,
    count: s.count,
    ...(typeof s.bytes === 'number' && s.bytes > 0 ? { bytes: s.bytes } : {}),
    jams: Array.isArray(s.jams) ? s.jams : [],
    ...(s.keep === false ? { keep: false } : {}),
  };
}

/** A group read from a setlist (0.16.0) as the app holds it, named if it was not. */
function jamGroupFrom(g: GroupDto, i: number): JamGroup {
  const o = g.opacity;
  return {
    id: newUid(),
    name: typeof g.name === 'string' && g.name.trim() ? g.name.trim() : `Group ${i + 1}`,
    ...(typeof o === 'number' && o >= 0 && o < 1 ? { opacity: o } : {}),
    ...(g.mask ? { mask: g.mask } : {}),
  };
}

/** An export under way (glitchRx's D-85), as the server last reported it. */
export interface ExportRun {
  id: string;
  stage: 'render' | 'encode';
  done: number;
  total: number;
  /** What the pill says once the steps are done. */
  encodeLabel: string;
}

/** A zoomed view that holds still this long asks for its sharp patch. */
/** How long a photo must stay open, when moving through them, before
 *  the editor asks the server for it (see `open`). */
const OPEN_SETTLE_MS = 300;
const VIEW_SETTLE_MS = 150;
/** photoRx: a soft picture at fit waits this long after a change for its
 *  sharp one (Phil, 2026-12-04: 125, down from 400, to see the sharp
 *  picture almost as the slider moves). */
const FIT_SETTLE_MS = 125;

/**
 * photoRx (0.17.0, docs/briefs/zoom-prefetch.md): zoomed in, the tiles
 * around the view are made in the background (rx-ui's `tiles`), so a pan
 * shows sharp pieces already made. `PREFETCH` is the one switch: off, the
 * zoom works as before, one patch for the screen.
 */
const PREFETCH = true;
/** After an edit, the background tiles wait until it is this old (a
 *  slider may still be moving: a tile rendering then would slow its next
 *  frame). After a zoom or a pan they start as soon as the screen is sharp. */
const PREFETCH_AFTER_EDIT_MS = 300;
/** Sharp pieces kept around the view: about two screens' worth at 100%
 *  on a phone, each 512 px square at most. */
const PIECES_MAX = 48;
/** A piece made at least this sharp counts as sharp enough (sizes round). */
const LEVEL_SLACK = 0.99;

/**
 * The zoomed view's sharp patch: part of a full-resolution render (or of
 * the original) covering what was on screen. `rect` places it, in
 * fractions of the picture; `rev` is the recipe revision it shows.
 */
export interface Patch {
  url: string;
  rect: Rect;
  rev: number;
  /** photoRx (2026-12-05): rendered as the part on screen alone, quickly
   *  (the server's `edit::part`). While a slider moves, such a patch is
   *  asked for at once on every change, and one a change or two behind
   *  the soft picture still shows: sharp and a moment late beats soft. */
  live?: boolean;
  /** photoRx (0.17.0): screen pixels per picture pixel it was made at
   *  (rx-ui's tile level), and the recipe it shows, as JSON: what decides
   *  whether it still counts as made for the zoom prefetch. */
  level?: number;
  recipe?: string;
  /** photoRx: how the photo lay in the picture it is a part of (`placeOf`):
   *  over one framed another way it would be stretched, or the wrong part. */
  place?: string;
}

/**
 * photoRx: what the stage shows from Crop being pressed until the new render
 * comes: the crop screen's own picture, cut by the page. `matrix` (picture
 * pixel to photo pixel) turns or tilts it, `size` is the picture's, `crop`
 * the part kept, in photo pixels.
 */
export interface StandIn {
  url: string;
  size: { w: number; h: number };
  matrix: number[][] | null;
  crop: Rect;
  rev: number;
  /** How it frames the photo (`placeOf`). */
  place: string;
}

/** A fresh export id: 16 hex digits. Not crypto.randomUUID, which plain-http LAN pages lack. */
/** photoRx: a recipe left without its frame's angle and tilts, keeping
 *  the quarter turns, which say which way up the photo is (lib/turn.ts). */
function withTurns<T extends object>(r: T, frame: Frame | undefined): T & { frame?: Frame } {
  const { turns, smush_turns } = frame ?? {};
  if (!turns && smush_turns === undefined) return r;
  return { ...r, frame: { ...(turns ? { turns } : {}), ...(smush_turns !== undefined ? { smush_turns } : {}) } };
}

function exportId(): string {
  return Array.from({ length: 16 }, () => Math.floor(Math.random() * 16).toString(16)).join('');
}


/** photoRx: steps added at the top of the list rather than the end. */
const FIRST_STEPS = new Set(['lens']);
export class App {
  /** photoRx: what glitchRx's server config says that the editor reads. */
  config = $state<{ presets: boolean } | null>(null);
  effects = $state<EffectInfo[]>([]);
  doc = $state<EditPhoto | null>(null);
  recipe = $state<RecipeState>(emptyRecipe());

  /** Blob URLs of the latest edited preview and of the original. */
  imageUrl = $state<string | null>(null);
  originalUrl = $state<string | null>(null);
  /**
   * photoRx: the canvas each picture was rendered for. A crop, a turn or an
   * undo changes the canvas at once and the picture only when its render
   * comes; until then it keeps its own shape, or it would be stretched into
   * the new one.
   */
  private imageCanvas = $state<{ w: number; h: number } | null>(null);
  /** How the photo lies in that picture (`placeOf`). */
  private imagePlace = $state<string | null>(null);
  private originalCanvas = $state<{ w: number; h: number } | null>(null);
  standIn = $state<StandIn | null>(null);
  /** Showing the original (before/after). */
  comparing = $state(false);
  /** A setting shown at its default while its name is held (a default
   *  peek; EdgeTab's own "peek" is something else). The value it had waits
   *  here, outside the recipe and its history. */
  defaultPeek = $state<{ uid: string; name: string; value: string } | null>(null);
  /**
   * The photo on the whole screen: the bars and the step panel hidden.
   */
  fullView = $state(false);

  busy = $state(false);
  /**
   * What the stage is waiting on (glitchRx's loading screen, Phil,
   * 2026-12-05): "Opening NAME" from opening a photo until its first
   * picture arrives, which for a raw includes developing it.
   */
  working = $state<string | null>(null);
  renderMs = $state<number | null>(null);
  /** A region being dragged, in percent, for the preview to draw. */
  regionHint = $state<{ s: number; e: number } | null>(null);
  error = $state<string | null>(null);

  canUndo = $state(false);
  canRedo = $state(false);

  /** photoRx: saving the edit: waiting to, under way, or done. */
  saving = $state<'' | 'waiting' | 'saving' | 'saved'>('');
  /** photoRx: told when an edit is saved, for the grid's thumbnails. */
  onsaved: ((id: number, edited: number | null) => void) | null = null;

  /**
   * Histograms of the picture as it reaches a step, for the levels and
   * curves editors. Measured on the preview, so it is quick; null if it
   * cannot be had.
   */
  async histogram(uid: string, colors = false, zones = false): Promise<api.Histogram | null> {
    const doc = this.doc;
    const index = this.stepIndex(uid);
    if (!doc || index === null) return null;
    try {
      return await api.histogram(doc.id, this.dto(), index, colors, zones);
    } catch {
      return null; // the photo went away: no histogram
    }
  }

  /** photoRx (D-67): the raw as developed but before its own curve, for
   *  the Raw screen's curve editor: what the curve is drawn over. */
  async rawHistogram(): Promise<api.Histogram | null> {
    const doc = this.doc;
    if (!doc) return null;
    const r = this.dto();
    if (r.develop) {
      const { curve: _, ...rest } = r.develop;
      r.develop = rest;
    }
    try {
      return await api.histogram(doc.id, { ...r, steps: [] }, 0);
    } catch {
      return null;
    }
  }

  /** A step's place among the steps the server sees (the ones that run),
   *  or null if it is gone. */
  private stepIndex(uid: string): number | null {
    const at = this.recipe.steps.findIndex((s) => s.uid === uid);
    if (at < 0) return null;
    return this.recipe.steps.slice(0, at).filter((s) => this.runs(s)).length;
  }

  /** A step that runs: on, and not in a group switched off. */
  private runs(s: StepState): boolean {
    return s.enabled && !(s.group && this.jamGroup(s.group)?.off);
  }

  /**
   * A group's number as sent (from 1), as wireGroups numbers them: in
   * order of their first step that runs, kept smushed steps first. None
   * for a group that does not run.
   */
  private wireGroupNumber(id: string): number | undefined {
    const seen: string[] = [];
    for (const s of [...(this.recipe.smush?.jams ?? []), ...this.recipe.steps]) {
      if (!s.group || !this.runs(s) || !this.jamGroup(s.group) || seen.includes(s.group)) continue;
      seen.push(s.group);
    }
    const i = seen.indexOf(id);
    return i < 0 ? undefined : i + 1;
  }

  // -------------------------------------------------------------------------
  // Smushing (0.16.0, as glitchRx 0.10.0): the steps at the top pressed
  // into one picture on the server, so only the steps below re-render.
  // Always "through here": a step's picture holds every step above it.

  /** The server is rendering a smush. */
  smushing = $state(false);

  /**
   * How many steps a smush through these takes: every one down to the
   * lowest of them, and the rest of its group (a group is never cut).
   */
  smushThrough(uids: string[]): number {
    const steps = this.recipe.steps;
    let end = 0;
    steps.forEach((s, i) => {
      if (uids.includes(s.uid)) end = i + 1;
    });
    const g = end ? steps[end - 1].group : undefined;
    while (g && end < steps.length && steps[end].group === g) end++;
    return end;
  }

  /**
   * A smush can keep its steps unless it sits on a one-way one (a project
   * saved without them): the steps before it are gone.
   */
  get smushCanKeep(): boolean {
    return !this.recipe.smush || this.recipe.smush.jams.length > 0;
  }

  /**
   * Smush the first `through` steps, at once (undo takes it back): the
   * server renders them at full size and holds the picture, and they
   * leave the list. The page keeps them, so Unsmush always works; the
   * smush's `keep` says only whether a saved project carries them.
   */
  async smush(through: number): Promise<void> {
    const doc = this.doc;
    if (!doc || this.smushing || through < 1) return;
    const steps = this.recipe.steps;
    const top = steps.slice(0, through);
    const running = top.filter((s) => this.runs(s)).length;
    if (!running) {
      this.flash('Those steps are switched off: nothing to smush');
      return;
    }
    this.smushing = true;
    try {
      const made = await api.smush(doc.id, this.dto(), running);
      if (this.doc?.id !== doc.id) return;
      // The picture made is the photo as it stands now: any smush under
      // it, and its kept steps, catch up with the turn.
      this.catchUpSmush();
      const old = this.recipe.smush;
      if (top.some((s) => this.worksOn(s.uid) || (s.group && this.worksOn(s.group)))) this.endWork();
      this.recipe.steps = steps.slice(through);
      this.recipe.smush = {
        picture: made.picture,
        count: (old?.count ?? 0) + running,
        bytes: made.bytes,
        jams: this.smushCanKeep ? [...(old?.jams ?? []), ...($state.snapshot(top) as StepState[])] : [],
        ...(old?.keep === false ? { keep: false } : {}),
      };
      this.picked = [];
      this.changed();
      const n = this.recipe.smush.count;
      this.flash(`Smushed ${n} ${n === 1 ? 'step' : 'steps'} into one picture`);
    } catch (e) {
      this.refused('Not smushed', e);
    } finally {
      this.smushing = false;
    }
  }

  /** The smushed picture last found held (or made again), so it is asked once. */
  private smushChecked: string | null = null;
  private rebuilding = false;

  /**
   * Make the smushed picture again from its kept steps when the server no
   * longer holds it (restarted since it was made), as glitchRx does.
   * Without it a render runs every smushed step, correct but slow.
   * Rendering is deterministic, so it is the same picture, under the
   * same fingerprint. Asked once per picture, on the first render (a
   * dormant raw is not developed just for this).
   */
  private async keepSmushHeld(): Promise<void> {
    const s = this.recipe.smush;
    const doc = this.doc;
    if (!s?.jams.length || !doc || this.rebuilding || this.smushChecked === s.picture) return;
    this.smushChecked = s.picture;
    this.rebuilding = true;
    try {
      if (await api.smushHeld(s.picture)) return;
      const r = $state.snapshot(this.recipe) as RecipeState;
      const whole: RecipeState = { ...r, steps: [...s.jams, ...r.steps], smush: undefined };
      const made = await api.smush(doc.id, this.dto(false, whole), s.jams.filter((j) => this.runs(j)).length);
      const now = this.recipe.smush;
      if (this.doc?.id !== doc.id || !now || now.picture !== s.picture) return;
      now.picture = made.picture;
      now.bytes = made.bytes;
      this.smushChecked = made.picture;
      this.changed(false);
    } catch {
      // The render runs the kept steps instead: slower, the same picture.
    } finally {
      this.rebuilding = false;
    }
  }

  /** Whether a saved project carries the smushed steps (on unless set off). Undoable. */
  setSmushKeep(on: boolean): void {
    const s = this.recipe.smush;
    if (!s || (s.keep !== false) === on) return;
    if (on) delete s.keep;
    else s.keep = false;
    this.changed();
  }

  /** Bring a smush's kept steps back on top. Undoable. */
  unsmush(): void {
    const s = this.recipe.smush;
    if (!s?.jams.length) return;
    // Back folded, as only one card is open at a time; as they went in (their
    // uids keep it) when every card in the list is open.
    if (!this.recipe.steps.every((j) => this.opened[j.uid])) for (const j of s.jams) delete this.opened[j.uid];
    this.catchUpSmush();
    this.recipe.steps = [...this.recipe.smush!.jams, ...this.recipe.steps];
    delete this.recipe.smush;
    this.changed();
    this.flash(`Unsmushed: ${s.jams.length === 1 ? 'the step is' : `${s.jams.length} steps are`} back`);
  }

  /**
   * The recipe an export sends. A project saved with Keep the smushed
   * steps off leaves them out (one-way once reopened); its picture must
   * then be held, as the server can no longer make it from them, so it is
   * made again first (the same picture, under the same fingerprint) in
   * case the server let it go. Everything else sends the steps.
   */
  private async exportDto(format: string): Promise<RecipeDto> {
    const s = this.recipe.smush;
    if (format !== 'phrx' || !s || s.keep !== false || !s.jams.length || !this.doc) return this.dto(true);
    const r = $state.snapshot(this.recipe) as RecipeState;
    const whole: RecipeState = { ...r, steps: [...s.jams, ...r.steps], smush: undefined };
    const made = await api.smush(this.doc.id, this.dto(false, whole), s.jams.filter((j) => this.runs(j)).length);
    return this.dto(true, { ...r, smush: { ...r.smush!, picture: made.picture, jams: [] } });
  }

  // -------------------------------------------------------------------------
  // photoRx: the Hue EQ and Neutrals EQ color picker (D-67). The pipette on the photo
  // (PickPainter); its spot is read as it reaches the step (before the
  // step's own change), and a point lands on the open curve at that color.

  /** The picker, armed for a step's curve, with a line on why the last
   *  pick did nothing. */
  colorPick = $state<{ uid: string; curve: HueCurve; note: string | null } | null>(null);
  /** The last color picked, for the curve to mark where it sits. */
  colorPicked = $state<{ uid: string; curve: HueCurve; x: number; rgb: [number, number, number] } | null>(null);

  /** Arm the picker for a curve, or disarm it if armed for that curve. */
  toggleColorPick(uid: string, curve: HueCurve): void {
    const c = this.colorPick;
    if (c && c.uid === uid && c.curve === curve && !c.note) {
      this.colorPick = null;
      return;
    }
    this.dropPipette();
    this.colorPick = { uid, curve, note: null };
  }

  // Dots dragged from the photo (Print, Gray Mix). Pressing a spot finds the
  // dot it belongs to; dragging up or down moves that dot. The spot is read by
  // the server, so a drag may start before its dot is known: it catches up.

  /** Out for a step's curve: its setting, the dot in hand, what the spot is. */
  dotPick = $state<{ uid: string; param: string; scale: DotScale; lit: number | null; said: string } | null>(null);
  /** The drag under way: how far up so far, and where its dot began. */
  private dotDrag: { up: number; from: number | null; over: boolean } | null = null;

  toggleDotPick(uid: string, param: string, scale: DotScale): void {
    const on = this.dotPick?.uid === uid;
    this.dropPipette();
    if (!on) this.dotPick = { uid, param, scale, lit: null, said: '' };
  }

  /** A press on the photo, at (x, y) in shares of the picture as shown. */
  async grabDot(x: number, y: number): Promise<void> {
    const pick = this.dotPick;
    const index = pick ? this.stepIndex(pick.uid) : null;
    if (!this.doc || !pick || index === null) return;
    const drag = { up: 0, from: null as number | null, over: false };
    this.dotDrag = drag;
    pick.lit = null;
    pick.said = '';
    try {
      const c = await api.colorAt(this.doc.id, this.dto(), index, x, y);
      if (this.dotPick !== pick || this.dotDrag !== drag) return;
      const at = pick.scale.place(c);
      if (at === null) {
        pick.said = pick.scale.nowhere ?? '';
        return;
      }
      pick.lit = nearestDot(pick.scale, at);
      drag.from = dotsOf(this.step(pick.uid)?.params[pick.param] ?? '', pick.scale)[pick.lit][1];
      this.dragDot(drag.up);
      if (drag.over) this.dropDot();
    } catch {
      // Beside the photo, or it went away: nothing in hand.
    }
  }

  /** The finger is this many pixels above where it pressed. */
  dragDot(up: number): void {
    const pick = this.dotPick;
    const drag = this.dotDrag;
    if (!pick || !drag) return;
    drag.up = up;
    if (drag.from === null || pick.lit === null) return;
    const text = this.step(pick.uid)?.params[pick.param] ?? '';
    const y = drag.from + up;
    pick.said = this.dotSaid(pick, y);
    if (up) this.setParam(pick.uid, pick.param, withDot(text, pick.scale, pick.lit, y), false);
  }

  private dotSaid(pick: { scale: DotScale; lit: number | null }, y: number): string {
    const d = pick.scale.say(pick.lit ?? 0, Math.min(255, Math.max(0, Math.abs(y - 128) < 5 ? 128 : y)));
    return `${d.what}  ${d.much}`;
  }

  /** The finger lifted: one change in the history, however far it went. */
  dropDot(): void {
    if (!this.dotDrag) return;
    this.dotDrag.over = true; // still being read: it ends once it is
    if (this.dotDrag.from === null) return;
    if (this.dotDrag.up) this.commit();
    this.dotDrag = null;
  }

  /** What the pipette is out for: Raw's gray point, a color, a zone; or null.
   *  It takes one finger on the photo (PickPainter). */
  get pipette(): 'gray' | 'color' | 'zone' | 'dots' | null {
    if (this.rawing?.picking) return 'gray';
    if (this.dotPick) return 'dots';
    if (!this.colorPick || this.colorPick.note) return null;
    return this.colorPick.curve === 'zones' ? 'zone' : 'color';
  }

  /** Put it away with nothing picked. */
  dropPipette(): void {
    if (this.rawing) this.rawing.picking = false;
    this.colorPick = null;
    this.dotPick = null;
    this.dotDrag = null;
  }

  /** The pipette's spot, at (x, y) in shares of the picture as shown. */
  async pickColor(x: number, y: number): Promise<void> {
    const doc = this.doc;
    const pick = this.colorPick;
    if (!doc || !pick) return;
    const index = this.stepIndex(pick.uid);
    const step = this.step(pick.uid);
    const spec = this.effect(step?.effect ?? '')?.params.find((p) => p.name === pick.curve);
    if (index === null || !step || !spec) return;
    let c: api.ColorAt;
    try {
      c = await api.colorAt(doc.id, this.dto(), index, x, y);
    } catch (e) {
      if (this.colorPick) this.colorPick.note = e instanceof Error ? e.message : String(e);
      return;
    }
    if (this.doc?.id !== doc.id || this.colorPick !== pick) return;
    // Zone EQ: the spot's zone, as the step's map has it (its region's,
    // not the pixel's own); any spot has one.
    if (pick.curve === 'zones') {
      if (c.zone === undefined) return;
      const at = Math.round(c.zone);
      const text = step.params.zones ?? spec.default;
      const next = curveWithPick(text, at, false);
      if (next && next !== text) this.setParam(pick.uid, 'zones', next, true);
      this.colorPick = null;
      this.colorPicked = { uid: pick.uid, curve: 'zones', x: at, rgb: c.rgb };
      return;
    }
    // Neutrals EQ's curves run along the brightness and tint grays; the
    // others run round the hues and move colors.
    const neutral = pick.curve === 'temperature' || pick.curve === 'tint';
    if (neutral ? c.gray < 0.25 : c.color < 0.25) {
      pick.note = neutral
        ? 'That spot is a color: Neutrals EQ tints only grays. Pick a gray, or use Hue EQ.'
        : 'That spot is too gray to have a hue. Pick a color, or use Neutrals EQ.';
      return;
    }
    const at = Math.round(neutral ? c.brightness : c.hue) % (neutral ? 256 : 255);
    const text = step.params[pick.curve] ?? spec.default;
    const next = curveWithPick(text, at, !neutral);
    if (next && next !== text) this.setParam(pick.uid, pick.curve, next, true);
    this.colorPick = null;
    this.colorPicked = { uid: pick.uid, curve: pick.curve, x: at, rgb: c.rgb };
  }

  /**
   * The step cards that are open, by step uid (view state: not in history).
   * One at a time, to keep the list short: opening one folds the others, and
   * steps that arrive together (a setlist, a saved edit) come folded. Only
   * the title bar's key opens them all.
   */
  opened = $state<Record<string, boolean>>({});

  toggleOpen(uid: string): void {
    if (!this.opened[uid]) return this.openOnly(uid);
    delete this.opened[uid];
    // Folding a step's card ends working on it.
    if (this.worksOn(uid)) this.leaveFor('none');
    this.refreshCuts();
    this.dropPick();
  }

  private openOnly(uid: string): void {
    // As folding it would: a card being worked on is done as it folds.
    if (this.recipe.steps.some((s) => s.uid !== uid && this.opened[s.uid] && this.worksOn(s.uid))) this.leaveFor('none');
    this.opened = { [uid]: true };
    this.dropPick();
    this.showCuts();
  }

  /** A pipette waiting for a tap goes away with its card. */
  private dropPick(): void {
    if (this.colorPick && !this.opened[this.colorPick.uid]) this.colorPick = null;
    if (this.dotPick && !this.opened[this.dotPick.uid]) this.dropPipette();
  }

  /** Groups' panels folded shut, by group id: these fold on their own. */
  collapsed = $state<Record<string, boolean>>({});

  toggleCollapsed(id: string): void {
    if (this.collapsed[id]) delete this.collapsed[id];
    else {
      this.collapsed[id] = true;
      // Folding a group ends working on its mask.
      if (this.worksOn(id)) this.leaveFor('none');
    }
  }

  /** Every step's card is folded shut. */
  get allCollapsed(): boolean {
    const steps = this.recipe.steps;
    return steps.length > 0 && steps.every((s) => !this.opened[s.uid]);
  }

  /** Fold every card shut, or open them all. */
  setAllCollapsed(shut: boolean): void {
    // The smushed steps too, so they come back from Unsmush as the rest are.
    const all = [...(this.recipe.smush?.jams ?? []), ...this.recipe.steps];
    this.opened = shut ? {} : Object.fromEntries(all.map((s) => [s.uid, true]));
    this.collapsed = {};
    if (shut) this.leaveFor('none');
    this.showCuts();
    this.dropPick();
  }

  /**
   * Revisions: `revision` counts recipe changes; `imageRevision` says
   * which revision the shown preview was rendered from (the levels and
   * curves histograms follow it).
   */
  revision = $state(0);
  imageRevision = $state(0);

  private history = new History(JSON.stringify(emptyRecipe()));
  private queue = new LatestOnly(() => this.idle());
  /** photoRx: patches have their own lane, so a pan never waits behind a preview. */
  private patchQueue = new LatestOnly(() => this.idle());
  private originalKey = '';
  private patchKey = '';
  private originalPatchKey = '';
  private viewTimer: ReturnType<typeof setTimeout> | undefined;
  private regionTimer: ReturnType<typeof setTimeout> | undefined;
  private saveTimer: ReturnType<typeof setTimeout> | undefined;
  /** photoRx: the open photo's edit, once read: the only way to save it. */
  private edit: OpenEdit | null = null;

  /** Load the effect registry (once). */
  async init(): Promise<void> {
    if (this.config) return;
    try {
      this.effects = await api.getEffects();
      this.config = { presets: false };
    } catch (e) {
      this.fail(e);
    }
  }

  effect(id: string): EffectInfo | undefined {
    return this.effects.find((e) => e.id === id);
  }

  /** photoRx: an effect's plain name (Color balance), where glitchRx shows its id. */
  effectName(id: string): string {
    return this.effect(id)?.name ?? id;
  }

  /** Whether a step lands in bands (hits above 0) rather than on the whole picture. */
  banded(step: StepState): boolean {
    const spec = this.effect(step.effect)?.params.find((p) => p.name === 'hits');
    return Number(step.params.hits ?? spec?.default ?? '0') > 0;
  }

  /** Hits a step had before its bands were switched off, to restore them. */
  private lastHits: Record<string, string> = {};

  /**
   * Bands on or off (D-56). Every effect starts on the whole picture;
   * switching bands on scatters it in 4 seeded bands (or the number it had
   * before they were switched off).
   */
  setBands(uid: string, on: boolean): void {
    const s = this.step(uid);
    if (!s) return;
    if (on) {
      this.setParam(uid, 'hits', this.lastHits[uid] ?? '4');
    } else {
      if (s.params.hits) this.lastHits[uid] = s.params.hits;
      this.setParam(uid, 'hits', '0');
    }
  }

  /** Whether a new seed would change this step's result. */
  seeded(step: StepState): boolean {
    return usesSeed(step.params, this.effect(step.effect));
  }

  // -------------------------------------------------------------------------
  // Masks (D-64): glitchRx's mask editing, copied from its app.svelte.ts so
  // the two apps mask the same way. A mask belongs to a step and limits
  // where the step shows. Its parts are drawn on the stage; each stroke,
  // handle drag and added part is one history entry. photoRx: no pulls, so
  // `drawing` is masking alone.

  /**
   * Entering one mode leaves the one before it, keeping its work: the one
   * place for it, so a new mode cannot forget. Crop and Raw are screens of
   * their own over the steps. Zooming, comparing and undo leave nothing.
   */
  private leaveFor(mode: 'mask' | 'retouch' | 'collage' | 'edit' | 'screen' | 'none'): void {
    this.nameMask();
    if (mode !== 'mask') this.endMasking();
    if (mode !== 'retouch') this.stopRetouching();
    if (mode !== 'collage') this.endCollage();
    if (mode !== 'edit') this.stopEditingSteps();
  }

  /** Whether step `uid` is being worked on, on the stage. */
  private worksOn(uid: string): boolean {
    return [this.masking, this.maskFrom, this.retouching, this.collage?.id].includes(uid);
  }

  /** End that work (the step goes, or is switched off). */
  private endWork(): void {
    this.endMasking();
    this.stopRetouching();
    this.endCollage();
  }

  /** The mask being edited on the stage: the id of what holds it, which is one
   *  of the setlist's masks (`listedId`), a Collage piece's outline, or a step or
   *  a group that has its own from an older edit. */
  masking = $state<string | null>(null);
  /** The step or group whose card it was opened from, if any. */
  private maskFrom = $state<string | null>(null);
  /** The name being typed for it; leaving it gives it that name. */
  maskDraft = $state<string | null>(null);
  /** That mask as it was when it was opened, or last given a name: what the
   *  others keep when this one becomes another mask (`splitMask`). */
  private maskWas: Mask | null = null;
  /** It was made just now, by its number: with nothing drawn, it goes again. */
  private maskNew = 0;
  /** photoRx (0.13.0): the Retouch step whose spots are placed on the stage. */
  retouching = $state<string | null>(null);
  /** The spot picked: moved, sized, set to Heal or Clone, removed. */
  activeSpot = $state<number | null>(null);
  /** A new spot's radius: the last one sized (a share of the long edge). */
  spotRadius = $state(DEFAULT_RADIUS);
  /** Its size is being set with no spot picked: a ring shows it (SpotPainter). */
  sizingSpot = $state(false);
  /** Retouch's brush is in hand: a drag paints a stroke, not a bigger spot. */
  spotBrush = $state(false);
  /** A new spot's feather and opacity: the last ones set. */
  spotFeather = DEFAULT_FEATHER;
  spotOpacity = 1;
  /** A note under the spots (a source that could not be found). */
  spotNote = $state<string | null>(null);
  /**
   * The mask component being edited (its index in the mask), or null.
   * Its handles show on the photo, and the photo's gestures act on it.
   */
  activeOp = $state<number | null>(null);
  /**
   * Every selected component (the active one included). Opacity and
   * feather changes, copy and cut apply to all of them; a long press adds
   * to the selection.
   */
  selected = $state<number[]>([]);
  /** Components copied or cut, ready to paste into any step's mask. */
  maskClipboard = $state<MaskOp[]>([]);
  /**
   * The active pen path is still being drawn: taps on the photo add points
   * until the first one is tapped again (or Finish). A path with fewer
   * than three points starts out this way.
   */
  penPlacing = $state(false);
  /** The pen point last touched on the active path, for Remove and Corner / Smooth. */
  penPoint = $state<number | null>(null);
  /** Brush settings for painting masks, kept per browser. */
  tool = $state<ToolState>(loadTool());
  /** The color in hand, of the active color range. */
  colorPin = $state<number | null>(null);
  /**
   * The pictures its color and brightness parts read: the original, and the
   * one that reaches the masked step. The page draws the whole mask by itself
   * (rx-ui's maskdraw, the engine's own math).
   */
  maskPictures = $state.raw<{ original: Picture | null; step: Picture | null }>({ original: null, step: null });
  private pictureQueue = new LatestOnly(() => this.idle());
  private pictureKeys = { original: '', step: '' };
  /** The mask's refined parts, as the engine draws them (MaskHost), and what
   *  each was asked with. */
  /** The mask's picture is about to be drawn, which holds up the page. */
  drawingMask = (): (() => void) => work.begin(true);
  maskEdges = $state.raw<ReadonlyMap<string, Light>>(new Map());
  private edgeKeys = new Map<string, string>();
  private edgeQueue = new LatestOnly(() => this.idle());

  /** Something is being drawn or placed on the photo: one finger is its. */
  get drawing(): boolean {
    return !!this.maskTarget || !!this.retouchTarget || this.placing;
  }

  // -------------------------------------------------------------------------
  // photoRx (0.13.0): Retouch's spots, placed on the stage. Spots are shares
  // of the whole photo, as masks are, so the stage leaves a turned or
  // tilted frame off while they are placed (see `unframed`).

  /** The Retouch step being worked on and its number in the stack (from 1). */
  get retouchTarget(): { n: number; step: StepState } | null {
    const i = this.recipe.steps.findIndex((s) => s.uid === this.retouching);
    return i < 0 ? null : { n: i + 1, step: this.recipe.steps[i] };
  }

  /** A step's spots. */
  spots(uid: string): Spot[] {
    return readSpots(this.step(uid)?.params.spots);
  }

  startRetouching(uid: string): void {
    this.wake();
    if (this.cropping || this.rawing || this.retouching === uid) return;
    // Placing spots needs the card open and the step on.
    if (!this.opened[uid]) this.openOnly(uid);
    const s = this.step(uid);
    if (s && !s.enabled) {
      s.enabled = true;
      this.changed();
    }
    this.leaveFor('retouch');
    const was = this.unframed;
    this.retouching = uid;
    const n = this.spots(uid).length;
    this.activeSpot = n ? n - 1 : null;
    this.spotNote = null;
    this.fullView = false;
    if (this.unframed !== was) this.restage();
  }

  stopRetouching(): void {
    if (!this.retouching) return;
    const was = this.unframed;
    this.retouching = null;
    this.activeSpot = null;
    this.spotNote = null;
    if (was) this.restage();
  }

  /** Replace a step's spots; `commit: false` while a drag is under way. */
  setSpots(uid: string, spots: Spot[], commit = true): void {
    const text = writeSpots(spots.map(tidy));
    this.setParam(uid, 'spots', text === '' ? null : text, commit);
  }

  /**
   * A new spot at (x, y), shares of the photo, with the last radius: placed
   * at once with a source beside it, then given the source the server picks
   * (the place nearby that matches its surroundings best). With `path`, a
   * brush stroke that starts there.
   */
  async placeSpot(uid: string, x: number, y: number, path?: [number, number][]): Promise<void> {
    const doc = this.doc;
    const index = this.stepIndex(uid);
    if (!doc || index === null) return;
    const r = this.spotRadius;
    const placed = tidy({
      heal: !path,
      x,
      y,
      r,
      ...(path ? { path } : {}),
      sx: x + (x < 0.5 ? 3 : -3) * r,
      sy: y,
      feather: this.spotFeather,
      opacity: this.spotOpacity,
    });
    const spots = [...this.spots(uid), placed];
    const at = spots.length - 1;
    this.setSpots(uid, spots, false);
    this.activeSpot = at;
    this.spotNote = null;
    let source: { x: number; y: number } | null = null;
    try {
      source = await api.spotSource(doc.id, this.dto(), index, placed.x, placed.y, placed.r, placed.path);
    } catch (e) {
      this.spotNote = e instanceof Error ? e.message : String(e);
    }
    if (this.doc?.id !== doc.id) return;
    const now = this.spots(uid);
    const same = now[at] && now[at].x === placed.x && now[at].y === placed.y;
    // Moved meanwhile, or the source moved by hand: keep what is there.
    if (same && source && now[at].sx === placed.sx && now[at].sy === placed.sy) {
      now[at] = tidy({ ...now[at], sx: source.x, sy: source.y });
    }
    this.setSpots(uid, now, true);
  }

  /** Change one spot (a drag: `commit` false until it ends). */
  updateSpot(uid: string, index: number, change: Partial<Spot>, commit = true): void {
    const spots = this.spots(uid);
    if (!spots[index]) return;
    spots[index] = tidy({ ...spots[index], ...change });
    if (change.r !== undefined) this.spotRadius = spots[index].r;
    if (change.feather !== undefined) this.spotFeather = spots[index].feather;
    if (change.opacity !== undefined) this.spotOpacity = spots[index].opacity;
    this.setSpots(uid, spots, commit);
  }

  removeSpot(uid: string, index: number): void {
    const spots = this.spots(uid);
    if (!spots[index]) return;
    spots.splice(index, 1);
    this.activeSpot = spots.length ? Math.min(index, spots.length - 1) : null;
    this.setSpots(uid, spots);
  }

  // -------------------------------------------------------------------------
  // Collage (0.18.0): a step's pieces are outlines, each one of the setlist's
  // named masks, and copies of what they hold, in one pile. Cutting, a piece's
  // outline is drawn with the mask tools (its id is `outlineId`), with the
  // copies left out of the picture; moving, the copies are placed. rx-ui's
  // CollageCard and CollageStage do both, and this is their host. Everything
  // lies on the whole photo, as masks do.

  /** The Collage step being worked on, and how. */
  collage = $state.raw<{ id: string; mode: CollageMode } | null>(null);
  /** The copy in hand, by its place in the pile. */
  activeCopy = $state<number | null>(null);
  /** The copy the stage draws itself, for a finger has hold of it, or the
   *  picture with it has not come yet. */
  held = $state<number | null>(null);
  /** The copy left out of the picture. */
  private lifted = $state<number | null>(null);
  /** The first revision with the held copy put down. */
  private heldUntil = 0;
  /**
   * Its pieces cut out of the picture as it reaches the step, in the step's
   * order. `key` says what each was made of, and `wants` what it should be:
   * until they agree, it is the one before. `long` is how large it was asked
   * for (`cutLong`).
   */
  private cuts = $state.raw<{ wants: string; key: string; long?: number; cut: Cutout | 'empty' | null; photo?: { w: number; h: number } }[]>([]);
  private cutQueue = new LatestOnly(() => this.idle());

  /** The long edge of the photo the cuts are made for. Cutting shows them as
   *  tiles and outlines only, and asks again at every change: small ones. To
   *  be moved, as sharp as the screen shows the photo at fit. */
  private get cutLong(): number {
    if (this.cutting) return 480;
    const { w, h, dpr } = this.box;
    return Math.max(480, Math.round(Math.max(w, h) * Math.min(dpr, 3)));
  }

  get placing(): boolean {
    return this.collage?.mode === 'move';
  }
  get cutting(): boolean {
    return this.collage?.mode === 'cut';
  }

  /** The outline `id` names: a mask in the setlist's list. */
  private outlineOf(id: string | null): ListedMask | undefined {
    const of = outlined(id);
    const n = of ? this.step(of.uid)?.pieces?.[of.i] : undefined;
    const p = n ? this.recipe.pieces?.[n - 1] : undefined;
    return p && this.recipe.masks?.[p.mask - 1];
  }

  /** Whether the step has a piece to move: one with anything drawn in it. */
  hasPieces(uid: string): boolean {
    return !!this.step(uid)?.pieces?.some((_, i) => this.outlineOf(outlineId(uid, i))?.op?.some(drawn));
  }

  /** The step `collagePieces` and `pile` are of: the one being worked on, or
   *  one whose card is open, which shows its pieces before a key is pressed.
   *  Not one switched off: nothing is rendered for it, so its tiles would wait
   *  for good. */
  get collageCard(): string | null {
    const open = () => this.recipe.steps.find((s) => s.effect === 'collage' && s.pieces?.length && this.opened[s.uid] && this.runs(s));
    return this.collage?.id ?? open()?.uid ?? null;
  }

  /** Have the pieces ready as a Collage's card opens, for its tiles and so
   *  that Cuts and Move start at once. */
  private showCuts(): void {
    if (this.collageCard) this.wake();
    this.refreshCuts();
  }

  /** Its pieces. */
  get collagePieces(): PieceShown[] {
    const step = this.collageCard ? this.step(this.collageCard) : undefined;
    return (step?.pieces ?? []).flatMap((n, i) => {
      const p = this.recipe.pieces?.[n - 1];
      return p ? [{ n, center: p.center, cut: this.cuts[i]?.cut ?? null }] : [];
    });
  }

  /** Their copies as they lie. */
  get pile(): Placed[] {
    const step = this.collageCard ? this.step(this.collageCard) : undefined;
    return step ? pileOf(this.recipe, step) : [];
  }

  /** The piece whose outline is being drawn. */
  get activePiece(): number | null {
    return outlined(this.masking)?.i ?? null;
  }

  private setLists({ masks, pieces }: Lists): void {
    if (masks?.length) this.recipe.masks = masks;
    else delete this.recipe.masks;
    if (pieces?.length) this.recipe.pieces = pieces;
    else delete this.recipe.pieces;
  }

  /** The setlist's named masks and pieces, for the mask tools. */
  get maskLists(): Lists {
    return listsOf(this.recipe);
  }

  /** The lists as plain data, to change. */
  private plainLists(): Lists {
    return listsOf($state.snapshot(this.recipe) as RecipeState);
  }

  /** What may use them: the steps, a smush's kept ones and those switched off
   *  included, and the user's groups. */
  get maskUsers(): (StepState | JamGroup)[] {
    const r = this.recipe;
    return [...(r.smush?.jams ?? []), ...r.steps, ...(r.groups ?? []).filter((g): g is JamGroup => !groups.isPreset(g))];
  }

  private maskUse(n: number): { steps: number; any: boolean } {
    return useOf(n, this.maskUsers, this.maskLists);
  }

  /** Take out the pieces nothing uses any more (their steps are gone). */
  private tidyLists(): void {
    const r = this.recipe;
    if (!r.masks?.length && !r.pieces?.length) return;
    const kept = r.smush?.jams ?? [];
    const presets = (r.groups ?? []).filter(groups.isPreset);
    const mine = (r.groups ?? []).filter((g): g is JamGroup => !groups.isPreset(g));
    // What a mask was when it was opened may come back (splitMask): what it
    // names stays, and keeps its right number.
    const was = [{ mask: this.maskWas }, ...this.maskBack.map((b) => ({ mask: b.was }))].map((w) => ({ mask: w.mask ?? undefined }));
    const users: (StepState | JamGroup | { mask?: Mask })[] = [...kept, ...r.steps, ...mine, ...was];
    const after = dropUnused(listsOf(r), users);
    if (after.users === users) return;
    this.setLists(after.lists);
    // The masks being edited may have other numbers now.
    const now = (id: string) => (listed(id) ? listedId(after.number(listed(id))) : id);
    if (this.masking) this.masking = now(this.masking);
    this.maskNew = after.number(this.maskNew);
    const then = after.users.slice(-was.length).map((w) => w.mask ?? null);
    this.maskWas = then[0];
    this.maskBack = this.maskBack.map((b, i) => ({ ...b, id: now(b.id), was: then[i + 1] }));
    const steps = after.users.slice(0, kept.length + r.steps.length) as StepState[];
    if (r.smush) r.smush.jams = steps.slice(0, kept.length);
    r.steps = steps.slice(kept.length);
    if (mine.length) r.groups = [...presets, ...(after.users.slice(steps.length, steps.length + mine.length) as JamGroup[])];
  }

  /** Working on a step on the stage needs its card open, and it and its group on. */
  private switchOn(uid: string): void {
    if (!this.opened[uid]) this.openOnly(uid);
    const s = this.step(uid);
    if (!s || this.runs(s)) return;
    s.enabled = true;
    const g = s.group ? this.jamGroup(s.group) : undefined;
    if (g?.off) delete g.off;
    this.changed();
  }

  startCollage(uid: string, mode: CollageMode): void {
    this.wake();
    if (!this.step(uid) || this.cropping || this.rawing) return;
    this.switchOn(uid);
    const was = this.unframed;
    if (this.collage?.id === uid) this.dropUndrawn();
    if (mode === 'move' && !this.hasPieces(uid)) return this.endCollage();
    this.leaveFor('collage');
    this.collage = { id: uid, mode };
    this.lifted = this.held = null;
    this.fullView = false;
    const n = this.pile.length;
    this.activeCopy = mode === 'move' && n ? n - 1 : null;
    if (this.unframed !== was) this.restage();
    // Cutting leaves the copies out of the picture.
    else this.redraw();
    if (mode === 'cut') {
      if (!this.tool.show) this.setTool({ show: true });
      const last = this.collagePieces.length - 1;
      if (last >= 0) this.pickPiece(last);
    }
  }

  /** Done with either mode: only a key turns one on. */
  stopCollage(): void {
    this.endCollage();
  }

  /** Back to the steps. */
  private endCollage(): void {
    if (!this.collage) return;
    if (this.cutting) this.dropUndrawn();
    const was = this.unframed;
    const aside = this.cutting || this.lifted !== null;
    if (outlined(this.masking)) this.endMasking();
    this.collage = null;
    this.activeCopy = null;
    this.lifted = this.held = null;
    this.refreshCuts();
    if (was) this.restage();
    else if (aside) this.redraw();
  }

  /** Draw piece `i`'s outline. */
  pickPiece(i: number): void {
    const uid = this.collage?.id;
    if (!uid || !this.cutting || this.activePiece === i) return;
    const n = this.dropUndrawn(i);
    if (this.collagePieces[n]) this.startMasking(outlineId(uid, n));
  }

  /** A new piece, of one part. */
  cutPiece(shape: Start): void {
    // The first part of its own mask, however many pieces there are.
    this.newPiece([this.newPart(shape, 0)]);
  }

  /** A new piece, of the mask parts copied last. */
  pastePiece(): void {
    if (this.maskClipboard.length) this.newPiece($state.snapshot(this.maskClipboard) as MaskOp[]);
  }

  private newPiece(op: MaskOp[]): void {
    const uid = this.collage?.id;
    if (!uid || !this.cutting) return;
    this.dropUndrawn();
    const step = this.step(uid)!;
    const { lists, piece } = addPiece(this.plainLists(), this.stepName(step), op);
    if (lists.masks?.length === 1 && !this.tool.list) this.setTool({ list: true });
    this.setLists(lists);
    // Its copy is in no order yet, so it lies on top.
    step.pieces = [...(step.pieces ?? []), piece];
    this.changed();
    this.startMasking(outlineId(uid, step.pieces.length - 1), 0);
  }

  /**
   * Take out the pieces nothing was drawn in (a brush never used, a pen path
   * never closed), and say what place `i` is in after.
   */
  private dropUndrawn(i = 0): number {
    const step = this.collage ? this.step(this.collage.id) : undefined;
    if (!step?.pieces || !this.cutting) return i;
    const empty = step.pieces.map((_, k) => !this.outlineOf(outlineId(step.uid, k))?.op?.some(drawn));
    if (!empty.includes(true)) return i;
    this.dropPieces(step, empty);
    this.changed();
    return i - empty.slice(0, i).filter(Boolean).length;
  }

  /** Take pieces out of a step, their outlines too where nothing else uses them. */
  private dropPieces(step: StepState, gone: boolean[]): void {
    const at = outlined(this.masking);
    if (at?.uid === step.uid) this.endMasking();
    const numbers = (step.pieces ?? []).filter((_, k) => gone[k]);
    this.setCuts(this.cuts.filter((_, k) => !gone[k]));
    this.putPile(step, pileOf(this.recipe, step).filter((c) => !numbers.includes(c.piece)), numbers);
  }

  setPile(pile: Placed[], commit = true): void {
    const step = this.collage ? this.step(this.collage.id) : undefined;
    if (!step) return;
    const gone = (step.pieces ?? []).map((n) => !pile.some((c) => c.piece === n));
    if (gone.includes(true)) {
      const numbers = (step.pieces ?? []).filter((_, k) => gone[k]);
      this.setCuts(this.cuts.filter((_, k) => !gone[k]));
      this.putPile(step, pile, numbers);
    } else this.putPile(step, pile);
    // The copy in the air is not in the picture: nothing to render.
    if (commit || this.lifted === null) this.changed(commit);
    // The last copy gone, there is nothing to move.
    if (!step.pieces?.length && this.placing) this.endCollage();
  }

  /** A step's copies as `pile` has them; `gone`, the pieces it lets go. */
  private putPile(step: StepState, pile: Placed[], gone: number[] = []): void {
    const { lists, pieces, order } = withPile(this.plainLists(), $state.snapshot(step) as StepState, pile);
    // Emptied, an outline nothing uses is taken out with its piece. Another
    // piece may be on it, and any mask may name it or the piece.
    const r = this.recipe;
    const users = [...r.steps, ...(r.smush?.jams ?? []), ...(r.groups ?? []).filter((g): g is JamGroup => !groups.isPreset(g))];
    const ops = [...users.map((u) => u.mask), ...(lists.masks ?? [])].flatMap((m) => m?.op ?? []);
    const named = new Set(ops.flatMap((o) => (o.shape === 'piece' ? [o.piece] : [])));
    const used = new Set([
      ...ops.flatMap((o) => (o.shape === 'mask' ? [o.mask] : [])),
      ...(lists.pieces ?? []).flatMap((p, i) => (gone.includes(i + 1) && !named.has(i + 1) ? [] : [p.mask])),
    ]);
    for (const n of gone) {
      const mask = lists.pieces?.[n - 1]?.mask;
      if (mask && !used.has(mask) && lists.masks?.[mask - 1]) lists.masks[mask - 1].op = [];
    }
    this.setLists(lists);
    if (pieces.length) step.pieces = pieces;
    else delete step.pieces;
    if (order) step.order = order;
    else delete step.order;
  }

  holdCopy(n: number | null): void {
    if (n === null && this.lifted === null) return;
    this.lifted = n;
    if (n !== null) this.held = n;
    this.redraw();
    this.heldUntil = this.revision;
  }

  /** The stage lets a copy go once the pictures on it have it. */
  private settleHeld(): void {
    if (this.imageRevision < this.heldUntil) return;
    if (this.zoomed && this.patch?.live && this.patch.rev < this.heldUntil) return;
    if (this.lifted === null) this.held = null;
    if (this.aloft === null && !this.cropping) this.aloftShown = null;
  }

  /** The recipe with a look on it that is only being tried (`tryLook`). */
  private tried: RecipeState | null = null;

  /**
   * Show the photo with a look on, or as it is again (null). Nothing in the
   * edit changes. It shows as a slider's changes do: small at once, sharp
   * after.
   */
  tryLook(look: Look | null): void {
    if (!look && !this.tried) return;
    this.tried = look && this.doc ? withLook($state.snapshot(this.recipe) as RecipeState, look, this.lookSteps(look), newUid()) : null;
    this.redraw();
  }

  /** What the stage shows changed, and the recipe did not. */
  private redraw(): void {
    this.revision++;
    this.render();
  }

  private setCuts(next: typeof this.cuts): void {
    const urls = (list: typeof this.cuts) => list.flatMap(({ cut }) => (cut && cut !== 'empty' ? [cut.url] : []));
    const kept = new Set(urls(next));
    for (const url of new Set(urls(this.cuts))) if (!kept.has(url)) URL.revokeObjectURL(url);
    this.cuts = next;
  }

  /** The step the cuts are of. */
  private cutsOf: string | null = null;

  /** Fetch the pieces of `collageCard`, each when its outline or a step before
   *  it changed; the copies do not matter. With no such card they go. */
  private refreshCuts(): void {
    const doc = this.doc;
    const uid = this.collageCard;
    const mine = uid ? this.step(uid)?.pieces : undefined;
    if (this.cuts.length && (!doc || !mine || this.cutsOf !== uid)) this.setCuts([]);
    this.cutsOf = uid;
    if (!doc || !uid || !mine) return;
    const index = this.recipe.steps.filter((s) => this.runs(s)).findIndex((s) => s.uid === uid);
    if (index < 0) return;
    const recipe = this.dto();
    const { crop: _c, crop_result: _r, frame, masks = [], pieces = [], ...whole } = recipe;
    // What every piece is made of: the steps before, and what their masks use.
    const own = new Set(mine.map((n) => pieces[n - 1]?.mask));
    const base = JSON.stringify([
      doc.id,
      { ...withTurns(whole, frame), steps: recipe.steps.slice(0, index) },
      masks.filter((_, i) => !own.has(i + 1)),
      pieces.filter((_, i) => !mine.includes(i + 1)),
    ]);
    const had = this.cuts;
    this.setCuts(
      mine.map((n, i) => {
        const wants = `${base}${JSON.stringify(masks[pieces[n - 1]?.mask - 1]?.op ?? null)}`;
        return { ...(had.find((c) => c.key === wants) ?? had[i] ?? { key: '', cut: null }), wants };
      }),
    );
    this.centerPieces();
    const long = this.cutLong;
    // One already larger than asked for will do.
    const ready = (c: (typeof this.cuts)[number]) => c.key === c.wants && (c.cut === 'empty' || (c.long ?? 0) >= long);
    if (this.cuts.every(ready)) return;
    this.busy = true;
    this.cutQueue.request(async () => {
      for (const [i, c] of this.cuts.entries()) {
        if (ready(c)) continue;
        const { wants } = c;
        const current = () => this.doc?.id === doc.id && this.cutsOf === uid && this.cuts.some((c) => c.wants === wants);
        if (!current()) return;
        try {
          const got = await api.cutout(doc.id, recipe, index, mine[i], long);
          let made: { cut: Cutout | 'empty'; photo?: { w: number; h: number } } = { cut: 'empty' };
          if (got) {
            const url = URL.createObjectURL(got.blob);
            const img = new Image();
            img.src = url;
            await img.decode();
            if (!current()) return URL.revokeObjectURL(url);
            const [x, y, w, h] = got.place;
            made = { cut: { url, x, y, w, h }, photo: this.photoSize ?? { w: img.naturalWidth / w, h: img.naturalHeight / h } };
          }
          this.setCuts(this.cuts.map((c) => (c.wants === wants ? { ...made, wants, key: wants, long } : c)));
          this.centerPieces();
        } catch (e) {
          if (current()) this.fail(e);
          return;
        }
      }
    });
  }

  /** What copies turn about is the middle of their piece. When a new outline
   *  moves it, the copies stay where they lie; one still in its place does. */
  private centerPieces(): void {
    // Opening a card changes nothing: this waits for a key.
    if (!this.collage) return;
    const step = this.step(this.collage.id);
    let any = false;
    for (const [i, { cut, photo, key, wants }] of this.cuts.entries()) {
      const p = this.recipe.pieces?.[(step?.pieces?.[i] ?? 0) - 1];
      if (!p || !cut || cut === 'empty' || !photo || key !== wants) continue;
      const center: [number, number] = [roundCoord(cut.x + cut.w / 2), roundCoord(cut.y + cut.h / 2)];
      if (center[0] === p.center[0] && center[1] === p.center[1]) continue;
      const copies = $state.snapshot(p.copy ?? []) as CopyOf[];
      p.copy = copies.map((c) => tidyCopy(recentered(c, p.center, center, photo)));
      p.center = center;
      any = true;
    }
    // In history with what comes next: nothing to see here.
    if (any) this.changed(false);
  }

  /** A new part, beside `others`: laid out on the canvas you see, then kept as
   *  shares of the photo. */
  private newPart(start: Start, others: number): MaskOp {
    const c = this.canvasSize;
    const made = newComponent(start, c ? c.w / c.h : 1, others);
    const f = this.maskFrame;
    if (start === 'brush') this.setTool({ tool: 'paint' });
    return f ? toPhoto(made, f) : made;
  }

  // The list of masks (rx-ui's Masks): one there is edited as a step's is, its
  // id its number (`listedId`), and Done goes back to where it was opened from.

  /** The masks to go back to, the last one first to come. */
  private maskBack: { id: string; index: number | null; from: string | null; was: Mask | null }[] = [];

  /** Put new parts in a mask, and take up part `index`. */
  private putMask(uid: string, m: Mask, next: Mask, index: number): void {
    m.op = next.op ?? [];
    if (next.invert) m.invert = true;
    else delete m.invert;
    if (this.masking === uid) {
      this.activeOp = index;
      this.selected = [index];
      this.resetPen();
    }
    this.changed();
    this.refreshEdges();
  }

  /** What a step's or a group's mask is called: by it, at first. */
  private ownerName(uid: string): string {
    const step = this.step(uid);
    return step ? this.stepName(step) : (this.jamGroup(uid)?.name ?? 'Mask');
  }

  /**
   * The number of the mask step or group `uid` has in the list, 0 for none. One
   * of its own, from an older edit, joins the list here.
   */
  private listedFor(uid: string): number {
    const m = this.maskHolder(uid)?.mask;
    if (!m?.op?.length || listed(uid) || outlined(uid)) return 0;
    const number = listedAs(m);
    if (number) return number;
    const saved = saveMask(this.plainLists(), $state.snapshot(m) as Mask, this.ownerName(uid));
    this.setLists(saved.lists);
    m.op = saved.mask.op;
    delete m.invert;
    return saved.number;
  }

  /** A new mask in the list, for step or group `uid` if there is one, open. */
  private makeMask(op: MaskOp[], uid: string | null): void {
    const masks = this.plainLists().masks ?? [];
    // The first one brings the card out.
    if (!masks.length && !this.tool.list) this.setTool({ list: true });
    this.recipe.masks = [...masks, { name: freeName(uid ? this.ownerName(uid) : 'Mask', masks), op }];
    const number = masks.length + 1;
    const holder = uid ? this.maskHolder(uid) : undefined;
    if (holder) holder.mask = { op: [{ shape: 'mask', mode: 'add', mask: number }] };
    this.changed();
    this.openListed(number, uid, 0);
    if (!op.some(drawn)) this.maskNew = number;
  }

  /** Open a mask of the list, for the step or group whose card asked. */
  private openListed(number: number, from: string | null, index?: number): void {
    this.startMasking(listedId(number), index);
    if (this.masking === listedId(number)) this.maskFrom = from;
  }

  /** The names of the steps and groups that show mask `number`. */
  private maskOn(number: number): string[] {
    return usersOf(number, this.maskUsers, this.maskLists).map((u) => ('effect' in u ? this.stepName(u) : u.name));
  }

  /** Masks is on show: by the choice kept on this device, or, on a photo that
   *  has no mask yet, since its key was pressed. */
  get maskListOpen(): boolean {
    return this.recipe.masks?.some((m) => m.op?.length) ? this.tool.list : this.maskListAsked;
  }
  private maskListAsked = $state(false);

  toggleMaskList(): void {
    const open = !this.maskListOpen;
    this.maskListAsked = open;
    this.setTool({ list: open });
    if (open) this.showMasks();
  }

  unlinkMask(uid: string, index: number): void {
    const m = this.maskHolder(uid)?.mask;
    if (!m) return;
    const { lists, mask, number } = unlinkMask(this.plainLists(), $state.snapshot(m) as Mask, index);
    this.setLists(lists);
    this.putMask(uid, m, mask, index);
    // As one part among others, it cannot be taken apart.
    if (number) this.flash(`It has a mask of its own now: ${lists.masks![number - 1].name}`);
  }

  /** Take the mask off a step or a group; `forGood`, out of the list too, if
   *  nothing else uses it. */
  takeOffMask(uid: string, forGood = false): void {
    const s = this.maskHolder(uid);
    if (!s?.mask) return;
    const number = listedAs(s.mask);
    if (this.masking === uid || this.maskFrom === uid) this.endMasking();
    // Gone already, if nothing was drawn in it.
    if (!s.mask) return;
    delete s.mask;
    if (forGood && number && !this.maskUse(number).any) this.recipe.masks![number - 1].op = [];
    this.changed();
  }

  /** The mask open here as another one, under the name typed, for the step it
   *  was opened from alone. What was changed since it was opened goes with it:
   *  the one the others use is again as it was. */
  splitMask(): void {
    const number = listed(this.masking);
    const holder = this.maskFrom ? this.maskHolder(this.maskFrom) : undefined;
    const masks = this.plainLists().masks ?? [];
    const was = masks[number - 1];
    const name = this.maskDraft?.trim();
    if (!was || !holder?.mask || !name || listedAs(holder.mask) !== number) return;
    this.maskDraft = null;
    const kept = masks.map((m, i) => (i === number - 1 && this.maskWas ? { ...this.maskWas, name: m.name } : m));
    this.recipe.masks = [...kept, { ...was, name: freeName(name, masks) }];
    holder.mask = { ...holder.mask, op: [{ shape: 'mask', mode: 'add', mask: masks.length + 1 }] };
    this.masking = listedId(masks.length + 1);
    this.keepMask(this.masking);
    this.changed();
  }

  /** Remember mask `uid` as it is now, if it is one of the list's. */
  private keepMask(uid: string | null): void {
    const m = listed(uid) ? this.recipe.masks?.[listed(uid) - 1] : undefined;
    this.maskWas = m ? ($state.snapshot(m) as Mask) : null;
  }

  /** Give the mask open here the name typed for it, if one is being typed. */
  private nameMask(): void {
    const name = this.maskDraft;
    if (name === null) return;
    this.maskDraft = null;
    this.renameMask(listed(this.masking), name);
  }

  editMask(number: number): void {
    const from = this.masking && this.masking !== listedId(number) ? { id: this.masking, index: this.activeOp, from: this.maskFrom, was: this.maskWas } : null;
    const back = from ? [...this.maskBack, from] : [];
    if (!this.recipe.masks?.[number - 1]) return;
    this.openListed(number, null);
    this.maskBack = back;
  }

  newMask(start: Start): void {
    this.makeMask([this.newPart(start, 0)], null);
  }

  renameMask(number: number, name: string): void {
    const m = this.recipe.masks?.[number - 1];
    const text = name.trim();
    if (!m || !text || text === m.name) return;
    m.name = freeName(text, this.recipe.masks?.filter((o) => o !== m));
    if (listed(this.masking) === number) this.keepMask(this.masking);
    this.changed();
  }

  /** Take a mask out of the list, if nothing uses it. */
  removeMask(number: number): void {
    const m = this.recipe.masks?.[number - 1];
    if (!m || this.maskUse(number).any) return;
    // Emptied and unused, it goes with the next change (tidyLists).
    m.op = [];
    if (listed(this.masking) === number) this.stopMasking();
    else this.changed();
  }

  /** `uid` is a step or a group, which has its mask in the list. */
  private holdsOwn(uid: string): boolean {
    return !listed(uid) && !outlined(uid);
  }

  /**
   * Add a component to a step's mask (creating the mask if needed), make
   * it the active one and start editing.
   */
  addComponent(uid: string, shape: Start): void {
    const s = this.maskHolder(uid);
    if (!s) return;
    if (this.holdsOwn(uid)) {
      if (!s.mask?.op?.length) {
        if (typeof shape === 'string' || shape.shape !== 'mask') return this.makeMask([this.newPart(shape, 0)], uid);
        // One the photo has: that is all there is to do.
        s.mask = { op: [this.newPart(shape, 0)] };
        return this.changed();
      }
      const number = this.listedFor(uid);
      if (number) {
        this.openListed(number, uid);
        return this.addComponent(listedId(number), shape);
      }
    }
    s.mask ??= emptyMask();
    const ops = s.mask.op ?? [];
    const { ops: next, index } = insertOp(ops, this.newPart(shape, ops.length));
    s.mask.op = next;
    this.changed();
    if (this.masking === uid) this.selectComponent(uid, index);
    else this.startMasking(uid, index);
  }

  /** Make a component the active one, and the only one selected. */
  selectComponent(uid: string, index: number): void {
    // On a step's card the parts are its mask's: that is what opens.
    const had = this.holdsOwn(uid) ? listedAs(this.maskHolder(uid)?.mask) : 0;
    const number = had || (this.masking === uid ? 0 : this.holdsOwn(uid) ? this.listedFor(uid) : 0);
    if (number) {
      if (!had) this.changed();
      return this.openListed(number, uid, had ? undefined : index);
    }
    if (this.masking !== uid) this.startMasking(uid, index);
    else {
      this.activeOp = index;
      this.selected = [index];
      this.resetPen();
    }
  }

  /** The component being edited, if any. */
  get activeMaskOp(): MaskOp | null {
    if (this.activeOp === null) return null;
    return this.maskTarget?.mask?.op?.[this.activeOp] ?? null;
  }

  /** A newly active path with too few points to enclose anything carries on
   *  being drawn (a loop is drawn whole); a color range starts on its first. */
  private resetPen(): void {
    const op = this.activeMaskOp;
    this.penPoint = null;
    this.penPlacing = op?.shape === 'path' && !op.loop && op.points.length < 3;
    this.colorPin = op?.shape === 'color' && op.color?.length ? 0 : null;
  }

  /** Stop adding points to the path being drawn. */
  finishPen(): void {
    this.penPlacing = false;
  }

  /** Change the active path's points (a drag, or a point added). */
  setPenPoints(points: number[][], commit = true): void {
    if (!this.masking || this.activeOp === null || this.activeMaskOp?.shape !== 'path') return;
    this.updateMaskOp(this.masking, this.activeOp, { points }, commit);
  }

  /** Remove the picked point from the active path. */
  removePenPoint(): void {
    const op = this.activeMaskOp;
    const i = this.penPoint;
    if (op?.shape !== 'path' || i === null || !op.points[i]) return;
    this.setPenPoints(op.points.filter((_, k) => k !== i));
    this.penPoint = null;
  }

  /** Switch the picked point between a corner and a smooth point. */
  togglePenSmooth(): void {
    const op = this.activeMaskOp;
    const i = this.penPoint;
    const p = this.photoSize;
    if (op?.shape !== 'path' || i === null || !op.points[i] || !p) return;
    // Handles are laid out in the photo's own proportions (masks are
    // shares of the whole photo).
    this.setPenPoints(toggleSmooth($state.snapshot(op.points) as number[][], i, p.w, p.h));
  }

  /**
   * Add a component to the selection, or take it out (long press, or
   * shift / cmd / ctrl click). The active one stays put unless it is the
   * one taken out.
   */
  toggleSelected(uid: string, index: number): void {
    if (this.masking !== uid) return this.startMasking(uid, index);
    if (!this.selected.includes(index)) {
      this.selected = [...this.selected, index].sort((a, b) => a - b);
      this.activeOp ??= index;
      return;
    }
    this.selected = this.selected.filter((i) => i !== index);
    if (this.activeOp === index) {
      this.activeOp = this.selected.at(-1) ?? null;
      this.resetPen();
    }
  }

  /** The components that copy, cut and the sliders act on. */
  private targets(uid: string): number[] {
    const n = this.maskHolder(uid)?.mask?.op?.length ?? 0;
    if (this.masking !== uid) return [];
    return this.selected.filter((i) => i < n);
  }

  /** Set opacity, grow, refine or feather on every selected component. */
  setOpsBlend(uid: string, patch: { opacity?: number; grow?: number; feather?: number; refine?: number }, commit = true): void {
    const ops = this.maskHolder(uid)?.mask?.op;
    if (!ops) return;
    for (const i of this.targets(uid)) {
      const op = ops[i];
      // Defaults are left out, so recipes stay short.
      if (patch.opacity !== undefined) {
        if (patch.opacity >= 1) delete op.opacity;
        else op.opacity = patch.opacity;
      }
      if (patch.grow !== undefined) {
        if (patch.grow === 0) delete op.grow;
        else op.grow = patch.grow;
      }
      if (patch.feather !== undefined) {
        if (patch.feather <= 0) delete op.feather;
        else op.feather = patch.feather;
      }
      if (patch.refine !== undefined) {
        if (patch.refine <= 0) delete op.refine;
        else op.refine = patch.refine;
      }
    }
    this.changed(commit);
    if (patch.opacity === undefined) this.refreshEdges();
  }

  /** Copy the selected components (or, when not editing, the whole mask). */
  copyMaskOps(uid: string): void {
    const ops = plainOps(this.maskHolder(uid)?.mask);
    const pick = this.masking === uid ? this.targets(uid) : ops.map((_, i) => i);
    this.maskClipboard = $state.snapshot(pick.map((i) => ops[i])) as MaskOp[];
  }

  /** Copy the selected components, then remove them: with paste, a move. */
  cutMaskOps(uid: string): void {
    const pick = this.targets(uid);
    if (!pick.length) return;
    this.copyMaskOps(uid);
    this.removeMaskOps(uid, pick);
  }

  /** Paste copied components into a step's mask and select them. */
  pasteMaskOps(uid: string): void {
    const s = this.maskHolder(uid);
    if (!s || !this.maskClipboard.length) return;
    if (this.holdsOwn(uid)) {
      const pasted = pasteOps([], $state.snapshot(this.maskClipboard) as MaskOp[]).ops;
      if (!s.mask?.op?.length) {
        const next = fromPlain(pasted);
        // A copy of a whole mask that is in the list: the step uses the same one.
        if (listedAs(next)) {
          s.mask = next;
          return this.changed();
        }
        this.makeMask(next.op ?? [], uid);
        if (next.invert) {
          this.recipe.masks![listed(this.masking) - 1].invert = true;
          this.changed();
        }
        return;
      }
      const number = this.listedFor(uid);
      if (number) {
        this.openListed(number, uid);
        return this.pasteMaskOps(listedId(number));
      }
    }
    s.mask ??= emptyMask();
    // A plain copy: structuredClone cannot copy the reactive proxies.
    const { ops, indices } = pasteOps(plainOps(s.mask), $state.snapshot(this.maskClipboard) as MaskOp[]);
    Object.assign(s.mask, fromPlain(ops));
    this.changed();
    this.startMasking(uid, indices[0]);
    this.selected = indices;
  }

  /**
   * Switch a step's whole mask on or off, or with `index`, one of its
   * components. Off is kept in the recipe; on is left out, so recipes stay
   * short. While the whole mask is off, every component shows off, and the
   * components keep their own settings underneath, so switching the mask
   * back on restores them. Switching one component on while the mask is
   * off brings the mask back with only that component on, as the list
   * showed (glitchRx D-73, D-75).
   */
  toggleMaskOff(uid: string, index?: number): void {
    const m = this.maskHolder(uid)?.mask;
    if (!m) return;
    if (index !== undefined && m.off) {
      if (!m.op?.[index]) return;
      delete m.off;
      m.op.forEach((op, i) => {
        if (i === index) delete op.off;
        else op.off = true;
      });
      return this.changed();
    }
    const target = index === undefined ? m : m.op?.[index];
    if (!target) return;
    if (target.off) delete target.off;
    else target.off = true;
    this.changed();
  }

  /** Add a stroke to a brush component. */
  addStroke(uid: string, index: number, stroke: Stroke): void {
    const op = this.maskHolder(uid)?.mask?.op?.[index];
    if (op?.shape !== 'brush') return;
    op.stroke.push(stroke);
    this.changed();
  }

  /** Change one component's values (a path's points, a brightness range). */
  updateMaskOp(uid: string, index: number, patch: Partial<MaskOp>, commit = true): void {
    const ops = this.maskHolder(uid)?.mask?.op;
    if (!ops?.[index]) return;
    Object.assign(ops[index], patch);
    this.changed(commit);
  }

  /** Whether one component paints in, paints out or limits the others. */
  setMaskOpKind(uid: string, index: number, kind: MaskKind): void {
    const m = this.maskHolder(uid)?.mask;
    if (!m?.op?.[index]) return;
    const { order, ...next } = withKind(m, index, kind);
    Object.assign(m, next);
    if (this.masking === uid) {
      if (this.activeOp !== null) this.activeOp = order.indexOf(this.activeOp);
      this.selected = this.selected.map((i) => order.indexOf(i)).sort((a, b) => a - b);
    }
    this.changed();
  }

  /**
   * Remove components. Removing the last one removes the mask itself (an
   * empty mask would hide the step everywhere), which ends editing, or the
   * Collage piece it is the outline of.
   */
  removeMaskOps(uid: string, indices: number[]): void {
    const s = this.maskHolder(uid);
    const m = s?.mask;
    if (!s || !m?.op) return;
    // The next one in line may now say where the mask starts from.
    Object.assign(m, fromPlain(plainOps(m).filter((_, i) => !indices.includes(i)), m.invert));
    const of = outlined(uid);
    if (m.op.length === 0 && of) {
      // A piece's last part: the piece goes.
      const step = this.step(of.uid)!;
      this.dropPieces(step, (step.pieces ?? []).map((_, i) => i === of.i));
    } else if (m.op.length === 0 && listed(uid)) {
      // One of the list's: on this step alone, it goes, as the last part of a
      // step's mask always took it. While others use it, it stays, covering nothing.
      const from = this.maskFrom;
      if (from && usedOnce(listed(uid), this.maskUsers, this.maskLists)) return this.takeOffMask(from, true);
      delete m.invert;
      if (!this.maskUse(listed(uid)).any) return this.removeMask(listed(uid));
      this.activeOp = null;
      this.selected = [];
      this.resetPen();
    } else if (m.op.length === 0) {
      if (this.masking === uid) this.stopMasking();
      delete s.mask;
    } else if (this.masking === uid) {
      const before = this.activeOp;
      this.activeOp = afterRemoval(this.activeOp, indices);
      if (this.activeOp === null || before === null || indices.includes(before)) this.resetPen();
      this.selected = this.selected.flatMap((i) => {
        const j = afterRemoval(i, indices);
        return j === null ? [] : [j];
      });
    }
    this.changed();
  }

  /**
   * What holds the mask `uid` names: a step, or one of the user's groups
   * (0.16.0), whose mask blends the group's result as a step's does its own;
   * or a Collage piece's outline, in the setlist's list.
   */
  maskHolder(uid: string | null): { mask?: Mask } | undefined {
    if (outlined(uid)) {
      const mask = this.outlineOf(uid);
      return mask && { mask };
    }
    if (listed(uid)) {
      const mask = this.recipe.masks?.[listed(uid) - 1];
      return mask && { mask };
    }
    return uid ? (this.step(uid) ?? this.jamGroup(uid)) : undefined;
  }

  /**
   * The mask being edited: its holder, a step (with its number in the
   * stack, from 1) or a group, and how it is named.
   */
  get maskTarget(): {
    n: number;
    mask?: Mask;
    step?: StepState;
    group?: JamGroup;
    title: string;
    name: string;
    off: boolean;
    /** Its number in the setlist's list, if it is there; `listed` when it was
     *  opened from it, not as a Collage piece's. */
    number?: number;
    listed?: boolean;
    /** The steps and groups that show it, and the one whose card opened it. */
    on?: string[];
    from?: { id: string; name: string };
  } | null {
    const number = listed(this.masking);
    if (number) {
      const mask = this.recipe.masks?.[number - 1];
      if (!mask) return null;
      const from = this.maskFrom && listedAs(this.maskHolder(this.maskFrom)?.mask) === number ? { id: this.maskFrom, name: this.ownerName(this.maskFrom) } : undefined;
      return { n: 0, mask, title: `Mask: ${mask.name}`, name: mask.name, off: false, number, listed: true, on: this.maskOn(number), from };
    }
    const of = outlined(this.masking);
    const i = this.recipe.steps.findIndex((s) => s.uid === (of?.uid ?? this.masking));
    if (i >= 0) {
      const step = this.recipe.steps[i];
      const mask = of ? this.outlineOf(this.masking) : step.mask;
      if (of && !mask) return null;
      const number = of ? this.recipe.pieces?.[(step.pieces?.[of.i] ?? 0) - 1]?.mask : undefined;
      return { n: i + 1, number, mask, step, title: `Step ${i + 1}: ${this.stepName(step)}`, name: this.stepName(step), off: !step.enabled };
    }
    const group = this.masking ? this.jamGroup(this.masking) : undefined;
    if (!group || !this.recipe.steps.some((s) => s.group === group.id)) return null;
    return { n: 0, mask: group.mask, group, title: `Group: ${group.name}`, name: group.name, off: !!group.off };
  }

  /**
   * Edit this step's mask on the stage, with component `index` active
   * (by default the last one, usually the newest).
   */
  startMasking(uid: string, index?: number): void {
    this.wake();
    if (this.cropping || this.rawing) return;
    const outline = !!outlined(uid);
    this.nameMask();
    if (!outline) this.leaveFor('mask');
    // Open already (parts were pasted into it): still for the same step.
    if (this.masking !== uid) {
      this.maskFrom = null;
      this.keepMask(uid);
    }
    const n = this.maskHolder(uid)?.mask?.op?.length ?? 0;
    const was = this.unframed;
    this.masking = uid;
    this.activeOp = index ?? (n ? n - 1 : null);
    this.selected = this.activeOp === null ? [] : [this.activeOp];
    this.resetPen();
    this.fullView = false;
    if (this.unframed !== was) this.restage();
    else this.refreshPictures();
    this.refreshEdges();
  }

  /** Done with a mask; with a Collage piece's, done cutting. */
  stopMasking(): void {
    if (outlined(this.masking)) return this.stopCollage();
    this.nameMask();
    const back = this.maskBack.at(-1);
    const rest = this.maskBack.slice(0, -1);
    this.endMasking();
    if (!back) return;
    const piece = outlined(back.id);
    if (piece) this.startCollage(piece.uid, 'cut');
    if (!this.maskHolder(back.id)?.mask) return;
    this.startMasking(back.id, back.index ?? undefined);
    this.maskFrom = back.from;
    this.maskWas = back.was;
    this.maskBack = rest;
  }

  private endMasking(): void {
    if (!this.masking) return;
    const was = this.unframed;
    const number = listed(this.masking);
    const from = this.maskFrom;
    const made = this.maskNew === number;
    this.maskBack = [];
    this.masking = this.maskFrom = this.maskDraft = this.maskWas = null;
    this.maskNew = 0;
    this.activeOp = null;
    this.selected = [];
    this.penPlacing = false;
    this.penPoint = null;
    this.colorPin = null;
    this.dropPicture('step');
    this.maskEdges = new Map();
    this.edgeKeys.clear();
    if (was && !this.unframed) this.restage();
    if (!number || this.recipe.masks?.[number - 1]?.op?.some(drawn)) return;
    // Made just now and never drawn: the step it was for has none, as before.
    const holder = made && from ? this.maskHolder(from) : undefined;
    if (holder && listedAs(holder.mask) === number) delete holder.mask;
    this.removeMask(number);
  }

  /**
   * photoRx (D-64): the stage's picture changed shape (the frame and crop
   * left off for masking, or put back): start again at fit with a fresh
   * preview, and no patches from the other picture.
   */
  restage(): void {
    this.view = FIT;
    this.dropPatches();
    this.originalKey = '';
    this.render();
  }

  setTool(patch: Partial<ToolState>): void {
    Object.assign(this.tool, patch);
    storageSet(TOOL_KEY, JSON.stringify($state.snapshot(this.tool)));
  }

  /**
   * How to ask the server about the mask being edited, with another mask in
   * its place: the setlist and where that goes, and a key of all it reads (the
   * photo, and the steps before it). Null while its step does not run.
   */
  private maskProbe(): { key: string; ask: (mask: Mask) => Promise<Light> } | null {
    const doc = this.doc;
    const uid = this.masking;
    if (!doc || !uid) return null;
    const recipe = this.stageDto();
    const running = this.recipe.steps.filter((s) => this.runs(s));
    // An outline, and any mask that says so, reads the original photo: that is, what
    // a first step gets, with no smush whose steps are kept under it.
    // One of the list's with a part that reads the picture at the step is asked
    // about there, in the step's own place.
    const at = this.readsStep ? this.reader : null;
    const of = outlined(uid)?.uid ?? (at ? 0 : listed(uid));
    if (of) {
      const own = running.findIndex((s) => s.uid === of);
      if (own < 0 && !listed(uid)) return null;
      // One of the list's needs no step of its own: any will carry it.
      const { group: _g, ...alone } = own < 0 ? { effect: 'hsl', seed: '0', params: {} } : recipe.steps[own];
      recipe.steps = [alone];
      delete recipe.groups;
      if (recipe.smush?.jams) delete recipe.smush;
    }
    const holder = at ?? uid;
    const step = of ? 0 : running.findIndex((s) => s.uid === holder);
    const group = step < 0 ? this.wireGroupNumber(holder) : undefined;
    if (step < 0 && !group) return null;
    const first = group ? running.findIndex((s) => s.group === holder) : step;
    // Nor do the lists matter to an outline's: they hold what is being drawn.
    const lists = of || !usesLists(recipe, first) ? { masks: null, pieces: null } : {};
    const key = JSON.stringify([doc.id, { ...recipe, ...lists, steps: recipe.steps.slice(0, first), groups: null }]);
    const ask = async (mask: Mask) => {
      const asked = group
        ? { ...recipe, groups: recipe.groups?.map((g, i) => (i === group - 1 ? { ...g, mask } : g)) }
        : { ...recipe, steps: recipe.steps.map((s, i) => (i === step ? { ...s, mask } : s)) };
      return readAlpha(await api.maskView(doc.id, asked, Math.max(0, step), [255, 255, 255], group));
    };
    return { key, ask };
  }

  /**
   * The step or group whose picture the mask being edited gets, where a part
   * reads the picture at the step: for one of the list's, the one it was opened
   * from, or else the first that uses it. A piece is cut from the original.
   */
  private get reader(): string | null {
    const uid = this.masking;
    if (!uid || outlined(uid)) return null;
    const n = listed(uid);
    if (!n) return uid;
    const running = this.recipe.steps.filter((s) => this.runs(s));
    const runs = (id: string) => running.some((s) => s.uid === id || s.group === id);
    if (this.maskFrom && runs(this.maskFrom)) return this.maskFrom;
    const first = usersOf(n, this.maskUsers, this.maskLists).map((u) => ('effect' in u ? u.uid : u.id));
    return first.find(runs) ?? null;
  }

  /** A part of the mask being edited reads the picture at the step. */
  private get readsStep(): boolean {
    const ops = partsIn(this.maskTarget?.mask?.op ?? [], this.maskLists);
    return !outlined(this.masking) && ops.some((op) => (op.shape === 'brightness' || op.shape === 'color') && !op.original);
  }

  private dropPicture(which: 'original' | 'step'): void {
    this.pictureKeys[which] = '';
    if (this.maskPictures[which]) this.maskPictures = { ...this.maskPictures, [which]: null };
  }

  /**
   * The setlist that makes a picture mask parts read: what a first step gets,
   * with no smush whose steps are kept under it, or the picture as it reaches
   * the step or group `uid`. The whole photo: masks are shares of it.
   */
  private pictureDto(which: 'original' | 'step', uid: string | null): RecipeDto | null {
    const { crop: _c, crop_result: _r, frame, ...whole } = this.dto();
    const recipe = withTurns(whole, frame);
    if (which === 'original') {
      if (recipe.smush?.jams) delete recipe.smush;
      delete recipe.groups;
      delete recipe.masks;
      delete recipe.pieces;
      return { ...recipe, steps: [] };
    }
    const running = this.recipe.steps.filter((s) => this.runs(s));
    const own = running.findIndex((s) => s.uid === uid);
    const first = own < 0 ? running.findIndex((s) => s.group === uid) : own;
    if (first < 0) return null;
    // Inside a group, what comes is not blended yet: the steps before it in
    // the same one count for themselves.
    const inside = own < 0 ? undefined : recipe.steps[own].group;
    const steps = recipe.steps.slice(0, first).map((s) => {
      if (inside === undefined || s.group !== inside) return s;
      const { group: _g, ...alone } = s;
      return alone;
    });
    const made = { ...recipe, steps };
    if (!usesLists(made, first)) {
      delete made.masks;
      delete made.pieces;
    }
    return made;
  }

  /**
   * Fetch the pictures that color and brightness parts read, each when a part
   * needs it and what makes it changed. The setlist's own masks need the
   * original too, for their thumbnails.
   */
  private refreshPictures(): void {
    const doc = this.doc;
    if (!doc) return;
    const uid = this.reader;
    const target = this.maskTarget;
    const lists = this.maskLists;
    const reading = target ? partsIn(target.mask?.op ?? [], lists).filter((op) => op.shape === 'brightness' || op.shape === 'color') : [];
    const wants = {
      // On no step yet, the original stands in for the step's (rx-ui).
      original: !!lists.masks || reading.some((op) => op.original || !uid || !!outlined(this.masking)),
      step: !!uid && this.readsStep,
    };
    if (!wants.step) this.dropPicture('step');
    const asks = (['original', 'step'] as const).flatMap((which) => {
      const recipe = wants[which] ? this.pictureDto(which, uid) : null;
      const key = recipe && JSON.stringify([doc.id, recipe]);
      return recipe && key && key !== this.pictureKeys[which] ? [{ which, recipe, key }] : [];
    });
    if (!asks.length) return;
    this.busy = true;
    this.pictureQueue.request(async () => {
      for (const { which, recipe, key } of asks) {
        if (this.doc?.id !== doc.id || this.pictureKeys[which] === key) continue;
        this.pictureKeys[which] = key;
        try {
          const { blob } = await api.preview(doc.id, recipe, false, undefined, PICTURE);
          const read = await readPicture(blob);
          if (this.doc?.id === doc.id && this.pictureKeys[which] === key) this.maskPictures = { ...this.maskPictures, [which]: read };
        } catch (e) {
          if (this.pictureKeys[which] === key) this.pictureKeys[which] = '';
          // A picture too heavy to read live is not worth an error banner.
          if (!(e instanceof api.ApiError && e.status === 503)) this.fail(e);
        }
      }
    });
  }

  /**
   * Fetch the refined parts of the mask being edited, as the engine draws each
   * alone. Asked when a change is done, not at each move of a finger, and while
   * a slider of the edge moves: the picture settles onto the photo's edges.
   */
  private refreshEdges(): void {
    const lists = this.plainLists();
    const mine = $state.snapshot(this.maskTarget?.mask?.op ?? []) as MaskOp[];
    // Those inside the named masks it uses, too.
    const ops = partsIn(mine, lists).filter((op) => op.refine);
    const probe = ops.length ? this.maskProbe() : null;
    if (!probe) return;
    const uid = this.masking;
    const wanted = ops.map((op) => {
      const { opacity: _o, off: _off, ...part } = op;
      const one = { ...part, mode: 'add' } as MaskOp;
      return { shape: shapeKey(op), one, key: `${probe.key} ${JSON.stringify(partsIn([one], lists))}` };
    });
    if (wanted.every((w) => this.edgeKeys.get(w.shape) === w.key)) return;
    this.busy = true;
    this.edgeQueue.request(async () => {
      try {
        for (const w of wanted) {
          if (this.masking !== uid) return;
          if (this.edgeKeys.get(w.shape) === w.key) continue;
          const read = await probe.ask({ op: [w.one] });
          if (this.masking !== uid) return;
          // Those of shapes that are gone are let go.
          const keep = new Set(wanted.map((x) => x.shape));
          this.maskEdges = new Map([...this.maskEdges].filter(([k]) => keep.has(k))).set(w.shape, read);
          for (const k of this.edgeKeys.keys()) if (!keep.has(k)) this.edgeKeys.delete(k);
          this.edgeKeys.set(w.shape, w.key);
        }
      } catch (e) {
        if (!(e instanceof api.ApiError && e.status === 503)) this.fail(e);
      }
    });
  }

  // -------------------------------------------------------------------------
  // photoRx: opening a photo, and saving its edit

  /**
   * Edit a photo: save what the last one has waiting, then load this
   * one's edit, as its own history.
   */
  async open(photo: EditPhoto): Promise<void> {
    if (this.doc?.id === photo.id) return;
    // photoRx: moving from photo to photo (the strip, the arrow keys),
    // nothing is asked of the server until one is settled on: a raw's
    // first develop takes about two seconds, and every photo skipped past
    // started one (Phil, 2026-12-06). The first photo opens at once.
    const moving = this.doc !== null;
    this.nameMask();
    void this.flush();
    this.edit = null;
    this.dormant = false;
    clearTimeout(this.masksTimer);
    this.maskListAsked = false;
    this.rawFailed = false;
    this.endCrop();
    this.dropPatches();
    this.view = FIT;
    this.endWork();
    this.dropPicture('original');
    this.doc = photo;
    this.names.set(photo.id, photo.name);
    this.working = `Opening ${photo.name}`;
    this.endRaw();
    this.rawWhite = null;
    this.recipe = emptyRecipe();
    this.opened = {};
    this.tried = null;
    this.setCuts([]);
    this.collapsed = {};
    this.editingSteps = false;
    // What was not read yet is said over the next photo, with this one's name.
    if (this.error && this.unsaved && this.was !== null && !this.error.startsWith(NOT_YET)) this.ontrouble?.(this.names.get(this.was) ?? 'A photo', this.error);
    this.error = null;
    this.saving = '';
    this.setImage(null);
    this.setOriginal(null, '');
    // photoRx: the last photo's size is not this one's (it made the zoom
    // fit the wrong shape until the first render).
    this.sized = null;
    this.stored = null;
    void this.loadStored(photo);
    this.previewSize = null;
    this.zoomWhenSized = null;
    this.history = new History(this.snapshot());
    this.canUndo = this.canRedo = false;
    this.unreadable = null;
    // Until its saved edit is here, the recipe is not this photo's: nothing
    // is saved, and Crop waits (`reading`).
    let read = () => {};
    const reading = { done: new Promise<void>((ok) => (read = ok)) };
    this.reading = reading;
    try {
      // Not just "is it this photo": opened, left and opened again, the
      // first time's answer must not pass for the second's.
      await this.readEdit(photo, moving, () => this.reading === reading && this.doc?.id === photo.id);
    } finally {
      if (this.reading === reading) this.reading = null;
      read();
    }
  }

  /** The color tools with no color left to change, by uid, and the place in
   *  the list where each would have some. */
  private colorless = $derived.by(() => colorless(this.recipe, (s) => this.runs(s)));

  /** Whether a step does nothing here, and would above the b&w step. */
  belowGray(uid: string): boolean {
    return this.colorless.has(uid);
  }

  /** Move a step to where the photo still has its colors. */
  moveAboveGray(uid: string): void {
    const to = this.colorless.get(uid);
    const step = this.step(uid);
    if (!step || to === undefined) return;
    const rest = this.recipe.steps.filter((s) => s.uid !== uid);
    rest.splice(to, 0, step); // above it in the list, so the place holds
    this.recipe.steps = rest;
    this.changed();
  }

  /** The open photo's saved edit is on its way. */
  private reading: { done: Promise<void> } | null = null;

  /** The rest of `open`: the photo's saved edit, and its first render. */
  private async readEdit(photo: EditPhoto, moving: boolean, still: () => boolean): Promise<void> {
    if (moving) {
      await new Promise((ok) => setTimeout(ok, OPEN_SETTLE_MS));
      if (!still()) return; // moved on meanwhile
    }
    // photoRx: a raw is not developed until a tool is touched (Phil,
    // 2026-12-06): until then the stage shows its preview picture, as the
    // photo view does, so moving through raws costs nothing. A JPEG
    // renders in tens of milliseconds and opens as before.
    if (photo.raw) this.dormant = true;
    else void this.loadRaw(photo.id);
    try {
      const [{ saved, edit }] = await Promise.all([openEdit(photo.id, this.saves), this.init()]);
      if (!still()) return; // moved on meanwhile
      // Without the tools' list every step would look unknown, and be left out.
      if (!this.config) throw new Error('the tools did not load');
      const odd = unknownIn(saved, (id) => !!this.effect(id));
      if (odd) throw new Error(`it has ${odd}, which this version does not know`);
      this.edit = edit;
      this.recipe = fromSaved(saved, (e) => this.effect(e));
      this.numberSteps();
      this.history = new History(this.snapshot());
      this.revision++;
      if (this.dormant) {
        this.working = null;
        this.showMasks();
      } else this.render();
    } catch (e) {
      if (!still()) return;
      // The saved edit could not be read (a setting this build does not
      // know, a damaged project): the editor starts empty, and saving that
      // would replace the edit for good. So nothing is saved for this photo
      // until it is opened again; the edit stays as it was.
      this.unreadable = photo.id;
      const why = e instanceof Error ? e.message : String(e);
      this.unsavedWhy = `This photo's edit could not be read (${why}). Changes here are not saved, so it is kept as it was.`;
      this.failSave(photo.id, this.unsavedWhy);
    }
  }

  /** What became of a save (saves.ts), for a photo still open or not. */
  private saves = {
    saved: (id: number, stamp: number | null) => {
      this.onsaved?.(id, stamp);
      if (this.edit?.id !== id) return;
      this.saving = 'saved';
      if (this.error?.startsWith(NOT_YET)) this.error = null;
    },
    waiting: (id: number, why: string) => this.trouble(id, `${NOT_YET}: ${why}. Trying again.`),
    refused: (id: number, why: string, elsewhere: boolean) => {
      if (this.doc?.id === id) {
        this.saving = '';
        // Whatever is changed next is on top of an edit the server no
        // longer has: not saved until the photo is opened again.
        if (elsewhere) [this.unreadable, this.unsavedWhy] = [id, ELSEWHERE];
      }
      this.trouble(id, elsewhere ? ELSEWHERE : `Not saved: ${why}`);
    },
  };

  /** Told of a failed save when its photo is no longer open here. */
  ontrouble: ((name: string, why: string) => void) | null = null;

  /** The names of the photos opened, for that. */
  private names = new Map<number, string>();

  /** `error` is about saving: a preview that works does not clear it. */
  private unsaved = false;
  /** The photo it is about. */
  private was: number | null = null;

  private failSave(id: number, why: string): void {
    this.fail(new Error(why));
    this.unsaved = true;
    this.was = id;
  }

  private trouble(id: number, why: string): void {
    if (this.doc?.id === id) this.failSave(id, why);
    else this.ontrouble?.(this.names.get(id) ?? 'A photo', why);
  }

  /** A photo whose saved edit could not be read, or was changed somewhere
   *  else since: never saved over. */
  private unreadable = $state<number | null>(null);

  /** Why, for as long as that is so: the message it came with can be put away. */
  private unsavedWhy = '';

  /** Say again why this photo's changes are not saved. */
  sayUnsaved(): void {
    if (this.doc) this.failSave(this.doc.id, this.unsavedWhy);
  }

  /** Whether this photo's changes are not being saved (`unreadable`). */
  get notSaving(): boolean {
    return this.doc !== null && this.unreadable === this.doc.id;
  }

  /** Leave edit mode: save what is waiting, and let the pictures go. */
  close(): void {
    clearTimeout(this.masksTimer);
    this.nameMask();
    void this.flush();
    this.endCrop();
    this.endRaw();
    this.edit = null;
    this.doc = null;
    this.editingSteps = false;
    this.comparing = false;
    this.setImage(null);
    this.setOriginal(null, '');
  }

  /** Save the edit a moment from now (another change restarts the wait). */
  private scheduleSave(): void {
    const doc = this.doc;
    // Nor before its saved edit has been read: this would replace it.
    if (!doc || this.unreadable === doc.id || this.reading || this.edit?.id !== doc.id) return;
    const r = $state.snapshot(this.recipe) as RecipeState;
    // No steps and no crop: the photo goes back to its original.
    this.edit.hold({
      recipe: this.dto(true),
      state: r.steps.length || r.smush || r.crop || r.frame || r.paper || developSet(r.develop) ? stamped(r, (e) => this.effect(e)) : null,
    });
    this.saving = 'waiting';
    clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => void this.flush(), SAVE_MS);
  }

  /** Save what is waiting, now. */
  async flush(): Promise<void> {
    clearTimeout(this.saveTimer);
    if (!this.edit?.held) return;
    this.saving = 'saving';
    await this.edit.flush();
  }

  // -------------------------------------------------------------------------
  // The recipe

  /** The setlist as the server gets it. `whole`: as it is kept and exported,
   *  with its names and the canvas, which the page draws on the stage itself. */
  dto(whole = false, from?: RecipeState): RecipeDto {
    const r = from ?? ($state.snapshot(this.recipe) as RecipeState);
    return {
      encoding: r.encoding,
      channels: r.channels,
      ...(r.crop ? { crop: r.crop, crop_result: true } : {}),
      ...(r.frame && Object.keys(r.frame).length ? { frame: r.frame } : {}),
      ...(whole && r.paper ? { paper: r.paper } : {}),
      ...(r.develop && Object.keys(r.develop).length ? { develop: r.develop } : {}),
      ...listsOf(r),
      ...this.wireGroups(r, whole),
    };
  }

  /**
   * The steps that run, and the user's groups among them (0.16.0, as
   * glitchRx 0.10.0): a group switched off leaves its steps out, as a
   * step's own switch does, and a group with no steps running is left
   * out. Each step in a group names it by its place in `groups`, from 1.
   * The names go only where names do (`names`); preset groups are UI only.
   * A smush's kept steps go in its own list, first, numbering groups with
   * the steps below.
   */
  private wireGroups(r: RecipeState, names: boolean): { steps: WireStep[]; groups?: GroupDto[]; smush?: SmushDto } {
    const mine = new Map(
      (r.groups ?? []).filter((g): g is JamGroup => !groups.isPreset(g)).map((g) => [g.id, g]),
    );
    const out: GroupDto[] = [];
    const number = new Map<string, number>();
    const wire = (list: StepState[]): WireStep[] => {
      const steps: WireStep[] = [];
      for (const { effect, effect_version, seed, name, params, mask, pieces, order, text, shape, enabled, group } of list) {
        const g = group ? mine.get(group) : undefined;
        if (!enabled || g?.off) continue;
        let n: number | undefined;
        if (g) {
          n = number.get(g.id);
          if (n === undefined) {
            out.push({
              ...(names ? { name: g.name } : {}),
              ...(g.opacity !== undefined && g.opacity < 1 ? { opacity: g.opacity } : {}),
              ...(g.mask ? { mask: g.mask } : {}),
            });
            n = out.length;
            number.set(g.id, n);
          }
        }
        steps.push({
          effect,
          ...(effect_version === undefined ? {} : { effect_version }),
          seed,
          ...(names && name ? { name } : {}),
          params,
          ...(mask ? { mask } : {}),
          ...(pieces?.length ? { pieces, ...(order ? { order } : {}) } : {}),
          ...(text ? { text } : {}),
          ...(shape ? { shape } : {}),
          ...(n ? { group: n } : {}),
        });
      }
      return steps;
    };
    const kept = r.smush ? wire(r.smush.jams) : [];
    const steps = wire(r.steps);
    const smush = r.smush && {
      picture: r.smush.picture,
      count: r.smush.count,
      ...(kept.length ? { jams: kept } : {}),
    };
    return { steps, ...(out.length ? { groups: out } : {}), ...(smush ? { smush } : {}) };
  }

  /**
   * The recipe for the pictures on the stage (preview, patches, the
   * original). photoRx (D-64): while a mask is edited on a turned or
   * tilted photo, without the frame and the crop, so the stage shows the
   * whole photo upright and level, which is where masks lie. Painting
   * through the frame is for later.
   */
  private stageDto(): RecipeDto {
    if (this.tried) return this.dto(false, this.tried);
    const r = this.dto();
    // While its pieces are cut, a Collage's copies are out of the way; moving,
    // one in the air is drawn by the stage.
    const uid = this.collage?.id;
    const i = uid && (this.cutting || this.lifted !== null) ? this.recipe.steps.filter((s) => this.runs(s)).findIndex((s) => s.uid === uid) : -1;
    if (i >= 0) {
      const { pieces, order, ...step } = r.steps[i];
      if (this.placing) {
        const had = { pieces, order };
        const { lists, ...left } = withPile(r, had, pileOf(r, had).filter((_, k) => k !== this.lifted));
        r.pieces = lists.pieces;
        if (left.pieces.length) Object.assign(step, left);
      }
      r.steps[i] = step;
    }
    this.withoutAloft(r);
    if (!this.unframed) return r;
    const { crop: _c, crop_result: _r, frame, ...whole } = r;
    return withTurns(whole, frame);
  }

  /** A mask is being edited on a straightened or tilted photo: the stage
   *  leaves the frame and crop off. Quarter turns stay: masks lie on the
   *  photo the right way up (lib/turn.ts). */
  get unframed(): boolean {
    const f = this.recipe.frame;
    return (!!this.masking || !!this.retouching || !!this.collage || !!this.thingStep) && !!f && !!(f.angle || f.vertical || f.horizontal);
  }

  /** The canvas round the picture on the stage. Not on a level picture shown for
   *  a tilted one: it was made for the other. */
  get stagePaper(): Paper | undefined {
    return this.unframed ? undefined : this.recipe.paper;
  }

  /** The text or the shape whose step's card is open, if it runs: it can be moved on
   *  the photo. Not while something else has the fingers. */
  get thingStep(): { uid: string; it: Thing } | undefined {
    if (!this.doc || this.drawing || this.collage || this.cropping || this.rawing || this.pipette) return undefined;
    const s = this.recipe.steps.find((s) => (s.text || s.shape) && !!this.opened[s.uid] && this.runs(s));
    return s && { uid: s.uid, it: s.text ? { kind: 'text', ...s.text } : { kind: 'shape', ...s.shape! } };
  }

  setText(uid: string, patch: Partial<Colored>, commit = true): void {
    const step = this.step(uid);
    if (!step?.text) return;
    step.text = { ...step.text, ...patch };
    this.changed(commit);
  }

  /** A text or a shape, as its card or a finger on the photo has it now. */
  setThing(uid: string, it: Thing, commit = true): void {
    const step = this.step(uid);
    if (!step) return;
    const { kind, off: _off, ...rest } = it;
    Object.assign(step, { [kind]: rest });
    // In the air it is not in the picture: nothing to render.
    if (this.aloft !== uid) this.changed(commit);
    else if (commit) this.commit();
  }

  /** The text or shape a finger moves: the pictures are made without it. */
  private aloft = $state<string | null>(null);
  /** The same, until a picture on the stage has it again: the stage draws it. */
  private aloftShown = $state<string | null>(null);

  /** What the stage draws itself, over the photo. */
  get heldStep(): { uid: string; opacity: number } | null {
    const s = this.aloftShown === null ? undefined : this.step(this.aloftShown);
    return s ? { uid: s.uid, opacity: this.opacity(s) } : null;
  }

  /**
   * A finger starts to move a text or a shape on the photo, or lets it go. The
   * picture is made once without it and once with it, and not for every move: the
   * steps after it can take longer than a finger waits. One with a mask stays in the
   * picture, as the stage cannot draw it so.
   */
  holdThing(uid: string | null): void {
    if (!this.liftThing(uid)) return;
    this.redraw();
    this.heldUntil = this.revision;
  }

  private liftThing(uid: string | null): boolean {
    if (uid === this.aloft || (uid !== null && (!this.step(uid) || this.step(uid)!.mask))) return false;
    this.aloft = uid;
    if (uid !== null) this.aloftShown = uid;
    return true;
  }

  /** Nothing is in the air: another photo, another screen. */
  private landThing(): void {
    this.aloft = this.aloftShown = null;
  }

  /** `r` with the thing in the air not to be seen. */
  private withoutAloft(r: RecipeDto): void {
    if (this.aloft === null) return;
    const i = this.recipe.steps.filter((s) => this.runs(s)).findIndex((s) => s.uid === this.aloft);
    if (i >= 0 && r.steps[i]) r.steps[i] = { ...r.steps[i], params: { ...r.steps[i].params, [OPACITY_KEY]: '0' } };
  }

  /** The step last picked on the photo, for the list to bring its card up. */
  pickedThing = $state.raw<{ uid: string } | null>(null);

  /**
   * A tap at `q` on the picture, which is `at` large on the stage: the text or shape
   * there is in hand. In the photo its step's card opens; on the canvas, the Canvas
   * tab with it. False when there is none.
   */
  pickThing(q: [number, number], at: { w: number; h: number }): boolean {
    if (!this.doc || this.drawing || this.collage || this.cropping || this.rawing || this.pipette) return false;
    const photo = this.photoSize;
    if (!photo) return false;
    const { w, h } = photo;
    const paper = openedPaper($state.snapshot(this.stagePaper) as Paper | undefined);
    const steps = insideOf(this.recipe.steps, (s) => this.runs(s), (s) => this.stepName(s));
    const view = viewOf(photo, tiltMatrix(this.unframed ? LEVEL : this.cropTilt, w, h), cropRect(this.unframed ? undefined : this.recipe.crop, w, h), at);
    // While something in the photo is in hand, what the canvas has over it is
    // faint: it comes after everything in the photo.
    const key = (this.canvasFaded ? thingUnder({ paper: openedPaper(undefined), steps }, view, q, at, 14) : null) ?? thingUnder({ paper, steps }, view, q, at, 14);
    if (key === null) return false;
    const step = this.recipe.steps.find((s) => stepKey(s.uid) === key);
    if (!step) {
      void this.startCrop(key);
      return true;
    }
    this.stopEditingSteps();
    if (step.group) delete this.collapsed[step.group];
    if (!this.opened[step.uid]) this.openOnly(step.uid);
    this.pickedThing = { uid: step.uid };
    return true;
  }

  /** Something in the photo is being worked on, so what the canvas has over it
   *  steps aside. */
  get canvasFaded(): boolean {
    return !!this.masking || !!this.drawing || !!this.collage || !!this.thingStep || !!this.retouching;
  }

  /** A shape in the middle of what the crop leaves of the photo. */
  private freshShape(): Figure {
    const { w, h } = this.cropSize ?? { w: 3, h: 2 };
    const c = this.recipe.crop;
    return newFigure(w, h, c ? { ...c } : undefined);
  }

  /** Words in the middle of what the crop leaves of the photo. */
  private freshText(): Colored {
    const { w, h } = this.cropSize ?? { w: 3, h: 2 };
    const c = this.recipe.crop;
    return { ...newText('Text', w, h, c ? { ...c } : undefined), color: '#ffffff' };
  }

  private snapshot(): string {
    return JSON.stringify($state.snapshot(this.recipe));
  }

  /**
   * Call after every recipe mutation. `commit: false` while a slider or a
   * handle moves: the preview follows, and history (and saving) waits for
   * the commit when it settles.
   */
  changed(commit = true): void {
    this.tidyGroups();
    this.tidyLists();
    if (this.maskNew && this.recipe.masks?.[this.maskNew - 1]?.op?.some(drawn)) this.maskNew = 0;
    this.numberSteps();
    this.revision++;
    this.render();
    if (commit) this.commit();
  }

  /** Number the steps (stepnames.ts), those kept in a smush first. */
  private numberSteps(): void {
    const { smush, steps } = this.recipe;
    const kept = smush?.jams ?? [];
    const all = [...kept, ...steps];
    const numbered = numberSteps(all);
    if (numbered === all) return;
    if (smush && kept.length) smush.jams = numbered.slice(0, kept.length);
    this.recipe.steps = numbered.slice(kept.length);
  }

  /** Record the current recipe in history (no-op if unchanged), and save it. */
  commit(): void {
    if (this.masking) this.refreshEdges();
    const snap = this.snapshot();
    if (!this.history.commit(snap)) return;
    this.canUndo = this.history.canUndo;
    this.canRedo = this.history.canRedo;
    this.scheduleSave();
  }

  undo(): void {
    this.restore(this.history.undo());
  }

  redo(): void {
    this.restore(this.history.redo());
  }

  private restore(snap: string | null): void {
    if (snap === null) return;
    this.recipe = JSON.parse(snap) as RecipeState;
    this.canUndo = this.history.canUndo;
    this.canRedo = this.history.canRedo;
    // Undoing past "Add mask" ends editing; undoing an added component
    // moves the selection to the one before it.
    // photoRx: undoing past adding the Retouch step ends placing spots.
    if (this.retouching) {
      const n = this.step(this.retouching) ? this.spots(this.retouching).length : undefined;
      if (n === undefined) this.stopRetouching();
      else if (this.activeSpot !== null && this.activeSpot >= n) this.activeSpot = n ? n - 1 : null;
    }
    // Undoing past adding the Collage step ends work on it, and past its
    // first piece, moving.
    if (this.collage) {
      this.lifted = this.held = null;
      if (this.activePiece !== null && !this.outlineOf(this.masking)) this.endMasking();
      const n = this.pile.length;
      if (!this.step(this.collage.id) || (this.placing && !n)) this.endCollage();
      else if (this.placing && (this.activeCopy === null || this.activeCopy >= n)) this.activeCopy = n - 1;
    }
    if (this.masking) {
      const mask = this.maskHolder(this.masking)?.mask;
      const n = mask && (mask.op?.length ?? 0);
      if (n === undefined) this.endMasking();
      else {
        if (this.activeOp !== null && this.activeOp >= n) this.activeOp = n ? n - 1 : null;
        this.selected = this.selected.filter((i) => i < n);
        if (this.activeOp !== null && !this.selected.includes(this.activeOp)) this.selected.push(this.activeOp);
        const op = this.activeMaskOp;
        if (this.penPoint !== null && (op?.shape !== 'path' || this.penPoint >= op.points.length)) this.penPoint = null;
      }
    }
    this.revision++;
    this.render();
    if (this.masking) this.refreshEdges();
    this.scheduleSave();
  }

  /** The step's label: its own name, or its effect numbered when there are several (Curves-0, Curves-1). */
  stepName(step: StepState): string {
    return step.name ?? this.effectLabel(step);
  }

  /** The effect's label (Curves, Curves-1), shown in grey beside a step's own name. */
  effectLabel(step: StepState): string {
    // photoRx: the plain name, where glitchRx (stepnames.ts) uses the id.
    const n = this.stepNumber(step);
    const name = this.effectName(step.effect);
    return n ? `${name}-${n}` : name;
  }

  /** Give a step its own name (D-82); blank goes back to the effect's. */
  renameStep(uid: string, name: string): void {
    const s = this.step(uid);
    if (!s) return;
    const clean = name.replace(/\s+/g, ' ').trim().slice(0, MAX_JAM_NAME);
    if ((s.name ?? '') === clean) return;
    if (clean) s.name = clean;
    else delete s.name;
    this.changed();
  }

  /** Just the number part of the label ('' when the effect is there once). */
  stepNumber(step: StepState): string {
    return stepNumber(step, this.recipe.steps);
  }

  step(uid: string): StepState | undefined {
    return this.recipe.steps.find((s) => s.uid === uid);
  }

  /** Add a step, its card open. Returns its uid. */
  addStep(effect: string): string {
    const uid = newUid();
    const step: StepState = { uid, effect, seed: randomSeed(), params: {}, enabled: true, ...(effect === 'text' ? { text: this.freshText() } : effect === 'shape' ? { shape: this.freshShape() } : {}) };
    // photoRx: lens corrections belong before every other step (0.13.0),
    // so the Lens step goes to the top; the rest go to the end.
    if (FIRST_STEPS.has(effect)) this.recipe.steps.unshift(step);
    else this.recipe.steps.push(step);
    this.openOnly(uid);
    this.changed();
    // A new Retouch step is for placing spots: start at once.
    if (effect === 'retouch') this.startRetouching(uid);
    return uid;
  }

  removeStep(uid: string): void {
    if (this.worksOn(uid)) this.endWork();
    this.recipe.steps = this.recipe.steps.filter((s) => s.uid !== uid);
    this.changed();
  }

  /**
   * Move a step: inside its preset group, or past a neighbouring step or
   * whole group. (Dragging has rules of its own: `arrange`.)
   */
  moveStep(uid: string, by: -1 | 1): void {
    const moved = groups.moveStep(this.recipe.steps, uid, by);
    if (!moved) return;
    this.recipe.steps = moved;
    this.changed();
  }

  /** Remove several steps at once (Edit mode). One undo brings them all back. */
  removeSteps(uids: string[]): void {
    const gone = new Set(uids);
    if (uids.some((u) => this.worksOn(u))) this.endWork();
    this.recipe.steps = this.recipe.steps.filter((s) => !gone.has(s.uid));
    this.changed();
  }

  /** Another step like `s`. A Collage's has pieces of its own, on the same
   *  outlines. */
  private twin(s: StepState): StepState {
    const { n: _n, ...orig } = $state.snapshot(s) as StepState;
    // Its mask is shared, so one from an older edit goes into the list first.
    if (s.mask) this.listedFor(s.uid);
    const step: StepState = { ...orig, ...(s.mask ? { mask: $state.snapshot(s.mask) as Mask } : {}), uid: newUid(), seed: randomSeed() };
    if (!step.pieces) return step;
    const made = copyPieces(this.plainLists(), step);
    this.setLists(made.lists);
    return made.step;
  }

  /** Duplicate several steps, each copy right after its original (Edit mode). */
  duplicateSteps(uids: string[]): void {
    const pick = new Set(uids);
    const out: StepState[] = [];
    for (const s of this.recipe.steps) {
      out.push(s);
      if (!pick.has(s.uid)) continue;
      out.push(this.twin(s));
    }
    this.recipe.steps = out;
    this.changed();
  }

  canMoveStep(uid: string, by: -1 | 1): boolean {
    return groups.moveStep(this.recipe.steps, uid, by) !== null;
  }

  duplicateStep(uid: string): void {
    const i = this.recipe.steps.findIndex((s) => s.uid === uid);
    if (i < 0) return;
    this.recipe.steps.splice(i + 1, 0, this.twin(this.recipe.steps[i]));
    this.changed();
  }

  toggleStep(uid: string): void {
    const s = this.step(uid);
    if (!s) return;
    s.enabled = !s.enabled;
    // photoRx: switching Retouch or Collage off ends placing its spots,
    // pieces or copies.
    if (!s.enabled && this.masking !== uid && this.worksOn(uid)) this.endWork();
    this.changed();
  }

  reroll(uid: string): void {
    const s = this.step(uid);
    if (!s) return;
    s.seed = randomSeed();
    this.changed();
  }

  /**
   * New seeds for these steps (all of them by default), and say how many
   * changed. Only steps where the seed matters, so the others keep their
   * seeds (and the recipe does not change for nothing).
   */
  rerollSteps(uids?: string[]): void {
    const steps = this.recipe.steps.filter((s) => (!uids || uids.includes(s.uid)) && this.seeded(s));
    if (!steps.length) {
      this.flash('Nothing random to re-roll in these steps');
      return;
    }
    for (const s of steps) s.seed = randomSeed();
    this.changed();
    this.flash(`New seeds for ${steps.length === 1 ? '1 step' : `${steps.length} steps`}`);
  }

  /** Whether any of these steps (all by default) has something random. */
  anySeededIn(uids?: string[]): boolean {
    return this.recipe.steps.some((s) => (!uids || uids.includes(s.uid)) && this.seeded(s));
  }

  setSeed(uid: string, seed: string): void {
    const s = this.step(uid);
    if (!s || !/^\d+$/.test(seed.trim())) return;
    s.seed = seed.trim();
    this.changed();
  }

  /** Set a parameter; `null` (or the default value) removes the override. */
  setParam(uid: string, name: string, value: string | null, commit = true): void {
    const s = this.step(uid);
    if (!s) return;
    const spec = this.effect(s.effect)?.params.find((p) => p.name === name);
    if (value === null || value.trim() === '' || value.trim() === spec?.default) {
      delete s.params[name];
    } else {
      s.params[name] = value.trim();
    }
    this.changed(commit);
  }

  /**
   * Set several settings of a step alike, as one change (Hue and
   * saturation's colors edited together). As glitchRx 0.11.0's.
   */
  setParams(uid: string, names: string[], value: string | null, commit = true): void {
    const s = this.step(uid);
    if (!s) return;
    const specs = this.effect(s.effect)?.params ?? [];
    for (const name of names) {
      const spec = specs.find((p) => p.name === name);
      if (value === null || value.trim() === '' || value.trim() === spec?.default) {
        delete s.params[name];
      } else {
        s.params[name] = value.trim();
      }
    }
    this.changed(commit);
  }

  /**
   * Show one setting at its default while its name is held, without
   * touching the history: the picture renders as for any change, and
   * letting go puts the value back. A setting already at its default has
   * nothing to show. (glitchRx D-108.)
   */
  peekDefault(uid: string, name: string): void {
    this.endDefaultPeek();
    const s = this.step(uid);
    const value = s?.params[name];
    if (!s || value === undefined) return;
    this.defaultPeek = { uid, name, value };
    delete s.params[name];
    this.changed(false);
  }

  /** Let go of a default peek: the setting's own value again. */
  endDefaultPeek(): void {
    const p = this.defaultPeek;
    if (!p) return;
    this.defaultPeek = null;
    // The step may have gone meanwhile (undo from the keyboard).
    const s = this.step(p.uid);
    if (!s || s.params[p.name] !== undefined) return;
    s.params[p.name] = p.value;
    this.changed(false);
  }

  /** New settings for a step's own parameters; see shake.ts. */
  shake(uid: string): void {
    const s = this.step(uid);
    const info = s && this.effect(s.effect);
    if (!s || !info) return;
    s.params = { ...s.params, ...shakeParams(info, Math.random) };
    this.changed();
  }

  setEncoding(encoding: string): void {
    this.recipe.encoding = encoding;
    this.changed();
  }

  setChannels(channels: Channels): void {
    this.recipe.channels = channels;
    this.changed();
  }

  /** Override a step's encoding (null follows the recipe). */
  setStepEncoding(uid: string, encoding: string | null): void {
    this.setParam(uid, ENCODING_KEY, encoding);
  }

  /** Override a step's channels (null follows the recipe). */
  setStepChannels(uid: string, channels: Channels | null): void {
    this.setParam(uid, CHANNELS_KEY, channels === null ? null : String(channels));
  }

  /** A step's opacity, 0..1 (1 unless set). */
  opacity(step: StepState): number {
    const v = Number(step.params[OPACITY_KEY]);
    return Number.isFinite(v) && v >= 0 && v <= 1 ? v : 1;
  }

  /** Set a step's opacity; 1 removes the key. */
  setOpacity(uid: string, value: number, commit = true): void {
    const v = Math.round(Math.min(1, Math.max(0, value)) * 100) / 100;
    this.setParam(uid, OPACITY_KEY, v >= 1 ? null : String(v), commit);
  }

  // -------------------------------------------------------------------------
  // Edit mode for the list of steps (StepEditList)

  editingSteps = $state(false);
  /** A row of the edited list is in the hand: the keys are the drag's (Escape
   *  puts it back). */
  draggingRow = false;
  /**
   * The steps selected in Edit mode, by uid. Kept here so the pane's
   * header can count them (0.16.0); see StepEditList for the rest.
   */
  picked = $state<string[]>([]);

  startEditingSteps(): void {
    if (!this.recipe.steps.length) return;
    this.leaveFor('edit');
    this.picked = [];
    this.editingSteps = true;
  }

  stopEditingSteps(): void {
    this.editingSteps = false;
    this.picked = [];
  }

  /** The selected steps that still exist (undo may have taken some). */
  get pickedLive(): string[] {
    return this.picked.filter((u) => this.recipe.steps.some((s) => s.uid === u));
  }

  /** Draw a region band on the preview while it is being dragged. */
  showRegion(s: number, e: number): void {
    clearTimeout(this.regionTimer);
    this.regionHint = { s, e };
  }

  /** Fade the band out a moment after the drag ends. */
  hideRegion(): void {
    clearTimeout(this.regionTimer);
    this.regionTimer = setTimeout(() => (this.regionHint = null), REGION_LINGER_MS);
  }

  // -------------------------------------------------------------------------
  // Preset groups. photoRx has no presets yet, so there are none; the
  // methods stay so the copied list keeps working when they come.

  private samples = (effect: string) => usesSamples(this.effect(effect));

  /** Drop group marks that no longer hold (a step removed, the stack cleared). */
  private tidyGroups(): void {
    // A smush's kept steps keep their groups (see fromSaved).
    const kept = this.recipe.smush?.jams ?? [];
    const all = [...kept, ...this.recipe.steps];
    const t = groups.tidy(all, this.recipe.groups);
    const below = t.steps.slice(kept.length);
    if (below.some((s, i) => s !== this.recipe.steps[i])) this.recipe.steps = below;
    if (this.recipe.smush && t.steps.slice(0, kept.length).some((s, i) => s !== kept[i]))
      this.recipe.smush.jams = t.steps.slice(0, kept.length);
    if (t.groups.length !== (this.recipe.groups?.length ?? 0)) this.recipe.groups = t.groups;
  }

  groupOf(id: string): PresetGroup | undefined {
    const g = this.recipe.groups?.find((g) => g.id === id);
    return g && groups.isPreset(g) ? g : undefined;
  }

  /** The group's steps differ from the preset's settings. */
  groupModified(id: string): boolean {
    const g = this.groupOf(id);
    return !!g && groups.isModified(g, this.recipe.steps, this.recipe, this.samples);
  }

  moveGroup(id: string, by: -1 | 1): void {
    const moved = groups.moveGroup(this.recipe.steps, id, by);
    if (!moved) return;
    this.recipe.steps = moved;
    this.changed();
  }

  canMoveGroup(id: string, by: -1 | 1): boolean {
    return groups.moveGroup(this.recipe.steps, id, by) !== null;
  }

  /** Put the preset's steps back as they were added, in place. Undoable. */
  revertGroup(id: string): void {
    const g = this.groupOf(id);
    const steps = this.recipe.steps;
    const i = steps.findIndex((s) => s.group === id);
    if (!g || i < 0) return;
    const [a, b] = groups.blockAt(steps, i);
    const fresh = g.base.map((s) => ({
      ...groups.stackForm($state.snapshot(s), g, this.recipe, this.samples),
      uid: newUid(),
      enabled: true,
      group: id,
    }));
    this.recipe.steps = [...steps.slice(0, a), ...fresh, ...steps.slice(b)];
    this.changed();
  }

  /**
   * The steps in this order, with `was` for the groups (those of the drag's
   * start: one emptied on the way comes back with its mask when the drag does).
   * Without `commit` it is only shown, and no undo step.
   */
  arrange(steps: StepState[], was: AnyGroup[], commit: boolean): void {
    this.recipe.steps = steps;
    this.recipe.groups = [...was];
    this.changed(commit);
  }

  /** Keep the steps but drop the label (either kind of group). Undoable. */
  ungroup(id: string): void {
    // The group's mask goes with it.
    if (this.masking === id) this.stopMasking();
    this.recipe.groups = (this.recipe.groups ?? []).filter((g) => g.id !== id);
    this.changed();
  }

  // -------------------------------------------------------------------------
  // Groups of the user's own (0.16.0, from glitchRx 0.10.0): see JamGroup
  // and groups.ts.

  jamGroup(id: string): JamGroup | undefined {
    const g = this.recipe.groups?.find((g) => g.id === id);
    return g && !groups.isPreset(g) ? g : undefined;
  }

  /** Whether `uids` can become a group: two or more, none grouped already. */
  canGroup(uids: string[]): boolean {
    return groups.gather(this.recipe.steps, uids, '') !== null;
  }

  /**
   * Group the steps `uids`, gathered where the first of them is. Returns
   * the new group's id, or null if they cannot be grouped.
   */
  groupSteps(uids: string[]): string | null {
    const id = newUid();
    const steps = groups.gather(this.recipe.steps, uids, id);
    if (!steps) return null;
    const moved = steps.some((s, i) => s.uid !== this.recipe.steps[i].uid);
    const name = groups.groupName(this.recipe.groups);
    this.recipe.groups = [...(this.recipe.groups ?? []), { id, name }];
    this.recipe.steps = steps;
    this.changed();
    if (moved) this.flash(`${name}: its steps moved together`);
    return id;
  }

  /** The group whose steps are exactly `uids`, if they are one of the user's. */
  groupOfAll(uids: string[]): JamGroup | undefined {
    const first = this.recipe.steps.find((s) => s.uid === uids[0]);
    const g = first?.group ? this.jamGroup(first.group) : undefined;
    if (!g) return undefined;
    const mine = this.recipe.steps.filter((s) => s.group === g.id).map((s) => s.uid);
    return mine.length === uids.length && mine.every((u) => uids.includes(u)) ? g : undefined;
  }

  /**
   * Put a look on the photo, on top of what it has: its steps, folded, in an
   * open group. Returns its first step, or null when there is nothing to do.
   */
  applyLook(look: Look): string | null {
    if (!this.doc || look.error) return null;
    const steps = this.lookSteps(look);
    if (!steps.length) return null;
    this.tried = null;
    const next = withLook($state.snapshot(this.recipe) as RecipeState, look, steps, newUid());
    this.recipe.steps = next.steps;
    this.recipe.groups = next.groups;
    this.opened = {};
    this.changed();
    return steps[0].uid;
  }

  /** A look's steps, new to this photo. */
  private lookSteps(look: Look): StepState[] {
    return look.steps
      .filter((s) => this.effect(s.effect))
      .map((s) => upgrade({ ...s, params: { ...s.params } }, this.effect(s.effect)))
      .map((s) => ({ ...s, uid: newUid(), seed: randomSeed(), enabled: true }));
  }

  /**
   * Save a group as one of the user's looks; the group takes its name.
   * Returns the look, `taken` when there is one of that name and `replace`
   * was not said, or throws with the reason.
   */
  async saveLook(id: string, name: string, replace: boolean): Promise<Look | 'taken'> {
    const g = this.jamGroup(id);
    if (!g) throw new Error('The group is gone');
    const steps = forLook($state.snapshot(this.recipe.steps.filter((s) => s.group === id)) as StepState[]);
    const res = await api.saveLook({ name: name.trim(), opacity: this.groupOpacity(g), steps }, replace);
    if ('taken' in res) return 'taken';
    const look = asLook(res.saved);
    // It may have been ungrouped, or another photo opened, meanwhile.
    const now = this.jamGroup(id);
    if (now) {
      now.name = look.name;
      now.look = look.key;
      this.changed();
    }
    return look;
  }

  /** Name a group; blank keeps the one it has. A look renamed is a group of
   *  the user's from then on, no longer ringed in the row. */
  renameGroup(id: string, name: string): void {
    const g = this.jamGroup(id);
    const n = name.trim().slice(0, MAX_JAM_NAME);
    if (!g || !n || n === g.name) return;
    g.name = n;
    delete g.look;
    this.changed();
  }

  /** Switch a group off (its steps leave the render) or back on. */
  toggleGroupOff(id: string): void {
    const g = this.jamGroup(id);
    if (!g) return;
    if (g.off) delete g.off;
    else g.off = true;
    this.changed();
  }

  /** A group's opacity, 0..1 (1 unless set). */
  groupOpacity(g: JamGroup): number {
    const v = g.opacity;
    return typeof v === 'number' && v >= 0 && v <= 1 ? v : 1;
  }

  /** Set a group's opacity; 1 removes it. */
  setGroupOpacity(id: string, value: number, commit = true): void {
    const g = this.jamGroup(id);
    if (!g) return;
    const v = Math.round(Math.min(1, Math.max(0, value)) * 100) / 100;
    if (v >= 1) delete g.opacity;
    else g.opacity = v;
    this.changed(commit);
  }

  /** photoRx: no presets to update yet (the button is disabled). */
  async updatePreset(_id: string): Promise<void> {}

  // -------------------------------------------------------------------------
  // The preview. photoRx: the server renders the steps on the photo's
  // preview picture (2048 px, cached), in a few tens of milliseconds, so
  // there is one quality, not glitchRx's fast, full and exact.

  /**
   * photoRx: a raw opened but not developed yet (`open`). The stage shows
   * the preview picture as it is, with nothing soft about it; the first
   * render, or anything that needs the developed picture, wakes it.
   */
  dormant = $state(false);

  /**
   * The thumbnails of the photo's masks need the original photo, which a dormant
   * raw has not been asked for. It is asked for once the photo is settled on and
   * Masks is on show, so moving through raws still costs nothing.
   */
  private showMasks(): void {
    clearTimeout(this.masksTimer);
    if (!this.dormant || !this.recipe.masks?.length || !this.maskListOpen) return;
    const id = this.doc?.id;
    this.masksTimer = setTimeout(() => {
      if (this.dormant && this.doc?.id === id) this.refreshPictures();
    }, MASKS_WAIT_MS);
  }
  private masksTimer: ReturnType<typeof setTimeout> | undefined;

  /** Develop a dormant raw: the first touch of a tool. */
  wake(): void {
    if (this.dormant) this.render();
  }

  render(): void {
    const doc = this.doc;
    if (!doc) return;
    if (this.dormant) {
      this.dormant = false;
      this.working = `Developing ${doc.name}`;
      void this.loadRaw(doc.id);
    }
    void this.keepSmushHeld();
    const recipe = this.stageDto();
    const rev = this.revision;
    this.busy = true;
    this.queue.request(() => this.runPreview(doc.id, recipe, rev));
    this.refreshPictures();
    this.refreshCuts();
    if (this.rawing) this.refreshClipped();
    if (this.zoneMap.uid) this.refreshZoneMap();
    if (this.comparing) void this.loadOriginal();
    // Zoomed in, the sharp patch follows the change once it settles; at
    // once when the last one was quick (rendered as the part alone), so it
    // keeps up with a slider.
    if (this.zoomed) {
      // photoRx (0.17.0): an edit stops the background tiles, and those
      // made show the edit before it.
      this.stopPrefetch();
      this.editedAt = performance.now();
      const made = JSON.stringify(recipe);
      this.keepPieces((p) => p.recipe === made);
      clearTimeout(this.viewTimer);
      if (this.patch?.live) this.requestPatch();
      else this.viewTimer = setTimeout(() => this.requestPatch(), VIEW_SETTLE_MS);
    }
  }

  private async runPreview(id: number, recipe: RecipeDto, rev: number, sharp = false): Promise<void> {
    try {
      // Sized for the stage in CSS pixels, as glitchRx's fast renders are:
      // a quarter of the bytes on a high-density screen, so the picture
      // keeps up with a slider. The sharp version follows (settleSharp).
      const ratio = sharp ? Math.min(this.box.dpr, 3) : 1;
      const fit = this.box.w > 0 && this.box.h > 0 ? { w: this.box.w * ratio, h: this.box.h * ratio } : undefined;
      const res = await api.preview(id, recipe, false, undefined, fit);
      if (this.doc?.id !== id) return; // switched photo
      if (rev < this.imageRevision) return; // a newer picture is showing
      const url = URL.createObjectURL(res.blob);
      await preload(url);
      this.setSize(res, recipe.frame);
      this.setImage(url, this.canvasOf(recipe), placeOf(recipe));
      if (this.standIn && rev >= this.standIn.rev) this.setStandIn(null);
      this.working = null;
      this.imageRevision = rev;
      this.settleHeld();
      this.renderMs = res.ms;
      this.hasIcc = res.icc;
      this.previewSize = { w: res.width, h: res.height };
      if (!this.unsaved) this.error = null;
      this.settleSharp(sharp);
      this.zoomIfAsked();
    } catch (e) {
      this.fail(e);
    }
  }

  compare(on: boolean): void {
    this.comparing = on;
    if (on) {
      // photoRx (0.17.0): the original's patch first; tiles are the edit's.
      this.stopPrefetch();
      void this.loadOriginal();
      if (this.zoomed) void this.loadOriginalPatch();
    } else if (this.zoomed) {
      this.schedulePrefetch();
    }
  }

  private async loadOriginal(): Promise<void> {
    const doc = this.doc;
    if (!doc) return;
    this.wake();
    // photoRx: the original comes framed by the crop, so it lines up.
    const key = JSON.stringify([doc.id, this.unframed ? null : (this.recipe.crop ?? null)]);
    if (key === this.originalKey) return;
    this.originalKey = key;
    const recipe = this.stageDto();
    try {
      const res = await api.preview(doc.id, recipe, true);
      if (this.originalKey !== key) return;
      const url = URL.createObjectURL(res.blob);
      await preload(url);
      this.setOriginal(url, key, this.canvasOf(recipe));
    } catch (e) {
      this.originalKey = '';
      this.fail(e);
    }
  }

  private setImage(url: string | null, canvas: { w: number; h: number } | null = null, place: string | null = null): void {
    if (this.imageUrl) URL.revokeObjectURL(this.imageUrl);
    this.imageUrl = url;
    this.imageCanvas = canvas;
    this.imagePlace = place;
    if (!url) this.setStandIn(null);
  }

  private setStandIn(s: StandIn | null): void {
    if (this.standIn) URL.revokeObjectURL(this.standIn.url);
    this.standIn = s;
  }

  private setOriginal(url: string | null, key: string, canvas: { w: number; h: number } | null = null): void {
    if (this.originalUrl) URL.revokeObjectURL(this.originalUrl);
    this.originalUrl = url;
    this.originalCanvas = canvas;
    this.originalKey = key;
  }

  // -------------------------------------------------------------------------
  // Zoom (glitchRx SPEC 9.6, its D-42; photoRx D-56): glitchRx's, copied.
  // Zoomed in, the picture underneath is the preview enlarged (soft), with
  // a sharp patch on top: the part on screen cut from a full-resolution
  // render, asked for once the view holds still.

  /** The stage's size in CSS pixels, and the device pixel ratio. */
  box = $state({ w: 0, h: 0, dpr: 1 });
  /** Zoom and pan. Zoom 1 fits the picture in the stage. */
  view = $state<View>(FIT);
  /** Sharp patches for the zoomed view: the edit, and the original. */
  patch = $state<Patch | null>(null);
  originalPatch = $state<Patch | null>(null);

  setViewport(w: number, h: number, dpr: number): void {
    this.box = { w, h, dpr };
    if (this.zoomed) this.setView(this.view); // keep it valid; a new patch follows
    else this.settleSharp();
  }

  /** photoRx: the size of the preview last shown, in its own pixels. */
  previewSize = $state<{ w: number; h: number } | null>(null);

  /**
   * photoRx: at fit, the preview on screen has fewer pixels than the screen
   * shows, so it looks soft: a slider's picture on a high-density screen, a
   * tight crop, or a very large screen. Once changes stop, a sharper one
   * takes its place (settleSharp).
   */
  get softAtFit(): boolean {
    const g = this.geometry;
    const p = this.previewSize;
    if (!g || !p || this.zoomed) return false;
    return p.w < g.fit.w * Math.min(this.box.dpr, 3) * 0.95;
  }

  /**
   * What is on screen is the export's own pixels (glitchRx's `exact`): a
   * sharp patch of the newest change, at fit or zoomed in. The preview
   * picture's render (2048 px, shrunk to the stage) is approximate.
   */
  get exact(): boolean {
    return !!this.patch && this.patch.rev >= this.imageRevision && (this.zoomed || this.softAtFit);
  }

  /**
   * Sharpen a soft picture at fit once changes stop, in two goes. First the
   * preview again at the screen's own pixels (`sharp`), which comes in
   * tens of milliseconds and is all a phone needs. Only if that is still
   * soft (it is 2048 px at most), a patch of the photo at full size, which
   * can take a second or more.
   */
  private settleSharp(sharp = false): void {
    if (!this.softAtFit) return;
    clearTimeout(this.viewTimer);
    this.viewTimer = setTimeout(() => (sharp ? this.requestPatch() : this.requestSharp()), sharp ? 0 : FIT_SETTLE_MS);
  }

  /** The preview again, at the screen's own pixels. */
  private requestSharp(): void {
    const doc = this.doc;
    // As requestPatch: the crop screen hides the stage.
    if (!doc || this.cropping || !this.softAtFit) return;
    const recipe = this.stageDto();
    const rev = this.revision;
    this.busy = true;
    this.queue.request(() => this.runPreview(doc.id, recipe, rev, true));
  }

  /**
   * The picture shown, at full resolution: the photo, framed by the crop.
   * 100% zoom is this.
   */
  get canvasSize(): { w: number; h: number } | null {
    const p = this.photoSize;
    if (!p) return null;
    const c = cropRect(this.unframed ? undefined : this.recipe.crop, p.w, p.h);
    return { w: c.w, h: c.h };
  }

  /** The canvas a render of `recipe` fills. */
  private canvasOf(recipe: RecipeDto): { w: number; h: number } | null {
    const p = this.sizeFor(recipe.frame);
    if (!p) return null;
    const c = cropRect(recipe.crop ?? undefined, p.w, p.h);
    return { w: c.w, h: c.h };
  }

  /** The canvas of the picture on screen now, which a new render may be
   *  about to replace; `canvasSize` is the recipe's. */
  get shownCanvas(): { w: number; h: number } | null {
    if (this.comparing && this.originalUrl) return this.originalCanvas ?? this.canvasSize;
    if (this.standIn) return { w: this.standIn.crop.w, h: this.standIn.crop.h };
    return (this.imageUrl && this.imageCanvas) || this.canvasSize;
  }

  /** Whether part of a picture framed as `place` (`placeOf`) lies right on
   *  the one on screen now. */
  fitsShown(place: string | undefined): boolean {
    const now = this.standIn ? this.standIn.place : this.imageUrl && this.imagePlace;
    return !place || !now || place === now;
  }

  /** The steps the stage shows. */
  get stageRecipe(): RecipeDto {
    return this.stageDto();
  }

  /** How the stage's own recipe frames the photo: what the pieces show. */
  get stagePlace(): string {
    return placeOf(this.stageDto());
  }

  /** The picture's canvas, in shares of a picture of `size`. */
  private around(size: { w: number; h: number }): Rect | undefined {
    const p = this.stagePaper;
    return p && paperShares(p.border, size);
  }

  /** The exported file's size: the picture on its canvas, if it has one. */
  get outputSize(): { w: number; h: number } | null {
    const s = this.canvasSize;
    return s && fileSize(this.recipe.paper, s);
  }

  /** `geometry`, for the picture on screen now. */
  get shownGeometry(): Geometry | null {
    const c = this.photoSize && this.shownCanvas;
    if (!c || this.box.w <= 0 || this.box.h <= 0) return null;
    return geometry(this.box, c, this.box.dpr, this.around(c));
  }

  /** How masks (shares of the whole photo) sit on the cropped canvas; null without a crop. */
  get maskFrame(): PhotoFrame | null {
    const p = this.photoSize;
    if (!p || !this.recipe.crop || this.unframed) return null;
    return photoFrame(cropRect(this.recipe.crop, p.w, p.h), p.w, p.h);
  }

  /** The stage and picture sizes the zoom works with, once both are known. */
  get geometry(): Geometry | null {
    const c = this.canvasSize;
    if (!c || this.box.w <= 0 || this.box.h <= 0) return null;
    return geometry(this.box, c, this.box.dpr, this.around(c));
  }

  get zoomed(): boolean {
    return isZoomed(this.view);
  }

  /**
   * Move or zoom the picture. Zoomed in, a sharp patch of what is on
   * screen is asked for once the view holds still.
   */
  setView(v: View): void {
    const g = this.geometry;
    if (!g) return;
    const was = this.zoomed;
    this.view = clampView(v, g);
    clearTimeout(this.viewTimer);
    // photoRx (0.17.0): a pan or a zoom stops the background tiles; they
    // start again from the new middle once the screen is sharp. A zoom
    // keeps the pieces at least as sharp as it needs (all of them, from
    // 100% up).
    this.stopPrefetch();
    const tg = this.tileGrid();
    if (tg) this.keepPieces((p) => (p.level ?? 0) >= tg.level * LEVEL_SLACK);
    if (this.zoomed) this.viewTimer = setTimeout(() => this.requestPatch(), VIEW_SETTLE_MS);
    else if (was) {
      this.dropPatches();
      this.settleSharp();
    }
  }

  /** The lens standing on the photo (Lens.svelte), as shares of the picture;
   *  null while it is away. */
  lens = $state.raw<Point | null>(null);
  /** Where it was last, for the next time. */
  private lensLast: Point = { x: 0.5, y: 0.5 };

  /** Hold the zoom key: take the lens out, where it was last. */
  openLens(): void {
    if (!this.doc) return;
    this.wake();
    this.lens ??= this.lensLast;
  }

  /** The zoom key while it is out, and leaving the editor: put it away. */
  closeLens(): void {
    if (this.lens) this.lensLast = this.lens;
    this.lens = null;
  }

  /** The magnifier, a double tap or Z: fit to 100% and back, about `p` (default: the middle). */
  toggleZoom(p?: Point): void {
    this.wake();
    const g = this.geometry;
    if (g) {
      this.zoomWhenSized = null;
      this.setView(toggle(this.view, p ?? { x: g.box.w / 2, y: g.box.h / 2 }, g));
    } else if (this.doc) {
      // photoRx: the picture's size comes with its first render (a
      // dormant raw develops first, just woken above): the zoom waits for
      // it rather than doing nothing. A second press takes it back.
      this.zoomWhenSized = this.zoomWhenSized ? null : (p ?? 'middle');
    }
  }

  /** photoRx: a zoom asked for before the picture's size was known, about
   *  this stage point (or the middle); done by the first render. */
  private zoomWhenSized: Point | 'middle' | null = null;

  /** The zoom asked for early, now that the size is known. */
  private zoomIfAsked(): void {
    const p = this.zoomWhenSized;
    if (!p || !this.geometry || this.zoomed) return;
    this.zoomWhenSized = null;
    this.toggleZoom(p === 'middle' ? undefined : p);
  }

  /**
   * The part of the picture on screen and the device-pixel box for its
   * patch, when zoomed. photoRx (0.17.0): or `part` of the screen, at the
   * same scale (the gap a pan left).
   */
  private patchTarget(part?: Rect): { crop: Rect; w: number; h: number } | null {
    const g = this.geometry;
    if (!g || !(this.zoomed || this.softAtFit)) return null;
    const { crop, screen } = visible(this.view, g);
    const ratio = Math.min(this.box.dpr, 3);
    const side = (css: number) => Math.min(4096, Math.max(16, Math.round(css * ratio)));
    // Only the canvas's border is in sight, which the page draws.
    if (crop.w <= 0 || crop.h <= 0) return null;
    if (!part) return { crop, w: side(screen.w), h: side(screen.h) };
    return { crop: part, w: side((screen.w * part.w) / crop.w), h: side((screen.h * part.h) / crop.h) };
  }

  /** Screen pixels per picture pixel a patch target gives (at most 1). */
  private targetLevel(t: { crop: Rect; w: number; h: number }): number {
    const c = this.canvasSize;
    if (!c || t.crop.w <= 0 || t.crop.h <= 0) return 0;
    return levelOf(Math.min(t.w / (t.crop.w * c.w), t.h / (t.crop.h * c.h)));
  }

  /** Ask for the sharp patch covering the zoomed view. */
  private requestPatch(): void {
    clearTimeout(this.viewTimer);
    // The crop screen hides the stage: once it closes (`cancelCrop`,
    // `applyCrop`). The working line would run for nothing anyone sees.
    if (this.cropping) return;
    const doc = this.doc;
    let t = this.patchTarget();
    if (!doc || !t) return;
    if (this.comparing) void this.loadOriginalPatch();
    const recipe = this.stageDto();
    const made = JSON.stringify(recipe);
    // photoRx (0.17.0): with pieces of this edit on screen already (after
    // a pan), only the part still missing is asked for; none, and the
    // background tiles go on.
    const tg = this.tileGrid();
    if (PREFETCH && tg && !this.comparing) {
      const missing = gap(tg, t.crop, this.madeRects(tg, made));
      if (!missing) {
        if (this.patch && this.patch.recipe === made && this.patch.rev < this.revision) {
          this.patch = { ...this.patch, rev: this.revision };
        }
        this.schedulePrefetch();
        return;
      }
      t = this.patchTarget(missing) ?? t;
    }
    const key = JSON.stringify([doc.id, t, recipe]);
    if (key === this.patchKey) {
      // photoRx: the same picture was asked for already (a change that
      // ended where it began, a dial let go on the value it had). A new
      // revision still came, and the stage hides a patch older than the
      // picture, so the one on hand is marked current again; one still on
      // its way is marked when it lands (runPatch). Before, the picture
      // stayed soft until the next real change.
      if (this.patch && this.shownPatchKey === key && this.patch.rev < this.revision) {
        this.patch = { ...this.patch, rev: this.revision };
      }
      return;
    }
    this.patchKey = key;
    const rev = this.revision;
    this.busy = true;
    this.patchQueue.request(() => this.runPatch(doc.id, recipe, t, rev, key));
  }

  /** photoRx: the request the patch on screen answers (see requestPatch). */
  private shownPatchKey = '';

  private async runPatch(
    id: number,
    recipe: RecipeDto,
    t: { crop: Rect; w: number; h: number },
    rev: number,
    key: string,
  ): Promise<void> {
    try {
      const res = await api.patch(id, recipe, t.crop, t.w, t.h);
      if (this.doc?.id !== id) return;
      const url = URL.createObjectURL(res.blob);
      await preload(url);
      // The edit is still exactly what this patch shows (changes since, if
      // any, came back to it): it stands for the newest revision.
      if (JSON.stringify(this.stageDto()) === JSON.stringify(recipe)) rev = Math.max(rev, this.revision);
      // Zoomed out meanwhile, or a newer change is already on screen (a
      // live patch shows anyway: see Patch).
      if (!(this.zoomed || this.softAtFit) || (rev < this.imageRevision && !res.part) || this.doc?.id !== id) {
        URL.revokeObjectURL(url);
        return;
      }
      this.shownPatchKey = key;
      const made = JSON.stringify(recipe);
      const next: Patch = { url, rect: res.rect, rev, live: res.part, level: this.targetLevel(t), recipe: made, place: placeOf(recipe) };
      // photoRx (0.17.0): the patch it replaces, of the same edit and
      // sharp enough, stays as a piece (a pan's gap covers only part of
      // the screen).
      const old = this.patch;
      const tg = this.tileGrid();
      if (PREFETCH && old && tg && old.recipe === made && (old.level ?? 0) >= tg.level * LEVEL_SLACK) {
        this.pieceCache.set(`patch-${++this.pieceSerial}`, old);
        this.patch = next;
        this.syncPieces();
      } else {
        this.setPatch('patch', next);
      }
      this.settleHeld();
      this.renderMs = res.ms;
      // The screen is sharp: the tiles around it follow, if nothing moves.
      if (this.zoomed && made === JSON.stringify(this.stageDto())) this.schedulePrefetch();
    } catch (e) {
      this.patchKey = '';
      this.fail(e);
    }
  }

  /** The original's patch, for comparing while zoomed. */
  private async loadOriginalPatch(): Promise<void> {
    const doc = this.doc;
    const t = this.patchTarget();
    if (!doc || !t) return;
    const key = JSON.stringify([doc.id, t, this.unframed ? null : (this.recipe.crop ?? null)]);
    if (key === this.originalPatchKey) return;
    this.originalPatchKey = key;
    try {
      const res = await api.patch(doc.id, this.stageDto(), t.crop, t.w, t.h, true);
      if (this.originalPatchKey !== key) return;
      const url = URL.createObjectURL(res.blob);
      await preload(url);
      this.setPatch('originalPatch', { url, rect: res.rect, rev: 0 });
    } catch (e) {
      this.originalPatchKey = '';
      this.fail(e);
    }
  }

  private setPatch(which: 'patch' | 'originalPatch', patch: Patch | null): void {
    const old = this[which];
    if (old) URL.revokeObjectURL(old.url);
    this[which] = patch;
  }

  private dropPatches(): void {
    clearTimeout(this.viewTimer);
    this.stopPrefetch();
    this.pieceCache.clear();
    this.syncPieces();
    this.setPatch('patch', null);
    this.setPatch('originalPatch', null);
    this.patchKey = '';
    this.originalPatchKey = '';
  }

  private idle(): void {
    // The mask tools' fetches too: a color cannot be tapped before its picture
    // is here, so the working line says that it is on its way.
    this.busy = [this.queue, this.patchQueue, this.pictureQueue, this.edgeQueue, this.cutQueue].some((q) => q.busy);
  }

  // -------------------------------------------------------------------------
  // photoRx (0.17.0, docs/briefs/zoom-prefetch.md): the zoom prefetch.
  // Zoomed in, the picture is cut into map tiles (rx-ui's `tiles`); once
  // the screen is sharp and nothing moves, the tiles around it are made in
  // the background, one at a time, on screen first, then nearest first,
  // out to half a screen each side. Any edit, pan or zoom stops them.
  // Tiles and replaced patches of the current edit are kept as pieces,
  // drawn under the patch, so a pan shows them at once.

  /** Sharp pieces around the zoomed view, drawn under the patch. */
  pieces = $state.raw<Patch[]>([]);
  private pieceCache = new Cache<Patch>(PIECES_MAX, (p) => URL.revokeObjectURL(p.url));
  private pieceSerial = 0;
  private background = new Background();
  private prefetchTimer: ReturnType<typeof setTimeout> | undefined;
  /** When the last edit was rendered (performance.now). */
  private editedAt = -Infinity;

  /** The tile grid at the zoom shown, when zoomed. */
  private tileGrid(): Grid | null {
    const g = this.geometry;
    const c = this.canvasSize;
    if (!PREFETCH || !g || !c || !this.zoomed) return null;
    // Screen pixels per picture pixel, as patchTarget sizes a patch.
    const ratio = Math.min(this.box.dpr, 3);
    return grid(c, levelOf((this.view.z / g.z100) * (ratio / this.box.dpr)));
  }

  /** Where the pieces of edit `made` sharp enough for `tg` are, the patch included. */
  private madeRects(tg: Grid, made: string): Rect[] {
    const ok = (p: Patch | null): p is Patch => !!p && p.recipe === made && (p.level ?? 0) >= tg.level * LEVEL_SLACK;
    const out = this.pieceCache.values().filter(ok).map((p) => p.rect);
    if (ok(this.patch)) out.push(this.patch.rect);
    return out;
  }

  /** Keep only the pieces `keep` accepts. */
  private keepPieces(keep: (p: Patch) => boolean): void {
    const n = this.pieceCache.size;
    this.pieceCache.filter(keep);
    if (this.pieceCache.size !== n) this.syncPieces();
  }

  private syncPieces(): void {
    this.pieces = this.pieceCache.values();
  }

  private stopPrefetch(): void {
    clearTimeout(this.prefetchTimer);
    this.background.stop();
  }

  private schedulePrefetch(): void {
    this.stopPrefetch();
    if (!PREFETCH) return;
    const wait = PREFETCH_AFTER_EDIT_MS - (performance.now() - this.editedAt);
    if (wait <= 0) this.startPrefetch();
    else this.prefetchTimer = setTimeout(() => this.startPrefetch(), wait);
  }

  private startPrefetch(): void {
    const doc = this.doc;
    const tg = this.tileGrid();
    if (!doc || !tg || this.comparing) return;
    const id = doc.id;
    const recipe = this.stageDto();
    const made = JSON.stringify(recipe);
    // Each tile is asked for once a run: one the server answers with a
    // slightly different rectangle is not asked for again and again.
    const tried = new Set<string>();
    this.background.run(() => {
      // Pulled after each tile, so the order follows what is made by
      // then. An edit, pan or zoom stops the run, so the recipe and the
      // grid stay right for it.
      const view = this.patchTarget()?.crop;
      if (!view || this.doc?.id !== id) return null;
      const next = around(tg, view, this.madeRects(tg, made)).find((c) => !tried.has(c.key));
      if (!next) return null;
      tried.add(next.key);
      const size = pixels(tg, next);
      return async (signal) => {
        const res = await api.patch(id, recipe, next.rect, size.w, size.h, false, signal);
        if (signal.aborted || this.doc?.id !== id) return;
        const url = URL.createObjectURL(res.blob);
        await preload(url);
        if (signal.aborted) {
          URL.revokeObjectURL(url);
          return;
        }
        this.pieceCache.set(next.key, { url, rect: res.rect, rev: this.revision, level: tg.level, recipe: made });
        this.syncPieces();
      };
    });
  }

  // -------------------------------------------------------------------------
  // Crop (D-56): glitchRx's (its app.svelte.ts, "Crop"), copied. A frame
  // over the whole finished picture; Crop (or Enter) applies it as one
  // undoable change. photoRx always frames the result (glitchRx's D-69),
  // so the Photo | Result choice is cut, and the frame never changes what
  // the steps do.

  /** The photo's own size, upright, from the last preview. */
  get photoSize(): { w: number; h: number } | null {
    return this.sizeFor(this.recipe.frame);
  }

  /** The size as a render gave it, and the turns that render had. A render
   *  asked for before a turn can land after it, so the size is never kept
   *  without saying which way up it is. */
  private sized = $state<{ w: number; h: number; turns: number } | null>(null);

  private setSize(res: { photoWidth?: number | null; photoHeight?: number | null }, frame: RecipeDto['frame']): void {
    if (res.photoWidth && res.photoHeight) this.sized = { w: res.photoWidth, h: res.photoHeight, turns: frame?.turns ?? 0 };
  }

  /** The photo's cached picture and its own size: the small one, until the
   *  preview has loaded. `img` keeps it loaded. */
  stored = $state.raw<{ url: string; w: number; h: number; img: HTMLImageElement } | null>(null);

  private async loadStored({ small, preview }: EditPhoto): Promise<void> {
    const load = async (url: string | undefined) => {
      if (!url) return;
      const img = new Image();
      img.src = url;
      await img.decode().catch(() => {}); // unreadable: done without
      if (this.doc?.preview !== preview || !img.naturalWidth) return;
      if (this.stored && this.stored.w > img.naturalWidth) return; // the preview came first
      this.stored = { url, w: img.naturalWidth, h: img.naturalHeight, img };
    };
    await Promise.all([load(small), load(preview)]);
  }

  /** The photo's size, as `frame` turns it. */
  private sizeFor(frame: RecipeDto['frame']): { w: number; h: number } | null {
    const s = this.sized;
    return s && turnSize(s, turnsBetween(s.turns, frame?.turns ?? 0));
  }
  /** The photo carries a color profile, from the last preview (the bottom bar's "ICC"). */
  hasIcc = $state(false);

  /**
   * The crop screen while it is open (rx-ui's CropScreen, whose host this
   * is): the frame as shares of the photo, and the recipe as it was (Cancel
   * puts it back). `url` is the photo with its steps and quarter turns, but
   * without the angle and tilts, which the page draws itself.
   */
  cropping = $state<{
    rect: Crop;
    /** The canvas, as the screen has it. */
    paper: Paper;
    /** What it was opened for: something on the canvas (`pickThing`). */
    open?: string;
    url: string | null;
    /** photoRx: the quarter turns `url` was made with (see `cropSpin`). */
    urlTurns: number;
    /** photoRx: opened over the cached picture, before any render. */
    onStored: boolean;
    before: string;
    /** The finished picture with the shapes and texts moved on the Canvas tab,
     *  and how it lies (`placeOf`). */
    made: { url: string; place: string } | null;
  } | null>(null);

  /** photoRx: Crop was opened from the Raw toolbox, and goes back there. */
  private cropFromRaw = false;

  async startCrop(open?: string): Promise<void> {
    // photoRx: not before the saved edit is here: the crop screen works on
    // it, and Cancel goes back to it. On a slow connection that is a moment
    // after the photo opens; the tap still counts.
    const asked = this.doc?.id;
    while (this.reading) await this.reading.done;
    if (this.doc?.id !== asked) return;
    this.wake();
    if (!this.doc || this.cropping) return;
    this.cropFromRaw = !!this.rawing;
    if (this.rawing) this.applyRaw();
    this.leaveFor('screen');
    const doc = this.doc;
    this.comparing = false;
    if (this.zoomed) this.setView(FIT);
    this.fullView = false;
    this.cropping = {
      rect: { ...(this.recipe.crop ?? { x: 0, y: 0, w: 1, h: 1 }) },
      paper: openedPaper($state.snapshot(this.recipe.paper) as Paper | undefined),
      open,
      url: null,
      urlTurns: this.recipe.frame?.turns ?? 0,
      // The stored picture has its canvas in it: not what the frame lies on.
      onStored: !this.imageUrl && !this.recipe.paper,
      before: this.snapshot(),
      made: null,
    };
    this.layerSeen.clear();
    this.cropStepsKey = this.stepsKey;
    void this.loadPaperUnit();
    try {
      await this.renderCropping();
    } catch (e) {
      this.cancelCrop();
      this.fail(e);
    }
  }

  /** Counts the crop pictures asked for: only the last one asked is shown,
   *  as an older one can land after it, turned the other way. */
  private cropAsked = 0;

  /** Render the crop screen's picture (see `cropping`). */
  private async renderCropping(): Promise<void> {
    const doc = this.doc;
    // The state's own (reactive) object, so setting its picture shows it.
    const c = this.cropping;
    if (!doc || !c) return;
    // Without the angle and tilts, but turned: the turn is which way up
    // the photo is, not a move of the picture (lib/turn.ts).
    const { crop: _c, crop_result: _r, frame, ...rest } = this.dto();
    const steps = this.stepsKey;
    const ask = ++this.cropAsked;
    const late = () => this.cropping !== c || ask !== this.cropAsked;
    // The working line shows until the picture is here to change, not only
    // until the server answers: over a slow connection that is much later.
    const made = await working(
      (async () => {
        const res = await api.preview(doc.id, withTurns(rest, frame));
        const url = URL.createObjectURL(res.blob);
        await preload(url);
        return { res, url };
      })(),
    ).catch((e) => {
      if (late()) return null; // nobody waits for it
      throw e;
    });
    if (!made) return;
    const { res, url } = made;
    // First: a turned picture landing after Cancel must not turn the size.
    if (late()) return URL.revokeObjectURL(url);
    this.setSize(res, frame);
    const old = c.url;
    c.url = url;
    c.urlTurns = frame?.turns ?? 0;
    this.cropStepsKey = steps;
    if (old) URL.revokeObjectURL(old);
  }

  /** The crop screen's picture, for rx-ui's CropScreen. */
  get cropPicture(): { url: string; spin: number } | null {
    const url = this.cropping?.url;
    return url ? { url, spin: this.cropSpin } : null;
  }

  /**
   * photoRx: what the crop screen shows until its own picture is rendered:
   * the one the stage was showing, in the part of the photo it covers (the
   * crop the screen opened with). A raw's first render takes a second or
   * more, and an empty frame would stand there meanwhile.
   */
  get cropCover(): { url: string; under?: string; rect: Crop; spin: number } | null {
    const c = this.cropping;
    if (!c || c.url) return null;
    const { crop, frame } = JSON.parse(c.before) as RecipeState;
    const rect = crop ?? { x: 0, y: 0, w: 1, h: 1 };
    // Turned since: the screen turns it, `rect` and all.
    const spin = this.cropSpin;
    // Once it is up it stays, rather than change twice.
    if (c.onStored && this.stored) return { url: this.stored.url, under: this.doc?.small, rect, spin };
    return this.imageUrl && this.imagePlace === placeOf({ crop, frame }) ? { url: this.imageUrl, rect, spin } : null;
  }

  /**
   * photoRx: the photo's size for the crop screen. Before the first render
   * says it, one of the right shape, from the cached picture: the frame is
   * kept in shares of the photo, so only the shape matters.
   */
  get cropSize(): { w: number; h: number } | null {
    if (this.photoSize) return this.photoSize;
    const c = this.cropping;
    const s = this.stored;
    if (!c || !s) return null;
    const { crop, paper } = JSON.parse(c.before) as RecipeState;
    if (paper) return null; // its shape is the canvas's
    const whole = { w: Math.round(s.w / (crop?.w ?? 1)), h: Math.round(s.h / (crop?.h ?? 1)) };
    return turnSize(whole, turnsBetween(c.urlTurns, this.recipe.frame?.turns ?? 0));
  }

  /** photoRx: quarter turns, clockwise, the crop screen's picture is
   *  behind the photo's turn while the turned one is made: the screen
   *  draws it turned meanwhile, so a turn is instant. */
  get cropSpin(): number {
    const c = this.cropping;
    if (!c) return 0;
    return ((((this.recipe.frame?.turns ?? 0) - c.urlTurns) % 4) + 4) % 4;
  }

  /** A frame setting (D-58), 0 when level. */
  frameValue(k: FrameSetting): number {
    const v = Number(this.recipe.frame?.[k] ?? 0);
    return Number.isFinite(v) ? v : 0;
  }

  /**
   * Set a frame setting from the crop screen's sliders. Not recorded in
   * history until Crop; Cancel puts it back. A setting at zero is left
   * out, and a level frame is no frame.
   */
  setFrame(k: FrameSetting, value: number): void {
    if (!this.cropping) return;
    const v = Math.round(value * 100) / 100;
    if (v === this.frameValue(k)) return; // Reset, with nothing to undo
    const f = { ...(this.recipe.frame ?? {}) };
    if (v === 0) delete f[k];
    else f[k] = v;
    if (Object.keys(f).length) this.recipe.frame = f;
    else delete this.recipe.frame;
  }

  /** The angle and tilts, as the crop screen's sliders have them. */
  get cropTilt(): Tilt {
    return { angle: this.frameValue('angle'), vertical: this.frameValue('vertical'), horizontal: this.frameValue('horizontal') };
  }

  setCropTilt(t: Partial<Tilt>): void {
    for (const k of ['angle', 'vertical', 'horizontal'] as const) if (t[k] !== undefined) this.setFrame(k, t[k]);
  }

  /** The crop screen's Reset: the photo as it came, with no crop, turn or
   *  tilt. Cancel puts them back. */
  resetCrop(): void {
    this.setCropTilt(LEVEL);
    this.unturn();
    this.setCropRect({ x: 0, y: 0, w: 1, h: 1 });
  }

  /** photoRx: a photo's border and words are a layout's (web/src/layouts), so the
   *  crop screen has no Canvas tab: it shows one only to a host with a
   *  `setCropPaper`. A canvas made before is kept, and drawn, until the Layout
   *  key makes a layout of it (`takePaper`). */
  onLayout = $state(false);
  /** How many layouts the open photo is on, and what the Layout key does. */
  layouts = $state(0);
  onlay = $state.raw<(() => void) | null>(null);

  get paper(): Paper | undefined {
    return $state.snapshot(this.recipe.paper) as Paper | undefined;
  }
  /** The canvas is a layout now: off the edit, as one undo step. */
  takePaper(): void {
    if (!this.recipe.paper) return;
    delete this.recipe.paper;
    this.changed();
  }

  /** The picture the crop screen would leave: the one made there, or the stage's
   *  until something in it changed. One a moment behind a finger will do. */
  get paperPicture(): { url: string } | null {
    const c = this.cropping;
    if (!c) return null;
    if (c.made) return c.made.place === this.cropPlace ? c.made : null;
    if (!this.imageUrl || this.standIn || this.imageRevision !== this.revision) return null;
    return this.cropMoved || this.imagePlace !== this.stagePlace ? null : { url: this.imageUrl };
  }

  /** The shapes and texts in the photo, on the crop screen's Canvas tab, among the
   *  other steps. They change in the recipe at once, as the sliders do: Crop records
   *  them, and Cancel puts them back. */
  get cropSteps(): Inside[] {
    return insideOf(this.recipe.steps, (s) => this.runs(s), (s) => this.stepName(s));
  }

  /** Every step there was since the screen opened: one taken out of the photo and
   *  put back is what it was. */
  private layerSeen = new Map<string, StepState>();
  private layerQueue = new LatestOnly();
  /** The steps the crop screen's own picture has. */
  private cropStepsKey = '';
  private get stepsKey(): string {
    return JSON.stringify(this.recipe.steps);
  }
  private get cropPlace(): string {
    return placeOf({ crop: this.cropping?.rect, frame: this.recipe.frame });
  }

  setCropSteps(inside: Inside[], done: boolean): void {
    if (!this.cropping) return;
    for (const s of $state.snapshot(this.recipe.steps) as StepState[]) this.layerSeen.set(s.uid, s);
    const before = this.stepsKey;
    this.recipe.steps = stepsFrom(inside, this.layerSeen, (uid, effect) => ({ uid, effect, seed: randomSeed(), params: {}, enabled: true }));
    const changed = this.stepsKey !== before;
    if (this.aloft !== null) return; // drawn by the stage; made again as it is let go
    if (changed || (done && this.cropStepsKey !== this.stepsKey)) this.layerQueue.request(() => this.renderLayers(done));
  }

  holdCropStep(uid: string | null): void {
    if (this.liftThing(uid)) this.layerQueue.request(() => this.renderLayers(uid === null));
  }

  /** The finished picture as the crop screen has it; and once the finger is up, the
   *  one under its frame, for its other tabs. */
  private async renderLayers(done: boolean): Promise<void> {
    const doc = this.doc;
    const c = this.cropping;
    if (!doc || !c) return;
    const aloft = this.aloft;
    const { crop: _c, crop_result: _r, ...rest } = this.dto();
    this.withoutAloft(rest);
    const { x, y, w, h } = c.rect;
    const place = this.cropPlace;
    try {
      const res = await api.preview(doc.id, { ...rest, ...(w < 1 || h < 1 ? { crop: { x, y, w, h }, crop_result: true } : {}) });
      const url = URL.createObjectURL(res.blob);
      await preload(url);
      if (this.cropping !== c) return URL.revokeObjectURL(url);
      const old = c.made?.url;
      c.made = { url, place };
      if (old) URL.revokeObjectURL(old);
      if (aloft === null && this.aloft === null) this.aloftShown = null;
      if (done && this.cropStepsKey !== this.stepsKey) await this.renderCropping();
    } catch (e) {
      if (this.cropping === c) this.fail(e);
    }
  }

  /** The finished picture's size, with the crop as it is on the screen. */
  get paperSize(): { w: number; h: number } | null {
    const c = this.cropping;
    const p = this.photoSize;
    if (!c || !p) return null;
    const { w, h } = cropRect(c.rect, p.w, p.h);
    return { w, h };
  }

  /** Inches or centimeters, one of the server's settings. */
  paperUnit = $state<'in' | 'cm'>('in');

  private async loadPaperUnit(): Promise<void> {
    try {
      this.paperUnit = (await getSettings()).settings.paper_unit;
    } catch {
      // Inches will do.
    }
  }

  setPaperUnit(u: 'in' | 'cm'): void {
    this.paperUnit = u;
    void updateSettings({ paper_unit: u }).catch((e) => this.refused('Unit not kept', e));
  }

  /**
   * photoRx (0.13.0): guided upright. Set the turn and tilts that make
   * `lines` (drawn on the framed picture, in its pixels) vertical or
   * horizontal, as the sliders would. Throws when the server cannot.
   */
  async uprightFrom(lines: Line[]): Promise<void> {
    const c = this.cropping;
    const size = this.photoSize;
    if (!c || !size || !lines.length) return;
    const { crop: _c, crop_result: _r, ...whole } = this.dto();
    const f = await api.upright(whole, size.w, size.h, lines);
    if (this.cropping !== c) return;
    this.setCropTilt({ angle: f.angle ?? 0, vertical: f.vertical ?? 0, horizontal: f.horizontal ?? 0 });
  }

  /** photoRx: whether the crop screen changed anything: a crop, quarter
   *  turns, the angle, a tilt or a canvas. Its key is lit while it did. */
  get cropChanged(): boolean {
    const { crop, frame: f, paper } = this.recipe;
    return !!crop || !!paper || !!(f?.turns || f?.angle || f?.vertical || f?.horizontal);
  }

  /** Whether the photo can be turned: in the crop screen, smushed or not. */
  get canTurn(): boolean {
    return !!this.cropping;
  }

  /**
   * photoRx: a quarter turn from the crop screen (lib/turn.ts). The crop,
   * every mask and Retouch's spots move with the photo, and the tilts turn
   * with it. Like the sliders, not recorded until Crop; Cancel puts it back.
   * A smush stays as it was made: the frame records the turn its picture
   * was made at (the server turns the picture by the difference), and its
   * kept steps, and groups of only those, turn when they come back
   * (`unsmush`).
   */
  turnPhoto(dir: TurnDir): void {
    if (!this.canTurn) return;
    this.quarter(dir);
    this.redrawTurned();
  }

  /** photoRx: the photo the way up it came, by the shorter way round (the
   *  crop screen's Reset). Cancel puts it back, as it does a turn. */
  unturn(): void {
    const n = this.recipe.frame?.turns ?? 0;
    if (!n || !this.canTurn) return;
    if (n === 3) this.quarter(1);
    else for (let i = 0; i < n; i++) this.quarter(-1);
    this.redrawTurned();
  }

  /** One quarter turn of everything placed on the photo. */
  private quarter(dir: TurnDir): void {
    const c = this.cropping;
    const size = this.photoSize ?? this.cropSize; // before it turns
    if (!c || !size) return;
    const r = this.recipe;
    const frame = r.smush ? turnFrameSmushed(r.frame, dir) : turnFrame(r.frame, dir);
    if (frame) r.frame = frame;
    else delete r.frame;
    c.rect = turnRect(c.rect, dir);
    r.steps = turnSteps($state.snapshot(r.steps) as StepState[], dir, size);
    for (const s of turnSteps([...this.layerSeen.values()], dir, size)) this.layerSeen.set(s.uid, s);
    Object.assign(r, turnLists(listsOf($state.snapshot(r) as RecipeState), dir, size));
    if (r.groups) {
      const below = new Set(r.steps.map((s) => s.group));
      r.groups = turnGroups($state.snapshot(r.groups) as AnyGroup[], dir, size, 1, (g) => !r.smush || below.has(g.id));
    }
  }

  /** The crop screen's picture was the other way up: made again. */
  private redrawTurned(): void {
    void this.renderCropping().catch((e) => this.fail(e));
  }

  /**
   * A smush's kept steps (and groups of only those) as the photo stands
   * now: turned by the turns since its picture was made, which the frame
   * then forgets. For Unsmush, and smushing again on top.
   */
  private catchUpSmush(): void {
    const r = this.recipe;
    const s = r.smush;
    const f = r.frame;
    if (!s || f?.smush_turns === undefined) return;
    const n = turnsBetween(f.smush_turns, f.turns ?? 0);
    const jams = new Set(s.jams.map((j) => j.group));
    const below = new Set(r.steps.map((j) => j.group));
    const size = this.sizeFor({ turns: f.smush_turns }) ?? { w: 1, h: 1 };
    s.jams = turnSteps(s.jams, 1, size, n);
    if (r.groups) r.groups = turnGroups(r.groups, 1, size, n, (g) => jams.has(g.id) && !below.has(g.id));
    delete f.smush_turns;
    if (!Object.keys(f).length) delete r.frame;
  }

  setCropRect(r: Crop): void {
    if (this.cropping) this.cropping.rect = r;
  }

  /** Close the crop screen, letting go of its picture unless it is kept. */
  private endCrop(keep = false): void {
    const url = this.cropping?.url;
    if (url && !keep) URL.revokeObjectURL(url);
    if (this.cropping?.made) URL.revokeObjectURL(this.cropping.made.url);
    this.cropping = null;
    this.landThing();
  }

  /** The crop screen changed something: Cancel asks first. A frame set right by
   *  less than a pixel or two as it opened is no change. */
  get cropDirty(): boolean {
    const c = this.cropping;
    if (!c) return false;
    return this.cropMoved || !samePaper($state.snapshot(c.paper) as Paper, this.recipe.paper) || this.snapshot() !== c.before;
  }

  /** The frame is not where it was as the screen opened. */
  private get cropMoved(): boolean {
    const c = this.cropping!;
    const was = (JSON.parse(c.before) as RecipeState).crop ?? { x: 0, y: 0, w: 1, h: 1 };
    return (['x', 'y', 'w', 'h'] as const).some((k) => Math.abs(c.rect[k] - was[k]) > 0.002);
  }

  cancelCrop(): void {
    const c = this.cropping;
    this.endCrop();
    // Put back what the sliders changed.
    if (c && this.snapshot() !== c.before) {
      this.recipe = JSON.parse(c.before) as RecipeState;
      this.revision++;
      this.render();
    }
    this.settleSharp();
    if (this.cropFromRaw) this.startRaw();
  }

  /** Apply the frame (the whole photo removes the crop), the tilts and the
   *  canvas. One undo step. */
  applyCrop(): void {
    const c = this.cropping;
    const size = this.cropSize;
    if (!c || !size) return this.endCrop();
    const px = cropRect(c.rect, size.w, size.h);
    const whole = px.w === size.w && px.h === size.h;
    // Shares rounded to 6 places: plenty for 100 megapixels, and a tidy recipe.
    const r6 = (v: number) => Math.round(v * 1e6) / 1e6;
    const next = whole ? null : { x: r6(c.rect.x), y: r6(c.rect.y), w: r6(c.rect.w), h: r6(c.rect.h) };
    const standIn = this.cropStandIn(px);
    this.endCrop(!!standIn);
    if (next) {
      this.recipe.crop = next;
      this.recipe.crop_result = true;
    } else {
      delete this.recipe.crop;
      delete this.recipe.crop_result;
    }
    const framed = this.snapshot() !== c.before;
    const paper = tidyPaper($state.snapshot(c.paper) as Paper);
    const papered = !samePaper(paper, this.recipe.paper);
    if (paper && papered) this.recipe.paper = paper;
    else if (papered) delete this.recipe.paper;
    // The canvas alone: the picture on the stage stays right.
    if (papered && !framed) {
      if (standIn) URL.revokeObjectURL(standIn.url);
      this.changed();
    }
    // The frame and the sliders, one undo step; nothing if nothing changed.
    else if (framed) {
      this.changed();
      if (standIn) this.setStandIn({ ...standIn, rev: this.revision, place: this.stagePlace });
    } else {
      if (standIn) URL.revokeObjectURL(standIn.url);
      this.settleSharp();
    }
    if (this.cropFromRaw) this.startRaw();
  }

  /**
   * photoRx: the crop screen's picture as the result, until it is rendered:
   * turned if it is behind by a turn, and tilted, as the screen drew it.
   */
  private cropStandIn(crop: Rect): Omit<StandIn, 'rev' | 'place'> | null {
    const url = this.cropping?.url;
    const p = this.photoSize;
    if (!url || !p) return null;
    const n = this.cropSpin;
    const size = n % 2 ? { w: p.h, h: p.w } : { ...p };
    const level = !n && isLevel(this.cropTilt);
    return { url, size, matrix: level ? null : mul(tiltMatrix(this.cropTilt, p.w, p.h), spinMatrix(n, size)), crop };
  }

  // -------------------------------------------------------------------------
  // Raw (D-60, D-62): the raw sensor's settings, on their own screen like
  // the crop's. They live in the recipe's `develop`, not as steps: every
  // move re-renders (the server keeps the decoded raw, so it is quick), and
  // Done records the lot as one undo step; Cancel puts them back.

  /** The open photo's white balance as shot, when it is a raw; null for
   *  any other photo, and until the server has decoded the raw. */
  rawWhite = $state<RawWhite | null>(null);
  /** The Raw screen while it is open: the recipe as it was (for Cancel),
   *  whether the gray-point picker waits for a tap, and a message. */
  rawing = $state<{ before: string; picking: boolean; note: string | null } | null>(null);

  /** The raw could not be read as one: no Raw card. */
  rawFailed = $state(false);

  /** Whether the photo has a Raw card: a raw, read or still to be. */
  get isRaw(): boolean {
    return !!this.rawWhite || (!!this.doc?.raw && !this.rawFailed);
  }

  private async loadRaw(id: number): Promise<void> {
    try {
      // Reading the raw develops it (about two seconds the first time):
      // the working line shows meanwhile (D-80).
      const w = await working(api.rawInfo(id));
      if (this.doc?.id === id) {
        this.rawWhite = w;
        this.rawFailed = w === null;
      }
    } catch {
      // Not readable as a raw: no Raw card; the photo still edits.
      if (this.doc?.id === id) {
        this.rawWhite = null;
        this.rawFailed = true;
      }
    }
  }

  /** Whether the raw's settings differ from the camera's (the card lights). */
  get rawChanged(): boolean {
    return developSet(this.recipe.develop);
  }

  startRaw(): void {
    // photoRx: it opens at once; its settings wait for the raw to be read
    // (RawTool shows the aperture meanwhile).
    this.wake();
    // A smush (0.16.0) holds the raw as developed: fixed until unsmushed.
    if (!this.isRaw || this.cropping || this.rawing || this.recipe.smush) return;
    this.leaveFor('screen');
    // photoRx: on a phone the settings are in the sheet, so bring it up.
    this.fullView = false;
    this.rawing = { before: this.snapshot(), picking: false, note: null };
  }

  private endRaw(): void {
    this.rawing = null;
    this.setClippedUrl(null);
  }

  /** photoRx (D-67): Show clipped, on the Raw screen. Whether it is on
   *  (kept while the app is open, as the brush's overlay switch is) and
   *  the map's blob URL. The map depends on the photo, its frame and its
   *  crop only, not on the raw's settings, so a dial's move asks for
   *  nothing. */
  clipped = $state<{ show: boolean; url: string | null }>({ show: false, url: null });
  private clipKey = '';
  private clipQueue = new LatestOnly();

  toggleClipped(): void {
    this.clipped.show = !this.clipped.show;
    if (this.clipped.show) this.refreshClipped();
  }

  private refreshClipped(): void {
    const doc = this.doc;
    if (!doc || !this.rawing || !this.clipped.show) return;
    const recipe = this.stageDto();
    const key = JSON.stringify([doc.id, recipe.crop ?? null, recipe.frame ?? null]);
    if (key === this.clipKey && this.clipped.url) return;
    this.clipKey = key;
    this.clipQueue.request(async () => {
      try {
        const blob = await api.rawClipped(doc.id, recipe);
        if (this.doc?.id !== doc.id || !this.rawing) return;
        const url = URL.createObjectURL(blob);
        await preload(url);
        this.setClippedUrl(url);
      } catch (e) {
        this.clipKey = '';
        this.fail(e);
      }
    });
  }

  /** photoRx (D-67): Zone EQ's or Print's map on the stage, for the step whose
   *  "show map" key is on (one at a time), with the PNG once it came. */
  zoneMap = $state<{ uid: string | null; url: string | null }>({ uid: null, url: null });
  private zoneKey = '';
  private zoneQueue = new LatestOnly();

  /** The map key of a Zone EQ or Print step: on, or off if it was on. */
  toggleZoneMap(uid: string): void {
    if (this.zoneMap.uid === uid) {
      this.hideZoneMap(uid);
      return;
    }
    this.zoneMap.uid = uid;
    this.zoneKey = '';
    this.setZoneUrl(null);
    this.refreshZoneMap();
  }

  /** The map off, if it is this step's (its card closed or went). */
  hideZoneMap(uid: string): void {
    if (this.zoneMap.uid !== uid) return;
    this.zoneMap.uid = null;
    this.zoneKey = '';
    this.setZoneUrl(null);
  }

  private refreshZoneMap(): void {
    const doc = this.doc;
    const uid = this.zoneMap.uid;
    const index = uid ? this.stepIndex(uid) : null;
    const step = uid ? this.step(uid) : undefined;
    if (!doc || !uid || index === null || !step || !this.runs(step)) {
      if (uid) this.hideZoneMap(uid);
      return;
    }
    const recipe = this.stageDto();
    // The map depends on the steps before and Size, not the curve: a
    // curve dragged does not fetch it again.
    const upTo = recipe.steps.slice(0, index + 1).map((s, i) => {
      if (i < index) return s;
      // Nor does Print's grade, which comes after its zones.
      const { zones: _, grade: __, ...rest } = s.params;
      return { ...s, params: rest };
    });
    const key = JSON.stringify([doc.id, index, { ...recipe, steps: upTo }]);
    if (key === this.zoneKey && this.zoneMap.url) return;
    this.zoneKey = key;
    this.zoneQueue.request(async () => {
      try {
        const blob = await api.zoneView(doc.id, recipe, index);
        if (this.doc?.id !== doc.id || this.zoneMap.uid !== uid) return;
        const url = URL.createObjectURL(blob);
        await preload(url);
        this.setZoneUrl(url);
      } catch (e) {
        this.zoneKey = '';
        this.fail(e);
      }
    });
  }

  private setZoneUrl(url: string | null): void {
    if (this.zoneMap.url) URL.revokeObjectURL(this.zoneMap.url);
    this.zoneMap.url = url;
  }

  private setClippedUrl(url: string | null): void {
    if (this.clipped.url) URL.revokeObjectURL(this.clipped.url);
    this.clipped.url = url;
  }

  /** Rebuilt highlights on or off (D-67); renders at once, as a dial. */
  setRebuild(on: boolean): void {
    const d = { ...(this.recipe.develop ?? {}) };
    if (on) d.rebuild_highlights = true;
    else delete d.rebuild_highlights;
    this.recipe.develop = d;
    this.revision++;
    this.render();
  }

  /** Leave the Raw screen, keeping the settings (Phil, 2026-12-05: there
   *  is no Cancel): one undo step, nothing if nothing changed. */
  applyRaw(): void {
    const r = this.rawing;
    this.endRaw();
    if (r && this.snapshot() !== r.before) this.changed();
  }

  /** Back to the raw as shot (undoable, with the rest of the visit, once
   *  the screen is left). */
  resetRaw(): void {
    if (!this.rawChanged) return;
    // Its version stays: an old edit keeps the look it was made with.
    this.recipe.develop = { version: this.recipe.develop?.version };
    this.revision++;
    this.render();
  }

  /** Where a setting rests, unset: the camera's own white balance, the color
   *  noise of the edit's developing, else 0. */
  rawHome(k: RawSetting): number {
    if (k === 'temperature' || k === 'tint') return this.rawWhite?.[k] ?? 0;
    if (k === 'color_noise' && (this.recipe.develop?.version ?? 0) >= COLOR_NOISE_FROM) return this.rawWhite?.color_noise ?? 0;
    return 0;
  }

  /** A setting's value. */
  rawValue(k: RawSetting): number {
    return this.recipe.develop?.[k] ?? this.rawHome(k);
  }

  /** Set a raw setting while the screen is open; it renders at once. One
   *  back where it rests is left out. */
  setRaw(k: RawSetting, v: number): void {
    const d = { ...(this.recipe.develop ?? {}) };
    if (Math.abs(v - this.rawHome(k)) < 1e-6) delete d[k];
    else d[k] = v;
    this.recipe.develop = d;
    this.revision++;
    this.render();
  }

  /** The raw's tone curve (D-67), as the Curves step's text; a diagonal
   *  is left out, as a 0 is. It renders at once, as a dial does; Done
   *  keeps it with the rest. */
  setRawCurve(text: string | null): void {
    const pts = text ? parseCurve(text) : null;
    // Only the bare diagonal (its two ends) is no curve. A point added on
    // the straight line changes nothing yet, but it is the start of a
    // bend: dropping it made a straight curve impossible to tap (Phil,
    // 2026-12-06).
    const plain =
      !pts || (pts.length === 2 && pts.every(([x, y]) => x === y) && pts[0][0] === 0 && pts[1][0] === 255);
    const d = { ...(this.recipe.develop ?? {}) };
    if (plain) delete d.curve;
    else d.curve = text!;
    this.recipe.develop = d;
    this.revision++;
    this.render();
  }

  /** Arm the gray-point picker: the next tap on the picture sets the white
   *  balance. A second press disarms it. */
  togglePicker(): void {
    if (!this.rawing) return;
    this.rawing.picking = !this.rawing.picking;
    this.rawing.note = null;
  }

  /** The picker's tap, at (x, y) in shares of the picture as shown. */
  async pickNeutral(x: number, y: number): Promise<void> {
    const doc = this.doc;
    const r = this.rawing;
    if (!doc || !r) return;
    r.picking = false;
    r.note = null;
    try {
      const w = await api.rawNeutral(doc.id, this.dto(), x, y);
      if (this.doc?.id !== doc.id || !this.rawing) return;
      // Whole kelvin and a tenth of tint: finer than anyone sees.
      this.setRaw('temperature', Math.round(w.temperature));
      this.setRaw('tint', Math.round(w.tint * 10) / 10);
    } catch (e) {
      if (this.rawing) this.rawing.note = e instanceof Error ? e.message : String(e);
    }
  }

  // -------------------------------------------------------------------------
  // Export (D-53): glitchRx's, copied (its app.svelte.ts, "Export"): a
  // download, Save into a folder, Save over. Replace and Save over write
  // only over files photoRx exported itself, unchanged since (D-54).

  /** The export under way, for the wait's words (Editor.svelte). */
  exportRun = $state<ExportRun | null>(null);
  /**
   * A finished export waiting for a tap to open the share sheet. Sharing
   * must start from a tap, and the export took too long to count as one.
   * Over plain HTTP a phone has no share sheet: then it is the export's
   * download link, and Save opens it in the viewer (glitchRx's D-92).
   */
  ready = $state<File | api.DownloadLink | null>(null);
  /** The export shown in the save viewer (SaveViewer.svelte), if open. */
  viewing = $state<api.DownloadLink | null>(null);
  /** A taken name being asked about (TakenDialog.svelte). */
  askTaken = $state<{
    file: string;
    replaceable: boolean;
    project: boolean;
    answer: (a: 'replace' | 'keep_both' | null) => void;
  } | null>(null);

  /** Stem used for setlist file names: `photo.jpg` -> `photo-edit`. */
  private stem(): string {
    const name = this.doc?.name ?? 'photo';
    return `${name.replace(/\.[^.]*$/, '')}-edit`;
  }

  /** What the wait says once the steps are done. */
  private encodeLabel(opts: ExportOptions): string {
    // photoRx: glitchRx's words for a project (its D-85).
    if (opts.format === 'phrx') return 'Packing the project';
    return opts.format === 'avif' ? 'Encoding AVIF (slow)' : `Encoding ${opts.format.toUpperCase()}`;
  }

  /** What the wait says now. */
  exportLabel(): string {
    const r = this.exportRun;
    if (!r) return '';
    if (r.stage === 'encode') return r.encodeLabel;
    return r.total ? `Step ${Math.min(r.done + 1, r.total)} of ${r.total}` : 'Rendering';
  }

  /**
   * Run one export with progress and cancel. `go` gets the export's id for
   * the server, and `live`, false once the user cancelled: check it before
   * doing anything with the result. Errors after a cancel are nobody's
   * business; others show as usual.
   */
  private async exporting(opts: ExportOptions, go: (job: string, live: () => boolean) => Promise<void>): Promise<void> {
    if (this.exportRun) {
      this.flash('An export is already running');
      return;
    }
    // The edit as it stands is saved first, so what is exported is kept.
    void this.flush();
    const id = exportId();
    this.exportRun = { id, stage: 'render', done: 0, total: 0, encodeLabel: this.encodeLabel(opts) };
    const live = () => this.exportRun?.id === id;
    // Ask how far it has got four times a second; one answer at a time.
    let asking = false;
    const timer = setInterval(async () => {
      if (asking) return;
      asking = true;
      try {
        const p = await api.exportProgress(id);
        if (p && this.exportRun?.id === id) Object.assign(this.exportRun, p);
      } catch {
        // A missed answer only delays the bar.
      } finally {
        asking = false;
      }
    }, 250);
    try {
      await go(id, live);
    } catch (e) {
      if (live()) this.refused('Not exported', e);
    } finally {
      clearInterval(timer);
      if (live()) this.exportRun = null;
    }
  }

  /** Stop the export under way: it goes from the screen at once, and nothing is saved. */
  cancelExport(): void {
    const r = this.exportRun;
    if (!r) return;
    this.exportRun = null;
    api.cancelExport(r.id).catch(() => {
      // The server may have finished already; nothing to undo then.
    });
  }

  async download(opts: ExportOptions): Promise<void> {
    const doc = this.doc;
    if (!doc) return;
    await this.exporting(opts, async (job, live) => {
      const link = await api.exportLink(doc.id, await this.exportDto(opts.format), opts, job);
      if (!live()) return;
      // A phone that can share it gets the share sheet; a phone that
      // cannot (plain HTTP) gets the viewer, as a download would open the
      // file in place with only a swipe back; anything else downloads the
      // link, named by the server.
      if (api.shareFiles(new File([], link.name, { type: api.mimeOf(opts) }))) {
        const file = await api.fetchLink(link);
        if (live()) this.ready = file;
      } else if (api.touch()) {
        this.ready = link;
      } else {
        api.follow(link); // and says so
      }
    });
  }

  /** Ask what to do about a taken name; null is Cancel. */
  private whenTaken(e: api.TakenError): Promise<'replace' | 'keep_both' | null> {
    return new Promise((resolve) => {
      this.askTaken = {
        file: e.file,
        replaceable: e.replaceable,
        project: false,
        answer: (a) => {
          this.askTaken = null;
          resolve(a);
        },
      };
    });
  }

  /**
   * Run a save, and while its name is taken, ask and run it again with the
   * answer. Returns the options it went through with, and what it gave
   * back; null when cancelled.
   */
  private async askingIfTaken<T>(opts: ExportOptions, run: (o: ExportOptions) => Promise<T>): Promise<[ExportOptions, T] | null> {
    for (;;) {
      try {
        return [opts, await run(opts)];
      } catch (e) {
        if (!(e instanceof api.TakenError)) throw e;
        const answer = await this.whenTaken(e);
        if (!answer) return null;
        opts = { ...opts, taken: answer };
      }
    }
  }

  /**
   * Save into a folder (null: the export folder in Settings). The name is
   * checked first, so a taken one is asked about before the export starts;
   * asked again only if the file appears while it renders.
   */
  async saveTo(opts: ExportOptions, folder: string | null, name: string, withRecipe: boolean): Promise<void> {
    const doc = this.doc;
    if (!doc) return;
    let recipe: RecipeDto;
    let checked: [ExportOptions, string[]] | null;
    try {
      recipe = await this.exportDto(opts.format);
      checked = await this.askingIfTaken(opts, (o) => api.saveTo(doc.id, recipe, o, folder, name, withRecipe, undefined, true));
    } catch (e) {
      this.refused('Not exported', e);
      return;
    }
    if (!checked) return;
    await this.exporting(checked[0], async (job, live) => {
      const done = await this.askingIfTaken(checked[0], (o) => api.saveTo(doc.id, recipe, o, folder, name, withRecipe, job));
      if (done && live()) delivery.tell(`Saved ${done[1].join(', ')}`);
    });
  }

  /**
   * Save over the file this photo's edit was last saved to, with the
   * current steps, in the format and settings it was saved with. No
   * question: the button names the file. `location` is the sheet's
   * Include location (D-87), as for every other export.
   */
  async saveOver(last: LastSave, location: boolean): Promise<void> {
    const doc = this.doc;
    if (!doc) return;
    await this.exporting({ format: last.format }, async (job, live) => {
      const saved = await api.saveOver(doc.id, await this.exportDto(last.format), job, location);
      if (live()) delivery.tell(`Saved ${saved.join(', ')}`);
    });
  }

  async downloadRecipe(): Promise<void> {
    try {
      const text = await api.recipeToToml(this.dto(true));
      await this.deliver(new Blob([text], { type: 'application/toml' }), `${this.stem()}.setlist.toml`);
    } catch (e) {
      this.refused('Setlist not downloaded', e);
    }
  }

  /** Load a setlist file: its steps replace these (undo brings them back). */
  async importRecipe(file: File): Promise<void> {
    try {
      const dto = await api.recipeFromToml(await file.text());
      // A smush in a setlist file is a picture of another photo: its kept
      // steps come back as steps, and a one-way one is let go.
      if (dto.smush) {
        dto.steps = [...(dto.smush.jams ?? []), ...dto.steps];
        delete dto.smush;
      }
      // Raw settings of the file's own bring their look; without any, the
      // photo keeps its own. They mean nothing to a photo that is no raw.
      if (!this.isRaw && !developSet(dto.develop)) delete dto.develop;
      const developing = this.recipe.develop?.version;
      this.recipe = fromSaved({ recipe: dto, state: null, updated_at: null, developing }, (e) => this.effect(e));
      this.changed();
      this.flash(`Loaded ${file.name}`);
    } catch (e) {
      this.refused(`${file.name} not loaded`, e);
    }
  }

  /** Download a file, or offer it to the share sheet on a phone. */
  private async deliver(blob: Blob, name: string): Promise<void> {
    const file = new File([blob], name, { type: blob.type });
    if (api.shareFiles(file)) {
      this.ready = file;
    } else {
      api.follow(await api.linkFor(blob, name));
      this.flash(`Downloaded ${name}`);
    }
  }

  /** Open the share sheet, or the viewer, for the waiting export (call from a tap). */
  async share(): Promise<void> {
    const file = this.ready;
    if (!file) return;
    if (!(file instanceof File)) {
      this.viewing = file;
      return;
    }
    try {
      await navigator.share({ files: [file] });
      this.ready = null;
    } catch (e) {
      // Closing the sheet is not an error; keep the file for another try.
      if (!(e instanceof DOMException && e.name === 'AbortError')) this.refused('Not shared', e);
    }
  }

  /** The picture could not be made: said until one can. */
  fail(e: unknown): void {
    this.working = null;
    this.unsaved = false;
    this.error = e instanceof Error ? e.message : String(e);
  }

  /** Something asked for did not happen: said until it was read, whatever
   *  the picture does and whichever photo is open by then. */
  private refused(what: string, e: unknown): void {
    delivery.say(what, e instanceof Error ? e.message : String(e));
  }

  flash(msg: string): void {
    delivery.tell(msg);
  }

  dismissError(): void {
    this.error = null;
  }
}

/** Resolve once the image is decoded, so swapping `src` never flashes blank. */
async function preload(url: string): Promise<void> {
  const img = new Image();
  img.src = url;
  try {
    await img.decode();
  } catch {
    // Show it anyway; the <img> will report its own failure.
  }
}

letters.from({ fonts: api.getFonts, draw: api.drawLetters });

export const app = new App();
