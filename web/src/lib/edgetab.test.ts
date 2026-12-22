import { describe, expect, it } from 'vitest';
import { TAB_BEND, bendRadius, TAB_THICK, hangingCurve, tabShape } from './edgetab';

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
