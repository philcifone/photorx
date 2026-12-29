<!-- Settings (SPEC D-23; layout chosen by Phil, 2026-12-01): a card on
     desktop, a sheet from the bottom on phones, the same dialog as
     glitchRx's. Grouped as iOS does: a small grey label, then a rounded
     group of rows.

     Appearance is a display preference, so it is per device (this
     browser). Culling, export and backups are stored on the server and
     follow you between devices; they change on Save (X leaves them as
     they were), as ScanRx's settings do. -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import {
    keepRunning,
    nativeFolders,
    pickFolderNatively,
    setKeepRunning,
    type KeepRunning,
  } from '../lib/desktop';
  import { ChevronRight } from '@lucide/svelte';
  import {
    backupNow,
    backWith,
    forgetLibrary,
    getSettings,
    listMarks,
    marksUrl,
    movedLibrary,
    openLibrary,
    removeLibrary,
    restoreMarks,
    uploadMarks,
    updateSettings,
    setBrowse,
    setOpen,
    newToken,
    addressQr,
    waitForServer,
    KINDS,
    SAVE_FORMATS,
    type KnownLibrary,
    type MarksFile,
    type Settings,
    type SettingsView,
  } from '../lib/api';
  import { delivery } from '../lib/saved.svelte';
  import { formatSize } from '../lib/exif';
  import { COLORS, type DoubleTap } from '../lib/cull';
  import RemoveLibraryDialog from './RemoveLibraryDialog.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import { app as editor } from '../editor/lib/app.svelte';
  import { setTheme, theme, type ThemeChoice } from '../lib/theme.svelte';

  let {
    onchange,
    onadd,
  }: {
    onchange: (s: Settings) => void;
    /** Open the page for adding a library, with these marks to put back. */
    onadd: (library: SettingsView['library'], marks: MarksFile | null) => void;
  } = $props();

  let dialog: HTMLDialogElement;
  let view = $state<SettingsView | null>(null);
  let error = $state('');
  let backingUp = $state(false);
  let picker = $state<FolderPicker>();
  let remover = $state<RemoveLibraryDialog>();

  /** Choose the export folder in the folder browser (SPEC D-30). */
  async function chooseExportFolder() {
    if (!view || !picker) return;
    const rel = await picker.pick('Export folder', draft.export_dir ?? view.export.rel, view.export.dir);
    if (rel !== null) set('export_dir', rel);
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
    const rel = await picker.pick('Downloads folder', draft.downloads_dir ?? view.downloads.rel, view.downloads.dir);
    if (rel !== null) set('downloads_dir', rel);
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

  async function switchTo(to: { known: string }) {
    error = '';
    try {
      await openLibrary(to, (name) => (switching = name));
    } catch (e) {
      error = message(e);
    }
    switching = null;
  }

  /** Remove or forget, once confirmed. Without the library in use, photoRx
   *  starts again with another, or asks for one. */
  async function removeOrForget(kind: 'remove' | 'forget', l: { path: string }) {
    if (kind === 'forget') {
      view = (await forgetLibrary(l.path)).settings;
      marks = await listMarks();
      return;
    }
    const inUse = l.path === view?.library.path;
    const after = await removeLibrary(l.path);
    if (inUse) await backWith((now) => now.path !== l.path);
    view = after;
    removedOpen = true;
  }

  /** The folder of a library that is not where it was. */
  async function find(l: KnownLibrary) {
    const f = await picker?.pick(`Where is ${l.name} now?`, null);
    if (f == null) return;
    error = '';
    try {
      view = await movedLibrary(l.path, f);
    } catch (e) {
      error = message(e);
    }
  }

  // Marks files (SPEC 3.7), in the fold with the removed libraries.
  let removedOpen = $state(false);
  let marks = $state<MarksFile[]>([]);
  let marksInput = $state<HTMLInputElement>();

  /** Into the open library if they are of it or a folder in it; else their
   *  own library is added again with them. */
  async function restore(m: MarksFile) {
    if (!view) return;
    const here = view.library.path;
    if (m.library !== here && !m.library.startsWith(`${here}/`)) {
      dialog.close();
      return onadd(view.library, m);
    }
    error = '';
    try {
      await restoreMarks(m.name);
      dialog.close();
      onchange(view.settings);
    } catch (e) {
      error = message(e);
    }
  }

  async function upload(e: Event & { currentTarget: HTMLInputElement }) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    error = '';
    try {
      await uploadMarks(file);
      marks = await listMarks();
    } catch (err) {
      error = message(err);
    }
  }

  const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

  // The desktop app's server switches (D-83): Keep running (the systemd
  // service) and Open to other devices, with the address, its QR code and
  // the token below them.
  let keep = $state<KeepRunning | null>(null);
  /** What the server is doing while a switch takes effect, if anything. */
  let serverBusy = $state<string | null>(null);
  /** The address whose QR code shows (the LAN's, unless another is tapped). */
  let qrAddress = $state<string | null>(null);
  let qrUrl = $state<string | null>(null);
  let tokenCopied = $state(false);
  let confirmNewToken = $state(false);

  // The QR code for the address shown, fetched as the window (it needs the
  // window's key); the old image's object URL let go.
  $effect(() => {
    const serving = view?.serving;
    const address =
      serving?.open && serving.addresses.length
        ? serving.addresses.includes(qrAddress ?? '')
          ? qrAddress!
          : serving.addresses[0]
        : null;
    let url: string | null = null;
    let gone = false;
    if (address) {
      addressQr(address)
        .then((u) => {
          if (gone) URL.revokeObjectURL(u);
          else qrUrl = url = u;
        })
        .catch(() => (qrUrl = null));
    } else {
      qrUrl = null;
    }
    return () => {
      gone = true;
      if (url) URL.revokeObjectURL(url);
    };
  });

  async function changeKeepRunning(on: boolean) {
    error = '';
    serverBusy = on ? 'Handing photoRx over to the service...' : 'Bringing photoRx back into the app...';
    try {
      await setKeepRunning(on);
      keep = await keepRunning();
    } catch (e) {
      error = String(e);
      keep = await keepRunning().catch(() => keep);
    } finally {
      serverBusy = null;
    }
  }

  async function changeOpen(open: boolean) {
    error = '';
    try {
      const r = await setOpen(open);
      if (r.restarting) {
        serverBusy = open ? 'Opening to other devices...' : 'Closing to other devices...';
        if (!(await waitForServer())) {
          error = 'photoRx did not come back. Check its log; the change applies at the next start.';
        }
      }
      view = await getSettings();
    } catch (e) {
      error = String(e);
    } finally {
      serverBusy = null;
    }
  }

  async function copyToken() {
    const token = view?.serving?.token;
    if (!token) return;
    try {
      await navigator.clipboard.writeText(token);
      tokenCopied = true;
      setTimeout(() => (tokenCopied = false), 1500);
    } catch (e) {
      error = String(e);
    }
  }

  /** A new token: the server starts again with it, and this window signs
   *  itself back in with it (`?token=` sets the cookie). */
  async function makeNewToken() {
    confirmNewToken = false;
    error = '';
    try {
      const { token } = await newToken();
      serverBusy = 'Starting again with the new token...';
      await new Promise((ok) => setTimeout(ok, 900)); // let it stop first
      const until = Date.now() + 30_000;
      while (Date.now() < until) {
        try {
          // Unauthenticated, so any answer means it is back.
          await fetch('/favicon.svg', { cache: 'no-store' });
          location.replace(`/?token=${encodeURIComponent(token)}`);
          return;
        } catch {
          await new Promise((ok) => setTimeout(ok, 400));
        }
      }
      error = 'photoRx did not come back. Check its log.';
    } catch (e) {
      error = String(e);
    }
    serverBusy = null;
  }

  /** Open the dialog, with fresh settings and the current backup list. */
  export function show(): void {
    error = '';
    draft = {};
    confirmNewToken = false;
    dialog.showModal();
    getSettings()
      .then((v) => (view = v))
      .catch((e) => (error = String(e)));
    removedOpen = false;
    listMarks()
      .then((m) => (marks = m))
      .catch(() => (marks = []));
    keepRunning()
      .then((k) => (keep = k))
      .catch(() => (keep = null));
  }

  const THEMES: { id: ThemeChoice; label: string }[] = [
    { id: 'light', label: 'Light' },
    { id: 'dark', label: 'Dark' },
    { id: 'system', label: 'System' },
  ];

  /** Changes not saved yet: Save sends them, X leaves them behind. What is
   *  not a setting acts at once, as it always did: the theme, the library,
   *  a backup, and what other devices may reach. */
  let draft = $state<Partial<Settings>>({});
  let saving = $state(false);
  /** The settings as the window shows them. */
  const now = $derived(view ? { ...view.settings, ...draft } : null);

  function set<K extends keyof Settings>(key: K, value: Settings[K]) {
    draft = { ...draft, [key]: value };
  }

  /** A folder chosen but not saved yet, as the rows show it: from the
   *  folder browser it is relative to home, from the system's dialog full. */
  const shownFolder = (rel: string) => (rel.startsWith('/') ? rel : `~/${rel}`);

  async function save() {
    if (!Object.keys(draft).length) return dialog.close();
    saving = true;
    error = '';
    try {
      view = await updateSettings($state.snapshot(draft) as Partial<Settings>);
      draft = {};
      onchange(view.settings);
      dialog.close();
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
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
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel"><XMark /></button>
    <h2 id="settings-title">Settings</h2>
    <button class="button primary" onclick={save} disabled={!view || saving}>Save</button>
  </div>

  <!-- Under the head, in sight wherever the page is scrolled to. -->
  {#if error}<p class="error small alert" role="alert">{error}</p>{/if}
  <div class="body scroll-well">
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

    {#if view && now}
      <h3 class="section-label">Library</h3>
      <section class="group">
        <div class="row">
          <span class="text">
            <span>{view.library.name}</span>
            <span class="dim small mono">{view.library.path}</span>
          </span>
          {#if !view.library.pinned}
            <button
              class="action"
              onclick={() => view && remover?.show('remove', view.library)}
              disabled={switching !== null}>Remove</button
            >
          {/if}
        </div>
        {#each view.library.others as other (other.path)}
          <div class="row">
            <span class="text">
              <span>{other.name}</span>
              {#if other.inside}
                <span class="dim small">Inside {other.inside}</span>
              {:else}
                <span class="dim small mono">{other.path}</span>
              {/if}
              {#if other.missing}
                <span class="dim small">Folder not found</span>
              {/if}
            </span>
            <span class="actions">
              {#if other.lost && !other.inside}
                <button class="action" onclick={() => find(other)} disabled={switching !== null}>Find</button>
              {:else if !view.library.pinned && !other.missing}
                <button
                  class="action"
                  onclick={() => switchTo({ known: other.path })}
                  disabled={switching !== null}>Switch</button
                >
              {/if}
              <button class="action" onclick={() => remover?.show('remove', other)} disabled={switching !== null}
                >Remove</button
              >
            </span>
          </div>
        {/each}
        {#if !view.library.pinned && (view.export.can_browse || nativeFolders())}
          <div class="row">
            <button
              class="action"
              onclick={() => {
                dialog.close();
                if (view) onadd(view.library, null);
              }}
              disabled={switching !== null}>Add a library</button
            >
          </div>
        {/if}
      </section>
      {#if switching}
        <p class="small note" role="status">Opening {switching}...</p>
      {:else if view.library.pinned}
        <p class="dim small note">
          Set with --root for this run. Start photoRx without it to switch libraries here.
        </p>
      {:else}
        <p class="dim small note">
          A library inside another shares its stars, edits and excluded folders. Switching restarts photoRx, which takes
          a moment.
        </p>
      {/if}

      {#if view.library.removed.length || marks.length}
        <section class="group">
          <button class="row disclosure" aria-expanded={removedOpen} onclick={() => (removedOpen = !removedOpen)}>
            <span>Removed libraries</span>
            <ChevronRight class="chev" size={18} strokeWidth={1.75} />
          </button>
          {#if removedOpen}
            {#each view.library.removed as l (l.path)}
              <div class="row">
                <span class="text">
                  <span>{l.name}</span>
                  <span class="dim small"
                    >{l.used_by.length
                      ? `${l.used_by.join(', ')} still ${l.used_by.length > 1 ? 'use' : 'uses'} its stars and edits`
                      : 'Stars and edits kept'}</span
                  >
                </span>
                <span class="actions">
                  {#if !view.library.pinned && !l.missing}
                    <button class="action" onclick={() => switchTo({ known: l.path })} disabled={switching !== null}
                      >Put back</button
                    >
                  {/if}
                  <button
                    class="action forget"
                    onclick={() => remover?.show('forget', l)}
                    disabled={l.used_by.length > 0 || switching !== null}>Forget...</button
                  >
                </span>
              </div>
            {/each}
            {#each marks as m (m.name)}
              <div class="row">
                <span class="text">
                  <span class="mono small">{m.name}</span>
                  <span class="dim small"
                    >{m.photos.toLocaleString()} {m.photos === 1 ? 'photo' : 'photos'}, {m.edits.toLocaleString()}
                    {m.edits === 1 ? 'edit' : 'edits'}</span
                  >
                </span>
                <span class="actions">
                  <button class="action" onclick={() => delivery.deliver({ url: marksUrl(m.name), name: m.name })}
                    >Download</button
                  >
                  <button class="action" onclick={() => restore(m)} disabled={switching !== null}>Restore</button>
                </span>
              </div>
            {/each}
            <div class="row">
              <span class="dim small">Have a marks file from before?</span>
              <button class="action" onclick={() => marksInput?.click()}>Add it</button>
            </div>
          {/if}
        </section>
        <input bind:this={marksInput} type="file" accept=".json,application/json" onchange={upload} hidden />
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
            checked={now.auto_advance}
            onchange={(e) => set('auto_advance', e.currentTarget.checked)}
          />
        </label>
        <label class="row">
          <span class="text">
            <span>Double tap</span>
            <span class="dim small">On a photo, by touch. Again to clear</span>
          </span>
          <select
            value={now.double_tap}
            onchange={(e) => set('double_tap', e.currentTarget.value as DoubleTap)}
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

      <!-- This device's, so it acts at once, as the theme does. -->
      <h3 class="section-label">Editing on the photo</h3>
      <section class="group">
        <label class="row">
          <span class="text">
            <span>Magnifier</span>
            <span class="dim small">Shows what your finger covers, for fine work</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={editor.tool.magnifier}
            onchange={(e) => editor.setTool({ magnifier: e.currentTarget.checked })}
          />
        </label>
        <label class="row">
          <span class="text">
            <span>Pen pressure</span>
            <span class="dim small">A brush asks what pressing harder with a pen does</span>
          </span>
          <input
            type="checkbox"
            class="switch"
            checked={editor.tool.pen}
            onchange={(e) => editor.setTool({ pen: e.currentTarget.checked })}
          />
        </label>
      </section>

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
            checked={now.stacks}
            onchange={(e) => set('stacks', e.currentTarget.checked)}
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
            checked={now.bursts}
            onchange={(e) => set('bursts', e.currentTarget.checked)}
          />
        </label>
        <button class="row disclosure" aria-expanded={labelsOpen} onclick={() => (labelsOpen = !labelsOpen)}>
          <span class="text">
            <span>File labels</span>
            <span class="dim small">{labelSummary(now.labels)}</span>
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
              checked={now.labels.includes(k.id)}
              onchange={(e) => {
                const on = e.currentTarget.checked;
                const rest = now!.labels.filter((x) => x !== k.id);
                set('labels', on ? [...rest, k.id] : rest);
              }}
            />
          </label>
        {/each}
        {/if}
      </section>
      <p class="dim small note">File labels name a thumbnail's format, in its top right.</p>

      <h3 class="section-label">Excluded folders</h3>
      <section class="group">
        {#each now.excluded as path (path)}
          <div class="row">
            <span class="mono small">{path}</span>
            <button
              class="action"
              onclick={() =>
                set(
                  'excluded',
                  now!.excluded.filter((p) => p !== path),
                )}>Include</button
            >
          </div>
        {:else}
          <div class="row"><span class="dim">None</span></div>
        {/each}
      </section>
      <p class="dim small note">
        Never read, photos hidden, decisions kept. To exclude a folder, right-click it in the folder
        list, or press and hold it on a phone.
      </p>

      <h3 class="section-label">Export</h3>
      <section class="group">
        <label class="row">
          <span class="text">
            <span>Save as</span>
            <span class="dim small">What Export opens on, on every device</span>
          </span>
          <select
            value={now.save_format ?? ''}
            onchange={(e) => set('save_format', (e.currentTarget.value || null) as Settings['save_format'])}
          >
            {#if !now.save_format}<option value="">Not chosen</option>{/if}
            {#each SAVE_FORMATS as f (f.id)}<option value={f.id}>{f.label}</option>{/each}
          </select>
        </label>
        <div class="row">
          <span class="text">
            <span>Export folder</span>
            <span class="dim small mono">{draft.export_dir ? shownFolder(draft.export_dir) : draft.export_dir === null ? 'The default folder' : view.export.dir}</span>
          </span>
          {#if view.export.can_browse || nativeFolders()}
            <button class="action" onclick={chooseExportFolder}>Change</button>
          {/if}
        </div>
        {#if draft.export_dir !== undefined ? draft.export_dir !== null : !view.export.default}
          <div class="row">
            <span class="dim small">The default is the data folder's exports folder.</span>
            <button class="action" onclick={() => set('export_dir', null)}>Use default</button>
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
              <span class="dim small mono">{draft.downloads_dir ? shownFolder(draft.downloads_dir) : draft.downloads_dir === null ? 'The default folder' : d.dir}</span>
            </span>
            <button class="action" onclick={chooseDownloads}>Change</button>
          </div>
          {#if draft.downloads_dir !== undefined ? draft.downloads_dir !== null : !d.default}
            <div class="row">
              <span class="dim small">The default is your Downloads folder.</span>
              <button class="action" onclick={() => set('downloads_dir', null)}>Use default</button>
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
        {#if view.serving}
          {@const serving = view.serving}
          <section class="group">
            {#if keep?.available}
              <label class="row">
                <span class="text">
                  <span>Keep running</span>
                  <span class="dim small">Serves with the window closed, and from login</span>
                </span>
                <input
                  type="checkbox"
                  class="switch"
                  checked={keep.on}
                  disabled={serverBusy !== null}
                  onchange={(e) => changeKeepRunning(e.currentTarget.checked)}
                />
              </label>
            {/if}
            <label class="row">
              <span class="text">
                <span>Open to other devices</span>
                <span class="dim small">Phones and browsers on this network</span>
              </span>
              <input
                type="checkbox"
                class="switch"
                checked={serving.open}
                disabled={serverBusy !== null}
                onchange={(e) => changeOpen(e.currentTarget.checked)}
              />
            </label>
            {#if serving.open}
              {#each serving.addresses as address, i (address)}
                {@const shown = qrAddress === address || (i === 0 && !serving.addresses.includes(qrAddress ?? ''))}
                <button class="row address" onclick={() => (qrAddress = address)} aria-pressed={shown}>
                  {#if shown}
                    {#if qrUrl}
                      <img class="qr" src={qrUrl} alt={`QR code for http://${address}:${serving.port}`} />
                    {:else}
                      <span class="qr"></span>
                    {/if}
                  {/if}
                  <span class="text">
                    <span class="mono">http://{address}:{serving.port}</span>
                    {#if shown}
                      <span class="dim small">Scan, or type it, then the token</span>
                    {/if}
                  </span>
                </button>
              {:else}
                <div class="row">
                  <span class="dim small">No network address on this computer.</span>
                </div>
              {/each}
              {#if serving.token}
                <div class="row">
                  <span class="text">
                    <span>Token</span>
                    <span class="dim small mono">{'\u2022'.repeat(16)}</span>
                  </span>
                  <span class="actions">
                    <button class="action" onclick={copyToken} disabled={serverBusy !== null}
                      >{tokenCopied ? 'Copied' : 'Copy'}</button
                    >
                    <ConfirmKeys bind:asking={confirmNewToken} title="New token" choices={[{ name: 'New token', act: makeNewToken }]}>
                      {#snippet key(ask)}
                        <button class="action" onclick={ask} disabled={serverBusy !== null}>New</button>
                      {/snippet}
                    </ConfirmKeys>
                  </span>
                </div>
                {#if confirmNewToken}
                  <div class="row">
                    <span class="dim small">Every other device signs in again with the new token.</span>
                  </div>
                {/if}
              {/if}
            {/if}
          </section>
          {#if serverBusy}
            <p class="small note" role="status">{serverBusy}</p>
          {/if}
        {/if}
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
              <button class="icon-btn flat" onclick={() => removePlace(f)} title="Remove" aria-label={`Remove ${f}`}
                ><XMark size={18} /></button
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
            checked={now.backups}
            onchange={(e) => set('backups', e.currentTarget.checked)}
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

  </div>
</dialog>

<FolderPicker bind:this={picker} />
<RemoveLibraryDialog bind:this={remover} onconfirm={removeOrForget} />

<style>
  .alert {
    margin: 0;
    padding: 8px var(--pad);
    border-bottom: var(--hairline);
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
  /* Open to other devices: an address, with its QR code when chosen. */
  .address {
    justify-content: flex-start;
    width: 100%;
    text-align: left;
    color: inherit;
    padding: 8px 0;
  }
  .qr {
    flex: none;
    width: 96px;
    height: 96px;
    border-radius: 6px;
    background: var(--fill);
  }
  .actions {
    flex: none;
    display: flex;
    gap: 16px;
  }  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  .action.forget:not(:disabled) {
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
