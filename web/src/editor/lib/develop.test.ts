import { describe, expect, it } from 'vitest';
import { describeDevelop } from './develop';

describe('describeDevelop', () => {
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
