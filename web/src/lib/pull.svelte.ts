// RX-UI: a drawer pulled down out of the top edge by the tab that hangs from
// it: PullTab at the left, EndTab at the right. It follows the finger, and let
// go it opens or closes the way it was going; a tap on the tab's arrow does the
// same.

import { cubicOut } from 'svelte/easing';
import { Tween, prefersReducedMotion } from 'svelte/motion';

export class Pull {
  /** How far it is pulled: 0 shut, 1 open. */
  readonly #pulled = new Tween(0, { duration: 240, easing: cubicOut });
  open = $state(false);
  /** The drawer's height, and the part of it behind the status bar. */
  drawer = $state(0);
  #safe: () => number;
  #onsettle: (open: boolean) => void;
  #drag: { y: number; from: number; moved: boolean } | null = null;

  constructor(safe: () => number, onsettle: (open: boolean) => void = () => {}) {
    this.#safe = safe;
    this.#onsettle = onsettle;
  }

  get at(): number {
    return this.#pulled.current;
  }

  settle = (to: boolean): void => {
    this.#onsettle(to);
    this.open = to;
    void this.#pulled.set(to ? 1 : 0, prefersReducedMotion.current ? { duration: 0 } : undefined);
  };

  // Only what is marked `handle` in the tab takes these.
  onpointerdown = (e: PointerEvent): void => {
    if (e.button !== 0 || !(e.target as Element).closest('.handle:not(:disabled)')) return;
    this.#drag = { y: e.clientY, from: this.at, moved: false };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  };
  onpointermove = (e: PointerEvent): void => {
    const drag = this.#drag;
    if (!drag) return;
    const d = e.clientY - drag.y;
    if (Math.abs(d) > 6) drag.moved = true;
    if (!drag.moved) return;
    // Pixels of drag from shut to open.
    const run = Math.max(1, this.drawer - this.#safe());
    const p = Math.max(0, drag.from + d / run);
    // Past its end it gives a little, as iOS's do.
    void this.#pulled.set(p > 1 ? 1 + (p - 1) * 0.12 : p, { duration: 0 });
  };
  onpointerup = (e: PointerEvent): void => {
    const was = this.#drag;
    this.#drag = null;
    if (!was) return;
    if (!was.moved) return this.settle(e.type === 'pointerup' ? !this.open : this.open);
    this.settle(was.from > 0.5 ? this.at > 0.75 : this.at > 0.25);
  };

  /** Escape shuts it, before what is under it hears the key. */
  escape = (e: KeyboardEvent): void => {
    if (!this.open || e.key !== 'Escape') return;
    e.stopImmediatePropagation();
    this.settle(false);
  };
}
