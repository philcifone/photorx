import { describe, expect, it } from 'vitest';
import { FLAT, dotsOf, nearestDot, withDot, type DotScale } from './dots';

const scale = (at: number[], round = false): DotScale => ({
  at,
  round,
  spread: 'zones',
  ramp: [],
  label: '',
  hint: '',
  say: () => ({ what: '', much: '', color: '' }),
  place: () => 0,
});

describe('a curve whose dots stay put', () => {
  const three = scale([0, 128, 255]);

  it('has its dots in place before anything is moved', () => {
    expect(dotsOf(FLAT, three)).toEqual([[0, 128], [128, 128], [255, 128]]);
    expect(dotsOf('nonsense', three)).toEqual([[0, 128], [128, 128], [255, 128]]);
  });

  it('moves one dot up or down, and is flat again once all are back', () => {
    const up = withDot(FLAT, three, 1, 190.4);
    expect(up).toBe('0:128/128:190/255:128');
    expect(withDot(up, three, 1, 130)).toBe(FLAT); // settles on no change
    expect(withDot(FLAT, three, 2, 999)).toBe('0:128/128:128/255:255');
  });

  it('reads another curve where its own dots are', () => {
    expect(dotsOf('0:100/255:200', three)).toEqual([[0, 100], [128, 150], [255, 200]]);
  });

  it('finds the nearest dot, round the circle too', () => {
    expect(nearestDot(three, 60)).toBe(0);
    expect(nearestDot(three, 70)).toBe(1);
    const wheel = scale([19, 101, 221], true);
    expect(nearestDot(wheel, 250)).toBe(0); // 24 round the end, 29 back
    expect(nearestDot(wheel, 230)).toBe(2);
  });
});
