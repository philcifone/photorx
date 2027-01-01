// What photoRx has to say about something just done: passing news, and what went
// wrong. Notices.svelte shows both; the second stays until it was read.
//
// A file ready to download is the commonest. In a browser, the browser saves it
// (its own download bar, its own folder); the news only says it started. In the
// desktop app the web view has no download bar, so photoRx saves the file itself,
// into the Downloads folder setting, and the news names the file and offers Show in
// folder (D-74).

import { reveal, saveDownload, type SavedFile } from './api';

export interface Notice {
  /** Bumped for each notice, so a new one restarts the timer. */
  n: number;
  kind: 'done' | 'downloading' | 'failed';
  /** The headline. */
  name: string;
  /** Where it went, or the reason. */
  detail: string;
  /** The saved file, for Show in folder (desktop). */
  path: string | null;
}

/** A reason's own first words as its headline, where it has them. */
export function headline(why: string): { title: string; detail?: string } {
  const [, title, rest] = /^(Not saved(?: yet)?): (.+)$/s.exec(why) ?? [];
  return title ? { title, detail: rest[0].toUpperCase() + rest.slice(1) } : { title: why };
}

const reason = (e: unknown) => (e instanceof Error ? e.message : String(e));

export class Delivery {
  /** Run by the desktop app: set from the settings (`downloads`). */
  desktop = $state(false);
  /** Passing news: the last of it. */
  notice = $state.raw<Notice | null>(null);
  /** What failed and was not read yet. */
  troubles = $state.raw<Notice[]>([]);
  private n = 0;

  /** Say what went wrong, over whatever is on screen, until OK. */
  say(name: string, detail = ''): void {
    // The same thing again is said once.
    const rest = this.troubles.filter((t) => t.name !== name || t.detail !== detail);
    this.troubles = [...rest, { n: ++this.n, kind: 'failed', name, detail, path: null }];
  }

  /** Say something that went fine. */
  tell(name: string, detail = '', kind: 'done' | 'downloading' = 'done', path: string | null = null): void {
    this.notice = { n: ++this.n, kind, name, detail, path };
  }

  /** The news has been up long enough. */
  dismiss(n: number): void {
    if (this.notice?.n === n) this.notice = null;
  }

  heard(n: number): void {
    this.troubles = this.troubles.filter((t) => t.n !== n);
  }

  /** Deliver the file behind a download link. */
  async deliver(link: { url: string; name: string }): Promise<void> {
    if (!this.desktop) {
      const a = document.createElement('a');
      a.href = link.url;
      a.download = link.name;
      document.body.appendChild(a);
      a.click();
      a.remove();
      this.tell(`Downloading ${link.name}`, 'Your browser saves it to its downloads.', 'downloading');
      return;
    }
    try {
      const f: SavedFile = await saveDownload(link.url);
      this.tell(`Saved ${f.name}`, f.dir, 'done', f.path);
    } catch (e) {
      this.say(`Could not save ${link.name}`, reason(e));
    }
  }

  async showInFolder(path: string) {
    try {
      await reveal(path);
    } catch (e) {
      this.say('Could not show it in its folder', reason(e));
    }
  }
}

export const delivery = new Delivery();
