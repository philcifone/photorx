import { describe, expect, it } from 'vitest';
import { DEFAULT_RADIUS, MAX_RADIUS, MIN_RADIUS, SIZE_STEPS, hitSpot, moved, readSpots, sizeFromSlider, sizeText, sizeToSlider, thin, tidy, writeSpots } from './spots';

describe('spots', () => {
  it('read and write back as the engine does', () => {
    const text = 'h 0.4123 0.5521 0.0210 0.4502 0.5521; c 0.1000 0.2000 0.0100 0.1500 0.2000';
    const spots = readSpots(text);
    expect(spots).toHaveLength(2);
    expect(spots[0].heal).toBe(true);
    expect(spots[1].heal).toBe(false);
    expect(writeSpots(spots)).toBe(text);
    expect(readSpots('')).toEqual([]);
    expect(readSpots(undefined)).toEqual([]);
    // A spot that does not read is left out; the rest stay.
    expect(readSpots('x 1 2 3 4 5; c 0.1 0.1 0.01 0.2 0.2')).toHaveLength(1);
    // Feather and opacity: written only when not the defaults.
    const soft = 'h 0.5000 0.5000 0.0200 0.6000 0.5000 0.60 0.50';
    const s = readSpots(soft)[0];
    expect([s.feather, s.opacity]).toEqual([0.6, 0.5]);
    expect(writeSpots([s])).toBe(soft);
    expect(spots[0].feather).toBe(0.3);
  });

  it('are kept to the photo and the radius range', () => {
    const t = tidy({ heal: true, x: -0.2, y: 1.4, r: 3, sx: 0.5, sy: 0.5, feather: 0.3, opacity: 1 });
    expect([t.x, t.y, t.r]).toEqual([0, 1, MAX_RADIUS]);
  });

  it('are hit by edge, then spot, then source, newest first', () => {
    const rect = { x: 0, y: 0, w: 1000, h: 500 };
    const spots = [{ heal: true, x: 0.5, y: 0.5, r: 0.02, sx: 0.6, sy: 0.5, feather: 0.3, opacity: 1 }];
    // Radius 20 px at (500, 250); source at (600, 250).
    expect(hitSpot(spots, { x: 500, y: 250 }, rect, 6)).toEqual({ index: 0, part: 'spot' });
    expect(hitSpot(spots, { x: 520, y: 250 }, rect, 6)).toEqual({ index: 0, part: 'edge' });
    expect(hitSpot(spots, { x: 600, y: 255 }, rect, 6)).toEqual({ index: 0, part: 'source' });
    expect(hitSpot(spots, { x: 300, y: 100 }, rect, 6)).toBeNull();
  });
});

describe('the size slider', () => {
  it('runs from the smallest spot to the largest, and back to the same place', () => {
    expect(sizeFromSlider(0)).toBe(MIN_RADIUS);
    expect(sizeFromSlider(SIZE_STEPS)).toBe(MAX_RADIUS);
    for (const r of [MIN_RADIUS, 0.004, DEFAULT_RADIUS, 0.1, MAX_RADIUS]) {
      expect(sizeFromSlider(sizeToSlider(r))).toBeCloseTo(r, 4);
    }
  });
  it('says the width across', () => {
    expect(sizeText(DEFAULT_RADIUS)).toBe('3.0%');
    expect(sizeText(MAX_RADIUS)).toBe('50%');
  });
});

describe('brush strokes', () => {
  // The same text as the engine's test.
  const text =
    'h 0.4123 0.5521 0.0210 0.4502 0.5521; b 0.1000 0.2000 0.0040 0.1000 0.2300 0.30 1.00 0.5000 0.2500 0.9000 0.2100';
  it('read and write back among spots, which stay as they were', () => {
    const spots = readSpots(text);
    expect(spots[0].path).toBeUndefined();
    expect(spots[1].path).toEqual([[0.5, 0.25], [0.9, 0.21]]);
    expect(writeSpots(spots.map(tidy))).toBe(text);
  });
  it('move whole, and stop with their first point at the edge', () => {
    const s = readSpots(text)[1];
    const m = moved(s, -0.3, 0.1);
    expect([m.x, m.y]).toEqual([0, 0.3]);
    expect(m.path![0][0]).toBeCloseTo(0.4);
    expect(m.path![0][1]).toBeCloseTo(0.35);
  });
  it('are picked anywhere along them, or along their source', () => {
    const rect = { x: 0, y: 0, w: 1000, h: 1000 };
    const s = readSpots(text).slice(1);
    expect(hitSpot(s, { x: 300, y: 225 }, rect, 6)).toEqual({ index: 0, part: 'spot' });
    expect(hitSpot(s, { x: 300, y: 255 }, rect, 6)).toEqual({ index: 0, part: 'source' });
    expect(hitSpot(s, { x: 300, y: 400 }, rect, 6)).toBeNull();
  });
  it('keep their shape with few points', () => {
    const wave = Array.from({ length: 400 }, (_, x) => ({ x, y: 20 * Math.sin(x / 40) }));
    const few = thin(wave, 0.5);
    expect(few.length).toBeLessThan(60);
    expect([few[0], few[few.length - 1]]).toEqual([wave[0], wave[399]]);
    expect(thin([{ x: 0, y: 0 }, { x: 5, y: 0.1 }, { x: 9, y: 0 }], 0.5)).toHaveLength(2);
  });
});
