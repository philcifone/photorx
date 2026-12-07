import { describe, expect, it } from 'vitest';
import { DEFAULT_LAYOUT, convertMargin, length, photoBox, readLayout } from './sheet';

describe('contact sheet layout', () => {
  it('works out the photo box as the server does', () => {
    // Letter, 4 x 5, half an inch, names, a heading (sheet.rs's test).
    const b = photoBox(DEFAULT_LAYOUT, true)!;
    expect(b.w).toBeCloseTo((612 - 72 - 24) / 4);
    expect(b.h).toBeCloseTo((792 - 72 - 28 - 16 - 32) / 5 - 12);
    expect(length(b.w, 'in')).toBe('1.79 in');
    // A subheading takes its own room under the heading.
    const both = photoBox(DEFAULT_LAYOUT, true, true)!;
    expect(both.h).toBeCloseTo(b.h - 18 / 5);
  });

  it('refuses a layout with no room for a photo', () => {
    expect(photoBox({ ...DEFAULT_LAYOUT, columns: 12, margin: 2 }, true)).toBeNull();
  });

  it('turns the margin from one unit to the other', () => {
    expect(convertMargin(0.5, 'in', 'mm')).toBe(13);
    expect(convertMargin(13, 'mm', 'in')).toBe(0.5);
    expect(convertMargin(10, 'mm', 'mm')).toBe(10);
  });

  it('reads a remembered layout, keeping what is sound', () => {
    expect(readLayout(null)).toEqual(DEFAULT_LAYOUT);
    expect(readLayout('not json')).toEqual(DEFAULT_LAYOUT);
    const l = readLayout(JSON.stringify({ paper: 'a4', columns: 99, unit: 'mm', margin: 10 }));
    expect(l).toMatchObject({ paper: 'a4', columns: 4, unit: 'mm', margin: 10 });
    // The default margin, in the unit remembered.
    expect(readLayout(JSON.stringify({ unit: 'mm', margin: -1 })).margin).toBe(13);
    // A font this version does not know falls back to the default.
    const f = readLayout(JSON.stringify({ headingFont: 'inter', subheadingFont: 'comic-sans' }));
    expect(f).toMatchObject({ headingFont: 'inter', subheadingFont: 'outfit' });
  });
});
