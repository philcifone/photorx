// What you are waiting for, in words, and how far along it is. The working signal
// (work.svelte.ts) says only that photoRx is busy; this says with what. The words
// take the path's place under the top bar (WaitRow.svelte), or stand on a card on
// a page with no path, and only once the wait is a long one. How far along is the
// green line, filled as far as that (WorkingLine.svelte), at once.

import { untrack } from 'svelte';

export interface Wait {
  /** "Developing DSCF8112.RAF". None for work that goes on by itself: the line
   *  alone shows it, and the path stays for finding your way. */
  words?: string;
  /** 0 to 1, where it is known. */
  part?: number | null;
  /** A way to stop it. */
  stop?: { name: string; act: () => void };
}

/** A wait shorter than this has the line alone. */
export const WORDS_MS = 1000;

export class Waits {
  private on = $state.raw<[string, Wait][]>([]);
  private long = $state(false);
  private timer: ReturnType<typeof setTimeout> | undefined;

  /** The one with words, once it has lasted. */
  said = $derived(this.long ? (this.on.find(([, w]) => w.words)?.[1] ?? null) : null);
  /** How far along the first one is that knows; what has words comes first. */
  part = $derived([...this.on].sort(([, a], [, b]) => Number(!!b.words) - Number(!!a.words)).find(([, w]) => w.part != null)?.[1].part ?? null);

  /** What `key` is at now; null when it is done. An effect that puts does not
   *  come to depend on what is here, or it would set itself off. */
  put(key: string, wait: Wait | null): void {
    untrack(() => this.set(key, wait));
  }

  private set(key: string, wait: Wait | null): void {
    const at = this.on.findIndex(([k]) => k === key);
    if (!wait && at < 0) return;
    const rest = this.on.filter(([k]) => k !== key);
    this.on = wait ? (at < 0 ? [...rest, [key, wait]] : this.on.map((o) => (o[0] === key ? [key, wait] : o))) : rest;
    // One wait from the first words to the last, whatever they change to.
    if (!this.on.some(([, w]) => w.words)) {
      clearTimeout(this.timer);
      this.timer = undefined;
      this.long = false;
    } else if (!this.long) this.timer ??= setTimeout(() => (this.long = true), WORDS_MS);
  }
}

export const waits = new Waits();
