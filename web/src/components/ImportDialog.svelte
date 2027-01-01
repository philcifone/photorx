<!-- Import's window: the shoot's folder, then the copy, then how it went. The
     copy runs on the server: the window may close, and the phone may lock. -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import SwitchKey from 'rx-ui/SwitchKey.svelte';
  import { cardThumb } from '../lib/api';
  import { folderName, gigabytes, inParts, SPLITS, today } from '../lib/card';
  import { found, importing } from '../lib/import.svelte';
  import { lower } from '../lib/rise';
  import { storageGet, storageSet } from '../editor/lib/storage';

  let { libraryName, onshow }: { libraryName: string; onshow: (folder: number) => void } = $props();

  let dialog: HTMLDialogElement;
  let picker = $state<ReturnType<typeof FolderPicker>>();
  /** Where the folder's date comes from. The one used last is remembered on
   *  the device; whatever it is, the date can be typed over, or left out. */
  type Dated = 'import' | 'taken' | 'none';
  const DATED: { id: Dated; label: string }[] = [
    { id: 'import', label: 'Import' },
    { id: 'taken', label: 'Taken' },
    { id: 'none', label: 'None' },
  ];
  const DATED_KEY = 'photorx.importDate';
  let dated = $state<Dated>('import');
  let date = $state('');
  let name = $state('');
  let videos = $state(false);
  /** The way it is split into several folders, by its id (SPLITS), and the
   *  folders' names by part. */
  let splitBy = $state<string | null>(null);
  let names = $state<Record<string, string>>({});
  /** Chosen in the picker: relative to the library ('' is the library), or
   *  in full from the desktop app's dialog; null for the one used last time. */
  let into = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');

  const p = $derived(importing.photos);
  /** The card it came from, while that can still be ejected. */
  const card = $derived.by(() => {
    const id = importing.from ?? importing.open;
    return importing.cards.some((c) => c.id === id && c.state === 'ready') ? id : null;
  });
  const job = $derived(importing.job);
  const folder = $derived(folderName(date, name));
  const place = $derived.by(() => {
    const to = into ?? p?.into ?? '';
    return to.startsWith('/') ? to : [libraryName, to].filter(Boolean).join('/');
  });
  const files = $derived(importing.chosen.flatMap((c) => c.files));
  const extra = $derived(videos ? importing.videos : []);
  /** The splits that would make more than one folder of this. */
  const ways = $derived(
    SPLITS.map((s) => ({ ...s, parts: inParts(importing.chosen, extra, s) })).filter((s) => s.parts.length > 1),
  );
  const way = $derived(ways.find((w) => w.id === splitBy) ?? null);
  /** How a part's folder starts: its own month, one date for all, or nothing. */
  const start = (part: string) => (dated === 'taken' ? part : date);
  const folders = $derived(
    way
      ? way.parts.map((m) => ({ name: folderName(start(m.id), names[m.id] ?? ''), files: m.files.map((f) => f.path) }))
      : [{ name: folder, files: [...files, ...extra].map((f) => f.path) }],
  );
  const unnamed = $derived(folders.some((f) => !f.name));
  /** Two parts under one name would end up in one folder. */
  const twice = $derived(new Set(folders.map((f) => f.name.toLowerCase())).size < folders.length);
  /** Chosen again, though the library has them. */
  const again = $derived(importing.chosen.filter((c) => c.here).length);

  function setDated(to: Dated, keep = true) {
    dated = to;
    date = to === 'import' ? today() : to === 'taken' ? (importing.chosen[0]?.taken.slice(0, 10) ?? '') : '';
    if (keep) storageSet(DATED_KEY, to);
  }
  /** Each part starts with the name typed for the one folder, and dated by
   *  when it was taken, which is what tells the folders apart. */
  function setSplit(id: string, on: boolean) {
    splitBy = on ? id : null;
    const w = ways.find((x) => x.id === id);
    if (!on || !w) return;
    names = Object.fromEntries(w.parts.map((m) => [m.id, names[m.id] || name]));
    setDated('taken', false);
  }

  let innerWidth = $state(window.innerWidth);
  /** A part's first few pictures; how many more there are is a number, so
   *  the card is not read for pictures nobody asked to see. */
  const FACES = $derived(innerWidth <= 760 ? 3 : 5);
  const size = (list: { size: number }[]) => list.reduce((n, f) => n + f.size, 0);
  const bytes = $derived(size(files) + (videos ? size(importing.videos) : 0));
  /** The server keeps 1 GB free. */
  const short = $derived(p?.room != null && bytes + 2 ** 30 > p.room ? bytes + 2 ** 30 - p.room : 0);
  const safe = $derived((job?.copied ?? 0) + (job?.skipped ?? 0));
  const n = (x: number, one: string) => `${x.toLocaleString()} ${x === 1 ? one : `${one}s`}`;

  $effect(() => {
    if (importing.window && !dialog.open) {
      error = '';
      if (importing.window === 'folder') {
        const last = storageGet(DATED_KEY);
        setDated(DATED.find((d) => d.id === last)?.id ?? 'import', false);
        name = '';
        splitBy = null;
        names = {};
        into = null;
        videos = false;
      }
      dialog.showModal();
    } else if (!importing.window && dialog.open) void lower(dialog);
  });

  function close() {
    importing.window = null;
    // Its end was read.
    if (job?.finished && !job.left) importing.job = null;
  }

  /** Leave for one of the new folders. */
  function show(i: number) {
    const id = job?.folder_ids?.[i];
    close();
    if (id != null) onshow(id);
  }

  async function run(what: () => Promise<unknown>) {
    busy = true;
    error = '';
    try {
      await what();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  /** Start it, and go to where the photos come in. */
  async function begin() {
    const folder = await importing.start(into, folders);
    if (folder !== null) onshow(folder);
  }

  async function change() {
    if (!p) return;
    const full = into?.startsWith('/') ? into : p.into_full;
    const to = await picker?.pickInLibrary('Import into', into ?? p.into, full);
    if (to != null) into = to;
  }

  const title = $derived(
    importing.window === 'folder' || !job
      ? `Import ${n(importing.chosen.length, 'photo')}`
      : !job.finished
        ? 'Importing'
        : job.stopped === 'card'
          ? 'Card taken out'
          : job.stopped === 'full'
            ? 'Disk full'
            : job.stopped === 'asked'
              ? 'Stopped'
              : job.errors.length
                ? `${n(job.errors.length, 'photo')} did not copy`
                : 'Imported',
  );
</script>

<svelte:window bind:innerWidth />

<dialog
  bind:this={dialog}
  class="rises"
  aria-labelledby="import-title"
  oncancel={(e) => {
    e.preventDefault(); // Escape, and Android's Back
    close();
  }}
>
  <div class="window-head closes">
    <h2 id="import-title">{title}</h2>
    <button class="icon-btn flat" onclick={close} title="Close" aria-label="Close"><XMark /></button>
  </div>
  <div class="body">
    {#if importing.window === 'folder' || !job}
      <h3 class="section-label">Folder</h3>
      <div class="group">
        <div class="row">
          <span>In</span>
          <span class="path dim">{place}</span>
          <button class="button" onclick={change}>Change</button>
        </div>
        <div class="row">
          <span>Date</span>
          <div class="segmented" role="group" aria-label="The folder's date">
            {#each DATED as d (d.id)}
              <button class={{ on: dated === d.id }} aria-pressed={dated === d.id} onclick={() => setDated(d.id)}>{d.label}</button>
            {/each}
          </div>
        </div>
        {#if !way}
          <label class="row">
            <span class="dim">Starts with</span>
            <input type="text" bind:value={date} placeholder="Nothing" aria-label="The folder's date" autocomplete="off" />
          </label>
          <label class="row">
            <span>Name</span>
            <input type="text" bind:value={name} placeholder="Name, if any" autocomplete="off" autocapitalize="off" />
          </label>
        {/if}
        {#each ways as w (w.id)}
          <label class="row">
            <span class="text">
              <span>{w.label}</span>
              <span class="dim small">{w.parts.length} folders, {w.each}</span>
            </span>
            <SwitchKey on={splitBy === w.id} label={w.label} onclick={() => setSplit(w.id, splitBy !== w.id)} />
          </label>
        {/each}
      </div>
      {#if way}
        {#each way.parts as m (m.id)}
          <div class="group month">
            <p class="line">
              <span>{way.title(m.id)}</span>
              <span class="dim small">{m.cells.length ? n(m.cells.length, 'photo') : n(m.files.length, 'video')}</span>
            </p>
            {#if m.cells.length}
              <div class="faces" style:--n={FACES + 1}>
                {#each m.cells.slice(0, FACES) as c (c.key)}
                  <img src={cardThumb(importing.open ?? '', c.face.path)} alt="" loading="lazy" decoding="async" />
                {/each}
                {#if m.cells.length > FACES}<span class="more">+{(m.cells.length - FACES).toLocaleString()}</span>{/if}
              </div>
            {/if}
            <label class="named">
              {#if start(m.id)}<span class="mono">{start(m.id)}_</span>{/if}
              <input
                type="text"
                bind:value={names[m.id]}
                placeholder={start(m.id) ? 'Name, if any' : 'Name'}
                aria-label="Name for {way.title(m.id)}"
                autocomplete="off"
                autocapitalize="off"
              />
            </label>
          </div>
        {/each}
      {:else}<p class="dim small path">{place}/{folder}</p>{/if}
      {#if unnamed}<p class="err small">{way ? 'Each folder needs' : 'The folder needs'} a date or a name.</p>
      {:else if twice}<p class="err small">Two folders have the same name.</p>{/if}
      {#if again}
        <p class="small">
          {again === importing.chosen.length ? (again === 1 ? 'It is' : 'They are') : `${again.toLocaleString()} of them ${again === 1 ? 'is' : 'are'}`}
          in the library already. This copies {again === 1 ? 'it' : 'them'} again, and leaves the ones there alone.
        </p>
      {/if}
      {#if importing.videos.length}
        <div class="group">
          <label class="row">
            <span class="text">
              <span>Copy the {n(importing.videos.length, 'video')} too</span>
              <span class="dim small">{gigabytes(size(importing.videos))}. photoRx does not show videos.</span>
            </span>
            <SwitchKey on={videos} label="Copy the videos too" onclick={() => (videos = !videos)} />
          </label>
        </div>
      {/if}
      {#if short}
        <p class="err small">Not enough room: {gigabytes(short)} more is needed.</p>
      {:else}
        <p class="dim small">{gigabytes(bytes)} to copy{p?.room != null ? `, ${gigabytes(p.room)} free` : ''}</p>
      {/if}
    {:else}
      <p class="big">
        {#if !job.finished}{safe.toLocaleString()} of {job.total.toLocaleString()}
        {:else if job.left}{safe.toLocaleString()} of {job.total.toLocaleString()} are safe
        {:else}{n(safe, 'file')}, all checked{/if}
      </p>
      <progress max={job.total_bytes || 1} value={job.finished && !job.left ? job.total_bytes || 1 : job.bytes}></progress>
      {#if !job.finished}
        <p class="small mono">{job.current}</p>
        <p class="dim small">
          {gigabytes(job.bytes)} of {gigabytes(job.total_bytes)}, into {job.folders.join(', ')}. You can close this: the copy carries on.
        </p>
      {:else if job.stopped === 'card'}
        <p class="dim small">Those are in the library, each one checked. Put the card back to carry on with the other {job.left}.</p>
      {:else if job.stopped === 'full'}
        <p class="dim small">{n(job.left, 'file')} did not fit, and nothing is half copied. Make room, then carry on.</p>
      {:else if job.stopped === 'asked'}
        <p class="dim small">{n(job.left, 'file')} not copied. Nothing is half copied.</p>
      {:else}
        {#if job.folders.length === 1}<p class="dim small path">In {job.folders[0]}.</p>{:else}
          <div class="group">
            {#each job.folders as f, i (f)}
              <div class="row">
                <span class="path name">{f.split('/').at(-1)}</span>
                <button class="button" disabled={job.folder_ids?.[i] == null} onclick={() => show(i)}>Show</button>
              </div>
            {/each}
          </div>
        {/if}
        {#if job.skipped}<p class="dim small">{n(job.skipped, 'file')} were there already.</p>{/if}
      {/if}
      {#each job.errors as [file, why] (file)}<p class="err small">{file}: {why}. It is still on the card.</p>{/each}
    {/if}
    {#if error}<p class="err small" role="alert">{error}</p>{/if}
  </div>
  <div class="foot">
    {#if importing.window === 'folder' || !job}
      <button class="button" onclick={close}>Cancel</button>
      <button
        class="button primary"
        disabled={busy || unnamed || twice || !!short || (!files.length && !videos)}
        onclick={() => run(begin)}>Import</button
      >
    {:else if !job.finished}
      <ConfirmKeys title="Stop" choices={[{ name: 'Stop importing', title: 'What is copied stays; the rest can be carried on', act: () => run(importing.stop) }]}>
        {#snippet key(ask)}<button class="button" onclick={ask}>Stop</button>{/snippet}
      </ConfirmKeys>
    {:else if job.left}
      <button class="button" onclick={() => { importing.window = null; importing.job = null; }}>Close</button>
      <button class="button primary" disabled={busy} onclick={() => run(() => importing.again())}>
        {job.stopped ? 'Carry on' : 'Try again'}
      </button>
    {:else}
      {#if card}
        <button class="button" disabled={busy} onclick={() => run(async () => { if (card && (await importing.eject(card))) close(); else error = importing.error; })}>Eject card</button>
      {/if}
      {#if job.folders.length === 1}
        <button class="button primary" disabled={!found(job)} onclick={() => show(0)}>Show photos</button>
      {:else}<button class="button primary" onclick={close}>Done</button>{/if}
    {/if}
  </div>
</dialog>

<FolderPicker bind:this={picker} />

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px var(--pad) var(--pad);
    overflow-y: auto;
  }
  p {
    margin: 0 4px;
    line-height: 1.4;
  }
  .section-label {
    margin: 4px 4px 0;
  }
  .group {
    --under: var(--card);
    padding: 4px 14px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 52px;
  }
  .row + .row {
    border-top: var(--hairline);
  }
  .row input[type='text'] {
    flex: 0 1 240px;
    text-align: right;
  }
  .row .path {
    flex: 1;
    min-width: 0;
    text-align: right;
  }
  .row .name {
    text-align: left;
  }
  .month {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
  }
  .month .line {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin: 0;
  }
  .faces {
    display: grid;
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
    gap: 6px;
  }
  .faces img {
    width: 100%;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 6px;
    background: var(--fill);
  }
  /* How many more there are, in the row's last place. */
  .more {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: 6px;
    background: var(--fill);
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }
  .named {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .named .mono {
    min-height: 0;
  }
  .named input {
    flex: 1;
    min-width: 0;
  }
  .path {
    overflow-wrap: anywhere;
  }
  .text {
    display: flex;
    flex-direction: column;
  }
  .small {
    font-size: 0.82rem;
  }
  .mono {
    min-height: 1.4em;
    font-family: var(--font-mono);
  }
  .big {
    font-size: 1.25rem;
    font-variant-numeric: tabular-nums;
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  .err {
    color: var(--danger);
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 10px var(--pad) 14px;
  }
</style>
