<!-- RX-UI: the folder picker, copied in all three apps. -->
<!-- Pick a folder on the server, inside a place it may open: home, and
     the folders in config's `browse` (D-76). Copied from glitchRx's
     FolderPicker.svelte (SPEC D-9), folders only. `pick` resolves with the
     chosen folder (relative to home, "" for home itself, or in full in
     another place), or null if cancelled. `pickInLibrary` browses the
     library alone, wherever it is, and gives a path relative to it.

     In the desktop app, `pick` opens the system's folder dialog instead,
     which goes anywhere, and resolves with the folder in full.

     New folder makes one inside the folder shown and opens it; only when
     asked, the app never makes folders by itself. -->
<script lang="ts">
  import Problem from 'rx-ui/Problem.svelte';
  import { FolderPlus, HardDrive } from '@lucide/svelte';
  import DirList from './DirList.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import { listDirs, newDir, type DirListing } from '../lib/api';
  import { nativeFolders, pickFolderNatively } from '../lib/desktop';

  let dialog: HTMLDialogElement;
  let title = $state('Choose a folder');
  /** Browsing the library alone, not home and the other places. */
  let library = $state(false);
  let listing = $state<DirListing | null>(null);
  let error = $state<string | null>(null);
  let resolve: ((path: string | null) => void) | null = null;
  /** The New folder row: its name while open, null when closed. */
  let newName = $state<string | null>(null);
  let newError = $state<string | null>(null);
  let nameInput = $state<HTMLInputElement>();

  /** Show the picker at `start` (or home); in the desktop app, the
   *  system's dialog at `full`, the same folder in full, when known. */
  export function pick(heading: string, start: string | null, full?: string | null): Promise<string | null> {
    if (nativeFolders()) return pickFolderNatively(heading, full);
    return open(heading, start, false);
  }

  /** The same for a folder in the library, starting at `start` (relative to
   *  the library), or at `full` in the desktop app. */
  export function pickInLibrary(heading: string, start: string, full: string): Promise<string | null> {
    if (nativeFolders()) return pickFolderNatively(heading, full);
    return open(heading, start, true);
  }

  function open(heading: string, start: string | null, inLibrary: boolean): Promise<string | null> {
    library = inLibrary;
    title = heading;
    listing = null;
    error = null;
    dialog.showModal();
    void go(start ?? '', true);
    return new Promise((r) => (resolve = r));
  }

  async function go(path: string, fallBack = false) {
    newName = null;
    try {
      listing = await listDirs(path, library);
      error = null;
    } catch (e) {
      // A remembered folder that has gone: start from the top instead.
      if (fallBack && path) return go('');
      error = e instanceof Error ? e.message : String(e);
    }
  }

  function startNew() {
    newName = '';
    newError = null;
    // After the row renders.
    queueMicrotask(() => nameInput?.focus());
  }

  async function makeFolder(e: SubmitEvent) {
    e.preventDefault();
    if (!listing || !newName?.trim()) return;
    try {
      listing = await newDir(listing.path, newName.trim(), library);
      newName = null;
    } catch (err) {
      newError = err instanceof Error ? err.message : String(err);
    }
  }

  function finish(path: string | null) {
    resolve?.(path);
    resolve = null;
    dialog.close();
  }

  /** The way down from the top of this place to the folder shown. */
  const crumbs = $derived.by(() => {
    if (!listing) return [];
    const root = listing.root;
    const below = listing.path.slice(root.length).replace(/^\//, '');
    const parts = below ? below.split('/') : [];
    const join = (n: number) => {
      const tail = parts.slice(0, n).join('/');
      return root ? `${root}/${tail}` : tail;
    };
    return parts.map((name, i) => ({ name, path: join(i + 1) }));
  });
  /** The place shown: its name for the first crumb. */
  const place = $derived(listing?.places.find((p) => p.path === listing?.root));
  /** The folder as a person reads it. */
  const shown = $derived.by(() => {
    if (!listing) return '';
    if (library) return [place?.name, listing.path].filter(Boolean).join('/');
    return listing.path.startsWith('/') ? listing.path : `~/${listing.path}`;
  });
</script>

<dialog bind:this={dialog} aria-labelledby="folder-title" onclose={() => finish(null)}>
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={() => finish(null)} title="Cancel" aria-label="Cancel"
      ><XMark /></button
    >
    <h2 id="folder-title">{title}</h2>
    <button class="button primary" onclick={() => finish(listing?.path ?? null)} disabled={!listing}
      >Choose</button
    >
  </div>
  <div class="body scroll-well">
    {#if listing && listing.places.length > 1}
      <!-- Home, the connected drives, and the folders in config's browse (D-76). -->
      <div class="places">
        <HardDrive size={20} strokeWidth={1.75} aria-hidden="true" />
        <div class="segmented" role="radiogroup" aria-label="Drive">
          {#each listing.places as p (p.path)}
            <button role="radio" aria-checked={p.path === listing.root} class:on={p.path === listing.root} onclick={() => go(p.path)}>{p.name}</button>
          {/each}
        </div>
      </div>
    {/if}
    <nav class="crumbs" aria-label="Folder">
      <button class="link" onclick={() => go(listing?.root ?? '')}>{place?.name ?? 'Home'}</button>
      {#each crumbs as c (c.path)}
        <span class="dim">/</span>
        <button class="link" onclick={() => go(c.path)}>{c.name}</button>
      {/each}
    </nav>
    {#if error}
      <Problem>{error}</Problem>
    {:else if listing}
      <DirList dirs={listing.dirs} parent={listing.parent} ongo={go} />
      {#if !listing.dirs.length}<p class="dim small">No folders inside this one.</p>{/if}
      {#if newName === null}
        <button class="link new" onclick={startNew}>
          <FolderPlus size={18} strokeWidth={1.75} /> New folder
        </button>
      {:else}
        <form class="new-row" onsubmit={makeFolder}>
          <input
            type="text"
            bind:this={nameInput}
            bind:value={newName}
            placeholder="Folder name"
            aria-label="New folder name"
            autocapitalize="off"
            autocomplete="off"
            spellcheck="false"
            onkeydown={(e) =>
              e.key === 'Escape' && (e.stopPropagation(), e.preventDefault(), (newName = null))}
          />
          <button type="button" class="icon-btn flat" onclick={() => (newName = null)} title="Cancel" aria-label="Cancel"
            ><XMark /></button
          >
          <button type="submit" class="button primary" disabled={!newName.trim()}>Make</button>
        </form>
        {#if newError}<Problem>{newError}</Problem>{/if}
      {/if}
      <p class="dim small">Choose takes the folder you are in: {shown}</p>
    {/if}
  </div>
</dialog>

<style>
  .body {
    padding: var(--pad);
    overflow-y: auto;
    max-height: calc(100dvh - 120px);
  }
  .places {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }
  .places :global(svg) {
    flex: none;
    color: var(--fg-dim);
  }
  .places .segmented {
    flex: 1;
    min-width: 0;
    overflow-x: auto;
  }
  .crumbs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px;
    margin-bottom: 10px;
    font-size: 0.9rem;
  }
  .link {
    display: inline-flex;
    align-items: center;
    padding: 2px 6px;
    min-height: 30px;
    color: var(--accent);
  }
  .small {
    font-size: 0.85rem;
    margin: 10px 0 0;
  }
  .new {
    margin-top: 6px;
    gap: 6px;
  }
  .new-row {
    display: flex;
    gap: 8px;
    margin-top: 8px;
  }
  .new-row input {
    flex: 1;
  }
</style>
