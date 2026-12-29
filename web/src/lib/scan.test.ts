import { describe, expect, it } from 'vitest';
import type { Scan } from './api';
import { counted, heading, howLong, lastly, share } from './scan';

const scan = (more: Partial<Scan>): Scan => ({
  why: 'start',
  look: 'quick',
  folder: '',
  current: '',
  folders: 0,
  known: 100,
  seconds: 0,
  paused: false,
  ...more,
});

describe('the scan window', () => {
  it('says how long in the unit that fits', () => {
    expect([0, 12, 89, 3540, 3600, 4986].map(howLong)).toEqual(['1 s', '12 s', '1 min', '59 min', '1 h', '1 h 23 min']);
  });
  it('knows how far it is once the index has the folders', () => {
    expect(share(scan({ known: 0, folders: 7 }))).toBeNull();
    expect(share(scan({ folders: 25 }))).toBe(0.25);
    expect(share(scan({ folders: 140 }))).toBe(0.99);
    expect(counted(scan({ folders: 140 }))).toBe('140 of 140 folders');
    expect(counted(scan({ known: 0, folders: 7 }))).toBe('7 folders so far');
  });
  it('is named for what it does', () => {
    expect(heading(scan({ known: 0 }))).toBe('First index');
    expect(heading(scan({ look: 'full' }))).toBe('Full index');
    expect(heading(scan({ look: 'full', folder: 'ALL UPLOADS/2026' }))).toBe('Indexing 2026');
  });
  it('says how the last one went', () => {
    const last = { look: 'quick' as const, folders: 9, added: 0, stopped: false, seconds: 4, ago: 5 };
    expect(lastly(last)).toBe('Checked just now, in 4 s');
    expect(lastly({ ...last, added: 1832, ago: 600 })).toBe('Checked 10 min ago, in 4 s, 1,832 new');
    expect(lastly({ ...last, stopped: true, ago: 60 })).toBe('Stopped 1 min ago');
  });
});
