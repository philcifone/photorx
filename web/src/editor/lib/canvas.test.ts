// photoRx: copied from glitchRx 0.5.0's lib/canvas.test.ts, the crop tests.
import { describe, expect, it } from 'vitest';
import { CROP_RATIOS, cropRect, ratioLabel, ratioValue, validCrop } from './canvas';

describe('crop', () => {
  it('crops like the server', () => {
    expect(cropRect({ x: 0.1, y: 0.25, w: 0.5, h: 0.5 }, 480, 320)).toEqual({ x: 48, y: 80, w: 240, h: 160 });
    expect(cropRect({ x: 0.999, y: 0, w: 0.0001, h: 1 }, 100, 10)).toEqual({ x: 99, y: 0, w: 1, h: 10 });
    expect(cropRect(undefined, 30, 20)).toEqual({ x: 0, y: 0, w: 30, h: 20 });
  });

  it('turns ratios with the orientation', () => {
    const r54 = CROP_RATIOS.find((c) => c.id === '5:4')!.sides;
    expect(ratioLabel(r54, true)).toBe('4:5');
    expect(ratioLabel(r54, false)).toBe('5:4');
    expect(ratioValue(r54, true, 1.5)).toBeCloseTo(0.8);
    expect(ratioValue([0, 0], true, 1.5)).toBe(1.5);
    expect(ratioValue(null, false, 1.5)).toBeNull();
  });

  // photoRx: a saved crop is checked before it is used.
  it('takes only a crop inside the photo', () => {
    expect(validCrop({ x: 0.1, y: 0, w: 0.9, h: 1 })).toBe(true);
    expect(validCrop({ x: 0.5, y: 0, w: 0.6, h: 1 })).toBe(false);
    expect(validCrop({ x: 0, y: 0, w: 0, h: 1 })).toBe(false);
    expect(validCrop(null)).toBe(false);
  });
});
