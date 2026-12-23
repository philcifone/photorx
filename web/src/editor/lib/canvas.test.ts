// photoRx: copied from glitchRx 0.5.0's lib/canvas.test.ts, the crop tests.
import { describe, expect, it } from 'vitest';
import { CROP_RATIOS, cropRect, ratioLabel, ratioSize, ratioValue, validCrop } from './canvas';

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

  it('fits a ratio in whole pixels', () => {
    // 1:1 is square to the pixel, whatever the photo's shape.
    expect(ratioSize(1, 3001, 2003)).toEqual({ w: 2003, h: 2003 });
    expect(ratioSize(1, 2942.6, 4000)).toEqual({ w: 2942, h: 2942 });
    // The photo's own ratio is the whole photo, though H * (W / H) can fall
    // just short of W.
    for (let w = 1000; w < 1200; w++) {
      for (let h = 700; h < 800; h++) expect(ratioSize(w / h, w, h)).toEqual({ w, h });
    }
    // The others: inside the photo, and within half a pixel of the ratio.
    for (const rr of [5 / 4, 4 / 5, 16 / 9, 9 / 16]) {
      const { w, h } = ratioSize(rr, 3001, 2003);
      expect(Number.isInteger(w) && Number.isInteger(h)).toBe(true);
      expect(w <= 3001 && h <= 2003).toBe(true);
      expect(Math.abs(w / rr - h)).toBeLessThanOrEqual(0.5);
    }
  });

  it('keeps a whole-pixel frame through shares and back', () => {
    // As the crop screen stores it: shares, rounded to 6 places.
    const r6 = (v: number) => Math.round(v * 1e6) / 1e6;
    const [W, H] = [3001, 2003];
    for (let x = 0; x < W - 1201; x += 7) {
      const c = { x: r6(x / W), y: r6(3 / H), w: r6(1201 / W), h: r6(1201 / H) };
      expect(cropRect(c, W, H)).toEqual({ x, y: 3, w: 1201, h: 1201 });
    }
  });
});
