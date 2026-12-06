// photoRx 0.14.0: the contact sheet's layout, as the Export sheet shows it
// while you choose. The server lays out the PDF (`sheet.rs`); the sizes
// here are a copy of its constants, so the cell size shown is the one
// printed. Keep the two in step.

export type Paper = 'letter' | 'a4';
export type Unit = 'mm' | 'in';

export interface SheetLayout {
  paper: Paper;
  landscape: boolean;
  columns: number;
  rows: number;
  /** The margin, in `unit`. */
  margin: number;
  unit: Unit;
  names: boolean;
}

/** Points (1/72 inch) in one of each unit. */
export const POINTS: Record<Unit, number> = { in: 72, mm: 72 / 25.4 };

/** The page, portrait, in points (as `Paper::size`). */
const PAGE: Record<Paper, [number, number]> = { letter: [612, 792], a4: [595.28, 841.89] };
// As sheet.rs: between photos, the heading's room, a name's, the footer's.
const GAP = 8;
const HEADING_ROOM = 24;
const NAME_ROOM = 12;
const FOOTER_ROOM = 16;
/** The server refuses a photo smaller than this, in points. */
const SMALLEST = 24;

/** The most the server takes. */
export const MAX_COLUMNS = 12;
export const MAX_ROWS = 16;
/** Two inches. */
export const MAX_MARGIN_PT = 144;

export const DEFAULT_LAYOUT: SheetLayout = {
  paper: 'letter',
  landscape: false,
  columns: 4,
  rows: 5,
  margin: 0.5,
  unit: 'in',
  names: true,
};

/** The margin in points. */
export const marginPoints = (l: SheetLayout) => l.margin * POINTS[l.unit];

/**
 * The photo's box on the page, in points, or null when the layout leaves
 * no room for one. `heading` says whether a heading takes its line.
 */
export function photoBox(l: SheetLayout, heading: boolean): { w: number; h: number } | null {
  const [pw, ph] = PAGE[l.paper];
  const [w, h] = l.landscape ? [ph, pw] : [pw, ph];
  const m = marginPoints(l);
  const cellW = (w - 2 * m - (l.columns - 1) * GAP) / l.columns;
  const cellH = (h - 2 * m - (heading ? HEADING_ROOM : 0) - FOOTER_ROOM - (l.rows - 1) * GAP) / l.rows;
  const photoH = cellH - (l.names ? NAME_ROOM : 0);
  if (!(cellW >= SMALLEST && photoH >= SMALLEST)) return null;
  return { w: cellW, h: photoH };
}

/** A length in points, in `unit`, for reading: "1.85 in", "47 mm". */
export function length(points: number, unit: Unit): string {
  const v = points / POINTS[unit];
  return unit === 'in' ? `${v.toFixed(2)} in` : `${Math.round(v)} mm`;
}

/** A margin moved to the other unit, rounded to a step that unit uses. */
export function convertMargin(margin: number, from: Unit, to: Unit): number {
  if (from === to) return margin;
  const v = (margin * POINTS[from]) / POINTS[to];
  return to === 'in' ? Math.round(v * 20) / 20 : Math.round(v);
}

/** A remembered layout, each field checked; the defaults where it fails. */
export function readLayout(text: string | null): SheetLayout {
  let raw: Partial<SheetLayout> = {};
  try {
    raw = JSON.parse(text ?? '{}') ?? {};
  } catch {
    // A bad value: the defaults.
  }
  const d = DEFAULT_LAYOUT;
  const int = (v: unknown, max: number, dflt: number) =>
    Number.isInteger(v) && (v as number) >= 1 && (v as number) <= max ? (v as number) : dflt;
  const unit: Unit = raw.unit === 'mm' || raw.unit === 'in' ? raw.unit : d.unit;
  const margin =
    typeof raw.margin === 'number' && raw.margin >= 0 && raw.margin * POINTS[unit] <= MAX_MARGIN_PT
      ? raw.margin
      : convertMargin(d.margin, d.unit, unit);
  return {
    paper: raw.paper === 'a4' || raw.paper === 'letter' ? raw.paper : d.paper,
    landscape: typeof raw.landscape === 'boolean' ? raw.landscape : d.landscape,
    columns: int(raw.columns, MAX_COLUMNS, d.columns),
    rows: int(raw.rows, MAX_ROWS, d.rows),
    margin,
    unit,
    names: typeof raw.names === 'boolean' ? raw.names : d.names,
  };
}
