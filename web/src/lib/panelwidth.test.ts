import { describe, expect, it } from 'vitest';
import { clampWidth, FOLDERS, STEPS } from './panelwidth';

describe('a side panel’s width', () => {
  it('stays inside its limits and leaves the photo room', () => {
    expect(clampWidth(STEPS, 100, 1600)).toBe(STEPS.min);
    expect(clampWidth(STEPS, 5000, 2400)).toBe(STEPS.max);
    expect(clampWidth(STEPS, 700, 1000)).toBe(640);
    expect(clampWidth(STEPS, 500.4, 1600)).toBe(500);
    // A narrow window still allows the least width.
    expect(clampWidth(STEPS, 500, 600)).toBe(STEPS.min);
  });
  it('has its own limits for the folder list', () => {
    expect(clampWidth(FOLDERS, 100, 1600)).toBe(FOLDERS.min);
    expect(clampWidth(FOLDERS, 5000, 2400)).toBe(FOLDERS.max);
    expect(clampWidth(FOLDERS, 600, 874)).toBe(514);
  });
});
