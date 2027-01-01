import { describe, expect, it } from 'vitest';
import type { Photo } from './api';
import { dupesView, stackView } from './group';
import { baseName, editFile, formats, mixed, stack } from './stack';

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
    expect(formats(stackOf.get(raf.id)!)).toBe('RAF+JPG');
  });

  it('edits the raw, unless only the JPEG was edited; the edit is the cover', () => {
    const files = (raf: number | null, jpg: number | null) => {
      const s = stack([ph('e.JPG', 'jpeg', { edited: jpg }), ph('e.RAF', 'raf', { edited: raf })], new Set());
      return [editFile(s.stackOf.get(s.cells[0].id)!.files).kind, s.cells[0].kind];
    };
    expect(files(null, null)).toEqual(['raf', 'jpeg']);
    expect(files(5, null)).toEqual(['raf', 'raf']);
    expect(files(null, 5)).toEqual(['jpeg', 'jpeg']);
    expect(files(5, 5)).toEqual(['raf', 'raf']);
  });

  it('leaves projects out of stacks', () => {
    const tif = ph('DSCF0008-edit.tif', 'tiff');
    const phrx = ph('DSCF0008-edit.phrx', 'phrx');
    const glrx = ph('DSCF0008-edit.glrx', 'glrx');
    const { cells, stackOf } = stack([tif, phrx, glrx], new Set());
    expect(cells.map((c) => c.kind)).toEqual(['tiff', 'phrx', 'glrx']);
    expect(stackOf.size).toBe(0);
  });

  it('stacks only a raw with its JPEG (Phil, 2026-12-06)', () => {
    // A scan's TIF, its PSD and a JPEG of it: three pictures, no raw.
    const tif = ph('MC1010-1-2.tif', 'tiff');
    const psd = ph('MC1010-1-2.psd', 'psd');
    const jpg = ph('MC1010-1-2.jpg', 'jpeg');
    const scan = stack([tif, psd, jpg], new Set());
    expect(scan.cells).toHaveLength(3);
    expect(scan.stackOf.size).toBe(0);
    // A raw, its JPEG and an edited TIF of the same name: the TIF stands alone.
    const raf = ph('DSCF0009.RAF', 'raf');
    const cam = ph('DSCF0009.JPG', 'jpeg');
    const edit = ph('DSCF0009.tif', 'tiff');
    const shot = stack([raf, cam, edit], new Set());
    expect(shot.cells.map((c) => c.name)).toEqual(['DSCF0009.JPG', 'DSCF0009.tif']);
    expect(formats(shot.stackOf.get(raf.id)!)).toBe('RAF+JPG');
    expect(shot.stackOf.has(edit.id)).toBe(false);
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

  it('labels a closed stack with its formats, and each file of an open one with its own', () => {
    const jpg = ph('y.jpg', 'jpeg');
    const raf = ph('y.raf', 'raf');
    const shut = stack([jpg, raf], new Set()).stackOf.get(jpg.id)!;
    expect(stackView(shut, jpg)?.label).toBe('RAF+JPG');
    const open = { ...shut, open: true };
    expect([jpg, raf].map((p) => stackView(open, p)?.label)).toEqual(['JPG', 'RAF']);
  });

  it('tells a mixed stack', () => {
    const s = stack([ph('z.jpg', 'jpeg', { flag: 1 }), ph('z.raf', 'raf')], new Set());
    expect(mixed(s.stackOf.values().next().value!)).toBe(true);
  });

  it('folds dupes into their photo or its stack, never as its files', () => {
    const jpg = ph('y.JPG', 'jpeg');
    const raf = ph('y.RAF', 'raf');
    const lone = ph('z.tif', 'tiff');
    const two = ph('y-dupe_2.RAF', 'raf', { dupe_of: raf.id });
    const one = ph('z-dupe_1.tif', 'tiff', { dupe_of: lone.id });
    // Before its photo, as names sort.
    const list = [two, jpg, raf, one, lone];
    const shut = stack(list, new Set());
    expect(shut.cells).toEqual([jpg, lone]);
    const s = shut.stackOf.get(raf.id)!;
    expect([s.files, s.dupes]).toEqual([[jpg, raf], [two]]);
    expect(shut.stackOf.has(two.id)).toBe(false);
    expect(shut.dupeIn.get(two.id)).toBe(s);
    expect(stackView(s, jpg)?.label).toBe('RAF+JPG');
    expect(stackView(shut.stackOf.get(lone.id)!, lone)).toBe(null);
    // The files and the dupes unfold apart.
    const files = stack(list, new Set([s.key]));
    expect(files.cells).toEqual([jpg, raf, lone]);
    expect(dupesView(files.stackOf.get(jpg.id)!, jpg)).toBe(null);
    expect(dupesView(files.stackOf.get(raf.id)!, raf)?.label).toBe('');
    const dupes = stack(list, new Set([s.dupesKey, shut.stackOf.get(lone.id)!.dupesKey]));
    expect(dupes.cells).toEqual([jpg, two, lone, one]);
    expect(stackView(dupes.stackOf.get(jpg.id)!, jpg)?.label).toBe('RAF+JPG');
    expect(dupesView(dupes.dupeIn.get(two.id)!, two)?.label).toBe('2');
    expect(stack(list, new Set([s.key, s.dupesKey])).cells).toEqual([jpg, raf, two, lone]);
    // With stacks off in Settings, only the dupes fold.
    expect(stack(list, new Set(), false).cells).toEqual([jpg, raf, lone]);
    // A project stacks with nothing but its own dupes.
    const own = ph('y.phrx', 'phrx');
    const mine = ph('y-dupe_1.phrx', 'phrx', { dupe_of: own.id });
    expect(stack([raf, jpg, mine, own], new Set()).cells).toEqual([jpg, own]);
    // Its photo is not here yet.
    expect(stack([one], new Set()).cells).toEqual([one]);
  });

  it('base names', () => {
    expect(baseName('A.B.JPG')).toBe('a.b');
    expect(baseName('.hidden')).toBe('.hidden');
    expect(baseName('noext')).toBe('noext');
  });
});
