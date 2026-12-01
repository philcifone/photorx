// The pressed look for soft keys (D-31), shared by the cull bar and the
// loupe's header. A key shows pressed while a finger or the mouse holds
// it, and for at least MIN_MS after a quick tap or a keyboard shortcut, so
// every press visibly goes down.
//
// On touch, a key acts when the finger lifts on it (pointerup), like a
// hardware key, instead of waiting for the browser's click. The click can
// also be lost: Chrome swallows the first tap after a quick flick (to stop
// a fling), which once ate an Undo right after a flick-to-reject. Mouse and
// keyboard still act on click; the click that follows a touch is skipped,
// so a press never counts twice.

export const MIN_MS = 90;

export class Presser {
  /** The key showing pressed, by id ('pick', 'star3', 'close'...). */
  pressing = $state<string | null>(null);
  #downAt = 0;
  #touchedId = '';
  #touchedAt = 0;

  /** Show `id` pressed for `ms` (a keyboard shortcut, or a key that
   *  waits a moment before it acts, like closing the loupe). */
  press(id: string | null, ms = MIN_MS): void {
    if (!id) return;
    this.pressing = id;
    const at = (this.#downAt = performance.now());
    setTimeout(() => {
      if (this.pressing === id && this.#downAt === at) this.pressing = null;
    }, ms);
  }

  #release(id: string): void {
    const at = this.#downAt;
    const wait = Math.max(0, MIN_MS - (performance.now() - at));
    setTimeout(() => {
      if (this.pressing === id && this.#downAt === at) this.pressing = null;
    }, wait);
  }

  /** Event handlers for one key: the pressed look, and `act` when it is
   *  pressed. Spread them on the button: `{...presser.key('pick', fn)}`. */
  key(id: string, act: () => void) {
    return {
      onpointerdown: () => {
        this.pressing = id;
        this.#downAt = performance.now();
      },
      onpointerup: (e: PointerEvent) => {
        this.#release(id);
        const el = e.currentTarget as HTMLButtonElement;
        if (e.pointerType === 'mouse' || el.disabled) return;
        // Touch is captured by the key it started on; act only if it ends
        // on that key too.
        const r = el.getBoundingClientRect();
        if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom)
          return;
        this.#touchedId = id;
        this.#touchedAt = performance.now();
        act();
      },
      onpointerleave: () => this.#release(id),
      onpointercancel: () => this.#release(id),
      onclick: () => {
        if (this.#touchedId === id && performance.now() - this.#touchedAt < 800) return;
        act();
      },
    };
  }
}
