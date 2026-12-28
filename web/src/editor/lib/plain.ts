// photoRx: which steps explain themselves. The help lines and More info came
// from glitchRx, where an effect needs them; a photo tool everyone knows
// does not (Phil, 2026-12-24). A setting's line still shows on hover, in its
// name's title.

/** Steps whose settings show no line beside the name. */
const PLAIN = new Set([
  'exposure',
  'lighting',
  'levels',
  'whitebalance',
  'vibrance',
  'dehaze',
  'sharpen',
  'grain',
]);

/** Where only some settings speak for themselves: those that keep the line. */
const KEEPS: Record<string, string[]> = {
  balance: ['luminosity'],
  hsl: ['lighten'],
  channelmixer: ['grays'],
  vignette: ['midpoint', 'roundness'],
  toning: ['balance'],
};

/** Steps with no More info. Sharpen keeps its: it says to zoom in to judge it. */
const NO_INFO = new Set([
  'exposure',
  'lighting',
  'levels',
  'curves',
  'whitebalance',
  'hsl',
  'vibrance',
  'balance',
  'dehaze',
  'vignette',
  'grain',
  'retouch',
  'collage',
  'text',
  'shape',
]);

/** Whether a step's setting shows its help line. */
export function showsHelp(effect: string | undefined, setting: string): boolean {
  if (!effect) return true;
  return !PLAIN.has(effect) && (KEEPS[effect]?.includes(setting) ?? true);
}

/** Whether a step's card has More info. */
export const showsInfo = (effect: string): boolean => !NO_INFO.has(effect);
