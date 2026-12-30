// Layouts (SPEC 16): the photos being picked for one, and the one that is open.
//
// The page saves itself a moment after a change, over the one it read, as an
// edit does; so nothing waits for a Save, and two devices never write over each
// other unseen.

import { untrack } from 'svelte';
import type { Photo } from '../lib/api';
import * as api from './api';
import type { Picture } from './draw';
import { arranged, freshId, newPage, placedPhoto, unstretched, type Item, type Page, type PhotoItem } from './page';

const SAVE_MS = 500;
const RETRY_MS = 4000;
const UNDOS = 200;
const DPI_KEY = 'photorx.layoutDpi';
/** Large enough for a phone's or a desktop's whole stage. */
const PICTURE = 1600;

/** A photo in the tray; one the layout already has stays there. */
export type Picked = Pick<Photo, 'id' | 'name' | 'edited'> & { have?: true };

const say = (e: unknown) => (e instanceof Error ? e.message : String(e));

class Layouts {
  /** The shelf: every layout, the last changed first. */
  list = $state.raw<api.Listed[]>([]);
  shelf = $state(false);

  // --- picking photos ---

  /** Taps in the grid pick photos. */
  picking = $state(false);
  /** Picked, from any folder. */
  tray = $state.raw<Picked[]>([]);
  /** They are for this layout, not a new one. */
  adding = $state<number | null>(null);
  readonly picked = $derived(new Set(this.tray.map((p) => p.id)));
  /** Choosing a new page's size. */
  sizing = $state(false);

  // --- the one that is open ---

  open = $state.raw<api.Layout | null>(null);
  page = $state.raw<Page>(newPage(5, 7, 300));
  name = $state('');
  slots = $state.raw<api.Slot[]>([]);
  /** The item in hand. */
  sel = $state<string | null>(null);
  loading = $state(false);
  error = $state('');
  /** Its photo being edited: the slot. */
  editing = $state<string | null>(null);
  exporting = $state(false);
  /** Goes up as pictures arrive, for what draws them. */
  arrived = $state(0);

  private pictures = new Map<string, { url: string; img: Picture; before?: HTMLImageElement }>();
  private stamp = 0;
  private dirty = false;
  private saving: Promise<void> | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private past = $state.raw<{ page: Page; name: string }[]>([]);
  private future = $state.raw<{ page: Page; name: string }[]>([]);
  /** The page before the finger went down. */
  private held: { page: Page; name: string } | null = null;
  private way = -1;
  readonly canUndo = $derived(this.past.length > 0);
  readonly canRedo = $derived(this.future.length > 0);
  readonly changed = $derived(this.slots.filter((s) => s.changed && !s.missing));

  get dpi(): number {
    const n = Number(localStorage.getItem(DPI_KEY));
    return n >= 36 && n <= 1200 ? n : 300;
  }
  set dpi(n: number) {
    localStorage.setItem(DPI_KEY, String(n));
  }

  async refresh(): Promise<void> {
    try {
      this.list = await api.list();
    } catch {
      // The shelf shows what it had.
    }
  }

  // ---------------------------------------------------------------------

  pick(p: Photo): void {
    if (this.tray.some((q) => q.id === p.id && q.have)) return;
    this.tray = this.picked.has(p.id) ? this.tray.filter((q) => q.id !== p.id) : [...this.tray, p];
  }
  /** Pick for a new layout, from nothing, or for the one that is open. */
  startPicking(more = false): void {
    const l = more ? this.open : null;
    this.shelf = false;
    this.adding = l?.id ?? null;
    this.tray = l ? this.slots.map((s) => ({ id: s.photo_id, name: s.name, edited: s.stamp, have: true })) : [];
    this.picking = true;
  }
  stopPicking(): void {
    this.picking = false;
    this.sizing = false;
    this.adding = null;
    this.tray = [];
  }

  /** A new page with the picked photos in its strip: its id. */
  async make(w: number, h: number, dpi: number): Promise<number | null> {
    this.error = '';
    try {
      const made = await api.create(newPage(w, h, dpi), this.tray.map((p) => p.id));
      this.dpi = dpi;
      this.stopPicking();
      void this.refresh();
      return made.id;
    } catch (e) {
      this.error = say(e);
      return null;
    }
  }

  /** Open the layout of the address, or leave the one that is open. */
  async go(id: number | null): Promise<void> {
    if (id === (this.open?.id ?? null) && !this.loading) return;
    await this.close();
    if (id === null) return;
    this.loading = true;
    this.error = '';
    try {
      const l = await api.read(id);
      this.open = l;
      this.page = l.page;
      this.name = l.name;
      this.slots = l.photos;
      this.stamp = l.updated_at;
      for (const s of l.photos) this.fetch(s);
    } catch (e) {
      this.error = say(e);
    } finally {
      this.loading = false;
    }
  }

  private async close(): Promise<void> {
    await this.flush();
    this.open = null;
    this.sel = this.editing = null;
    this.exporting = false;
    this.slots = [];
    this.pictures.clear();
    this.past = this.future = [];
    this.held = null;
    this.way = -1;
    void this.refresh();
  }

  /** Give the picked photos to the layout they were picked for: its id. */
  async addPicked(): Promise<number | null> {
    const id = this.adding;
    const more = this.tray.filter((p) => !p.have);
    this.stopPicking();
    if (id === null) return null;
    for (const p of more) {
      try {
        await api.addPhoto(id, p.id);
      } catch (e) {
        this.error = say(e);
      }
    }
    return id;
  }

  // ---------------------------------------------------------------------
  // Pictures

  private fetch(s: api.Slot): void {
    const l = this.open;
    if (!l) return;
    const url = api.pictureUrl(l.id, s, PICTURE);
    const old = this.pictures.get(s.slot);
    if (old?.url === url) return;
    const now = { url, img: undefined as Picture, before: old?.img ?? old?.before };
    this.pictures.set(s.slot, now);
    if (s.missing) {
      now.img = null;
      this.arrived++;
      return;
    }
    const img = new Image();
    img.onload = () => {
      if (this.pictures.get(s.slot) !== now) return; // another came since
      now.img = img;
      now.before = undefined;
      this.arrived++;
      this.fit(s.slot, img.naturalWidth / img.naturalHeight);
    };
    img.onerror = () => ((now.img = null), this.arrived++);
    img.src = url;
  }
  /** Its frames as its picture is now shaped, in what Undo goes back to as well. */
  private fit(slot: string, ratio: number): void {
    const to = <T extends { page: Page }>(was: T): T => ({ ...was, page: unstretched(was.page, slot, ratio) });
    this.past = this.past.map(to);
    this.future = this.future.map(to);
    if (this.held) this.held = to(this.held);
    const page = unstretched(this.page, slot, ratio);
    if (page === this.page) return;
    this.page = page;
    this.later();
  }
  /** A photo's picture: the one before stays until the next is here. */
  picture = (slot: string): Picture => {
    void this.arrived;
    const p = this.pictures.get(slot);
    return p?.img === undefined ? p?.before : p.img;
  };
  ratio = (slot: string): number => {
    const img = this.picture(slot);
    return img ? img.naturalWidth / img.naturalHeight : 1.5;
  };
  slotOf = (slot: string) => this.slots.find((s) => s.slot === slot);

  // ---------------------------------------------------------------------
  // Changes

  /** A change to the page; `done` false while a finger is still down. */
  set(page: Page, done = true): void {
    this.held ??= { page: this.page, name: this.name };
    this.page = page;
    if (!done) return;
    if (JSON.stringify(this.held.page) !== JSON.stringify(page) || this.held.name !== this.name) {
      this.past = [...this.past.slice(-UNDOS), this.held];
      this.future = [];
      this.later();
    }
    this.held = null;
  }
  rename(name: string): void {
    this.held ??= { page: this.page, name: this.name };
    this.name = name.trim() || 'Untitled layout';
    this.set(this.page);
  }
  readonly item = $derived(this.page.items.find((i) => i.id === this.sel) ?? null);
  change(it: Item, done = true): void {
    this.set({ ...this.page, items: this.page.items.map((i) => (i.id === it.id ? it : i)) }, done);
  }
  put(it: Item): void {
    this.set({ ...this.page, items: [...this.page.items, it] });
    this.sel = it.id;
  }
  drop(id: string): void {
    this.set({ ...this.page, items: this.page.items.filter((i) => i.id !== id) });
    if (this.sel === id) this.sel = null;
  }
  another(it: Item): void {
    const by = (p: number[]) => p.map((v) => v + 0.04);
    const id = freshId();
    const next =
      it.kind === 'text' ? { ...it, id, at: by(it.at) } : it.kind === 'shape' && it.shape === 'path' ? { ...it, id, points: it.points.map(by) } : { ...it, id, center: by((it as PhotoItem).center) };
    this.put(next as Item);
  }
  /** A photo of the strip, on the page. */
  place(slot: string, at?: [number, number]): void {
    this.put(placedPhoto(slot, this.ratio(slot), this.page, at));
  }
  arrange(): boolean {
    const next = arranged(this.page, this.ratio, ++this.way);
    if (next) this.set(next);
    this.sel = null;
    return !!next;
  }

  private step(from: 'past' | 'future', to: 'past' | 'future'): void {
    const was = this[from].at(-1);
    if (!was || this.held) return;
    this[from] = this[from].slice(0, -1);
    this[to] = [...this[to], { page: this.page, name: this.name }];
    this.page = was.page;
    this.name = was.name;
    if (!was.page.items.some((i) => i.id === this.sel)) this.sel = null;
    this.later();
  }
  undo = () => this.step('past', 'future');
  redo = () => this.step('future', 'past');

  // ---------------------------------------------------------------------
  // Saving

  private later(ms = SAVE_MS): void {
    this.dirty = true;
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(), ms);
  }
  /** What is not saved yet, now. */
  async flush(): Promise<void> {
    clearTimeout(this.timer);
    await this.saving;
    const l = untrack(() => this.open);
    if (!this.dirty || !l) return;
    this.dirty = false;
    this.saving = (async () => {
      try {
        this.stamp = (await api.save(l.id, this.name, this.page, this.stamp)).updated_at;
        this.error = '';
      } catch (e) {
        const status = e instanceof api.LayoutError ? e.status : 0;
        if (status === 409) this.error = 'Changed on another device. Open it again to see that one; changes here are not saved.';
        else if (status === 400 || status === 404) this.error = `Not saved: ${say(e)}`;
        else {
          this.error = 'Not saved yet. Trying again.';
          this.later(RETRY_MS);
        }
      }
    })();
    await this.saving;
    this.saving = null;
  }

  // ---------------------------------------------------------------------

  /** Take a photo's edit from the library as it is now; without one, all that changed. */
  async update(slot?: string): Promise<void> {
    const l = this.open;
    if (!l) return;
    for (const s of slot ? this.slots.filter((x) => x.slot === slot) : this.changed) {
      try {
        this.fresh(await api.update(l.id, s.slot));
      } catch (e) {
        this.error = say(e);
      }
    }
  }
  private fresh(s: api.Slot): void {
    this.slots = this.slots.map((x) => (x.slot === s.slot ? s : x));
    this.fetch(s);
  }
  /** Back from editing a photo: its copy may be another now. */
  async edited(): Promise<void> {
    const l = this.open;
    if (!l) return;
    try {
      const now = await api.read(l.id);
      if (this.open?.id === l.id) now.photos.forEach((s) => this.slotOf(s.slot)?.stamp !== s.stamp && this.fresh(s));
    } catch (e) {
      this.error = say(e);
    }
  }
  async remove(id: number): Promise<void> {
    try {
      await api.remove(id);
    } catch (e) {
      this.error = say(e);
    }
    await this.refresh();
  }
}

export const layouts = new Layouts();
