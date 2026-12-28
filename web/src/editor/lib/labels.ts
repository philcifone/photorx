// photoRx: labels for settings whose saved names read poorly on a card.
// A setting's card label is its saved name unless listed here, by tool id
// and setting name. The saved names stay as they are (they are the edit
// format); only what the card shows changes.

const LABELS: Record<string, Record<string, string>> = {
  // Lighting (D-78) and Sharpen and noise: the Raw toolbox's names for the
  // same settings.
  lighting: { whites: 'White point', blacks: 'Black point' },
  sharpen: { color_noise: 'Color noise' },
  // Lens (0.13.0): the seam each slider closes, as you see it on an edge.
  lens: { red_cyan: 'Red/cyan fringe', blue_yellow: 'Blue/yellow fringe' },
  // Toning: each color's hue goes by where the color is.
  toning: {
    shadow_hue: 'Shadows',
    shadow_strength: 'Strength',
    highlight_hue: 'Highlights',
    highlight_strength: 'Strength',
  },
};

/** The card label for `setting` of tool `effect`, if it has one of its own. */
export function settingLabel(effect: string | undefined, setting: string): string | null {
  return (effect && LABELS[effect]?.[setting]) || null;
}

/** Settings whose slider moves in bigger steps than its numbers allow: a
 *  paper's grades come in halves. Typed, any value goes. */
const STEPS: Record<string, Record<string, number>> = {
  print: { grade: 0.5 },
};

/** The step of the slider for `setting` of tool `effect`, if it has its own. */
export function settingStep(effect: string | undefined, setting: string): number | null {
  return (effect && STEPS[effect]?.[setting]) || null;
}
