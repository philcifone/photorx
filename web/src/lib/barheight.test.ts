import { describe, expect, it } from 'vitest';
import { ABOVE, MIN, savedShare, shareOf } from './barheight';

describe("the editor's opened bar", () => {
  it('is the share it was dragged to', () => {
    expect(shareOf(300, 600)).toBe(0.5);
  });
  it('stays tall enough to use, and leaves some of the photo', () => {
    expect(shareOf(10, 600) * 600).toBeCloseTo(MIN);
    expect(shareOf(9999, 600) * 600).toBeCloseTo(600 - ABOVE);
  });
  it('keeps its least height in a very short window', () => {
    expect(shareOf(9999, 300) * 300).toBeCloseTo(MIN);
  });
  it('is two fifths at first, and with no room to measure', () => {
    expect(savedShare()).toBe(0.4);
    expect(shareOf(200, 0)).toBe(0.4);
  });
});
