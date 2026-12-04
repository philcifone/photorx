// What the grid needs to draw a stack or a burst (D-22, D-46): a pile of
// card edges behind a closed one, and a label key that opens and folds it.

import type { Burst } from './burst';
import { formats, mixed, type Stack } from './stack';

export interface GroupView {
  key: string;
  /** "JPG+RAF" for a stack, "×3" for a burst. */
  label: string;
  /** Card edges behind a closed group's cover. */
  edges: number;
  open: boolean;
  /** A stack whose files disagree (bursts are never decided as one). */
  mixed: boolean;
  /** What the label key does, for its tooltip and screen readers. */
  title: string;
}

/** One edge per further file or frame, up to three, so a burst of eight
 *  still leaves room for the photo. */
export const MAX_EDGES = 3;

export function stackView(s: Stack): GroupView {
  const odd = mixed(s);
  return {
    key: s.key,
    label: formats(s),
    edges: Math.min(s.files.length - 1, MAX_EDGES),
    open: s.open,
    mixed: odd,
    title:
      `${formats(s)}: ${s.open ? 'fold these files into one' : 'show each file of this shot'}` +
      (odd ? '. They differ: the next decision sets them all' : ''),
  };
}

export function burstView(b: Burst): GroupView {
  const n = b.frames.length;
  return {
    key: b.key,
    label: `×${n}`,
    edges: Math.min(n - 1, MAX_EDGES),
    open: b.open,
    mixed: false,
    title: `A burst of ${n}: ${b.open ? 'fold the frames into one' : 'show each frame'}`,
  };
}
