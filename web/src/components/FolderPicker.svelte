<!-- Pick a folder on the server, inside a place it may open: home, and
     the folders in config's `browse` (D-76). Copied from glitchRx's
     FolderPicker.svelte (SPEC D-9), folders only. `pick` resolves with the
     chosen folder (relative to home, "" for home itself, or in full in
     another place), or null if cancelled.

     In the desktop app, `pick` opens the system's folder dialog instead,
     which goes anywhere, and resolves with the folder in full.

     New folder makes one inside the folder shown and opens it; only when
     asked, the app never makes folders by itself. -->
<script lang="ts">
  import { FolderPlus, X } from '@lucide/svelte';
  import DirList from './DirList.svelte';
  import { listDirs, newDir, type DirListing } from '../lib/api';
  import { nativeFolders, pickFolderNatively } from '../lib/desktop';

  let dialog: HTMLDialogElement;
  let title = $state('Choose a folder');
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
      listing = await listDirs(path);
      error = null;
    } catch (e) {
      // A remembered folder that has gone: start from home instead.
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
      listing = await newDir(listing.path, newName.trim());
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
  const shown = $derived(listing ? (listing.path.startsWith('/') ? listing.path : `~/${listing.path}`) : '');
</script>

<dialog bind:this={dialog} aria-labelledby="folder-title" onclose={() => finish(null)}>
  <div class="head">
    <button class="icon-btn" onclick={() => finish(null)} title="Cancel" aria-label="Cancel"
      ><X size={20} strokeWidth={1.75} /></button
    >
    <h2 id="folder-title">{title}</h2>
    <button class="choose" onclick={() => finish(listing?.path ?? null)} disabled={!listing}
      >Choose</button
    >
  </div>
  <div class="body">
    {#if listing && listing.places.length > 1}
      <!-- Home and the folders listed in config's browse (D-76). -->
      <div class="segmented places" role="radiogroup" aria-label="Place">
        {#each listing.places as p (p.path)}
          <button role="radio" aria-checked={p.path === listing.root} class:on={p.path === listing.root} onclick={() => go(p.path)}>{p.name}</button>
        {/each}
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
      <p class="err">{error}</p>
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
          <button type="button" class="icon-btn" onclick={() => (newName = null)} title="Cancel" aria-label="Cancel"
            ><X size={20} strokeWidth={1.75} /></button
          >
          <button type="submit" class="button primary" disabled={!newName.trim()}>Make</button>
        </form>
        {#if newError}<p class="err small">{newError}</p>{/if}
      {/if}
      <p class="dim small">Choose takes the folder you are in: {shown}</p>
    {/if}
  </div>
</dialog>

<style>
  .head {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 8px;
    padding: 4px 10px 4px 4px;
    border-bottom: var(--hairline);
  }
  .head h2 {
    font-size: 1.1rem;
    text-align: center;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .choose {
    color: var(--accent);
    font-weight: 600;
    padding: 8px 6px;
  }
  .choose:disabled {
    color: var(--fg-dim);
    cursor: default;
  }
  .body {
    padding: var(--pad);
    overflow-y: auto;
    max-height: calc(100dvh - 120px);
    background: var(--bg);
  }
  .places {
    margin-bottom: 8px;
    max-width: 100%;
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
  .err {
    color: var(--danger);
  }
</style>
