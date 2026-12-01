<!-- The app shell (phase 0): a top bar, the folder tree, and the grid of the
     chosen folder; the loupe opens over everything.

     The address bar holds the place (#/f/<folder>/p/<photo>), so a reload
     or the phone's back gesture does the expected thing: opening a photo
     adds a history entry, moving between photos replaces it, so Back
     returns to the grid rather than stepping through every photo seen. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { ChevronLeft, RefreshCw } from '@lucide/svelte';
  import {
    getFolders,
    getPhotos,
    getStatus,
    rescan,
    updatePhoto,
    type DecisionPatch,
    type Folder,
    type Photo,
  } from './lib/api';
  import { buildTree, findNode } from './lib/tree';
  import FolderTree from './components/FolderTree.svelte';
  import Grid from './components/Grid.svelte';
  import Loupe from './components/Loupe.svelte';
  import Subfolders from './components/Subfolders.svelte';

  let libraryName = $state('Library');
  let scanning = $state(false);
  let error = $state('');
  let folders = $state<Folder[]>([]);
  const tree = $derived(buildTree(folders));

  let folderId = $state<number | null>(null);
  let photos = $state<Photo[]>([]);
  let loupe = $state<number | null>(null); // index into photos
  let gridEl = $state<HTMLElement>();
  // True when the open photo was opened from the grid in this session, so
  // closing it can simply go Back. False after a reload on a photo link.
  let pushedPhoto = false;

  const folder = $derived(folders.find((f) => f.id === folderId) ?? null);
  const folderLabel = $derived(folder ? folder.path || libraryName : '');
  // The phone's back arrow goes up one folder. From a top-level folder (or
  // the root) it goes to the folder list.
  const upHref = $derived.by(() => {
    const parent = folder?.parent == null ? null : folders.find((f) => f.id === folder.parent);
    return parent && parent.path !== '' ? `#/f/${parent.id}` : '#/';
  });
  // Subfolders of the open folder that hold photos somewhere below them.
  const subfolders = $derived(
    tree && folderId !== null ? (findNode(tree, folderId)?.children ?? []) : [],
  );

  // --- address bar -------------------------------------------------------

  function parseHash(): { f: number | null; p: number | null } {
    const m = location.hash.match(/^#\/f\/(\d+)(?:\/p\/(\d+))?$/);
    return { f: m ? Number(m[1]) : null, p: m?.[2] ? Number(m[2]) : null };
  }

  async function applyHash() {
    const { f, p } = parseHash();
    if (f !== folderId) {
      folderId = f;
      photos = [];
      loupe = null;
      if (f !== null) {
        try {
          photos = await getPhotos(f);
        } catch (e) {
          error = String(e);
        }
        gridEl?.scrollTo(0, 0);
      }
    }
    if (p === null) pushedPhoto = false;
    const i = p === null ? -1 : photos.findIndex((ph) => ph.id === p);
    loupe = i >= 0 ? i : null;
  }

  function openFolder(id: number) {
    location.hash = `#/f/${id}`;
  }

  function openPhoto(i: number) {
    pushedPhoto = true;
    location.hash = `#/f/${folderId}/p/${photos[i].id}`;
  }

  function movePhoto(i: number) {
    history.replaceState(null, '', `#/f/${folderId}/p/${photos[i].id}`);
    loupe = i;
  }

  // --- culling -------------------------------------------------------------

  /** Change a photo's decision at once on screen, then save it. On failure
   *  the old values come back and the error shows. */
  async function decide(i: number, patch: DecisionPatch, advance: boolean) {
    const photo = photos[i];
    const before = { flag: photo.flag, rating: photo.rating, color: photo.color };
    Object.assign(photo, patch);
    if (advance && i + 1 < photos.length) movePhoto(i + 1);
    try {
      Object.assign(photo, await updatePhoto(photo.id, patch));
    } catch (e) {
      Object.assign(photo, before);
      error = String(e);
    }
  }

  function closePhoto() {
    if (pushedPhoto) history.back();
    else history.replaceState(null, '', `#/f/${folderId}`);
    pushedPhoto = false;
    loupe = null;
  }

  // --- scanning ----------------------------------------------------------

  async function refresh() {
    const s = await getStatus();
    libraryName = s.library;
    scanning = s.scanning;
    folders = await getFolders();
    if (scanning) setTimeout(refresh, 1000);
  }

  async function startRescan() {
    scanning = true;
    await rescan();
    setTimeout(refresh, 300);
  }

  onMount(() => {
    refresh()
      .then(applyHash)
      .catch((e) => (error = String(e)));
    window.addEventListener('hashchange', applyHash);
    return () => window.removeEventListener('hashchange', applyHash);
  });
</script>

<div class="app" class:has-folder={folderId !== null}>
  <header class="bar">
    {#if folderId !== null}
      <a class="icon-btn back" href={upHref} aria-label="Up one folder">
        <ChevronLeft size={22} strokeWidth={1.75} />
      </a>
    {/if}
    <h1 class="brand">photoRx</h1>
    <span class="where">{folderLabel}</span>
    <span class="count">{photos.length ? `${photos.length.toLocaleString()} photos` : ''}</span>
    <button
      class="icon-btn"
      class:spinning={scanning}
      aria-label={scanning ? 'Scanning the library' : 'Rescan the library'}
      title={scanning ? 'Scanning...' : 'Rescan the library'}
      disabled={scanning}
      onclick={startRescan}
    >
      <RefreshCw size={20} strokeWidth={1.75} />
    </button>
  </header>

  <aside class="folders">
    {#if tree}
      <FolderTree root={tree} {libraryName} selected={folderId} onselect={openFolder} />
    {:else if scanning}
      <p class="note">Scanning the library...</p>
    {:else}
      <p class="note">No photos found.</p>
    {/if}
  </aside>

  <main class="stage" bind:this={gridEl}>
    {#if error}
      <p class="note">{error}</p>
    {:else if folderId === null}
      <p class="note">Choose a folder.</p>
    {:else}
      {#if subfolders.length}
        <Subfolders nodes={subfolders} onselect={openFolder} />
      {/if}
      {#if photos.length}
        <Grid {photos} onopen={openPhoto} />
      {:else if !subfolders.length}
        <p class="note">No photos in this folder.</p>
      {/if}
    {/if}
  </main>
</div>

{#if loupe !== null && photos[loupe]}
  <Loupe
    {photos}
    index={loupe}
    onmove={movePhoto}
    onclose={closePhoto}
    ondecide={(patch, advance) => loupe !== null && decide(loupe, patch, advance)}
  />
{/if}

<style>
  .app {
    height: 100%;
    display: grid;
    /* minmax(0, 1fr), not 1fr: a plain 1fr column will not shrink below
       its content's width, so 512 px thumbnails pushed the page wider than
       a phone screen. */
    grid-template-columns: 280px minmax(0, 1fr);
    grid-template-rows: var(--bar-h) 1fr;
    grid-template-areas:
      'bar bar'
      'folders stage';
  }
  .bar {
    grid-area: bar;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 6px 0 16px;
    background: var(--bar);
    backdrop-filter: saturate(180%) blur(20px);
    border-bottom: var(--hairline);
    z-index: 1;
  }
  .brand {
    font-size: 1.3rem;
  }
  .where {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--fg-dim);
  }
  .count {
    flex: none;
    color: var(--fg-dim);
    font-size: 0.85rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .back {
    display: none;
  }
  .spinning :global(svg) {
    animation: spin 1s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .folders {
    grid-area: folders;
    overflow-y: auto;
    background: var(--card);
    border-right: var(--hairline);
  }
  .stage {
    grid-area: stage;
    overflow-y: auto;
    background: var(--stage);
    color: var(--stage-fg);
  }
  .note {
    padding: var(--pad);
    margin: 0;
    color: var(--fg-dim);
  }
  .stage .note {
    color: var(--stage-fg);
    opacity: 0.7;
  }

  /* Phones: one column at a time. The folder list, or the grid with a
     back arrow in the bar. */
  @media (max-width: 720px) {
    .app {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas:
        'bar'
        'stage';
    }
    .folders {
      grid-area: stage;
      border-right: none;
    }
    .stage {
      display: none;
    }
    .has-folder .folders {
      display: none;
    }
    .has-folder .stage {
      display: block;
    }
    .has-folder .back {
      display: inline-grid;
      margin-left: -10px;
    }
    .has-folder .brand {
      display: none;
    }
    .bar {
      padding-left: 12px;
    }
  }
</style>
