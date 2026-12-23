import { describe, expect, it } from 'vitest';
import { bezier, settle } from './ease';

describe('bezier', () => {
  it('is a straight line when its handles are', () => {
    const line = bezier(1 / 3, 1 / 3, 2 / 3, 2 / 3);
    for (const x of [0, 0.2, 0.5, 0.9, 1]) expect(line(x)).toBeCloseTo(x, 5);
  });
  it('settles without passing its end or turning back', () => {
    let last = 0;
    for (let i = 0; i <= 100; i++) {
      const y = settle(i / 100);
      expect(y).toBeGreaterThanOrEqual(last);
      expect(y).toBeLessThanOrEqual(1);
      last = y;
    }
    expect(last).toBe(1);
  });
});
