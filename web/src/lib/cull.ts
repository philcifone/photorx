// The culling keys (SPEC 7), as a pure function so it can be tested.
// Keys are read by position (KeyboardEvent.code), not by character, so
// Shift+5 is still "5" and not "%".

import type { Color, Decision, DecisionPatch } from './api';

export const COLORS: Color[] = ['red', 'yellow', 'green', 'blue', 'purple'];

export interface KeyAction {
  patch: DecisionPatch;
  /** Move to the next photo afterwards (Shift with a flag or star key). */
  advance: boolean;
}

/** Map a key press to a change of `current`, or null if it is not a culling key. */
export function keyAction(code: string, shift: boolean, current: Decision): KeyAction | null {
  const digit = /^(?:Digit|Numpad)(\d)$/.exec(code)?.[1];
  let patch: DecisionPatch | null = null;
  let canAdvance = true;

  if (code === 'KeyP') patch = { flag: 1 };
  else if (code === 'KeyX') patch = { flag: -1 };
  else if (code === 'KeyU') patch = { flag: 0 };
  else if (digit !== undefined) {
    const n = Number(digit);
    if (n <= 5) patch = { rating: n };
    else {
      // 6 to 9: red, yellow, green, blue; Shift+6 purple (a placeholder
      // until the phase 2 options round). Pressing a photo's own color
      // again clears it. Colors never advance, since Shift is taken.
      const color = shift && n === 6 ? 'purple' : COLORS[n - 6];
      if (shift && n !== 6) return null;
      patch = { color: current.color === color ? null : color };
      canAdvance = false;
    }
  }
  if (!patch) return null;
  return { patch, advance: shift && canAdvance };
}
