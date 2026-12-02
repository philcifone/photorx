// The grid's thumbnail size (0.4.0; option B, Phil, 2026-12-01): pinch on
// a touch screen, a slider at the right end of the filter row on a
// desktop. Kept per device, since it depends on the screen.
//
// What is kept is a cell width in px, not a column count, so a window
// made wider gets more columns of the same size, and a phone turned on its
// side does too. Nothing kept means the usual rule (virtual.ts).

const KEY = 'photorx.cell';

/** The slider's range, in px of cell width. */
export const MIN_CELL = 80;
export const MAX_CELL = 360;
/** Where the slider sits before it is moved: the desktop rule's size. */
export const DEFAULT_CELL = 150;

function read(): number | null {
  try {
    const v = Number(localStorage.getItem(KEY));
    return v >= MIN_CELL / 2 && v <= MAX_CELL * 2 ? v : null;
  } catch {
    return null; // storage unavailable (private mode): the usual rule
  }
}

export const gridSize = $state<{ cell: number | null }>({ cell: read() });

/** Set the cell width (null: back to the usual rule), and remember it. */
export function setCell(px: number | null) {
  gridSize.cell = px;
  try {
    if (px === null) localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, String(Math.round(px)));
  } catch {
    /* not remembered; fine */
  }
}
