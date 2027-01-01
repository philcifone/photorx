<!-- Settings (SPEC D-23), in categories (docs/options/settings-and-export/): a
     card for each, and a way to jump to one (rx-ui's CategoryPage). A window on
     a desktop, a sheet from the bottom on phones.

     Device preferences are this browser's. The rest is stored on the server and
     follows you between devices; it changes on Save (X leaves it as it was), as
     ScanRx's settings do. -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import {
    keepRunning,
    nativeFolders,
    pickFolderNatively,
    setKeepRunning,
    type KeepRunning,
  } from '../lib/desktop';
  import { BookImage, BookPlus, ChevronRight, DatabaseBackup, Download, Grid2x2, Plus, Shuffle, TabletSmartphone, Trash2, Wifi } from '@lucide/svelte';
  import CategoryCard from 'rx-ui/CategoryCard.svelte';
  import CategoryPage, { type Category } from 'rx-ui/CategoryPage.svelte';
  import CategoryPart from 'rx-ui/CategoryPart.svelte';
  import {
    backupNow,
    backWith,
    forgetLibrary,
    getSettings,
    listMarks,
    marksUrl,
    movedLibrary,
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
  import { libraries, savedFirst } from '../lib/libraries.svelte';
  import { delivery } from '../lib/saved.svelte';
  import { formatSize } from '../lib/exif';
  import { COLORS, type DoubleTap } from '../lib/cull';
  import RemoveLibraryDialog from './RemoveLibraryDialog.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import SwitchKey from 'rx-ui/SwitchKey.svelte';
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

  // The categories, in order. LAN server is the desktop app's alone.
  const DEVICE: Category = { id: 'device', name: 'Device preferences', Icon: TabletSmartphone };
  const LIBRARY: Category = { id: 'library', name: 'Library', Icon: BookImage };
  const GRID: Category = { id: 'grid', name: 'Grid and culling', Icon: Grid2x2 };
  const EXPORT: Category = { id: 'export', name: 'Export', Icon: Download };
  const LAN: Category = { id: 'lan', name: 'LAN server', Icon: Wifi };
  const BACKUPS: Category = { id: 'backups', name: 'Backups', Icon: DatabaseBackup };
  const categories = $derived([DEVICE, LIBRARY, GRID, EXPORT, ...(view?.browse && nativeFolders() ? [LAN] : []), BACKUPS]);
  let page = $state<CategoryPage>();

  /** What went wrong, and the part of the window whose key was pressed. */
  type Place = 'window' | 'library' | 'places' | 'server' | 'backup';
  let trouble = $state<{ at: Place; why: string } | null>(null);
  const failed = (at: Place, e: unknown) => (trouble = { at, why: e instanceof Error ? e.message : String(e) });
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
    await savePlaces([...view.browse.folders, f], view.browse.drives);
  }

  async function removePlace(f: string) {
    if (!view?.browse) return;
    await savePlaces(view.browse.folders.filter((x) => x !== f), view.browse.drives);
  }

  async function savePlaces(folders: string[], drives: boolean) {
    trouble = null;
    try {
      view = await setBrowse(folders, drives);
    } catch (e) {
      failed('places', e);
    }
  }

  /** Choose the desktop app's Downloads folder (D-74). */
  async function chooseDownloads() {
    if (!view?.downloads || !picker) return;
    const rel = await picker.pick('Downloads folder', draft.downloads_dir ?? view.downloads.rel, view.downloads.dir);
    if (rel !== null) set('downloads_dir', rel);
  }


  /** What the folded row of removed libraries holds. */
  const removedSaid = (libraries: number, files: number) =>
    [libraries && `${libraries} kept`, files && `${files} saved ${files === 1 ? 'file' : 'files'}`].filter(Boolean).join(', ');

  // The file label switches, folded away until asked for.
  let labelsOpen = $state(false);
  /** What the folded row says: which formats wear a label. */
  function labelSummary(on: string[]): string {
    const names = KINDS.filter((k) => on.includes(k.id)).map((k) => k.label);
    return names.length === 0 ? 'None' : names.length === KINDS.length ? 'All' : names.join(', ');
  }

  async function switchTo(to: { known: string }) {
    trouble = null;
    try {
      await libraries.open(to);
    } catch (e) {
      failed('library', e);
    }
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
    if (inUse) await savedFirst();
    const after = await removeLibrary(l.path);
    if (inUse) await backWith((now) => now.path !== l.path);
    view = after;
    libraries.take(after.library);
    removedOpen = true;
  }

  /** The folder of a library that is not where it was. */
  async function find(l: KnownLibrary) {
    const f = await picker?.pick(`Where is ${l.name} now?`, null);
    if (f == null) return;
    trouble = null;
    try {
      view = await movedLibrary(l.path, f);
    } catch (e) {
      failed('library', e);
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
    trouble = null;
    try {
      await restoreMarks(m.name);
      dialog.close();
      onchange(view.settings);
    } catch (e) {
      failed('library', e);
    }
  }

  async function upload(e: Event & { currentTarget: HTMLInputElement }) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    trouble = null;
    try {
      await uploadMarks(file);
      marks = await listMarks();
    } catch (err) {
      failed('library', err);
    }
  }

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
    trouble = null;
    serverBusy = on ? 'Handing photoRx over to the service...' : 'Bringing photoRx back into the app...';
    try {
      await setKeepRunning(on);
      keep = await keepRunning();
    } catch (e) {
      failed('server', e);
      keep = await keepRunning().catch(() => keep);
    } finally {
      serverBusy = null;
    }
  }

  async function changeOpen(open: boolean) {
    trouble = null;
    try {
      const r = await setOpen(open);
      if (r.restarting) {
        serverBusy = open ? 'Opening to other devices...' : 'Closing to other devices...';
        if (!(await waitForServer())) {
          failed('server', 'photoRx did not come back. Check its log; the change applies at the next start.');
        }
      }
      view = await getSettings();
    } catch (e) {
      failed('server', e);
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
      failed('server', e);
    }
  }

  /** A new token: the server starts again with it, and this window signs
   *  itself back in with it (`?token=` sets the cookie). */
  async function makeNewToken() {
    confirmNewToken = false;
    trouble = null;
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
      failed('server', 'photoRx did not come back. Check its log.');
    } catch (e) {
      failed('server', e);
    }
    serverBusy = null;
  }

  /** Open the dialog, with fresh settings and the current backup list. */
  export function show(): void {
    trouble = null;
    draft = {};
    confirmNewToken = false;
    dialog.showModal();
    page?.start();
    getSettings()
      .then((v) => (view = v))
      .catch((e) => (failed('window', e)));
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
    trouble = null;
    try {
      view = await updateSettings($state.snapshot(draft) as Partial<Settings>);
      draft = {};
      onchange(view.settings);
      dialog.close();
    } catch (e) {
      failed('window', e);
    } finally {
      saving = false;
    }
  }

  async function backUp() {
    backingUp = true;
    trouble = null;
    try {
      view = await backupNow();
    } catch (e) {
      failed('backup', e);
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

<dialog bind:this={dialog} class="settings" aria-labelledby="settings-title">
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel"><XMark /></button>
    <h2 id="settings-title">Settings</h2>
    <button class="button primary" onclick={save} disabled={!view || saving}>Save</button>
  </div>
  <!-- What Save or the whole window ran into, by that key. Anything else says it
       in its own part. -->
  {@render wrong('window')}

  {#snippet wrong(place: Place)}
    {#if trouble?.at === place}<p class={['trouble small', { head: place === 'window' }]} role="alert">{trouble.why}</p>{/if}
  {/snippet}
  <!-- Takes something off a list: a red trash can, whose name says what. -->
  {#snippet trash(name: string, act: () => void)}
    <button class="button small bin" onclick={act} title={name} aria-label={name}><Trash2 size={17} strokeWidth={1.75} /></button>
  {/snippet}
  {#snippet opener(name: string, sub: string, open: boolean, flip: () => void)}
    <button class="row disclosure" aria-expanded={open} onclick={flip}>
      <span class="text"><span>{name}</span><span class="dim small">{sub}</span></span>
      <ChevronRight class="chev" size={18} strokeWidth={1.75} />
    </button>
  {/snippet}

  <CategoryPage bind:this={page} {categories}>
    <!-- This browser's own, so they act at once and wait for no Save. -->
    <CategoryCard {...DEVICE}>
      <CategoryPart label="Theme">
        <div class="row">
          <div class="segmented" role="radiogroup" aria-label="Theme">
            {#each THEMES as t (t.id)}
              <button role="radio" aria-checked={theme.choice === t.id} class:on={theme.choice === t.id} onclick={() => setTheme(t.id)}>{t.label}</button>
            {/each}
          </div>
        </div>
      </CategoryPart>
      <CategoryPart label="Editing on the photo">
        <label class="row">
          <span class="text">
            <span>Magnifier</span>
            <span class="dim small">Shows what your finger covers, for fine work</span>
          </span>
          <SwitchKey on={editor.tool.magnifier} label="Magnifier" onclick={() => editor.setTool({ magnifier: !editor.tool.magnifier })} />
        </label>
        <label class="row">
          <span class="text">
            <span>Pen pressure</span>
            <span class="dim small">A brush asks what pressing harder with a pen does</span>
          </span>
          <SwitchKey on={editor.tool.pen} label="Pen pressure" onclick={() => editor.setTool({ pen: !editor.tool.pen })} />
        </label>
      </CategoryPart>
    </CategoryCard>

    {#if view && now}
      <CategoryCard {...LIBRARY}>
        <CategoryPart
          label="Libraries"
          about={view.library.pinned
            ? 'Set with --root for this run. Start photoRx without it to switch libraries here.'
            : 'A library inside another shares its stars, edits and excluded folders. Switching restarts photoRx, which takes a moment.'}
        >
          <div class="row">
            <span class="text">
              <span>{view.library.name}</span>
              <span class="dim small mono">{view.library.path}</span>
            </span>
            {#if !view.library.pinned}
              {@render trash(`Remove ${view.library.name}`, () => view && remover?.show('remove', view.library))}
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
              <span class="ends">
                {#if other.lost && !other.inside}
                  <button class="button small" onclick={() => find(other)}>Find</button>
                {:else if !view.library.pinned && !other.missing}
                  <button class="button small" onclick={() => switchTo({ known: other.path })}>
                    <Shuffle size={16} strokeWidth={1.75} />Switch
                  </button>
                {/if}
                {@render trash(`Remove ${other.name}`, () => remover?.show('remove', other))}
              </span>
            </div>
          {/each}
          {#if !view.library.pinned && (view.export.can_browse || nativeFolders())}
            <div class="row middle">
              <button
                class="button"
                onclick={() => {
                  dialog.close();
                  if (view) onadd(view.library, null);
                }}><BookPlus size={18} strokeWidth={1.75} />Add a library</button
              >
            </div>
          {/if}
          {#if view.library.removed.length || marks.length}
            {@render opener('Removed libraries', removedSaid(view.library.removed.length, marks.length), removedOpen, () => (removedOpen = !removedOpen))}
            {#if removedOpen}
              {#each view.library.removed as l (l.path)}
                <div class="row sub">
                  <span class="text">
                    <span>{l.name}</span>
                    <span class="dim small"
                      >{l.used_by.length
                        ? `${l.used_by.join(', ')} still ${l.used_by.length > 1 ? 'use' : 'uses'} its stars and edits`
                        : 'Stars and edits kept'}</span
                    >
                  </span>
                  <span class="ends">
                    {#if !view.library.pinned && !l.missing}
                      <button class="button small" onclick={() => switchTo({ known: l.path })}>Put back</button>
                    {/if}
                    <button class="button small forget" onclick={() => remover?.show('forget', l)} disabled={l.used_by.length > 0}>Forget...</button>
                  </span>
                </div>
              {/each}
              {#each marks as m (m.name)}
                <div class="row sub">
                  <span class="text">
                    <span class="mono small">{m.name}</span>
                    <span class="dim small"
                      >{m.photos.toLocaleString()} {m.photos === 1 ? 'photo' : 'photos'}, {m.edits.toLocaleString()}
                      {m.edits === 1 ? 'edit' : 'edits'}{m.layouts
                        ? `, ${m.layouts.toLocaleString()} ${m.layouts === 1 ? 'layout' : 'layouts'}`
                        : ''}</span
                    >
                  </span>
                  <span class="ends">
                    <button class="button small" onclick={() => delivery.deliver({ url: marksUrl(m.name), name: m.name })}>Download</button>
                    <button class="button small" onclick={() => restore(m)}>Restore</button>
                  </span>
                </div>
              {/each}
              <div class="row sub">
                <span>From a saved file</span>
                <button class="button small" onclick={() => marksInput?.click()}>Choose</button>
              </div>
            {/if}
          {/if}
          <input bind:this={marksInput} type="file" accept=".json,application/json" onchange={upload} hidden />
          {@render wrong('library')}
        </CategoryPart>
        <CategoryPart
          label="Excluded folders"
          about="Never read, photos hidden, decisions kept. To exclude a folder, right-click it in the folder list, or press and hold it on a phone."
        >
          {#each now.excluded as path (path)}
            <div class="row">
              <span class="mono small">{path}</span>
              <button class="button small" onclick={() => set('excluded', now!.excluded.filter((p) => p !== path))}>Include</button>
            </div>
          {:else}
            <div class="row"><span class="dim">None</span></div>
          {/each}
        </CategoryPart>
      </CategoryCard>

      <CategoryCard {...GRID}>
        <CategoryPart label="Grid" about="File labels name a thumbnail's format, in its top right.">
          <label class="row">
            <span class="text">
              <span>Stacks</span>
              <span class="dim small">A RAW and its JPEG as one photo, decided together</span>
            </span>
            <SwitchKey on={now.stacks} label="Stacks" onclick={() => set('stacks', !now.stacks)} />
          </label>
          <label class="row">
            <span class="text">
              <span>Bursts</span>
              <span class="dim small">Frames shot in a quick run as one photo, opened to compare</span>
            </span>
            <SwitchKey on={now.bursts} label="Bursts" onclick={() => set('bursts', !now.bursts)} />
          </label>
          {@render opener('File labels', labelSummary(now.labels), labelsOpen, () => (labelsOpen = !labelsOpen))}
          {#if labelsOpen}
            {#each KINDS as k (k.id)}
              <label class="row sub">
                <span>{k.label}</span>
                <SwitchKey
                  on={now.labels.includes(k.id)}
                  label={k.label}
                  onclick={() => {
                    const rest = now!.labels.filter((x) => x !== k.id);
                    set('labels', now!.labels.includes(k.id) ? rest : [...rest, k.id]);
                  }}
                />
              </label>
            {/each}
          {/if}
        </CategoryPart>
        <CategoryPart label="Culling" about="Shift with a flag or star key always moves on, once.">
          <label class="row">
            <span class="text">
              <span>Auto-advance</span>
              <span class="dim small">Next photo after a flag, star or color</span>
            </span>
            <SwitchKey on={now.auto_advance} label="Auto-advance" onclick={() => set('auto_advance', !now.auto_advance)} />
          </label>
          <label class="row">
            <span class="text">
              <span>Double tap</span>
              <span class="dim small">On a photo, by touch. Again to clear</span>
            </span>
            <select value={now.double_tap} onchange={(e) => set('double_tap', e.currentTarget.value as DoubleTap)}>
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
        </CategoryPart>
      </CategoryCard>

      <CategoryCard {...EXPORT}>
        <CategoryPart
          label="Files"
          about={`Any folder in the server's home folder. Inside the library, copies show up as photos of their own, unless you exclude the folder.${view.downloads ? ' The Downloads folder is where the desktop app saves lists, contact sheets and edited photos: a file with the same name already there is kept, and the new one gets -2.' : ''}`}
        >
          <label class="row">
            <span class="text">
              <span>Save as</span>
              <span class="dim small">What Export opens on, on every device</span>
            </span>
            <select value={now.save_format ?? ''} onchange={(e) => set('save_format', (e.currentTarget.value || null) as Settings['save_format'])}>
              {#if !now.save_format}<option value="">Not chosen</option>{/if}
              {#each SAVE_FORMATS as f (f.id)}<option value={f.id}>{f.label}</option>{/each}
            </select>
          </label>
          {@render folder('Export folder', 'export_dir', view.export, view.export.can_browse || nativeFolders(), chooseExportFolder, "The default is the data folder's exports folder.")}
          {#if view.downloads}
            {@render folder('Downloads folder', 'downloads_dir', view.downloads, true, chooseDownloads, 'The default is your Downloads folder.')}
          {/if}
        </CategoryPart>
      </CategoryCard>

      {#if view.browse && nativeFolders()}
        <CategoryCard {...LAN}>
          {#if view.serving}
            {@const serving = view.serving}
            <CategoryPart label="This network">
              {#if keep?.available}
                <label class="row">
                  <span class="text">
                    <span>Keep running</span>
                    <span class="dim small">Serves with the window closed, and from login</span>
                  </span>
                  <SwitchKey on={keep.on} label="Keep running" disabled={serverBusy !== null} onclick={() => changeKeepRunning(!keep?.on)} />
                </label>
              {/if}
              <label class="row">
                <span class="text">
                  <span>Open to other devices</span>
                  <span class="dim small">Phones and browsers on this network</span>
                </span>
                <SwitchKey on={serving.open} label="Open to other devices" disabled={serverBusy !== null} onclick={() => changeOpen(!serving.open)} />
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
                      <span class="dim small mono">{confirmNewToken ? 'Every other device signs in again' : '\u2022'.repeat(16)}</span>
                    </span>
                    <span class="ends">
                      <button class="button small" onclick={copyToken} disabled={serverBusy !== null}>{tokenCopied ? 'Copied' : 'Copy'}</button>
                      <ConfirmKeys bind:asking={confirmNewToken} title="New token" choices={[{ name: 'New token', act: makeNewToken }]}>
                        {#snippet key(ask)}
                          <button class="button small" onclick={ask} disabled={serverBusy !== null}>New</button>
                        {/snippet}
                      </ConfirmKeys>
                    </span>
                  </div>
                {/if}
              {/if}
              {#if serverBusy}<p class="small" role="status">{serverBusy}</p>{/if}
              {@render wrong('server')}
            </CategoryPart>
          {/if}
          <CategoryPart
            label="Where they can look"
            about="For choosing a library or an export folder from a phone or browser. Here in the app you can choose any folder; only this app (or config.toml) changes this list."
          >
            <div class="row">
              <span class="text">
                <span>Home folder</span>
                <span class="dim small">Always</span>
              </span>
            </div>
            <label class="row">
              <span class="text">
                <span>Connected drives</span>
                <span class="dim small">NAS shares and USB disks</span>
              </span>
              <SwitchKey on={view.browse.drives} label="Connected drives" onclick={() => savePlaces(view?.browse?.folders ?? [], !view?.browse?.drives)} />
            </label>
            {#each view.browse.folders as f (f)}
              <div class="row">
                <span class="mono small">{f}</span>
                {@render trash(`Remove ${f}`, () => removePlace(f))}
              </div>
            {/each}
            <div class="row middle">
              <button class="button" onclick={addPlace}><Plus size={18} strokeWidth={1.75} />Add a folder</button>
            </div>
            {@render wrong('places')}
          </CategoryPart>
        </CategoryCard>
      {/if}

      <CategoryCard {...BACKUPS}>
        <CategoryPart
          label="Database"
          about="These copies only help if the database itself gets damaged. They sit on the same disk, so they don't help if the machine fails: include their folder in your own backups."
        >
          <label class="row">
            <span class="text">
              <span>Daily backups</span>
              <span class="dim small">The newest {view.backups.keep} are kept</span>
            </span>
            <SwitchKey on={now.backups} label="Daily backups" onclick={() => set('backups', !now.backups)} />
          </label>
          <div class="row">
            <span class="text">
              <span>Last backup</span>
              <span class="dim small">
                {last ? `${when(last.at)}, ${formatSize(last.bytes)}` : 'None yet'}
              </span>
            </span>
            <button class="button small" onclick={backUp} disabled={backingUp}>{backingUp ? 'Backing up...' : 'Back up now'}</button>
          </div>
          <div class="row">
            <span class="text">
              <span>Their folder</span>
              <code class="path">{view.backups.dir}</code>
            </span>
          </div>
          {@render wrong('backup')}
        </CategoryPart>
      </CategoryCard>
    {:else if !trouble}
      <p class="dim small">Loading...</p>
    {/if}
  </CategoryPage>

  <!-- A folder in the settings: where it is, Change, and the way back to the
       default one. A new one is shown before it is saved. -->
  {#snippet folder(name: string, key: 'export_dir' | 'downloads_dir', is: { dir: string; default: boolean }, can: boolean, choose: () => void, fallback: string)}
    {@const to = draft[key]}
    <div class="row">
      <span class="text">
        <span>{name}</span>
        <span class="dim small mono">{to ? shownFolder(to) : to === null ? 'The default folder' : is.dir}</span>
      </span>
      {#if can}<button class="button small" onclick={choose}>Change</button>{/if}
    </div>
    {#if to !== undefined ? to !== null : !is.default}
      <div class="row sub">
        <span class="dim small">{fallback}</span>
        <button class="button small" onclick={() => set(key, null)}>Use default</button>
      </div>
    {/if}
  {/snippet}
</dialog>

<FolderPicker bind:this={picker} />
<RemoveLibraryDialog bind:this={remover} onconfirm={removeOrForget} />

<style>
  /* Open, a column: the head, then the page, which fills it and scrolls. */
  .settings[open] {
    display: flex;
    flex-direction: column;
  }
  @media (min-width: 761px) {
    .settings {
      width: min(780px, calc(100vw - 32px));
      height: min(720px, calc(100dvh - 32px));
    }
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 52px;
    min-width: 0;
    padding: 6px 0;
  }
  .row + .row {
    border-top: var(--hairline);
  }
  .row.middle {
    justify-content: center;
  }
  .row.sub {
    padding-left: 22px;
  }
  .row > .segmented {
    flex: 1;
  }
  label.row {
    cursor: pointer;
  }
  .text {
    display: flex;
    flex-direction: column;
    line-height: 1.28;
    min-width: 0;
  }
  .ends {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .row > .button {
    flex: none;
  }
  select {
    max-width: 150px;
  }
  .button > :global(svg) {
    color: var(--accent);
  }
  .bin > :global(svg),
  .forget:not(:disabled) {
    color: var(--danger);
  }
  .small:not(.button) {
    font-size: 0.8rem;
  }
  p {
    margin: 4px 0;
  }
  .trouble {
    color: var(--danger);
  }
  .trouble.head {
    margin: 0;
    padding: 8px var(--pad);
    border-bottom: var(--hairline);
  }
  /* The folder to copy into one's own backups: selectable in one tap. */
  .path {
    color: var(--fg-dim);
    font-family: var(--font-mono);
    font-size: 0.8rem;
    overflow-wrap: anywhere;
    user-select: all;
    -webkit-user-select: all;
  }
  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  /* Open to other devices: an address, with its QR code when chosen. */
  .address {
    justify-content: flex-start;
    width: 100%;
    text-align: left;
    color: inherit;
  }
  .qr {
    flex: none;
    width: 96px;
    height: 96px;
    border-radius: 6px;
    background: var(--fill);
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
</style>
