import { describe, expect, it } from 'vitest';
import { OWN, SHELVES, asLook, caution, forLook, isOwnName, keyOf, lookGroup, withLook } from './looks';
import type { JamGroup, RecipeState, StepState } from './types';

const step = (uid: string, effect = 'curves', more: Partial<StepState> = {}): StepState => ({ uid, effect, seed: '1', params: {}, enabled: true, ...more });
const recipe = (steps: StepState[], groups: JamGroup[] = []) => ({ encoding: 'u8', channels: 3, steps, groups }) as RecipeState;
const mine = (name: string, opacity = 1) => asLook({ name, opacity, steps: [] });
const order = (r: RecipeState) => r.steps.map((s) => s.uid).join('');

describe('looks', () => {
  it('has photoRx’s own, each on a shelf, no name twice', () => {
    expect(OWN.length).toBeGreaterThanOrEqual(21);
    expect(new Set(OWN.map((l) => l.name.toLowerCase())).size).toBe(OWN.length);
    expect(new Set(OWN.map((l) => l.key)).size).toBe(OWN.length);
    for (const l of OWN) {
      expect(SHELVES.some((s) => s.id === l.shelf), l.name).toBe(true);
      expect(l.steps.length, l.name).toBeGreaterThan(0);
    }
    expect(isOwnName(' cold print ')).toBe(true);
  });

  it('goes after the other steps, then takes the last look’s place', () => {
    const a = withLook(recipe([step('a')]), mine('One', 0.5), [step('x'), step('y')], 'G');
    expect(order(a)).toBe('axy');
    expect(a.groups).toEqual([{ id: 'G', name: 'One', look: 'mine:One', opacity: 0.5 }]);
    a.steps.push(step('b'));
    const b = withLook(a, OWN[0], [step('z')], 'H');
    expect(order(b)).toBe('azb');
    expect(b.groups).toEqual([{ id: 'H', name: OWN[0].name, look: OWN[0].key }]);
  });

  it('keeps the mask the last look had, and leaves the user’s groups alone', () => {
    const mask = { op: [] };
    const groups: JamGroup[] = [
      { id: 'U', name: 'Group 1' },
      { id: 'G', name: 'One', look: 'mine:One', mask },
    ];
    const r = withLook(recipe([step('u', 'curves', { group: 'U' }), step('x', 'curves', { group: 'G' })], groups), OWN[1], [step('z')], 'H');
    expect(order(r)).toBe('uz');
    expect(r.groups?.map((g) => g.id)).toEqual(['U', 'H']);
    expect((r.groups?.[1] as JamGroup).mask).toEqual(mask);
  });

  it('knows a look by its name when only that was kept', () => {
    const r = recipe([], [{ id: 'G', name: OWN[2].name }]);
    expect(keyOf(lookGroup(r))).toBe(OWN[2].key);
    expect(lookGroup(recipe([], [{ id: 'G', name: 'Group 1' }]))).toBeUndefined();
  });

  it('saves what runs and can go on another photo, and says what it leaves', () => {
    const steps = [
      step('a', 'curves', { mask: { op: [] }, group: 'G' }),
      step('b', 'grain', { enabled: false }),
      step('c', 'retouch'),
      step('d', 'whitebalance'),
    ];
    const kept = forLook(steps);
    expect(kept.map((s) => s.effect)).toEqual(['curves', 'whitebalance']);
    expect(kept[0]).not.toHaveProperty('mask');
    expect(kept[0]).not.toHaveProperty('group');
    expect(caution(steps, {})).toMatch(/masks, retouching.*white balance/);
    expect(caution([step('a')], {})).toBe('');
  });
});
