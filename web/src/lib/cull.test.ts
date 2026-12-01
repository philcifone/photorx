import { describe, expect, it } from 'vitest';
import { keyAction } from './cull';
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
