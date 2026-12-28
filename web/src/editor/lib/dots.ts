// Curves whose dots stay put: Print's eleven zones and Gray Mix's seven
// colors. The setting is an ordinary curve (`IN:OUT/...`, as curve.ts), so
// the server draws any curve; here its dots sit at fixed places across and
// only go up and down.

import { curveFn, formatCurve, parseCurve, periodicFn, type CurvePoint } from './curve';
import type { ColorAt } from './api';

/** Nothing changed: the curve every tool starts from. */
export const FLAT = '0:128/255:128';
/** Let go this close to no change, a dot settles on it. */
const SNAP = 5;

/** One such curve: where its dots are, and how it reads. */
export interface DotScale {
  /** The dots' places across, 0 to 255, rising. */
  at: number[];
  /** Round the hue circle, so the line wraps and so does "nearest". */
  round: boolean;
  /** What of the photo lies behind the curve (the server's histogram). */
  spread: 'zones' | 'hues';
  /** The strip under the curve, from the left end to the right, evenly. */
  ramp: string[];
  /** A short mark under each dot (Print's numerals), if any. */
  marks?: string[];
  /** For a screen reader: what the curve is. */
  label: string;
  /** The line under it while no dot is chosen. */
  hint: string;
  /** A dot as people read it: its name, its change, and a color for it. */
  say: (i: number, y: number) => { what: string; much: string; color: string };
  /** Where a spot on the photo sits across, or null for nowhere. */
  place: (c: ColorAt) => number | null;
  /** What the photo says over a spot that sits nowhere. */
  nowhere?: string;
}

/** The curve's dots. Text with dots of its own places is read where these are. */
export function dotsOf(text: string, scale: DotScale): CurvePoint[] {
  const pts = parseCurve(text);
  if (!pts) return scale.at.map((x) => [x, 128]);
  if (pts.length === scale.at.length && pts.every(([x], i) => x === scale.at[i])) return pts;
  const f = (scale.round ? periodicFn : curveFn)(pts);
  return scale.at.map((x) => [x, Math.round(f(x))]);
}

/** The curve with dot `i` at height `y`. */
export function withDot(text: string, scale: DotScale, i: number, y: number): string {
  const pts = dotsOf(text, scale);
  const to = Math.round(Math.min(255, Math.max(0, y)));
  pts[i] = [pts[i][0], Math.abs(to - 128) < SNAP ? 128 : to];
  return pts.every(([, v]) => v === 128) ? FLAT : formatCurve(pts);
}

/** The dot nearest a place across. */
export function nearestDot(scale: DotScale, x: number): number {
  const apart = (a: number) => {
    const d = Math.abs(a - x);
    return scale.round ? Math.min(d, 255 - d) : d;
  };
  return scale.at.reduce((best, a, i) => (apart(a) < apart(scale.at[best]) ? i : best), 0);
}
