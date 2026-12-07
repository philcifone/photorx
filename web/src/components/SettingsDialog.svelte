<!-- Settings (SPEC D-23; layout chosen by Phil, 2026-12-01): a card on
     desktop, a sheet from the bottom on phones, the same dialog as
     glitchRx's. Grouped as iOS does: a small grey label, then a rounded
     group of rows.

     Appearance is a display preference, so it is per device (this
     browser). Culling, export and backups are stored on the server and
     follow you between devices. -->
<script lang="ts">
  import { nativeFolders, pickFolderNatively } from '../lib/desktop';
  import { Check, ChevronRight, Trash2, X } from '@lucide/svelte';
  import {
    backupNow,
    deleteLibrary,
    getSettings,
    switchLibrary,
    updateSettings,
    setBrowse,
    KINDS,
    type Settings,
    type SettingsView,
  } from '../lib/api';
  import { formatSize } from '../lib/exif';
  import { COLORS, type DoubleTap } from '../lib/cull';
  import DeleteLibraryDialog from './DeleteLibraryDialog.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import { setTheme, theme, type ThemeChoice } from '../lib/theme.svelte';

  let { onchange }: { onchange: (s: Settings) => void } = $props();

  let dialog: HTMLDialogElement;
  let view = $state<SettingsView | null>(null);
  let error = $state('');
  let backingUp = $state(false);
  let picker = $state<FolderPicker>();
  let deleter = $state<DeleteLibraryDialog>();

  /** Choose the export folder in the folder browser (SPEC D-30). */
  async function chooseExportFolder() {
    if (!view || !picker) return;
    const rel = await picker.pick('Export folder', view.export.rel, view.export.dir);
    if (rel !== null) await change('export_dir', rel);
  }

  // The folders beyond home other devices may browse (D-76): the desktop
  // app only, where the system's dialog picks them.
  async function addPlace() {
    if (!view?.browse) return;
    const f = await pickFolderNatively('A folder other devices may browse');
    if (f === null || view.browse.folders.includes(f)) return;
    await savePlaces([...view.browse.folders, f]);
  }

  async function removePlace(f: string) {
    if (!view?.browse) return;
    await savePlaces(view.browse.folders.filter((x) => x !== f));
  }

  async function savePlaces(folders: string[]) {
    error = '';
    try {
      view = await setBrowse(folders);
    } catch (e) {
      error = String(e);
    }
  }

  /** Choose the desktop app's Downloads folder (D-74). */
  async function chooseDownloads() {
    if (!view?.downloads || !picker) return;
    const rel = await picker.pick('Downloads folder', view.downloads.rel, view.downloads.dir);
    if (rel !== null) await change('downloads_dir', rel);
  }

  // Switching the library (D-41): photoRx starts again with it, so the
  // page waits until the server answers with the new library, then loads
  // afresh at the top (folder ids belong to one library).
  let switching = $state<string | null>(null);

  // The file label switches, folded away until asked for.
  let labelsOpen = $state(false);
  /** What the folded row says: which formats wear a label. */
  function labelSummary(on: string[]): string {
    const names = KINDS.filter((k) => on.includes(k.id)).map((k) => k.label);
    return names.length === 0 ? 'None' : names.length === KINDS.length ? 'All' : names.join(', ');
  }
  const SWITCH_GIVE_UP_MS = 30_000;

  async function chooseLibrary() {
    if (!view || !picker) return;
    const rel = await picker.pick('Library', view.library.rel, view.library.path);
    if (rel !== null) await switchTo({ path: rel });
  }

  async function switchTo(to: { path: string } | { known: string }) {
    error = '';
    try {
      const r = await switchLibrary(to);
      if (!r.restarting) return; // already the library in use
      switching = r.name;
      const until = Date.now() + SWITCH_GIVE_UP_MS;
      await new Promise((ok) => setTimeout(ok, 600)); // let it stop first
      while (Date.now() < until) {
        try {
          if ((await getSettings()).library.path === r.path) {
            location.replace(location.pathname); // fresh, at the top
            return;
          }
        } catch {
          // Not answering yet: it is starting.
        }
        await new Promise((ok) => setTimeout(ok, 400));
      }
      switching = null;
      error = 'photoRx did not come back with the new library. Check its log; it opens at the next start.';
    } catch (e) {
      switching = null;
      error = String(e);
    }
  }

  /** Open the dialog, with fresh settings and the current backup list. */
  export function show(): void {
    error = '';
    dialog.showModal();
    getSettings()
      .then((v) => (view = v))
      .catch((e) => (error = String(e)));
  }

  const THEMES: { id: ThemeChoice; label: string }[] = [
    { id: 'light', label: 'Light' },
    { id: 'dark', label: 'Dark' },
    { id: 'system', label: 'System' },
  ];

  /** Change one setting at once on screen, then save it; on failure the
   *  old value comes back and the error shows. */
  async function change<K extends keyof Settings>(key: K, value: Settings[K]) {
    if (!view) return;
    const before = view.settings[key];
    view.settings[key] = value;
    error = '';
    try {
      view = await updateSettings({ [key]: value });
      onchange(view.settings);
    } catch (e) {
      view.settings[key] = before;
      error = String(e);
    }
  }

  async function backUp() {
    backingUp = true;
    error = '';
    try {
      view = await backupNow();
    } catch (e) {
      error = String(e);
    } finally {
      backingUp = false;
    }
  }

  /** "Today, 1:11 AM", "Yesterday, ...", or "Nov 29, 1:11 AM". */
  function when(ms: number): string {
    const d = new Date(ms);
    const time = d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
    const day = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
    const today = new Date();
    const start = new Date(today.getFullYear(), today.getMonth(), today.getDate()).getTime();
    if (day === start) return `Today, ${time}`;
    if (day === start - 86_400_000) return `Yesterday, ${time}`;
    return `${d.toLocaleDateString([], { month: 'short', day: 'numeric' })}, ${time}`;
  }

  const last = $derived(view?.backups.files[0] ?? null);
</script>

<dialog bind:this={dialog} aria-labelledby="settings-title">
  <div class="head">
    <h2 id="settings-title">Settings</h2>
    <button class="icon-btn" onclick={() => dialog.close()} title="Done" aria-label="Done">
      <Check size={20} strokeWidth={1.75} />
    </button>
  </div>

  <div class="body">
    <h3 class="section-label">Appearance</h3>
    <div class="segmented" role="radiogroup" aria-label="Appearance">
      {#each THEMES as t (t.id)}
        <button
          role="radio"
          aria-checked={theme.choice === t.id}
          class:on={theme.choice === t.id}
          onclick={() => setTheme(t.id)}>{t.label}</button
        >
      {/each}
    </div>
    <p class="dim small note">This device only.</p>

    {#if view}
      <h3 class="section-label">Library</h3>
      <section class="group">
        <div class="row">
          <span class="text">
            <span>{view.library.name}</span>
            <span class="dim small mono">{view.library.path}</span>
          </span>
          {#if !view.library.pinned && (view.export.can_browse || nativeFolders())}
            <button class="action" onclick={chooseLibrary} disabled={switching !== null}
              >Change</button
            >
          {/if}
        </div>
        {#each view.library.others as other (other.path)}
          <div class="row">
            <span class="text">
              <span>{other.name}</span>
              <span class="dim small mono">{other.path}</span>
              {#if other.missing}
                <span class="dim small">Folder not found</span>
              {/if}
            </span>
            {#if !view.library.pinned && !other.missing}
              <button
                class="action"
                onclick={() => switchTo({ known: other.path })}
                disabled={switching !== null}>Switch</button
              >
            {/if}
            <!-- Delete (D-42): its database, never its photos; asks first. -->
            <button
              class="icon-btn delete"
              onclick={() => deleter?.show(other)}
              disabled={switching !== null}
              title={`Delete ${other.name} from photoRx`}
              aria-label={`Delete ${other.name} from photoRx`}
            >
              <Trash2 size={18} strokeWidth={1.75} />
            </button>
          </div>
        {/each}
      </section>
      {#if switching}
        <p class="small note" role="status">Opening {switching}...</p>
      {:else if view.library.pinned}
        <p class="dim small note">
          Set with --root for this run. Start photoRx without it to switch libraries here.
        </p>
      {:else}
        <p class="dim small note">
          Each library keeps its own flags, stars, labels and excluded folders. Switching restarts
          photoRx, which takes a moment.
        </p>
      {/if}

      <h3 class="section-label">Culling</h3>
      <section class="group">
        <label class="row">
          <span class="text">
            <span>Auto-advance</span>
            <span class="dim small">Next photo after a flag, star or color</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={view.settings.auto_advance}
            onchange={(e) => change('auto_advance', e.currentTarget.checked)}
          />
        </label>
        <label class="row">
          <span class="text">
            <span>Double tap</span>
            <span class="dim small">On a photo, by touch. Again to clear</span>
          </span>
          <select
            value={view.settings.double_tap}
            onchange={(e) => change('double_tap', e.currentTarget.value as DoubleTap)}
          >
            <optgroup label="Flag">
              <option value="pick">Pick</option>
              <option value="reject">Reject</option>
            </optgroup>
            <optgroup label="Stars">
              {#each [1, 2, 3, 4, 5] as n (n)}
                <option value={`star${n}`}>{n} star{n > 1 ? 's' : ''}</option>
              {/each}
            </optgroup>
            <optgroup label="Color">
              {#each COLORS as c (c)}
                <option value={c}>{c[0].toUpperCase() + c.slice(1)}</option>
              {/each}
            </optgroup>
          </select>
        </label>
      </section>
      <p class="dim small note">Shift with a flag or star key always moves on, once.</p>

      <!-- One switch per file kind, folded into one row until opened
           (Phil, 2026-12-01: it took over the whole screen). -->
      <h3 class="section-label">Grid</h3>
      <section class="group">
        <label class="row">
          <span class="text">
            <span>Stacks</span>
            <span class="dim small">A RAW and its JPEG as one photo, decided together</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={view.settings.stacks}
            onchange={(e) => change('stacks', e.currentTarget.checked)}
          />
        </label>
        <label class="row">
          <span class="text">
            <span>Bursts</span>
            <span class="dim small">Frames shot in a quick run as one photo, opened to compare</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={view.settings.bursts}
            onchange={(e) => change('bursts', e.currentTarget.checked)}
          />
        </label>
        <button class="row disclosure" aria-expanded={labelsOpen} onclick={() => (labelsOpen = !labelsOpen)}>
          <span class="text">
            <span>File labels</span>
            <span class="dim small">{labelSummary(view.settings.labels)}</span>
          </span>
          <ChevronRight size={18} strokeWidth={1.75} class="chev" />
        </button>
        {#if labelsOpen}
        {#each KINDS as k (k.id)}
          <label class="row sub">
            <span>{k.label}</span>
            <input
              type="checkbox"
              class="switch"
              checked={view.settings.labels.includes(k.id)}
              onchange={(e) => {
                const on = e.currentTarget.checked;
                const rest = view!.settings.labels.filter((x) => x !== k.id);
                change('labels', on ? [...rest, k.id] : rest);
              }}
            />
          </label>
        {/each}
        {/if}
      </section>
      <p class="dim small note">File labels name a thumbnail's format, in its top right.</p>

      <h3 class="section-label">Excluded folders</h3>
      <section class="group">
        {#each view.settings.excluded as path (path)}
          <div class="row">
            <span class="mono small">{path}</span>
            <button
              class="action"
              onclick={() =>
                change(
                  'excluded',
                  view!.settings.excluded.filter((p) => p !== path),
                )}>Include</button
            >
          </div>
        {:else}
          <div class="row"><span class="dim">None</span></div>
        {/each}
      </section>
      <p class="dim small note">
        Never read, photos hidden, decisions kept. To exclude a folder, use the eye on its row in the
        folder list, or press and hold it.
      </p>

      <h3 class="section-label">Export</h3>
      <section class="group">
        <div class="row">
          <span class="text">
            <span>Export folder</span>
            <span class="dim small mono">{view.export.dir}</span>
          </span>
          {#if view.export.can_browse || nativeFolders()}
            <button class="action" onclick={chooseExportFolder}>Change</button>
          {/if}
        </div>
        {#if !view.export.default}
          <div class="row">
            <span class="dim small">The default is the data folder's exports folder.</span>
            <button class="action" onclick={() => change('export_dir', null)}>Use default</button>
          </div>
        {/if}
      </section>
      <p class="dim small note">
        Where Export copies photos: any folder in the server's home folder. Inside the library,
        copies show up as photos of their own, unless you exclude the folder.
      </p>
      {#if view.downloads}
        {@const d = view.downloads}
        <h3 class="section-label">Downloads</h3>
        <section class="group">
          <div class="row">
            <span class="text">
              <span>Downloads folder</span>
              <span class="dim small mono">{d.dir}</span>
            </span>
            <button class="action" onclick={chooseDownloads}>Change</button>
          </div>
          {#if !d.default}
            <div class="row">
              <span class="dim small">The default is your Downloads folder.</span>
              <button class="action" onclick={() => change('downloads_dir', null)}>Use default</button>
            </div>
          {/if}
        </section>
        <p class="dim small note">
          Where the desktop app saves lists, contact sheets and edited photos. A file with the same
          name already there is kept; the new one gets -2.
        </p>
      {/if}

      {#if view.browse && nativeFolders()}
        <h3 class="section-label">Other devices</h3>
        <section class="group">
          <div class="row">
            <span class="text">
              <span>Home folder</span>
              <span class="dim small">Always</span>
            </span>
          </div>
          {#each view.browse.folders as f (f)}
            <div class="row">
              <span class="mono small path">{f}</span>
              <button class="icon-btn" onclick={() => removePlace(f)} title="Remove" aria-label={`Remove ${f}`}
                ><X size={18} strokeWidth={1.75} /></button
              >
            </div>
          {/each}
          <div class="row">
            <button class="action" onclick={addPlace}>Add folder</button>
          </div>
        </section>
        <p class="dim small note">
          The folders a phone or browser can open when choosing a library or an export folder. Here
          in the app you can choose any folder; only this app (or config.toml) changes this list.
        </p>
      {/if}

      <h3 class="section-label">Database backups</h3>
      <section class="group">
        <label class="row">
          <span class="text">
            <span>Daily backups</span>
            <span class="dim small">The newest {view.backups.keep} are kept</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={view.settings.backups}
            onchange={(e) => change('backups', e.currentTarget.checked)}
          />
        </label>
        <div class="row">
          <span class="text">
            <span>Last backup</span>
            <span class="dim small">
              {last ? `${when(last.at)}, ${formatSize(last.bytes)}` : 'None yet'}
            </span>
          </span>
          <button class="action" onclick={backUp} disabled={backingUp}>
            {backingUp ? 'Backing up...' : 'Back up now'}
          </button>
        </div>
      </section>
      <p class="dim small note">
        These copies only help if the database itself gets damaged. They sit on the same disk, so
        they don't help if the machine fails. Include this folder in your own backups:
      </p>
      <code class="path">{view.backups.dir}</code>
    {:else if !error}
      <p class="dim small note">Loading...</p>
    {/if}

    {#if error}
      <p class="error small note" role="alert">{error}</p>
    {/if}
  </div>
</dialog>

<FolderPicker bind:this={picker} />
<DeleteLibraryDialog
  bind:this={deleter}
  onconfirm={async (l) => {
    view = await deleteLibrary(l.path);
  }}
/>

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
    max-height: calc(100dvh - 120px);
    background: var(--bg);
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
    gap: 10px;
    min-height: 52px;
    min-width: 0;
  }
  .row + .row {
    border-top: var(--hairline);
  }
  label.row {
    cursor: pointer;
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
  .action:disabled {
    color: var(--fg-dim);
    cursor: default;
  }
  .small {
    font-size: 0.8rem;
  }
  .note {
    margin: 0 4px;
  }
  /* The folder to copy into one's own backups: selectable in one tap. */
  .path {
    margin: 0 4px;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--fill);
    font-family: var(--font-mono);
    font-size: 0.8rem;
    overflow-wrap: anywhere;
    user-select: all;
    -webkit-user-select: all;
  }
  .error {
    color: var(--danger);
  }
  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  .icon-btn.delete {
    flex: none;
    color: var(--danger);
  }
  /* A row that opens the rows below it. */
  .disclosure {
    width: 100%;
    text-align: left;
    color: inherit;
  }
  .disclosure :global(.chev) {
    flex: none;
    color: var(--fg-dim);
    transition: transform 160ms ease;
  }
  .disclosure[aria-expanded='true'] :global(.chev) {
    transform: rotate(90deg);
  }
  .row.sub {
    padding-left: 28px;
  }
</style>
