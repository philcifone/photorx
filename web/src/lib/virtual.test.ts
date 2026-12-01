import { describe, expect, it } from 'vitest';
import { columnsFor, visibleRows } from './virtual';

describe('virtual grid', () => {
  it('columns', () => {
    expect(columnsFor(0)).toBe(1);
    expect(columnsFor(390)).toBe(3);
    expect(columnsFor(1020)).toBe(6);
    expect(columnsFor(1050)).toBe(7);
  });

  it('rows in view plus overscan', () => {
    // 100 rows of 200 px, a 1000 px view scrolled to row 10.
    expect(visibleRows(2000, 1000, 200, 100, 3)).toEqual({ start: 7, end: 18 });
    // At the top.
    expect(visibleRows(0, 1000, 200, 100, 3)).toEqual({ start: 0, end: 8 });
    // Grid starts below the view's top (subfolders above it).
    expect(visibleRows(-300, 1000, 200, 100, 3)).toEqual({ start: 0, end: 7 });
    // At the end.
    expect(visibleRows(19500, 1000, 200, 100, 3)).toEqual({ start: 94, end: 100 });
    // Nothing measured yet: draw one row so it can be measured.
    expect(visibleRows(0, 1000, 0, 100, 3)).toEqual({ start: 0, end: 1 });
  });
});
