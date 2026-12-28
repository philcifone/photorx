import { describe, expect, it } from 'vitest';
import { COLOR_TOOLS, leavesGray } from './gray';
import type { StepState } from './types';

const step = (effect: string, params: Record<string, string> = {}, mask?: unknown) =>
  ({ uid: 'a', effect, seed: '1', params, enabled: true, mask }) as StepState;

describe('a photo that is gray', () => {
  it('is left so by Gray Mix, or a saturation drained all the way', () => {
    expect(leavesGray(step('graymix'))).toBe(true);
    expect(leavesGray(step('vibrance', { saturation: '-100' }))).toBe(true);
    expect(leavesGray(step('hsl', { saturation: '-100' }))).toBe(true);
    expect(leavesGray(step('hsl', { saturation: '-90' }))).toBe(false);
    expect(leavesGray(step('print'))).toBe(false);
  });

  it('is not when the step covers only some of it', () => {
    expect(leavesGray(step('graymix', { opacity: '0.5' }))).toBe(false);
    expect(leavesGray(step('graymix', {}, { ops: [] }))).toBe(false);
    expect(leavesGray(step('graymix', {}, { ops: [], off: true }))).toBe(true);
  });

  it('keeps what works on light', () => {
    for (const id of ['print', 'toning', 'grain', 'curves', 'zoneeq', 'invert']) expect(COLOR_TOOLS.has(id)).toBe(false);
  });
});
