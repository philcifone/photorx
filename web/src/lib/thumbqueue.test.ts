import { describe, expect, it } from 'vitest';
import { away, nextUp } from './thumbqueue';

const order = (cells: number[], from: number, to: number) => {
  const left = cells.map((index) => ({ index }));
  const out: number[] = [];
  for (let n = nextUp(left, from, to); n; n = nextUp(left, from, to)) {
    out.push(n.index);
    left.splice(left.indexOf(n), 1);
  }
  return out;
};

describe('the order thumbnails load in', () => {
  it('knows how far a cell is from the view', () => {
    expect([8, 9, 10, 14, 15, 16].map((i) => away(i, 10, 15))).toEqual([2, 1, 0, 0, 1, 2]);
  });

  it('takes the view from its top, then what is nearest, not the first asked for', () => {
    expect(order([7, 8, 9, 10, 11, 12, 13, 14], 10, 13)).toEqual([10, 11, 12, 9, 13, 8, 14, 7]);
  });

  it('has nothing to give when none wait', () => {
    expect(nextUp([], 0, 10)).toBeNull();
  });
});
