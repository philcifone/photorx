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
  /** Every file that is in a stack of two or more, by photo id. */
  stackOf: Map<number, Stack>;
}

/** Group a list into stacks. The list's order is kept: a stack sits
 *  where its first file was. `open` holds the keys of expanded stacks. */
export function stack(photos: Photo[], open: ReadonlySet<string>): Stacked {
  const groups = new Map<string, Photo[]>();
  for (const p of photos) {
    if (ALONE.has(p.kind)) continue;
    const k = stackKey(p);
    const g = groups.get(k);
    if (g) g.push(p);
    else groups.set(k, [p]);
  }
  const stackOf = new Map<number, Stack>();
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
    const s: Stack = { key, files: sorted, open: open.has(key) };
    for (const f of files) stackOf.set(f.id, s);
  }
  const cells: Photo[] = [];
  const placed = new Set<string>();
  for (const p of photos) {
    const s = stackOf.get(p.id);
    if (!s || s.open) cells.push(p);
    else if (!placed.has(s.key)) {
      placed.add(s.key);
      cells.push(s.files[0]);
    }
  }
  return { cells, stackOf };
}

/** The stack's files, the raw first: how a shot is named and labeled. */
export function rawFirst(files: Photo[]): Photo[] {
  return [...files].sort((a, b) => Number(RAW_KINDS.has(b.kind)) - Number(RAW_KINDS.has(a.kind)));
}

/** The stack's formats for its label: "RAF+JPG". */
export function formats(s: Stack): string {
  return [...new Set(rawFirst(s.files).map((f) => extension(f.name)))].join('+');
}

/** Whether the files disagree (decided apart before stacking, or by an
 *  older photoRx). The next decision on the stack sets them all. */
export function mixed(s: Stack): boolean {
  const same = (a: Decision, b: Decision) =>
    a.flag === b.flag && a.rating === b.rating && a.color === b.color;
  return s.files.some((f) => !same(f, s.files[0]));
}
