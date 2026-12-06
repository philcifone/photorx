// photoRx (0.13.0): guided upright's arithmetic on the page. Lines are kept
// in the photo's pixels, so they stay on their edges while the frame moves;
// they are drawn, and sent to the server, through the frame's matrix
// (photo pixel to result pixel, D-58).

export type Mat = number[][];
/** A line: x1, y1, x2, y2. */
export type Line = [number, number, number, number];

/** Where `m` takes (x, y), with the projective divide. */
export function apply(m: Mat, x: number, y: number): [number, number] {
  const w = m[2][0] * x + m[2][1] * y + m[2][2];
  return [(m[0][0] * x + m[0][1] * y + m[0][2]) / w, (m[1][0] * x + m[1][1] * y + m[1][2]) / w];
}

/** The inverse by the adjugate; null when there is none. */
export function invert(m: Mat): Mat | null {
  const c = (r0: number, r1: number, c0: number, c1: number) => m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
  const adj = [
    [c(1, 2, 1, 2), -c(0, 2, 1, 2), c(0, 1, 1, 2)],
    [-c(1, 2, 0, 2), c(0, 2, 0, 2), -c(0, 1, 0, 2)],
    [c(1, 2, 0, 1), -c(0, 2, 0, 1), c(0, 1, 0, 1)],
  ];
  const det = m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0];
  if (Math.abs(det) < 1e-12) return null;
  return adj.map((row) => row.map((v) => v / det));
}

/** A line through `m`. */
export function mapLine(m: Mat, l: Line): Line {
  const [x1, y1] = apply(m, l[0], l[1]);
  const [x2, y2] = apply(m, l[2], l[3]);
  return [x1, y1, x2, y2];
}

/** The most lines kept; a new one past it replaces the oldest. */
export const MAX_LINES = 4;
