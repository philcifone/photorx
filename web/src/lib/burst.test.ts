import { describe, expect, it } from 'vitest';
import type { Photo } from './api';
import { burst, linked } from './burst';

let next = 1;
const ph = (name: string, taken_at: string | null, seq: number | null = null, extra: Partial<Photo> = {}): Photo => ({
  id: next++,
  name,
  kind: 'jpeg',
  flag: 0,
  rating: 0,
  color: null,
  taken_at,
  seq,
  ...extra,
});

describe('linked', () => {
  it('follows the camera numbering when there is one', () => {
    const a = ph('1.jpg', '2026-04-26 23:05:00', 1);
    const b = ph('2.jpg', '2026-04-26 23:05:00', 2);
    const c = ph('3.jpg', '2026-04-26 23:05:01', 1); // a new press
    expect(linked(a, b)).toBe(true);
    expect(linked(b, a)).toBe(true); // newest first
    expect(linked(b, c)).toBe(false);
  });

  it('falls back to a second apart without numbering', () => {
    const a = ph('a.jpg', '2024-01-01 10:00:00');
    expect(linked(a, ph('b.jpg', '2024-01-01 10:00:01'))).toBe(true);
    expect(linked(a, ph('c.jpg', '2024-01-01 10:00:02'))).toBe(false);
    expect(linked(a, ph('d.jpg', null))).toBe(false);
  });

  it('never links two files of one shot, or two folders', () => {
    const a = ph('x.jpg', '2024-01-01 10:00:00');
    expect(linked(a, ph('x.cr2', '2024-01-01 10:00:00', null, { kind: 'cr2' }))).toBe(false);
    expect(linked(a, ph('y.jpg', '2024-01-01 10:00:00', null, { folder: 'other' }))).toBe(false);
  });

  it('never links a project, which carries its photo time', () => {
    const a = ph('x.jpg', '2024-01-01 10:00:00');
    expect(linked(a, ph('x-edit.phrx', '2024-01-01 10:00:00', null, { kind: 'phrx' }))).toBe(false);
    expect(linked(ph('y.glrx', '2024-01-01 10:00:01', null, { kind: 'glrx' }), a)).toBe(false);
  });
});

describe('two bursts in one second', () => {
  it('stay apart', () => {
    // DSCF0846-0847 and DSCF0848-0851, all stamped 21:38:54 or :55.
    const t = '2026-05-02 21:38:54';
    const fr = [
      ph('DSCF0846.JPG', t, 1),
      ph('DSCF0847.JPG', t, 2),
      ph('DSCF0848.JPG', t, 1),
      ph('DSCF0849.JPG', t, 2),
      ph('DSCF0850.JPG', '2026-05-02 21:38:55', 3),
      ph('DSCF0851.JPG', '2026-05-02 21:38:55', 4),
    ];
    const { burstOf } = burst(fr, new Set());
    expect(burstOf.get(fr[0].id)?.frames).toHaveLength(2);
    expect(burstOf.get(fr[2].id)?.frames).toHaveLength(4);
    // Newest first, the same.
    expect(burst([...fr].reverse(), new Set()).burstOf.get(fr[2].id)?.frames).toHaveLength(4);
  });
});

describe('burst', () => {
  it('groups runs into one cell, its pick or its first as cover', () => {
    const f1 = ph('1.jpg', '2026-05-02 21:38:53', 1);
    const f2 = ph('2.jpg', '2026-05-02 21:38:54', 2, { flag: 1 });
    const f3 = ph('3.jpg', '2026-05-02 21:38:55', 3);
    const lone = ph('4.jpg', '2026-05-02 21:40:00', 1);
    const { cells, burstOf } = burst([f1, f2, f3, lone], new Set());
    expect(cells).toEqual([f2, lone]);
    expect(burstOf.get(f1.id)?.frames).toEqual([f1, f2, f3]);
    expect(burstOf.has(lone.id)).toBe(false);

    const key = burstOf.get(f1.id)!.key;
    expect(burst([f1, f2, f3, lone], new Set([key])).cells).toEqual([f1, f2, f3, lone]);
    // Newest first: the same burst, the same key.
    expect(burst([lone, f3, f2, f1], new Set()).burstOf.get(f3.id)?.key).toBe(key);
  });

  it('keeps a frame\'s unfolded dupes behind it, and out of the count', () => {
    const [a, b] = [ph('1.jpg', '2026-04-26 23:05:00'), ph('2.jpg', '2026-04-26 23:05:01')];
    const d = ph('1-dupe_1.jpg', '2026-04-26 23:05:00', null, { dupe_of: a.id });
    const shut = burst([a, d, b], new Set());
    expect(shut.cells).toEqual([a]);
    const run = shut.burstOf.get(b.id)!;
    expect(run.frames).toEqual([a, b]);
    expect(burst([a, d, b], new Set([run.key])).cells).toEqual([a, d, b]);
    expect(burst([a, d], new Set()).cells).toEqual([a, d]);
  });
});
