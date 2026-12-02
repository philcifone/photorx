import { describe, expect, it } from 'vitest';
import { fromQuery, isActive, matches, mismatch, NO_FILTER, toQuery } from './filter';
import type { Decision } from './api';

const d = (flag: Decision['flag'], color: Decision['color'] = null): Decision => ({ flag, rating: 0, color });

describe('filter', () => {
  it('no filter matches everything', () => {
    expect(isActive(NO_FILTER)).toBe(false);
    expect(matches(d(-1, 'red'), NO_FILTER)).toBe(true);
  });

  it('flags', () => {
    const picks = { flag: 'pick' as const, colors: [] };
    expect(matches(d(1), picks)).toBe(true);
    expect(mismatch(d(0), picks)).toEqual({ flag: true, color: false });
    const unflagged = { flag: 'unflagged' as const, colors: [] };
    expect(matches(d(0), unflagged)).toBe(true);
    expect(matches(d(-1), unflagged)).toBe(false);
    const rejects = { flag: 'reject' as const, colors: [] };
    expect(matches(d(-1), rejects)).toBe(true);
    expect(mismatch(d(0), rejects)).toEqual({ flag: true, color: false });
    expect(matches(d(1), rejects)).toBe(false);
  });

  it('colors are any-of, and combine with the flag', () => {
    const f = { flag: 'pick' as const, colors: ['green' as const, 'red' as const] };
    expect(matches(d(1, 'green'), f)).toBe(true);
    expect(matches(d(1, 'red'), f)).toBe(true);
    expect(mismatch(d(1, 'blue'), f)).toEqual({ flag: false, color: true });
    expect(mismatch(d(0, null), f)).toEqual({ flag: true, color: true });
  });

  it('round-trips through the address, in a fixed color order', () => {
    const f = { flag: 'pick' as const, colors: ['red' as const, 'green' as const] };
    expect(toQuery(f)).toBe('flag=pick&color=red,green');
    expect(fromQuery('color=green,red&flag=pick')).toEqual({ flag: 'pick', colors: ['red', 'green'] });
    expect(toQuery(NO_FILTER)).toBe('');
    expect(fromQuery('flag=bogus&color=teal,blue')).toEqual({ flag: 'all', colors: ['blue'] });
    expect(fromQuery(toQuery({ flag: 'reject', colors: [] }))).toEqual({ flag: 'reject', colors: [] });
  });
});
