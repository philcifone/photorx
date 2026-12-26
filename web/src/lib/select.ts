// Selecting photos in the grid (D-51).
//
// A finger and a mouse select differently, as on a phone and in Finder:
//
// - A tap opens a photo in the loupe. A long press starts select mode
//   (Phil, 2026-12-04, as in Google Photos) with that photo selected; in
//   select mode a tap selects or deselects, and deselecting the last photo
//   ends it. Done (or Escape) ends it too.
// - A click selects one photo; Ctrl (Cmd) click adds or removes one;
//   Shift click adds the run from the last one clicked, and takes out a
//   photo already selected (Phil, 2026-12-19); a plain click on
//   the only selected photo opens it, so a double click opens a photo too.
// - With the bottom bar open, a tap does as a click: it shows that photo's
//   details, and a second tap opens it.
//
// The selection holds photo ids, not grid positions, so it survives the
// grid changing around it (a filter, a stack opening). Pure functions here;
// App.svelte holds the state.

/** How a cell was chosen. */
export interface Choose {
  /** A touch (or pen) tap, rather than a mouse click. */
  touch: boolean;
  /** Ctrl or Cmd held: add or remove one photo. */
  toggle: boolean;
  /** Shift held: add the run from the anchor, or take out a selected photo. */
  range: boolean;
}

/** What choosing a cell does: open it, or select these. */
export type Chosen = { open: number } | { selected: Set<number>; anchor: number | null };

/**
 * Choose cell `i` of `ids` (the grid's photo ids, in order), given the
 * current selection and the anchor (the last cell chosen, where a Shift
 * run starts). `info`: the bottom bar is open.
 */
export function choose(
  ids: readonly number[],
  selected: ReadonlySet<number>,
  anchor: number | null,
  i: number,
  how: Choose,
  selecting = false,
  info = false,
): Chosen {
  const id = ids[i];
  // Select mode: a tap or a plain click selects or deselects (Shift still
  // adds a run). Empty afterwards means select mode is over.
  if (selecting && !how.range) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    return { selected: next, anchor: next.size ? i : null };
  }
  if (how.touch && !info) return { open: i };
  if (how.toggle) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    return { selected: next, anchor: i };
  }
  // Shift on a photo already selected takes it out. The anchor stays, so
  // the next Shift click still runs from it (none once nothing is left).
  if (how.range && selected.has(id)) {
    const next = new Set(selected);
    next.delete(id);
    return { selected: next, anchor: next.size ? anchor : null };
  }
  if (how.range && anchor !== null && anchor < ids.length) {
    const next = new Set(selected);
    const [a, b] = anchor < i ? [anchor, i] : [i, anchor];
    for (let k = a; k <= b; k++) next.add(ids[k]);
    // The anchor stays, so a second Shift click redraws from it.
    return { selected: next, anchor };
  }
  if (selected.size === 1 && selected.has(id)) return { open: i };
  return { selected: new Set([id]), anchor: i };
}

/** The selection, kept to the ids still in the grid. */
export function keepShown(selected: ReadonlySet<number>, ids: readonly number[]): Set<number> {
  const shown = new Set(ids);
  return new Set([...selected].filter((id) => shown.has(id)));
}

/**
 * Sweep (0.11.0): the cells from `a` to `b` of `ids`, either way round,
 * added to `base`. A drag across the grid selects this run as it moves,
 * and Shift with an arrow key grows one from where it started; a run in
 * the grid's order (by date), not a rectangle, like Shift-click.
 */
export function sweep(ids: readonly number[], base: ReadonlySet<number>, a: number, b: number): Set<number> {
  const next = new Set(base);
  const [lo, hi] = a < b ? [a, b] : [b, a];
  for (let k = Math.max(0, lo); k <= Math.min(hi, ids.length - 1); k++) next.add(ids[k]);
  return next;
}

/** What an Export key takes: the selection in select mode, or with several
 *  selected; else everything shown. One photo alone is only where the
 *  keyboard is, as a click or an arrow key leaves it, not a choice to
 *  export just that. */
export const exportsSelection = (count: number, selectMode: boolean): boolean => (selectMode ? count > 0 : count > 1);
