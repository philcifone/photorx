import { expect, test } from 'vitest';
import type { Shot } from './api';
import { byDay, byMonth, monthName, today, dayName, folderName, startsChosen } from './card';

const shot = (name: string, taken: string, known: Shot['known'] = 'new', kind: string | null = 'jpeg'): Shot => ({
  path: `DCIM/100_FUJI/${name}`,
  name,
  size: 10,
  kind,
  taken,
  known,
});

test('a RAW and its JPEG are one cell, days are in order, videos are left out', () => {
  const days = byDay([
    shot('B.JPG', '2026-12-27 01:00:00'),
    shot('A.RAF', '2026-12-26 23:59:59', 'new', 'raf'),
    shot('A.JPG', '2026-12-26 23:59:59'),
    shot('C.MOV', '2026-12-26 12:00:00', 'new', null),
  ]);
  expect(days.map((d) => [d.date, d.cells.map((c) => c.kinds)])).toEqual([
    ['2026-12-26', ['RAF + JPG']],
    ['2026-12-27', ['JPG']],
  ]);
  expect(days[0].cells[0].face.name).toBe('A.JPG');
});

test('only what the library never had starts chosen, and only what it lacks is copied', () => {
  const [day] = byDay([
    shot('A.JPG', '2026-12-26 10:00:00', 'here'),
    shot('B.JPG', '2026-12-26 10:00:01', 'before'),
    shot('C.JPG', '2026-12-26 10:00:02', 'here'),
    shot('C.RAF', '2026-12-26 10:00:02', 'new', 'raf'),
  ]);
  expect(day.cells.map((c) => [c.here, startsChosen(c), c.files.map((f) => f.name)])).toEqual([
    [true, false, []],
    [false, false, ['B.JPG']],
    [false, true, ['C.RAF']],
  ]);
});

test('by month, a shot whole and videos by their own date', () => {
  const v = shot('C.MOV', '2026-07-02 12:00:00', 'new', null);
  const cells = byDay([
    shot('B.JPG', '2026-12-26 10:00:00'),
    shot('A.JPG', '2026-07-01 00:00:01'),
    shot('A.RAF', '2026-06-30 23:59:59', 'new', 'raf'),
  ]).flatMap((d) => d.cells);
  expect(byMonth(cells, [v]).map((m) => [m.id, m.cells.length, m.files.map((f) => f.name)])).toEqual([
    ['2026-06', 1, ['A.JPG', 'A.RAF']],
    ['2026-07', 0, ['C.MOV']],
    ['2026-12', 1, ['B.JPG']],
  ]);
  expect(monthName('2026-06')).toBe('June 2026');
  expect(today(new Date(2026, 0, 5))).toBe('2026-01-05');
});

test('names', () => {
  expect(folderName('2026-12-26', ' night market ')).toBe('2026-12-26_night_market');
  expect(folderName('2026-12-26', '')).toBe('2026-12-26');
  expect(folderName('', '../x/y')).toBe('x_y');
  expect(dayName('2026-12-26', new Date('2026-12-27'))).toBe('Saturday, December 26');
  expect(dayName('2024-12-26', new Date('2026-12-27'))).toBe('Thursday, December 26, 2024');
});
