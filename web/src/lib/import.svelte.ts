// Import, as every part of the page sees it: the cards in the computer, the
// one that is open, and the copy that is running.

import {
  cancelImport,
  ejectCard,
  getCardPhotos,
  getCards,
  getImport,
  importAgain,
  openCard,
  startImport,
  type Card,
  type CardPhotos,
  type ImportProgress,
} from './api';
import { byDay, startsChosen, type Cell } from './card';

const say = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Every folder of an import is in the library's list. */
export const found = (job: ImportProgress) => !!job.folder_ids?.every((id) => id !== null);

class Import {
  cards = $state.raw<Card[]>([]);
  /** The card being looked at (its address is #/card/ID). */
  open = $state<string | null>(null);
  photos = $state.raw<CardPhotos | null>(null);
  /** Cells taken or left by hand; the rest are as they start. */
  touched = $state.raw<Map<string, boolean>>(new Map());
  error = $state('');
  /** The running or last import; null once its end was read. */
  job = $state.raw<ImportProgress | null>(null);
  /** The window over the page. */
  window = $state<'folder' | 'copy' | null>(null);

  card = $derived(this.cards.find((c) => c.id === this.open) ?? null);
  days = $derived(byDay(this.photos?.shots ?? []));
  cells = $derived(this.days.flatMap((d) => d.cells));
  chosen = $derived(this.cells.filter((c) => this.has(c)));
  videos = $derived((this.photos?.shots ?? []).filter((s) => s.kind === null && s.known !== 'here'));
  running = $derived(!!this.job && !this.job.finished);
  /** The card it came from, to eject from wherever the page is by then. */
  from = $state<string | null>(null);
  /** It ended with its window shut: how it went is still to be said. */
  untold = $state(false);
  trouble = $derived(!!this.job?.finished && (this.job.left > 0 || this.job.errors.length > 0));

  #seen = '';
  #timer: ReturnType<typeof setTimeout> | undefined;

  has(c: Cell): boolean {
    return this.touched.get(c.key) ?? startsChosen(c);
  }

  take(cells: Cell[], on: boolean): void {
    const next = new Map(this.touched);
    for (const c of cells) next.set(c.key, on);
    this.touched = next;
  }

  /** What is plugged in, and whether a copy runs: with the page's poll. */
  async look(): Promise<void> {
    const [cards, job] = await Promise.all([getCards(), getImport()]);
    // What is new on the open card has changed: so has the library.
    const count = (list: Card[]) => list.find((c) => c.id === this.open)?.new;
    if (this.open && this.photos?.read && count(cards) !== count(this.cards)) this.#again(this.open);
    this.cards = cards;
    // One already over when the page opened is old news.
    if (job && (!job.finished || this.job)) this.#show(job);
  }

  /** Open a card, or null to leave it. */
  async go(id: string | null): Promise<void> {
    if (id === this.open) return;
    this.open = id;
    this.photos = null;
    this.touched = new Map();
    this.error = '';
    if (id) await this.read(id);
  }

  async read(id: string): Promise<void> {
    this.error = '';
    try {
      await openCard(id);
      for (;;) {
        const p = await getCardPhotos(id);
        if (this.open !== id) return;
        this.photos = p;
        if (p.read) break;
        await new Promise((r) => setTimeout(r, 400));
      }
      this.cards = await getCards();
    } catch (e) {
      if (this.open === id) this.error = say(e);
    }
  }

  async eject(id: string): Promise<boolean> {
    try {
      await ejectCard(id);
      this.cards = await getCards();
      return true;
    } catch (e) {
      this.error = say(e);
      return false;
    }
  }

  /** Copy what is chosen into these folders; the first one's id, where the
   *  photos can be seen to come in. Throws what went wrong. */
  async start(into: string | null, folders: { name: string; files: string[] }[]): Promise<number | null> {
    if (!this.open) return null;
    const job = await startImport({ card: this.open, into, folders });
    this.from = this.open;
    this.#show(job);
    const first = job.folder_ids?.[0] ?? null;
    this.window = first === null ? 'copy' : null;
    return first;
  }

  /** Say how it went. */
  tell(): void {
    this.untold = false;
    this.window = 'copy';
  }

  async again(): Promise<void> {
    this.#show(await importAgain());
  }

  stop = () => cancelImport();

  /** The open card's photos once more, compared with the library as it is. */
  #again(id: string): void {
    getCardPhotos(id)
      .then((p) => {
        if (this.open !== id) return;
        this.photos = p;
        // What came over is no longer chosen, or it would come twice.
        const here = new Set(this.cells.filter((c) => c.here).map((c) => c.key));
        this.touched = new Map([...this.touched].filter(([key]) => !here.has(key)));
      })
      .catch(() => {});
  }

  #show(job: ImportProgress): void {
    if (job.finished && this.running) this.untold = this.window === null;
    this.job = job;
    clearTimeout(this.#timer);
    // Followed closely until it is over and its folder has been found.
    if (!job.finished || (!found(job) && !job.stopped)) {
      this.#timer = setTimeout(() => {
        getImport()
          .then((j) => j && this.#show(j))
          .catch(() => this.job && this.#show(this.job)); // try again
      }, 500);
    }
    // Over: the server knows which of the card's photos are here now.
    const over = job.finished ? `${job.folders}/${job.copied}/${job.left}` : '';
    if (over && over !== this.#seen && this.open) this.#again(this.open);
    this.#seen = over;
  }
}

export const importing = new Import();
