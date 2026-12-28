import { describe, expect, it } from 'vitest';
import { ABOVE_GRAY, grayAt, leavesGray } from './gray';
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

  it('says where a color tool still has color to change', () => {
    const at = (steps: StepState[], groups: object[] = []) => {
      const g = grayAt({ steps, groups: groups as never }, (s) => s.enabled);
      return g && [g.at, g.group ?? g.step.effect];
    };
    const a = { ...step('curves'), uid: 'a' };
    const gray = { ...step('graymix'), uid: 'g' };
    expect(at([a])).toBeNull();
    expect(at([a, gray, step('print')])).toEqual([1, 'graymix']);
    expect(at([a, { ...gray, enabled: false }])).toBeNull();
    // In a group, above all of it; not when the group shows only partly.
    const inside = [a, { ...step('curves'), uid: 'c', group: 'G' }, { ...gray, group: 'G' }];
    expect(at(inside, [{ id: 'G', name: 'Plain Gray' }])).toEqual([1, 'Plain Gray']);
    expect(at(inside, [{ id: 'G', name: 'Plain Gray', opacity: 0.5 }])).toBeNull();
  });

  it('leaves alone the tools that work on a gray photo', () => {
    for (const id of ['print', 'toning', 'curves', 'balance', 'neutralseq', 'graymix']) expect(ABOVE_GRAY.has(id)).toBe(false);
  });
});
