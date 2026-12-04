// Edit mode's steps on the page (SPEC section 15): the list being edited,
// its history for undo, and how each setting is shown. Pure functions, so
// they are tested without a browser.

import type { ParamInfo, StepData, ToolInfo } from './api';

/** A step with every setting at its tool's default, as added from the
 *  rail. Settings are text, as in the setlist. */
export function newStep(tool: ToolInfo): StepData {
  return {
    effect: tool.id,
    params: Object.fromEntries(tool.params.map((p) => [p.name, p.default])),
  };
}

/** A setting's value: as set, or the tool's default. */
export function valueOf(step: StepData, p: ParamInfo): string {
  return step.params[p.name] ?? p.default;
}

/** The list with one setting changed. */
export function withParam(steps: StepData[], i: number, name: string, value: string): StepData[] {
  return steps.map((s, k) => (k === i ? { ...s, params: { ...s.params, [name]: value } } : s));
}

/** The list with step `i` moved by `by` places (kept inside the list). */
export function moved(steps: StepData[], i: number, by: number): StepData[] {
  const j = Math.max(0, Math.min(steps.length - 1, i + by));
  if (j === i) return steps;
  const out = [...steps];
  const [s] = out.splice(i, 1);
  out.splice(j, 0, s);
  return out;
}

export function without(steps: StepData[], i: number): StepData[] {
  return steps.filter((_, k) => k !== i);
}

/** Whether a step changes nothing yet: every setting at its default. */
export function untouched(step: StepData, tool: ToolInfo): boolean {
  return tool.params.every((p) => valueOf(step, p) === p.default);
}

// --- sliders ---------------------------------------------------------------

/** A slider runs 0 to 1000; settings map onto it. A wide range that starts
 *  above zero (levels' gamma, 0.1 to 10) runs on a log scale, so 1 sits in
 *  the middle and small values get room. */
export const SLIDER_MAX = 1000;

function logScale(p: ParamInfo): boolean {
  return p.kind === 'float' && (p.min ?? 0) > 0 && (p.max ?? 1) / (p.min ?? 1) >= 20;
}

export function toSlider(p: ParamInfo, value: number): number {
  const lo = p.min ?? 0;
  const hi = p.max ?? 1;
  const t = logScale(p)
    ? (Math.log(value) - Math.log(lo)) / (Math.log(hi) - Math.log(lo))
    : (value - lo) / (hi - lo);
  return Math.round(Math.max(0, Math.min(1, t)) * SLIDER_MAX);
}

export function fromSlider(p: ParamInfo, pos: number): string {
  const lo = p.min ?? 0;
  const hi = p.max ?? 1;
  const t = pos / SLIDER_MAX;
  const v = logScale(p) ? Math.exp(Math.log(lo) + t * (Math.log(hi) - Math.log(lo))) : lo + t * (hi - lo);
  return p.kind === 'int' ? String(Math.round(v)) : formatFloat(v);
}

/** Two decimals, without trailing zeros: 1, 0.5, 2.25. */
export function formatFloat(v: number): string {
  return String(Math.round(v * 100) / 100);
}

// --- history ---------------------------------------------------------------

/** Undo and redo for one photo's edit, in memory for the visit, as for
 *  decisions. A drag records one entry when it ends, not one per move. */
export class History {
  private past: StepData[][] = [];
  private future: StepData[][] = [];

  /** Remember `before` as the state to go back to. */
  record(before: StepData[]): void {
    this.past.push(before);
    if (this.past.length > 200) this.past.shift();
    this.future = [];
  }

  undo(now: StepData[]): StepData[] | null {
    const s = this.past.pop();
    if (!s) return null;
    this.future.push(now);
    return s;
  }

  redo(now: StepData[]): StepData[] | null {
    const s = this.future.pop();
    if (!s) return null;
    this.past.push(now);
    return s;
  }

  get canUndo(): boolean {
    return this.past.length > 0;
  }
  get canRedo(): boolean {
    return this.future.length > 0;
  }
}

// --- words -----------------------------------------------------------------

/** What each setting is called on screen. glitchRx's ids stay in the file. */
const LABELS: Record<string, string> = {
  black: 'Black point',
  white: 'White point',
  gamma: 'Midtones',
  out_black: 'Output black',
  out_white: 'Output white',
  points: 'Curve',
  range: 'Colors',
  hue: 'Hue',
  saturation: 'Saturation',
  lightness: 'Lightness',
  tones: 'Tones',
  red: 'Cyan / Red',
  green: 'Magenta / Green',
  blue: 'Yellow / Blue',
  luminosity: 'Brightness',
  mode: 'Mode',
  channel: 'Channel',
  threshold: 'Threshold',
  opacity: 'Opacity',
};

export const labelOf = (name: string) => LABELS[name] ?? name[0].toUpperCase() + name.slice(1);

/** A choice as a word: "negative" -> "Negative", "rgb" -> "RGB". */
export function choiceLabel(c: string): string {
  if (c === 'rgb') return 'RGB';
  if (c === 'keep') return 'Keep';
  if (c === 'change') return 'Change';
  return c[0].toUpperCase() + c.slice(1);
}

/** Settings that only matter for some choices of another: invert's
 *  channel for its per-value modes, its threshold for solarize. */
export function shown(step: StepData, p: ParamInfo, tool: ToolInfo): boolean {
  if (step.effect !== 'invert') return true;
  const mode = valueOf(step, tool.params.find((q) => q.name === 'mode')!);
  if (p.name === 'channel') return ['negative', 'linear', 'solarize'].includes(mode);
  if (p.name === 'threshold') return mode === 'solarize';
  return true;
}
