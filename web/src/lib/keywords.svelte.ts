// Keywords on the page (SPEC 8, D-66): the library's list, kept for
// suggestions, and the rules a keyword follows, the same as the server's
// (`crates/photorx/src/keywords.rs`): levels joined by `/`, each trimmed,
// runs of spaces made one, empty levels dropped; matched without regard to
// case (ASCII letters, as SQLite's NOCASE).

import { getKeywords, type KeywordCount } from './api';

const MAX_LEVELS = 10;
const MAX_LEVEL = 100;

/** A keyword as typed, cleaned; null if nothing is left or it is too long. */
export function cleanKeyword(raw: string): string | null {
  const levels = raw
    .split('/')
    .map((l) => l.split(/\s+/).filter(Boolean).join(' '))
    .filter(Boolean);
  if (!levels.length || levels.length > MAX_LEVELS) return null;
  // Control characters are refused, as the server refuses them.
  // eslint-disable-next-line no-control-regex
  if (levels.some((l) => [...l].length > MAX_LEVEL || /[\u0000-\u001f\u007f]/.test(l))) return null;
  return levels.join('/');
}

/** ASCII-only lowercase, as SQLite's NOCASE compares. */
export const fold = (s: string) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());

/** Whether two keywords are the same one. */
export const sameKeyword = (a: string, b: string) => fold(a) === fold(b);

/** A keyword's parents and its last level, for showing the last one plainly. */
export function splitKeyword(path: string): { parents: string[]; leaf: string } {
  const levels = path.split('/');
  return { parents: levels.slice(0, -1), leaf: levels[levels.length - 1] };
}

/**
 * Suggestions for what is being typed: keywords whose last level starts
 * with it first, then those where any level does, then any that contain
 * it; the more used first within each. With nothing typed, the most used.
 * Keywords in `exclude` (the photo's own) are left out.
 */
export function suggest(all: KeywordCount[], typed: string, exclude: string[], limit = 6): string[] {
  const t = fold(typed.trim());
  const skip = new Set(exclude.map(fold));
  const rank = (path: string): number | null => {
    const p = fold(path);
    if (!t) return 0;
    const levels = p.split('/');
    if (levels[levels.length - 1].startsWith(t)) return 0;
    if (p.startsWith(t) || levels.some((l) => l.startsWith(t))) return 1;
    return p.includes(t) ? 2 : null;
  };
  return all
    .filter((k) => !skip.has(fold(k.path)))
    .map((k) => ({ k, r: rank(k.path) }))
    .filter((x): x is { k: KeywordCount; r: number } => x.r !== null)
    .sort((a, b) => a.r - b.r || b.k.count - a.k.count || a.k.path.localeCompare(b.k.path))
    .slice(0, limit)
    .map((x) => x.k.path);
}

/** The library's keywords, loaded when first wanted and again after a change. */
class Keywords {
  list = $state<KeywordCount[]>([]);
  private loaded = false;
  private loading: Promise<void> | null = null;

  /** Load the list if it is not loaded yet. */
  want(): void {
    if (!this.loaded) void this.refresh();
  }

  /** Load it again (after keywords were added, removed or renamed). */
  refresh(): Promise<void> {
    this.loading ??= getKeywords()
      .then((l) => {
        this.list = l;
        this.loaded = true;
      })
      .catch(() => {
        // Suggestions are a convenience: without them, typing still works.
      })
      .finally(() => (this.loading = null));
    return this.loading;
  }
}

export const keywords = new Keywords();
