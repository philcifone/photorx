// Gray Mix's seven dots, and its keys: filters and films, each only moving
// the dots (rx-develop, graymix.rs).
//
// Where a key puts the dots, in stops lighter or darker for a strong color
// (a chroma of 0.12), worked out from published curves: each color given a
// plausible reflectance (LHTSS), lit by daylight, seen by Tri-X (Kodak
// F-4017) through the filter (Kodak's Wratten tables: 8 yellow, 21 orange,
// 25 red, 58 green, 47 blue), against the plain gray. Ortho is Ilford Ortho
// Plus with no filter. Infrared lies past what a photo holds, so IR is an
// imitation: leaves and skin bright, sky and water dark.

import { FLAT, dotsOf, type DotScale } from './dots';
import { formatCurve } from './curve';

const NAMES = ['Reds', 'Oranges', 'Yellows', 'Greens', 'Aquas', 'Blues', 'Purples'];
/** Their hues round OKLCh, in degrees. */
const HUES = [27, 62, 102, 142, 195, 253, 312];

/** Stops at the top or bottom of the curve, and the share of it that a
 *  chroma of 0.12 gets (both graymix.rs's). */
const SPAN = 2.5;
const SHARE = 0.944;

const color = (deg: number) => `oklch(0.68 0.13 ${deg})`;

/** A height as the card reads it: "+40", "−25", "No change". */
export function graysMoved(y: number): string {
  if (y === 128) return 'No change';
  const v = Math.round(((y - 128) / 127) * 100);
  return `${v > 0 ? '+' : '−'}${Math.min(100, Math.abs(v))}`;
}

export const GRAYS: DotScale = {
  at: HUES.map((h) => Math.round((h / 360) * 255)),
  round: true,
  spread: 'hues',
  ramp: Array.from({ length: 13 }, (_, i) => color(i * 30)),
  label: 'Colors into gray',
  hint: 'Up makes a color lighter, down darker.',
  say: (i, y) => ({ what: NAMES[i], much: graysMoved(y), color: color(HUES[i]) }),
  // Nearly gray, its hue says nothing and no dot would move it.
  place: (c) => (c.color < 0.3 ? null : c.hue),
  nowhere: 'No color here',
};

export interface Glass {
  id: string;
  name: string;
  /** The key's glass; without one it shows `short`. */
  glass?: string;
  short?: string;
  stops: number[];
}

export const GLASSES: Glass[] = [
  { id: 'none', name: 'No filter', glass: 'transparent', stops: [0, 0, 0, 0, 0, 0, 0] },
  { id: 'yellow', name: 'Yellow filter', glass: '#e8c22c', stops: [0.21, 0.15, 0.02, -0.09, -0.13, -0.09, 0.07] },
  { id: 'orange', name: 'Orange filter', glass: '#e0802a', stops: [0.67, 0.56, 0.17, -0.37, -0.76, -0.58, 0.21] },
  { id: 'red', name: 'Red filter', glass: '#c4302b', stops: [1.08, 0.82, 0.09, -0.85, -1.43, -0.77, 0.51] },
  { id: 'green', name: 'Green filter', glass: '#5e9440', stops: [-0.68, -0.48, -0.05, 0.27, 0.35, 0.19, -0.28] },
  { id: 'blue', name: 'Blue filter', glass: '#3d6fb5', stops: [-0.8, -2.19, -2.2, -1.32, 0.26, 1.23, 1.08] },
  { id: 'ortho', name: 'Orthochromatic film', short: 'Ortho', stops: [-0.8, -1.79, -1.58, -0.88, 0.29, 1.11, 0.93] },
  { id: 'ir', name: 'Like infrared film', short: 'IR', stops: [1, 0.8, 1.7, 2, -1.3, -2.2, -0.5] },
];

/** The curve a key sets. */
export function glassCurve(g: Glass): string {
  if (g.stops.every((s) => s === 0)) return FLAT;
  return formatCurve(g.stops.map((s, i) => [GRAYS.at[i], Math.round(128 + (s / SHARE / SPAN) * 127)]));
}

/** The key the dots stand at, or null when they were moved from it. */
export function glassOf(text: string): string | null {
  const now = formatCurve(dotsOf(text, GRAYS));
  return GLASSES.find((g) => formatCurve(dotsOf(glassCurve(g), GRAYS)) === now)?.id ?? null;
}
