// The arithmetic behind the virtualized grid (components/Grid.svelte).

/** Columns for a grid `width` px wide: as many 150 px cells as fit (what
 *  CSS `repeat(auto-fill, minmax(150px, 1fr))` would give), and always 3
 *  on phones, where 150 px cells would leave only 2. */
export function columnsFor(width: number): number {
  if (width <= 0) return 1;
  if (width <= 480) return 3;
  return Math.max(1, Math.floor(width / 150));
}

/** Which rows to draw: those overlapping the view, plus `overscan` more
 *  each way so a quick scroll does not show blank rows. `top` is how far
 *  the view's top edge is below the grid's top (negative when the grid
 *  starts lower down the page). `end` is exclusive. */
export function visibleRows(
  top: number,
  height: number,
  rowHeight: number,
  rows: number,
  overscan: number,
): { start: number; end: number } {
  if (rows === 0 || rowHeight <= 0) return { start: 0, end: Math.min(rows, 1) };
  const start = Math.max(0, Math.floor(top / rowHeight) - overscan);
  const end = Math.min(rows, Math.ceil((top + Math.max(height, 0)) / rowHeight) + overscan);
  return { start: Math.min(start, end), end };
}
