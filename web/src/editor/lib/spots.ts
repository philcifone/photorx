// photoRx 0.13.0: the Retouch step's spots, as the page works with them.
// The step keeps them as text (rx-develop's `retouch.rs` reads the same
// format): `h 0.4123 0.5521 0.0210 0.4502 0.5521; c ...`, each Heal (h)
// or Clone (c), its centre as shares of the photo's width and height, its
// radius as a share of the long edge, its source's centre; then, when not
// the defaults, its feather (the soft edge, a share of the radius) and
// opacity, 0 to 1.
//
// A brush stroke is `b` and the same seven numbers, always all of them, then
// the rest of its points: `b x y r sx sy feather opacity x1 y1 x2 y2`. It
// only clones, every point of it from the same distance away.

export interface Spot {
  heal: boolean;
  x: number;
  y: number;
  r: number;
  sx: number;
  sy: number;
  feather: number;
  opacity: number;
  /** A brush stroke's points after the first, (x, y). None for a round spot. */
  path?: [number, number][];
}

/** The most points one stroke holds (as the engine, which counts the first). */
const MAX_POINTS = 512;

/** The largest radius, as a share of the long edge (as the engine). */
export const MAX_RADIUS = 0.25;
/** The smallest the page makes one. */
export const MIN_RADIUS = 0.002;
/** A new spot's radius, until one is sized. */
export const DEFAULT_RADIUS = 0.015;
/** The soft edge, as a share of the radius, unless set (as the engine). */
export const DEFAULT_FEATHER = 0.3;

const round = (v: number) => Math.round(v * 1e4) / 1e4;

/** The size slider's: a spot's width across, as a percent of the photo's long
 *  edge. Each step grows it by the same share, so dust gets as much of the
 *  slider as a large patch does. */
export const SIZE_STEPS = 1000;
const GROWTH = Math.log(MAX_RADIUS / MIN_RADIUS);
export const sizeToSlider = (r: number) =>
  Math.min(SIZE_STEPS, Math.max(0, (Math.log(r / MIN_RADIUS) / GROWTH) * SIZE_STEPS));
export const sizeFromSlider = (pos: number) => round(MIN_RADIUS * Math.exp((pos / SIZE_STEPS) * GROWTH));
export const sizeText = (r: number) => `${(r * 200).toFixed(r < 0.05 ? 1 : 0)}%`;

/** Read a step's text; spots that do not read are left out. */
export function readSpots(text: string | undefined): Spot[] {
  const out: Spot[] = [];
  for (const part of (text ?? '').split(';')) {
    const f = part.trim().split(/\s+/);
    if (f[0] === 'b') {
      const n = f.slice(1).map(Number);
      if (n.length < 9 || n.length % 2 === 0 || !n.every(Number.isFinite) || n[2] <= 0) continue;
      const [x, y, r, sx, sy, feather, opacity] = n;
      const path: [number, number][] = [];
      for (let i = 7; i < n.length; i += 2) path.push([n[i], n[i + 1]]);
      out.push({ heal: false, x, y, r, sx, sy, feather, opacity, path });
      continue;
    }
    if ((f.length !== 6 && f.length !== 8) || (f[0] !== 'h' && f[0] !== 'c')) continue;
    const [x, y, r, sx, sy, feather = DEFAULT_FEATHER, opacity = 1] = f.slice(1).map(Number);
    if (![x, y, r, sx, sy, feather, opacity].every(Number.isFinite) || r <= 0) continue;
    out.push({ heal: f[0] === 'h', x, y, r, sx, sy, feather, opacity });
  }
  return out;
}

/** Spots as the step's text, to four places. */
export function writeSpots(spots: Spot[]): string {
  const n = (v: number) => round(v).toFixed(4);
  return spots
    .map((s) => {
      const base = `${s.path ? 'b' : s.heal ? 'h' : 'c'} ${n(s.x)} ${n(s.y)} ${n(s.r)} ${n(s.sx)} ${n(s.sy)}`;
      if (s.path) {
        const points = s.path.map(([x, y]) => `${n(x)} ${n(y)}`).join(' ');
        return `${base} ${s.feather.toFixed(2)} ${s.opacity.toFixed(2)} ${points}`;
      }
      const plain = s.feather === DEFAULT_FEATHER && s.opacity === 1;
      return plain ? base : `${base} ${s.feather.toFixed(2)} ${s.opacity.toFixed(2)}`;
    })
    .join('; ');
}

/** A spot kept to the photo and the radius's range. */
export function tidy(s: Spot): Spot {
  const c = (v: number) => round(Math.min(1, Math.max(0, v)));
  const hundredth = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 100) / 100;
  return {
    heal: s.heal && !s.path,
    x: c(s.x),
    y: c(s.y),
    r: round(Math.min(MAX_RADIUS, Math.max(MIN_RADIUS, s.r))),
    sx: c(s.sx),
    sy: c(s.sy),
    feather: hundredth(s.feather ?? DEFAULT_FEATHER),
    opacity: hundredth(s.opacity ?? 1),
    ...(s.path ? { path: s.path.map(([x, y]): [number, number] => [round(x), round(y)]) } : {}),
  };
}

/** A spot or stroke moved by a share of the photo; its source stays. Its first
 *  point keeps to the photo, and a stroke keeps its shape. */
export function moved(s: Spot, dx: number, dy: number): Partial<Spot> {
  const x = round(Math.min(1, Math.max(0, s.x + dx)));
  const y = round(Math.min(1, Math.max(0, s.y + dy)));
  if (!s.path) return { x, y };
  return { x, y, path: s.path.map(([px, py]): [number, number] => [px + x - s.x, py + y - s.y]) };
}

type P = { x: number; y: number };

/** How far `p` is from the line `a` to `b`. */
function toLine(p: P, a: P, b: P): number {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const len = dx * dx + dy * dy;
  const t = len ? Math.min(1, Math.max(0, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len)) : 0;
  return Math.hypot(p.x - a.x - t * dx, p.y - a.y - t * dy);
}

/** The same line with fewer points, none further off it than `off`
 *  (Ramer-Douglas-Peucker), and never more than a stroke may hold. */
export function thin(points: P[], off: number): P[] {
  const keep = new Set([0, points.length - 1]);
  const todo: [number, number][] = [[0, points.length - 1]];
  while (todo.length) {
    const [a, b] = todo.pop()!;
    let far = off;
    let at = -1;
    for (let i = a + 1; i < b; i++) {
      const d = toLine(points[i], points[a], points[b]);
      if (d > far) [far, at] = [d, i];
    }
    if (at < 0) continue;
    keep.add(at);
    todo.push([a, at], [at, b]);
  }
  const out = points.filter((_, i) => keep.has(i));
  return out.length > MAX_POINTS ? thin(points, off * 2) : out;
}

/** What a press on the stage lands on. */
export type SpotHit = { index: number; part: 'spot' | 'source' | 'edge' } | null;

/**
 * Which spot part is under `p` (stage pixels), given where the whole photo
 * sits on the stage. The edge (sizing) wins within `slop` of the spot's
 * circle; then the spot, then its source; the newest spot first, as it is
 * drawn on top.
 */
export function hitSpot(
  spots: Spot[],
  p: { x: number; y: number },
  rect: { x: number; y: number; w: number; h: number },
  slop: number,
): SpotHit {
  const long = Math.max(rect.w, rect.h);
  for (let i = spots.length - 1; i >= 0; i--) {
    const s = spots[i];
    const r = s.r * long;
    if (s.path) {
      // A stroke: anywhere along it, a thin one within a finger's reach.
      const line = [[s.x, s.y], ...s.path].map(([x, y]) => ({ x: rect.x + x * rect.w, y: rect.y + y * rect.h }));
      const near = (q: P) => line.slice(1).some((b, k) => toLine(q, line[k], b) <= Math.max(r, slop));
      if (near(p)) return { index: i, part: 'spot' };
      if (near({ x: p.x - (s.sx - s.x) * rect.w, y: p.y - (s.sy - s.y) * rect.h })) return { index: i, part: 'source' };
      continue;
    }
    const d = Math.hypot(p.x - (rect.x + s.x * rect.w), p.y - (rect.y + s.y * rect.h));
    if (Math.abs(d - r) <= slop) return { index: i, part: 'edge' };
    if (d < r) return { index: i, part: 'spot' };
    const ds = Math.hypot(p.x - (rect.x + s.sx * rect.w), p.y - (rect.y + s.sy * rect.h));
    if (ds < Math.max(r, slop)) return { index: i, part: 'source' };
  }
  return null;
}
