// The strip's state (strip.ts): one for the whole app.

import type { Photo } from './api';
import type { Listed } from '../layouts/api';
import { keyOf, layoutsOf, met, photosOf, without, withCells, type Cell, type Entry } from './strip';

class Strip {
  /** Shown: taps in the grid select. Put away, it keeps what is on it. */
  on = $state(false);
  list = $state.raw<readonly Entry[]>([]);

  readonly photos = $derived(photosOf(this.list));
  readonly layouts = $derived(layoutsOf(this.list));
  /** Every file on it. */
  readonly ids = $derived(new Set(this.photos.flatMap((e) => e.files.map((f) => f.id))));
  readonly layoutIds = $derived(new Set(this.layouts.map((l) => l.id)));
  /** Every photo on it, as an object the grid may share. */
  find = (id: number): Photo | undefined => {
    for (const e of this.photos) for (const f of e.files) if (f.id === id) return f;
  };

  add(cells: Cell[]): void {
    this.list = withCells(this.list, cells);
  }
  drop(files: Photo[]): void {
    this.list = without(this.list, new Set(files.map((f) => f.id)));
  }
  addLayouts(l: Listed[]): void {
    this.list = [...this.list, ...l.filter((x) => !this.layoutIds.has(x.id)).map((layout): Entry => ({ kind: 'layout', layout }))];
  }
  dropLayouts(ids: ReadonlySet<number>): void {
    this.list = this.list.filter((e) => e.kind !== 'layout' || !ids.has(e.layout.id));
  }
  toggleLayout(l: Listed): void {
    if (this.layoutIds.has(l.id)) this.dropLayouts(new Set([l.id]));
    else this.addLayouts([l]);
  }
  take(e: Entry): void {
    this.list = this.list.filter((x) => keyOf(x) !== keyOf(e));
  }
  /** Photos were read again: these are the objects to change from now on. */
  meet(photos: Photo[]): void {
    if (this.photos.length) this.list = met(this.list, new Map(photos.filter((p) => this.ids.has(p.id)).map((p) => [p.id, p])));
  }
  /** The layouts were read again: names and pictures as they are now, and
   *  without those deleted. */
  meetLayouts(now: Listed[]): void {
    if (!this.layouts.length) return;
    this.list = this.list.flatMap((e): Entry[] => {
      if (e.kind === 'photo') return [e];
      const l = now.find((x) => x.id === e.layout.id);
      return l ? [{ kind: 'layout', layout: l }] : [];
    });
  }
  clear(): void {
    this.list = [];
  }
  hide(): void {
    this.on = false;
  }
}

export const strip = new Strip();
