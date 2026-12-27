import { describe, expect, it } from 'vitest';
import { describeDevelop, developSet } from './develop';

describe('developSet', () => {
  it('is not set by the version alone, which every edit of a raw has', () => {
    expect(developSet(undefined)).toBe(false);
    expect(developSet({ version: 3 })).toBe(false);
    expect(developSet({ version: 3, blacks: -10 })).toBe(true);
  });
});

describe('describeDevelop', () => {
  it('says a color noise of 0, which is not the default', () => {
    expect(describeDevelop({ version: 4, color_noise: 0 })).toBe('color noise 0');
  });

  it('says as shot when nothing is set', () => {
    expect(describeDevelop({ version: 2 })).toBe('as shot');
  });

  it('lists what is set, signed where it runs both ways', () => {
    expect(describeDevelop({ version: 2, temperature: 4800, tint: 6, exposure: 0.7, highlights: -60, noise: 20 })).toBe(
      '4800 K, tint +6, +0.7 EV, highlights -60, noise 20',
    );
  });

  it("turns version 1's highlights round", () => {
    expect(describeDevelop({ highlights: 40 })).toBe('highlights -40');
  });
});
