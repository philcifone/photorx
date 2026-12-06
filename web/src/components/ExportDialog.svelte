<!-- Export (SPEC D-25, D-30; option B, Phil, 2026-12-01): copy the photo
     files in the current view to the export folder. Three steps in one
     dialog: what and where, then progress, then what happened.

     0.14.0 (SPEC 9): What chooses among the photos' files (as before),
     their XMP sidecars (written into the data folder, never beside the
     photos) and a list of them (CSV or JSON, downloaded).

     The copy runs on the server and carries on if this dialog (or the
     page) is closed; opening Export again while it runs shows its
     progress. Nothing is ever overwritten (export.rs). -->
<script lang="ts">
  import { X } from '@lucide/svelte';
  import FolderPicker from './FolderPicker.svelte';
  import {
    cancelExport,
    exportProgress,
    getSettings,
    startExport,
    updateSettings,
    listLink,
    writeSidecars,
    type ExportProgress,
    type SettingsView,
    type SidecarsDone,
  } from '../lib/api';
  import { follow as download } from '../editor/lib/api';
  import { formatSize } from '../lib/exif';

  let dialog: HTMLDialogElement;
  let picker = $state<FolderPicker>();
  let step = $state<'form' | 'running' | 'done'>('form');
  let view = $state<SettingsView | null>(null);
  let error = $state('');

  // What to copy: the photos in view, in their order, and those among them
  // that no longer match the filter (Phil: include or exclude them).
  let ids = $state<number[]>([]);
  let stale = $state(new Set<number>());
  let includeStale = $state(false);
  let subfolder = $state('');
  let sidecars = $state(true);
  let progress = $state<ExportProgress | null>(null);

  type What = 'photos' | 'xmp' | 'list';
  const WHAT_KEY = 'photorx.export.what';
  const LIST_KEY = 'photorx.export.list';
  /** What to export, and the list's format: remembered on this device. */
  let what = $state<What>(remembered(WHAT_KEY, ['photos', 'xmp', 'list'], 'photos'));
  let listFormat = $state<'csv' | 'json'>(remembered(LIST_KEY, ['csv', 'json'], 'csv'));
  let busy = $state(false);
  /** What writing sidecars did, once it has. */
  let written = $state<SidecarsDone | null>(null);

  function remembered<T extends string>(key: string, allowed: T[], dflt: T): T {
    try {
      const v = localStorage.getItem(key) as T | null;
      return v && allowed.includes(v) ? v : dflt;
    } catch {
      return dflt;
    }
  }

  function remember(key: string, value: string) {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Private browsing: remembered for this visit only.
    }
  }

  function choose(w: What) {
    what = w;
    remember(WHAT_KEY, w);
  }

  function chooseFormat(f: 'csv' | 'json') {
    listFormat = f;
    remember(LIST_KEY, f);
  }

  /** The list's file name: the folder's name and today's date. */
  const listName = $derived.by(() => {
    const d = new Date();
    const day = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    const base = (baseName.trim() || 'photos').replace(/[/\\]/g, '-').replace(/^\.+/, '');
    return `${base || 'photos'}-${day}.${listFormat}`;
  });
  /** The folder's name, for the list's file name. */
  let baseName = $state('');

  /** A path as a shell reads it: quoted when it has to be. */
  const sh = (p: string) => (/^[\w@%+=:,./-]+$/.test(p) ? p : `'${p.replace(/'/g, `'\\''`)}'`);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const chosen = $derived(includeStale ? ids : ids.filter((id) => !stale.has(id)));
  const dest = $derived(
    view ? `${view.export.dir}${subfolder.trim() ? `/${subfolder.trim()}` : ''}` : '',
  );
  // The same rule the server applies to a folder name.
  const subfolderOk = $derived(
    subfolder.trim() === '' || (!subfolder.trim().startsWith('.') && !/[/\\]/.test(subfolder)),
  );

  /** Open on the photos in view. If an export is already running (from
   *  here or another device), show it instead. */
  export async function show(opts: { ids: number[]; stale: number[]; subfolder: string }) {
    clearTimeout(timer);
    error = '';
    ids = opts.ids;
    stale = new Set(opts.stale);
    includeStale = false;
    subfolder = opts.subfolder;
    baseName = opts.subfolder;
    step = 'form';
    progress = null;
    written = null;
    busy = false;
    dialog.showModal();
    try {
      const [v, p] = await Promise.all([getSettings(), exportProgress()]);
      view = v;
      if (p && !p.finished) follow(p);
    } catch (e) {
      error = String(e);
    }
  }

  async function changeFolder() {
    if (!view || !picker) return;
    const rel = await picker.pick('Export folder', view.export.rel);
    if (rel === null) return;
    try {
      view = await updateSettings({ export_dir: rel });
      error = '';
    } catch (e) {
      error = String(e);
    }
  }

  async function copy() {
    error = '';
    try {
      follow(await startExport(chosen, subfolder.trim(), sidecars));
    } catch (e) {
      error = String(e);
    }
  }

  /** Write the sidecars into the data folder (a moment, even for many). */
  async function writeXmp() {
    error = '';
    busy = true;
    try {
      written = await writeSidecars(chosen);
      step = 'done';
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  /** Make the list on the server and download it; the sheet closes. */
  async function downloadList() {
    error = '';
    busy = true;
    try {
      download(await listLink(chosen, listFormat, listName));
      close();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  /** Show progress until the copy finishes. */
  function follow(p: ExportProgress) {
    progress = p;
    step = p.finished ? 'done' : 'running';
    clearTimeout(timer);
    if (!p.finished) {
      timer = setTimeout(async () => {
        try {
          const next = await exportProgress();
          if (next) follow(next);
        } catch {
          timer = setTimeout(() => progress && follow(progress), 1000);
        }
      }, 400);
    }
  }

  async function stop() {
    try {
      const p = await cancelExport();
      if (p) progress = p;
    } catch (e) {
      error = String(e);
    }
  }

  function close() {
    clearTimeout(timer);
    dialog.close();
  }

  const plural = (n: number, one: string, many = `${one}s`) =>
    `${n.toLocaleString()} ${n === 1 ? one : many}`;
</script>

<dialog bind:this={dialog} aria-labelledby="export-title" onclose={() => clearTimeout(timer)}>
  <div class="head">
    <h2 id="export-title">
      {#if step === 'form' && what === 'xmp'}
        Sidecars for {plural(chosen.length, 'photo')}
      {:else if step === 'form' && what === 'list'}
        A list of {plural(chosen.length, 'photo')}
      {:else if step === 'form'}
        Export {plural(chosen.length, 'photo')}
      {:else if step === 'running'}
        Exporting
      {:else if written}
        Sidecars written
      {:else}
        Export finished
      {/if}
    </h2>
    <button class="icon-btn" onclick={close} title="Close" aria-label="Close">
      <X size={20} strokeWidth={1.75} />
    </button>
  </div>

  <div class="body">
    {#if step === 'form'}
      <div class="what segmented" role="radiogroup" aria-label="What to export">
        {#each [['photos', 'Photos'], ['xmp', 'XMP'], ['list', 'List']] as [id, label] (id)}
          <button role="radio" aria-checked={what === id} class:on={what === id} onclick={() => choose(id as What)}>
            {label}
          </button>
        {/each}
      </div>
      {#if stale.size > 0}
        <h3 class="section-label">Photos</h3>
        <section class="group">
          <div class="row">
            <span class="text">
              <span>{plural(stale.size, 'photo')} in view no longer {stale.size === 1 ? 'matches' : 'match'} the filter</span>
            </span>
            <div class="segmented" role="radiogroup" aria-label="Photos that no longer match">
              <button role="radio" aria-checked={includeStale} class:on={includeStale} onclick={() => (includeStale = true)}>Include</button>
              <button role="radio" aria-checked={!includeStale} class:on={!includeStale} onclick={() => (includeStale = false)}>Exclude</button>
            </div>
          </div>
        </section>
      {/if}

      {#if what === 'xmp'}
        <p class="dim small note">
          Each photo's flag, stars, color, title, caption and keywords, as an .xmp file other programs read.
          They are saved in photoRx's data folder, not with the photos, and only for photos with something to
          say. Notes stay private.
        </p>
      {:else if what === 'list'}
        <h3 class="section-label">Format</h3>
        <section class="group">
          <div class="row">
            <span class="text">
              <span>{listFormat === 'csv' ? 'CSV' : 'JSON'}</span>
              <span class="dim small">
                {listFormat === 'csv' ? 'For a spreadsheet: one row per photo' : 'For a script: one object per photo'}
              </span>
            </span>
            <div class="segmented" role="radiogroup" aria-label="List format">
              <button role="radio" aria-checked={listFormat === 'csv'} class:on={listFormat === 'csv'} onclick={() => chooseFormat('csv')}>CSV</button>
              <button role="radio" aria-checked={listFormat === 'json'} class:on={listFormat === 'json'} onclick={() => chooseFormat('json')}>JSON</button>
            </div>
          </div>
        </section>
        <p class="dim small note">
          Downloads as <span class="path">{listName}</span>: the path, name, flag, stars, color, title, caption,
          keywords, date, camera, lens and exposure of each photo, in the order shown. Notes stay private.
        </p>
      {:else}
      <h3 class="section-label">Copy the files to</h3>
      {#if view}
        <section class="group">
          <div class="row">
            <span class="text">
              <span>Export folder</span>
              <span class="dim small path">{view.export.dir}</span>
            </span>
            {#if view.export.can_browse}
              <button class="action" onclick={changeFolder}>Change</button>
            {/if}
          </div>
          <label class="row">
            <span>Subfolder</span>
            <input
              type="text"
              bind:value={subfolder}
              placeholder="None"
              aria-label="Subfolder"
              autocapitalize="off"
              autocomplete="off"
              spellcheck="false"
            />
          </label>
          <label class="row">
            <span class="text">
              <span>Sidecars</span>
              <span class="dim small">Each photo's .xmp file too, where it has one</span>
            </span>
            <input type="checkbox" class="switch" bind:checked={sidecars} />
          </label>
        </section>
        <p class="dim small note">
          Into <span class="path">{dest}</span>. Files already there are left alone; a different
          file with the same name gets a numbered copy (name-2.jpg). Nothing is ever replaced.
        </p>
      {:else if !error}
        <p class="dim small note">Loading...</p>
      {/if}
      {/if}
    {:else if written}
      {@const w = written}
      <p>
        {plural(w.written, 'sidecar')} in <span class="path">{w.dir}</span>.
      </p>
      <ul class="summary small">
        {#if w.empty}<li>{plural(w.empty, 'photo')} had nothing to say, so no sidecar.</li>{/if}
        {#if w.removed}<li>{plural(w.removed, 'old sidecar')} removed: {w.removed === 1 ? 'its photo has' : 'their photos have'} nothing to say now.</li>{/if}
        {#if w.missing}<li>{plural(w.missing, 'photo')} skipped: the file is missing.</li>{/if}
        {#each w.errors as e (e)}<li class="err mono">{e}</li>{/each}
      </ul>
      {#if w.written}
        <h3 class="section-label">To put them beside the photos</h3>
        <p class="dim small note">
          Run this where the library can be written to. It never replaces a sidecar already there, such as
          darktable's, so one copied before is not updated either.
        </p>
        <pre class="command mono small">rsync -av --ignore-existing {sh(w.dir)}/ {sh(w.library)}/</pre>
      {/if}
    {:else if progress}
      {@const p = progress}
      {@const copied = p.copied + p.renamed}
      {#if step === 'running'}
        <p>Copying {p.done.toLocaleString()} of {plural(p.total, 'photo')}...</p>
        <progress max={p.total} value={p.done}></progress>
        <p class="dim small">
          To <span class="path">{p.dest}</span>. You can close this; the copy carries on.
        </p>
      {:else}
        <p>
          {plural(copied, 'photo')} copied to <span class="path">{p.dest}</span>{copied ? ` (${formatSize(p.bytes)})` : ''}.
        </p>
        <ul class="summary small">
          {#if p.cancelled && p.done < p.total}
            <li>Stopped after {p.done.toLocaleString()} of {p.total.toLocaleString()}.</li>
          {/if}
          {#if p.skipped}
            <li>{plural(p.skipped, 'was', 'were')} already there, left as {p.skipped === 1 ? 'it was' : 'they were'}.</li>
          {/if}
          {#if p.renamed}
            <li>{plural(p.renamed, 'photo')} copied under a new name (name-2.jpg): a different file had the name.</li>
          {/if}
          {#if p.sidecars}
            <li>{plural(p.sidecars, 'sidecar')} copied with {p.sidecars === 1 ? 'its photo' : 'their photos'}.</li>
          {/if}
          {#if p.failed}
            <li class="err">{plural(p.failed, 'file')} could not be copied:</li>
            {#each p.errors as e (e)}<li class="err mono">{e}</li>{/each}
            {#if p.failed > p.errors.length}<li class="err">...and {p.failed - p.errors.length} more.</li>{/if}
          {/if}
        </ul>
      {/if}
    {/if}

    {#if error}
      <p class="err small note" role="alert">{error}</p>
    {/if}
  </div>

  <div class="foot">
    {#if step === 'form' && what === 'xmp'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" onclick={writeXmp} disabled={busy || !chosen.length}>
        {busy ? 'Writing...' : `Write ${chosen.length.toLocaleString()}`}
      </button>
    {:else if step === 'form' && what === 'list'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" onclick={downloadList} disabled={busy || !chosen.length}>
        {busy ? 'Making...' : 'Download'}
      </button>
    {:else if step === 'form'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" onclick={copy} disabled={!view || !chosen.length || !subfolderOk}>
        Copy {chosen.length.toLocaleString()}
      </button>
    {:else if step === 'running'}
      <button class="button" onclick={stop} disabled={progress?.cancelled}>
        {progress?.cancelled ? 'Stopping...' : 'Stop'}
      </button>
    {:else}
      <button class="button primary" onclick={close}>Done</button>
    {/if}
  </div>
</dialog>

<FolderPicker bind:this={picker} />

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 4px 4px var(--pad);
    border-bottom: var(--hairline);
  }
  .head h2 {
    font-size: 1.2rem;
  }
  .body {
    padding: 8px var(--pad) var(--pad);
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    max-height: calc(100dvh - 180px);
    background: var(--bg);
  }
  .body > p {
    margin: 4px;
  }
  .section-label {
    margin: 10px 4px 0;
  }
  .group {
    background: var(--card);
    border-radius: 12px;
    padding: 4px 14px;
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 52px;
    min-width: 0;
  }
  .row + .row {
    border-top: var(--hairline);
  }
  label.row {
    cursor: pointer;
  }
  .row input[type='text'] {
    flex: 0 1 220px;
    text-align: right;
  }
  .row .segmented {
    flex: none;
  }
  .text {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    min-width: 0;
  }
  .action {
    flex: none;
    color: var(--accent);
    font-weight: 600;
    padding: 8px 0;
  }
  .small {
    font-size: 0.8rem;
  }
  .note {
    margin: 0 4px;
  }
  .path {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  progress {
    width: 100%;
    height: 8px;
    accent-color: var(--accent);
  }
  /* What to export: across the sheet, above everything else. */
  .what {
    display: flex;
    margin-bottom: 14px;
  }

  .what button {
    flex: 1;
  }

  .command {
    margin: 0 0 8px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--fill);
    white-space: pre-wrap;
    word-break: break-all;
    user-select: all;
  }

  .summary {
    margin: 0 4px;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .mono {
    font-family: var(--font-mono);
    list-style: none;
    overflow-wrap: anywhere;
  }
  .err {
    color: var(--danger);
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 10px var(--pad);
    border-top: var(--hairline);
  }
</style>
