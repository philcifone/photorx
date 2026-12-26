import { describe, expect, it } from 'vitest';
import { choose, keepShown, sweep, type Choose, exportsSelection } from './select';

const ids = [10, 11, 12, 13, 14];
const tap: Choose = { touch: true, toggle: false, range: false };
const click: Choose = { touch: false, toggle: false, range: false };
const ctrl: Choose = { ...click, toggle: true };
const shift: Choose = { ...click, range: true };
const set = (r: ReturnType<typeof choose>) => ('selected' in r ? [...r.selected].sort() : r);

describe('choosing in the grid by touch', () => {
  it('opens a photo with a tap, selected or not', () => {
    expect(choose(ids, new Set(), null, 1, tap)).toEqual({ open: 1 });
    expect(choose(ids, new Set([11]), 1, 1, tap)).toEqual({ open: 1 });
  });
});

describe('choosing in select mode', () => {
  it('adds and removes a photo with each tap', () => {
    expect(set(choose(ids, new Set([11]), 1, 3, tap, true))).toEqual([11, 13]);
    expect(set(choose(ids, new Set([11, 13]), 3, 1, tap, true))).toEqual([13]);
  });
  it('ends empty, with no anchor, when the last one goes', () => {
    expect(choose(ids, new Set([12]), 2, 2, tap, true)).toEqual({ selected: new Set(), anchor: null });
  });
  it('toggles with a plain click too, and still adds a run with Shift', () => {
    expect(set(choose(ids, new Set([11]), 1, 3, click, true))).toEqual([11, 13]);
    expect(set(choose(ids, new Set([11]), 1, 3, shift, true))).toEqual([11, 12, 13]);
  });
});

describe('choosing in the grid by mouse', () => {
  it('selects one photo with a click', () => {
    expect(set(choose(ids, new Set([11, 13]), 3, 4, click))).toEqual([14]);
  });
  it('opens the only selected photo on a second click (a double click)', () => {
    expect(choose(ids, new Set([12]), 2, 2, click)).toEqual({ open: 2 });
  });
  it('narrows to one, not opens, a click on one of several', () => {
    expect(set(choose(ids, new Set([11, 12]), 2, 2, click))).toEqual([12]);
  });
  it('adds and removes one with Ctrl', () => {
    expect(set(choose(ids, new Set([11]), 1, 3, ctrl))).toEqual([11, 13]);
    expect(set(choose(ids, new Set([11, 13]), 3, 1, ctrl))).toEqual([13]);
  });
  it('adds a run with Shift, either way, keeping the anchor', () => {
    expect(choose(ids, new Set([11]), 1, 3, shift)).toEqual({ selected: new Set([11, 12, 13]), anchor: 1 });
    expect(set(choose(ids, new Set([13]), 3, 0, shift))).toEqual([10, 11, 12, 13]);
  });
  it('takes a selected photo out with Shift, keeping the anchor', () => {
    expect(choose(ids, new Set([11, 12, 13]), 1, 2, shift)).toEqual({ selected: new Set([11, 13]), anchor: 1 });
    // In select mode too; the last one out ends it.
    expect(choose(ids, new Set([12]), 2, 2, shift, true)).toEqual({ selected: new Set(), anchor: null });
  });
  it('treats Shift with no anchor as a click', () => {
    expect(set(choose(ids, new Set(), null, 2, shift))).toEqual([12]);
  });
});

describe('keeping the selection to the grid', () => {
  it('drops photos no longer shown', () => {
    expect([...keepShown(new Set([10, 99, 12]), ids)]).toEqual([10, 12]);
  });
});

describe('sweeping across the grid', () => {
  it('selects the run between two cells, either way round', () => {
    expect([...sweep(ids, new Set(), 1, 3)].sort()).toEqual([11, 12, 13]);
    expect([...sweep(ids, new Set(), 3, 1)].sort()).toEqual([11, 12, 13]);
    expect([...sweep(ids, new Set(), 2, 2)]).toEqual([12]);
  });
  it('adds to what was selected before, and keeps to the grid', () => {
    expect([...sweep(ids, new Set([10]), 3, 9)].sort()).toEqual([10, 13, 14]);
  });
});

describe('with the bottom bar open', () => {
  const tap = { touch: true, toggle: false, range: false };
  it('shows a tapped photo there, and opens it on a second tap', () => {
    expect(choose(ids, new Set([10]), 0, 2, tap, false, true)).toEqual({ selected: new Set([12]), anchor: 2 });
    expect(choose(ids, new Set([12]), 2, 2, tap, false, true)).toEqual({ open: 2 });
    expect(choose(ids, new Set([10]), 0, 2, tap)).toEqual({ open: 2 });
  });
});

describe('exportsSelection', () => {
  it('takes several selected, in select mode or not', () => {
    expect(exportsSelection(10, false)).toBe(true);
    expect(exportsSelection(10, true)).toBe(true);
    expect(exportsSelection(1, true)).toBe(true);
  });

  it('takes the whole view with nothing chosen, or only the ring of the last click', () => {
    expect(exportsSelection(0, false)).toBe(false);
    expect(exportsSelection(1, false)).toBe(false);
  });
});
