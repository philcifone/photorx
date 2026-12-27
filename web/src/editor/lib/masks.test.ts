// Every mask is one of the photo's (Masks), whoever asked for it.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { StepState } from './types';

vi.mock('./api', async (original) => {
  // Nothing here waits on the server.
  const never = () => new Promise(() => {});
  const real = await original<Record<string, unknown>>();
  return Object.fromEntries(Object.entries(real).map(([k, v]) => [k, typeof v === 'function' && k !== 'ApiError' ? never : v]));
});

const { App } = await import('./app.svelte');
const step = (uid: string, effect: string, more: Partial<StepState> = {}): StepState => ({ uid, effect, params: {}, seed: '1', enabled: true, ...more }) as StepState;
const uses = (mask: number) => ({ op: [{ shape: 'mask' as const, mode: 'add' as const, mask }] });
const rect = { shape: 'rect' as const, mode: 'add' as const, center: [0.5, 0.5] as [number, number], size: [0.2, 0.2] as [number, number] };
const range = { shape: 'brightness' as const, mode: 'add' as const, low: 0, high: 1, soft: 0 };

let app: InstanceType<typeof App>;
const names = () => (app.recipe.masks ?? []).map((m) => m.name);
beforeEach(() => {
  app = new App();
  app.recipe.steps = [step('a', 'exposure'), step('b', 'vibrance')];
  app.changed();
});

describe('a mask made for a step', () => {
  it('goes into Masks under its name, on that step, and opens', () => {
    app.addComponent('a', 'rect');
    expect(names()).toEqual([app.stepName(app.recipe.steps[0])]);
    expect(app.recipe.steps[0].mask).toEqual(uses(1));
    expect(app.maskTarget).toMatchObject({ listed: true, number: 1, on: names(), from: { id: 'a' } });
    app.addComponent('a', 'ellipse');
    expect(app.recipe.masks![0].op!.map((o) => o.shape)).toEqual(['rect', 'ellipse']);
  });

  it('is gone with the first part undone, and when nothing was drawn', () => {
    app.addComponent('a', 'rect');
    app.undo();
    expect([app.masking, names(), app.recipe.steps[0].mask]).toEqual([null, [], undefined]);
    app.addComponent('a', 'brush');
    app.stopMasking();
    expect([names(), app.recipe.steps[0].mask]).toEqual([[], undefined]);
  });

  it('is shared by a duplicate and by a step that takes it', () => {
    app.addComponent('a', 'rect');
    app.stopMasking();
    app.duplicateStep('a');
    app.addComponent('b', { shape: 'mask', mode: 'add', mask: 1 });
    expect(app.masking).toBeNull();
    expect(app.recipe.steps.map((s) => s.mask)).toEqual([uses(1), uses(1), uses(1)]);
  });

  it('stays in Masks when the step goes', () => {
    app.addComponent('a', 'rect');
    app.removeSteps(['a']);
    expect(app.masking).toBeNull();
    expect(names()).toHaveLength(1);
  });

  it('emptied while two steps use it, shows nowhere, not everywhere', () => {
    app.addComponent('a', 'rect');
    app.addComponent('b', { shape: 'mask', mode: 'add', mask: 1 });
    app.selectComponent('a', 0);
    app.removeMaskOps(app.masking!, [0]);
    app.stopMasking();
    expect(app.recipe.steps.map((s) => s.mask)).toEqual([uses(1), uses(1)]);
  });
});

it('emptied on its one step, it is gone from both', () => {
  app.addComponent('a', 'rect');
  app.removeMaskOps(app.masking!, [0]);
  expect([app.masking, names(), app.recipe.steps[0].mask]).toEqual([null, [], undefined]);
});

describe('a mask on two steps', () => {
  beforeEach(() => {
    app.addComponent('a', 'rect');
    app.stopMasking();
    app.addComponent('b', { shape: 'mask', mode: 'add', mask: 1 });
    app.selectComponent('b', 0);
  });

  it('is renamed for both by Done', () => {
    app.maskDraft = 'Cab';
    app.stopMasking();
    expect(names()).toEqual(['Cab']);
    expect(app.recipe.steps.map((s) => s.mask)).toEqual([uses(1), uses(1)]);
  });

  it('is split off for the step it was opened from', () => {
    app.maskDraft = 'Cab';
    app.splitMask();
    expect(names()[1]).toBe('Cab');
    expect(app.recipe.steps.map((s) => s.mask)).toEqual([uses(1), uses(2)]);
    expect(app.maskTarget).toMatchObject({ name: 'Cab', from: { id: 'b' } });
    expect(app.maskTarget!.on).toHaveLength(1);
  });

  it('comes off one, and is deleted only when nothing uses it', () => {
    app.takeOffMask('b', true);
    expect([app.recipe.steps[1].mask, names().length]).toEqual([undefined, 1]);
    app.takeOffMask('a', true);
    expect([app.recipe.steps[0].mask, names().length]).toEqual([undefined, 0]);
  });
});

describe("a step's own mask, from an older edit", () => {
  it('joins Masks when it is opened, switched off or not', () => {
    app.recipe.steps[0].mask = { off: true, invert: true, op: [{ ...rect, mode: 'subtract' }] };
    app.selectComponent('a', 0);
    expect(app.recipe.masks).toEqual([{ name: names()[0], invert: true, op: [{ ...rect, mode: 'subtract' }] }]);
    expect(app.recipe.steps[0].mask).toEqual({ off: true, ...uses(1) });
  });

  it('stays its own while it reads the picture at its step', () => {
    app.recipe.steps[0].mask = { op: [range] };
    app.selectComponent('a', 0);
    expect([app.masking, names()]).toEqual(['a', []]);
  });
});

describe('the Masks card', () => {
  it('is out with the first mask, or when asked for', () => {
    app.setTool({ list: false });
    expect(app.maskListOpen).toBe(false);
    app.toggleMaskList();
    expect(app.maskListOpen).toBe(true);
    app.toggleMaskList();
    app.addComponent('a', 'rect');
    expect(app.maskListOpen).toBe(true);
  });
});
