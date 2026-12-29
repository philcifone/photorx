// What the index window says (ScanKey.svelte): why photoRx is indexing, how far
// it is, and how the last one went. "Scan" stays in the code; the page never
// says it, as scanning is what scanRx does to film.
import type { LastScan, Scan } from './api';

/** "12 s", "4 min", "1 h 23 min". */
export function howLong(seconds: number): string {
  if (seconds < 60) return `${Math.max(1, Math.round(seconds))} s`;
  const min = Math.round(seconds / 60);
  if (min < 60) return `${min} min`;
  return min % 60 ? `${Math.floor(min / 60)} h ${min % 60} min` : `${min / 60} h`;
}

const WHY: Record<Scan['why'], string> = {
  start: 'photoRx just started',
  back: 'You were away for a while',
  asked: 'You asked for it',
  missed: 'A lot changed at once',
};
export const why = (s: Scan) => WHY[s.why];

export const heading = (s: Scan) =>
  s.known === 0 ? 'First index' : s.folder ? `Indexing ${s.folder.split('/').at(-1)}` : s.look === 'full' ? 'Full index' : 'Quick index';

/** How far it is, 0 to 1; null when nobody can say (the first time). A scan
 *  that finds new folders can pass the number known: it waits near the end. */
export const share = (s: Scan): number | null => (s.known ? Math.min(0.99, s.folders / s.known) : null);

export function counted(s: Scan): string {
  const n = s.folders.toLocaleString();
  return s.known ? `${n} of ${Math.max(s.known, s.folders).toLocaleString()} folders` : `${n} folders so far`;
}

export function lastly(l: LastScan): string {
  const when = l.ago < 60 ? 'just now' : `${howLong(l.ago)} ago`;
  if (l.stopped) return `Stopped ${when}`;
  const found = l.added ? `, ${l.added.toLocaleString()} new` : '';
  return `Checked ${when}, in ${howLong(l.seconds)}${found}`;
}
