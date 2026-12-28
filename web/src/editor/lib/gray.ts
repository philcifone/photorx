// Black and white, and the color tools. They change how a photo comes out in
// gray only above the step that takes its color out; below it there is
// nothing left for them to change. So the add tab puts a new one above.

import { isPreset } from './groups';
import type { JamGroup, RecipeState, StepState } from './types';

/** The tools that go above. White balance could tint a gray too, but it is
 *  what decides the colors Gray Mix gets; Color balance and Neutrals EQ are
 *  left at the end, for a tint. */
export const ABOVE_GRAY = new Set(['whitebalance', 'vibrance', 'hsl', 'channelmixer', 'hueeq']);

/** At full strength, everywhere. */
const whole = (mask: StepState['mask'], opacity: unknown) => !(mask && !mask.off) && Number(opacity ?? 1) >= 1;

/** Whether a step leaves the whole photo gray: Gray Mix, or a saturation
 *  drained all the way, at full opacity and with no mask. */
export function leavesGray(s: StepState): boolean {
  if (!whole(s.mask, s.params.opacity)) return false;
  if (s.effect === 'graymix') return true;
  return (s.effect === 'vibrance' || s.effect === 'hsl') && Number(s.params.saturation) <= -100;
}

/**
 * Where the photo loses its color: the first running step that takes it all,
 * and the place above it, or above its group (named then). Null when it
 * keeps some.
 */
export function grayAt(r: Pick<RecipeState, 'steps' | 'groups'>, runs: (s: StepState) => boolean): { at: number; step: StepState; group?: string } | null {
  const mine = new Map((r.groups ?? []).filter((g): g is JamGroup => !isPreset(g)).map((g) => [g.id, g]));
  for (const step of r.steps) {
    const g = step.group ? mine.get(step.group) : undefined;
    if (!runs(step) || !leavesGray(step) || (g && !whole(g.mask, g.opacity))) continue;
    const at = r.steps.findIndex((s) => (step.group ? s.group === step.group : s === step));
    return { at, step, ...(g ? { group: g.name } : {}) };
  }
  return null;
}
