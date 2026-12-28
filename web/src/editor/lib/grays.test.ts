import { describe, expect, it } from 'vitest';
import { FLAT, dotsOf, withDot } from './dots';
import { GLASSES, GRAYS, glassCurve, glassOf, graysMoved } from './grays';

const red = GLASSES.find((g) => g.id === 'red')!;

describe("Gray Mix's dots and keys", () => {
  it('has seven dots round the hues', () => {
    expect(GRAYS.at).toEqual([19, 44, 72, 101, 138, 179, 221]);
    expect(GRAYS.say(5, 1)).toEqual({ what: 'Blues', much: '−100', color: 'oklch(0.68 0.13 253)' });
    expect(graysMoved(128)).toBe('No change');
  });

  it('every key keeps its dots inside the curve, and is told by them', () => {
    for (const g of GLASSES) {
      const dots = dotsOf(glassCurve(g), GRAYS);
      expect(dots.every(([, y]) => y >= 1 && y <= 255)).toBe(true);
      expect(glassOf(glassCurve(g))).toBe(g.id);
    }
    expect(glassCurve(GLASSES[0])).toBe(FLAT);
  });

  it('a red filter darkens blues and lightens reds, and a dot moved leaves it', () => {
    const text = glassCurve(red);
    const dots = dotsOf(text, GRAYS);
    expect(dots[0][1]).toBeGreaterThan(170);
    expect(dots[5][1]).toBeLessThan(100);
    expect(glassOf(withDot(text, GRAYS, 5, 20))).toBe(null);
  });

  it('a gray spot belongs to no dot', () => {
    const spot = { rgb: [90, 90, 90] as [number, number, number], hue: 12, brightness: 90, gray: 1 };
    expect(GRAYS.place({ ...spot, color: 0 })).toBe(null);
    expect(GRAYS.place({ ...spot, color: 1 })).toBe(12);
  });
});
