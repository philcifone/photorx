// Which grid thumbnails to load, and when (components/Grid.svelte).
//
// Left to itself a browser loads pictures in the order they were asked for,
// and goes on with those that have since scrolled away: after a fling to the
// foot of a big folder, the photos in view waited for every photo passed on
// the way. So the grid does its own queueing. A few load at a time, those in
// view first; one that scrolls away leaves the queue, or is given up if it
// was loading; and while the grid flies past, nothing new is begun.

/** Loads at a time. A browser opens six connections to a server like ours:
 *  one stays free for everything else (opening a photo, saving a star). */
export const LOADS = 5;

/** Faster than this, in views a second, the grid is flying past. */
export const FLYING = 4;

/** With no scroll for this long, it has stopped. */
export const STOPPED_MS = 80;

/** How far cell `i` is from those in view (`from` to `to`, `to` not
 *  included): 0 for one of them. */
export function away(i: number, from: number, to: number): number {
  return i < from ? from - i : i >= to ? i - to + 1 : 0;
}

/** The next to load: in view, from the top; then the nearest to it. */
export function nextUp<T extends { index: number }>(
  waiting: Iterable<T>,
  from: number,
  to: number,
): T | null {
  let best: T | null = null;
  let bestAway = Infinity;
  for (const w of waiting) {
    const d = away(w.index, from, to);
    if (d < bestAway || (d === bestAway && best && w.index < best.index)) {
      best = w;
      bestAway = d;
    }
  }
  return best;
}

interface Item {
  index: number;
  url: string;
  loading: boolean;
}

export class ThumbQueue {
  private items = new Map<HTMLImageElement, Item>();
  private loading = 0;
  private from = 0;
  private to = 0;
  private flying = false;
  private last = { top: 0, at: 0 };
  private stop: ReturnType<typeof setTimeout> | undefined;
  /** Loaded before: the browser has these, so they need no queueing, and
   *  show at once when the grid scrolls back, however fast. */
  private seen = new Set<string>();

  /** The cells in view now. */
  look(from: number, to: number) {
    this.from = from;
    this.to = to;
    this.pump();
  }

  /** The grid scrolled to `top`, in a view `height` px high. */
  scrolled(top: number, height: number) {
    const now = performance.now();
    const dt = now - this.last.at;
    const d = Math.abs(top - this.last.top);
    if (dt < 8 && d === 0) return; // measured again, not moved
    // After a rest, one far jump is a jump, not a flight: load at once.
    this.flying = dt < STOPPED_MS && height > 0 && d / height / (dt / 1000) > FLYING;
    this.last = { top, at: now };
    clearTimeout(this.stop);
    if (this.flying)
      this.stop = setTimeout(() => {
        this.flying = false;
        this.pump();
      }, STOPPED_MS);
    else this.pump();
  }

  /** Svelte action, in place of `src`: loads the thumbnail in its turn. */
  readonly load = (img: HTMLImageElement, at: { url: string; index: number }) => {
    const done = () => {
      const it = this.items.get(img);
      if (!it?.loading) return;
      if (img.naturalWidth > 0) this.seen.add(it.url);
      it.loading = false;
      this.items.delete(img);
      this.loading--;
      this.pump();
    };
    img.addEventListener('load', done);
    img.addEventListener('error', done);
    this.want(img, at);
    return {
      update: (next: { url: string; index: number }) => {
        const it = this.items.get(img);
        if (it) it.index = next.index;
        if (next.url === at.url) return;
        // Edited: its new picture. The old one shows until that is here.
        this.leave(img);
        at = next;
        this.want(img, at);
      },
      destroy: () => {
        img.removeEventListener('load', done);
        img.removeEventListener('error', done);
        // Without its `src` the browser gives up a load under way.
        if (this.leave(img)) img.removeAttribute('src');
      },
    };
  };

  private want(img: HTMLImageElement, { url, index }: { url: string; index: number }) {
    if (this.seen.has(url)) {
      img.src = url;
      return;
    }
    this.items.set(img, { index, url, loading: false });
    // Once the whole batch of new cells is in, so the best goes first.
    queueMicrotask(() => this.pump());
  }

  /** Out of the queue. True if it was loading. */
  private leave(img: HTMLImageElement): boolean {
    const it = this.items.get(img);
    this.items.delete(img);
    if (!it?.loading) return false;
    this.loading--;
    queueMicrotask(() => this.pump());
    return true;
  }

  private *waiting() {
    for (const [img, it] of this.items) if (!it.loading) yield { img, it, index: it.index };
  }

  private pump() {
    while (!this.flying && this.loading < LOADS) {
      const next = nextUp(this.waiting(), this.from, this.to);
      if (!next) return;
      next.it.loading = true;
      this.loading++;
      next.img.src = next.it.url;
    }
  }
}
