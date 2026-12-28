import { describe, expect, it } from 'vitest';
import { OWN, SHELVES, asLook, caution, forLook, isOwnName, looksOn, withLook } from './looks';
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

  it('goes after every other step, each its own group with its own strength and mask', () => {
    const a = withLook(recipe([step('a')]), mine('One', 0.5), [step('x'), step('y')], 'G');
    expect(order(a)).toBe('axy');
    expect(a.groups).toEqual([{ id: 'G', name: 'One', look: 'mine:One', opacity: 0.5 }]);
    const mask = { op: [] };
    (a.groups![0] as JamGroup).mask = mask;
    a.steps.push(step('b'));
    const b = withLook(a, OWN[0], [step('z')], 'H');
    expect(order(b)).toBe('axybz');
    expect(b.groups).toEqual([
      { id: 'G', name: 'One', look: 'mine:One', opacity: 0.5, mask },
      { id: 'H', name: OWN[0].name, look: OWN[0].key },
    ]);
  });

  it('knows which are on, by name when only that was kept', () => {
    const groups: JamGroup[] = [{ id: 'G', name: OWN[2].name }, { id: 'H', name: 'One', look: 'mine:One' }, { id: 'I', name: 'Group 1' }];
    expect([...looksOn({ groups })]).toEqual([OWN[2].key, 'mine:One']);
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
