// A layout's page on the screen, as the server's layout.rs draws it.

import { UNITS, letters } from 'rx-ui/letters';
import { ellipseOutline, pathOutline, rectOutline } from 'rx-ui/maskdraw';
import type { Rect, Size } from 'rx-ui/paper';
import { boxFor, middle, whole, type Fill, type Item, type Page, type PhotoItem } from './page';

type Ctx = CanvasRenderingContext2D;
/** A photo's picture; undefined on its way, null when its file is gone. */
export type Picture = HTMLImageElement | null | undefined;

/** Letters as shapes the browser keeps, by their path. */
const paths = new Map<string, Path2D>();
function pathOf(d: string): Path2D {
  let p = paths.get(d);
  if (!p) {
    if (paths.size > 200) paths.clear();
    paths.set(d, (p = new Path2D(d)));
  }
  return p;
}

/** A fill for a box `s` in the middle of the drawing. */
function paint(ctx: Ctx, f: Fill, s: Size): string | CanvasGradient {
  if (typeof f === 'string') return f;
  const { turn = 0, len = 1, mid = 0.5 } = f;
  const a = (turn * Math.PI) / 180;
  const [dx, dy] = [-Math.sin(a), Math.cos(a)];
  const reach = s.w * Math.abs(dx) + s.h * Math.abs(dy);
  const at = (share: number) => (share - 0.5) * reach;
  // Not of no length: that draws nothing.
  const [p, q] = [at(mid - len / 2), at(mid + Math.max(len, 1e-4) / 2)];
  const g = ctx.createLinearGradient(dx * p, dy * p, dx * q, dy * q);
  g.addColorStop(0, f.from);
  g.addColorStop(1, f.to);
  return g;
}

/** A text's height in ems, once its letters are here. */
export const linesOf = (it: Item): number | undefined => (it.kind === 'text' ? letters.near(it)?.height : undefined);

function drawPhoto(ctx: Ctx, it: PhotoItem, b: Rect, pic: Picture) {
  const [x, y, w, h] = whole(it);
  const at = { x: -b.w / 2, y: -b.h / 2 };
  if (it.flip || it.flip_v) ctx.scale(it.flip ? -1 : 1, it.flip_v ? -1 : 1);
  if (it.cut) {
    // The whole photo, as it lies behind the frame.
    const all = { w: b.w / w, h: b.h / h };
    const line = pathOutline(it.cut.points, { x: at.x - x * all.w, y: at.y - y * all.h, ...all });
    ctx.beginPath();
    line.forEach(([px, py], i) => (i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)));
    ctx.clip();
  }
  if (!pic) {
    ctx.fillStyle = pic === null ? '#7a7a7a' : 'rgb(128 128 128 / 0.35)';
    ctx.fillRect(at.x, at.y, b.w, b.h);
    return;
  }
  const [nw, nh] = [pic.naturalWidth, pic.naturalHeight];
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(pic, x * nw, y * nh, w * nw, h * nh, at.x, at.y, b.w, b.h);
}

/** Where a thing that shows through is drawn first, to be laid on as one. */
let glass: HTMLCanvasElement | null = null;

function drawItem(ctx: Ctx, it: Item, s: Size, picture: (slot: string) => Picture) {
  const alpha = ctx.globalAlpha * (it.opacity ?? 1);
  // Its border lies over its inside: each let through alone, the inside would show in it.
  if (alpha < 1 && it.kind === 'shape' && it.fill && it.line) {
    glass ??= document.createElement('canvas');
    // Also clears it.
    [glass.width, glass.height] = [ctx.canvas.width, ctx.canvas.height];
    const on = glass.getContext('2d');
    if (!on) return;
    on.setTransform(ctx.getTransform());
    drawItem(on, { ...it, opacity: undefined }, s, picture);
    ctx.save();
    ctx.resetTransform();
    ctx.globalAlpha = alpha;
    ctx.drawImage(glass, 0, 0);
    ctx.restore();
    return;
  }
  const b = boxFor(it, s, linesOf(it));
  const [cx, cy] = middle(b);
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(cx, cy);
  if (it.angle) ctx.rotate((it.angle * Math.PI) / 180);
  if (it.kind === 'photo') drawPhoto(ctx, it, b, picture(it.slot));
  else if (it.kind === 'text') {
    const letter = letters.near(it);
    if (letter) {
      const k = (it.size * Math.max(s.w, s.h)) / UNITS;
      const path = new Path2D();
      path.addPath(pathOf(letter.path), new DOMMatrix([k, 0, 0, k, -b.w / 2 + letter.dx * UNITS * k, -b.h / 2]));
      ctx.fillStyle = paint(ctx, it.color, b);
      ctx.fill(path);
    }
  } else {
    // The page as it lies from this item's middle.
    const on = { x: -cx, y: -cy, w: s.w, h: s.h };
    const still = { ...it, angle: 0 };
    const line = still.shape === 'path' ? pathOutline(still.points, on) : still.shape === 'rect' ? rectOutline(still, on) : ellipseOutline(still, on);
    if (line.length > 1) {
      ctx.beginPath();
      line.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
      ctx.closePath();
      if (it.fill) {
        ctx.fillStyle = paint(ctx, it.fill, b);
        ctx.fill();
      }
      if (it.line && it.line_color) {
        const wide = it.line * Math.max(s.w, s.h);
        ctx.strokeStyle = paint(ctx, it.line_color, { w: b.w + wide, h: b.h + wide });
        ctx.lineWidth = wide;
        ctx.lineJoin = it.shape === 'rect' ? 'miter' : 'round';
        ctx.stroke();
      }
    }
  }
  ctx.restore();
}

/** What shows where a page is clear: the usual gray squares, as large at any zoom. */
let squares: HTMLCanvasElement | null = null;
function clear(ctx: Ctx): CanvasPattern | string {
  if (!squares) {
    squares = document.createElement('canvas');
    squares.width = squares.height = 16;
    const c = squares.getContext('2d');
    if (!c) return '#ffffff';
    c.fillStyle = '#ffffff';
    c.fillRect(0, 0, 16, 16);
    c.fillStyle = '#d4d4d4';
    c.fillRect(0, 0, 8, 8);
    c.fillRect(8, 8, 8, 8);
  }
  return ctx.createPattern(squares, 'repeat') ?? '#ffffff';
}

/** Draw faintly what lies beside the page, which is not on it in the end. */
export function drawBeside(ctx: Ctx, items: Item[], at: Rect, picture: (slot: string) => Picture): void {
  ctx.save();
  ctx.translate(at.x, at.y);
  ctx.globalAlpha = 0.4;
  for (const it of items) drawItem(ctx, it, at, picture);
  ctx.restore();
}

/** Draw the page at `at`. */
export function drawPage(ctx: Ctx, page: Page, at: Rect, picture: (slot: string) => Picture): void {
  ctx.save();
  ctx.translate(at.x, at.y);
  ctx.beginPath();
  ctx.rect(0, 0, at.w, at.h);
  ctx.clip();
  ctx.save();
  ctx.translate(at.w / 2, at.h / 2);
  ctx.fillStyle = page.fill ? paint(ctx, page.fill, at) : clear(ctx);
  ctx.fillRect(-at.w / 2, -at.h / 2, at.w, at.h);
  ctx.restore();
  for (const it of page.items) if (!it.off) drawItem(ctx, it, at, picture);
  ctx.restore();
}
