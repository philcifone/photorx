// The arithmetic behind the virtualized grid (components/Grid.svelte).

/** Columns for a grid `width` px wide. With no chosen `cell` size: as
 *  many 150 px cells as fit (what CSS `repeat(auto-fill, minmax(150px,
 *  1fr))` would give), and always 3 on phones, where 150 px cells would
 *  leave only 2. With one (gridsize.svelte.ts): the nearest count to
 *  cells of that width; the cells then stretch to fill the row. */
export function columnsFor(width: number, cell: number | null = null): number {
  if (width <= 0) return 1;
  if (cell !== null) return Math.max(1, Math.round(width / cell));
  if (width <= 480) return 3;
  return Math.max(1, Math.floor(width / 150));
}

/** The columns a pinch may choose between: 2 to 6 on a phone, and on a
 *  wider screen from 1 to as many as the smallest cells allow. */
export function pinchRange(width: number, minCell: number): [number, number] {
  if (width <= 480) return [2, 6];
  return [1, Math.max(2, Math.floor(width / minCell))];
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
