import { describe, expect, it } from 'vitest';
import { doubleTapPatch, keyAction, keyFor, stampFor } from './cull';
import type { Decision } from './api';

const none: Decision = { flag: 0, rating: 0, color: null };

describe('keyAction', () => {
  it('flags', () => {
    expect(keyAction('KeyP', false, none)).toEqual({ patch: { flag: 1 }, advance: false });
    expect(keyAction('KeyX', true, none)).toEqual({ patch: { flag: -1 }, advance: true });
    expect(keyAction('KeyU', false, none)?.patch).toEqual({ flag: 0 });
  });

  it('stars from the number row and the keypad, with Shift advancing', () => {
    expect(keyAction('Digit3', false, none)).toEqual({ patch: { rating: 3 }, advance: false });
    expect(keyAction('Numpad0', true, none)).toEqual({ patch: { rating: 0 }, advance: true });
  });

  it('colors toggle and never advance', () => {
    expect(keyAction('Digit8', false, none)).toEqual({ patch: { color: 'green' }, advance: false });
    const green: Decision = { ...none, color: 'green' };
    expect(keyAction('Digit8', false, green)?.patch).toEqual({ color: null });
    expect(keyAction('Digit6', true, none)).toEqual({ patch: { color: 'purple' }, advance: false });
    expect(keyAction('Digit7', true, none)).toBeNull();
  });

  it('ignores other keys', () => {
    expect(keyAction('KeyQ', false, none)).toBeNull();
    expect(keyAction('ArrowRight', false, none)).toBeNull();
  });
});

describe('keyFor and stampFor', () => {
  const none = { flag: 0, rating: 0, color: null } as const;
  it('names the key a change presses, the lit one when clearing', () => {
    expect(keyFor({ flag: 1 }, none)).toBe('pick');
    expect(keyFor({ flag: 0 }, { ...none, flag: -1 })).toBe('reject');
    expect(keyFor({ flag: 0 }, none)).toBeNull();
    expect(keyFor({ rating: 3 }, none)).toBe('star3');
    expect(keyFor({ rating: 0 }, { ...none, rating: 4 })).toBe('star4');
    expect(keyFor({ color: null }, { ...none, color: 'blue' })).toBe('color-blue');
  });
  it('stamps setting, not clearing', () => {
    expect(stampFor({ flag: 1 })).toEqual({ kind: 'pick' });
    expect(stampFor({ rating: 2 })).toEqual({ kind: 'stars', n: 2 });
    expect(stampFor({ color: 'green' })).toEqual({ kind: 'color', color: 'green' });
    expect(stampFor({ flag: 0 })).toBeNull();
    expect(stampFor({ rating: 0 })).toBeNull();
    expect(stampFor({ color: null })).toBeNull();
  });
});

describe('doubleTapPatch', () => {
  const d: Decision = { flag: 0, rating: 0, color: null };
  it('sets the chosen action, pressing its key', () => {
    expect(doubleTapPatch('pick', d)).toEqual({ patch: { flag: 1 }, key: 'pick' });
    expect(doubleTapPatch('star4', d)).toEqual({ patch: { rating: 4 }, key: 'star4' });
    expect(doubleTapPatch('green', d)).toEqual({ patch: { color: 'green' }, key: 'color-green' });
  });
  it('clears it when the photo already has it', () => {
    expect(doubleTapPatch('reject', { ...d, flag: -1 }).patch).toEqual({ flag: 0 });
    expect(doubleTapPatch('star4', { ...d, rating: 4 }).patch).toEqual({ rating: 0 });
    expect(doubleTapPatch('star2', { ...d, rating: 4 }).patch).toEqual({ rating: 2 });
    expect(doubleTapPatch('green', { ...d, color: 'green' }).patch).toEqual({ color: null });
  });
});
