// photoRx: Turn in the cull view (Phil, 2026-12-19): a quarter turn,
// clockwise, for a photo that came in sideways, without opening Edit.
//
// The photo's file is never touched: the turn goes into its edit, as the
// crop screen's Turn would put it there (lib/turn.ts moves the crop, the
// masks and Retouch's spots with the photo). A photo with no edit gets one
// holding only the turn. Undo puts the edit back exactly as it was.

import { deleteEdit, getEdit, saveEdit, smushTurn, type SavedEdit } from '../editor/lib/api';
import { DEFAULT_ENCODING } from '../editor/lib/app.svelte';
import { turnEdit, type TurnDir } from '../editor/lib/turn';
import type { RecipeState } from '../editor/lib/types';

/** A turned photo: its edit as it was (for undo) and its new edit stamp. */
export interface Turned {
  before: SavedEdit;
  edited: number | null;
}

/** Turn photo `id`'s edit a quarter turn (1 clockwise, -1 not) and save
 *  it. Throws on an edit that cannot be turned (a smush without its
 *  steps) or read. */
export async function turnSaved(id: number, dir: TurnDir): Promise<Turned> {
  const before = await getEdit(id);
  const turned = turnEdit(before, dir, { encoding: DEFAULT_ENCODING, channels: 1, steps: [] });
  if (!turned?.recipe) throw new Error('A picture smushed without its steps cannot be turned');
  // The smushed picture turns with the photo on the server, if held; if
  // not, it is made again from its steps on the photo as it now stands.
  const smush = turned.recipe.smush;
  if (smush) {
    const id2 = await smushTurn(smush.picture, dir === 1 ? 1 : 3);
    if (id2) {
      smush.picture = id2;
      if (turned.state?.smush) turned.state.smush.picture = id2;
    }
  }
  const saved = await saveEdit(id, turned.recipe, (turned.state as RecipeState | null) ?? null);
  return { before, edited: saved.updated_at };
}

/** Put photo `id`'s edit back as `before` was (undo); its new edit stamp. */
export async function restoreEdit(id: number, before: SavedEdit): Promise<number | null> {
  if (before.updated_at === null || !before.recipe) {
    await deleteEdit(id);
    return null;
  }
  const saved = await saveEdit(id, before.recipe, (before.state as RecipeState | null) ?? null);
  return saved.updated_at;
}
