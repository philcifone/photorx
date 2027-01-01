<!-- RX-UI: the export sheet, also in glitchRx, drifted. -->
<script lang="ts">
  import ExportSize from 'rx-ui/ExportSize.svelte';
  import { type Print } from 'rx-ui/exportsize';
  import SliderRow from 'rx-ui/SliderRow.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import { nativeFolders } from '../../lib/desktop';
  // photoRx: glitchRx's Export sheet, copied from ec60229 (D-53), cut to
  // what an edit of a library photo needs. Cut, each for a reason:
  // - Save over and Replace (glitchRx D-96, D-93) are kept, but write only
  //   over files photoRx exported itself, unchanged since (D-54).
  // - Save next to original: photoRx writes only into the export folder
  //   (or one you choose), never beside a photo in the library.
  // - Picture or Project, and its row of formats: one row for the format, a
  //   project (photoRx's .phrx, D-57) among them. The sheet opens on the save
  //   format in Settings, whatever was saved last; another one picked here is
  //   for this time only. Until that setting is chosen, nothing saves, and the
  //   first one picked here becomes it.
  // - A project is saved like a
  //   picture (download, or into a folder). A .phrx in the library that
  //   photoRx wrote is offered by the Save over card, as glitchRx offers
  //   "Save over NAME.glrx".
  // - The desktop app's Save as..., the work size's scale-back, and
  //   setlists saved on the server (presets): glitchRx's own.
  //
  // From glitchRx: download (or save in a folder) at full resolution, and
  // save or load the setlist. Each format's own settings are remembered
  // on this device. One name, at the top, for every way of saving: it
  // suggests the name the photo was last exported under, or NAME-edit the
  // first time, until it is typed over.
  import Copy from '@lucide/svelte/icons/copy';
  import Download from '@lucide/svelte/icons/download';
  import Save from '@lucide/svelte/icons/save';
  import Folder from '@lucide/svelte/icons/folder';
  import { app } from '../lib/app.svelte';
  import * as api from '../lib/api';
  import { WEBP_MAX_SIDE, carriesLocation, cleanPrefs, isLossy, optionsOf, type ExportPrefs } from '../lib/exportprefs';
  import type { ExportFormat, LastSave } from '../lib/types';
  import { delivery } from '../../lib/saved.svelte';
  // photoRx: its own folder picker and settings (the export folder).
  import FolderPicker from '../../components/FolderPicker.svelte';
  import SwitchKey from 'rx-ui/SwitchKey.svelte';
  import { getSettings, SAVE_FORMATS, updateSettings, type SaveFormat } from '../../lib/api';

  let { ondupe }: {
    /** Create a dupe of the photo in the library, with this edit (SPEC 3.10). */
    ondupe: () => void;
  } = $props();

  const PREFS_KEY = 'photorx.export';

  let dialog: HTMLDialogElement;
  let recipeInput: HTMLInputElement;
  let picker: FolderPicker;
  let prefs = $state<ExportPrefs>(load());
  /** The save format in Settings: null when never chosen, undefined until read. */
  let setting = $state<SaveFormat | null | undefined>();
  /** The format this save is in, once there is one. */
  let chosen = $state<SaveFormat | null>(null);
  let formatError = $state('');
  /** Settings are being read: the format is not known yet, so not asked for. */
  let reading = $state(false);
  /** Its size, for this file alone; as it is again when the sheet opens. */
  let print = $state<Print>();
  let times = $state(0);
  let withRecipe = $state(false);
  /** Save: a folder chosen here (relative to home), or null for the
   *  export folder in Settings. */
  let folder = $state<string | null>(null);
  /** How the export folder in Settings reads, and whether folders can be
   *  browsed (the server has a home folder). */
  let exportFolder = $state('');
  let canBrowse = $state(false);
  /** The file name, without the extension, for every way of saving. */
  let name = $state('');
  /** Typed over: suggestions stop replacing it until the sheet opens again. */
  let typed = false;
  /** Whether AVIF can carry this photo's color profile. */
  let avifKeeps = $state(true);
  /** Where the photo's edit was last saved, for Save over (D-96). */
  let last = $state<LastSave | null>(null);

  function load(): ExportPrefs {
    try {
      return cleanPrefs(JSON.parse(localStorage.getItem(PREFS_KEY) ?? 'null'));
    } catch {
      return cleanPrefs(null);
    }
  }

  function set(patch: Partial<ExportPrefs>) {
    prefs = { ...prefs, ...patch };
    try {
      localStorage.setItem(PREFS_KEY, JSON.stringify(prefs));
    } catch {
      // Private browsing: remembered for this visit only.
    }
  }

  /** Another format: for this time only, or for good when it is the first. */
  async function choose(f: SaveFormat) {
    chosen = f;
    void suggest();
    if (setting !== null) return;
    formatError = '';
    try {
      setting = (await updateSettings({ save_format: f })).settings.save_format;
    } catch (e) {
      formatError = `Not kept for next time: ${e instanceof Error ? e.message : String(e)}`;
    }
  }

  export async function show(): Promise<void> {
    dialog.showModal();
    times++;
    typed = false;
    void findLast();
    setting = undefined;
    chosen = null;
    formatError = '';
    reading = true;
    try {
      const s = await getSettings();
      exportFolder = s.export.rel !== null ? `~/${s.export.rel}` : s.export.dir;
      canBrowse = s.export.can_browse || nativeFolders();
      setting = chosen = s.settings.save_format;
    } catch {
      // Saving still goes to the export folder; it just is not named here.
    }
    reading = false;
    void suggest();
  }

  /** Ask the server where the photo's edit was last saved (none on failure). */
  async function findLast() {
    last = null;
    const id = app.doc?.id;
    if (!id) return;
    try {
      const l = await api.lastSave(id);
      if (app.doc?.id === id) last = l;
    } catch {
      // No Save over then; everything else still works.
    }
  }

  /** The format's name as the format buttons say it. */
  const formatLabel = (f: ExportFormat) => (f === 'phrx' ? 'project' : (FORMATS.find((x) => x.id === f)?.label ?? f));

  /**
   * The server's suggestion: the name last exported under, else NAME-edit
   * (NAME alone for a DNG of a photo left as it is), never the photo's own
   * file in the folder.
   */
  async function suggest() {
    const doc = app.doc;
    if (!doc || typed) return;
    let next: string;
    try {
      const s = await api.suggestName(doc.id, folder, fmt, app.dto(true));
      next = s.name;
      avifKeeps = s.avif_keeps_profile;
    } catch {
      next = localName();
    }
    if (!typed) name = next;
  }

  /** The name without the server: the photo's -edit. */
  function localName(): string {
    const doc = app.doc;
    if (!doc) return '';
    return `${doc.name.replace(/\.[^.]*$/, '').replace(/-edit(-\d+)?$/, '')}-edit`;
  }

  async function changeFolder() {
    const f = await picker.pick('Save in', folder, folder?.startsWith('/') ? folder : null);
    if (f === null) return;
    folder = f;
    void suggest();
  }

  const FORMATS: { id: ExportFormat; label: string; note: string }[] = [
    { id: 'tiff', label: 'TIFF', note: 'Uncompressed RGB with the color profile, 16 bits from a raw or a 16-bit photo: ready for Photoshop. Large.' },
    { id: 'png', label: 'PNG', note: 'Lossless and smaller than TIFF; 16 bits where TIFF has them.' },
    { id: 'jpeg', label: 'JPEG', note: 'Small and readable everywhere.' },
    { id: 'webp', label: 'WebP', note: 'Smaller than JPEG at the same look, or lossless and smaller than PNG.' },
    { id: 'avif', label: 'AVIF', note: 'The smallest files. Slow to encode: about 10 seconds for a 20 MP photo at speed 6.' },
    {
      id: 'dng',
      label: 'DNG',
      note: 'For another raw editor. A RAF or CR2 left as it is goes in as the sensor data, lossless; an edit goes in finished, 16-bit and linear.',
    },
  ];

  const doc = $derived(app.doc);
  /** This computer's own window (the desktop app) or a browser somewhere. */
  const here = $derived(delivery.desktop);
  /** photoRx: a project (D-57), or the picture. */
  const project = $derived(chosen === 'phrx');
  /** The format sent. While none is chosen nothing is, but a name is suggested. */
  const fmt = $derived<ExportFormat>(chosen ?? 'phrx');
  /** The settings, and the name if there is one (else the server's automatic name). */
  const opts = $derived({ ...optionsOf(prefs, fmt), ...(print && !project ? { print } : {}), ...(name.trim() ? { file_name: name.trim() } : {}) });
  /** The extension a save adds. */
  const ext = $derived(fmt === 'jpeg' ? 'jpg' : fmt === 'tiff' ? 'tif' : fmt);
  const shownFolder = $derived(
    folder === null ? exportFolder : folder.startsWith('/') ? folder : `~/${folder}`,
  );

  async function run(action: () => Promise<void>) {
    dialog.close();
    await action();
  }

  function loadRecipe() {
    const f = recipeInput.files?.[0];
    if (!f) return;
    dialog.close();
    void app.importRecipe(f);
    recipeInput.value = '';
  }
</script>

{#snippet slider(label: string, value: number, min: number, max: number, onset: (v: number) => void, hint = '')}
  <SliderRow name={label} pos={value - min} max={max - min} value={String(value)} chars={String(max).length} help={hint} oninput={(p) => onset(p + min)} />
{/snippet}

<dialog bind:this={dialog} aria-labelledby="export-title">
  <div class="window-head lip closes">
    <h2 id="export-title">Export</h2>
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Close" aria-label="Close"><XMark /></button>
  </div>

  <div class="body scroll-well">
    {#if last}
      <button class="group over" onclick={() => run(() => app.saveOver(last!, prefs.location))} disabled={!doc}>
        <Save size={22} strokeWidth={1.75} />
        <span class="what">
          <span class="verb">Save over</span>
          <span class="file">{last.file}</span>
          <span class="dim small">{last.folder}, {formatLabel(last.format)} as before</span>
        </span>
      </button>
      <h3 class="section-label">Or export as</h3>
    {/if}
    <label class="group row name">
      <span class="lbl">Name</span>
      <input
        type="text"
        bind:value={name}
        oninput={() => (typed = true)}
        autocapitalize="off"
        autocomplete="off"
        spellcheck="false"
        aria-label="File name"
      />
      {#if chosen}<span class="dim ext">.{ext}</span>{/if}
    </label>

    <label class="group row name">
      <span class="lbl">Format</span>
      <span class="said">
        {#if setting && chosen !== setting}<span class="dim small">This time only</span>{/if}
      </span>
      <select
        class:blank={!chosen}
        value={chosen ?? ''}
        disabled={reading}
        onchange={(e) => choose(e.currentTarget.value as SaveFormat)}
        aria-label="Format"
      >
        {#if !chosen}<option value="" disabled>Choose</option>{/if}
        {#each SAVE_FORMATS as f (f.id)}<option value={f.id}>{f.label}</option>{/each}
      </select>
    </label>
    {#if formatError}
      <p class="warn small note">{formatError}</p>
    {:else if setting === null && !chosen}
      <p class="dim small note">Choose a format to save. It is kept for every device; change it in Settings.</p>
    {/if}

    {#if project}
    <section class="group">
      <p class="small">
        The original photo, every step and a preview, in one .phrx file: open it again on any device and carry on, as with a .psd.
      </p>
      <p class="dim small">The photo goes in as it is, its location only if Include location is on. JPEG, PNG, TIFF, RAF, CR2 and DNG photos.</p>
      <!-- Whether the project carries the smushed steps (0.16.0), as
           glitchRx 0.10.0's save dialog. -->
      {#if app.recipe.smush?.jams.length}
        <label class="opt">
          <span>
            Keep the smushed steps
            <span class="dim small block">So you can unsmush after reopening it.</span>
          </span>
          <SwitchKey on={app.recipe.smush.keep !== false} label="Keep the smushed steps" onclick={() => app.setSmushKeep(app.recipe.smush?.keep === false)} />
        </label>
      {/if}
    </section>
    {:else if chosen}
    <section class="group">
      <p class="dim small">{FORMATS.find((f) => f.id === chosen)?.note}</p>

      {#if chosen === 'jpeg'}
        {@render slider('Quality', prefs.jpegQuality, 1, 100, (v) => set({ jpegQuality: v }))}
      {:else if chosen === 'webp'}
        <div class="segmented" role="radiogroup" aria-label="WebP compression">
          <button role="radio" aria-checked={!prefs.webpLossless} class:on={!prefs.webpLossless} onclick={() => set({ webpLossless: false })}>Lossy</button>
          <button role="radio" aria-checked={prefs.webpLossless} class:on={prefs.webpLossless} onclick={() => set({ webpLossless: true })}>Lossless</button>
        </div>
        {#if !prefs.webpLossless}
          {@render slider('Quality', prefs.webpQuality, 1, 100, (v) => set({ webpQuality: v }))}
        {/if}
        <p class="dim small">WebP holds at most {WEBP_MAX_SIDE} pixels a side.</p>
      {:else if chosen === 'avif'}
        {@render slider('Quality', prefs.avifQuality, 1, 100, (v) => set({ avifQuality: v }))}
        {@render slider('Speed', prefs.avifSpeed, 1, 10, (v) => set({ avifSpeed: v }), '1 smallest, 10 fastest')}
        {#if !avifKeeps}
          <p class="warn small">
            AVIF cannot carry this photo's color profile, so colors may shift. TIFF, PNG, JPEG and WebP keep it.
          </p>
        {/if}
      {/if}
      {#if app.canvasSize}
        {#key times}<ExportSize photo={app.canvasSize} paper={app.recipe.paper} bind:print />{/key}
      {/if}
      {#if isLossy(prefs, fmt)}
        <p class="dim small">Lossy: fine detail is smoothed a little. TIFF, PNG and lossless WebP keep every pixel.</p>
      {/if}

    </section>
    {/if}

    <!-- photoRx (D-87): one switch for every kind of export, Download and
         Save alike. The camera's info always goes in; where the photo was
         taken only when asked. -->
    <label class="opt" class:off={!carriesLocation(fmt)}>
      <span>Include location</span>
      <SwitchKey on={prefs.location && carriesLocation(fmt)} label="Include location" disabled={!carriesLocation(fmt)} onclick={() => set({ location: !prefs.location })} />
    </label>
    <p class="dim small note">
      {#if carriesLocation(fmt)}
        GPS from the camera or phone. Off for photos you post. The camera, lens, date and exposure always go in.
      {:else}
        WebP and AVIF carry no metadata yet: no location, no camera info.
      {/if}
    </p>

    <h3 class="section-label">{here ? 'Save to Downloads' : 'Save to this device'}</h3>
    <section class="group">
      <p class="dim small">{here ? 'Into the Downloads folder in Settings.' : 'A download, to the phone or computer you are holding.'}</p>
      <div class="buttons">
        <button class="button primary" onclick={() => run(() => app.download(opts))} disabled={!doc || !chosen}>
          <Download size={18} strokeWidth={2} /> {here ? 'Save to Downloads' : 'Save to this device'}
        </button>
      </div>
    </section>

    <h3 class="section-label">{here ? 'Save in a folder' : 'Save to the server'}</h3>
    <section class="group">
      <div class="row">
        <span class="lbl">Folder</span>
        {#if canBrowse}
          <button class="plain folder" onclick={changeFolder} title="Choose the folder">
            <Folder size={16} strokeWidth={1.75} />
            <span class="path">{shownFolder}</span>
          </button>
        {:else}
          <span class="path">{shownFolder}</span>
        {/if}
      </div>
      <div class="buttons">
        <button
          class="button primary"
          onclick={() => run(() => app.saveTo(opts, folder, name.trim(), withRecipe && !project))}
          disabled={!doc || !chosen || !name.trim()}
        >
          <Save size={18} strokeWidth={2} /> {here ? 'Save in the folder' : 'Save to the server'}
        </button>
      </div>
      <p class="dim small">{here ? 'With the name above.' : 'With the name above, on the computer running photoRx.'} If the name is taken, you choose: replace it (only a file photoRx exported itself) or keep both. Your photos are never written. The default folder is the export folder in Settings.</p>
    </section>

    {#if !project}
      <!-- A project holds its own setlist. -->
      <label class="opt">
        <span>Also save the setlist beside it</span>
        <SwitchKey on={withRecipe} label="Also save the setlist beside it" onclick={() => (withRecipe = !withRecipe)} />
      </label>
    {/if}

    <h3 class="section-label">Create a dupe in the library</h3>
    <section class="group">
      <p class="dim small">A second entry for this photo, starting from this edit. No file is made, and the one you are editing stays open.</p>
      <div class="buttons">
        <button class="button primary" onclick={() => run(async () => ondupe())} disabled={!doc || app.notSaving}>
          <Copy size={18} strokeWidth={2} /> Create a dupe
        </button>
      </div>
    </section>

    <h3 class="section-label">Setlist</h3>
    <section class="group">
      <p class="dim small">
        Every step and setting, as glitchRx's setlist file: load it here on another photo, or open it in glitchRx.
      </p>
      <div class="buttons">
        <button class="button" onclick={() => run(() => app.downloadRecipe())} disabled={app.recipe.steps.length === 0}>Download setlist</button>
        <button class="button" onclick={() => recipeInput.click()}>Load setlist</button>
        <!-- No accept filter: iOS has no file type for .toml and would grey the
             setlist out. The server checks what is picked. -->
        <input bind:this={recipeInput} type="file" class="visually-hidden" onchange={loadRecipe} tabindex="-1" />
      </div>
    </section>
  </div>
</dialog>

<FolderPicker bind:this={picker} />

<style>
  /* The format's note, between its name and its value. */
  .said {
    flex: 1;
    min-width: 0;
    line-height: 1.3;
  }

  select.blank {
    color: var(--accent);
    font-weight: 600;
  }

  .body {
    padding: 8px var(--pad) var(--pad);
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    max-height: calc(100dvh - 120px);
  }

  .section-label {
    margin: 10px 4px 0;
  }

  /* Save over (D-96): one card that is one button, the file it writes in
     full. Shown once the photo has been saved on the server. */
  .group.over {
    /* A button, so not shrunk by the scrolling column, and laid out as
       the cards are rather than centered as buttons are. */
    flex: none;
    flex-direction: row;
    justify-content: flex-start;
    align-items: center;
    gap: 14px;
    margin-top: 6px;
    padding: 14px;
    border: none;
    color: var(--accent);
    text-align: left;
    font: inherit;
    cursor: pointer;
  }

  .over .what {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    color: var(--fg);
  }

  .over .verb {
    color: var(--accent);
    font-weight: 600;
  }

  .over .file {
    overflow-wrap: anywhere;
  }

  .over:active {
    opacity: 0.7;
  }

  /* The name: one row on its own card, above everything it applies to. */
  .group.name {
    flex-direction: row;
    margin-top: 6px;
    padding: 10px 14px;
  }

  .group {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .opt {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    padding: 12px 14px;
    cursor: pointer;
  }

  /* A switch's note, under its name. */
  .opt .block {
    display: block;
    margin-top: 2px;
  }

  /* A switch that does not apply to the chosen format. */
  .opt.off {
    opacity: 0.5;
    cursor: default;
  }

  .note {
    margin: 6px 14px 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .lbl {
    flex: none;
    width: 4em;
    font-size: 0.9rem;
    font-weight: 500;
  }

  .row input[type='text'] {
    flex: 1;
    min-width: 0;
  }

  .ext {
    flex: none;
    font-size: 0.9rem;
  }

  .folder {
    flex: 1;
    min-width: 0;
    justify-content: flex-start;
    gap: 8px;
    color: var(--accent);
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .warn {
    color: var(--danger);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .small {
    font-size: 0.85rem;
    margin: 0;
  }
</style>
