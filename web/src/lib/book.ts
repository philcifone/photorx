// The pages of a PDF as the page lists them before it is made (SPEC 9).

import { thumbOf } from '../layouts/api';
import { thumbUrl, type BookRequest, type PageOf } from './api';
import { keyOf, type Entry } from './strip';

export interface Leaf {
  key: string;
  name: string;
  thumb: string;
  of: PageOf;
}

/** A page for each, in their order: a photo as the strip shows it, a layout as it is. */
export const leavesOf = (list: readonly Entry[]): Leaf[] =>
  list.map((e) =>
    e.kind === 'photo'
      ? { key: keyOf(e), name: e.one.name, thumb: thumbUrl(e.one, 'g'), of: { photo: e.one.id } }
      : { key: keyOf(e), name: e.layout.name, thumb: thumbOf(e.layout), of: { layout: e.layout.id } },
  );

/** Page `i` earlier or later by one. */
export function moved<T>(list: readonly T[], i: number, by: 1 | -1): T[] {
  const next = [...list];
  if (next[i] !== undefined && next[i + by] !== undefined) [next[i], next[i + by]] = [next[i + by], next[i]];
  return next;
}

/** The page a photo lies on. */
export interface PagePaper {
  paper: BookRequest['paper'];
  turn: 'auto' | 'portrait' | 'landscape';
}

/** As remembered, each field checked. */
export function readPaper(text: string | null): PagePaper {
  let raw: Partial<PagePaper> = {};
  try {
    raw = JSON.parse(text ?? '{}') ?? {};
  } catch {
    // A bad value: the defaults.
  }
  return {
    paper: raw.paper === 'letter' || raw.paper === 'a4' ? raw.paper : 'photo',
    turn: raw.turn === 'portrait' || raw.turn === 'landscape' ? raw.turn : 'auto',
  };
}

export const bookOf = (pages: readonly Leaf[], { paper, turn }: PagePaper, name: string): BookRequest => ({
  pages: pages.map((p) => p.of),
  paper,
  landscape: turn === 'auto' ? null : turn === 'landscape',
  name,
});
