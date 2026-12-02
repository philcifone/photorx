import { describe, expect, it } from 'vitest';
import { fromQuery, isActive, matches, mismatch, NO_FILTER, toQuery } from './filter';
import type { Decision } from './api';

const d = (flag: Decision['flag'], color: Decision['color'] = null, rating = 0): Decision => ({
  flag,
  rating,
  color,
});

describe('filter', () => {
  it('no filter matches everything', () => {
    expect(isActive(NO_FILTER)).toBe(false);
    expect(matches(d(-1, 'red'), NO_FILTER)).toBe(true);
  });

  it('flags', () => {
    const picks = { flag: 'pick' as const, colors: [], stars: 0 };
    expect(matches(d(1), picks)).toBe(true);
    expect(mismatch(d(0), picks)).toEqual({ flag: true, color: false, stars: false });
    const unflagged = { flag: 'unflagged' as const, colors: [], stars: 0 };
    expect(matches(d(0), unflagged)).toBe(true);
    expect(matches(d(-1), unflagged)).toBe(false);
    const rejects = { flag: 'reject' as const, colors: [], stars: 0 };
    expect(matches(d(-1), rejects)).toBe(true);
    expect(mismatch(d(0), rejects)).toEqual({ flag: true, color: false, stars: false });
    expect(matches(d(1), rejects)).toBe(false);
  });

  it('colors are any-of, and combine with the flag', () => {
    const f = { flag: 'pick' as const, colors: ['green' as const, 'red' as const], stars: 0 };
    expect(matches(d(1, 'green'), f)).toBe(true);
    expect(matches(d(1, 'red'), f)).toBe(true);
    expect(mismatch(d(1, 'blue'), f)).toEqual({ flag: false, color: true, stars: false });
    expect(mismatch(d(0, null), f)).toEqual({ flag: true, color: true, stars: false });
  });

  it('round-trips through the address, in a fixed color order', () => {
    const f = { flag: 'pick' as const, colors: ['red' as const, 'green' as const], stars: 0 };
    expect(toQuery(f)).toBe('flag=pick&color=red,green');
    expect(fromQuery('color=green,red&flag=pick')).toEqual({ flag: 'pick', colors: ['red', 'green'], stars: 0 });
    expect(toQuery(NO_FILTER)).toBe('');
    expect(fromQuery('flag=bogus&color=teal,blue')).toEqual({ flag: 'all', colors: ['blue'], stars: 0 });
    expect(fromQuery(toQuery({ flag: 'reject', colors: [], stars: 0 }))).toEqual({ flag: 'reject', colors: [], stars: 0 });
  });

  it('stars: at least so many, combined with the rest', () => {
    const three = { flag: 'all' as const, colors: [], stars: 3 };
    expect(isActive(three)).toBe(true);
    expect(matches(d(0, null, 3), three)).toBe(true);
    expect(matches(d(0, null, 5), three)).toBe(true);
    expect(mismatch(d(0, null, 2), three)).toEqual({ flag: false, color: false, stars: true });
    expect(mismatch(d(0, null, 0), { ...three, flag: 'pick' })).toEqual({
      flag: true,
      color: false,
      stars: true,
    });
    expect(toQuery({ flag: 'pick', colors: ['red'], stars: 4 })).toBe('flag=pick&color=red&stars=4');
    expect(fromQuery('stars=4').stars).toBe(4);
    expect(fromQuery('stars=9').stars).toBe(0);
    expect(fromQuery('stars=2.5').stars).toBe(0);
  });
});
