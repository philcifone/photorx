import { describe, expect, it } from 'vitest';
import type { Photo } from './api';
import { keyOf, marked, met, shared, takenOff, without, withCells, type Entry, type Kept } from './strip';

const photo = (id: number, name = `${id}.JPG`) => ({ id, name, kind: 'jpeg', flag: 0, rating: 0, color: null }) as Photo;
const [jpg, raf, other] = [photo(1), photo(2, '2.RAF'), photo(3)];

const withCell = (list: readonly Entry[], cell: Photo, files: Photo[], one: Photo) => withCells(list, [{ cell, files, one }]);

describe('the strip', () => {
  it('takes a closed stack as one, with the raw to work on', () => {
    const list = withCell([], jpg, [jpg, raf], raf);
    expect(list).toEqual([{ kind: 'photo', cell: jpg, files: [jpg, raf], one: raf }]);
    expect(withCell(list, raf, [raf], raf)).toBe(list);
  });

  it('keeps the rest of a stack when one file is taken out', () => {
    const list = withCell(withCell([], jpg, [jpg, raf], raf), other, [other], other);
    const left = without(list, new Set([2]));
    expect((left[0] as Kept).one).toBe(jpg);
    expect((left[0] as Kept).files).toEqual([jpg]);
    expect(without(left, new Set([1, 3]))).toEqual([]);
  });

  it('adds only the files it has not', () => {
    const list = withCell(withCell([], raf, [raf], raf), jpg, [jpg, raf], raf);
    expect(list.map((e) => (e as Kept).one.id)).toEqual([2, 1]);
  });

  it('takes up the photos as they were read again, and keeps those of other folders', () => {
    const now = photo(1);
    const list = met(withCell(withCell([], jpg, [jpg], jpg), other, [other], other), new Map([[1, now]]));
    expect((list[0] as Kept).one).toBe(now);
    expect((list[1] as Kept).one).toBe(other);
  });
});

describe('marking several of them', () => {
  const list = [1, 2, 3, 4].map((id) => ({ kind: 'photo', cell: photo(id), files: [photo(id)], one: photo(id) })) as Kept[];
  const keys = list.map(keyOf);
  const none = { at: 1, many: new Set<string>() };
  const say = (m: { at: number; many: ReadonlySet<string> }) => `${m.at}: ${[...m.many].sort().join(' ')}`;

  it('starts with the one in view, and then adds and takes out', () => {
    const two = marked(keys, none, 3);
    expect(say(two)).toBe('3: p2 p4');
    const three = marked(keys, two, 0);
    expect(say(three)).toBe('0: p1 p2 p4');
    expect(say(marked(keys, three, 1))).toBe('0: p1 p4');
    expect(say(marked(keys, none, 3, true))).toBe('3: p2 p3 p4');
  });

  it('keeps a marked one in view, and with one left has none marked', () => {
    const three = marked(keys, marked(keys, none, 3), 2);
    expect(say(marked(keys, three, 2))).toBe('3: p2 p4');
    const ends = marked(keys, none, 3);
    expect(say(marked(keys, ends, 3))).toBe('1: ');
    const held = marked(keys, none, 1);
    expect(say(held)).toBe('1: p2');
    expect(say(marked(keys, held, 1))).toBe('1: ');
  });

  it('starts with that one alone when none is in hand', () => {
    const out = { at: -1, many: new Set<string>() };
    expect(say(marked(keys, out, 2))).toBe('2: p3');
    expect(say(marked(keys, out, 2, true))).toBe('2: p3');
    expect(say(marked(keys, marked(keys, out, 2), 0))).toBe('0: p1 p3');
  });

  it('goes on without those taken off, the next one in view', () => {
    const off = (m: Parameters<typeof takenOff>[1], ...keys: string[]) => {
      const left = takenOff(list, m, new Set(keys));
      return left && `${left.list.map((e) => `p${e.one.id}`).join(' ')} at ${left.at}, ${left.many.size}`;
    };
    expect(off({ ...none, at: 1 }, 'p2')).toBe('p1 p3 p4 at 1, 0');
    expect(off({ ...none, at: 3 }, 'p4')).toBe('p1 p2 p3 at 2, 0');
    expect(off({ ...none, at: 2 }, 'p1')).toBe('p2 p3 p4 at 1, 0');
    // Of three marked one goes: the other two stay marked. Of two, none.
    expect(off({ at: 1, many: new Set(['p1', 'p2', 'p4']) }, 'p2')).toBe('p1 p3 p4 at 2, 2');
    expect(off({ at: 0, many: new Set(['p1', 'p4']) }, 'p1')).toBe('p2 p3 p4 at 2, 0');
    expect(off(none, 'p1', 'p2', 'p3', 'p4')).toBeNull();
  });
  it('shows on a key only what they all have', () => {
    const d = (flag: number, rating: number) => ({ flag, rating, color: 'red' }) as Photo;
    expect(shared([d(1, 3), d(1, 4)])).toEqual({ flag: 1, rating: 0, color: 'red' });
    expect(shared([])).toEqual({ flag: 0, rating: 0, color: null });
  });
});
