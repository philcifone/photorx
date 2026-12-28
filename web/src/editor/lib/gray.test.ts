import { describe, expect, it } from 'vitest';
import { ABOVE_GRAY, colorless, grayAt, leavesGray } from './gray';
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

  describe('says which tools have no color left', () => {
    const s = (uid: string, effect: string, params: Record<string, string> = {}, group?: string) =>
      ({ ...step(effect, params), uid, ...(group ? { group } : {}) }) as StepState;
    const says = (steps: StepState[], groups: object[] = [], photo = false, jams?: StepState[]) =>
      Object.fromEntries(
        colorless({ steps, groups: groups as never, ...(jams ? { smush: { jams } as never } : {}) }, (x) => x.enabled, photo, (x) => x.effect),
      );
    const gray = s('g', 'graymix');

    it('below the step that took it out, and nowhere else', () => {
      expect(says([s('v', 'vibrance'), gray])).toEqual({});
      expect(says([s('a', 'curves'), gray, s('p', 'print'), s('v', 'vibrance')])).toEqual({ v: { by: 'graymix', to: 1 } });
      expect(says([{ ...gray, enabled: false }, s('v', 'vibrance')])).toEqual({});
      expect(says([gray, { ...s('v', 'vibrance'), enabled: false }])).toEqual({});
    });

    it('not when the tool does something to grays, or color came back', () => {
      for (const id of ['whitebalance', 'balance', 'neutralseq', 'toning']) expect(says([gray, s('x', id)])).toEqual({});
      expect(says([gray, s('x', 'hsl', { lightness: '20' }), s('y', 'channelmixer', { grays: 'free' })])).toEqual({});
      expect(says([gray, s('t', 'toning'), s('v', 'vibrance')])).toEqual({});
      expect(says([gray, s('c', 'curves', { blue_points: '0:9/255:255' }), s('v', 'vibrance')])).toEqual({});
    });

    it('across groups, moving a step only where that is simple', () => {
      const inG = [s('c', 'curves', {}, 'G'), { ...gray, group: 'G' }];
      const G = { id: 'G', name: 'Plain Gray' };
      expect(says([...inG, s('v', 'vibrance')], [G])).toEqual({ v: { by: 'Plain Gray', to: 0 } });
      expect(says([...inG, s('v', 'vibrance', {}, 'G')], [G])).toEqual({ v: { by: 'graymix', to: 1 } });
      expect(says([...inG, s('v', 'vibrance', {}, 'H')], [G, { id: 'H', name: 'H' }])).toEqual({ v: { by: 'Plain Gray' } });
      // Half a group lets the color through, below it but not inside.
      const half = { ...G, opacity: 0.5 };
      expect(says([...inG, s('v', 'vibrance')], [half])).toEqual({});
      expect(says([...inG, s('v', 'vibrance', {}, 'G')], [half])).toEqual({ v: { by: 'graymix', to: 1 } });
    });

    it('with nowhere to move it: a gray photo, a second Gray Mix, smushed steps', () => {
      expect(says([s('v', 'vibrance')], [], true)).toEqual({ v: {} });
      expect(says([gray, s('h', 'graymix')])).toEqual({ h: { by: 'graymix' } });
      expect(says([s('v', 'vibrance')], [], false, [gray])).toEqual({ v: { by: 'graymix' } });
    });
  });
});
