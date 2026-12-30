// photoRx: a photo's edit on its way to the server, never lost there.
//
// - Saves of one photo's edit happen one after another, and a read waits
//   for them: an earlier save never lands on a later one, and an edit read
//   back is never the one before the save still under way.
// - Every save names the edit it replaces (its stamp, as read). The server
//   refuses if that is no longer the edit it has: changed in another tab,
//   on another device, or never read here at all.
// - A save that does not get through is kept and tried again, also after
//   moving on to another photo.
// - An edit is known by its address, not its photo: a layout has its own copy
//   of a photo's edit, and the two never go to each other's place.

import { deleteEdit, editUrl, getEdit, saveEdit, type SavedEdit } from './api';
import type { RecipeDto, RecipeState } from './types';

/** What is saved: the steps that render, and the editor's own list. */
export interface EditContent {
  recipe: RecipeDto;
  state: RecipeState | null;
}

/** The waits between tries, the last one repeated. */
const RETRY_MS = [2000, 5000, 15_000];

/** The last save asked for, per edit. */
const tails = new Map<string, Promise<unknown>>();

/** Run `go` once everything asked before it for this edit is done. */
function inOrder<T>(at: string, go: () => Promise<T>): Promise<T> {
  const mine = (tails.get(at) ?? Promise.resolve()).then(go);
  const done = mine.then(
    () => undefined,
    () => undefined,
  );
  tails.set(at, done);
  void done.then(() => {
    if (tails.get(at) === done) tails.delete(at);
  });
  return mine;
}

/** Whether the server answered, and its answer was no: trying the same
 *  again will not help. A sign-in that ran out or a server in trouble may
 *  pass, so those are tried again. */
const refused = (e: unknown): boolean => [400, 404, 409, 413, 422].includes((e as { status?: number }).status ?? 0);
const conflict = (e: unknown): boolean => (e as { status?: number }).status === 409;

/** Edits with changes the server does not have yet. */
const unsaved = new Map<string, OpenEdit>();

/** Whether anything here is not on the server yet. */
export const anyUnsaved = (): boolean => unsaved.size > 0;

/** What happens to a save, for whoever shows it. */
export interface SaveEvents {
  /** Everything held is on the server. */
  saved(id: number, stamp: number | null): void;
  /** It did not get through; it is tried again (said once per trouble). */
  waiting(id: number, why: string): void;
  /** It never will: the edit was changed elsewhere, or the server cannot
   *  take it. The server's edit stays. */
  refused(id: number, why: string, changedElsewhere: boolean): void;
}

/** A photo's edit as opened here: the only way to save one is to have read
 *  it first (`openEdit`). */
export class OpenEdit {
  /** Under way, or perhaps there already with only the answer lost: it goes
   *  again as it was before anything newer does, and the server knows it. */
  private sent: EditContent | null = null;
  private next: EditContent | null = null;
  private tries = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    readonly id: number,
    private at: string,
    private stamp: number | null,
    private events: SaveEvents,
  ) {}

  /** The newest content not on the server yet. */
  get held(): SavedEdit | null {
    const c = this.next ?? this.sent;
    return c && { ...c, updated_at: this.stamp };
  }

  /** Take a change to save; `flush` sends it. */
  hold(content: EditContent): void {
    this.next = content;
    unsaved.set(this.at, this);
  }

  /** Send what is held, now. */
  async flush(): Promise<void> {
    clearTimeout(this.timer);
    if (this.held) await inOrder(this.at, () => this.send());
  }

  private async send(): Promise<void> {
    let any = false;
    while (this.sent || this.next) {
      if (!this.sent) {
        this.sent = this.next;
        this.next = null;
      }
      const { recipe, state } = this.sent!;
      try {
        this.stamp = (await saveEdit(this.at, recipe, state, this.stamp)).updated_at;
      } catch (e) {
        const why = e instanceof Error ? e.message : String(e);
        if (!refused(e)) {
          clearTimeout(this.timer);
          this.timer = setTimeout(() => void this.flush(), RETRY_MS[Math.min(this.tries, RETRY_MS.length - 1)]);
          if (this.tries++ === 0) this.events.waiting(this.id, why);
          return;
        }
        this.sent = null;
        // One the server cannot take may be followed by one it can; after a
        // change made elsewhere, nothing from here may go.
        if (!conflict(e) && this.next) continue;
        this.next = null;
        unsaved.delete(this.at);
        this.events.refused(this.id, why, conflict(e));
        return;
      }
      any = true;
      this.sent = null;
      this.tries = 0;
    }
    unsaved.delete(this.at);
    if (any) this.events.saved(this.id, this.stamp);
  }
}

/** A layout's copy of a photo's edit, while that is what the editor is on. */
let copy: { id: number; at: string } | null = null;
export const editCopy = (of: typeof copy) => void (copy = of);
/** When every save asked for so far is through, or waits to be tried again. */
export const settled = (at: string): Promise<unknown> => tails.get(at) ?? Promise.resolve();

/** Open photo `id`'s edit: what it is, and the way to save changes to it.
 *  Changes still on their way are the edit, wherever the server is. */
export async function openEdit(id: number, events: SaveEvents): Promise<{ saved: SavedEdit; edit: OpenEdit }> {
  const at = copy?.id === id ? copy.at : editUrl(id);
  const waiting = unsaved.get(at);
  if (waiting?.held) return { saved: waiting.held, edit: waiting };
  // After any save under way, but nothing waits for it: a read that hangs
  // must not hold up the next.
  await tails.get(at);
  const saved = await getEdit(at);
  return { saved, edit: new OpenEdit(id, at, saved.updated_at, events) };
}

/** Read a photo's edit and save what `change` makes of it, with nothing
 *  from here in between. Not tried again: whoever asked is told. */
export async function changeEdit(id: number, change: (before: SavedEdit) => EditContent | Promise<EditContent>): Promise<{ before: SavedEdit; saved: SavedEdit }> {
  const at = editUrl(id);
  await unsaved.get(at)?.flush();
  if (unsaved.has(at)) throw new Error('its last changes are not saved yet; try again in a moment');
  return inOrder(at, async () => {
    const before = await getEdit(at);
    const { recipe, state } = await change(before);
    return { before, saved: await saveEdit(at, recipe, state, before.updated_at) };
  });
}

/** Put a photo's edit back as `before` was, if it is still the one stamped
 *  `now`; its new stamp. */
export function putBack(id: number, before: SavedEdit, now: number | null): Promise<number | null> {
  const at = editUrl(id);
  return inOrder(at, async () => {
    if (before.updated_at === null || !before.recipe) {
      await deleteEdit(at, now);
      return null;
    }
    return (await saveEdit(at, before.recipe, (before.state as RecipeState | null) ?? null, now)).updated_at;
  });
}
