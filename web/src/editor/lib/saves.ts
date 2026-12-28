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

import { deleteEdit, getEdit, saveEdit, type SavedEdit } from './api';
import type { RecipeDto, RecipeState } from './types';

/** What is saved: the steps that render, and the editor's own list. */
export interface EditContent {
  recipe: RecipeDto;
  state: RecipeState | null;
}

/** The waits between tries, the last one repeated. */
const RETRY_MS = [2000, 5000, 15_000];

/** The last save asked for, per photo. */
const tails = new Map<number, Promise<unknown>>();

/** Run `go` once everything asked before it for this photo is done. */
function inOrder<T>(id: number, go: () => Promise<T>): Promise<T> {
  const mine = (tails.get(id) ?? Promise.resolve()).then(go);
  const done = mine.then(
    () => undefined,
    () => undefined,
  );
  tails.set(id, done);
  void done.then(() => {
    if (tails.get(id) === done) tails.delete(id);
  });
  return mine;
}

/** Whether the server answered, and its answer was no: trying the same
 *  again will not help. A sign-in that ran out or a server in trouble may
 *  pass, so those are tried again. */
const refused = (e: unknown): boolean => [400, 404, 409, 413, 422].includes((e as { status?: number }).status ?? 0);
const conflict = (e: unknown): boolean => (e as { status?: number }).status === 409;

/** Photos with changes the server does not have yet. */
const unsaved = new Map<number, OpenEdit>();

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
    unsaved.set(this.id, this);
  }

  /** Send what is held, now. */
  async flush(): Promise<void> {
    clearTimeout(this.timer);
    if (this.held) await inOrder(this.id, () => this.send());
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
        this.stamp = (await saveEdit(this.id, recipe, state, this.stamp)).updated_at;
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
        unsaved.delete(this.id);
        this.events.refused(this.id, why, conflict(e));
        return;
      }
      any = true;
      this.sent = null;
      this.tries = 0;
    }
    unsaved.delete(this.id);
    if (any) this.events.saved(this.id, this.stamp);
  }
}

/** Open photo `id`'s edit: what it is, and the way to save changes to it.
 *  Changes still on their way are the edit, wherever the server is. */
export async function openEdit(id: number, events: SaveEvents): Promise<{ saved: SavedEdit; edit: OpenEdit }> {
  const waiting = unsaved.get(id);
  if (waiting?.held) return { saved: waiting.held, edit: waiting };
  // After any save under way, but nothing waits for it: a read that hangs
  // must not hold up the next.
  await tails.get(id);
  const saved = await getEdit(id);
  return { saved, edit: new OpenEdit(id, saved.updated_at, events) };
}

/** Read a photo's edit and save what `change` makes of it, with nothing
 *  from here in between. Not tried again: whoever asked is told. */
export async function changeEdit(id: number, change: (before: SavedEdit) => EditContent | Promise<EditContent>): Promise<{ before: SavedEdit; saved: SavedEdit }> {
  await unsaved.get(id)?.flush();
  if (unsaved.has(id)) throw new Error('its last changes are not saved yet; try again in a moment');
  return inOrder(id, async () => {
    const before = await getEdit(id);
    const { recipe, state } = await change(before);
    return { before, saved: await saveEdit(id, recipe, state, before.updated_at) };
  });
}

/** Put a photo's edit back as `before` was, if it is still the one stamped
 *  `now`; its new stamp. */
export function putBack(id: number, before: SavedEdit, now: number | null): Promise<number | null> {
  return inOrder(id, async () => {
    if (before.updated_at === null || !before.recipe) {
      await deleteEdit(id, now);
      return null;
    }
    return (await saveEdit(id, before.recipe, (before.state as RecipeState | null) ?? null, now)).updated_at;
  });
}
