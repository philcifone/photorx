// Stacks (D-22, D-46): the files of one shot shown as one cell.
//
// A stack is worked out, never stored: a camera raw and the JPEG the
// camera saved with it, in the same folder, named alike but for the
// extension (any case): DSCF0007.RAF with DSCF0007.JPG. Decisions stay per
// file; deciding a stack decides every file in it.
//
// Only that pair (Phil, 2026-12-06: "It should only be like the RAW file
// plus the JPEG"). Until then any files named alike stacked, so a scan's
// TIF, the PSD worked from it and a JPEG of it folded into one cell; they
// are separate pictures and now stand alone, as does anything else that
// shares a raw's name (an edited TIF beside DSCF0007.RAF). The cover, the file
// whose thumbnail the cell shows, is the most widely readable one: a JPEG
// before a PNG before a RAW.
//
// Dupes (SPEC 3.10) fold into their photo's cell too, or its stack's, but are never
// decided with it: a dupe is another picture, with an edit and stars of its own.
// They are the stack's `dupes`, not its `files`, and unfold on their own, by a badge
// of their own. A photo with dupes is a stack of one file.
//
// Projects (.glrx, .phrx, .snrx) never stack (Phil, 2026-12-04): a project
// is the editable document, not another format of the shot, and a picture
// exported from one takes its name, so they would otherwise always fold
// together and Edit would open the picture. scanRx's Both output, a frame's
// .snrx and its JPEG, shows as two cells for the same reason.

import type { Decision, Photo } from './api';
import { RAW_KINDS } from './filter';

/** One stack: its files, cover first. */
export interface Stack {
  key: string;
  files: Photo[];
  /** Expanded in the grid: its files show as cells of their own. */
  open: boolean;
  /** Their dupes, in the order they were made, which unfold apart from the files. */
  dupes: Photo[];
  dupesKey: string;
  dupesOpen: boolean;
}

/** Which file is the cover, best first. Kinds not listed come after. */
const COVER_ORDER = ['jpeg', 'png', 'webp', 'avif', 'tiff', 'bmp', 'psd', 'raf', 'cr2', 'dng'];

/** Kinds that always stand alone, in stacks and bursts. */
export const ALONE: ReadonlySet<string> = new Set(['glrx', 'phrx', 'snrx']);

function coverRank(p: Photo): number {
  const i = COVER_ORDER.indexOf(p.kind);
  return i < 0 ? COVER_ORDER.length : i;
}

/** The file Edit opens for a shot: the raw, unless only another has an edit
 *  already, which is then the one to go on with. */
export function editFile(files: Photo[]): Photo {
  const from = files.some((f) => f.edited) ? files.filter((f) => f.edited) : files;
  return from.find((f) => RAW_KINDS.has(f.kind)) ?? from[0];
}

/** A name without its extension, for matching in any case. */
export function baseName(name: string): string {
  const dot = name.lastIndexOf('.');
  return (dot > 0 ? name.slice(0, dot) : name).toLowerCase();
}

/** The extension as written on disk, upper case: "JPG", "RAF", "TIF". */
export function extension(name: string): string {
  const dot = name.lastIndexOf('.');
  return dot > 0 ? name.slice(dot + 1).toUpperCase() : '';
}

/** What a photo is stacked by: its folder (in "All photos below" the
 *  list spans folders) and its base name. */
export function stackKey(p: Photo): string {
  return `${p.folder ?? ''}\u0000${baseName(p.name)}`;
}

export interface Stacked {
  /** What the grid shows: a stack's cover in place of its files, except
   *  for open stacks, whose files show each in its place. */
  cells: Photo[];
  /** Every file that is in a stack of two or more, or has dupes, by photo id. */
  stackOf: Map<number, Stack>;
  /** Every dupe's stack, by the dupe's id. */
  dupeIn: Map<number, Stack>;
}

/** Group a list into stacks. The list's order is kept: a stack sits
 *  where its first file was. `open` holds the keys of expanded stacks. Without
 *  `pairs` (Settings), only dupes are folded. */
export function stack(photos: Photo[], open: ReadonlySet<string>, pairs = true): Stacked {
  const groups = new Map<string, Photo[]>();
  const dupes = new Map<number, Photo[]>();
  const byId = new Map(photos.map((p) => [p.id, p]));
  // While a long list arrives, a dupe may come before its photo: a cell till then.
  const isDupe = (p: Photo) => p.dupe_of != null && byId.has(p.dupe_of);
  for (const p of photos) {
    if (isDupe(p)) {
      const of = dupes.get(p.dupe_of!);
      if (of) of.push(p);
      else dupes.set(p.dupe_of!, [p]);
      continue;
    }
    if (!pairs || p.dupe_of != null || ALONE.has(p.kind)) continue;
    const k = stackKey(p);
    const g = groups.get(k);
    if (g) g.push(p);
    else groups.set(k, [p]);
  }
  const noDupes = (key: string) => ({ dupes: [], dupesKey: `dupes:${key}`, dupesOpen: open.has(`dupes:${key}`) });
  const stackOf = new Map<number, Stack>();
  const dupeIn = new Map<number, Stack>();
  for (const [key, named] of groups) {
    // A raw and its JPEGs; no raw, no stack.
    if (!named.some((f) => RAW_KINDS.has(f.kind))) continue;
    const files = named.filter((f) => RAW_KINDS.has(f.kind) || f.kind === 'jpeg');
    if (files.length < 2) continue;
    // Stable: equal ranks keep the list's order.
    const sorted = [...files].sort((a, b) => coverRank(a) - coverRank(b));
    // Once edited, the shot shows its edit.
    if (files.some((f) => f.edited)) {
      const e = editFile(sorted);
      sorted.splice(sorted.indexOf(e), 1);
      sorted.unshift(e);
    }
    const s: Stack = { key, files: sorted, open: open.has(key), ...noDupes(key) };
    for (const f of files) stackOf.set(f.id, s);
  }
  for (const [id, list] of dupes) {
    let s = stackOf.get(id);
    if (!s) {
      s = { key: String(id), files: [byId.get(id)!], open: false, ...noDupes(String(id)) };
      stackOf.set(id, s);
    }
    s.dupes = [...s.dupes, ...list].sort((a, b) => a.id - b.id);
    for (const d of list) dupeIn.set(d.id, s);
  }
  const cells: Photo[] = [];
  const placed = new Map<string, number>(); // how many of a stack's files
  for (const p of photos) {
    if (isDupe(p)) continue; // after its photo
    const s = stackOf.get(p.id);
    if (!s) {
      cells.push(p);
      continue;
    }
    const n = (placed.get(s.key) ?? 0) + 1;
    placed.set(s.key, n);
    if (s.open) cells.push(p);
    else if (n === 1) cells.push(s.files[0]);
    // The dupes come after the last of its cells.
    if (s.dupesOpen && n === (s.open ? s.files.length : 1)) cells.push(...s.dupes);
  }
  return { cells, stackOf, dupeIn };
}

/** The stack's files, the raw first: how a shot is named and labeled. */
export function rawFirst(files: Photo[]): Photo[] {
  return [...files].sort((a, b) => Number(RAW_KINDS.has(b.kind)) - Number(RAW_KINDS.has(a.kind)));
}

/** The stack's formats for its label: "RAF+JPG". */
export function formats(s: Stack): string {
  return [...new Set(rawFirst(s.files).map((f) => extension(f.name)))].join('+');
}

/** A dupe's number, from its name: "DSCF0861-dupe_2.RAF". */
export function dupeNo(p: Photo): string {
  return p.name.match(/-dupe_(\d+)(\.[^.]*)?$/)?.[1] ?? '';
}

/** Whether the files disagree (decided apart before stacking, or by an
 *  older photoRx). The next decision on the stack sets them all. */
export function mixed(s: Stack): boolean {
  const same = (a: Decision, b: Decision) =>
    a.flag === b.flag && a.rating === b.rating && a.color === b.color;
  return s.files.some((f) => !same(f, s.files[0]));
}
