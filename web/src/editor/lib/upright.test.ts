import { describe, expect, it } from 'vitest';
import { apply, invert, mapLine, type Mat } from './upright';

describe('upright arithmetic', () => {
  const m: Mat = [
    [1.1, 0.05, 12],
    [-0.02, 0.95, -4],
    [0.0001, 0.00005, 1],
  ];

  it('inverts a projective matrix', () => {
    const back = invert(m)!;
    const [x, y] = apply(m, 640, 480);
    const [bx, by] = apply(back, x, y);
    expect(bx).toBeCloseTo(640, 6);
    expect(by).toBeCloseTo(480, 6);
    expect(invert([[1, 2, 0], [2, 4, 0], [0, 0, 0]])).toBeNull();
  });

  it('maps a line by its ends', () => {
    expect(mapLine([[2, 0, 0], [0, 2, 0], [0, 0, 1]], [1, 2, 3, 4])).toEqual([2, 4, 6, 8]);
  });
});
