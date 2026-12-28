// Which tools a black and white photo has no use for. The add list leaves
// them out (Phil's pick, docs/briefs/black-and-white.md) until "Show color
// tools"; steps already in an edit always show and run.

import type { StepState } from './types';

/** Tools that change colors, and Gray Mix, which needs some. */
export const COLOR_TOOLS = new Set([
  'graymix',
  'whitebalance',
  'vibrance',
  'hsl',
  'balance',
  'channelmixer',
  'hueeq',
  'neutralseq',
]);

/** Whether a step leaves the whole photo gray: Gray Mix, or a saturation
 *  drained all the way, at full opacity and with no mask. */
export function leavesGray(s: StepState): boolean {
  if ((s.mask && !s.mask.off) || Number(s.params.opacity ?? 1) < 1) return false;
  if (s.effect === 'graymix') return true;
  return (s.effect === 'vibrance' || s.effect === 'hsl') && Number(s.params.saturation) <= -100;
}
