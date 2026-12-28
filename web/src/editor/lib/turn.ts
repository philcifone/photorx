// photoRx: quarter turns (the frame's `turns`, edit::frame on the server).
//
// A turn says which way up the photo is, so the server turns the photo
// before any step, and everything placed on it (masks, Retouch's spots,
// the crop, the tilts) lies on the photo the right way up. When the turn
// changes, these move with the photo, so each still covers what it did.
//
// Positions are shares of the picture's width and height. A clockwise turn
// takes the point (x, y) to (1 - y, x): the left edge comes to the top.
// Pixel distances are kept, so lengths stored as shares of the long side
// (brush sizes, spot radii, a rectangle's size) stay as they are.

import { letters, type Text } from 'rx-ui/letters';
import { turnFill, type Figure } from 'rx-ui/paper';
import type { Colored, Crop, Frame, Lists, Mask, MaskOp, RecipeDto, RecipeState } from './types';
import { readSpots, writeSpots } from './spots';

/** Clockwise (1) or counterclockwise (-1). */
export type TurnDir = 1 | -1;

/** Rounded to 6 places, as the crop is: a tidy recipe. */
const r6 = (v: number) => Math.round(v * 1e6) / 1e6;

/** A position after a quarter turn. */
export function turnPoint(x: number, y: number, dir: TurnDir): [number, number] {
  return dir === 1 ? [r6(1 - y), r6(x)] : [r6(y), r6(1 - x)];
}

/** A crop (or any rectangle in shares) after a quarter turn. */
export function turnRect(c: Crop, dir: TurnDir): Crop {
  return dir === 1
    ? { x: r6(1 - c.y - c.h), y: r6(c.x), w: r6(c.h), h: r6(c.w) }
    : { x: r6(c.y), y: r6(1 - c.x - c.w), w: r6(c.h), h: r6(c.w) };
}

/** A flat [x, y, x, y, ...] list after a quarter turn. */
function turnFlat(points: number[], dir: TurnDir): number[] {
  const out: number[] = [];
  for (let i = 0; i + 1 < points.length; i += 2) out.push(...turnPoint(points[i], points[i + 1], dir));
  return out;
}

const pair = (p: [number, number], dir: TurnDir) => turnPoint(p[0], p[1], dir);

type Size = { w: number; h: number };

/** Words stay upright: their box's middle goes where the turn takes it. `size`
 *  is the photo's before the turn. */
function turnText<T extends Text>(t: T, dir: TurnDir, { w, h }: Size): T {
  const long = Math.max(w, h);
  const half = [(t.width * long) / 2, ((letters.of(t)?.sketch.height ?? 1.2) * t.size * long) / 2];
  const [x, y] = turnPoint(t.at[0] + half[0] / w, t.at[1] + half[1] / h, dir);
  return { ...t, at: [r6(x - half[0] / h), r6(y - half[1] / w)] };
}

/** One mask component after a quarter turn. */
function turnOp(op: MaskOp, dir: TurnDir, size: Size): MaskOp {
  switch (op.shape) {
    case 'brush':
      return { ...op, stroke: op.stroke.map((s) => ({ ...s, points: turnFlat(s.points, dir) })) };
    case 'linear':
    case 'radial':
      return { ...op, from: pair(op.from, dir), to: pair(op.to, dir) };
    case 'rect':
    case 'ellipse':
      // Turned about its centre by a quarter: its sides trade places.
      return { ...op, center: pair(op.center, dir), size: [op.size[1], op.size[0]] };
    case 'path':
      // Corners [x, y] and smooth points [x, y, hx, hy]: the handle is a
      // position too.
      return { ...op, points: op.points.map((p) => turnFlat(p, dir)) };
    case 'color':
      return op.color ? { ...op, color: op.color.map((c) => ({ ...c, at: pair(c.at, dir) })) } : op;
    case 'text':
      return turnText(op, dir, size);
    // The last two are turned where they are kept (turnLists).
    case 'brightness':
    case 'mask':
    case 'piece':
      return op;
  }
}

/** A mask after a quarter turn of a photo of `size`. */
export function turnMask(m: Mask, dir: TurnDir, size: Size): Mask {
  return m.op ? { ...m, op: m.op.map((o) => turnOp(o, dir, size)) } : m;
}

/** The setlist's named masks and pieces after `n` quarter turns clockwise
 *  (or one `dir`). */
export function turnLists(l: Lists, dir: TurnDir, size: Size, n = 1): Lists {
  const once = ({ masks, pieces }: Lists, size: Size): Lists => ({
    ...(masks ? { masks: masks.map((m) => (m.op ? { ...m, op: m.op.map((o) => turnOp(o, dir, size)) } : m)) } : {}),
    ...(pieces
      ? {
          pieces: pieces.map((p) => ({
            ...p,
            center: pair(p.center, dir),
            ...(p.copy
              ? {
                  copy: p.copy.map((c) => ({
                    ...c,
                    // A distance, not a place: only its direction turns.
                    offset: (dir === 1 ? [0 - c.offset[1], c.offset[0]] : [c.offset[1], 0 - c.offset[0]]) as [number, number],
                    // Left to right is now top to bottom, which is a flip and half a turn.
                    ...(c.flip ? { angle: ((c.angle ?? 0) + 180) % 360 } : {}),
                  })),
                }
              : {}),
          })),
        }
      : {}),
  });
  let out: Lists = l;
  for (let i = 0; i < n; i++) out = once(out, turnSize(size, i));
  return out;
}

/** Retouch's spots (their text) after a quarter turn: centres, sources and strokes move. */
export function turnSpots(text: string, dir: TurnDir): string {
  return writeSpots(
    readSpots(text).map((s) => {
      const [x, y] = turnPoint(s.x, s.y, dir);
      const [sx, sy] = turnPoint(s.sx, s.sy, dir);
      return { ...s, x, y, sx, sy, ...(s.path ? { path: s.path.map(([a, b]) => turnPoint(a, b, dir) as [number, number]) } : {}) };
    }),
  );
}

/**
 * The frame after a quarter turn: the turns counted round, and the tilts
 * moved with the photo (a tilt is a camera's, so turning the photo turns
 * it: clockwise, vertical v becomes horizontal v and horizontal h becomes
 * vertical -h; the server's frame tests check it). The angle needs nothing:
 * turns and straightening are both clockwise about the centre.
 * Settings at zero are left out; a level frame is none.
 */
export function turnFrame(f: Frame | undefined, dir: TurnDir): Frame | undefined {
  const turns = ((((f?.turns ?? 0) + dir) % 4) + 4) % 4;
  const v = f?.vertical ?? 0;
  const h = f?.horizontal ?? 0;
  const [nv, nh] = dir === 1 ? [-h, v] : [h, -v];
  const next: Frame = { ...(f ?? {}) };
  const set = (k: keyof Frame, value: number) => {
    if (value) next[k] = value;
    else delete next[k];
  };
  set('turns', turns);
  set('vertical', nv);
  set('horizontal', nh);
  return Object.keys(next).length ? next : undefined;
}

/** Anything with steps' masks and Retouch's spots. */
interface Placed {
  effect: string;
  params: Record<string, string>;
  mask?: Mask;
  text?: Colored;
  shape?: Figure;
}

/** A drawn shape after a quarter turn: it turns as a mask's does, its gradient too. */
const turnFigure = (f: Figure, dir: TurnDir, size: Size): Figure => turnFill(turnOp(f as MaskOp, dir, size) as Figure, dir * 90);

/** Clockwise quarter turns from `from` to `to`, 0 to 3. */
export const turnsBetween = (from: number, to: number): number => (((to - from) % 4) + 4) % 4;

/** A photo's size after `n` quarter turns. */
export const turnSize = (s: Size, n: number): Size =>
  n % 2 ? { w: s.h, h: s.w } : { w: s.w, h: s.h };

/** How a recipe lays the photo in its picture: its crop and frame, as text
 *  to compare. Two pictures with the same one line up exactly. */
export const placeOf = (r: { crop?: object | null; frame?: object | null }): string =>
  JSON.stringify([r.crop ?? null, r.frame ?? null]);

/** Steps after `n` quarter turns clockwise (or one `dir`) of a photo of `size`:
 *  their masks, words, shapes and Retouch's spots move. */
export function turnSteps<T extends Placed>(steps: T[], dir: TurnDir, size: Size, n = 1): T[] {
  let out = steps;
  for (let i = 0; i < n; i++)
    out = out.map((s) => ({
      ...s,
      ...(s.mask ? { mask: turnMask(s.mask, dir, turnSize(size, i)) } : {}),
      ...(s.text ? { text: turnText(s.text, dir, turnSize(size, i)) } : {}),
      ...(s.shape ? { shape: turnFigure(s.shape, dir, turnSize(size, i)) } : {}),
      ...(s.effect === 'retouch' && s.params.spots ? { params: { ...s.params, spots: turnSpots(s.params.spots, dir) } } : {}),
    }));
  return out;
}

/** Groups after `n` quarter turns clockwise (or one `dir`): a blending
 *  group's mask moves, for the groups `which` says (all by default). */
export function turnGroups<T extends object>(groups: T[], dir: TurnDir, size: Size, n = 1, which: (g: T, i: number) => boolean = () => true): T[] {
  return groups.map((g, i) => {
    if (!which(g, i) || !('mask' in g) || !g.mask) return g;
    let mask = g.mask as Mask;
    for (let k = 0; k < n; k++) mask = turnMask(mask, dir, turnSize(size, k));
    return { ...g, mask };
  });
}

/**
 * The frame after a quarter turn with a smush (lib/turn.ts's turnFrame,
 * plus): the smushed picture keeps the turn it was made at
 * (`smush_turns`, the server turns it by the difference as it reads it),
 * left out once the photo is back at that turn.
 */
export function turnFrameSmushed(f: Frame | undefined, dir: TurnDir): Frame | undefined {
  const made = f?.smush_turns ?? f?.turns ?? 0;
  const next = turnFrame(f, dir);
  const turns = next?.turns ?? 0;
  const out: Frame = { ...(next ?? {}) };
  if (turns === made) delete out.smush_turns;
  else out.smush_turns = made;
  return Object.keys(out).length ? out : undefined;
}

/** The parts of a saved edit a quarter turn moves: the setlist's and the
 *  editor's list, each optional. */
export interface TurnableEdit {
  recipe: RecipeDto | null;
  state: Partial<RecipeState> | null;
}

/** Every text on the photo in a saved edit: a turn needs their outlines. */
export function textsOf({ recipe, state }: TurnableEdit): Text[] {
  const inMask = (m: { op?: MaskOp[] } | undefined) => (m?.op ?? []).filter((o) => o.shape === 'text');
  return [recipe, state].flatMap((r) =>
    !r ? [] : [...(r.masks ?? []), ...(r.groups ?? []).map((g) => ('mask' in g ? g.mask : undefined)), ...(r.steps ?? []).map((s) => s.mask)]
      .flatMap((m): Text[] => inMask(m))
      .concat((r.steps ?? []).flatMap((s) => s.text ?? [])),
  );
}

/**
 * A saved edit turned a quarter turn, as the crop screen's Turn would
 * leave it (the cull view's Turn key, Phil, 2026-12-19): the frame, the
 * crop, every mask and Retouch's spots, in the setlist and in the
 * editor's list alike. With no edit, an edit holding only the turn. A
 * smush keeps its picture and its steps as they were made: the frame
 * records the turn the picture was made at (turnFrameSmushed), and groups
 * of only smushed steps stay too. `size` is the photo's, as the edit has it
 * turned; only words need it.
 */
export function turnEdit(e: TurnableEdit, dir: TurnDir, blank: RecipeDto, size: Size = { w: 1, h: 1 }): TurnableEdit {
  const r = e.recipe ?? blank;
  const crop = (c: Crop | undefined) => (c ? { crop: turnRect(c, dir) } : {});
  const frame = r.smush ? turnFrameSmushed(r.frame, dir) : turnFrame(r.frame, dir);
  // A setlist's groups are numbered from 1 by its steps below a smush.
  const below = new Set(r.steps.map((s) => s.group));
  const recipe: RecipeDto = {
    ...r,
    ...crop(r.crop),
    frame,
    ...turnLists(r, dir, size),
    steps: turnSteps(r.steps, dir, size),
    ...(r.groups ? { groups: turnGroups(r.groups, dir, size, 1, (_, i) => !r.smush || below.has(i + 1)) } : {}),
  };
  if (!frame) delete recipe.frame;
  const st = e.state;
  const ids = new Set((st?.steps ?? []).map((s) => s.group));
  const state = st && {
    ...st,
    ...crop(st.crop),
    frame,
    ...turnLists(st, dir, size),
    ...(st.steps ? { steps: turnSteps(st.steps, dir, size) } : {}),
    ...(st.groups ? { groups: turnGroups(st.groups, dir, size, 1, (g) => !st.smush || ids.has(g.id)) } : {}),
  };
  if (state && !frame) delete state.frame;
  return { recipe, state };
}
