import { describe, expect, it } from 'vitest';
import {
  MAX_POINTS,
  curveFn,
  curveWithPick,
  detailChange,
  detailShare,
  zoneGray,
  zoneStops,
  zoneUnder,
  hueChange,
  periodicFn,
  eqDb,
  eqSize,
  formatCurve,
  formatDb,
  formatSize,
  parseCurve,
  withPoint,
  withoutPoints,
} from './curve';

describe('eq curves', () => {
  it('runs from broad to fine across, and 128 is no change', () => {
    expect(eqSize(0)).toBe(4096);
    expect(eqSize(255)).toBeCloseTo(0.5, 10);
    expect(eqDb(128)).toBe(0);
    expect(eqDb(0)).toBe(-24);
    expect(formatSize(eqSize(196))).toBe('4.0');
    expect(formatDb(eqDb(208))).toBe('+15.0');
    expect(formatDb(0)).toBe('0.0');
  });
});

describe('curves', () => {
  it('reads and writes the core text form', () => {
    expect(parseCurve('0:0/64:52/192:204/255:255')).toEqual([
      [0, 0],
      [64, 52],
      [192, 204],
      [255, 255],
    ]);
    expect(
      formatCurve([
        [0, 10],
        [255, 200.4],
      ]),
    ).toBe('0:10/255:200');
    for (const bad of ['0:0', '0:0/0:5', '10:0/5:5', '0:0/256:1', '0:0,255:255', '']) {
      expect(parseCurve(bad)).toBeNull();
    }
  });

  it('passes through its points, rises with them, and is flat outside', () => {
    const p = parseCurve('20:10/50:150/60:155/230:240')!;
    const f = curveFn(p);
    for (const [x, y] of p) expect(f(x)).toBeCloseTo(y, 9);
    let last = -1;
    for (let x = 0; x <= 255; x += 0.5) {
      expect(f(x)).toBeGreaterThanOrEqual(last - 1e-9);
      last = f(x);
    }
    expect(f(0)).toBe(10);
    expect(f(255)).toBe(240);
  });
});

describe('adding and removing points', () => {
  const line = parseCurve('0:0/255:255')!;

  it('puts a tap near the line on it, leaving the shape alone', () => {
    const r = withPoint(line, [100, 108])!;
    expect(r.index).toBe(1);
    const [x, y] = r.pts[1];
    expect(y).toBe(x); // on the diagonal
    expect(Math.abs(x - 104)).toBeLessThanOrEqual(1); // the nearest spot, not straight down
  });

  it('puts a tap away from the line where it landed', () => {
    const r = withPoint(line, [100, 160])!;
    expect(r.pts).toEqual([
      [0, 0],
      [100, 160],
      [255, 255],
    ]);
  });

  it('finds the line beside a steep stretch', () => {
    // Nearly vertical from 120 to 130: a tap 8 to the side of it is on it.
    const steep = parseCurve('0:0/120:20/130:235/255:255')!;
    const r = withPoint(steep, [117, 128])!;
    const [x, y] = r.pts[r.index];
    expect(Math.abs(curveFn(steep)(x) - y)).toBeLessThanOrEqual(0.5);
  });

  it('refuses a second point at the same input, and past the limit', () => {
    expect(withPoint(line, [0, 120])).toBeNull();
    const full = Array.from({ length: MAX_POINTS }, (_, i) => [i * 17, i * 17] as [number, number]);
    expect(withPoint(full, [9, 200])).toBeNull();
  });

  it('removes several at once, keeping two at least', () => {
    const p = parseCurve('0:0/64:40/128:150/255:255')!;
    expect(withoutPoints(p, [1, 2])).toEqual([
      [0, 0],
      [255, 255],
    ]);
    expect(withoutPoints(p, [0, 1, 2])).toBeNull();
  });
});

describe('hue curves', () => {
  it('wrap round, meeting themselves at the seam without overshoot', () => {
    // As hue.rs's test: a point lifted near the right end.
    const f = periodicFn([
      [0, 128],
      [40, 128],
      [230, 200],
      [255, 128],
    ]);
    expect(f(230)).toBe(200);
    expect(Math.abs(f(0) - f(254.999))).toBeLessThan(0.01);
    for (let x = 0; x < 255; x += 0.1) {
      expect(f(x)).toBeGreaterThanOrEqual(127.99);
      expect(f(x)).toBeLessThanOrEqual(200.01);
    }
    // A point at 255 alone stands for 0; flat stays flat.
    expect(
      periodicFn([
        [60, 100],
        [255, 150],
      ])(0),
    ).toBe(150);
    const flat = periodicFn([
      [0, 128],
      [255, 128],
    ]);
    expect([0, 77, 254].map(flat)).toEqual([128, 128, 128]);
  });

  it('read their heights as people do', () => {
    expect(hueChange('hue', 128)).toBe('0\u00b0');
    expect(hueChange('hue', 0)).toBe('-60\u00b0');
    expect(hueChange('saturation', 192)).toBe('+50%');
    expect(hueChange('brightness', 0)).toBe('-50%');
    expect(hueChange('temperature', 192)).toBe('Warmer 50%');
    expect(hueChange('tint', 64)).toBe('Green 50%');
    expect(hueChange('tint', 128)).toBe('No change');
  });
});

describe('picking a color for a hue curve', () => {
  it('adds a point on the line, or leaves a near one', () => {
    const bump = '0:128/100:200/255:128';
    const f = periodicFn(parseCurve(bump)!);
    const next = curveWithPick(bump, 60, true)!;
    const p = parseCurve(next)!.find(([x]) => x === 60)!;
    expect(Math.abs(p[1] - f(60))).toBeLessThanOrEqual(0.5);
    // Within 3 of a point (round the circle for a hue): nothing new.
    expect(curveWithPick(bump, 102, true)).toBe(bump);
    expect(curveWithPick(bump, 253, true)).toBe(bump);
    // Along the brightness, no wrapping: 253 is a new place.
    expect(curveWithPick('0:128/255:128', 3, false)).toBe('0:128/255:128');
    expect(curveWithPick('0:128/255:128', 200, false)).toBe('0:128/200:128/255:128');
  });
});

describe('Zone EQ', () => {
  it('reads across as stops under white and up as stops of change', () => {
    expect(zoneUnder(255)).toBe(0);
    expect(zoneUnder(0)).toBe(8);
    expect(zoneStops(128)).toBe(0);
    expect(zoneStops(255)).toBe(2);
    expect(zoneStops(0)).toBe(-2);
    expect(hueChange('zones', 128)).toBe('No change');
    expect(hueChange('zones', 255)).toBe('+2.0 stops');
    expect(hueChange('zones', 64)).toBe('−1.0 stops');
  });

  it('shows white at white and a stop up as twice the light', () => {
    expect(zoneGray(255)).toBe('rgb(255 255 255)');
    // A stop under white, brightened a stop: white.
    expect(zoneGray(255 - 255 / 8, 1)).toBe('rgb(255 255 255)');
    // Middle gray (about 2.5 stops under) is near sRGB 118.
    const v = Number(zoneGray(255 * (1 - 2.47 / 8)).match(/\d+/)![0]);
    expect(Math.abs(v - 118)).toBeLessThanOrEqual(2);
  });
});

describe('Detail EQ', () => {
  it('runs from the largest size at the left to the finest at the right', () => {
    expect(detailShare(255)).toBeCloseTo(0.0008, 9);
    expect(detailShare(0)).toBeCloseTo(0.0008 * 128, 9);
    expect(detailChange(128)).toBe(0);
    expect(detailChange(255)).toBe(300);
    expect(detailChange(0)).toBe(-100);
    expect(hueChange('detail', 128)).toBe('No change');
    expect(hueChange('detail', 0)).toBe('Smoothed away');
    expect(hueChange('detail', 255)).toBe('+300%');
  });
});
