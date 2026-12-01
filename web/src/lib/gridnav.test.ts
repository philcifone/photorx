import { describe, expect, it } from 'vitest';
import { moveCursor } from './gridnav';

// A grid of 10 photos in 4 columns:
//  0 1 2 3
//  4 5 6 7
//  8 9
describe('grid highlight', () => {
  const m = (key: string, cursor: number | null) => moveCursor(key, cursor, 10, 4, 4);

  it('the first key lands on the first photo in view', () => {
    expect(m('ArrowRight', null)).toBe(4);
    expect(m('ArrowDown', null)).toBe(4);
    expect(moveCursor('ArrowLeft', null, 10, 4, 99)).toBe(9);
  });

  it('moves by one and by a row', () => {
    expect(m('ArrowRight', 5)).toBe(6);
    expect(m('ArrowLeft', 5)).toBe(4);
    expect(m('ArrowDown', 1)).toBe(5);
    expect(m('ArrowUp', 5)).toBe(1);
  });

  it('stops at the ends', () => {
    expect(m('ArrowLeft', 0)).toBe(0);
    expect(m('ArrowRight', 9)).toBe(9);
    expect(m('ArrowUp', 2)).toBe(2);
    expect(m('ArrowDown', 9)).toBe(9);
  });

  it('down into a short last row goes to its end', () => {
    expect(m('ArrowDown', 7)).toBe(9);
    expect(m('ArrowDown', 5)).toBe(9);
  });

  it('Home and End', () => {
    expect(m('Home', 6)).toBe(0);
    expect(m('End', 2)).toBe(9);
  });

  it('other keys and empty folders do nothing', () => {
    expect(m('KeyP', 3)).toBeNull();
    expect(moveCursor('ArrowRight', null, 0, 4, 0)).toBeNull();
  });
});
