<!-- The app shell (phase 0): a top bar, the folder tree, and the grid of the
     chosen folder; the loupe opens over everything.

     The address bar holds the place (#/f/<folder>/p/<photo>), so a reload
     or the phone's back gesture does the expected thing: opening a photo
     adds a history entry, moving between photos replaces it, so Back
     returns to the grid rather than stepping through every photo seen. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import {
    getFolders,
    getSettings,
    getPhotos,
    getStatus,
    rescan,
    updatePhoto,
    type DecisionPatch,
    type Folder,
    type Photo,
    type Settings,
  } from './lib/api';
  import { buildTree, findNode } from './lib/tree';
  import { keyAction } from './lib/cull';
  import { moveCursor } from './lib/gridnav';
  import FolderTree from './components/FolderTree.svelte';
  import Grid from './components/Grid.svelte';
  import Loupe from './components/Loupe.svelte';
  import Subfolders from './components/Subfolders.svelte';
  import TopBar from './components/TopBar.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';

  let libraryName = $state('Library');
  let scanning = $state(false);
  // Whether the folder list, and the open folder's photos, have arrived.
  // Until they have, an empty list means "not yet", not "none", so the
  // empty-folder message waits for them.
  let foldersLoaded = $state(false);
  let photosLoading = $state(false);
  let error = $state('');
  let folders = $state<Folder[]>([]);
  const tree = $derived(buildTree(folders));

  let folderId = $state<number | null>(null);
  let photos = $state<Photo[]>([]);
  let loupe = $state<number | null>(null); // index into photos
  // The current photo: the grid's highlight, the one open in the loupe, or
  // the one last open. The loupe and the grid share it, so closing the
  // loupe leaves the highlight where you were.
  let cursor = $state<number | null>(null);
  let gridColumns = $state(1);
  let gridFirstVisible = $state(0);
  let gridEl = $state<HTMLElement>();
  // True when the open photo was opened from the grid in this session, so
  // closing it can simply go Back. False after a reload on a photo link.
  let pushedPhoto = false;
  // The server's change counter as of our last load, and how many decisions
  // are still being saved (a reload waits for them, so it cannot show a
  // value from before the save).
  let generation = -1;
  let saving = 0;
  // Server-side settings (SPEC D-23). Until they load, the defaults.
  let settings = $state<Settings>({ auto_advance: false, backups: true });
  let settingsDialog = $state<SettingsDialog>();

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
      cursor = null;
      if (f !== null) {
        photosLoading = true;
        try {
          const fresh = await getPhotos(f);
          // A quicker click on another folder wins; drop this answer.
          if (folderId !== f) return;
          photos = fresh;
        } catch (e) {
          error = String(e);
        } finally {
          if (folderId === f) photosLoading = false;
        }
        gridEl?.scrollTo(0, 0);
      }
    }
    if (p === null) pushedPhoto = false;
    const i = p === null ? -1 : photos.findIndex((ph) => ph.id === p);
    loupe = i >= 0 ? i : null;
    if (loupe !== null) cursor = loupe;
  }

  function openFolder(id: number) {
    location.hash = `#/f/${id}`;
  }

  function openPhoto(i: number) {
    pushedPhoto = true;
    cursor = i;
    location.hash = `#/f/${folderId}/p/${photos[i].id}`;
  }

  function movePhoto(i: number) {
    history.replaceState(null, '', `#/f/${folderId}/p/${photos[i].id}`);
    loupe = i;
    cursor = i;
  }

  // --- culling -------------------------------------------------------------

  /** Change a photo's decision at once on screen, then save it. On failure
   *  the old values come back and the error shows. */
  async function decide(i: number, patch: DecisionPatch, advance: boolean) {
    const photo = photos[i];
    const before = { flag: photo.flag, rating: photo.rating, color: photo.color };
    Object.assign(photo, patch);
    // Shift advances once; auto-advance always does. In the loupe that
    // shows the next photo; in the grid it moves the highlight.
    if ((advance || settings.auto_advance) && i + 1 < photos.length) {
      if (loupe !== null) movePhoto(i + 1);
      else cursor = i + 1;
    }
    saving++;
    try {
      Object.assign(photo, await updatePhoto(photo.id, patch));
    } catch (e) {
      Object.assign(photo, before);
      error = String(e);
    } finally {
      saving--;
    }
  }

  function closePhoto() {
    if (pushedPhoto) history.back();
    else history.replaceState(null, '', `#/f/${folderId}`);
    pushedPhoto = false;
    loupe = null;
  }

  // --- keyboard culling in the grid ----------------------------------------
  //
  // Arrow keys (and Home / End) move the highlight; the culling keys act
  // on it; Space or Enter opens it; Escape clears it. The loupe has its own
  // keys, so this only runs while it is closed. A click still opens a
  // photo (option A, Phil, 2026-12-01).

  function onGridKey(e: KeyboardEvent) {
    if (loupe !== null || folderId === null || !photos.length) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    // Not while a dialog is open, or while typing.
    if (document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest('input, textarea, select')) return;

    const moved = moveCursor(e.key, cursor, photos.length, gridColumns, gridFirstVisible);
    if (moved !== null) {
      e.preventDefault();
      cursor = moved;
      return;
    }
    if (cursor === null) return;
    const cull = keyAction(e.code, e.shiftKey, photos[cursor]);
    if (cull) {
      e.preventDefault();
      if (!e.repeat) decide(cursor, cull.patch, cull.advance);
    } else if (e.key === 'Enter' || e.key === ' ') {
      // A focused button (Tab) handles its own Enter / Space.
      if (t?.closest('button, a')) return;
      e.preventDefault();
      openPhoto(cursor);
    } else if (e.key === 'Escape') {
      cursor = null;
    }
  }

  // --- live updates --------------------------------------------------------
  //
  // The server watches the library and rescans on its own (SPEC 3.4). The
  // page asks for the status every few seconds while it is visible; when
  // the change counter has moved, it reloads the folder list and the open
  // folder. Polling a tiny JSON is simpler than a push channel and costs
  // nothing noticeable at this scale.

  const POLL_MS = 5000;
  const POLL_SCANNING_MS = 1000;

  async function refresh() {
    const s = await getStatus();
    libraryName = s.library;
    scanning = s.scanning;
    if (s.generation !== generation && saving === 0) {
      generation = s.generation;
      folders = await getFolders();
      foldersLoaded = true;
      if (folderId !== null) await reloadPhotos();
    }
  }

  /** Fetch the open folder again, keeping the loupe on the same photo.
   *  If that photo is gone, the loupe stays at the same position. */
  async function reloadPhotos() {
    const f = folderId;
    if (f === null) return;
    const openId = cursor !== null ? photos[cursor]?.id : null;
    const fresh = await getPhotos(f);
    if (folderId !== f) return; // the folder changed while loading
    photos = fresh;
    if (cursor !== null) {
      const i = fresh.findIndex((p) => p.id === openId);
      cursor = i >= 0 ? i : fresh.length ? Math.min(cursor, fresh.length - 1) : null;
    }
    if (loupe !== null) {
      const i = fresh.findIndex((p) => p.id === openId);
      if (i >= 0) movePhoto(i);
      else if (fresh.length) movePhoto(Math.min(loupe, fresh.length - 1));
      else closePhoto();
    }
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  function poll() {
    clearTimeout(timer);
    if (document.visibilityState !== 'visible') return; // resumes on return
    refresh()
      .catch(() => {
        /* the server may be restarting; try again next time */
      })
      .finally(() => {
        timer = setTimeout(poll, scanning ? POLL_SCANNING_MS : POLL_MS);
      });
  }

  async function startRescan() {
    scanning = true;
    await rescan();
    setTimeout(poll, 300);
  }

  onMount(() => {
    getSettings()
      .then((v) => (settings = v.settings))
      .catch(() => {
        /* defaults until the next load */
      });
    refresh()
      .then(applyHash)
      .catch((e) => (error = String(e)))
      .finally(() => (timer = setTimeout(poll, POLL_MS)));
    window.addEventListener('hashchange', applyHash);
    document.addEventListener('visibilitychange', poll);
    return () => {
      clearTimeout(timer);
      window.removeEventListener('hashchange', applyHash);
      document.removeEventListener('visibilitychange', poll);
    };
  });
</script>

<div class="app" class:has-folder={folderId !== null}>
  <TopBar
    where={folderLabel}
    count={photos.length}
    inFolder={folderId !== null}
    {upHref}
    {scanning}
    onrescan={startRescan}
    onsettings={() => settingsDialog?.show()}
  />

  <aside class="folders">
    {#if tree}
      <FolderTree root={tree} {libraryName} selected={folderId} onselect={openFolder} />
    {:else if scanning}
      <p class="note">Scanning the library...</p>
    {:else if foldersLoaded}
      <p class="note">No photos found.</p>
    {:else}
      <p class="note later">Loading...</p>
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
        <Grid
          {photos}
          scroller={gridEl}
          current={cursor}
          bind:columns={gridColumns}
          bind:firstVisible={gridFirstVisible}
          onopen={openPhoto}
        />
      {:else if subfolders.length}
        <!-- Subfolders only: nothing more to say. -->
      {:else if scanning}
        <p class="note">Scanning the library...</p>
      {:else if photosLoading}
        <p class="note later">Loading...</p>
      {:else}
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

<svelte:window onkeydown={onGridKey} />

<SettingsDialog bind:this={settingsDialog} onchange={(s) => (settings = s)} />

<style>
  .app {
    height: 100%;
    display: grid;
    /* minmax(0, 1fr), not 1fr: a plain 1fr column will not shrink below
       its content's width, so 512 px thumbnails pushed the page wider than
       a phone screen. */
    grid-template-columns: 280px minmax(0, 1fr);
    /* The bar's row includes the status bar's height in a home-screen app. */
    grid-template-rows: calc(var(--bar-h) + env(safe-area-inset-top)) minmax(0, 1fr);
    grid-template-areas:
      'bar bar'
      'folders stage';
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
  /* Shown only if loading takes a while: a folder that loads in a blink
     shows nothing in between, rather than a flash of "Loading...". The
     delay is pure CSS, so there is no timer to clean up. */
  .note.later {
    animation: later 0s 500ms backwards;
  }
  @keyframes later {
    from {
      visibility: hidden;
    }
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
  }
</style>
