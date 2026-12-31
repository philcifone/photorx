<!-- Export (SPEC D-25, D-30; option B, Phil, 2026-12-01): copy the photo
     files in the current view to the export folder. Three steps in one
     dialog: what and where, then progress, then what happened.

     0.14.0 (SPEC 9): What chooses among the photos' files (as before),
     their XMP sidecars (written into the data folder, never beside the
     photos), a list of them (CSV or JSON, downloaded) and a PDF, downloaded:
     a page for each photo and layout, or a contact sheet of the grid's cells,
     a stack once (D-73). Layouts go only in the PDF's pages.

     The copy runs on the server and carries on if this dialog (or the
     page) is closed; opening Export again while it runs shows its
     progress. Nothing is ever overwritten (export.rs). -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import { nativeFolders } from '../lib/desktop';
  import FolderPicker from './FolderPicker.svelte';
  import PdfPages from './PdfPages.svelte';
  import SwitchKey from 'rx-ui/SwitchKey.svelte';
  import { bookOf, readPaper, type Leaf } from '../lib/book';
  import { working } from '../lib/work.svelte';
  import {
    askBook,
    cancelExport,
    exportProgress,
    getSettings,
    startBook,
    startExport,
    stopBook,
    updateSettings,
    listLink,
    sheetLink,
    cleanStem,
    defaultName,
    writeSidecars,
    type Book,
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
  let step = $state<'form' | 'making' | 'running' | 'done'>('form');
  let view = $state<SettingsView | null>(null);
  let error = $state('');

  // What to copy: the photos in view, in their order, and those among them
  // that no longer match the filter (Phil: include or exclude them).
  let ids = $state<number[]>([]);
  let subfolder = $state('');
  let sidecars = $state(true);
  let progress = $state<ExportProgress | null>(null);

  // The sheet works on the grid's cells (a stack once, by its cover), the
  // rest on every file; which of the cells no longer match the filter.
  let cells = $state<number[]>([]);

  // The PDF's pages, as they are put in order here; and how many are layouts,
  // which have no files to copy or list.
  let pages = $state.raw<Leaf[]>([]);
  let layoutCount = $state(0);
  const onlyLayouts = $derived(!ids.length);

  type What = 'photos' | 'xmp' | 'list' | 'pdf';
  const PDF_KEY = 'photorx.export.pdf';
  const PAPER_KEY = 'photorx.export.paper';
  const WHAT_KEY = 'photorx.export.what';
  const LIST_KEY = 'photorx.export.list';
  const SHEET_KEY = 'photorx.export.sheet';
  /** What to export, the list's format and the sheet's layout: remembered
   *  on this device. */
  const lastWhat = () => remembered<What>(WHAT_KEY, ['photos', 'xmp', 'list', 'pdf'], 'photos');
  let what = $state<What>(lastWhat());
  /** A page for each, or a contact sheet. */
  let pdf = $state<'pages' | 'sheet'>('pages');
  const sheet = $derived(what === 'pdf' && pdf === 'sheet');
  let paper = $state(readPaper(stored(PAPER_KEY)));
  $effect(() => remember(PAPER_KEY, JSON.stringify(paper)));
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

  function choosePdf(p: 'pages' | 'sheet') {
    pdf = p;
    remember(PDF_KEY, p);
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

  const sheetPages = $derived(Math.max(1, Math.ceil(cells.length / (layout.columns * layout.rows))));
  const dest = $derived(
    view ? `${view.export.dir}${subfolder.trim() ? `/${subfolder.trim()}` : ''}` : '',
  );
  // The same rule the server applies to a folder name.
  const subfolderOk = $derived(
    subfolder.trim() === '' || (!subfolder.trim().startsWith('.') && !/[/\\]/.test(subfolder)),
  );

  /** Open on these photos. If an export is already running (from
   *  here or another device), show it instead. */
  export async function show(opts: {
    ids: number[];
    cells: number[];
    pages: Leaf[];
    subfolder: string;
  }) {
    clearTimeout(timer);
    error = '';
    ids = opts.ids;
    cells = opts.cells;
    pages = opts.pages;
    layoutCount = pages.filter((p) => 'layout' in p.of).length;
    // With layouts it opens on what takes them.
    what = layoutCount ? 'pdf' : lastWhat();
    pdf = layoutCount ? 'pages' : remembered(PDF_KEY, ['pages', 'sheet'], 'pages');
    const today = new Date().toLocaleDateString(undefined, { day: 'numeric', month: 'long', year: 'numeric' });
    heading = opts.subfolder || 'Photos';
    subheading = today;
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
      follow(await startExport(ids, subfolder.trim(), sidecars));
    } catch (e) {
      error = String(e);
    }
  }

  /** Write the sidecars into the data folder (a moment, even for many). */
  async function writeXmp() {
    error = '';
    busy = true;
    try {
      written = await writeSidecars(ids);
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
      download(await listLink(ids, listFormat, listName));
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
          ids: cells,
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

  /** Make the PDF and download it. Raws take a while each, so it is asked after
   *  until it is done; closing this stops it. */
  let book = $state<Book | null>(null);
  async function makeBook() {
    error = '';
    busy = true;
    let made: Book | null = null;
    try {
      made = await working(startBook(bookOf(pages, paper, fileName('pdf'))));
      if (!dialog.open) return void stopBook(made.id);
      book = made;
      step = 'making';
      while (!made.link) {
        if (made.error) throw new Error(made.error);
        await new Promise((r) => setTimeout(r, 300));
        // Stopped, or closed and opened again on other photos.
        if (book?.id !== made.id) return;
        const now = await askBook(made.id);
        if (book?.id !== made.id) return;
        if (now) made = book = now;
      }
      book = null;
      download(made.link);
      close();
    } catch (e) {
      if (made && book?.id !== made.id) return;
      book = null;
      step = 'form';
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  /** Back to the pages, as they were. */
  function stopMaking() {
    if (!book) return;
    void stopBook(book.id).catch(() => {});
    book = null;
    step = 'form';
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

{#snippet action(name: string, run: () => void, off: boolean, doing = '')}
  <button class={['button primary', { busy }]} onclick={run} disabled={off || busy}>
    {#if busy}<i class="run"></i>{/if}
    {busy ? doing : name}
  </button>
{/snippet}

{#snippet choice(label: string, all: [string, string][], now: string, choose: (id: string) => void, off: (id: string) => boolean = () => false)}
  <div class="segmented" role="radiogroup" aria-label={label}>
    {#each all as [id, name] (id)}
      <button role="radio" aria-checked={now === id} class:on={now === id} disabled={off(id)} onclick={() => choose(id)}>{name}</button>
    {/each}
  </div>
{/snippet}

{#snippet saveAs(label: string, ext: string)}
  <label class="save-as">
    <span class="section-label">{label}</span>
    <span class="name-field">
      <input type="text" bind:value={stem} aria-label="File name" autocapitalize="off" autocomplete="off" spellcheck="false" />
      <span class="ext">.{ext}</span>
    </span>
  </label>
{/snippet}

<dialog bind:this={dialog} aria-labelledby="export-title" onclose={() => (clearTimeout(timer), stopMaking())}>
  <!-- As scanRx's PDF window: close, what it is, and the key that does it. -->
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={close} title="Close" aria-label="Close"><XMark /></button>
    <h2 id="export-title">
      {#if step === 'form' && what === 'xmp'}
        Sidecars for {plural(ids.length, 'photo')}
      {:else if step === 'form' && what === 'list'}
        List of {plural(ids.length, 'photo')}
      {:else if step === 'form' && sheet}
        Sheet of {plural(cells.length, 'photo')}
      {:else if step === 'form' && what === 'pdf'}
        PDF of {plural(pages.length, 'page')}
      {:else if step === 'form'}
        Export {plural(ids.length, 'photo')}
      {:else if step === 'making'}
        Making the PDF
      {:else if step === 'running'}
        Exporting
      {:else if written}
        Sidecars written
      {:else}
        Export finished
      {/if}
    </h2>
    {#if step === 'form' && what === 'xmp'}
      {@render action('Write', writeXmp, !ids.length, 'Writing...')}
    {:else if step === 'form' && what === 'list'}
      {@render action('Export', downloadList, !ids.length, 'Making...')}
    {:else if step === 'form' && sheet}
      {@render action('Export', downloadSheet, !cells.length || !box, 'Making...')}
    {:else if step === 'form' && what === 'pdf'}
      {@render action('Export', makeBook, !pages.length, 'Making...')}
    {:else if step === 'form'}
      {@render action('Copy', copy, !view || !ids.length || !subfolderOk)}
    {:else if step === 'making'}
      <button class="button" onclick={stopMaking}>Stop</button>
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

  <div class="body scroll-well">
    {#if step === 'form'}
      <div class="what">
        {@render choice('What to export', [['photos', 'Photos'], ['xmp', 'XMP'], ['list', 'List'], ['pdf', 'PDF']], what, (w) => choose(w as What), (w) => onlyLayouts && w !== 'pdf')}
        {#if what === 'pdf'}
          {@render choice('Kind of PDF', [['pages', 'Pages'], ['sheet', 'Contact sheet']], pdf, (p) => choosePdf(p as 'pages' | 'sheet'), (p) => onlyLayouts && p === 'sheet')}
        {/if}
      </div>
      {#if layoutCount && (what !== 'pdf' || sheet)}
        <p class="dim small note">Without the {layoutCount === 1 ? 'layout' : `${layoutCount} layouts`}: a layout goes only in a PDF's pages.</p>
      {/if}
      {#if what === 'list' || sheet}{@render saveAs('Save as', sheet ? 'pdf' : listFormat)}{/if}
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
      {:else if what === 'pdf' && !sheet}
        <PdfPages {pages} stays="it stays where it is" onchange={(p) => (pages = p)} />
        {#if layoutCount < pages.length}
          <h3 class="section-label">Page</h3>
          <section class="group">
            <div class="row">
              <span>Size</span>
              {@render choice('Page size', [['photo', 'Photo'], ['letter', 'Letter'], ['a4', 'A4']], paper.paper, (p) => (paper.paper = p as typeof paper.paper))}
            </div>
            {#if paper.paper !== 'photo'}
              <div class="row">
                <span class="long">Orientation</span>
                {@render choice('Orientation', [['auto', 'Auto'], ['portrait', 'Portrait'], ['landscape', 'Landscape']], paper.turn, (t) => (paper.turn = t as typeof paper.turn))}
              </div>
            {/if}
          </section>
        {/if}
        <p class="dim small note">
          {#if layoutCount < pages.length}
            {paper.paper === 'photo' ? 'Each page is the size of its photo.' : 'Each photo whole, as large as the page takes it.'}
          {/if}
          {#if layoutCount}A layout's page is its own size.{/if}
        </p>
        {@render saveAs('Name', 'pdf')}
      {:else if sheet}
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
            <SwitchKey on={layout.names} label="File names" onclick={() => (layout.names = !layout.names)} />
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
            <SwitchKey on={sidecars} label="Sidecars" onclick={() => (sidecars = !sidecars)} />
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
    {:else if step === 'making'}
      <p>Page {Math.min((book?.done ?? 0) + 1, pages.length)} of {pages.length}</p>
      <progress max={pages.length} value={book?.done ?? 0}></progress>
      <p class="dim small">Each is made at full size. It downloads when the last one is done; closing this stops it.</p>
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
  .body {
    padding: 8px var(--pad) var(--pad);
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    max-height: calc(100dvh - 120px);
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
    min-height: 36px;
    padding: 6px 10px;
    border: none;
    border-radius: 8px;
    font: inherit;
    color: inherit;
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
    display: grid;
    gap: 8px;
    margin-bottom: 14px;
  }

  .what .segmented {
    display: flex;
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
</style>
