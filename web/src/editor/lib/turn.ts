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

import type { Crop, Frame, Mask, MaskOp } from './types';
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

/** One mask component after a quarter turn. */
function turnOp(op: MaskOp, dir: TurnDir): MaskOp {
  switch (op.shape) {
    case 'brush':
      return { ...op, stroke: op.stroke.map((s) => ({ ...s, points: turnFlat(s.points, dir) })) };
    case 'linear':
    case 'radial':
      return { ...op, from: pair(op.from, dir), to: pair(op.to, dir) };
    case 'rect':
      // Turned about its centre by a quarter: its sides trade places.
      return { ...op, center: pair(op.center, dir), size: [op.size[1], op.size[0]] };
    case 'path':
      // Corners [x, y] and smooth points [x, y, hx, hy]: the handle is a
      // position too.
      return { ...op, points: op.points.map((p) => turnFlat(p, dir)) };
    case 'brightness':
      return op;
  }
}

/** A mask after a quarter turn. */
export function turnMask(m: Mask, dir: TurnDir): Mask {
  return m.op ? { ...m, op: m.op.map((o) => turnOp(o, dir)) } : m;
}

/** Retouch's spots (their text) after a quarter turn: centres and sources move. */
export function turnSpots(text: string, dir: TurnDir): string {
  return writeSpots(
    readSpots(text).map((s) => {
      const [x, y] = turnPoint(s.x, s.y, dir);
      const [sx, sy] = turnPoint(s.sx, s.sy, dir);
      return { ...s, x, y, sx, sy };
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
