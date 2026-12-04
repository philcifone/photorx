import { describe, expect, it } from 'vitest';
import { actualScale, clamp, fit, fitted, focusOf, pan, rect, viewFor, zoomAt } from './zoom';

const box = { w: 1000, h: 500 };
const wide = { w: 4000, h: 1000 }; // 4:1, fills the width
const tall = { w: 1000, h: 2000 }; // 1:2, fills the height

describe('fit', () => {
  it('fills one side and centers on the other', () => {
    expect(fit(box, wide)).toEqual({ x: 0, y: 125, w: 1000, h: 250 });
    expect(fit(box, tall)).toEqual({ x: 375, y: 0, w: 250, h: 500 });
  });
});

describe('actualScale', () => {
  it('is 100% in screen pixels', () => {
    // Fitted 1000 CSS px wide; 4000 photo px over 1000 px at 1x is 4.
    expect(actualScale(box, wide, wide, 1)).toBe(4);
    // On a 2x screen half as much zoom shows every pixel.
    expect(actualScale(box, wide, wide, 2)).toBe(2);
    // A smaller stand-in picture (the preview) has the same shape.
    expect(actualScale(box, { w: 2048, h: 512 }, wide, 1)).toBe(4);
  });
});

describe('zoomAt', () => {
  it('keeps the point under the cursor in place', () => {
    const v0 = fitted(box, tall);
    const at = { x: 500, y: 250 }; // the photo's middle
    const v = zoomAt(v0, 2, at, box, tall);
    const r = rect(v, box, tall);
    expect(r.w).toBe(500);
    // The middle of the photo is still at the middle of the box.
    expect(r.x + r.w / 2).toBe(500);
    expect(r.y + r.h / 2).toBe(250);
  });

  it('goes back to fitted at or below 1', () => {
    const v = zoomAt(fitted(box, wide), 3, { x: 900, y: 100 }, box, wide);
    expect(zoomAt(v, 0.8, { x: 0, y: 0 }, box, wide)).toEqual(fitted(box, wide));
  });
});

describe('clamp and pan', () => {
  it('never lets the photo leave an edge of the box', () => {
    const v = zoomAt(fitted(box, wide), 4, { x: 500, y: 250 }, box, wide);
    // 4000 x 1000 now: dragging far right stops with the left edge at 0.
    expect(pan(v, 99999, 0, box, wide).x).toBe(0);
    expect(pan(v, -99999, 0, box, wide).x).toBe(1000 - 4000);
    expect(pan(v, 0, 99999, box, wide).y).toBe(0);
    expect(pan(v, 0, -99999, box, wide).y).toBe(500 - 1000);
  });

  it('centers a side that is smaller than the box', () => {
    // At 1.5x the tall photo is 375 wide: centered across, free up and down.
    const v = clamp({ scale: 1.5, x: -50, y: -100 }, box, tall);
    expect(v.x).toBe((1000 - 375) / 2);
    expect(v.y).toBe(-100);
  });
});

describe('shared focus', () => {
  it('round-trips a view through its focus', () => {
    const v = zoomAt(fitted(box, wide), 3, { x: 700, y: 200 }, box, wide);
    const back = viewFor(focusOf(v, box, wide), box, wide);
    expect(back.scale).toBe(3);
    expect(back.x).toBeCloseTo(v.x);
    expect(back.y).toBeCloseTo(v.y);
  });

  it('puts the same spot at the middle, as far as the edges allow', () => {
    // 2000 x 500 at 2x: a quarter across is 500 px in, the box's middle.
    expect(rect(viewFor({ scale: 2, fx: 0.25, fy: 0.5 }, box, wide), box, wide).x).toBe(0);
    // A spot near the edge stops at the edge.
    expect(rect(viewFor({ scale: 2, fx: 0.01, fy: 0.5 }, box, wide), box, wide).x).toBe(0);
  });
});
