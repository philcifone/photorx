// A raw's settings in a few words, for the bottom bar. photoRx: copied
// from glitchRx's lib/raw.ts (`describeDevelop`, which keeps in step with
// its CLI's `raw::describe`), as it is.

import type { Develop } from './types';

const signed = (v: number, digits: number) => `${v > 0 ? '+' : v < 0 ? '-' : ''}${Math.abs(v).toFixed(digits)}`;

/** photoRx: the first developing that cleans color noise by default. */
export const COLOR_NOISE_FROM = 4;

/** photoRx: whether anything is set. The version alone, which every edit of
 *  a raw carries, says only which look it has. */
export const developSet = (d: Develop | undefined): boolean => !!d && Object.keys(d).some((k) => k !== 'version');

/** "4800 K, tint +6, +0.7 EV, highlights -60"; "as shot" when nothing is set. */
export function describeDevelop(d: Develop): string {
  const parts: string[] = [];
  if (d.temperature !== undefined) parts.push(`${d.temperature.toFixed(0)} K`);
  if (d.tint !== undefined) parts.push(`tint ${signed(d.tint, 0)}`);
  if (d.exposure) parts.push(`${signed(d.exposure, 1)} EV`);
  // Version 1's Highlights ran the other way (rx-raw's `upgraded`); a
  // table without a version is version 1, as in rx-raw.
  const highlights = (d.version ?? 1) === 1 ? -(d.highlights ?? 0) : d.highlights;
  const plain = (v: number | undefined, name: string) => v && parts.push(`${name} ${v.toFixed(0)}`);
  const plus = (v: number | undefined, name: string) => v && parts.push(`${name} ${signed(v, 0)}`);
  plus(highlights, 'highlights');
  plus(d.shadows, 'shadows');
  plus(d.whites, 'white point');
  plus(d.blacks, 'black point');
  if (d.curve) parts.push('curve');
  if (d.rebuild_highlights) parts.push('rebuilt highlights');
  plain(d.noise, 'noise');
  // A 0 is said too: the default may not be.
  if (d.color_noise !== undefined) parts.push(`color noise ${d.color_noise.toFixed(0)}`);
  plain(d.sharpen, 'sharpen');
  plus(d.dehaze, 'dehaze');
  plus(d.vibrance, 'vibrance');
  plus(d.saturation, 'saturation');
  return parts.length ? parts.join(', ') : 'as shot';
}
