// What the grid needs to draw a stack or a burst (D-22, D-46): a label key
// on its cover that opens and folds it. (A pile of card edges behind the
// cover was tried and dropped, Phil, 2026-12-03.)

import type { Burst } from './burst';
import type { Photo } from './api';
import { dupeNo, extension, formats, mixed, type Stack } from './stack';

export interface GroupView {
  key: string;
  /** "RAF+JPG" for a closed stack, "RAF" or "JPG" on each file of an open one,
   *  "×3" for a burst. Beside a dupe badge's icon: how many, if more than one, and
   *  on a dupe its number. */
  label: string;
  open: boolean;
  /** A stack whose files disagree (bursts are never decided as one). */
  mixed: boolean;
  /** What the label key does, for its tooltip and screen readers. */
  title: string;
}

/** `p` is the file whose cell it is. None for a photo that is only a stack by its
 *  dupes, which have a badge of their own. */
export function stackView(s: Stack, p: Photo): GroupView | null {
  if (s.files.length < 2 || p.dupe_of != null) return null;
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

/** The dupe badge: on the photo, on each of its dupes, and of an unfolded RAW and
 *  JPEG shot on the file they are of. */
export function dupesView(s: Stack, p: Photo): GroupView | null {
  const mine = p.dupe_of != null;
  if (!s.dupes.length || (!mine && s.open && !s.dupes.some((d) => d.dupe_of === p.id))) return null;
  const n = s.dupes.length;
  return {
    key: s.dupesKey,
    label: mine ? dupeNo(p) : n > 1 ? String(n) : '',
    open: s.dupesOpen,
    mixed: false,
    title: `${mine ? `Dupe ${dupeNo(p)}` : `${n} ${n === 1 ? 'dupe' : 'dupes'}`}: ${s.dupesOpen ? 'fold into the photo' : 'show'}`,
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
