// The editor's calls to the photoRx server (crates/photorx/src/api.rs, the
// edit mode section). The shapes are glitchRx's (types.ts, copied), so the
// editor components copied from glitchRx work unchanged; the routes are
// photoRx's, with a photo id where glitchRx has an open document.

import type { Drawn, Font, Text } from 'rx-ui/letters';
import { working } from '../../lib/work.svelte';
import { delivery } from '../../lib/saved.svelte';
import type { SavedLook } from './looks';
import type { EffectInfo, ExportFormat, ExportOptions, LastSave, RecipeDto, RecipeState, RawWhite } from './types';

/** Counts per level (256 each) of the picture as it reaches a step. */
export interface Histogram {
  red: number[];
  green: number[];
  blue: number[];
  luma: number[];
  /** photoRx, asked for with `colors` (Hue EQ and Neutrals EQ, D-67): how much color
   *  at each of 128 places round the hue circle, and how much gray at each
   *  of 128 brightnesses, weighted as the step weights them. */
  hues?: number[];
  grays?: number[];
  /** photoRx, asked for with `zones` (Zone EQ, D-67): how many pixels sit
   *  at each of 128 places across the step's zones, as its map has them. */
  zones?: number[];
}

/** photoRx: the color reaching a step at a spot (the Hue EQ and Neutrals EQ picker), and
 *  where it sits on the step's curves: across Hue EQ's curves and
 *  Neutrals EQ's (0 to 255 each), and how much each moves it (0 to 1). */
export interface ColorAt {
  rgb: [number, number, number];
  hue: number;
  brightness: number;
  color: number;
  gray: number;
  /** For a Zone EQ or Print step: where the spot sits across its zones, 0 to 255. */
  zone?: number;
}

/** A photo's saved edit: the steps that render (a glitchRx recipe) and
 *  the editor's own list as it left it (steps switched off included). */
export interface SavedEdit {
  recipe: RecipeDto | null;
  state: Partial<RecipeState> | null;
  updated_at: number | null;
  /** For a raw: the developing version (its look) of an edit whose raw
   *  settings do not say one. */
  developing?: number;
}

async function check(res: Response): Promise<Response> {
  if (!res.ok) throw new Error((await res.text()) || `${res.status} ${res.statusText}`);
  return res;
}

function post(url: string, body: unknown, method = 'POST'): Promise<Response> {
  return fetch(url, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  }).then(check);
}

/** The fonts, each with its name drawn in it. */
export const getFonts = async () => json<Font[]>(await check(await fetch('/api/fonts')));
/** Texts as outlines, for the page to draw. */
export const drawLetters = async (texts: Text[]) =>
  json<Drawn[]>(await check(await fetch('/api/letters', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(texts) })));

/** The tools, as glitchRx lists its effects. */
export const getEffects = (): Promise<EffectInfo[]> =>
  fetch('/api/effects')
    .then(check)
    .then((r) => r.json());

/** photoRx: where a photo's edit is. A layout's own copy of one is elsewhere. */
export const editUrl = (id: number) => `/api/photos/${id}/edit`;

export const getEdit = (at: string): Promise<SavedEdit> =>
  fetch(at)
    .then(check)
    .then((r) => r.json());

/** photoRx: a raw's white balance as shot (D-60), where the Raw screen's
 *  sliders start; null for a photo that is not a raw. */
export async function rawInfo(id: number): Promise<RawWhite | null> {
  const res = await fetch(`/api/photos/${id}/raw`);
  if (res.status === 404) return null;
  return (await check(res)).json();
}

/** photoRx: the gray-point picker. The white balance that makes the spot
 *  at (x, y), shares of the picture as shown, neutral grey. */
export const rawNeutral = (id: number, recipe: RecipeDto, x: number, y: number): Promise<RawWhite> =>
  working(post(`/api/photos/${id}/raw/neutral`, { recipe, x, y })).then((r) => r.json());

/** A browser sends at most 64 KB for a page that is going away. */
const KEEPALIVE_MAX = 30_000;

/** Save the edit at `at` (`editUrl`), over the one stamped `base` (its `updated_at` as
 *  read; null for a photo that had none). The server refuses with a 409 if
 *  the edit is no longer that one, so an edit never seen is never replaced.
 *  An empty recipe with no list takes the photo back to its original. Call
 *  it through saves.ts, which keeps saves in order. */
export async function saveEdit(at: string, recipe: RecipeDto, state: RecipeState | null, base: number | null): Promise<SavedEdit> {
  const body = JSON.stringify({ recipe, state, base });
  const res = await fetch(at, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body,
    // Finished even if the page is closed meanwhile.
    keepalive: new Blob([body]).size < KEEPALIVE_MAX,
  });
  if (!res.ok) throw new ApiError(res.status, (await res.text()) || `${res.status} ${res.statusText}`);
  return res.json();
}

/** photoRx: remove a photo's edit, back to the original (or a project's
 *  own steps): the one stamped `base`, as in `saveEdit`. */
export async function deleteEdit(at: string, base: number | null): Promise<void> {
  const res = await fetch(`${at}${base === null ? '' : `?base=${base}`}`, { method: 'DELETE' });
  if (!res.ok) throw new ApiError(res.status, (await res.text()) || `${res.status} ${res.statusText}`);
}

/** A rendered preview and how long the server took. */
export interface Rendered {
  blob: Blob;
  width: number;
  height: number;
  /** photoRx: the photo's own size, upright (for the crop screen). */
  photoWidth: number;
  photoHeight: number;
  ms: number;
  /** photoRx: the photo carries a color profile (the bottom bar's "ICC"). */
  icc: boolean;
}

/** The live preview: the recipe (not saved) on the photo's preview
 *  picture, or with `original`, the photo as it is. With `fit`, shrunk
 *  to fit that box once rendered (the steps still see the whole preview). */
export async function preview(
  id: number,
  recipe: RecipeDto,
  original = false,
  signal?: AbortSignal,
  fit?: { w: number; h: number },
): Promise<Rendered> {
  const box = fit ? { max_w: Math.round(fit.w), max_h: Math.round(fit.h) } : {};
  // photoRx: the working line shows while a slow render runs (D-80).
  const res = await working(
    fetch(`/api/photos/${id}/preview`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ recipe, original, ...box }),
      signal,
    }).then(check),
  );
  return {
    blob: await res.blob(),
    width: Number(res.headers.get('x-width')),
    height: Number(res.headers.get('x-height')),
    photoWidth: Number(res.headers.get('x-photo-width')),
    photoHeight: Number(res.headers.get('x-photo-height')),
    ms: Number(res.headers.get('x-render-ms')),
    icc: res.headers.get('x-icc') === '1',
  };
}

/**
 * photoRx: a zoomed view's sharp patch (glitchRx's preview with `crop`):
 * part of the full-resolution render (or the original's, framed by the
 * crop), at most `maxW` x `maxH` pixels. `rect` is where it sits, in
 * fractions of the picture, from the pixels the server cut.
 */
export async function patch(
  id: number,
  recipe: RecipeDto,
  crop: { x: number; y: number; w: number; h: number },
  maxW: number,
  maxH: number,
  original = false,
  /** photoRx (0.17.0): a background tile of the zoom prefetch, cancelled
   *  by this signal, and quiet: the working line is for what was asked. */
  background?: AbortSignal,
): Promise<{ blob: Blob; rect: { x: number; y: number; w: number; h: number }; ms: number; part: boolean }> {
  const req = fetch(`/api/photos/${id}/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ recipe, original, crop, max_w: maxW, max_h: maxH }),
    signal: background,
  }).then(check);
  const res = await (background ? req : working(req));
  const [x, y, w, h] = (res.headers.get('x-crop') ?? '0,0,1,1').split(',').map(Number);
  const cw = Number(res.headers.get('x-canvas-width')) || 1;
  const ch = Number(res.headers.get('x-canvas-height')) || 1;
  return {
    blob: await res.blob(),
    rect: { x: x / cw, y: y / ch, w: w / cw, h: h / ch },
    ms: Number(res.headers.get('x-render-ms')),
    // photoRx: rendered as the part on screen alone, so quick to ask again.
    part: res.headers.get('x-render-part') === '1',
  };
}

/** Histograms of the picture as it reaches step `step` (from 0). */
/**
 * The mask overlay for step `step` (D-64): a PNG of the mask's coverage in
 * `tint`, on the same picture the preview shows, so it lies over it.
 */
export const maskView = (
  id: number,
  recipe: RecipeDto,
  step: number,
  tint: [number, number, number],
  /** A group's mask instead (0.16.0): its number in the setlist, from 1. */
  group?: number,
): Promise<Blob> => post(`/api/photos/${id}/mask`, { recipe, step, ...(group ? { group } : {}), tint }).then((r) => r.blob());

/** One of a Collage step's pieces (its number in the setlist), cut out of the picture as it reaches the step, and
 *  where it lies: x, y, width and height, as shares of the photo. Null while
 *  its outline covers nothing. `step` counts the steps sent, from 0; `long`,
 *  how large to have it: as on a photo with that long an edge. */
export async function cutout(
  id: number,
  recipe: RecipeDto,
  step: number,
  piece: number,
  long: number,
): Promise<{ blob: Blob; place: [number, number, number, number] } | null> {
  const res = await post(`/api/photos/${id}/cutout`, { recipe, step, piece, long });
  if (res.status === 204) return null;
  const place = (res.headers.get('x-place') ?? '').split(',').map(Number) as [number, number, number, number];
  return { blob: await res.blob(), place };
}

/**
 * Smush (0.16.0): the server renders the edit through its first `through`
 * steps (those that run) at full size and holds the picture.
 */
export const smush = (id: number, recipe: RecipeDto, through: number): Promise<{ picture: string; bytes: number }> =>
  post(`/api/photos/${id}/smush`, { recipe, through }).then((r) => r.json());

/** Whether the server holds a smushed picture (it lets them go on a restart). */
export const smushHeld = async (picture: string): Promise<boolean> =>
  (await fetch(`/api/smush/${encodeURIComponent(picture)}`)).ok;

/** photoRx (D-67): the raw's clipped areas as a white PNG with alpha, lying
 *  on the stage's picture (its frame and crop applied). */
export const rawClipped = (id: number, recipe: RecipeDto): Promise<Blob> =>
  post(`/api/photos/${id}/raw/clipped`, { recipe }).then((r) => r.blob());

export const histogram = (
  id: number,
  recipe: RecipeDto,
  step: number,
  colors = false,
  zones = false,
): Promise<Histogram> => post(`/api/photos/${id}/histogram`, { recipe, step, colors, zones }).then((r) => r.json());

/** photoRx (D-67): Zone EQ's map for step `step`, a gray PNG lying on the
 *  stage's picture (black the deepest zone, white white). */
export const zoneView = (id: number, recipe: RecipeDto, step: number): Promise<Blob> =>
  post(`/api/photos/${id}/zones`, { recipe, step }).then((r) => r.blob());

/** photoRx: the color reaching step `step` at (x, y), shares of the picture as shown. */
/**
 * photoRx (0.13.0): guided upright. The frame (turn, tilts) that makes the
 * lines, drawn on the framed picture in its pixels, vertical or horizontal.
 */
export const upright = (
  recipe: RecipeDto,
  width: number,
  height: number,
  lines: number[][],
): Promise<{ angle?: number; vertical?: number; horizontal?: number }> =>
  post('/api/upright', { recipe, width, height, lines }).then((r) => r.json());

/** photoRx (0.13.0): a source for Retouch's new spot, as shares of the photo. */
export const spotSource = (
  id: number,
  recipe: RecipeDto,
  step: number,
  x: number,
  y: number,
  r: number,
  path: [number, number][] = [],
): Promise<{ x: number; y: number }> =>
  post(`/api/photos/${id}/spot-source`, { recipe, step, x, y, r, path }).then((r) => r.json());

export const colorAt = (id: number, recipe: RecipeDto, step: number, x: number, y: number): Promise<ColorAt> =>
  post(`/api/photos/${id}/color`, { recipe, step, x, y }).then((r) => r.json());

// ---------------------------------------------------------------------------
// Exporting an edit (D-53): glitchRx's calls (its lib/api.ts), with photoRx's
// routes, a photo id where glitchRx has an open document.


/** An error from the server, with its HTTP status. */
export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

/**
 * A save found its name taken (glitchRx's D-93): Keep both or Cancel, then
 * save again with the answer. photoRx never writes over a file, so
 * `replaceable` is always false here.
 */
export class TakenError extends ApiError {
  constructor(
    message: string,
    public file: string,
    public replaceable: boolean,
  ) {
    super(409, message);
  }
}

/** Throw a TakenError for a save's "already exists" answer. */
async function failTaken(res: Response): Promise<void> {
  if (res.status !== 409 || !res.headers.get('x-taken')) return;
  let body: { error?: string; file?: string; replaceable?: boolean } = {};
  try {
    body = await res.json();
  } catch {
    // Keep the defaults below.
  }
  throw new TakenError(body.error ?? 'already exists', body.file ?? '', !!body.replaceable);
}

/** photoRx's errors are plain text (glitchRx's are JSON); either works. */
async function fail(res: Response): Promise<never> {
  let msg = `${res.status} ${res.statusText}`;
  const text = await res.text().catch(() => '');
  try {
    const body = JSON.parse(text);
    if (body && typeof body.error === 'string') msg = body.error;
  } catch {
    if (text) msg = text;
  }
  throw new ApiError(res.status, msg);
}

async function json<T>(res: Response): Promise<T> {
  if (!res.ok) await fail(res);
  return (await res.json()) as T;
}

function postJson(url: string, body: unknown): Promise<Response> {
  return fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
}

/**
 * A finished file waiting on the server for a few minutes. Downloads go
 * through these rather than `blob:` URLs: Firefox on iOS names a blob
 * download after its random id and ignores the name asked for.
 */
export interface DownloadLink {
  url: string;
  name: string;
}

/** The edited photo at full size, held behind a download link. */
export async function exportLink(id: number, recipe: RecipeDto, opts: ExportOptions, job?: string): Promise<DownloadLink> {
  return json<DownloadLink>(await working(postJson(`/api/photos/${id}/export`, { recipe, ...opts, job })));
}

/** How far export `id` has got; null when it is not (or no longer) under way. */
export async function exportProgress(id: string): Promise<{ stage: 'render' | 'encode'; done: number; total: number } | null> {
  const res = await fetch(`/api/exports/${encodeURIComponent(id)}`);
  if (res.status === 404) return null;
  return json(res);
}

/** Stop export `id`; nothing it would have written is written. */
export async function cancelExport(id: string): Promise<void> {
  const res = await fetch(`/api/exports/${encodeURIComponent(id)}/cancel`, { method: 'POST' });
  if (!res.ok) await fail(res);
}

/** A small file made here (a setlist), held behind a download link. */
export async function linkFor(blob: Blob, name: string): Promise<DownloadLink> {
  const res = await fetch(`/api/downloads?name=${encodeURIComponent(name)}`, {
    method: 'POST',
    headers: { 'Content-Type': blob.type || 'application/octet-stream' },
    body: blob,
  });
  return json<DownloadLink>(res);
}

/** The file behind a link, for the share sheet. */
export async function fetchLink(link: DownloadLink): Promise<File> {
  const res = await fetch(link.url);
  if (!res.ok) await fail(res);
  const blob = await res.blob();
  return new File([blob], link.name, { type: blob.type });
}

/** What an export is, as a MIME type (to ask the share sheet before fetching). */
export function mimeOf(opts: ExportOptions): string {
  return `image/${opts.format}`;
}

/**
 * Save into a folder (relative to home; null for the export folder in
 * Settings); returns the files written. A taken name throws TakenError.
 * With `check`, only the name is checked: nothing is rendered or written.
 */
export async function saveTo(
  id: number,
  recipe: RecipeDto,
  opts: ExportOptions,
  folder: string | null,
  name: string,
  withRecipe: boolean,
  job?: string,
  check = false,
): Promise<string[]> {
  const res = await postJson(`/api/photos/${id}/save-to`, {
    recipe,
    ...opts,
    ...(folder === null ? {} : { folder }),
    name,
    with_recipe: withRecipe,
    job,
    check,
  });
  await failTaken(res);
  if (check && res.ok) return [];
  return (await json<{ saved: string[] }>(res)).saved;
}

/** The name to suggest (no extension), and whether AVIF keeps the photo's profile. */
export async function suggestName(
  id: number,
  folder: string | null,
  format: ExportFormat,
  recipe: RecipeDto,
): Promise<{ name: string; avif_keeps_profile: boolean }> {
  // The recipe says whether a DNG is a conversion (the photo's own name).
  return json(await postJson(`/api/photos/${id}/suggest`, { ...(folder === null ? {} : { folder }), format, recipe }));
}

/** Where this photo's edit was last saved (glitchRx's D-96), or null. */
export const lastSave = async (id: number) => json<LastSave | null>(await fetch(`/api/photos/${id}/last-save`));

/**
 * Save over the file this photo's edit was last saved to, in the format
 * and settings it was saved with; returns the files written.
 */
export async function saveOver(id: number, recipe: RecipeDto, job: string | undefined, location: boolean): Promise<string[]> {
  // photoRx (D-87): Include location as the sheet has it, as every export.
  const res = await postJson(`/api/photos/${id}/save-over`, { recipe, job, location });
  return (await json<{ saved: string[] }>(res)).saved;
}

/** The user's own looks (crates/photorx/src/edit/looks.rs). */
export const getLooks = (): Promise<SavedLook[]> =>
  fetch('/api/looks')
    .then(check)
    .then((r) => r.json());

/** Save a look: as saved, or `taken` with the name it has when one is there
 *  and `replace` was not said. */
export async function saveLook(look: SavedLook, replace: boolean): Promise<{ saved: SavedLook } | { taken: true }> {
  const { name, ...rest } = look;
  const res = await fetch(`/api/looks/${encodeURIComponent(name)}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ...rest, replace }),
  });
  if (res.status === 409) return { taken: true };
  return { saved: await (await check(res)).json() };
}

export const deleteLook = (name: string): Promise<Response> =>
  fetch(`/api/looks/${encodeURIComponent(name)}`, { method: 'DELETE' }).then(check);

/** The photo with a look on it, small, for the looks row. Not said on the
 *  working line, as `preview` is: the photo is not waiting for it. */
export const lookPicture = (id: number, recipe: RecipeDto, w: number, h: number, signal: AbortSignal): Promise<Blob> =>
  fetch(`/api/photos/${id}/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ recipe, original: false, max_w: Math.round(w), max_h: Math.round(h) }),
    signal,
  })
    .then(check)
    .then((r) => r.blob());

export async function recipeToToml(recipe: RecipeDto): Promise<string> {
  const res = await postJson('/api/recipe/to-toml', recipe);
  if (!res.ok) await fail(res);
  return res.text();
}

export async function recipeFromToml(text: string): Promise<RecipeDto> {
  return json<RecipeDto>(await fetch('/api/recipe/from-toml', { method: 'POST', body: text }));
}

/**
 * Whether to hand files to the share sheet instead of downloading them:
 * touch devices that can share files (iOS, Android). On iOS this is the
 * native way to save (Save Image, Save to Files, AirDrop), and in an app
 * added to the home screen a download could open the file in place, with
 * no back button to return.
 */
export function shareFiles(file: File): boolean {
  return touch() && typeof navigator.canShare === 'function' && navigator.canShare({ files: [file] });
}

/** A phone or tablet: touch is the main way in (`pointer: coarse`). */
export function touch(): boolean {
  return matchMedia('(pointer: coarse)').matches;
}

/** Start downloading a link: a plain GET the browser saves under the server's name. */
export function follow(link: DownloadLink): void {
  // The browser's download, or the desktop app's save with its notice
  // (lib/saved.svelte.ts, D-74).
  void delivery.deliver(link);
}
