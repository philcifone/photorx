// RX-UI: the saved-file notice's state, also in glitchRx, drifted.
// photoRx 0.14.0 (D-74): what happens when a file is ready to download,
// and the notice that says where it went.
//
// In a browser, the browser saves it (its own download bar, its own
// folder); the notice only says it started. In the desktop app the web
// view has no download bar, so photoRx saves the file itself, into the
// Downloads folder setting, and the notice names the file and offers Show
// in folder.

import { reveal, saveDownload, type SavedFile } from './api';

export interface Notice {
  /** Bumped for each notice, so a new one restarts the timer. */
  n: number;
  /** `edit`: a photo's edit that was not saved or put back; `name` is the
   *  whole headline then. `note`: the same, but nothing went wrong. */
  kind: 'saved' | 'downloading' | 'failed' | 'edit' | 'note';
  name: string;
  /** Where it went (desktop), or the error. */
  detail: string;
  /** The saved file, for Show in folder (desktop). */
  path: string | null;
}

class Delivery {
  /** Run by the desktop app: set from the settings (`downloads`). */
  desktop = $state(false);
  notice = $state<Notice | null>(null);
  private n = 0;

  private show(kind: Notice['kind'], name: string, detail: string, path: string | null = null) {
    this.notice = { n: ++this.n, kind, name, detail, path };
  }

  /** Say what became of a photo's edit, over whatever is on screen. */
  say(headline: string, detail: string) {
    this.show('edit', headline, detail);
  }

  /** Say something that is not a failure. */
  tell(headline: string, detail: string) {
    this.show('note', headline, detail);
  }

  dismiss() {
    this.notice = null;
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
      this.show('downloading', link.name, 'Your browser saves it to its downloads.');
      return;
    }
    try {
      const f: SavedFile = await saveDownload(link.url);
      this.show('saved', f.name, f.dir, f.path);
    } catch (e) {
      this.show('failed', link.name, e instanceof Error ? e.message : String(e));
    }
  }

  async showInFolder(path: string) {
    try {
      await reveal(path);
    } catch (e) {
      this.show('failed', '', e instanceof Error ? e.message : String(e));
    }
  }
}

export const delivery = new Delivery();
