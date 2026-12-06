// Tone curves for the `curves` adjustment: the text form the core reads
// (`IN:OUT/IN:OUT/...`, 0 to 255, inputs rising) and the same monotone
// cubic the core draws through the points (Fritsch-Carlson), so the editor
// shows the curve the export will use. Drawing only: the server's table is
// what counts, so this needs no bit-exactness.

export type CurvePoint = [number, number];

/** The most points the core accepts. */
export const MAX_POINTS = 16;

/** Read `0:0/128:150/255:255`; null if it is not a valid curve. */
export function parseCurve(text: string): CurvePoint[] | null {
  const pts: CurvePoint[] = [];
  for (const part of text.split('/')) {
    const m = /^\s*(\d{1,3})\s*:\s*(\d{1,3})\s*$/.exec(part);
    if (!m) return null;
    const p: CurvePoint = [Number(m[1]), Number(m[2])];
    if (p[0] > 255 || p[1] > 255) return null;
    if (pts.length && p[0] <= pts[pts.length - 1][0]) return null;
    pts.push(p);
  }
  return pts.length >= 2 && pts.length <= MAX_POINTS ? pts : null;
}

export function formatCurve(pts: CurvePoint[]): string {
  return pts.map(([x, y]) => `${Math.round(x)}:${Math.round(y)}`).join('/');
}

/** Fritsch-Carlson tangents, as in the core's curves.rs. */
function tangents(p: CurvePoint[]): number[] {
  const n = p.length;
  const d = p.slice(1).map((q, k) => (q[1] - p[k][1]) / (q[0] - p[k][0]));
  const m = new Array<number>(n).fill(0);
  m[0] = d[0];
  m[n - 1] = d[n - 2];
  for (let k = 1; k < n - 1; k++) m[k] = d[k - 1] * d[k] > 0 ? (d[k - 1] + d[k]) / 2 : 0;
  for (let k = 0; k < n - 1; k++) {
    if (d[k] === 0) {
      m[k] = m[k + 1] = 0;
      continue;
    }
    const a = m[k] / d[k];
    const b = m[k + 1] / d[k];
    const s = a * a + b * b;
    if (s > 9) {
      const t = 3 / Math.sqrt(s);
      m[k] = t * a * d[k];
      m[k + 1] = t * b * d[k];
    }
  }
  return m;
}

/** A function giving the curve's output (0..255) at an input (0..255). */
export function curveFn(p: CurvePoint[]): (x: number) => number {
  const m = tangents(p);
  const n = p.length;
  return (x) => {
    if (x <= p[0][0]) return p[0][1];
    if (x >= p[n - 1][0]) return p[n - 1][1];
    let k = 0;
    while (x >= p[k + 1][0]) k++;
    const [x0, y0] = p[k];
    const [x1, y1] = p[k + 1];
    const h = x1 - x0;
    const t = (x - x0) / h;
    const t2 = t * t;
    const t3 = t2 * t;
    return (
      (2 * t3 - 3 * t2 + 1) * y0 + (t3 - 2 * t2 + t) * h * m[k] + (-2 * t3 + 3 * t2) * y1 + (t3 - t2) * h * m[k + 1]
    );
  };
}

// The `eq` curve (0.5.0) uses the same text and editor, read another way:
// across is the size of detail, from 4096 px at 0 to half a pixel at 255 on
// a log scale; up is gain, 128 no change, 3/16 dB per step (as eq.rs).

/** The size of detail, in pixels, at a place across an `eq` curve. */
export const eqSize = (x: number) => 2 ** (12 - (13 * x) / 255);

/** The gain in dB at a height on an `eq` curve. */
export const eqDb = (y: number) => (y - 128) * 0.1875;

/** A size for reading: whole pixels from 10 up, one decimal below. */
export const formatSize = (px: number) => (px >= 10 ? Math.round(px).toLocaleString('en-US') : px.toFixed(1));

/** A gain for reading, signed: +4.5, 0.0, -12.0. */
export const formatDb = (db: number) => `${db > 0 ? '+' : ''}${db.toFixed(1)}`;

const clamp255 = (v: number) => Math.min(255, Math.max(0, v));

/**
 * The curve with a point added for a tap at `p`. A tap within `snap` of
 * the line adds the point on it, leaving the shape as it was, ready to
 * drag; a tap anywhere else adds it where it landed, bending the curve to
 * it. Null when there is no room: the most points already, or that input
 * has one. `index` is where the new point sits. `draw` is how the line
 * runs (a hue curve's wraps).
 */
export function withPoint(
  pts: CurvePoint[],
  p: CurvePoint,
  snap = 14,
  draw: (pts: CurvePoint[]) => (x: number) => number = curveFn,
): { pts: CurvePoint[]; index: number } | null {
  // The nearest spot on the line, over the inputs within reach. Measuring
  // straight down alone would miss a tap just beside a steep stretch.
  const f = draw(pts);
  let best: CurvePoint = p;
  let dist = snap * snap;
  for (let x = Math.ceil(clamp255(p[0] - snap)); x <= Math.floor(clamp255(p[0] + snap)); x++) {
    const d = (x - p[0]) ** 2 + (f(x) - p[1]) ** 2;
    if (d < dist) {
      dist = d;
      best = [x, f(x)];
    }
  }
  const x = Math.round(clamp255(best[0]));
  const y = Math.round(clamp255(best[1]));
  if (pts.length >= MAX_POINTS || pts.some(([px]) => px === x)) return null;
  const next = [...pts, [x, y] as CurvePoint].sort((a, b) => a[0] - b[0]);
  return { pts: next, index: next.findIndex(([px]) => px === x) };
}

/** The curve without the points at `idxs`; null if fewer than two would be left. */
export function withoutPoints(pts: CurvePoint[], idxs: number[]): CurvePoint[] | null {
  const gone = new Set(idxs);
  const left = pts.filter((_, i) => !gone.has(i));
  return left.length >= 2 ? left : null;
}

// Hue curves (photoRx D-67) use the same text again, read round the hue
// circle: across, 0 to 255 is once round OKLCh's hues (0 degrees, a
// pinkish red, at both ends); up, 128 is no change. The ends are the same
// color, so the curve wraps, with Steffen's tangents as rx-develop's
// hue.rs draws it.

/** Which of the Hue curves step's curves: three round the hue circle, and
 *  the Neutrals tab's two along the brightness, which tint only grays. */
export type HueCurve = 'hue' | 'saturation' | 'brightness' | 'temperature' | 'tint' | 'zones' | 'detail';

/** Zone EQ (D-67): the stops across its curve, from its left end to white,
 *  and the most a zone moves (as rx-develop's `zones.rs`). */
export const ZONE_STOPS = 8;
export const ZONE_SPAN = 2;

/** How far under white a place across Zone EQ's curve is, in stops. */
export const zoneUnder = (x: number) => (1 - x / 255) * ZONE_STOPS;

/** The gray of a place across Zone EQ's curve, moved by `stops`, as CSS:
 *  the light 2^-under, through sRGB's curve. */
export function zoneGray(x: number, stops = 0): string {
  const lin = Math.min(1, 2 ** (stops - zoneUnder(x)));
  const v = lin <= 0.0031308 ? lin * 12.92 : 1.055 * lin ** (1 / 2.4) - 0.055;
  const c = Math.round(v * 255);
  return `rgb(${c} ${c} ${c})`;
}

/** Detail EQ (D-67): the finest size across its curve, as a share of the
 *  picture's long side, and how many doublings to the largest (as
 *  rx-develop's `local.rs`). */
export const DETAIL_FINEST = 0.0008;
export const DETAIL_DOUBLINGS = 7;

/** The size of detail at a place across Detail EQ's curve, as a share of
 *  the long side: the largest at 0, the finest at 255. */
export const detailShare = (x: number) => DETAIL_FINEST * 2 ** ((1 - x / 255) * DETAIL_DOUBLINGS);

/** A Detail EQ curve's height as a change in that size's contrast, in
 *  percent: up to +300 at the top, -100 (gone) at the bottom. */
export const detailChange = (y: number) => (y >= 128 ? ((y - 128) / 127) * 300 : ((y - 128) / 128) * 100);

/** A Zone EQ curve's height as stops, as the server reads it. */
export const zoneStops = (y: number) => Math.max(-ZONE_SPAN, Math.min(ZONE_SPAN, ((y - 128) / 127) * ZONE_SPAN));

/** The Neutrals curves' directions in OKLab's a and b, and how far the top
 *  of the box goes (as hue.rs): warm is amber (65 degrees round OKLCh),
 *  cool the blue opposite; magenta is 330 degrees, green opposite. */
const WARM: [number, number] = [Math.cos((65 * Math.PI) / 180), Math.sin((65 * Math.PI) / 180)];
const MAGENTA: [number, number] = [Math.cos((330 * Math.PI) / 180), Math.sin((330 * Math.PI) / 180)];
const TINT_SPAN = 0.06;

/** The hue in degrees at a place across a hue curve. */
export const hueDegrees = (x: number) => (x * 360) / 255;

/** A hue curve's change at a height, as people read it: degrees turned,
 *  or percent more or less (as hue.rs: 60 degrees, twice the color, half
 *  the light again at the top). */
export function hueChange(curve: HueCurve, y: number): string {
  const d = (y - 128) / 128;
  const signed = (v: number, unit: string) => `${v > 0 ? '+' : ''}${v}${unit}`;
  if (curve === 'temperature' || curve === 'tint') {
    const v = Math.round(Math.abs(d) * 100);
    if (v === 0) return 'No change';
    const [up, down] = curve === 'temperature' ? ['Warmer', 'Cooler'] : ['Magenta', 'Green'];
    return `${d > 0 ? up : down} ${v}%`;
  }
  if (curve === 'detail') {
    const c = Math.round(detailChange(y));
    if (c === 0) return 'No change';
    return c <= -100 ? 'Smoothed away' : `${c > 0 ? '+' : '−'}${Math.abs(c)}%`;
  }
  if (curve === 'zones') {
    const s = Math.round(zoneStops(y) * 10) / 10;
    return s === 0 ? 'No change' : `${s > 0 ? '+' : '−'}${Math.abs(s).toFixed(1)} stops`;
  }
  if (curve === 'hue') return signed(Math.round(d * 60), '°');
  return signed(Math.round(d * (curve === 'saturation' ? 100 : 50)), '%');
}

/** A swatch for a place across a hue curve: that hue, as CSS. */
export const hueSwatch = (x: number, lightness = 0.72, chroma = 0.13) =>
  `oklch(${lightness} ${chroma} ${hueDegrees(x).toFixed(1)})`;

/** A swatch for a point on a Neutrals curve: the gray at that brightness,
 *  tinted as the curve's height tints it. */
export function neutralSwatch(curve: 'temperature' | 'tint', x: number, y: number): string {
  const d = ((y - 128) / 128) * TINT_SPAN;
  const [a, b] = curve === 'temperature' ? WARM : MAGENTA;
  return `oklab(${(x / 255).toFixed(3)} ${(a * d).toFixed(4)} ${(b * d).toFixed(4)})`;
}

/** A function giving a hue curve's height at any place across (it wraps). */
export function periodicFn(points: CurvePoint[]): (x: number) => number {
  // A point at 255 is the one at 0, unless 0 has one already.
  const zero = points.some(([x]) => x === 0);
  const p = points
    .filter(([x]) => !(x === 255 && zero))
    .map(([x, y]): CurvePoint => [x === 255 ? 0 : x, y])
    .sort((a, b) => a[0] - b[0]);
  const n = p.length;
  if (n === 0) return () => 128;
  if (n === 1) return () => p[0][1];
  const wrap = (v: number) => ((v % 255) + 255) % 255;
  const m = p.map(([x, y], i) => {
    const [px, py] = p[(i + n - 1) % n];
    const [nx, ny] = p[(i + 1) % n];
    const hp = wrap(x - px) || 255;
    const hn = wrap(nx - x) || 255;
    const dp = (y - py) / hp;
    const dn = (ny - y) / hn;
    if (dp * dn <= 0) return 0;
    const mid = (dp * hn + dn * hp) / (hp + hn);
    return 2 * Math.sign(dp) * Math.min(Math.abs(dp), Math.abs(dn), 0.5 * Math.abs(mid));
  });
  return (x0) => {
    let x = wrap(x0);
    if (x < p[0][0]) x += 255;
    let k = n - 1;
    while (k > 0 && p[k][0] > x) k--;
    const [xa, ya] = p[k];
    const [xb, yb] = k + 1 < n ? p[k + 1] : [p[0][0] + 255, p[0][1]];
    const ma = m[k];
    const mb = k + 1 < n ? m[k + 1] : m[0];
    const h = xb - xa;
    const t = (x - xa) / h;
    const t2 = t * t;
    const t3 = t2 * t;
    return (2 * t3 - 3 * t2 + 1) * ya + (t3 - 2 * t2 + t) * h * ma + (-2 * t3 + 3 * t2) * yb + (t3 - t2) * h * mb;
  };
}

/**
 * A hue curve with a point for a color picked on the photo, at `x` across
 * (D-67): placed on the line as it runs, so nothing changes until it is
 * dragged. Left as it was when a point already sits within 3 of `x`
 * (round the circle for a hue curve), or when there is no room. Null if
 * the text is not a curve.
 */
export function curveWithPick(text: string, x: number, round: boolean): string | null {
  const pts = parseCurve(text);
  if (!pts) return null;
  const apart = (a: number, b: number) => (round ? Math.min(Math.abs(a - b), 255 - Math.abs(a - b)) : Math.abs(a - b));
  if (pts.some(([px]) => apart(px, x) <= 3)) return text;
  const draw = round ? periodicFn : curveFn;
  const r = withPoint(pts, [x, draw(pts)(x)], 0, draw);
  return r ? formatCurve(r.pts) : text;
}
