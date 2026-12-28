import { describe, expect, it } from 'vitest';
import { TONERS, toned, tonerOf } from './toners';

const SEPIA = TONERS[2].set;

describe("Toning's keys", () => {
  it('knows the toner the sliders stand at', () => {
    expect(tonerOf([254, 74, 236, 32])).toBe('cyanotype');
    expect(tonerOf([254, 70, 236, 32])).toBe(null);
    expect(tonerOf([100, 0, 5, 0])).toBe('none'); // no color, whatever the hues
  });

  // The same values as toning.rs's test.
  it('tones a gray as the step does', () => {
    expect(toned(60, SEPIA)).toEqual([82, 52, 36]);
    expect(toned(120, SEPIA)).toEqual([142, 113, 96]);
    expect(toned(200, SEPIA, 0, 'cream')).toEqual([219, 188, 158]);
  });
});
