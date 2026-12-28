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

const at = (s: StepState, name: string, rest: number) => Number(s.params[name] ?? rest) === rest;

/** A tool that changes nothing at all on a gray photo, as it is set. HSL's
 *  overall Lightness works on grays, and so does the Channel mixer when it
 *  is not told to keep them (measured: the others change no pixel). */
function needsColor(s: StepState): boolean {
  if (s.effect === 'hsl') return at(s, 'lightness', 0);
  if (s.effect === 'channelmixer') return (s.params.grays ?? 'keep') === 'keep';
  return s.effect === 'vibrance' || s.effect === 'hueeq' || s.effect === 'graymix';
}

/** Tools that leave a gray photo gray, whatever they are set to. */
const KEEPS_GRAY = new Set(['exposure', 'lighting', 'detaileq', 'dehaze', 'zoneeq', 'print', 'vignette', 'sharpen', 'grain', 'retouch', 'hsl']);

/** Whether a gray photo is still gray after a step. When in doubt it is not:
 *  better to say nothing than to say a tool does nothing when it does. */
function staysGray(s: StepState): boolean {
  if (KEEPS_GRAY.has(s.effect) || needsColor(s)) return true;
  // Those with a setting for each color: gray while only the shared ones are used.
  if (s.effect === 'curves' || s.effect === 'levels') return !Object.keys(s.params).some((k) => /^(red|green|blue)_/.test(k));
  if (s.effect === 'invert') return (s.params.channel ?? 'rgb') === 'rgb';
  if (s.effect === 'lens') return at(s, 'red_cyan', 0) && at(s, 'blue_yellow', 0);
  return false;
}

/**
 * The running steps that do nothing because a step above took the color out,
 * and the place in the list, above it, where they would do something. Follows
 * the photo down the list: a toner may bring some color back, and a group that
 * shows only partly lets through the color it was given. Left out: those with
 * no such place, or not a simple one (in a group of their own, below smushed
 * steps, a second Gray Mix, which would only take the first one's place).
 */
export function colorless(r: Pick<RecipeState, 'steps' | 'groups' | 'smush'>, runs: (s: StepState) => boolean): Map<string, number> {
  const mine = new Map((r.groups ?? []).filter((g): g is JamGroup => !isPreset(g)).map((g) => [g.id, g]));
  const out = new Map<string, number>();
  /** The step that left the photo gray, while it is. */
  let gray: StepState | null = null;
  let group: string | undefined;
  let before: StepState | null = null; // as it was where the group starts
  for (const s of [...(r.smush?.jams ?? []), ...r.steps]) {
    if (s.group !== group) {
      const left = group ? mine.get(group) : undefined;
      if (left && !whole(left.mask, left.opacity)) gray = gray && before;
      group = s.group;
      before = gray;
    }
    if (!runs(s)) continue;
    if (gray && needsColor(s) && s.effect !== 'graymix' && (!s.group || s.group === gray.group)) {
      const by: StepState = gray;
      const at = r.steps.findIndex((x) => (s.group || !by.group ? x === by : x.group === by.group));
      if (at >= 0) out.set(s.uid, at);
    }
    if (!gray && leavesGray(s)) gray = s;
    else if (gray && !leavesGray(s) && !staysGray(s)) gray = null;
  }
  return out;
}
