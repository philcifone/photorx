// The basic filter (ROADMAP 2.6): by flag and by color label, within the
// open folder. Kept as pure functions so they can be tested; App.svelte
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
}

export const NO_FILTER: Filter = { flag: 'all', colors: [] };

export function isActive(f: Filter): boolean {
  return f.flag !== 'all' || f.colors.length > 0;
}

/** Which parts of the filter a photo fails, or null if it matches. */
export function mismatch(p: Decision, f: Filter): { flag: boolean; color: boolean } | null {
  const want = { all: null, pick: 1, reject: -1, unflagged: 0 }[f.flag];
  const flag = want !== null && p.flag !== want;
  const color = f.colors.length > 0 && !(p.color && f.colors.includes(p.color));
  return flag || color ? { flag, color } : null;
}

export const matches = (p: Decision, f: Filter) => mismatch(p, f) === null;

/** The filter as it appears in the address: "flag=pick&color=green,red"
 *  ('' for none). Colors in a fixed order, so one filter has one address. */
export function toQuery(f: Filter): string {
  const parts: string[] = [];
  if (f.flag !== 'all') parts.push(`flag=${f.flag}`);
  const colors = COLORS.filter((c) => f.colors.includes(c));
  if (colors.length) parts.push(`color=${colors.join(',')}`);
  return parts.join('&');
}

/** Read a filter back from the address; anything unknown is ignored. */
export function fromQuery(q: string): Filter {
  const params = new URLSearchParams(q);
  const flag = params.get('flag');
  const colors = (params.get('color') ?? '')
    .split(',')
    .filter((c): c is Color => (COLORS as string[]).includes(c));
  return {
    flag: FLAG_FILTERS.includes(flag as FlagFilter) ? (flag as FlagFilter) : 'all',
    colors: COLORS.filter((c) => colors.includes(c)),
  };
}
