// The looks row: the user's own looks, and a small picture of the open photo
// in each look. The pictures are made while the row is on show, a couple at a
// time so the photo itself never waits long, and kept until the steps under
// the look change.
import * as api from './api';
import { app } from './app.svelte';
import { OWN, SHELVES, asLook, keyOf, lookGroup, withLook, type Look } from './looks';
import type { RecipeState } from './types';

/** The pictures' box, in CSS pixels (LooksRow draws them this size). */
export const PICTURE = { w: 74, h: 50 };
const AT_ONCE = 2;

class Looks {
  mine = $state<Look[]>([]);
  /** Pictures by look key, for the photo and steps in `under`. */
  pictures = $state<Record<string, string>>({});
  private under = '';
  private asked = new Set<string>();
  private stop: AbortController | null = null;

  /** The look on the photo now. */
  readonly on = $derived(keyOf(lookGroup(app.recipe)));

  /** The row's parts; on a black and white photo, only those that suit it. */
  readonly shelves = $derived.by(() => {
    const gray = app.grayWithout(lookGroup(app.recipe)?.id) && !app.colorTools;
    const all = [...this.mine, ...OWN];
    return SHELVES.filter((s) => !gray || s.id === 'mine' || s.id === 'bw')
      .map((s) => ({ ...s, looks: all.filter((l) => l.shelf === s.id) }))
      .filter((s) => s.looks.length);
  });

  async load(): Promise<void> {
    try {
      this.mine = (await api.getLooks()).map(asLook);
    } catch (e) {
      app.fail(e);
    }
  }

  async remove(name: string): Promise<void> {
    try {
      await api.deleteLook(name);
    } catch (e) {
      app.fail(e);
    }
    await this.load();
  }

  /** What the pictures are made from: the photo, and its steps but the look's. */
  private base(): { id: number; recipe: RecipeState; key: string } | null {
    if (!app.doc) return null;
    const recipe = $state.snapshot(app.recipe) as RecipeState;
    const had = lookGroup(recipe);
    // Where the look sits and its mask matter; its own steps do not.
    const at = had ? recipe.steps.findIndex((s) => s.group === had.id) : -1;
    const bare = { ...recipe, steps: recipe.steps.filter((s) => !had || s.group !== had.id), groups: recipe.groups?.filter((g) => g.id !== had?.id) };
    const end = at < 0 || at === bare.steps.length;
    return { id: app.doc.id, recipe, key: JSON.stringify([app.doc.id, app.dto(false, bare), end ? null : at, had?.mask ?? null]) };
  }

  /** Make the pictures still missing, in the row's order. */
  async show(): Promise<void> {
    const base = this.base();
    if (!base) return;
    if (base.key !== this.under) {
      this.hide();
      this.drop();
      this.under = base.key;
    }
    const stop = (this.stop ??= new AbortController());
    const todo = this.shelves.flatMap((s) => s.looks).filter((l) => !l.error && !this.asked.has(l.key));
    todo.forEach((l) => this.asked.add(l.key));
    const scale = Math.min(window.devicePixelRatio || 1, 2);
    const one = async (l: Look) => {
      if (stop.signal.aborted) return;
      try {
        const steps = l.steps.map((s, i) => ({ ...s, uid: `look-${i}`, enabled: true }));
        const recipe = app.dto(false, withLook(base.recipe, l, steps, 'look'));
        // Twice the box's height, so an upright photo still fills its width.
        const blob = await api.lookPicture(base.id, recipe, PICTURE.w * scale, PICTURE.w * 1.5 * scale, stop.signal);
        if (!stop.signal.aborted) this.pictures[l.key] = URL.createObjectURL(blob);
      } catch {
        // Its place stays empty; the name is there, and it can still be used.
        if (this.stop === stop) this.asked.delete(l.key);
      }
    };
    // The first alone: a raw is developed for it, once.
    const first = todo.shift();
    if (first) await one(first);
    const next = async () => {
      for (let l = todo.shift(); l && !stop.signal.aborted; l = todo.shift()) await one(l);
    };
    await Promise.all(Array.from({ length: AT_ONCE }, next));
  }

  /** The row is gone: what is not made yet waits for the next time. */
  hide(): void {
    this.stop?.abort();
    this.stop = null;
    this.asked = new Set(Object.keys(this.pictures));
  }

  private drop(): void {
    Object.values(this.pictures).forEach((u) => URL.revokeObjectURL(u));
    this.pictures = {};
    this.asked.clear();
  }

  /** One saved again under its name looks different now. */
  forget(key: string): void {
    if (this.pictures[key]) URL.revokeObjectURL(this.pictures[key]);
    delete this.pictures[key];
    this.asked.delete(key);
  }
}

export const looks = new Looks();
