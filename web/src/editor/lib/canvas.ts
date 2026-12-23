// RX-UI: the canvas size, a near copy of glitchRx's.
// photoRx: copied from glitchRx 0.5.0's lib/canvas.ts, the crop parts only
// (D-56); work sizes are glitchRx's and cut. `validCrop` is from its
// app.svelte.ts. The crop in whole pixels is worked out as the server does
// (Crop::rect in the core), so the GUI and the server agree to the pixel.

import type { Crop } from './types';

/** A crop that lies inside the photo (from storage or a recipe file). */
export function validCrop(c: unknown): c is Crop {
  if (!c || typeof c !== 'object') return false;
  const { x, y, w, h } = c as Record<string, unknown>;
  const ok = (v: unknown): v is number => typeof v === 'number' && v >= 0 && v <= 1;
  return ok(x) && ok(y) && ok(w) && ok(h) && w > 0 && h > 0 && x + w <= 1 + 1e-9 && y + h <= 1 + 1e-9;
}

/**
 * The crop in whole pixels of a `w` x `h` photo, as the core's
 * Crop::rect: each edge rounded to the nearest pixel, at least one pixel,
 * inside the photo.
 */
export function cropRect(c: Crop | undefined, w: number, h: number): { x: number; y: number; w: number; h: number } {
  if (!c) return { x: 0, y: 0, w, h };
  const edge = (share: number, n: number) => Math.min(n, Math.max(0, Math.floor(share * n + 0.5)));
  const span = (a: number, len: number, n: number): [number, number] => {
    const lo = Math.min(edge(a, n), n - 1);
    const hi = Math.min(n, Math.max(lo + 1, edge(a + len, n)));
    return [lo, hi - lo];
  };
  const [x, cw] = span(c.x, c.w, w);
  const [y, ch] = span(c.y, c.h, h);
  return { x, y, w: cw, h: ch };
}

/**
 * Crop ratios offered: the two sides as [long, short] (null is free, [0, 0]
 * the photo's own). Which way round they apply, and how they read, follows
 * the portrait / landscape switch, as in iOS Photos: 4:5 upright, 5:4 lying.
 */
export const CROP_RATIOS: { id: string; sides: [number, number] | null }[] = [
  { id: 'free', sides: null },
  { id: 'original', sides: [0, 0] },
  { id: '1:1', sides: [1, 1] },
  { id: '5:4', sides: [5, 4] },
  { id: '16:9', sides: [16, 9] },
];

/** The ratio's label, the way round it applies. */
export function ratioLabel(sides: [number, number] | null, portrait: boolean): string {
  if (!sides) return 'Free';
  if (sides[0] === 0) return 'Original';
  const [a, b] = sides;
  return portrait ? `${b}:${a}` : `${a}:${b}`;
}

/** Width / height for the ratio, the way round it applies (null when free). */
export function ratioValue(sides: [number, number] | null, portrait: boolean, photo: number): number | null {
  if (!sides) return null;
  if (sides[0] === 0) return photo;
  const r = sides[0] / sides[1];
  return portrait ? 1 / r : r;
}

/**
 * The largest frame of ratio `rr` (width / height) inside `maxW` x `maxH`,
 * in whole pixels, so 1:1 is square to the pixel (a fractional frame could
 * round to 2942x2943). The height follows the width, so it is within half a
 * pixel of the ratio. The hair added before rounding down is for a photo's
 * own ratio, where H * (W / H) can come out just under W and lose a pixel.
 */
export function ratioSize(rr: number, maxW: number, maxH: number): { w: number; h: number } {
  const w = Math.max(1, Math.floor(Math.min(maxW, maxH * rr) + 1e-6));
  return { w, h: Math.max(1, Math.min(Math.floor(maxH + 1e-6), Math.round(w / rr))) };
}
