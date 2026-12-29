// The libraries on the list, for the Libraries menu (LibraryMenu.svelte), and
// the one way to go from one to another.

import { app as editStore } from '../editor/lib/app.svelte';
import { anyUnsaved } from '../editor/lib/saves';
import { getSettings, openLibrary, type OpenLibrary, type SettingsView } from './api';

interface Listed {
  name: string;
  path: string;
  open: boolean;
  missing: boolean;
}

/** An edit is saved a moment after it is made, by the photo's number, which
 *  means another photo in another library: so it is saved before one goes. */
export async function savedFirst(): Promise<void> {
  await editStore.flush();
  if (anyUnsaved()) throw new Error('An edit could not be saved, so this library stays open.');
}

class Libraries {
  listed = $state.raw<Listed[]>([]);
  /** The name of the one being opened: the page waits (Opening.svelte). */
  opening = $state<string | null>(null);
  /** There is one to go to, and going is allowed (not with --root). */
  several = $derived(this.listed.length > 1);

  take(l: SettingsView['library']): void {
    if (l.pinned || l.state !== 'open') return void (this.listed = []);
    const all = [{ name: l.name, path: l.path, open: true, missing: false }, ...l.others.map((o) => ({ ...o, open: false }))];
    // In one order, whichever is open.
    this.listed = all.sort((a, b) => a.path.localeCompare(b.path));
  }

  /** Again from the server: another device may have added one. */
  load(): void {
    getSettings()
      .then((v) => this.take(v.library))
      .catch(() => {}); // as it was
  }

  /** Go to a library. False: it is the one in use. */
  async open(to: OpenLibrary): Promise<boolean> {
    await savedFirst();
    try {
      return await openLibrary(to, (name) => (this.opening = name));
    } catch (e) {
      this.opening = null;
      throw e;
    }
  }
}

export const libraries = new Libraries();
