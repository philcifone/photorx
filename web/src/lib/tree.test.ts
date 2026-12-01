import { describe, expect, it } from 'vitest';
import type { Folder } from './api';
import { byName, nameOf } from './tree';

const folder = (id: number, path: string): Folder => ({
  id,
  path,
  parent: 1,
  count: 1,
  total: 1,
  subfolders: 0,
});

describe('folder names', () => {
  it('takes the last part of the path', () => {
    expect(nameOf('2024/upload/part-1')).toBe('part-1');
    expect(nameOf('top')).toBe('top');
    expect(nameOf('')).toBe('');
  });

  it('sorts numerically', () => {
    const sorted = byName([folder(2, 'a/part10'), folder(3, 'a/part9'), folder(4, 'a/Part1')]);
    expect(sorted.map((f) => nameOf(f.path))).toEqual(['Part1', 'part9', 'part10']);
  });
});
