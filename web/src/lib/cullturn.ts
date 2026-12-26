// photoRx: Turn in the cull view (Phil, 2026-12-19): a quarter turn,
// clockwise, for a photo that came in sideways, without opening Edit.
//
// The photo's file is never touched: the turn goes into its edit, as the
// crop screen's Turn would put it there (lib/turn.ts moves the crop, the
// masks and Retouch's spots with the photo). A photo with no edit gets one
// holding only the turn. Undo puts the edit back exactly as it was.

import type { SavedEdit } from '../editor/lib/api';
import { DEFAULT_ENCODING } from '../editor/lib/app.svelte';
import { changeEdit, putBack } from '../editor/lib/saves';
import { turnEdit, type TurnDir } from '../editor/lib/turn';
import type { RecipeState } from '../editor/lib/types';

/** A turned photo: its edit as it was (for undo) and its new edit stamp. */
export interface Turned {
  before: SavedEdit;
  edited: number | null;
}

/** An edit put back by undo is the same edit under a new stamp: what each
 *  old stamp is now, so that the turn before it can be undone too. */
const restamped = new Map<string, number>();

/** Turn photo `id`'s edit a quarter turn (1 clockwise, -1 not) and save
 *  it. Throws on an edit that cannot be read. */
export async function turnSaved(id: number, dir: TurnDir): Promise<Turned> {
  const { before, saved } = await changeEdit(id, (was) => {
    // A raw's new edit says which look it has, as one begun in Edit does.
    const develop = was.developing ? { develop: { version: was.developing } } : {};
    const turned = turnEdit(was, dir, { encoding: DEFAULT_ENCODING, channels: 1, steps: [], ...develop });
    return { recipe: turned.recipe!, state: (turned.state as RecipeState | null) ?? null };
  });
  return { before, edited: saved.updated_at };
}

/** Put photo `id`'s edit back as `before` was (undo), if nothing has
 *  changed it since the turn, which left it stamped `edited`; its new edit
 *  stamp. */
export async function restoreEdit(id: number, before: SavedEdit, edited: number | null): Promise<number | null> {
  const stamp = await putBack(id, before, restamped.get(`${id}:${edited}`) ?? edited);
  if (stamp !== null) restamped.set(`${id}:${before.updated_at}`, stamp);
  return stamp;
}
