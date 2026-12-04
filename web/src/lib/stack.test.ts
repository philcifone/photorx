import { describe, expect, it } from 'vitest';
import type { Photo } from './api';
import { baseName, formats, mixed, stack } from './stack';

let next = 1;
const ph = (name: string, kind: string, extra: Partial<Photo> = {}): Photo => ({
  id: next++,
  name,
  kind,
  flag: 0,
  rating: 0,
  color: null,
  ...extra,
});

describe('stack', () => {
  it('groups by folder and base name, any case, cover first', () => {
    const raf = ph('DSCF0007.RAF', 'raf');
    const jpg = ph('dscf0007.jpg', 'jpeg');
    const lone = ph('DSCF0008.JPG', 'jpeg');
    const { cells, stackOf } = stack([raf, jpg, lone], new Set());
    // One cell for the shot, at the place of its first file, the JPEG as cover.
    expect(cells.map((c) => c.name)).toEqual(['dscf0007.jpg', 'DSCF0008.JPG']);
    expect(stackOf.get(raf.id)?.files.map((f) => f.kind)).toEqual(['jpeg', 'raf']);
    expect(stackOf.has(lone.id)).toBe(false);
    expect(formats(stackOf.get(raf.id)!)).toBe('JPG+RAF');
  });

  it('leaves projects out of stacks', () => {
    const tif = ph('DSCF0008-edit.tif', 'tiff');
    const phrx = ph('DSCF0008-edit.phrx', 'phrx');
    const glrx = ph('DSCF0008-edit.glrx', 'glrx');
    const { cells, stackOf } = stack([tif, phrx, glrx], new Set());
    expect(cells.map((c) => c.kind)).toEqual(['tiff', 'phrx', 'glrx']);
    expect(stackOf.size).toBe(0);
  });

  it('keeps folders apart in "All photos below"', () => {
    const a = ph('x.jpg', 'jpeg', { folder: 'a' });
    const b = ph('x.raf', 'raf', { folder: 'b' });
    expect(stack([a, b], new Set()).cells).toHaveLength(2);
  });

  it('shows an open stack as its files', () => {
    const jpg = ph('y.jpg', 'jpeg');
    const raf = ph('y.raf', 'raf');
    const shut = stack([jpg, raf], new Set());
    const key = shut.stackOf.get(jpg.id)!.key;
    const open = stack([jpg, raf], new Set([key]));
    expect(open.cells).toEqual([jpg, raf]);
    expect(open.stackOf.get(raf.id)?.open).toBe(true);
  });

  it('tells a mixed stack', () => {
    const s = stack([ph('z.jpg', 'jpeg', { flag: 1 }), ph('z.raf', 'raf')], new Set());
    expect(mixed(s.stackOf.values().next().value!)).toBe(true);
  });

  it('base names', () => {
    expect(baseName('A.B.JPG')).toBe('a.b');
    expect(baseName('.hidden')).toBe('.hidden');
    expect(baseName('noext')).toBe('noext');
  });
});
