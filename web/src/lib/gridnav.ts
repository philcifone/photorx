// Moving the grid's highlight with the keyboard (keyboard culling, SPEC 7),
// as a pure function so it can be tested.

/**
 * Where the highlight goes for a key press, or null if the key does not
 * move it. `cursor` is the highlighted index, or null when nothing is
 * highlighted yet: then the first key lands on the first photo in view,
 * not at the top of a folder scrolled far down. Moves stop at the ends
 * rather than wrapping, and Up/Down keep the column.
 */
export function moveCursor(
  key: string,
  cursor: number | null,
  count: number,
  cols: number,
  firstVisible: number,
): number | null {
  if (count === 0) return null;
  const step: Record<string, number> = {
    ArrowLeft: -1,
    ArrowRight: 1,
    ArrowUp: -cols,
    ArrowDown: cols,
  };
  let next: number;
  if (key === 'Home') next = 0;
  else if (key === 'End') next = count - 1;
  else if (key in step) {
    if (cursor === null) return Math.min(Math.max(firstVisible, 0), count - 1);
    next = cursor + step[key];
    // Down from the last full row into a short last row: go to its end.
    if (key === 'ArrowDown' && next >= count && Math.floor(cursor / cols) < Math.floor((count - 1) / cols))
      next = count - 1;
  } else return null;
  return next >= 0 && next < count ? next : cursor;
}
