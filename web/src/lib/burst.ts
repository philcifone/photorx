// Bursts (D-46, rule A): frames shot in a quick run, grouped into one cell
// like a stack and opened into compare to choose between them.
//
// Two neighbors in the grid's order belong to one burst when:
// - the camera says so: both carry its frame number (Fujifilm's
//   SequenceNumber) and the later one is the next number; a 1 always
//   starts a new burst, since every single press in continuous drive is
//   frame 1;
// - or, when neither carries one, they were taken at most a second apart.
// Always in the same folder, and never two files of one shot (a stack).
// Projects stand alone (stack.ts): one carries its original's capture time
// and frame number, so it would join the run its photo was shot in.
// A photo's dupes, unfolded, are no frames: they stay behind theirs (stack.ts).
// The grid's order may be oldest or newest first, so "later" is read from
// the capture times, not the list.

import type { Photo } from './api';
import { ALONE, stackKey } from './stack';

export interface Burst {
  key: string;
  /** In the grid's order. Each is a cell: a stack's cover, or a photo. */
  frames: Photo[];
  /** Expanded in the grid: its frames show as cells of their own. */
  open: boolean;
}

/** The longest gap the time rule allows, in seconds. */
export const BURST_GAP_S = 1;
/** The camera's numbering is trusted only this close together (a frame 2
 *  an hour after a frame 1 is a different run that lost its first). */
const SEQ_GAP_S = 10;

/** Seconds since an epoch, from "YYYY-MM-DD HH:MM:SS" (camera local time;
 *  only differences matter). NaN when absent. */
function seconds(t: string | null | undefined): number {
  if (!t) return NaN;
  return Date.parse(`${t.replace(' ', 'T')}Z`) / 1000;
}

/** Whether `b` continues the burst `a` is in. */
export function linked(a: Photo, b: Photo): boolean {
  if ((a.folder ?? '') !== (b.folder ?? '') || stackKey(a) === stackKey(b)) return false;
  if (ALONE.has(a.kind) || ALONE.has(b.kind)) return false;
  const ta = seconds(a.taken_at);
  const tb = seconds(b.taken_at);
  if (Number.isNaN(ta) || Number.isNaN(tb)) return false;
  // Earlier first, whichever way the grid runs. Several frames a second
  // share a time stamp; then the file names say, as cameras number their
  // files in order. (Not the burst numbering: two bursts can share a
  // second, and frame 2 of the first is not before frame 1 of the next.)
  const aFirst = ta !== tb ? ta < tb : a.name < b.name;
  const [x, y, tx, ty] = aFirst ? [a, b, ta, tb] : [b, a, tb, ta];
  const gap = ty - tx;
  if (x.seq != null || y.seq != null) {
    return x.seq != null && y.seq != null && y.seq === x.seq + 1 && gap <= SEQ_GAP_S;
  }
  return gap <= BURST_GAP_S;
}

export interface Bursted {
  cells: Photo[];
  /** Every frame of a burst of two or more, by its cell's photo id. */
  burstOf: Map<number, Burst>;
}

/** Group a grid's cells into bursts. A closed burst shows one cell, where
 *  its first frame was: its picked frame if it has one (the keeper chosen
 *  in compare), otherwise its first. `open` holds expanded bursts' keys. */
export function burst(cells: Photo[], open: ReadonlySet<string>): Bursted {
  const runs: Photo[][] = [];
  // The dupes unfolded after a frame: a stack's come after its last file.
  const behind = new Map<number, Photo[]>();
  for (const c of cells) {
    const after = c.dupe_of != null ? runs.at(-1)?.at(-1) : undefined;
    if (after) {
      behind.set(after.id, [...(behind.get(after.id) ?? []), c]);
      continue;
    }
    const run = runs.at(-1);
    const prev = run?.at(-1);
    if (run && prev && linked(prev, c)) run.push(c);
    else runs.push([c]);
  }
  const burstOf = new Map<number, Burst>();
  const out: Photo[] = [];
  const put = (f: Photo) => out.push(f, ...(behind.get(f.id) ?? []));
  for (const frames of runs) {
    if (frames.length < 2) {
      put(frames[0]);
      continue;
    }
    // Keyed by the earliest frame, so the key holds in either order.
    const first = frames.reduce((a, b) => (seconds(b.taken_at) < seconds(a.taken_at) ? b : a));
    const b: Burst = { key: `burst:${first.id}`, frames, open: open.has(`burst:${first.id}`) };
    for (const f of frames) burstOf.set(f.id, b);
    if (b.open) frames.forEach(put);
    else out.push(cover(b));
  }
  return { cells: out, burstOf };
}

/** The frame a closed burst shows. */
export function cover(b: Burst): Photo {
  return b.frames.find((f) => f.flag === 1) ?? b.frames[0];
}
