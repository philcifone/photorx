// The basic filter (ROADMAP 2.6): by flag, by color label and by stars
// (0.4.0), and by a keyword (0.9.0, D-66), within the open folder. Kept as pure functions so they can be tested; App.svelte
// holds the state.

import { COLORS } from './cull';
import type { Color, Decision } from './api';

/** Which flags to show. 'reject': to review what was rejected (0.4.0). */
export type FlagFilter = 'all' | 'pick' | 'reject' | 'unflagged';
const FLAG_FILTERS: FlagFilter[] = ['all', 'pick', 'reject', 'unflagged'];

export interface Filter {
  flag: FlagFilter;
  /** Any of these colors (empty: any color or none). */
  colors: Color[];
  /** At least this many stars (0: any, unrated included). */
  stars: number;
  /** Photos with this keyword or one under it (`travel` shows
   *  `travel/dc` too). Which photos those are comes from the server. */
  keyword?: string;
}

export const NO_FILTER: Filter = { flag: 'all', colors: [], stars: 0 };

export function isActive(f: Filter): boolean {
  return f.flag !== 'all' || f.colors.length > 0 || f.stars > 0 || !!f.keyword;
}

/** Which parts of the filter a photo fails. */
export type Mismatch = { flag: boolean; color: boolean; stars: boolean; keyword: boolean };

/**
 * Which parts of the filter a photo fails, or null if it matches.
 * `tagged` says whether the photo has the filter's keyword (the app knows,
 * from the server); without it, the keyword is not judged.
 */
export function mismatch<P extends Decision>(p: P, f: Filter, tagged?: (p: P) => boolean): Mismatch | null {
  const want = { all: null, pick: 1, reject: -1, unflagged: 0 }[f.flag];
  const flag = want !== null && p.flag !== want;
  const color = f.colors.length > 0 && !(p.color && f.colors.includes(p.color));
  const stars = p.rating < f.stars;
  const keyword = !!f.keyword && !!tagged && !tagged(p);
  return flag || color || stars || keyword ? { flag, color, stars, keyword } : null;
}

export const matches = <P extends Decision>(p: P, f: Filter, tagged?: (p: P) => boolean) =>
  mismatch(p, f, tagged) === null;

/** The filter as it appears in the address: "flag=pick&color=green,red"
 *  ('' for none). Colors in a fixed order, so one filter has one address. */
export function toQuery(f: Filter): string {
  const parts: string[] = [];
  if (f.flag !== 'all') parts.push(`flag=${f.flag}`);
  const colors = COLORS.filter((c) => f.colors.includes(c));
  if (colors.length) parts.push(`color=${colors.join(',')}`);
  if (f.stars > 0) parts.push(`stars=${f.stars}`);
  if (f.keyword) parts.push(`keyword=${encodeURIComponent(f.keyword)}`);
  return parts.join('&');
}

/** Read a filter back from the address; anything unknown is ignored. */
export function fromQuery(q: string): Filter {
  const params = new URLSearchParams(q);
  const flag = params.get('flag');
  const colors = (params.get('color') ?? '')
    .split(',')
    .filter((c): c is Color => (COLORS as string[]).includes(c));
  const stars = Number(params.get('stars'));
  const keyword = params.get('keyword')?.trim();
  return {
    flag: FLAG_FILTERS.includes(flag as FlagFilter) ? (flag as FlagFilter) : 'all',
    colors: COLORS.filter((c) => colors.includes(c)),
    stars: Number.isInteger(stars) && stars >= 1 && stars <= 5 ? stars : 0,
    ...(keyword ? { keyword } : {}),
  };
}
