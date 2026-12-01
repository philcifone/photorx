<!-- Export (SPEC D-25, D-30; option B, Phil, 2026-12-01): copy the photo
     files in the current view to the export folder. Three steps in one
     dialog: what and where, then progress, then what happened.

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
    type ExportProgress,
    type SettingsView,
  } from '../lib/api';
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
    step = 'form';
    progress = null;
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
      {#if step === 'form'}
        Export {plural(chosen.length, 'photo')}
      {:else if step === 'running'}
        Exporting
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
    {#if step === 'form'}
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
