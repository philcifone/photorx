import { describe, expect, it } from 'vitest';
import { remember, UNDO_LIMIT, type UndoStep } from './undo';

const d = (flag: -1 | 0 | 1, rating = 0) => ({ flag, rating, color: null });

describe('undo steps', () => {
  it('remembers real changes, newest last', () => {
    let s: UndoStep[] = [];
    s = remember(s, { id: 1, before: d(0) }, d(1));
    s = remember(s, { id: 2, before: d(0) }, d(0, 3));
    expect(s.map((x) => x.id)).toEqual([1, 2]);
  });
  it('skips a change that changed nothing', () => {
    expect(remember([], { id: 1, before: d(1) }, d(1))).toEqual([]);
  });
  it('remembers a stack whose other file did change', () => {
    const step = { id: 1, before: d(1), also: [{ id: 2, before: d(0) }] };
    expect(remember([], step, d(1))).toEqual([step]);
  });
  it('remembers a keyword change on some photos, not one on none', () => {
    const on = { id: 1, before: d(0), keyword: { path: 'museum', added: true, ids: [1, 2] } };
    expect(remember([], on, d(0))).toEqual([on]);
    const none = { id: 1, before: d(0), keyword: { path: 'museum', added: true, ids: [] } };
    expect(remember([], none, d(0))).toEqual([]);
  });
  it('remembers turned photos, though no decision changed, and not a turn of none', () => {
    const turned = { id: 1, before: d(0), edits: [{ id: 1, before: { recipe: null, state: null, updated_at: null }, edited: 5 }] };
    expect(remember([], turned, d(0))).toEqual([turned]);
    expect(remember([], { id: 1, before: d(0), edits: [] }, d(0))).toEqual([]);
  });
  it('keeps only the newest steps', () => {
    let s: UndoStep[] = [];
    for (let i = 0; i < UNDO_LIMIT + 5; i++) s = remember(s, { id: i, before: d(0) }, d(1));
    expect(s.length).toBe(UNDO_LIMIT);
    expect(s[0].id).toBe(5);
  });
});
