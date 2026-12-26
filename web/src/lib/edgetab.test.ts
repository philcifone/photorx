import { describe, expect, it } from 'vitest';
import { TAB_BEND, bendRadius, curveInset, TAB_THICK, hangingCurve, tabShape, widthAround } from './edgetab';

// The same checks as glitchRx's, so the two stay in step.
describe('hanging tabs (the top bar)', () => {
  it('bends at about 28 px, as glitchRx does', () => {
    expect(TAB_BEND).toBeCloseTo(28.24, 1);
  });

  it('keeps that bend at every depth', () => {
    for (const d of [58, 62, 78, 110]) {
      const { s, k } = hangingCurve(d);
      expect(bendRadius(s, d, k)).toBeCloseTo(TAB_BEND, 6);
      expect(s).toBeLessThanOrEqual(52);
      expect(k).toBeGreaterThanOrEqual(0.55);
      expect(k).toBeLessThanOrEqual(0.9);
    }
  });

  it('ends its face on the top edge, its side thicker below', () => {
    const { face, line, side } = tabShape(140, 48, { s: 47, k: 0.7 }, false);
    expect(face).toBe('M -8 0 L -8 48 L 93 48 C 125.9 48 107.1 0 140 0 Z');
    expect(line.endsWith(' 140 0')).toBe(true);
    expect(side.startsWith(`M -8 0 L -8 ${48 + TAB_THICK} `)).toBe(true);
    expect(side.endsWith(' 140 0 Z')).toBe(true);
  });

  it('shows its side along the curve too, leaning', () => {
    expect(tabShape(140, 48, { s: 47, k: 0.7 }, true).side.endsWith(' 143.4 0 Z')).toBe(true);
  });
});

describe('a lone icon on a tab', () => {
  it('finds the S at its foot, its middle and its tip', () => {
    const c = { s: 40, k: 0.7 };
    expect(curveInset(48, c, 48)).toBeCloseTo(40, 1);
    expect(curveInset(48, c, 24)).toBeCloseTo(20, 1);
    expect(curveInset(48, c, 0)).toBeCloseTo(0, 1);
  });
  it('has the same room at its side as above and below it, whatever the depth', () => {
    for (const safe of [0, 47, 59]) {
      const [d, y] = [48 + safe, 24 + safe];
      const w = widthAround(48, d, y);
      expect(w - curveInset(d, hangingCurve(d, Math.min(52, w - 24)), y)).toBeCloseTo(48, 1);
      expect(w).toBeLessThan(100);
    }
  });
});
