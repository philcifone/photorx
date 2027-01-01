// The filter (ROADMAP 2.6): by flag, by color label and by stars (0.4.0),
// by a keyword (0.9.0, D-66), and the Find sheet's words, file types,
// cameras, lenses and dates (0.11.0, D-68), within what is open. Kept as
// pure functions so they can be tested; App.svelte holds the state.

import { COLORS } from './cull';
import { KINDS, type Color, type Decision } from './api';

/** Which flags to show. 'reject': to review what was rejected (0.4.0). */
export type FlagFilter = 'all' | 'pick' | 'reject' | 'unflagged';
const FLAG_FILTERS: FlagFilter[] = ['all', 'pick', 'reject', 'unflagged'];

export interface Filter {
  flag: FlagFilter;
  /** Any of these colors (empty: any color or none). */
  colors: Color[];
  /** At least this many stars (0: any, unrated included). */
  stars: number;
  /** Only photos with an edit: the ones with the aperture badge. */
  edited?: boolean;
  /** Layouts, which the grid then shows; alone, no photos. With `edited`, both:
   *  what was made here. */
  layouts?: boolean;
  /** Dupes, without the photos they are of. */
  dupes?: boolean;
  /** Photos with this keyword or one under it (`travel` shows
   *  `travel/dc` too). Which photos those are comes from the server. */
  keyword?: string;
  // The Find sheet (0.11.0, D-68). Within each list, any of them; between
  // the parts, all.
  /** Words to find; the server says which photos match. */
  text?: string;
  /** File types (`TYPES` ids). */
  types?: string[];
  /** Cameras and lenses, as the photo lists name them. */
  cameras?: string[];
  lenses?: string[];
  /** Taken on or after, and on or before, these days ("YYYY-MM-DD"). */
  from?: string;
  to?: string;
}

/** What the filter is judged with, beyond the photo itself. */
export interface Judge<P> {
  /** Whether a cell has the filter's keyword (from the server). */
  tagged?: (p: P) => boolean;
  /** Whether a cell matches the filter's words (from the server). */
  found?: (p: P) => boolean;
  /** The files a cell stands for (a closed stack's or burst's): it
   *  matches a type, camera, lens or date if any of them does, and counts
   *  as edited if any of them is. */
  files?: (p: P) => P[];
}

/** What the Find sheet's lists read from a photo. */
export interface Findable {
  kind?: string;
  camera?: string | null;
  lens?: string | null;
  taken_at?: string | null;
  /** When its edit last changed; null or absent: no edit. */
  edited?: number | null;
  /** The photo it is a dupe of. */
  dupe_of?: number | null;
}

/** Camera raws: one file type, RAW, in the Find sheet. */
export const RAW_KINDS: ReadonlySet<string> = new Set(['raf', 'cr2', 'cr3', 'dng', 'nef', 'arw', 'orf', 'rw2', 'pef', 'srw']);

/** A file's type in the Find sheet: RAW for any camera raw, else its kind. */
export const typeOf = (kind: string | undefined): string => (kind && RAW_KINDS.has(kind) ? 'raw' : (kind ?? ''));

/** A type's label, as the grid's labels say it. */
export function typeLabel(type: string): string {
  if (type === 'raw') return 'RAW';
  return KINDS.find((k) => k.id === type)?.label ?? type.toUpperCase();
}

/** The parts of the Find sheet, each a list or a range. */
export type FindPart = 'text' | 'types' | 'cameras' | 'lenses' | 'dates';

/** Whether the Find sheet sets anything. */
export function finds(f: Filter): boolean {
  return !!f.text?.trim() || !!f.types?.length || !!f.cameras?.length || !!f.lenses?.length || !!f.from || !!f.to;
}

/** The filter without the Find sheet's parts (its Clear). */
export function withoutFind(f: Filter): Filter {
  const { text: _t, types: _y, cameras: _c, lenses: _l, from: _f, to: _o, ...rest } = f;
  return rest;
}

/** Whether a cell passes the Find sheet, leaving out `skip` (for the
 *  sheet's counts: a list counts what the other parts let through). */
export function findMatches<P extends Findable>(p: P, f: Filter, judge: Judge<P> = {}, skip?: FindPart): boolean {
  if (skip !== 'text' && f.text?.trim() && judge.found && !judge.found(p)) return false;
  const files = judge.files?.(p) ?? [p];
  const any = (test: (x: P) => boolean) => files.some(test);
  if (skip !== 'types' && f.types?.length && !any((x) => f.types!.includes(typeOf(x.kind)))) return false;
  if (skip !== 'cameras' && f.cameras?.length && !any((x) => !!x.camera && f.cameras!.includes(x.camera)))
    return false;
  if (skip !== 'lenses' && f.lenses?.length && !any((x) => !!x.lens && f.lenses!.includes(x.lens))) return false;
  if (skip !== 'dates' && (f.from || f.to)) {
    const inRange = (x: P) => {
      const day = x.taken_at?.slice(0, 10);
      return !!day && (!f.from || day >= f.from) && (!f.to || day <= f.to);
    };
    if (!any(inRange)) return false;
  }
  return true;
}

/** A short account of what the Find sheet sets, for its key: "door ·
 *  X100V · RAW · 2024". */
export function findSummary(f: Filter): string {
  const parts: string[] = [];
  if (f.text?.trim()) parts.push(f.text.trim());
  for (const c of f.cameras ?? []) parts.push(c.split(' ').length > 1 ? c.split(' ').slice(1).join(' ') : c);
  for (const l of f.lenses ?? []) parts.push(l);
  for (const t of f.types ?? []) parts.push(typeLabel(t));
  if (f.from || f.to) {
    const year = (d?: string) => d?.slice(0, 4);
    // A whole year reads as the year.
    if (f.from && f.to && f.from.endsWith('-01-01') && f.to.endsWith('-12-31') && year(f.from) === year(f.to))
      parts.push(year(f.from)!);
    else parts.push(`${f.from ?? '...'} to ${f.to ?? '...'}`);
  }
  return parts.join(' · ');
}

export const NO_FILTER: Filter = { flag: 'all', colors: [], stars: 0 };

export function isActive(f: Filter): boolean {
  return f.flag !== 'all' || f.colors.length > 0 || f.stars > 0 || !!f.edited || !!f.layouts || !!f.dupes || !!f.keyword || finds(f);
}

/** Which parts of the filter a photo fails (`find`: the Find sheet's). */
export type Mismatch = { flag: boolean; color: boolean; stars: boolean; edited: boolean; keyword: boolean; find: boolean };

/**
 * Which parts of the filter a photo fails, or null if it matches. The
 * judge's `tagged` and `found` say whether it has the filter's keyword or
 * words (the app knows, from the server); without them, those are not
 * judged.
 */
export function mismatch<P extends Decision & Findable>(p: P, f: Filter, judge: Judge<P> = {}): Mismatch | null {
  const want = { all: null, pick: 1, reject: -1, unflagged: 0 }[f.flag];
  const flag = want !== null && p.flag !== want;
  const color = f.colors.length > 0 && !(p.color && f.colors.includes(p.color));
  const stars = p.rating < f.stars;
  // What was made here: edits, dupes, and layouts, which alone leave no photos.
  const edited =
    (!!f.edited && !(judge.files?.(p) ?? [p]).some((x) => x.edited)) ||
    (!!f.dupes && p.dupe_of == null) ||
    (!!f.layouts && !f.edited && !f.dupes);
  const keyword = !!f.keyword && !!judge.tagged && !judge.tagged(p);
  const find = finds(f) && !findMatches(p, f, judge);
  return flag || color || stars || edited || keyword || find ? { flag, color, stars, edited, keyword, find } : null;
}

export const matches = <P extends Decision & Findable>(p: P, f: Filter, judge?: Judge<P>) =>
  mismatch(p, f, judge) === null;

/** The filter as it appears in the address: "flag=pick&color=green,red"
 *  ('' for none). Colors in a fixed order, so one filter has one address. */
export function toQuery(f: Filter): string {
  const parts: string[] = [];
  if (f.flag !== 'all') parts.push(`flag=${f.flag}`);
  const colors = COLORS.filter((c) => f.colors.includes(c));
  if (colors.length) parts.push(`color=${colors.join(',')}`);
  if (f.stars > 0) parts.push(`stars=${f.stars}`);
  if (f.edited) parts.push('edited=1');
  if (f.layouts) parts.push('layouts=1');
  if (f.dupes) parts.push('dupes=1');
  if (f.keyword) parts.push(`keyword=${encodeURIComponent(f.keyword)}`);
  // The Find sheet's (0.11.0): words, types, then each camera and lens as
  // a key of its own (their names may hold commas), then the dates.
  if (f.text?.trim()) parts.push(`q=${encodeURIComponent(f.text.trim())}`);
  const types = TYPE_ORDER(f.types ?? []);
  if (types.length) parts.push(`type=${types.join(',')}`);
  for (const c of [...(f.cameras ?? [])].sort()) parts.push(`camera=${encodeURIComponent(c)}`);
  for (const l of [...(f.lenses ?? [])].sort()) parts.push(`lens=${encodeURIComponent(l)}`);
  if (f.from) parts.push(`from=${f.from}`);
  if (f.to) parts.push(`to=${f.to}`);
  return parts.join('&');
}

/** Types in one order, so one filter has one address. */
const TYPE_ORDER = (types: string[]) => [...new Set(types)].sort();

const DAY = /^\d{4}-\d{2}-\d{2}$/;

/** Read a filter back from the address; anything unknown is ignored. */
export function fromQuery(q: string): Filter {
  const params = new URLSearchParams(q);
  const flag = params.get('flag');
  const colors = (params.get('color') ?? '')
    .split(',')
    .filter((c): c is Color => (COLORS as string[]).includes(c));
  const stars = Number(params.get('stars'));
  const keyword = params.get('keyword')?.trim();
  const text = params.get('q')?.trim();
  const types = TYPE_ORDER((params.get('type') ?? '').split(',').filter((t) => /^[a-z0-9]+$/.test(t)));
  const cameras = params.getAll('camera').filter(Boolean);
  const lenses = params.getAll('lens').filter(Boolean);
  const from = params.get('from') ?? '';
  const to = params.get('to') ?? '';
  return {
    flag: FLAG_FILTERS.includes(flag as FlagFilter) ? (flag as FlagFilter) : 'all',
    colors: COLORS.filter((c) => colors.includes(c)),
    stars: Number.isInteger(stars) && stars >= 1 && stars <= 5 ? stars : 0,
    ...(params.get('edited') === '1' ? { edited: true } : {}),
    ...(params.get('layouts') === '1' ? { layouts: true } : {}),
    ...(params.get('dupes') === '1' ? { dupes: true } : {}),
    ...(keyword ? { keyword } : {}),
    ...(text ? { text } : {}),
    ...(types.length ? { types } : {}),
    ...(cameras.length ? { cameras } : {}),
    ...(lenses.length ? { lenses } : {}),
    ...(DAY.test(from) ? { from } : {}),
    ...(DAY.test(to) ? { to } : {}),
  };
}

/** One entry of a Find sheet list: a value and how many photos have it. */
export interface Count {
  value: string;
  count: number;
}

/** What the Find sheet lists: the types, cameras, lenses and years among
 *  `photos` (files), each counted over those the rest of the filter lets
 *  through, most first (years newest first). */
export function facets<P extends Decision & Findable>(
  photos: readonly P[],
  f: Filter,
  judge: Judge<P> = {},
): { types: Count[]; cameras: Count[]; lenses: Count[]; years: Count[] } {
  // The rest of the filter, judged per file (a file is its own cell here).
  const rest = { ...judge, files: undefined };
  const base = photos.filter((p) => {
    const m = mismatch(p, withoutFind(f), rest);
    return m === null;
  });
  const tally = (skip: FindPart, key: (p: P) => string | null | undefined) => {
    const n = new Map<string, number>();
    for (const p of base) {
      if (!findMatches(p, f, rest, skip)) continue;
      const k = key(p);
      if (k) n.set(k, (n.get(k) ?? 0) + 1);
    }
    return [...n].map(([value, count]) => ({ value, count }));
  };
  const most = (a: Count, b: Count) => b.count - a.count || a.value.localeCompare(b.value);
  return {
    types: tally('types', (p) => typeOf(p.kind)).sort(most),
    cameras: tally('cameras', (p) => p.camera).sort(most),
    lenses: tally('lenses', (p) => p.lens).sort(most),
    years: tally('dates', (p) => p.taken_at?.slice(0, 4)).sort((a, b) => b.value.localeCompare(a.value)),
  };
}
