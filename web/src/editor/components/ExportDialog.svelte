<!-- RX-UI: the export sheet, also in glitchRx, drifted. -->
<script lang="ts">
  import CategoryCard from 'rx-ui/CategoryCard.svelte';
  import InfoKey from 'rx-ui/InfoKey.svelte';
  import Problem from 'rx-ui/Problem.svelte';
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
  // The window, top to bottom: Save over the last export, if there is one; the
  // file; where it is saved, which the one key at the top does; and, folded
  // away, what copies the edit without making a picture. Each format's own
  // settings, and the place, are remembered on this device. The name suggested
  // is the one the photo was last exported under, or NAME-edit the first time,
  // until it is typed over.
  import { ChevronRight, Copy, FileImage, Folder, FolderDown, Save } from '@lucide/svelte';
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
  /** The numbers typed for a size of your own. */
  const SIZE_KEY = 'photorx.exportSize';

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
  /** The explanations that are open, by what they are about. */
  let told = $state({ format: false, location: false, folder: false });
  /** Dupe and setlist. */
  let more = $state(false);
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
    told = { format: false, location: false, folder: false };
    more = false;
    reading = true;
    try {
      const s = await getSettings();
      exportFolder = s.export.rel !== null ? `~/${s.export.rel}` : s.export.dir;
      canBrowse = s.export.can_browse || nativeFolders();
      setting = chosen = s.settings.save_format;
      app.paperUnit = s.settings.paper_unit;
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
    { id: 'phrx', label: 'Project', note: 'The original photo, every step and a preview in one file: open it again on any device and carry on, as with a .psd. For JPEG, PNG, TIFF, RAF, CR2 and DNG photos.' },
    { id: 'tiff', label: 'TIFF', note: 'Uncompressed RGB with the color profile, 16 bits from a raw or a 16-bit photo: ready for Photoshop. Large.' },
    { id: 'png', label: 'PNG', note: 'Lossless and smaller than TIFF; 16 bits where TIFF has them.' },
    { id: 'jpeg', label: 'JPEG', note: 'Small and readable everywhere.' },
    { id: 'webp', label: 'WebP', note: `Smaller than JPEG at the same look, or lossless and smaller than PNG. At most ${WEBP_MAX_SIDE} pixels a side.` },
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

  const toServer = $derived(prefs.place === 'server');
  const ready = $derived(!!doc && !!chosen && (!toServer || !!name.trim()));

  const save = () => run(() => (toServer ? app.saveTo(opts, folder, name.trim(), prefs.setlist && !project) : app.download(opts)));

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
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Close" aria-label="Close"><XMark /></button>
    <h2 id="export-title">Export</h2>
    <button class="button primary" onclick={save} disabled={!ready}>Save</button>
  </div>

  <div class="body scroll-well">
    {#if last}
      <button class="over" onclick={() => run(() => app.saveOver(last!, prefs.location))} disabled={!doc}>
        <Save size={22} strokeWidth={1.75} />
        <span class="text">
          <span class="verb">Save &amp; Overwrite?</span>
          <span class="file">{last.file}</span>
          <span class="dim small">{last.folder}, {formatLabel(last.format)} as before</span>
        </span>
      </button>
    {/if}

    <CategoryCard id="file" name="The file" Icon={FileImage}>
      <label class="row">
        <span>Name</span>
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

      <div class="row">
        <span class="text">
          <span class="tipped">Format {#if chosen}<InfoKey bind:open={told.format} name="the format" />{/if}</span>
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
      </div>
      {#if formatError}
        <Problem>{formatError}</Problem>
      {:else if setting === null && !chosen}
        <p class="why">Choose a format to save. It is kept for every device; change it in Settings.</p>
      {/if}
      {#if told.format && chosen}
        <p class="why">
          {FORMATS.find((f) => f.id === chosen)?.note}
          {#if isLossy(prefs, fmt)}Lossy: fine detail is smoothed a little. TIFF, PNG and lossless WebP keep every pixel.{/if}
        </p>
      {/if}

      {#if chosen === 'jpeg'}
        {@render slider('Quality', prefs.jpegQuality, 1, 100, (v) => set({ jpegQuality: v }))}
      {:else if chosen === 'webp'}
        <div class="row">
          <div class="segmented" role="radiogroup" aria-label="WebP compression">
            <button role="radio" aria-checked={!prefs.webpLossless} class:on={!prefs.webpLossless} onclick={() => set({ webpLossless: false })}>Lossy</button>
            <button role="radio" aria-checked={prefs.webpLossless} class:on={prefs.webpLossless} onclick={() => set({ webpLossless: true })}>Lossless</button>
          </div>
        </div>
        {#if !prefs.webpLossless}
          {@render slider('Quality', prefs.webpQuality, 1, 100, (v) => set({ webpQuality: v }))}
        {/if}
      {:else if chosen === 'avif'}
        {@render slider('Quality', prefs.avifQuality, 1, 100, (v) => set({ avifQuality: v }))}
        {@render slider('Speed', prefs.avifSpeed, 1, 10, (v) => set({ avifSpeed: v }), '1 smallest, 10 fastest')}
        {#if !avifKeeps}
          <Problem mild>AVIF cannot carry this photo's color profile, so colors may shift. TIFF, PNG, JPEG and WebP keep it.</Problem>
        {/if}
      {/if}

      {#if chosen && !project && app.canvasSize}
        <div class="size">
          {#key times}<ExportSize photo={app.canvasSize} paper={app.recipe.paper} bind:print unit={app.paperUnit} keep={SIZE_KEY} />{/key}
        </div>
      {/if}

      <!-- Whether the project carries the smushed steps (0.16.0), as
           glitchRx 0.10.0's save dialog. -->
      {#if project && app.recipe.smush?.jams.length}
        <label class="row">
          <span class="text">
            <span>Keep the smushed steps</span>
            <span class="dim small">So you can unsmush after reopening it.</span>
          </span>
          <SwitchKey on={app.recipe.smush.keep !== false} label="Keep the smushed steps" onclick={() => app.setSmushKeep(app.recipe.smush?.keep === false)} />
        </label>
      {/if}

      <!-- photoRx (D-87): one switch for every kind of export. The camera's
           info always goes in; where the photo was taken only when asked. -->
      <div class="row" class:off={!carriesLocation(fmt)}>
        <span class="tipped">Include location <InfoKey bind:open={told.location} name="the location" /></span>
        <SwitchKey on={prefs.location && carriesLocation(fmt)} label="Include location" disabled={!carriesLocation(fmt)} onclick={() => set({ location: !prefs.location })} />
      </div>
      {#if told.location}
        <p class="why">
          {#if carriesLocation(fmt)}
            GPS from the camera or phone. Off for photos you post. The camera, lens, date and exposure always go in.
          {:else}
            WebP and AVIF carry no metadata yet: no location, no camera info.
          {/if}
        </p>
      {/if}
    </CategoryCard>

    <CategoryCard id="place" name="Save to" Icon={FolderDown}>
      <div class="row">
        <div class="segmented" role="radiogroup" aria-label="Save to">
          <button role="radio" aria-checked={!toServer} class:on={!toServer} onclick={() => set({ place: 'device' })}>{here ? 'Downloads' : 'This device'}</button>
          <button role="radio" aria-checked={toServer} class:on={toServer} onclick={() => set({ place: 'server' })}>{here ? 'A folder' : 'The server'}</button>
        </div>
      </div>
      {#if toServer}
        <div class="row">
          <span class="tipped">Folder <InfoKey bind:open={told.folder} name="the folder" /></span>
          {#if canBrowse}
            <button class="button small folder" onclick={changeFolder} title="Choose the folder">
              <Folder size={16} strokeWidth={1.75} />
              <span class="path">{shownFolder}</span>
            </button>
          {:else}
            <span class="path">{shownFolder}</span>
          {/if}
        </div>
        {#if told.folder}
          <p class="why">
            {here ? '' : 'On the computer running photoRx. '}It starts as the export folder in Settings. If the name is taken, you choose: replace
            it (only a file photoRx exported itself) or keep both. Your photos are never written.
          </p>
        {/if}
        {#if !project}
          <!-- A project holds its own setlist. -->
          <label class="row">
            <span>Setlist beside it</span>
            <SwitchKey on={prefs.setlist} label="Setlist beside it" onclick={() => set({ setlist: !prefs.setlist })} />
          </label>
        {/if}
      {:else}
        <p class="why">{here ? 'Into the Downloads folder in Settings.' : 'A download, to the phone or computer you are holding.'}</p>
      {/if}
    </CategoryCard>

    <section class="more">
      <button class="row" onclick={() => (more = !more)} aria-expanded={more}>
        <span class="text">
          <span>Dupe and setlist</span>
          <span class="dim small">Copies this edit without making a picture</span>
        </span>
        <span class={['turn', { down: more }]}><ChevronRight size={20} strokeWidth={1.75} /></span>
      </button>
      {#if more}
        <div class="row">
          <span class="text">
            <span>Dupe</span>
            <span class="dim small">A second entry for this photo in the library, from this edit</span>
          </span>
          <button class="button small" onclick={() => run(async () => ondupe())} disabled={!doc || app.notSaving}>
            <Copy size={16} strokeWidth={1.75} /> Create
          </button>
        </div>
        <div class="row">
          <span class="text">
            <span>Setlist</span>
            <span class="dim small">Every step and setting, for another photo or for glitchRx</span>
          </span>
          <span class="ends">
            <button class="button small" onclick={() => recipeInput.click()}>Load</button>
            <button class="button small" onclick={() => run(() => app.downloadRecipe())} disabled={app.recipe.steps.length === 0}>Download</button>
          </span>
        </div>
      {/if}
      <!-- No accept filter: iOS has no file type for .toml and would grey the
           setlist out. The server checks what is picked. -->
      <input bind:this={recipeInput} type="file" class="visually-hidden" onchange={loadRecipe} tabindex="-1" aria-label="Setlist file" />
    </section>
  </div>
</dialog>

<FolderPicker bind:this={picker} />

<style>
  .body {
    padding: 12px var(--pad) var(--pad);
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    max-height: calc(100dvh - 120px);
  }
  /* Not shrunk by the scrolling column. */
  .body > :global(*) {
    flex: none;
  }

  /* Save over (D-96): one card that is one button, the file it writes in
     full. Shown once the photo has been saved on the server. */
  .over,
  .more {
    --under: var(--card);
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }
  .over {
    display: flex;
    justify-content: flex-start;
    align-items: center;
    gap: 14px;
    padding: 14px;
    color: var(--accent);
    text-align: left;
  }
  .over .text {
    gap: 2px;
    color: var(--fg);
  }
  .verb {
    color: var(--accent);
    font-weight: 600;
  }
  .file {
    overflow-wrap: anywhere;
  }
  .over:active {
    opacity: 0.7;
  }

  /* The rows of Settings' cards. */
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 52px;
    min-width: 0;
    padding: 6px 0;
    text-align: left;
  }
  .row + .row,
  .why + .row,
  .size,
  .size + .row {
    border-top: var(--hairline);
  }
  .size {
    padding: 6px 0 10px;
  }
  label.row {
    cursor: pointer;
  }
  .row > .segmented {
    flex: 1;
  }
  .row input[type='text'] {
    flex: 1;
    min-width: 0;
  }
  .row > .button,
  .ends,
  .ext {
    flex: none;
  }
  .ends {
    display: flex;
    gap: 8px;
  }
  .text {
    display: flex;
    flex-direction: column;
    line-height: 1.28;
    min-width: 0;
  }
  .tipped {
    display: flex;
    align-items: center;
    gap: 7px;
  }
  /* What a row's (i) says, under it. */
  .why {
    margin: 0 0 10px;
    color: var(--fg-dim);
    font-size: 0.85rem;
    line-height: 1.4;
  }
  /* A switch that does not apply to the chosen format. */
  .off {
    opacity: 0.5;
  }
  select.blank {
    color: var(--accent);
    font-weight: 600;
  }

  .row > .folder {
    flex: 0 1 auto;
    min-width: 0;
  }
  .button > :global(svg) {
    flex: none;
    color: var(--accent);
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .more {
    padding: 0 14px;
  }
  /* A row that opens, not a key. */
  button.row {
    background: none;
    box-shadow: none;
    border-radius: 0;
    font-weight: inherit;
  }
  .turn {
    display: grid;
    color: var(--accent);
    transition: transform 0.2s ease;
  }
  .turn.down {
    transform: rotate(90deg);
  }

  .small:not(.button) {
    font-size: 0.8rem;
  }
</style>
