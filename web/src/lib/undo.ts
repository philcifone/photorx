// Undo for culling decisions (D-32): each change remembers what the photo
// was before, newest last. Undo pops one and restores it. Kept to one
// folder visit (App.svelte clears it when the folder changes) and capped,
// so a long session does not grow it forever.

import type { Decision } from './api';
import type { SavedEdit } from '../editor/lib/api';

export interface UndoStep {
  /** The photo that was changed: undo goes back to it. */
  id: number;
  /** Its decision before the change. */
  before: Decision;
  /** The other files of its stack (D-22), changed with it, and what each
   *  was: they may have differed. */
  also?: { id: number; before: Decision }[];
  /** A keyword put on (`added`) or taken off some photos at once (the
   *  selection sheet, D-66): undo does the opposite to just those. The
   *  decision is unchanged then; `before` is kept for the shape. */
  keyword?: { path: string; added: boolean; ids: number[] };
  /** photoRx: photos turned with Turn (lib/cullturn.ts), each with its
   *  edit as it was and the turned edit's stamp: undo saves those back,
   *  unless the photo was edited since. The decision is unchanged. */
  edits?: { id: number; before: SavedEdit; edited: number | null }[];
}

export const UNDO_LIMIT = 500;

/** Push a step, dropping the oldest beyond the limit. A change that did
 *  not change anything is not remembered. */
export function remember(steps: UndoStep[], step: UndoStep, after: Decision): UndoStep[] {
  const same = (b: Decision) => b.flag === after.flag && b.rating === after.rating && b.color === after.color;
  const nothing = step.keyword
    ? !step.keyword.ids.length
    : step.edits
      ? !step.edits.length
      : same(step.before) && (step.also ?? []).every((o) => same(o.before));
  if (nothing) return steps;
  const next = [...steps, step];
  return next.length > UNDO_LIMIT ? next.slice(next.length - UNDO_LIMIT) : next;
}
