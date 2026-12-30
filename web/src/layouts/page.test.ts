import { describe, expect, it } from 'vitest';
import { arranged, boxFor, cutAlong, lands, middle, newPage, placedPhoto, pulledTo, resizedPage, slid, snap, turned, unstretched, whole, zoomed, type Page, type PhotoItem, type ShapeItem } from './page';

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
