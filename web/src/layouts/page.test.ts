import { describe, expect, it } from 'vitest';
import { arranged, beside, boxFor, croppedPage, cutAlong, drawnLine, fitted, lands, leastPart, longOf, middle, newPage, pageOf, placedPhoto, pulledTo, reined, resizedPage, same, scaleOf, sizedTo, sizesIn, slid, snap, turned, unstretched, whole, zoomed, type Page, type PhotoItem, type ShapeItem } from './page';

const S = { w: 500, h: 700 };
const photo = (more: Partial<PhotoItem> = {}): PhotoItem => ({ id: 'a', kind: 'photo', slot: 'p1', center: [0.5, 0.5], size: [0.3, 0.2], ...more });
const page = (...items: Page['items']): Page => ({ ...newPage(5, 7, 300), items });
const ratioOf = (it: PhotoItem) => it.size[0] / it.size[1];

describe('pulling a corner', () => {
  it.each([0, 30, 90, 200])('leaves the corner across where it is, turned by %i', (angle) => {
    const was = photo({ angle });
    const at = (it: PhotoItem) => { const b = boxFor(it, S); return turned([b.x, b.y], middle(b), angle); };
    const b = boxFor(was, S);
    const next = pulledTo(was, turned([b.x + b.w * 1.4, b.y + b.h * 1.4], middle(b), angle), S, false);
    at(next).forEach((v, i) => expect(v).toBeCloseTo(at(was)[i], 1));
    expect(ratioOf(next)).toBeCloseTo(1.5, 3);
    expect(next.size[0]).toBeCloseTo(0.42, 3);
  });
  it('crops without moving or scaling the photo', () => {
    const b = boxFor(photo(), S);
    const next = pulledTo(photo(), [b.x + b.w / 2, b.y + b.h], S, true);
    expect(whole(next)).toEqual([0, 0, 0.5, 1]);
    expect(boxFor(next, S).x).toBeCloseTo(b.x, 1);
    expect(boxFor(next, S).w).toBeCloseTo(b.w / 2, 1);
  });
});

describe('the photo in its frame', () => {
  it('slides no further than its edge, and the other way when flipped', () => {
    const it2 = photo({ crop: [0.25, 0.25, 0.5, 0.5] });
    expect(slid(it2, 21, 0, S).crop![0]).toBeCloseTo(0.2, 3);
    expect(slid({ ...it2, flip: true }, 21, 0, S).crop![0]).toBeCloseTo(0.3, 3);
    expect(slid(it2, 1e5, 0, S).crop![0]).toBe(0);
  });
  it('flipped top to bottom, slides and is cut the other way up and down', () => {
    const it = photo({ crop: [0, 0.2, 1, 0.5], flip_v: true });
    expect(slid(it, 0, 20, S).crop![1]).toBeGreaterThan(0.2);
    // Its frame made shorter from below: what goes is the top of the photo.
    const b = boxFor(it, S);
    const [, y, , h] = pulledTo(it, [b.x + b.w, b.y + b.h / 2], S, true).crop!;
    expect([y, h]).toEqual([expect.closeTo(0.45, 3), expect.closeTo(0.25, 3)]);
  });
  it('is made as large as it is told, in its shape and place', () => {
    const it = sizedTo(photo({ size: [0.2, 0.3] }), 0.6, S);
    expect(it.size).toEqual([0.4, 0.6]);
    expect(it.center).toEqual([0.5, 0.5]);
    // A loop too, its points about its middle.
    const loop = { id: 'l', kind: 'shape', shape: 'path', points: [[0.4, 0.4], [0.6, 0.4], [0.5, 0.6]], loop: true, fill: '#000000', line: 0.01 } as unknown as ShapeItem;
    const large = sizedTo(loop, longOf(loop, S) * 2, S);
    expect((large as unknown as { points: number[][] }).points).toEqual([[0.3, 0.3], [0.7, 0.3], [0.5, 0.7]]);
    expect(large.line).toBe(0.01);
  });
  it('zooms about its middle', () => {
    expect(zoomed(photo(), 2).crop).toEqual([0.25, 0.25, 0.5, 0.5]);
  });
  it('is never stretched: its frame follows a picture of another shape', () => {
    const next = unstretched(page(photo()), 'p1', 2 / 3).items[0] as PhotoItem;
    expect(ratioOf(next)).toBeCloseTo(2 / 3, 3);
    expect(next.size[0] * next.size[1]).toBeCloseTo(0.06, 4);
    const same = page(photo());
    expect(unstretched(same, 'p1', 1.5)).toBe(same);
    expect(unstretched(same, 'p2', 1)).toBe(same);
  });
});

it('a border is taken by its line, a filled shape anywhere', () => {
  const box: ShapeItem = { id: 'b', kind: 'shape', shape: 'rect', center: [0.5, 0.5], size: [0.5, 0.5], line: 0.01, line_color: '#000000' };
  expect(lands(box, [250, 350], S, 12)).toBe(false);
  expect(lands(box, [75, 350], S, 12)).toBe(true);
  expect(lands({ ...box, fill: '#ffffff' }, [250, 350], S, 12)).toBe(true);
});

it('a line round part of a photo cuts it there', () => {
  const b = boxFor(photo(), S);
  const round = Array.from({ length: 40 }, (_, i): [number, number] => [b.x + b.w / 2 + 40 * Math.cos(i / 6.4), b.y + b.h / 2 + 40 * Math.sin(i / 6.4)]);
  const xs = cutAlong(photo(), round, S)!.cut!.points.map((p) => p[0]);
  expect(Math.min(...xs)).toBeCloseTo(0.5 - 40 / b.w, 1);
  expect(Math.max(...xs)).toBeCloseTo(0.5 + 40 / b.w, 1);
});

it('another page size changes everything by one factor, in the middle', () => {
  const next = resizedPage(page(photo()), 10, 10);
  const it2 = next.items[0] as PhotoItem;
  expect(it2.center).toEqual([0.5, 0.5]);
  // 2.1 in wide on 5 x 7; the height decides: 10 / 7.
  expect(it2.size[0] * 10).toBeCloseTo((0.3 * 7 * 10) / 7, 3);
  expect(ratioOf(it2)).toBeCloseTo(1.5, 3);
});

it('puts every photo on at one size, whichever way up, none quite over another', () => {
  const p = [1.5, 1.5, 1 / 1.5, 1.5, 1.5].reduce((q, ratio) => ({ ...q, items: [...q.items, placedPhoto('p1', ratio, q)] }), page());
  const photos = p.items as PhotoItem[];
  expect(photos.map((i) => Math.max(...i.size) * 7)).toEqual(Array(5).fill(expect.closeTo(3, 4)));
  expect(ratioOf(photos[2])).toBeCloseTo(1 / 1.5, 3);
  expect(new Set(photos.map((i) => i.center.join())).size).toBe(5);
});

it('arranges photos whole, on the page and off each other, each press another way', () => {
  const p = [1, 2, 3, 4, 5].reduce((q) => ({ ...q, items: [...q.items, placedPhoto('p1', 1.5, q)] }), page());
  const ways = [0, 1, 2].map((n) => arranged(p, () => 1.5, n)!);
  for (const way of ways) {
    const boxes = way.items.map((i) => boxFor(i, S));
    boxes.forEach((b, i) => {
      expect(b.w / b.h).toBeCloseTo(1.5, 2);
      expect(b.x >= 0 && b.y >= 0 && b.x + b.w <= S.w && b.y + b.h <= S.h).toBe(true);
      for (const o of boxes.slice(i + 1)) expect(b.x + b.w <= o.x + 0.1 || o.x + o.w <= b.x + 0.1 || b.y + b.h <= o.y + 0.1 || o.y + o.h <= b.y + 0.1).toBe(true);
    });
  }
  expect(new Set(ways.map((w) => JSON.stringify(w.items))).size).toBe(3);
  expect(arranged(page(), () => 1.5, 0)).toBeNull();
});

it('settles on the nearest line within reach', () => {
  expect(snap([98, 150], [100, 155], 6)).toEqual([2, 100]);
  expect(snap([90], [100], 6)).toBeNull();
});

describe('a photo at its own size', () => {
  it('is a page of its pixels, at 100%', () => {
    const p = fitted('p1', { w: 6000, h: 4000 }, 300);
    expect([p.w, p.h]).toEqual([20, 13.333]);
    expect(scaleOf(p.items[0] as PhotoItem, p, { w: 6000, h: 4000 })).toBeCloseTo(1, 4);
    expect(scaleOf(photo({ size: [0.5, 0.25], crop: [0, 0, 0.5, 1] }), { ...p, w: 10, h: 5 }, { w: 6000, h: 4000 })).toBeCloseTo(0.5, 4);
  });
  it('fits what a page may be', () => {
    expect(fitted('p1', { w: 30000, h: 10000 }, 300).w).toBe(60);
    expect(fitted('p1', { w: 600, h: 200 }, 300).h).toBe(1);
  });
});

it('makes a page of an edit\'s canvas, everything where it was', () => {
  const p = pageOf(
    { border: [0.1, 0.1, 0.1, 0.3], color: '#f2ead6', item: [{ kind: 'photo' }, { kind: 'shape', shape: 'rect', center: [0.5, 0.5], size: [0.2, 0.1], fill: '#ff0000', fill_to: '#0000ff' }] },
    { w: 3000, h: 2000 },
    'p1',
  );
  expect([p.w, p.h, p.fill]).toEqual([12, 10.667, '#f2ead6']);
  const [on, rect] = p.items.map((i) => boxFor(i, { w: 3600, h: 3200 }));
  expect([on.x, on.y, on.w, on.h].map(Math.round)).toEqual([300, 300, 3000, 2000]);
  expect([rect.x, rect.y, rect.w, rect.h].map(Math.round)).toEqual([1500, 1150, 600, 300]);
  expect((p.items[1] as ShapeItem).fill).toEqual({ from: '#ff0000', to: '#0000ff' });
});

it('draws a line from end to end, and pulls its end alone', () => {
  const it2 = drawnLine([100, 100], [300, 200], S);
  const start = (i: ShapeItem) => { const b = boxFor(i, S); return turned([b.x, b.y + b.h / 2], middle(b), i.angle ?? 0); };
  expect(start(it2).map(Math.round)).toEqual([100, 100]);
  const next = pulledTo(it2, [100, 400], S, false);
  expect(start(next).map(Math.round)).toEqual([100, 100]);
  expect(next.angle).toBe(90);
  expect(boxFor(next, S).w).toBeCloseTo(300, 0);
});

describe('cropping the page', () => {
  const text = { id: 't', kind: 'text', color: '#000000', at: [0.5, 0.5], width: 0.2, size: 0.1 } as unknown as Page['items'][number];
  it('leaves all on it as large as it was, in inches, and where it was', () => {
    const was = page(photo(), text);
    const now = croppedPage(was, { x: 0.2, y: 0.5, w: 0.6, h: 0.5 });
    expect([now.w, now.h]).toEqual([3, 3.5]);
    const [a, b] = [boxFor(was.items[0], { w: 5, h: 7 }), boxFor(now.items[0], { w: 3, h: 3.5 })];
    expect(b.w).toBeCloseTo(a.w, 4);
    expect(b.x).toBeCloseTo(a.x - 1, 4);
    expect(b.y).toBeCloseTo(a.y - 3.5, 4);
    expect((now.items[1] as { size: number }).size * 3.5).toBeCloseTo(0.7, 4);
  });
  it('leaves an inch, and a quarter of the page, in the shape asked for', () => {
    const p = page();
    expect(leastPart({ x: 0, y: 0, w: 1, h: 0.5 }, p)).toEqual({ x: 0, y: 0, w: 1, h: 0.5 });
    const small = leastPart({ x: 0.95, y: 0.95, w: 0.05, h: 0.05 }, p);
    expect(small.w).toBeCloseTo(0.35, 6);
    expect(small.w).toBeCloseTo(small.h, 6);
    expect(small.x + small.w).toBeLessThanOrEqual(1);
  });
});

describe('sizes', () => {
  it('says the standard ones in their unit and finds them again', () => {
    expect(sizesIn(false).map((s) => s.name)).toContain('8.5 x 11');
    const a4 = sizesIn(true).find((s) => s.name === 'A4')!;
    expect(a4.w * 2.54).toBeCloseTo(21, 2);
    expect(same([a4.w, a4.h], [21 / 2.54, 29.7 / 2.54])).toBe(true);
    expect(same([5, 7], [13 / 2.54, 18 / 2.54])).toBe(false);
  });
});

describe('beside the page', () => {
  // 150 x 100 on a page of 500 x 700, on a stage with 26 more on every side.
  const view = { x: -26, y: -26, w: S.w + 52, h: S.h + 52 };
  const small = { size: [0.3, 0.2] as [number, number] };
  it('a thing can lie wholly off it, with enough in view to take hold of', () => {
    for (const center of [[4, 0.5], [-4, 0.5], [0.5, 4], [0.5, -4], [4, 4]] as [number, number][]) {
      const far = reined(photo({ center, ...small }), S, view);
      const b = boxFor(far, S);
      expect(beside(far, S)).toBe(true);
      const seen = [Math.min(b.x + b.w, view.x + view.w) - Math.max(b.x, view.x), Math.min(b.y + b.h, view.y + view.h) - Math.max(b.y, view.y)];
      expect(Math.min(...seen)).toBeCloseTo(24, 1);
    }
  });
  it('is left where it is while enough of it shows', () => {
    const over = photo({ center: [1.1, 0.5], ...small });
    expect(reined(over, S, view)).toBe(over);
    expect(beside(over, S)).toBe(false);
  });
  it('knows a turned one by its corners', () => {
    const it = photo({ center: [1.19, 0.5], ...small });
    expect(beside(it, S)).toBe(false);
    expect(beside({ ...it, center: [1.22, 0.5] }, S)).toBe(true);
    expect(beside({ ...it, center: [1.22, 0.5], angle: 30 }, S)).toBe(false);
  });
});
