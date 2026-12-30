import { describe, expect, it } from 'vitest';
import type { Photo } from './api';
import { met, without, withCells, type Entry, type Kept } from './strip';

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
