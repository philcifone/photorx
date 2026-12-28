// RX-UI: the opened bottom bar's height by hand, from glitchRx's (its lib/barheight.ts), for a desktop only.
// Kept on this device as a share of the room there is (the steps' panel and
// the bar's own row), so it suits a smaller window too. A phone's opened bar
// takes all of that room, for its text fields and the keyboard.

import { storageGet, storageSet } from '../editor/lib/storage';

const KEY = 'photorx.editorBarHeight';
/** Until dragged: its contents stand side by side, so it need not be tall. */
const DEFAULT = 0.4;
/** Dragged to within this many pixels of the closed bar, it closes. */
export const CLOSE_BELOW = 40;
/** The least it takes, in pixels: a field and a few of the file's rows. */
export const MIN = 116;
/** What it leaves above it: some of the photo and the steps. */
export const ABOVE = 240;

/** The share a height of `h` pixels is of `room`, kept within the limits. */
export function shareOf(h: number, room: number): number {
  if (room <= 0) return DEFAULT;
  return Math.min(Math.max(MIN, room - ABOVE), Math.max(MIN, h)) / room;
}

export function savedShare(): number {
  const n = Number(storageGet(KEY));
  return n > 0 && n <= 1 ? n : DEFAULT;
}

export const saveShare = (share: number): void => storageSet(KEY, share.toFixed(4));
