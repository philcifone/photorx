// A layout's page (SPEC 16): what is on it, and what fingers do to it. The
// server's layout.rs draws the same.
//
// Places are shares of the page's width and height and lengths shares of its
// longer side, as on an edit's canvas, so words and shapes use the canvas's own
// code (rx-ui's paper.ts) with the page in the photo's place. Everything is
// turned about the middle of its own upright box.

import { DPI, boxOf, itemName, paperRect, perInch, type Paper, type Drawing, type Outline, type Rect, type Size, type Words } from 'rx-ui/paper';
import type { Text } from 'rx-ui/letters';
import { loopPath, type Pt } from 'rx-ui/shapes';

/** Whatever has a color: one, or two running into each other. */
export type Fill = string | Gradient;
export interface Gradient {
  from: string;
  to: string;
  /** Which way it runs, in degrees: 0 is down, 90 to the left. */
  turn?: number;
  /** How far the change takes, and where its middle is: shares of the way across. */
  len?: number;
  mid?: number;
}

interface Base {
  id: string;
  off?: boolean;
  /** Clockwise, in degrees. */
  angle?: number;
  /** 0 to 1; without it, 1. */
  opacity?: number;
}
export type PhotoItem = Base & {
  kind: 'photo';
  /** Which of the layout's photos. */
  slot: string;
  center: Pt;
  size: Pt;
  /** The part of the photo in the frame: x, y, w, h, shares of it. */
  crop?: [number, number, number, number];
  /** Mirrored left to right, and top to bottom. */
  flip?: boolean;
  flip_v?: boolean;
  /** Only what is inside this shows; its points are shares of the photo. */
  cut?: { shape: 'path'; points: number[][]; loop: true };
};
export type TextItem = Base & { kind: 'text'; color: Fill } & Text;
export type ShapeItem = Base & {
  kind: 'shape';
  fill?: Fill;
  line?: number;
  line_color?: Fill;
  /** A straight line: a rectangle as long as it is and as thin, held by its end. */
  rule?: true;
} & Outline;
export type Item = PhotoItem | TextItem | ShapeItem;

export interface Page {
  v: 1;
  /** In inches. */
  w: number;
  h: number;
  dpi: number;
  bleed?: boolean;
  /** Without one the page is clear: white in a PDF, a JPEG and on paper. */
  fill?: Fill;
  /** Photos taken off its strip, by slot: kept, so that Undo brings them back. */
  away?: string[];
  /** From the bottom up. */
  items: Item[];
}

const round = (v: number, n = 1e6) => Math.round(v * n) / n;

const SIZES: Pt[] = [
  [4, 6],
  [5, 7],
  [8, 8],
  [8, 10],
  [8.5, 11],
  [11, 14],
  [16, 20],
];
/** And in centimeters: what European labs and paper shops have. */
const METRIC: [number, number, string?][] = [
  [10, 15],
  [13, 18],
  [20, 20],
  [14.8, 21, 'A5'],
  [20, 30],
  [21, 29.7, 'A4'],
  [30, 40],
  [29.7, 42, 'A3'],
];
/** The standard sizes of a unit, upright, their sides in inches. */
export const sizesIn = (cm: boolean): { w: number; h: number; name: string }[] =>
  cm
    ? METRIC.map(([w, h, name]) => ({ w: round(w / 2.54, 1000), h: round(h / 2.54, 1000), name: name ?? `${w} x ${h}` }))
    : SIZES.map(([w, h]) => ({ w, h, name: `${w} x ${h}` }));
/** The same size, but for a rounding between the units. */
export const same = (a: readonly [number, number], b: readonly [number, number]): boolean => a.every((v, i) => Math.abs(v - b[i]) < 0.004);

export const newPage = (w: number, h: number, dpi: number): Page => ({ v: 1, w, h, dpi, fill: '#ffffff', items: [] });

export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
export const freshId = () => `i${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
export const whole = (it: PhotoItem) => it.crop ?? [0, 0, 1, 1];

/** An item as the canvas's code knows it: upright, in one color. */
const plain = (it: TextItem | ShapeItem) => ({ ...it, angle: 0 }) as unknown as Drawing | Words;

/** An item's upright box, in the pixels of a page `s`; `lines` is a text's height in ems. */
export function boxFor(it: Item, s: Size, lines?: number): Rect {
  if (it.kind !== 'photo') return boxOf(plain(it), s, lines);
  const long = Math.max(s.w, s.h);
  const [w, h] = [it.size[0] * long, it.size[1] * long];
  return { x: it.center[0] * s.w - w / 2, y: it.center[1] * s.h - h / 2, w, h };
}

export const middle = (b: Rect): Pt => [b.x + b.w / 2, b.y + b.h / 2];
/** `p` turned about `c`. */
export function turned(p: Pt, c: Pt, degrees: number): Pt {
  const a = (degrees * Math.PI) / 180;
  const [x, y] = [p[0] - c[0], p[1] - c[1]];
  return [c[0] + x * Math.cos(a) - y * Math.sin(a), c[1] + x * Math.sin(a) + y * Math.cos(a)];
}

/** The same item in another upright box. A text only gets wider. */
export function setBox<T extends Item>(it: T, b: Rect, s: Size): T {
  const long = Math.max(s.w, s.h);
  const center: Pt = [round((b.x + b.w / 2) / s.w), round((b.y + b.h / 2) / s.h)];
  if (it.kind === 'text') return { ...it, at: [round(b.x / s.w), round(b.y / s.h)], width: round(clamp(b.w / long, it.size, 8)) };
  if (it.kind === 'photo' || it.shape !== 'path') return { ...it, center, size: [round(b.w / long), round(b.h / long)] };
  const was = boxFor(it, s);
  const to = (v: number, i: number) => {
    const [n, o, w, now, len] = i % 2 ? [s.h, was.y, was.h, b.y, b.h] : [s.w, was.x, was.w, b.x, b.w];
    return round((now + ((v * n - o) * len) / Math.max(1e-6, w)) / n);
  };
  return { ...it, points: it.points.map((p) => p.map(to)) };
}

/** The upright box round a thing as it lies, turned or not: its middle and its sides. */
function around(it: Item, s: Size, lines?: number): { mid: Pt; w: number; h: number } {
  const b = boxFor(it, s, lines);
  const a = ((it.angle ?? 0) * Math.PI) / 180;
  const [c, n] = [Math.abs(Math.cos(a)), Math.abs(Math.sin(a))];
  return { mid: middle(b), w: b.w * c + b.h * n, h: b.w * n + b.h * c };
}
/** Whether it lies beside the page, none of it on it: it is kept there, and not printed. */
export function beside(it: Item, s: Size, lines?: number): boolean {
  const { mid, w, h } = around(it, s, lines);
  const out = (m: number, len: number, all: number) => m + len / 2 < 0.5 || m - len / 2 > all - 0.5;
  return out(mid[0], w, s.w) || out(mid[1], h, s.h);
}
/** At least this much of a thing stays in view, in pixels: less than the stage leaves
 *  free round a page (LayoutStage's PAD), so that all of it can lie beside the page. */
const LEAST = 24;
/** Moved back, if it must be, so that enough of it lies in `view`, the stage as the
 *  page's pixels, to take hold of. */
export function reined<T extends Item>(it: T, s: Size, view: Rect, lines?: number): T {
  const { mid, w, h } = around(it, s, lines);
  const by = (m: number, len: number, from: number, all: number) => {
    const keep = Math.min(len, all, LEAST);
    return clamp(m, from + keep - len / 2, from + all - keep + len / 2) - m;
  };
  const [dx, dy] = [by(mid[0], w, view.x, view.w), by(mid[1], h, view.y, view.h)];
  return dx || dy ? movedBy(it, dx, dy, s, lines) : it;
}

export function movedBy<T extends Item>(it: T, dx: number, dy: number, s: Size, lines?: number): T {
  const b = boxFor(it, s, lines);
  return setBox(it, { ...b, x: b.x + dx, y: b.y + dy }, s);
}

/**
 * Pulled by its lower right corner to `p`: the corner across stays where it is,
 * whatever the turn. A photo keeps its shape; in `crop` its frame changes and the
 * photo in it does not.
 */
export function pulledTo<T extends Item>(it: T, p: Pt, s: Size, crop: boolean, lines?: number): T {
  const b = boxFor(it, s, lines);
  const [c, a] = [middle(b), it.angle ?? 0];
  if (it.kind === 'shape' && it.rule) return ruled(it, turned([b.x, b.y + b.h / 2], c, a), p, s);
  const fixed = turned([b.x, b.y], c, a);
  const away = turned(p, fixed, -a);
  let [w, h] = [Math.max(8, away[0] - fixed[0]), Math.max(8, away[1] - fixed[1])];
  let next: T = it;
  if (it.kind === 'text') h = b.h;
  else if (it.kind === 'photo') {
    if (crop) {
      const [x, y, cw, ch] = whole(it);
      // The photo's own size here does not change, so the frame ends where it does.
      const [pw, ph] = [b.w / cw, b.h / ch];
      const left = it.flip ? x + cw : 1 - x;
      const down = it.flip_v ? y + ch : 1 - y;
      [w, h] = [Math.min(w, left * pw), Math.min(h, down * ph)];
      const [nw, nh] = [w / pw, h / ph];
      next = { ...it, crop: [round(it.flip ? x + cw - nw : x), round(it.flip_v ? y + ch - nh : y), round(nw), round(nh)] };
    } else {
      const k = Math.max(16 / Math.max(b.w, b.h), (w * b.w + h * b.h) / (b.w ** 2 + b.h ** 2));
      [w, h] = [b.w * k, b.h * k];
    }
  }
  const mid = turned([fixed[0] + w / 2, fixed[1] + h / 2], fixed, a);
  return setBox(next, { x: mid[0] - w / 2, y: mid[1] - h / 2, w, h }, s);
}

/** A line from `a` to `b`, level, upright or slanting by half where it nearly is. */
function ruled<T extends Item>(it: T, a: Pt, b: Pt, s: Size): T {
  const long = Math.max(s.w, s.h);
  const raw = (Math.atan2(b[1] - a[1], b[0] - a[0]) * 180) / Math.PI;
  const near = Math.round(raw / 45) * 45;
  const angle = Math.abs(raw - near) < 3 ? near : round(raw, 10);
  const length = Math.max(8, Math.hypot(b[0] - a[0], b[1] - a[1]));
  const end = turned([a[0] + length, a[1]], a, angle);
  const thick = (it as unknown as { size: Pt }).size[1];
  return { ...it, angle: angle || undefined, center: [round((a[0] + end[0]) / 2 / s.w), round((a[1] + end[1]) / 2 / s.h)], size: [round(length / long), thick] };
}
/** A line drawn on the page. */
export const drawnLine = (a: Pt, b: Pt, s: Size): ShapeItem =>
  ruled({ id: freshId(), kind: 'shape', shape: 'rect', rule: true, center: [0, 0], size: [0, 0.004], fill: '#161616' } as ShapeItem, a, b, s);

/** The photo slid in its frame by `dx`, `dy` pixels on the page. */
export function slid(it: PhotoItem, dx: number, dy: number, s: Size): PhotoItem {
  const b = boxFor(it, s);
  const [x, y, w, h] = whole(it);
  const [ux, uy] = turned([dx, dy], [0, 0], -(it.angle ?? 0));
  const to = (v: number, len: number) => round(clamp(v, 0, 1 - len));
  return { ...it, crop: [to(x - ((it.flip ? -ux : ux) * w) / b.w, w), to(y - ((it.flip_v ? -uy : uy) * h) / b.h, h), w, h] };
}

/**
 * The page with no photo of `slot` stretched, its picture being `ratio` wide for
 * its height: an edit may have turned or cropped it since. A frame that no longer
 * fits keeps its middle and its area. The same page when all do.
 */
export function unstretched(p: Page, slot: string, ratio: number): Page {
  let any = false;
  const items = p.items.map((it): Item => {
    if (it.kind !== 'photo' || it.slot !== slot) return it;
    const [, , cw, ch] = whole(it);
    const [is, should] = [it.size[0] / it.size[1], (ratio * cw) / ch];
    // A pixel's rounding is no other shape.
    if (Math.abs(is / should - 1) < 0.015) return it;
    any = true;
    const area = it.size[0] * it.size[1];
    return { ...it, size: [round(Math.sqrt(area * should)), round(Math.sqrt(area / should))] };
  });
  return any ? { ...p, items } : p;
}

/** How far a crop is zoomed in: 1 is as much of the photo as the frame can hold. */
export function zoomOf(it: PhotoItem): number {
  const [, , w, h] = whole(it);
  return 1 / Math.max(w, h);
}
export function zoomed(it: PhotoItem, z: number): PhotoItem {
  const [x, y, w, h] = whole(it);
  const k = Math.max(0.02, zoomOf(it) / Math.max(1, z));
  const [nw, nh] = [Math.min(1, w * k), Math.min(1, h * k)];
  return { ...it, crop: [round(clamp(x + (w - nw) / 2, 0, 1 - nw)), round(clamp(y + (h - nh) / 2, 0, 1 - nh)), round(nw), round(nh)] };
}

/** Its longer side, as a share of the page's, and the thing made so long about its
 *  middle, in its shape. A border keeps its width. */
export function longOf(it: Item, s: Size): number {
  const b = boxFor(it, s);
  return Math.max(b.w, b.h) / Math.max(s.w, s.h);
}
export function sizedTo<T extends PhotoItem | ShapeItem>(it: T, long: number, s: Size): T {
  const [b, k] = [boxFor(it, s), long / Math.max(1e-6, longOf(it, s))];
  const [x, y] = middle(b);
  return setBox(it, { x: x - (b.w * k) / 2, y: y - (b.h * k) / 2, w: b.w * k, h: b.h * k }, s);
}

/** Whether a tap at `p` lands on it: its whole box, or its edge alone when it is only a border. */
export function lands(it: Item, p: Pt, s: Size, slack: number, lines?: number): boolean {
  const b = boxFor(it, s, lines);
  const [x, y] = turned(p, middle(b), -(it.angle ?? 0));
  const within = (m: number) => x > b.x - m && x < b.x + b.w + m && y > b.y - m && y < b.y + b.h + m;
  if (it.kind === 'shape' && !it.fill) return within(slack) && !within(-slack);
  return within(it.kind === 'shape' && it.rule ? slack / 1.5 : slack / 3);
}

/** A line drawn round something on the page, as a cutout of the photo under it. */
export function cutAlong(it: PhotoItem, line: Pt[], s: Size): PhotoItem | null {
  const b = boxFor(it, s);
  const [x, y, w, h] = whole(it);
  const [pw, ph] = [b.w / w, b.h / h];
  const on = line.map((p): Pt => {
    const [u, v] = turned(p, middle(b), -(it.angle ?? 0));
    const [across, down] = [(u - b.x) / b.w, (v - b.y) / b.h];
    return [clamp(x + (it.flip ? 1 - across : across) * w, 0, 1) * pw, clamp(y + (it.flip_v ? 1 - down : down) * h, 0, 1) * ph];
  });
  const points = loopPath(on, pw, ph);
  return points && { ...it, cut: { shape: 'path', points, loop: true } };
}

/** A photo of this shape (width over height), near the middle of the page or at `at`. */
export function placedPhoto(slot: string, ratio: number, page: Page, at?: Pt): PhotoItem {
  // Every one the same size, whichever way up: its long side this much of the page's short one.
  const side = (0.6 * Math.min(page.w, page.h)) / Math.max(page.w, page.h);
  const many = page.items.filter((i) => i.kind === 'photo').length;
  // Each a little further on, so none hides the last.
  const off = [0, 1, 2, -1, -2][many % 5] * 0.05;
  return { id: freshId(), kind: 'photo', slot, center: at ?? [round(0.5 + off), round(0.5 + off)], size: [round(side * Math.min(1, ratio)), round(side / Math.max(1, ratio))] };
}

/** How large a photo is printed: 1 is one of its own pixels (`px`) to a dot. */
export const scaleOf = (it: PhotoItem, page: Page, px: Size): number => (it.size[0] * Math.max(page.w, page.h) * page.dpi) / (px.w * whole(it)[2]);

/** Above this a photo is said to be larger than its pixels: not for a rounding. */
export const OVER = 1.005;
export const percent = (scale: number): string => `${scale < 0.0995 ? (scale * 100).toFixed(1) : Math.round(scale * 100)}%`;

/** The least change that makes both sides ones a page may have. */
const allowed = (w: number, h: number) => (Math.max(w, h) > 60 ? 60 / Math.max(w, h) : Math.min(w, h) < 1 ? 1 / Math.min(w, h) : 1);

/** A page that is one photo of `px` pixels, one of them to a dot. */
export function fitted(slot: string, px: Size, dpi: number): Page {
  const k = allowed(px.w / dpi, px.h / dpi) / dpi;
  const long = Math.max(px.w, px.h);
  const photo: PhotoItem = { id: freshId(), kind: 'photo', slot, center: [0.5, 0.5], size: [round(px.w / long), round(px.h / long)] };
  return { ...newPage(round(px.w * k, 1000), round(px.h * k, 1000), dpi), items: [photo] };
}

/** An edit's canvas as a page: the photo of `px` pixels with its border, and what
 *  lies on it. The canvas measures by the photo, a page by itself. */
export function pageOf(paper: Paper, px: Size, slot: string): Page {
  const all = paperRect(paper.border, { x: 0, y: 0, ...px });
  const [photo, long] = [Math.max(px.w, px.h), Math.max(all.w, all.h)];
  const length = (v: number) => round((v * photo) / long);
  const place = (q: number[]) => q.map((v, i) => round(i % 2 ? (v * px.h - all.y) / all.h : (v * px.w - all.x) / all.w));
  const items = (paper.item ?? [{ kind: 'photo' as const }]).map((it): Item => {
    const id = freshId();
    if (it.kind === 'photo') return { id, kind: 'photo', slot, center: place([0.5, 0.5]) as Pt, size: [round(px.w / long), round(px.h / long)] };
    if (it.kind === 'text') return { ...it, id, at: place(it.at) as Pt, width: length(it.width), size: length(it.size) };
    const { fill, fill_to, turn, line, ...rest } = it;
    const paint = { ...(fill ? { fill: fill_to ? { from: fill, to: fill_to, ...(turn ? { turn } : {}) } : fill } : {}), ...(line ? { line: length(line) } : {}) };
    if (rest.shape === 'path') return { ...rest, ...paint, id, points: rest.points.map(place) };
    return { ...rest, ...paint, id, center: place(rest.center) as Pt, size: rest.size.map(length) as Pt };
  });
  const n = perInch(paper, px);
  const k = allowed(all.w / n, all.h / n) / n;
  return { ...newPage(round(all.w * k, 1000), round(all.h * k, 1000), clamp(Math.round(paper.dpi ?? DPI), 36, 1200)), fill: paper.color, items };
}

/** The page as a sheet `w` by `h`, all that is on it `k` times as large and moved by
 *  `ox`, `oy`, in inches. */
function relaid(p: Page, w: number, h: number, k: number, ox: number, oy: number): Page {
  const length = (v: number) => round((v * Math.max(p.w, p.h) * k) / Math.max(w, h));
  const x = (v: number) => round((v * p.w * k + ox) / w);
  const y = (v: number) => round((v * p.h * k + oy) / h);
  const place = (q: number[]) => q.map((v, i) => (i % 2 ? y(v) : x(v)));
  const items = p.items.map((it): Item => {
    if (it.kind === 'photo') return { ...it, center: place(it.center) as Pt, size: it.size.map(length) as Pt };
    if (it.kind === 'text') return { ...it, at: place(it.at) as Pt, width: length(it.width), size: length(it.size) };
    const line = it.line ? { line: length(it.line) } : {};
    if (it.shape === 'path') return { ...it, ...line, points: it.points.map(place) };
    return { ...it, ...line, center: place(it.center) as Pt, size: it.size.map(length) as Pt };
  });
  return { ...p, w, h, items };
}

/**
 * The page at another size: everything by one factor, in the middle. Nothing is
 * stretched or cut; what room is left over is background.
 */
export function resizedPage(p: Page, w: number, h: number): Page {
  const k = Math.min(w / p.w, h / p.h);
  return relaid(p, w, h, k, (w - p.w * k) / 2, (h - p.h * k) / 2);
}

/** The page cut to a part of it, in shares. All on it stays as large as it was, and
 *  what now lies past the edge is still there, to be moved back. */
export function croppedPage(p: Page, part: { x: number; y: number; w: number; h: number }): Page {
  const inches = (v: number) => clamp(round(v, 100), 1, 60);
  return relaid(p, inches(part.w * p.w), inches(part.h * p.h), 1, -part.x * p.w, -part.y * p.h);
}
/** The part made as large as a crop must leave: an inch each way, and a quarter of the
 *  page, past which the server takes what is on it for lost. Its shape stays while
 *  there is room. */
export function leastPart<T extends { x: number; y: number; w: number; h: number }>(part: T, p: Page): T {
  const least = Math.max(1, Math.max(p.w, p.h) / 4);
  const [lw, lh] = [Math.min(1, least / p.w), Math.min(1, least / p.h)];
  const k = Math.max(1, lw / part.w, lh / part.h);
  if (k === 1) return part;
  const [w, h] = [Math.min(1, part.w * k), Math.min(1, part.h * k)];
  return { ...part, x: clamp(part.x, 0, 1 - w), y: clamp(part.y, 0, 1 - h), w, h };
}

/** Ways to set out `n` photos, as how many go in each row: rows of one to three, or more for many. */
function rowsOf(n: number): number[][] {
  if (n > 9) {
    return [3, 4, 5].map((c) => Array.from({ length: Math.ceil(n / c) }, (_, i) => Math.min(c, n - i * c)));
  }
  const all: number[][] = [];
  const go = (left: number, rows: number[]) => {
    if (!left) return void all.push(rows);
    for (let c = 1; c <= Math.min(3, left); c++) go(left - c, [...rows, c]);
  };
  go(n, []);
  return all;
}

/**
 * The page with its photos in even rows, whole and as large as they go; `turn`
 * takes the next way. Words and shapes stay; words low on the page keep their room.
 * `ratioOf` is a photo's own shape. Cutouts stay where they were put.
 */
export function arranged(p: Page, ratioOf: (slot: string) => number, turn: number): Page | null {
  const photos = p.items.filter((i): i is PhotoItem => i.kind === 'photo' && !i.cut && !i.off);
  if (!photos.length) return null;
  const [margin, gap] = [0.06 * Math.min(p.w, p.h), 0.02 * Math.min(p.w, p.h)];
  const low = p.items.flatMap((i) => (i.kind === 'text' && !i.off && i.at[1] > 0.45 ? [i.at[1] * p.h] : []));
  const area = { w: p.w - 2 * margin, h: (low.length ? Math.min(...low) - gap : p.h - margin) - margin };
  const ways = rowsOf(photos.length).map((rows) => {
    let at = 0;
    const lines = rows.map((n) => {
      const list = photos.slice(at, (at += n));
      const sum = list.reduce((t, i) => t + ratioOf(i.slot), 0);
      return { list, sum, h: (area.w - gap * (n - 1)) / sum };
    });
    const gaps = gap * (rows.length - 1);
    const k = Math.min(1, (area.h - gaps) / lines.reduce((t, l) => t + l.h, 0));
    const used = lines.reduce((t, l) => t + l.h * l.sum * l.h * k * k, 0) / (area.w * area.h);
    // Even sizes look calmer than the last bit of paper.
    const sizes = lines.map((l) => l.h);
    return { lines, k, gaps, score: used - 0.12 * Math.log(Math.max(...sizes) / Math.min(...sizes)) };
  });
  ways.sort((a, b) => b.score - a.score);
  const way = ways[turn % Math.min(6, ways.length)];
  const long = Math.max(p.w, p.h);
  const put = new Map<string, PhotoItem>();
  let y = margin + (area.h - way.gaps - way.lines.reduce((t, l) => t + l.h * way.k, 0)) / 2;
  for (const line of way.lines) {
    const h = line.h * way.k;
    let x = margin + (area.w - gap * (line.list.length - 1) - line.sum * h) / 2;
    for (const it of line.list) {
      const w = ratioOf(it.slot) * h;
      const { crop: _c, angle: _a, ...rest } = it;
      put.set(it.id, { ...rest, center: [round((x + w / 2) / p.w), round((y + h / 2) / p.h)], size: [round(w / long), round(h / long)] });
      x += w + gap;
    }
    y += h + gap;
  }
  return { ...p, items: p.items.map((i) => put.get(i.id) ?? i) };
}

/** What the list calls it. */
export const nameOf = (it: TextItem | ShapeItem): string => (it.kind === 'shape' && it.rule ? 'Line' : it.kind === 'shape' && !it.fill && it.shape === 'rect' ? 'Border' : itemName(plain(it)));

/** The nearest line for a box to settle on, and how far it is: `[by, line]`. */
export function snap(edges: number[], lines: number[], within: number): [number, number] | null {
  let best: [number, number] | null = null;
  for (const e of edges)
    for (const l of lines) {
      const by = l - e;
      if (Math.abs(by) < within && (!best || Math.abs(by) < Math.abs(best[0]))) best = [by, l];
    }
  return best;
}
