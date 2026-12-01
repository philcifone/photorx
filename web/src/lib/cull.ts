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
      // 6 to 9: red, yellow, green, blue; Shift+6 purple (D-28). Pressing a photo's own color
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

/** Which on-screen key a change presses (for the pressed look when the
 *  keyboard does it): 'pick', 'reject', 'star3', 'color-green', or null.
 *  A change that clears something presses the key that was on. */
export function keyFor(patch: DecisionPatch, before: Decision): string | null {
  if (patch.flag !== undefined) {
    const f = patch.flag !== 0 ? patch.flag : before.flag;
    return f === 1 ? 'pick' : f === -1 ? 'reject' : null;
  }
  if (patch.rating !== undefined) {
    const r = patch.rating || before.rating;
    return r ? `star${r}` : null;
  }
  if (patch.color !== undefined) {
    const c = patch.color ?? before.color;
    return c ? `color-${c}` : null;
  }
  return null;
}

/** The mark stamped on the photo for a change, or null when the change
 *  clears something (clearing is not stamped). */
export type Stamp =
  | { kind: 'pick' }
  | { kind: 'reject' }
  | { kind: 'stars'; n: number }
  | { kind: 'color'; color: Color }
  | { kind: 'undo' };

export function stampFor(patch: DecisionPatch): Stamp | null {
  if (patch.flag === 1) return { kind: 'pick' };
  if (patch.flag === -1) return { kind: 'reject' };
  if (patch.rating) return { kind: 'stars', n: patch.rating };
  if (patch.color) return { kind: 'color', color: patch.color };
  return null;
}

// --- double tap (D-34) -----------------------------------------------------

/** What a double tap does in the loupe: a setting, stored on the server. */
export type DoubleTap = 'pick' | 'reject' | 'star1' | 'star2' | 'star3' | 'star4' | 'star5' | Color;

/** The change a double tap makes, and the key it presses. It toggles,
 *  like the key it stands for: on a photo that already has it, it clears. */
export function doubleTapPatch(action: DoubleTap, d: Decision): { patch: DecisionPatch; key: string } {
  if (action === 'pick') return { patch: { flag: d.flag === 1 ? 0 : 1 }, key: 'pick' };
  if (action === 'reject') return { patch: { flag: d.flag === -1 ? 0 : -1 }, key: 'reject' };
  if (action.startsWith('star')) {
    const n = Number(action.slice(4));
    return { patch: { rating: d.rating === n ? 0 : n }, key: action };
  }
  const c = action as Color;
  return { patch: { color: d.color === c ? null : c }, key: `color-${c}` };
}
