<!-- Export (SPEC D-25, D-30; option B, Phil, 2026-12-01): copy the photo
     files in the current view to the export folder. Three steps in one
     dialog: what and where, then progress, then what happened.

     0.14.0 (SPEC 9): What chooses among the photos' files (as before),
     their XMP sidecars (written into the data folder, never beside the
     photos) and a list of them (CSV or JSON, downloaded); and a contact
     sheet (a PDF of the grid's cells, a stack once, downloaded; D-73).

     The copy runs on the server and carries on if this dialog (or the
     page) is closed; opening Export again while it runs shows its
     progress. Nothing is ever overwritten (export.rs). -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import { nativeFolders } from '../lib/desktop';
  import FolderPicker from './FolderPicker.svelte';
  import {
    cancelExport,
    exportProgress,
    getSettings,
    startExport,
    updateSettings,
    listLink,
    sheetLink,
    cleanStem,
    defaultName,
    writeSidecars,
    type ExportProgress,
    type SettingsView,
    type SidecarsDone,
  } from '../lib/api';
  import { follow as download } from '../editor/lib/api';
  import { formatSize } from '../lib/exif';
  import {
    MAX_COLUMNS,
    MAX_MARGIN_PT,
    MAX_ROWS,
    POINTS,
    SHEET_FONTS,
    convertMargin,
    fontFamily,
    length,
    marginPoints,
    photoBox,
    readLayout,
    type Unit,
  } from '../lib/sheet';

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

  // The sheet works on the grid's cells (a stack once, by its cover), the
  // rest on every file; which of the cells no longer match the filter.
  let cells = $state<number[]>([]);
  let staleCells = $state(new Set<number>());

  type What = 'photos' | 'xmp' | 'list' | 'sheet';
  const WHAT_KEY = 'photorx.export.what';
  const LIST_KEY = 'photorx.export.list';
  const SHEET_KEY = 'photorx.export.sheet';
  /** What to export, the list's format and the sheet's layout: remembered
   *  on this device. */
  let what = $state<What>(remembered(WHAT_KEY, ['photos', 'xmp', 'list', 'sheet'], 'photos'));
  let layout = $state(readLayout(stored(SHEET_KEY)));
  $effect(() => remember(SHEET_KEY, JSON.stringify(layout)));
  /** The lines at the top of each page; empty for none. Not remembered:
   *  they start as the folder's name and the date each time (their fonts
   *  are remembered, with the layout). */
  let heading = $state('');
  let subheading = $state('');
  let listFormat = $state<'csv' | 'json'>(remembered(LIST_KEY, ['csv', 'json'], 'csv'));
  let busy = $state(false);
  /** What writing sidecars did, once it has. */
  let written = $state<SidecarsDone | null>(null);

  function stored(key: string): string | null {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function remembered<T extends string>(key: string, allowed: T[], dflt: T): T {
    const v = stored(key) as T | null;
    return v && allowed.includes(v) ? v : dflt;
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

  /** Save as (D-74): the name a list or sheet downloads under, without
   *  its extension. Starts as `photorx-` and today's date each time. */
  let stem = $state(defaultName());
  const fileName = (ext: string) => `${cleanStem(stem)}.${ext}`;
  const listName = $derived(fileName(listFormat));

  /** The margin's other unit, the value carried across. */
  function chooseUnit(u: Unit) {
    layout.margin = convertMargin(layout.margin, layout.unit, u);
    layout.unit = u;
  }
  /** A whole number kept to 1..max, for the column and row fields. */
  const whole = (v: number, max: number) => Math.min(max, Math.max(1, Math.round(Number(v) || 1)));
  const marginOk = $derived(
    Number.isFinite(layout.margin) && layout.margin >= 0 && marginPoints(layout) <= MAX_MARGIN_PT,
  );
  const box = $derived(
    marginOk ? photoBox(layout, heading.trim() !== '', subheading.trim() !== '') : null,
  );

  /** A path as a shell reads it: quoted when it has to be. */
  const sh = (p: string) => (/^[\w@%+=:,./-]+$/.test(p) ? p : `'${p.replace(/'/g, `'\\''`)}'`);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const chosen = $derived(includeStale ? ids : ids.filter((id) => !stale.has(id)));
  const chosenCells = $derived(includeStale ? cells : cells.filter((id) => !staleCells.has(id)));
  const sheetPages = $derived(Math.max(1, Math.ceil(chosenCells.length / (layout.columns * layout.rows))));
  /** What the sheet's title counts: cells, or files. */
  const count = $derived(what === 'sheet' ? chosenCells.length : chosen.length);
  const dest = $derived(
    view ? `${view.export.dir}${subfolder.trim() ? `/${subfolder.trim()}` : ''}` : '',
  );
  // The same rule the server applies to a folder name.
  const subfolderOk = $derived(
    subfolder.trim() === '' || (!subfolder.trim().startsWith('.') && !/[/\\]/.test(subfolder)),
  );

  /** Open on the photos in view. If an export is already running (from
   *  here or another device), show it instead. */
  export async function show(opts: {
    ids: number[];
    stale: number[];
    cells: number[];
    staleCells: number[];
    subfolder: string;
  }) {
    clearTimeout(timer);
    error = '';
    ids = opts.ids;
    stale = new Set(opts.stale);
    cells = opts.cells;
    staleCells = new Set(opts.staleCells);
    const today = new Date().toLocaleDateString(undefined, { day: 'numeric', month: 'long', year: 'numeric' });
    heading = opts.subfolder || 'Photos';
    subheading = today;
    includeStale = false;
    subfolder = opts.subfolder;
    stem = defaultName();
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
    const rel = await picker.pick('Export folder', view.export.rel, view.export.dir);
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

  /** Make the contact sheet on the server and download it. Thumbnails
   *  not made yet are made now, so a big sheet takes a while. */
  async function downloadSheet() {
    error = '';
    busy = true;
    try {
      download(
        await sheetLink({
          ids: chosenCells,
          paper: layout.paper,
          landscape: layout.landscape,
          columns: layout.columns,
          rows: layout.rows,
          margin: marginPoints(layout),
          names: layout.names,
          heading: heading.trim(),
          subheading: subheading.trim(),
          heading_font: layout.headingFont,
          subheading_font: layout.subheadingFont,
          name: fileName('pdf'),
        }),
      );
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
  <div class="head lip">
    <h2 id="export-title">
      {#if step === 'form' && what === 'xmp'}
        Sidecars for {plural(count, 'photo')}
      {:else if step === 'form' && what === 'list'}
        A list of {plural(count, 'photo')}
      {:else if step === 'form' && what === 'sheet'}
        A sheet of {plural(count, 'photo')}
      {:else if step === 'form'}
        Export {plural(count, 'photo')}
      {:else if step === 'running'}
        Exporting
      {:else if written}
        Sidecars written
      {:else}
        Export finished
      {/if}
    </h2>
    <button class="icon-btn flat" onclick={close} title="Close" aria-label="Close">
      <XMark />
    </button>
  </div>

  <div class="body scroll-well">
    {#if step === 'form'}
      <div class="what segmented" role="radiogroup" aria-label="What to export">
        {#each [['photos', 'Photos'], ['xmp', 'XMP'], ['list', 'List'], ['sheet', 'Sheet']] as [id, label] (id)}
          <button role="radio" aria-checked={what === id} class:on={what === id} onclick={() => choose(id as What)}>
            {label}
          </button>
        {/each}
      </div>
      {#if what === 'list' || what === 'sheet'}
        <label class="save-as">
          <span class="section-label">Save as</span>
          <span class="name-field">
            <input
              type="text"
              bind:value={stem}
              aria-label="File name"
              autocapitalize="off"
              autocomplete="off"
              spellcheck="false"
            />
            <span class="ext">.{what === 'sheet' ? 'pdf' : listFormat}</span>
          </span>
        </label>
      {/if}
      {#if (what === 'sheet' ? staleCells.size : stale.size) > 0}
        {@const n = what === 'sheet' ? staleCells.size : stale.size}
        <h3 class="section-label">Photos</h3>
        <section class="group">
          <div class="row">
            <span class="text">
              <span>{plural(n, 'photo')} in view no longer {n === 1 ? 'matches' : 'match'} the filter</span>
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
          The path, name, flag, stars, color, title, caption, keywords, date, camera, lens and exposure
          of each photo, in the order shown. Notes stay private.
        </p>
      {:else if what === 'sheet'}
        <h3 class="section-label">Page</h3>
        <section class="group">
          <div class="row">
            <span>Paper</span>
            <div class="segmented" role="radiogroup" aria-label="Paper">
              <button role="radio" aria-checked={layout.paper === 'letter'} class:on={layout.paper === 'letter'} onclick={() => (layout.paper = 'letter')}>Letter</button>
              <button role="radio" aria-checked={layout.paper === 'a4'} class:on={layout.paper === 'a4'} onclick={() => (layout.paper = 'a4')}>A4</button>
            </div>
          </div>
          <div class="row">
            <span>Orientation</span>
            <div class="segmented" role="radiogroup" aria-label="Orientation">
              <button role="radio" aria-checked={!layout.landscape} class:on={!layout.landscape} onclick={() => (layout.landscape = false)}>Portrait</button>
              <button role="radio" aria-checked={layout.landscape} class:on={layout.landscape} onclick={() => (layout.landscape = true)}>Landscape</button>
            </div>
          </div>
          <div class="row">
            <span>Margin</span>
            <span class="pair">
              <input
                type="number"
                class="num"
                min="0"
                max={MAX_MARGIN_PT / POINTS[layout.unit]}
                step={layout.unit === 'in' ? 0.05 : 1}
                bind:value={layout.margin}
                aria-label="Margin"
              />
              <div class="segmented" role="radiogroup" aria-label="Margin unit">
                <button role="radio" aria-checked={layout.unit === 'mm'} class:on={layout.unit === 'mm'} onclick={() => chooseUnit('mm')}>mm</button>
                <button role="radio" aria-checked={layout.unit === 'in'} class:on={layout.unit === 'in'} onclick={() => chooseUnit('in')}>in</button>
              </div>
            </span>
          </div>
        </section>
        <h3 class="section-label">Grid</h3>
        <section class="group">
          <label class="row">
            <span>Columns</span>
            <input
              type="number"
              class="num"
              min="1"
              max={MAX_COLUMNS}
              value={layout.columns}
              onchange={(e) => (layout.columns = whole(e.currentTarget.valueAsNumber, MAX_COLUMNS))}
              aria-label="Columns"
            />
          </label>
          <label class="row">
            <span>Rows</span>
            <input
              type="number"
              class="num"
              min="1"
              max={MAX_ROWS}
              value={layout.rows}
              onchange={(e) => (layout.rows = whole(e.currentTarget.valueAsNumber, MAX_ROWS))}
              aria-label="Rows"
            />
          </label>
          <label class="row">
            <span>File names</span>
            <input type="checkbox" class="switch" bind:checked={layout.names} />
          </label>
        </section>
        <h3 class="section-label">Heading</h3>
        <section class="group">
          <label class="row">
            <span>Heading</span>
            <input
              type="text"
              bind:value={heading}
              placeholder="None"
              aria-label="Heading"
              maxlength="200"
              autocomplete="off"
            />
          </label>
          <label class="row">
            <span>Font</span>
            <select bind:value={layout.headingFont} aria-label="Heading font">
              {#each SHEET_FONTS as f (f.id)}
                <option value={f.id}>{f.name}</option>
              {/each}
            </select>
          </label>
          <label class="row">
            <span>Subheading</span>
            <input
              type="text"
              bind:value={subheading}
              placeholder="None"
              aria-label="Subheading"
              maxlength="200"
              autocomplete="off"
            />
          </label>
          <label class="row">
            <span>Font</span>
            <select bind:value={layout.subheadingFont} aria-label="Subheading font">
              {#each SHEET_FONTS as f (f.id)}
                <option value={f.id}>{f.name}</option>
              {/each}
            </select>
          </label>
        </section>
        {#if heading.trim() || subheading.trim()}
          <!-- The top of the page as it prints: on white, in its fonts. -->
          <div class="paper" aria-hidden="true">
            {#if heading.trim()}
              <div
                class="paper-heading"
                class:bold={layout.headingFont === 'helvetica'}
                style:font-family={fontFamily(layout.headingFont)}
              >
                {heading}
              </div>
            {/if}
            {#if subheading.trim()}
              <div class="paper-sub" style:font-family={fontFamily(layout.subheadingFont)}>
                {subheading}
              </div>
            {/if}
          </div>
        {/if}
        {#if box}
          <p class="dim small note">
            Each photo fits in {length(box.w, layout.unit)} by {length(box.h, layout.unit)};
            {plural(layout.columns * layout.rows, 'photo')} a page, {plural(sheetPages, 'page')}.
          </p>
        {:else}
          <p class="err small note">
            {marginOk ? 'Too many columns or rows for the page and margin.' : `A margin of 0 to ${length(MAX_MARGIN_PT, layout.unit)}.`}
          </p>
        {/if}
      {:else}
      <h3 class="section-label">Copy the files to</h3>
      {#if view}
        <section class="group">
          <div class="row">
            <span class="text">
              <span>Export folder</span>
              <span class="dim small path">{view.export.dir}</span>
            </span>
            {#if view.export.can_browse || nativeFolders()}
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

  <div class="foot lip-up">
    {#if step === 'form' && what === 'xmp'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" class:busy onclick={writeXmp} disabled={busy || !chosen.length}>
        {#if busy}<i class="run"></i>{/if}
        {busy ? 'Writing...' : `Write ${chosen.length.toLocaleString()}`}
      </button>
    {:else if step === 'form' && what === 'list'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" class:busy onclick={downloadList} disabled={busy || !chosen.length}>
        {#if busy}<i class="run"></i>{/if}
        {busy ? 'Making...' : 'Download'}
      </button>
    {:else if step === 'form' && what === 'sheet'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" class:busy onclick={downloadSheet} disabled={busy || !chosenCells.length || !box}>
        {#if busy}<i class="run"></i>{/if}
        {busy ? 'Making...' : 'Download'}
      </button>
    {:else if step === 'form'}
      <button class="button" onclick={close}>Cancel</button>
      <button class="button primary" onclick={copy} disabled={!view || !chosen.length || !subfolderOk}>
        Copy {chosen.length.toLocaleString()}
      </button>
    {:else if step === 'running'}
      <ConfirmKeys title="Stop" choices={[{ name: 'Stop exporting', title: 'What is written stays', act: stop }]}>
        {#snippet key(ask)}
          <button class="button" onclick={ask} disabled={progress?.cancelled}>
            {progress?.cancelled ? 'Stopping...' : 'Stop'}
          </button>
        {/snippet}
      </ConfirmKeys>
    {:else}
      <button class="button primary" onclick={close}>Done</button>
    {/if}
  </div>
</dialog>

<FolderPicker bind:this={picker} />

<style>
  /* The heading's preview: a strip of the page, white as paper in both
     themes, the sizes in proportion (18 and 10.5 points). */
  .paper {
    /* The sheet's body is a scrolling column: keep the strip its own
       height rather than letting the column squeeze it. */
    flex-shrink: 0;
    margin: 0 4px;
    padding: 14px 16px;
    border-radius: 8px;
    border: var(--hairline);
    background: #fff;
    color: #1a1a1a;
    overflow: hidden;
  }
  .paper-heading,
  .paper-sub {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .paper-heading {
    font-size: 1.4rem;
    line-height: 1.3;
  }
  .paper-heading.bold {
    font-weight: 700;
  }
  .paper-sub {
    font-size: 0.82rem;
    color: #595959;
    margin-top: 2px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 4px 4px var(--pad);
    position: relative; /* its shade falls over the body (depth.css's .lip) */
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
  }
  .body > p {
    margin: 4px;
  }
  .section-label {
    margin: 10px 4px 0;
  }
  .group {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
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
  /* A number and its unit, side by side. */
  .pair {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .row input.num {
    flex: none;
    width: 4.5em;
    text-align: right;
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
  /* Save as: first under What, outlined, so the name is seen (D-74). */
  .save-as {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 6px;
  }
  .save-as .section-label {
    margin: 0 4px;
  }
  .name-field {
    display: flex;
    align-items: center;
    background: var(--card);
    box-shadow: var(--field);
    border: 1.5px solid var(--accent);
    border-radius: var(--radius-lg);
    padding: 0 12px;
    min-height: 46px;
    font-family: var(--font-mono);
  }
  .name-field input {
    flex: 1;
    min-width: 0;
    border: none;
    background: none;
    box-shadow: none; /* the field is the box around it */
    padding: 0;
    font: inherit;
    font-size: max(16px, 1rem); /* under 16 px, an iPhone zooms the page into it */
    color: var(--fg);
    outline: none;
  }
  .name-field .ext {
    color: var(--fg-dim);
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
    border-radius: var(--radius-lg);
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
    position: relative; /* and its shade up over it (.lip-up) */
  }
</style>
