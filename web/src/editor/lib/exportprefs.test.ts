import { describe, expect, it } from 'vitest';
import { DEFAULT_PREFS, cleanPrefs, isLossy, optionsOf } from './exportprefs';

describe('export settings', () => {
  it('cleans what storage held', () => {
    expect(cleanPrefs(null)).toEqual(DEFAULT_PREFS);
    expect(cleanPrefs({ format: 'tiff', kind: 'picture', avifSpeed: 40, webpQuality: 33.4, webpLossless: 'yes' })).toEqual({
      ...DEFAULT_PREFS,
      avifSpeed: 10,
      webpQuality: 33,
    });
  });

  it('remembers where files go on this device', () => {
    expect(DEFAULT_PREFS.place).toBe('device');
    expect(cleanPrefs({ place: 'server', setlist: true })).toEqual({ ...DEFAULT_PREFS, place: 'server', setlist: true });
    expect(cleanPrefs({ place: 'moon' }).place).toBe('device');
  });

  it('sends only what applies to the format', () => {
    const p = { ...DEFAULT_PREFS, jpegQuality: 80, webpQuality: 70, avifQuality: 50, avifSpeed: 9 };
    expect(optionsOf(p, 'tiff')).toEqual({ format: 'tiff' });
    expect(optionsOf(p, 'dng')).toEqual({ format: 'dng' });
    expect(optionsOf(p, 'jpeg')).toEqual({ format: 'jpeg', quality: 80 });
    expect(optionsOf(p, 'webp')).toEqual({ format: 'webp', quality: 70 });
    expect(optionsOf({ ...p, webpLossless: true }, 'webp')).toEqual({ format: 'webp', lossless: true });
    expect(optionsOf(p, 'avif')).toEqual({ format: 'avif', quality: 50, speed: 9 });
  });

  it('knows which settings lose detail', () => {
    expect(isLossy(DEFAULT_PREFS, 'png')).toBe(false);
    expect(isLossy(DEFAULT_PREFS, 'dng')).toBe(false);
    expect(isLossy({ ...DEFAULT_PREFS, webpLossless: true }, 'webp')).toBe(false);
    expect(isLossy(DEFAULT_PREFS, 'webp')).toBe(true);
    expect(isLossy(DEFAULT_PREFS, 'avif')).toBe(true);
  });
});

describe('location (photoRx D-87)', () => {
  it('is off unless turned on, and goes wherever metadata goes', () => {
    expect(DEFAULT_PREFS.location).toBe(false);
    expect(cleanPrefs({ location: 'yes' }).location).toBe(false);
    expect(cleanPrefs({ location: true }).location).toBe(true);
    const on = { ...DEFAULT_PREFS, location: true };
    expect(optionsOf(on, 'jpeg')).toEqual({ format: 'jpeg', quality: 95, location: true });
    expect(optionsOf(on, 'png')).toEqual({ format: 'png', location: true });
    expect(optionsOf(on, 'tiff')).toEqual({ format: 'tiff', location: true });
    // The same switch for DNG and projects; WebP and AVIF carry none.
    expect(optionsOf(on, 'dng')).toEqual({ format: 'dng', location: true });
    expect(optionsOf(on, 'phrx')).toEqual({ format: 'phrx', location: true });
    expect(optionsOf(on, 'webp')).toEqual({ format: 'webp', quality: 90 });
    expect(optionsOf(DEFAULT_PREFS, 'dng')).toEqual({ format: 'dng' });
    expect(optionsOf(DEFAULT_PREFS, 'jpeg')).toEqual({ format: 'jpeg', quality: 95 });
  });
});

describe('project exports', () => {
  it('send no encoder settings', () => {
    expect(optionsOf({ ...DEFAULT_PREFS, jpegQuality: 50 }, 'phrx')).toEqual({ format: 'phrx' });
    expect(isLossy(DEFAULT_PREFS, 'phrx')).toBe(false);
  });
});
