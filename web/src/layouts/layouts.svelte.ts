// Layouts (SPEC 16): all of them, and the one that is open.
//
// The page saves itself a moment after a change, over the one it read, as an
// edit does; so nothing waits for a Save, and two devices never write over each
// other unseen.

import { storageGet, storageSet } from '../editor/lib/storage';
import { untrack } from 'svelte';
import type { Photo } from '../lib/api';
import { askWhy } from '../lib/theirs';
import { work, working } from '../lib/work.svelte';
import * as api from './api';
import type { Picture } from './draw';
import type { Paper, Size } from 'rx-ui/paper';
import { arranged, fitted, freshId, newPage, pageOf, placedPhoto, scaleOf, unstretched, type Item, type Page, type PhotoItem } from './page';

const SAVE_MS = 500;
const RETRY_MS = 4000;
const UNDOS = 200;
/** So many things a page holds (the server's layout.rs, MAX_ITEMS). */
const MOST = 300;
const DPI_KEY = 'photorx.layoutDpi';
/** Large enough for a phone's or a desktop's whole stage. */
const PICTURE = 1600;
/** And for a closer look: the largest the server keeps. */
const CLOSE = 2048;

const say = (e: unknown) => (e instanceof Error ? e.message : String(e));

const FILM_KEY = 'photorx.layoutFilm';
const UNIT_KEY = 'photorx.layoutUnit';

class Layouts {
  /** Every layout, the last changed first. */
  list = $state.raw<api.Listed[]>([]);

  // --- on the way to a page (the photos come from the strip: lib/strip.ts) ---

  /** Choosing the size of a new page for these. */
  sizing = $state.raw<{ photos: Photo[]; layouts: number[] } | null>(null);
  /** The strip's photos go to this one: the green tab is Add. */
  adding = $state.raw<{ id: number; name: string } | null>(null);

  // --- the one that is open ---

  open = $state.raw<api.Layout | null>(null);
  page = $state.raw<Page>(newPage(5, 7, 300));
  name = $state('');
  /** Every photo it has, and those on its strip. */
  private all = $state.raw<api.Slot[]>([]);
  readonly slots = $derived(this.page.away ? this.all.filter((s) => !this.page.away!.includes(s.slot)) : this.all);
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
  /** How large each photo's finished picture is, in its own pixels. */
  private sizes = $state.raw<ReadonlyMap<string, Size>>(new Map());
  private stamp = 0;
  private long = PICTURE;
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

  /** Sizes are said and typed in centimeters, on this device; they are kept in inches. */
  cm = $state(storageGet(UNIT_KEY) === 'cm');
  setCm(on: boolean): void {
    this.cm = on;
    storageSet(UNIT_KEY, on ? 'cm' : 'in');
  }
  /** A length as it is said: "8.5", or "21.59". */
  said = (inches: number): string => String(Number((this.cm ? inches * 2.54 : inches).toFixed(2)));
  /** "8.5 x 11 in". */
  sides = (w: number, h: number): string => `${this.said(w)} x ${this.said(h)} ${this.cm ? 'cm' : 'in'}`;

  async refresh(): Promise<void> {
    try {
      this.list = await api.list();
    } catch {
      // The grid shows what it had.
    }
  }

  // ---------------------------------------------------------------------

  /**
   * A new page with those photos in its strip: its id. A photo that is alone lies
   * on it at once; with `fit` the page is that photo, one of its pixels to a dot.
   */
  async make(w: number, h: number, dpi: number, fit = false, name = ''): Promise<number | null> {
    const what = this.sizing;
    if (!what) return null;
    this.error = '';
    try {
      const made = await api.create(newPage(w, h, dpi), what.photos.map((p) => p.id), what.layouts, name);
      const [only] = made.photos;
      if (made.photos.length === 1) {
        const px = await api.sizeOf(made.id, only.slot);
        const page = fit ? fitted(only.slot, px, dpi) : { ...made.page, items: [placedPhoto(only.slot, px.w / px.h, made.page)] };
        await api.save(made.id, made.name, page, made.updated_at);
      }
      this.dpi = dpi;
      this.sizing = null;
      void this.refresh();
      return made.id;
    } catch (e) {
      this.error = say(e);
      return null;
    }
  }
  /** A photo's canvas, from before layouts, as a layout of it: its id. */
  async fromPaper(photo: number, paper: Paper): Promise<number | null> {
    try {
      const made = await api.create(newPage(5, 7, 300), [photo]);
      const { slot } = made.photos[0];
      await api.save(made.id, made.name, pageOf(paper, await api.sizeOf(made.id, slot), slot), made.updated_at);
      void this.refresh();
      return made.id;
    } catch (e) {
      this.error = say(e);
      return null;
    }
  }

  /** Its photos' edits as the library has them now: they changed on its account. */
  async catchUp(id: number): Promise<void> {
    try {
      for (const s of (await api.read(id)).photos) if (s.changed) await api.update(id, s.slot);
    } catch {
      // It says so itself, with a key to do it.
    }
  }

  /** Give the layout they were picked for these photos and layouts: its id. */
  async addTo(photos: number[], pages: number[]): Promise<number | null> {
    const id = this.adding?.id ?? null;
    this.adding = null;
    if (id === null) return null;
    let failed = '';
    for (const what of [...photos.map((photo) => ({ photo })), ...pages.map((layout) => ({ layout }))]) {
      try {
        this.picked.push((await api.add(id, what)).slot);
      } catch (e) {
        failed = say(e);
      }
    }
    this.failed = failed;
    return id;
  }
  /** What went wrong on the way to the page that opens next. */
  private failed = '';
  /** The photos just picked for it, by slot: they go on the page too. */
  private picked: string[] = [];

  /** Open the layout of the address, or leave the one that is open. */
  async go(id: number | null): Promise<void> {
    if (id === (this.open?.id ?? null) && !this.loading) return;
    await this.close();
    const picked = this.picked;
    this.picked = [];
    if (id === null) return;
    this.loading = true;
    this.adding = null;
    this.error = this.failed;
    this.failed = '';
    try {
      const l = await api.read(id);
      this.open = l;
      this.page = l.page;
      this.name = l.name;
      this.all = l.photos;
      this.stamp = l.updated_at;
      for (const s of l.photos) this.fetch(s);
      void this.lay(id, picked);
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
    this.all = [];
    this.pictures.clear();
    this.long = PICTURE;
    this.sizes = new Map();
    this.past = this.future = [];
    this.held = null;
    this.way = -1;
    void this.refresh();
  }

  // ---------------------------------------------------------------------
  // Pictures

  private fetch(s: api.Slot): void {
    const l = this.open;
    if (!l) return;
    const url = api.pictureUrl(l.id, s, this.long);
    const old = this.pictures.get(s.slot);
    if (old?.url === url) return;
    const now = { url, img: undefined as Picture, before: old?.img ?? old?.before };
    this.pictures.set(s.slot, now);
    if (!s.missing)
      void api.sizeOf(l.id, s.slot).then(
        (px) => this.pictures.get(s.slot) === now && (this.sizes = new Map(this.sizes).set(s.slot, px)),
        () => {}, // no scale is said
      );
    if (s.missing) {
      now.img = null;
      this.arrived++;
      return;
    }
    // The Layers heading shows it is at work.
    const done = work.begin();
    const img = new Image();
    img.onload = () => {
      done();
      if (this.pictures.get(s.slot) !== now) return; // another came since
      now.img = img;
      now.before = undefined;
      this.arrived++;
      this.fit(s.slot, img.naturalWidth / img.naturalHeight);
    };
    img.onerror = () => {
      done();
      now.img = null;
      this.arrived++;
      if (s.photo_id !== null) void askWhy(s.photo_id);
    };
    img.src = url;
  }
  /** Zoomed in: the pictures as sharp as they come. Those there stay until then. */
  sharper(): void {
    if (this.long === CLOSE) return;
    this.long = CLOSE;
    for (const s of this.all) this.fetch(s);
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
  /** How large a photo is printed: 1 is one of its pixels to a dot. */
  scale = (it: PhotoItem): number | null => {
    const px = this.sizes.get(it.slot);
    return px ? scaleOf(it, this.page, px) : null;
  };
  /** The photo's places on the page, from the bottom up. */
  copies = (slot: string): PhotoItem[] => this.page.items.filter((i) => i.kind === 'photo').filter((i) => i.slot === slot);
  /** A tap on a photo of the strip: onto the page the first time, then from one
   *  of its places to the next. */
  tapped(slot: string): void {
    const on = this.copies(slot);
    if (!on.length) this.place(slot);
    else this.reach(on[(on.findIndex((i) => i.id === this.sel) + 1) % on.length].id);
  }
  /** Take it in hand from outside the page. */
  reach(id: string): void {
    if (this.page.items.some((i) => i.id === id)) this.sel = id;
  }
  /** Photos off its strip, and so off its page: one change, which Undo takes back. */
  putAway(slots: ReadonlySet<string>): void {
    const gone = (i: Item) => i.kind === 'photo' && slots.has(i.slot);
    if (this.item && gone(this.item)) this.sel = null;
    this.set({ ...this.page, away: [...(this.page.away ?? []), ...slots], items: this.page.items.filter((i) => !gone(i)) });
  }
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
  /** The strip under the page shows (the film key), kept on this device. */
  film = $state(storageGet(FILM_KEY) !== '0');
  toggleFilm = () => {
    this.film = !this.film;
    storageSet(FILM_KEY, this.film ? '1' : '0');
  };
  readonly item = $derived(this.page.items.find((i) => i.id === this.sel) ?? null);
  change(it: Item, done = true): void {
    this.set({ ...this.page, items: this.page.items.map((i) => (i.id === it.id ? it : i)) }, done);
  }
  put(it: Item): void {
    this.set({ ...this.page, items: [...this.page.items, it] });
    this.sel = it.id;
  }
  dropAll(ids: ReadonlySet<string>): void {
    this.set({ ...this.page, items: this.page.items.filter((i) => !ids.has(i.id)) });
    if (this.sel !== null && ids.has(this.sel)) this.sel = null;
  }
  drop = (id: string) => this.dropAll(new Set([id]));
  /** One place up or down the list: later lies on top. */
  shift(id: string, by: -1 | 1): void {
    const items = [...this.page.items];
    const i = items.findIndex((x) => x.id === id);
    if (i < 0 || !items[i + by]) return;
    [items[i], items[i + by]] = [items[i + by], items[i]];
    this.set({ ...this.page, items });
  }
  /** Another of it, a little lower and to the right. */
  private twin(it: Item): Item {
    const by = (p: number[]) => p.map((v) => v + 0.04);
    const id = freshId();
    const next =
      it.kind === 'text' ? { ...it, id, at: by(it.at) } : it.kind === 'shape' && it.shape === 'path' ? { ...it, id, points: it.points.map(by) } : { ...it, id, center: by((it as PhotoItem).center) };
    return next as Item;
  }
  another(it: Item): void {
    this.put(this.twin(it));
  }
  /** Another of each, each after its own, as one change: the new ones' ids. */
  duplicate(ids: ReadonlySet<string>): string[] {
    const made: string[] = [];
    const items = this.page.items.flatMap((i) => {
      if (!ids.has(i.id)) return [i];
      const twin = this.twin(i);
      made.push(twin.id);
      return [i, twin];
    });
    this.set({ ...this.page, items });
    return made;
  }
  /** A photo of the strip, on the page. */
  place(slot: string, at?: [number, number]): void {
    this.put(placedPhoto(slot, this.ratio(slot), this.page, at));
  }
  /** Several at once, as one change, each in its own shape. One alone is in hand. */
  private async lay(id: number, slots: string[]): Promise<void> {
    if (!slots.length) return;
    const shapes = await Promise.all(slots.map((slot) => api.sizeOf(id, slot).then((px) => px.w / px.h, () => 1.5)));
    if (this.open?.id !== id) return; // left meanwhile: they are on its strip
    let page = this.page;
    slots.forEach((slot, i) => {
      if (page.items.length < MOST && this.slotOf(slot)) page = { ...page, items: [...page.items, placedPhoto(slot, shapes[i], page)] };
    });
    this.set(page);
    if (slots.length === 1) this.sel = this.copies(slots[0]).at(-1)?.id ?? null;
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
        this.fresh(await working(api.update(l.id, s.slot)));
      } catch (e) {
        this.error = say(e);
      }
    }
  }
  private fresh(s: api.Slot): void {
    this.all = this.all.map((x) => (x.slot === s.slot ? s : x));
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
