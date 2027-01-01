import { describe, expect, it } from 'vitest';
import { facets, findSummary, fromQuery, isActive, matches, mismatch, NO_FILTER, toQuery, typeOf, withoutFind } from './filter';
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
    expect(mismatch(d(0), picks)).toEqual({ flag: true, color: false, stars: false, edited: false, keyword: false, find: false });
    const unflagged = { flag: 'unflagged' as const, colors: [], stars: 0 };
    expect(matches(d(0), unflagged)).toBe(true);
    expect(matches(d(-1), unflagged)).toBe(false);
    const rejects = { flag: 'reject' as const, colors: [], stars: 0 };
    expect(matches(d(-1), rejects)).toBe(true);
    expect(mismatch(d(0), rejects)).toEqual({ flag: true, color: false, stars: false, edited: false, keyword: false, find: false });
    expect(matches(d(1), rejects)).toBe(false);
  });

  it('colors are any-of, and combine with the flag', () => {
    const f = { flag: 'pick' as const, colors: ['green' as const, 'red' as const], stars: 0 };
    expect(matches(d(1, 'green'), f)).toBe(true);
    expect(matches(d(1, 'red'), f)).toBe(true);
    expect(mismatch(d(1, 'blue'), f)).toEqual({ flag: false, color: true, stars: false, edited: false, keyword: false, find: false });
    expect(mismatch(d(0, null), f)).toEqual({ flag: true, color: true, stars: false, edited: false, keyword: false, find: false });
  });

  it('round-trips through the address, in a fixed color order', () => {
    const f = { flag: 'pick' as const, colors: ['red' as const, 'green' as const], stars: 0 };
    expect(toQuery(f)).toBe('flag=pick&color=red,green');
    expect(fromQuery('color=green,red&flag=pick')).toEqual({ flag: 'pick', colors: ['red', 'green'], stars: 0 });
    expect(toQuery(NO_FILTER)).toBe('');
    expect(fromQuery('flag=bogus&color=teal,blue')).toEqual({ flag: 'all', colors: ['blue'], stars: 0 });
    expect(fromQuery(toQuery({ flag: 'reject', colors: [], stars: 0 }))).toEqual({ flag: 'reject', colors: [], stars: 0 });
  });

  it('a keyword: judged by what the app knows, and kept in the address', () => {
    const f = { flag: 'all' as const, colors: [], stars: 0, keyword: 'travel/dc' };
    const has = (p: { rating: number }) => p.rating > 0;
    expect(isActive(f)).toBe(true);
    expect(mismatch(d(0, null, 1), f, { tagged: has })).toBeNull();
    expect(mismatch(d(0, null, 0), f, { tagged: has })).toEqual({ flag: false, color: false, stars: false, edited: false, keyword: true, find: false });
    expect(toQuery(f)).toBe('keyword=travel%2Fdc');
    expect(fromQuery(toQuery(f))).toEqual(f);
  });

  it('dupes: without the photos they are of', () => {
    const p = (dupe_of: number | null, edited: number | null = null) => ({ ...d(0), edited, dupe_of });
    const f = { ...NO_FILTER, dupes: true };
    expect(isActive(f)).toBe(true);
    expect([matches(p(null), f), matches(p(3), f)]).toEqual([false, true]);
    expect([matches(p(3), { ...f, edited: true }), matches(p(3, 5), { ...f, edited: true })]).toEqual([false, true]);
    expect([matches(p(null), { ...f, layouts: true }), matches(p(3), { ...f, layouts: true })]).toEqual([false, true]);
    expect(fromQuery(toQuery(f))).toEqual(f);
  });

  it('layouts: no photos, or with edited those with an edit', () => {
    const p = (edited: number | null) => ({ ...d(0), edited });
    const f = { ...NO_FILTER, layouts: true };
    expect(isActive(f)).toBe(true);
    expect(matches(p(5), f)).toBe(false);
    expect(matches(p(5), { ...f, edited: true })).toBe(true);
    expect(matches(p(null), { ...f, edited: true })).toBe(false);
    expect(fromQuery(toQuery({ ...f, edited: true }))).toEqual({ ...f, edited: true });
  });

  it('edited: only photos with an edit, a stack if any of its files has one', () => {
    const f = { ...NO_FILTER, edited: true };
    const p = (edited: number | null) => ({ ...d(0), edited });
    expect(isActive(f)).toBe(true);
    expect(matches(p(1700000000), f)).toBe(true);
    expect(mismatch(p(null), f)).toEqual({ flag: false, color: false, stars: false, edited: true, keyword: false, find: false });
    expect(matches(p(null), f, { files: () => [p(null), p(5)] })).toBe(true);
    // With the rest of the filter, and through the address.
    expect(matches(p(5), { ...f, flag: 'pick' })).toBe(false);
    expect(toQuery(f)).toBe('edited=1');
    expect(fromQuery('edited=1')).toEqual(f);
    expect(fromQuery('')).toEqual(NO_FILTER);
  });

  it('stars: at least so many, combined with the rest', () => {
    const three = { flag: 'all' as const, colors: [], stars: 3 };
    expect(isActive(three)).toBe(true);
    expect(matches(d(0, null, 3), three)).toBe(true);
    expect(matches(d(0, null, 5), three)).toBe(true);
    expect(mismatch(d(0, null, 2), three)).toEqual({ flag: false, color: false, stars: true, edited: false, keyword: false, find: false });
    expect(mismatch(d(0, null, 0), { ...three, flag: 'pick' })).toEqual({
      flag: true,
      color: false,
      stars: true,
      edited: false,
      keyword: false,
      find: false,
    });
    expect(toQuery({ flag: 'pick', colors: ['red'], stars: 4 })).toBe('flag=pick&color=red&stars=4');
    expect(fromQuery('stars=4').stars).toBe(4);
    expect(fromQuery('stars=9').stars).toBe(0);
    expect(fromQuery('stars=2.5').stars).toBe(0);
  });

  // The Find sheet (0.11.0, D-68).
  const ph = (kind: string, camera: string | null, taken_at: string | null, lens: string | null = null) => ({
    ...d(0),
    kind,
    camera,
    lens,
    taken_at,
  });
  const x100 = ph('raf', 'FUJIFILM X100V', '2024-06-12 10:00:00');
  const x100jpg = ph('jpeg', 'FUJIFILM X100V', '2024-06-12 10:00:00');
  const canon = ph('cr2', 'Canon EOS 6D', '2019-02-01 09:00:00', 'EF50mm f/1.4 USM');
  const scan = ph('tiff', null, null);

  it('file types: raws together, any of those chosen', () => {
    expect(typeOf('raf')).toBe('raw');
    expect(typeOf('cr2')).toBe('raw');
    expect(typeOf('jpeg')).toBe('jpeg');
    const raw = { ...NO_FILTER, types: ['raw'] };
    expect(isActive(raw)).toBe(true);
    expect(matches(x100, raw)).toBe(true);
    expect(matches(canon, raw)).toBe(true);
    expect(mismatch(x100jpg, raw)?.find).toBe(true);
    expect(matches(x100jpg, { ...NO_FILTER, types: ['raw', 'jpeg'] })).toBe(true);
  });

  it('a stack matches if any of its files does', () => {
    const raw = { ...NO_FILTER, types: ['raw'] };
    expect(matches(x100jpg, raw, { files: () => [x100jpg, x100] })).toBe(true);
  });

  it('cameras, lenses and dates; photos with no date leave once one is set', () => {
    expect(matches(x100, { ...NO_FILTER, cameras: ['FUJIFILM X100V'] })).toBe(true);
    expect(matches(canon, { ...NO_FILTER, cameras: ['FUJIFILM X100V'] })).toBe(false);
    expect(matches(canon, { ...NO_FILTER, lenses: ['EF50mm f/1.4 USM'] })).toBe(true);
    const june = { ...NO_FILTER, from: '2024-06-01', to: '2024-06-30' };
    expect(matches(x100, june)).toBe(true);
    expect(matches(canon, june)).toBe(false);
    expect(matches(scan, june)).toBe(false);
    expect(matches(x100, { ...NO_FILTER, from: '2024-06-12' })).toBe(true); // the day itself counts
    expect(matches(x100, { ...NO_FILTER, to: '2024-06-11' })).toBe(false);
  });

  it('words: judged by what the server found', () => {
    const f = { ...NO_FILTER, text: 'door' };
    expect(matches(x100, f, { found: () => true })).toBe(true);
    expect(mismatch(x100, f, { found: () => false })?.find).toBe(true);
    expect(matches(x100, { ...NO_FILTER, text: '   ' })).toBe(true); // nothing typed
  });

  it('the Find parts round-trip through the address', () => {
    const f = {
      ...NO_FILTER,
      text: 'red door',
      types: ['raw', 'jpeg'],
      cameras: ['FUJIFILM X100V', 'Canon EOS 6D, a comma'],
      lenses: ['EF50mm f/1.4 USM'],
      from: '2024-01-01',
      to: '2024-12-31',
    };
    const q = toQuery(f);
    expect(q).toContain('q=red%20door');
    expect(q).toContain('type=jpeg,raw');
    expect(fromQuery(q)).toEqual({ ...f, types: ['jpeg', 'raw'], cameras: ['Canon EOS 6D, a comma', 'FUJIFILM X100V'] });
    expect(fromQuery('from=2024-1-1&to=bogus')).toEqual(NO_FILTER);
    expect(withoutFind({ ...f, flag: 'pick' })).toEqual({ ...NO_FILTER, flag: 'pick' });
  });

  it('says what it finds, short', () => {
    expect(
      findSummary({ ...NO_FILTER, text: 'door', cameras: ['FUJIFILM X100V'], types: ['raw'], from: '2024-01-01', to: '2024-12-31' }),
    ).toBe('door · X100V · RAW · 2024');
    expect(findSummary({ ...NO_FILTER, from: '2024-06-01' })).toBe('2024-06-01 to ...');
  });

  it('counts each list over what the rest of the filter lets through', () => {
    const photos = [x100, x100jpg, canon, scan];
    const all = facets(photos, NO_FILTER);
    expect(all.types).toEqual([
      { value: 'raw', count: 2 },
      { value: 'jpeg', count: 1 },
      { value: 'tiff', count: 1 },
    ]);
    expect(all.cameras).toEqual([
      { value: 'FUJIFILM X100V', count: 2 },
      { value: 'Canon EOS 6D', count: 1 },
    ]);
    expect(all.years).toEqual([
      { value: '2024', count: 2 },
      { value: '2019', count: 1 },
    ]);
    // Choosing a camera narrows the other lists, not its own.
    const fuji = facets(photos, { ...NO_FILTER, cameras: ['FUJIFILM X100V'] });
    expect(fuji.cameras.length).toBe(2);
    expect(fuji.types).toEqual([
      { value: 'jpeg', count: 1 },
      { value: 'raw', count: 1 },
    ]);
    // And the flag filter counts too.
    expect(facets(photos, { ...NO_FILTER, flag: 'pick' }).types).toEqual([]);
  });
});
