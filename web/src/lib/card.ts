// A card's photos as Import shows them: by day, a RAW and its JPEG as one.

import type { Shot } from './api';

/** One cell: a photo's files, taken or left together. */
export interface Cell {
  /** Its folder and name on the card, without the ending. */
  key: string;
  name: string;
  taken: string;
  /** The files the library does not have now. */
  files: Shot[];
  /** The file its picture is drawn from. */
  face: Shot;
  /** All of it is in the library. */
  here: boolean;
  /** Some of it was in the library once, and is gone. */
  before: boolean;
  /** "RAF + JPG" */
  kinds: string;
}

export interface Day {
  /** "2026-12-26" */
  date: string;
  cells: Cell[];
}

const stem = (path: string) => path.replace(/\.[^./]*$/, '');
const ending = (name: string) => name.slice(name.lastIndexOf('.') + 1).toUpperCase();

/** The photos, by the day they were taken, the oldest first. Not videos. */
export function byDay(shots: Shot[]): Day[] {
  const cells = new Map<string, Shot[]>();
  for (const s of shots) {
    if (s.kind === null) continue;
    const list = cells.get(stem(s.path));
    if (list) list.push(s);
    else cells.set(stem(s.path), [s]);
  }
  const days = new Map<string, Cell[]>();
  const all = [...cells].map(([key, files]): Cell => {
    // A JPEG is the quickest to draw.
    const face = files.find((f) => f.kind === 'jpeg') ?? files[0];
    return {
      key,
      name: stem(face.name),
      taken: files.reduce((a, f) => (f.taken < a ? f.taken : a), files[0].taken),
      files: files.filter((f) => f.known !== 'here'),
      face,
      here: files.every((f) => f.known === 'here'),
      before: files.some((f) => f.known === 'before'),
      kinds: files.map((f) => ending(f.name)).sort().reverse().join(' + '),
    };
  });
  all.sort((a, b) => (a.taken < b.taken ? -1 : a.taken > b.taken ? 1 : a.key < b.key ? -1 : 1));
  for (const c of all) {
    const date = c.taken.slice(0, 10);
    const list = days.get(date);
    if (list) list.push(c);
    else days.set(date, [c]);
  }
  return [...days].map(([date, list]) => ({ date, cells: list }));
}

/** Chosen when the card is opened: what the library never had. */
export const startsChosen = (c: Cell) => !c.here && !c.before;

/** "Saturday, December 26", with the year when it is not this one. */
export function dayName(date: string, now = new Date()): string {
  const d = new Date(`${date}T12:00:00`);
  if (Number.isNaN(d.getTime())) return date;
  return d.toLocaleDateString('en-US', {
    weekday: 'long',
    month: 'long',
    day: 'numeric',
    year: d.getFullYear() === now.getFullYear() ? undefined : 'numeric',
  });
}

/** The shoot's folder: "2026-12-26_night_market", or either part alone. */
export function folderName(date: string, name: string): string {
  const clean = (s: string) => s.trim().replace(/[/\\\s]+/g, '_').replace(/^[._]+|_+$/g, '');
  return [clean(date), clean(name)].filter(Boolean).join('_');
}

/** "8.4 GB", "640 MB". */
export function gigabytes(bytes: number): string {
  return bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.max(1, Math.round(bytes / 1e6))} MB`;
}
