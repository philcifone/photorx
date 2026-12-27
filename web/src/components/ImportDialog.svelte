<!-- Import's window: the shoot's folder, then the copy, then how it went. The
     copy runs on the server: the window may close, and the phone may lock. -->
<script lang="ts">
  import XMark from 'rx-ui/XMark.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import { cardThumb } from '../lib/api';
  import { byMonth, folderName, gigabytes, monthName, today } from '../lib/card';
  import { found, importing } from '../lib/import.svelte';
  import { lower } from '../lib/rise';

  let { libraryName, onshow }: { libraryName: string; onshow: (folder: number) => void } = $props();

  let dialog: HTMLDialogElement;
  let picker = $state<ReturnType<typeof FolderPicker>>();
  let date = $state('');
  let name = $state('');
  let videos = $state(false);
  /** A folder for each month, and their names by month. */
  let split = $state(false);
  let names = $state<Record<string, string>>({});
  /** Chosen in the picker; null for the folder used last time. */
  let into = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');

  const p = $derived(importing.photos);
  const job = $derived(importing.job);
  const folder = $derived(folderName(date, name));
  const place = $derived(into ?? (p?.into ? `${libraryName}/${p.into}` : libraryName));
  const files = $derived(importing.chosen.flatMap((c) => c.files));
  const months = $derived(byMonth(importing.chosen, videos ? importing.videos : []));
  const splits = $derived(split && months.length > 1);
  const folders = $derived(
    splits
      ? months.map((m) => ({ name: folderName(m.id, names[m.id] ?? ''), files: m.files.map((f) => f.path) }))
      : [{ name: folder, files: months.flatMap((m) => m.files.map((f) => f.path)) }],
  );
  /** Each month starts with the name typed for the one folder. */
  function splitUp(on: boolean) {
    if (on) names = Object.fromEntries(months.map((m) => [m.id, names[m.id] || name]));
  }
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
        date = today();
        name = '';
        split = false;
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

  async function change() {
    const to = await picker?.pick('Import into', into ?? p?.into_place ?? null);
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
        {#if !splits}
          <label class="row"><span>Date</span><input type="text" bind:value={date} autocomplete="off" /></label>
          <label class="row">
            <span>Name</span>
            <input type="text" bind:value={name} placeholder="Name, if any" autocomplete="off" autocapitalize="off" />
          </label>
        {/if}
        {#if months.length > 1}
          <label class="row">
            <span class="text">
              <span>Split by month</span>
              <span class="dim small">{months.length} folders, by when the photos were taken</span>
            </span>
            <input type="checkbox" class="switch" bind:checked={split} onchange={(e) => splitUp(e.currentTarget.checked)} />
          </label>
        {/if}
      </div>
      {#if splits}
        {#each months as m (m.id)}
          <div class="group month">
            <p class="line">
              <span>{monthName(m.id)}</span>
              <span class="dim small">{m.cells.length ? n(m.cells.length, 'photo') : n(m.files.length, 'video')}</span>
            </p>
            {#if m.cells.length}
              <div class="faces">
                {#each m.cells.slice(0, 5) as c (c.key)}
                  <img src={cardThumb(importing.open ?? '', c.face.path)} alt="" loading="lazy" decoding="async" />
                {/each}
              </div>
            {/if}
            <label class="named">
              <span class="mono">{m.id}_</span>
              <input
                type="text"
                bind:value={names[m.id]}
                placeholder="Name, if any"
                aria-label="Name for {monthName(m.id)}"
                autocomplete="off"
                autocapitalize="off"
              />
            </label>
          </div>
        {/each}
      {:else}<p class="dim small path">{place}/{folder}</p>{/if}
      {#if importing.videos.length}
        <div class="group">
          <label class="row">
            <span class="text">
              <span>Copy the {n(importing.videos.length, 'video')} too</span>
              <span class="dim small">{gigabytes(size(importing.videos))}. photoRx does not show videos.</span>
            </span>
            <input type="checkbox" class="switch" bind:checked={videos} />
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
        disabled={busy || folders.some((f) => !f.name) || !!short || (!files.length && !videos)}
        onclick={() => run(() => importing.start(into, folders))}>Import</button
      >
    {:else if !job.finished}
      <button class="button" onclick={() => run(importing.stop)}>Stop</button>
    {:else if job.left}
      <button class="button" onclick={() => { importing.window = null; importing.job = null; }}>Close</button>
      <button class="button primary" disabled={busy} onclick={() => run(() => importing.again())}>
        {job.stopped ? 'Carry on' : 'Try again'}
      </button>
    {:else}
      {#if importing.open}
        <button class="button" disabled={busy} onclick={() => run(async () => { if (importing.open && (await importing.eject(importing.open))) close(); else error = importing.error; })}>Eject card</button>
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
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 6px;
  }
  .faces img {
    width: 100%;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 6px;
    background: var(--fill);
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
