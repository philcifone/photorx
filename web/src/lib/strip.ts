// The strip: what is selected, from any folder (SPEC 16).
//
// Selecting puts photos on it, and layouts, which lie there as pictures. It
// outlives the folder: a photo is kept as the grid had it, with the files a
// decision on it changes. Pure functions here; strip.svelte.ts holds the state.

import type { Decision, Photo } from './api';
import type { Listed } from '../layouts/api';

export interface Kept {
  kind: 'photo';
  /** The cell it was chosen by: a stack's cover. */
  cell: Photo;
  /** What a decision changes: a closed stack's or burst's every file. */
  files: Photo[];
  /** The one Edit and Layout take: a RAW and JPEG shot's raw. */
  one: Photo;
}
export type Entry = Kept | { kind: 'layout'; layout: Listed };

export const keyOf = (e: Entry): string => (e.kind === 'photo' ? `p${e.one.id}` : `l${e.layout.id}`);
export const photosOf = (list: readonly Entry[]): Kept[] => list.filter((e) => e.kind === 'photo');
export const layoutsOf = (list: readonly Entry[]): Listed[] => list.flatMap((e) => (e.kind === 'layout' ? [e.layout] : []));

/** A cell of the grid, as it goes on the strip. */
export type Cell = Pick<Kept, 'cell' | 'files' | 'one'>;

/** With these cells at the end; the same list when all their files are on it already. */
export function withCells(list: readonly Entry[], cells: readonly Cell[]): readonly Entry[] {
  const have = new Set(photosOf(list).flatMap((e) => e.files.map((f) => f.id)));
  const more: Entry[] = [];
  for (const { cell, files, one } of cells) {
    const left = files.filter((f) => !have.has(f.id));
    if (!left.length) continue;
    for (const f of left) have.add(f.id);
    const pick = (p: Photo) => left.find((f) => f.id === p.id) ?? left[0];
    more.push({ kind: 'photo', cell: pick(cell), files: left, one: pick(one) });
  }
  return more.length ? [...list, ...more] : list;
}

/** Without these files: part of a stack may stay. */
export function without(list: readonly Entry[], ids: ReadonlySet<number>): Entry[] {
  return list.flatMap((e): Entry[] => {
    if (e.kind !== 'photo' || !e.files.some((f) => ids.has(f.id))) return [e];
    const files = e.files.filter((f) => !ids.has(f.id));
    const pick = (p: Photo) => (ids.has(p.id) ? files[0] : p);
    return files.length ? [{ ...e, files, cell: pick(e.cell), one: pick(e.one) }] : [];
  });
}

/** The same with the photos as `now` has them, so one shown in the grid and on
 *  the strip is one object. */
export function met(list: readonly Entry[], now: ReadonlyMap<number, Photo>): Entry[] {
  const to = (p: Photo) => now.get(p.id) ?? p;
  return list.map((e) => (e.kind === 'photo' ? { ...e, cell: to(e.cell), files: e.files.map(to), one: to(e.one) } : e));
}

/** On a strip: which photo is in hand (under a photo, the one in view; -1 for none),
 *  and those marked, by key, to be worked on together. */
export interface Marks {
  at: number;
  many: ReadonlySet<string>;
}

/** Photo `i` of these marked, or not any more; the first time, with the one in hand.
 *  With `run`, all from the one in hand to it. Down to one, that one is just in hand. */
export function marked(keys: readonly string[], { at, many }: Marks, i: number, run = false): Marks {
  const key = (k: number) => keys[k];
  if (at < 0) run = false;
  const next = new Set(many.size ? many : at < 0 ? [] : [key(at)]);
  if (run || !many.has(key(i))) {
    for (let k = run ? Math.min(at, i) : i; k <= (run ? Math.max(at, i) : i); k++) next.add(key(k));
    return { at: i, many: next };
  }
  next.delete(key(i));
  if (i === at && next.size) {
    // The next marked one comes into view, or after the last the one before.
    at = keys.findIndex((e, k) => k > i && next.has(e));
    if (at < 0) for (at = i - 1; !next.has(key(at)); ) at--;
  }
  return next.size > 1 ? { at, many: next } : { at: next.size ? keys.findIndex((e) => next.has(e)) : at, many: new Set() };
}

/** Gone through without those just taken off the strip. The one in view stays, or the
 *  next comes, or after the last the one before; null when none are left. */
export function takenOff<T extends Entry>(list: readonly T[], { at, many }: Marks, gone: ReadonlySet<string>): (Marks & { list: T[] }) | null {
  const left = list.filter((e) => !gone.has(keyOf(e)));
  const still = new Set([...many].filter((k) => !gone.has(k)));
  const may = (e: T) => !gone.has(keyOf(e)) && (!still.size || still.has(keyOf(e)));
  const next = list.slice(at).find(may) ?? list.slice(0, at).reverse().find(may);
  return next ? { list: left, at: left.indexOf(next), many: still.size > 1 ? still : new Set() } : null;
}

/** What a flag, star or label key shows for these: what they all have. */
export function shared(of: readonly Decision[]): Decision {
  const [a] = of;
  const all = <K extends keyof Decision>(k: K) => (a !== undefined && of.every((d) => d[k] === a[k]) ? a[k] : null);
  return { flag: all('flag') ?? 0, rating: all('rating') ?? 0, color: all('color') };
}
