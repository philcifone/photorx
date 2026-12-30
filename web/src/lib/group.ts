// What the grid needs to draw a stack or a burst (D-22, D-46): a label key
// on its cover that opens and folds it. (A pile of card edges behind the
// cover was tried and dropped, Phil, 2026-12-03.)

import type { Burst } from './burst';
import type { Photo } from './api';
import { extension, formats, mixed, type Stack } from './stack';

export interface GroupView {
  key: string;
  /** "RAF+JPG" for a closed stack, "RAF" or "JPG" on each file of an open one,
   *  "×3" for a burst. */
  label: string;
  open: boolean;
  /** A stack whose files disagree (bursts are never decided as one). */
  mixed: boolean;
  /** What the label key does, for its tooltip and screen readers. */
  title: string;
}

/** `p` is the file whose cell it is. */
export function stackView(s: Stack, p: Photo): GroupView {
  const odd = mixed(s);
  return {
    key: s.key,
    label: s.open ? extension(p.name) : formats(s),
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
    open: b.open,
    mixed: false,
    title: `A burst of ${n}: ${b.open ? 'fold the frames into one' : 'show each frame'}`,
  };
}
