<!-- Adding a library (docs/briefs/shared-index.md; its options page: 1 A,
     2 C, 3 C, 4 C, 5 C): one page to choose the folder, leave folders out
     before the first scan, and make some libraries of their own. It fills
     the screen: from Settings, and by itself while photoRx has no library
     (then it cannot be closed), or cannot find the one it had. -->
<script lang="ts">
  import { BookImage, ChevronRight, FileClock, Folder, FolderOpen, FolderX } from '@lucide/svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import BottomCard from './BottomCard.svelte';
  import FolderPicker from './FolderPicker.svelte';
  import SwitchKey from 'rx-ui/SwitchKey.svelte';
  import {
    backWith,
    getSettings,
    keptMarks,
    type Away,
    listMarks,
    lookAtFolder,
    movedLibrary,
    restoreMarks,
    uploadMarks,
    type LibraryLook,
    type LookDir,
    type MarksFile,
    type SettingsView,
  } from '../lib/api';
  import { libraries } from '../lib/libraries.svelte';
  import { covered, said, toggleExcluded, toggleLibrary, type Choices } from '../lib/adding';

  /** Stars and edits are on their way back into the open library. */
  let { onrestoring }: { onrestoring: () => void } = $props();

  let dialog: HTMLDialogElement;
  let picker = $state<FolderPicker>();
  let fileInput = $state<HTMLInputElement>();
  let card = $state<BottomCard>();
  let known = $state<SettingsView['library'] | null>(null);
  /** The folder as the folder browser gave it, and what is in it. */
  let folder = $state('');
  let look = $state<LibraryLook | null>(null);
  /** The folders in the folders that were opened, by path. */
  let levels = $state(new Map<string, LookDir[]>());
  let open = $state(new Set<string>());
  let choices = $state.raw<Choices>({ excluded: new Set(), libraries: new Set() });
  /** A marks file to put back, and whether to. */
  let marks = $state<MarksFile | null>(null);
  let restore = $state(true);
  /** The files forgotten libraries left, and whether these and the removed
   *  libraries are listed. */
  let files = $state<MarksFile[]>([]);
  let listing = $state(false);
  let busy = $state('');
  let error = $state('');

  /** A library is open, and its drive is not there (LibraryNotice). */
  let away = $state(false);
  let finding = false;
  /** How many photos have stars or edits, by a check made just now; nothing
   *  is said of them without one. */
  let kept = $state<number | null>(null);

  const must = $derived(known !== null && known.state !== 'open' && !away);
  const gone = $derived(known?.state === 'gone' ? known : null);
  /** Its folders can be chosen from: not when another library's index has it. */
  const choosing = $derived(look !== null && look.inside === null);

  // A late drive, or a library added on another device: photoRx opens it by
  // itself, and so does the page.
  const LOOK_AGAIN_MS = 3000;
  $effect(() => {
    if (!must) return;
    const t = setInterval(() => {
      getSettings()
        .then((v) => v.library.state === 'open' && location.replace(location.pathname))
        .catch(() => {}); // starting again
    }, LOOK_AGAIN_MS);
    return () => clearInterval(t);
  });

  /** Open the page; `file`: with these marks to put back, at the folder they
   *  are of if it is there. */
  export function show(library: SettingsView['library'], file: MarksFile | null = null): void {
    known = library;
    away = false;
    folder = '';
    look = null;
    marks = file;
    restore = true;
    busy = error = '';
    listing = false;
    card?.hide();
    // Now, not at the press: a browser opens its file window only right at one.
    listMarks()
      .then((m) => (files = m))
      .catch(() => (files = []));
    if (!dialog.open) dialog.showModal();
    if (file) void take(file.library, true);
  }

  /** Say where the open library's folder is now: at once the folder browser,
   *  and this page under it for how that goes. */
  export async function lookFor(a: Away): Promise<void> {
    const { library } = await getSettings();
    show({ ...library, state: 'gone', path: a.path, name: a.name, rel: null });
    away = finding = true;
    kept = null;
    keptMarks().then((n) => (kept = n), () => {});
    await find();
    finding = false;
    if (!error) dialog.close();
  }

  /** Its drive is there again: nothing to look for. */
  export function driveBack(): void {
    if (away && !finding && !busy) dialog.close();
  }

  async function choose() {
    const at = look ? folder : (known?.rel ?? null);
    const f = await picker?.pick('Your photography folder', at, look?.path ?? known?.path);
    if (f != null) await take(f);
  }

  async function take(path: string, quietly = false) {
    error = '';
    try {
      const l = await lookAtFolder(path);
      if (l.known) {
        if (quietly) marks = null;
        return void card?.say('This folder is already in your library.');
      }
      folder = path;
      look = l;
      levels = new Map([['', l.dirs]]);
      open = new Set();
      if (!marks || (marks.library !== l.path && l.marks.length)) marks = l.marks[0] ?? null;
      start();
    } catch (e) {
      if (!quietly) error = message(e);
    }
  }

  /** The choices to begin with: what was left out before. */
  function start() {
    const m = restore ? marks : null;
    choices = {
      excluded: new Set([...(look?.excluded ?? []), ...(m?.excluded ?? [])]),
      libraries: new Set(m && look?.marks.some((x) => x.name === m.name) ? m.libraries : []),
    };
  }

  async function twist(d: LookDir) {
    const next = new Set(open);
    if (next.delete(d.path)) return void (open = next);
    if (!levels.has(d.path)) {
      try {
        const { dirs } = await lookAtFolder(folder, d.path);
        levels = new Map(levels).set(d.path, dirs);
      } catch (e) {
        return void (error = message(e));
      }
    }
    open = new Set(open).add(d.path);
  }

  async function run(what: string, act: () => Promise<unknown>) {
    error = '';
    busy = what;
    try {
      await act();
    } catch (e) {
      error = message(e);
    }
    busy = '';
  }

  const add = () =>
    run(`Adding ${look?.name}...`, () =>
      libraries.open(
        choosing
          ? {
              path: folder,
              excluded: [...choices.excluded],
              inside: [...choices.libraries],
              restore: restore ? marks?.name : null,
            }
          : { path: folder, restore: restore ? marks?.name : null },
      ).then((other) => {
        if (!other) dialog.close(); // the one in use
      }),
    );

  const openKnown = (path: string, name: string) =>
    run(`Opening ${name}...`, () => libraries.open({ known: path }));

  /** The library's folder was moved: say where to. */
  async function find() {
    if (!gone) return;
    const f = await picker?.pick(`Where is ${gone.name} now?`, null);
    if (f == null) return;
    await run('Looking...', async () => {
      await movedLibrary(gone.path, f);
      const was = gone.path;
      await backWith((l) => l.state === 'open' && l.path !== was && !l.path.startsWith(`${was}/`));
    });
  }

  async function upload(e: Event & { currentTarget: HTMLInputElement }) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    await run('Reading the file...', async () => putBack(await uploadMarks(file)));
  }

  /** What to restore from: a list, or at once a file if there is nothing to
   *  put in one. */
  function offer() {
    if (known?.removed.length || files.length) listing = true;
    else fileInput?.click();
  }

  /** What a forgotten library left goes into the open library if it is of it
   *  or of a folder in it; else its own library is added again with it. */
  async function putBack(m: MarksFile) {
    const here = known?.state === 'open' ? known.path : null;
    if (here !== null && (m.library === here || m.library.startsWith(`${here}/`))) {
      await restoreMarks(m.name);
      onrestoring();
      return dialog.close();
    }
    marks = m;
    restore = true;
    await take(m.library, true);
  }

  const message = (e: unknown) => (e instanceof Error ? e.message : String(e));
  const count = (n: number, one: string) => `${n.toLocaleString()} ${one}${n === 1 ? '' : 's'}`;

  const TIPS = [
    ['Start at the top', 'Add the one folder that holds all your photos.'],
    ['Exclude the clutter', 'Old exports, thumbnails, app files.'],
    ['Split it up', 'Press Library to make a folder its own library too.'],
  ];
  // The middle of each numeral's ink from its left edge and up from the line
  // it stands on, in ems (measured): Young Serif's 3 hangs below the line, so
  // centering their boxes leaves it low.
  const INK = [
    [0.195, 0.289],
    [0.281, 0.266],
    [0.258, 0.172],
  ];
  const SIZE = 17;
</script>

{#snippet rows(dirs: LookDir[], depth: number)}
  {#each dirs as d (d.path)}
    {@const out = choices.excluded.has(d.path)}
    {@const under = covered(choices, d.path)}
    {@const lib = d.library || choices.libraries.has(d.path)}
    {@const Icon = out || under ? FolderX : lib ? BookImage : Folder}
    <li class="row" class:out={out || under} style:--depth={depth}>
      <span class="what">
        <button
          class="twist"
          class:none={!d.more}
          aria-expanded={open.has(d.path)}
          aria-label={`The folders in ${d.name}`}
          onclick={() => twist(d)}><ChevronRight size={18} strokeWidth={1.75} /></button
        >
        <span class="icon"><Icon size={20} strokeWidth={1.75} /></span>
        <span class="name">
          <span class="its">{d.name}</span>
          {#if out}<span class="dim small">Excluded</span>
          {:else if under}<span class="dim small">Excluded with its folder</span>
          {:else if d.library}<span class="dim small">Already a library</span>
          {:else if d.holds}<span class="dim small">Holds a library</span>
          {:else if lib}<span class="dim small">A library too</span>{/if}
        </span>
      </span>
      {#if !under}
        <span class="keys">
          {#if !out}
            <button
              class="hk"
              class:on={lib}
              aria-pressed={lib}
              aria-label={`${d.name}: a library too`}
              disabled={d.library}
              onclick={() => (choices = toggleLibrary(choices, d.path))}><i class="led"></i>Library</button
            >
          {/if}
          {#if !d.library && !d.holds}
            <button
              class="button exclude"
              aria-label={`${out ? 'Include' : 'Exclude'} ${d.name}`}
              onclick={() => (choices = toggleExcluded(choices, d.path))}>{out ? 'Include' : 'Exclude'}</button
            >
          {/if}
        </span>
      {/if}
    </li>
    {#if open.has(d.path)}{@render rows(levels.get(d.path) ?? [], depth + 1)}{/if}
  {/each}
{/snippet}

<dialog
  bind:this={dialog}
  class="page"
  aria-labelledby="add-title"
  oncancel={(e) => {
    if (must || busy) e.preventDefault();
  }}
>
  <div class="window-head lip">
    {#if must}<span></span>{:else}
      <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel" disabled={!!busy}
        ><XMark /></button
      >
    {/if}
    <h2 id="add-title">{gone && !look ? 'Folder not found' : 'Add a library'}</h2>
    <span></span>
  </div>

  <div class="body scroll-well">
    <div class="column">
      {#if gone && !look}
        <section class="card gone">
          <span><b>{gone.name}</b> is not where it was.</span>
          <span class="dim small mono">{gone.path}</span>
          <p>
            {#if away && kept}
              Just checked: photoRx still has your stars and edits, on {kept.toLocaleString()}
              {kept === 1 ? 'photo' : 'photos'}.
            {/if}
            If it is on an external drive, ensure your disk is plugged in and mounted:
            photoRx opens it as soon as it is there. If you moved it, say where it is now.
          </p>
          <div class="keys">
            <button class="button" onclick={choose} disabled={!!busy}>Add another</button>
            <button class="button primary" onclick={find} disabled={!!busy}>Find it</button>
          </div>
        </section>
      {:else}
        <ol class="tips">
          {#each TIPS as [title, text], i (title)}
            <li class="card">
              <svg class="num" viewBox="0 0 32 32" aria-hidden="true">
                <circle cx="16" cy="16" r="15.25" />
                <text x={16 - INK[i][0] * SIZE} y={16 + INK[i][1] * SIZE} font-size={SIZE}>{i + 1}</text>
              </svg>
              <span class="tip"><b>{title}</b><span class="dim small">{text}</span></span>
            </li>
          {/each}
        </ol>

        <h3 class="section-label">Folder</h3>
        <section class="card">
          <div class="chosen">
            <span class="icon"><FolderOpen size={20} strokeWidth={1.75} /></span>
            <span class="name">
              {#if look}
                <span class="its">{look.name}</span><span class="dim small mono">{look.path}</span>
              {:else}
                <span class="dim">None chosen yet</span>
              {/if}
            </span>
            <button class="button" class:primary={!look} onclick={choose} disabled={!!busy}
              >{look ? 'Change' : 'Choose'}</button
            >
          </div>
        </section>

        {#if look && marks}
          <section class="card">
            <label class="chosen">
              <span class="name">
                <span>Bring back its stars and edits</span>
                <span class="dim small"
                  >{count(marks.photos, 'photo')}, {count(marks.edits, 'edit')}{marks.layouts ? `, ${count(marks.layouts, 'layout')}` : ''}, saved {marks.written.slice(0, 10)}</span
                >
              </span>
              <SwitchKey on={restore} label="Bring back its stars and edits" onclick={() => ((restore = !restore), start())} />
            </label>
          </section>
        {/if}

        {#if look?.inside}
          <p class="say">
            This folder is inside {look.inside}, so it opens at once, with the same stars and edits.
          </p>
        {:else if look && levels.get('')?.length}
          <h3 class="section-label">What's in it</h3>
          <ul class="listcard">{@render rows(levels.get('') ?? [], 0)}</ul>
        {/if}
        {#if look}
          <p class="dim small say">photoRx only reads your photos. None is moved, copied or changed.</p>
        {/if}

        {#if !look && known?.others.some((l) => !l.missing)}
          <h3 class="section-label">Libraries you have</h3>
          <section class="card">
            {#each known.others.filter((l) => !l.missing) as l (l.path)}
              <div class="chosen">
                <span class="icon"><BookImage size={20} strokeWidth={1.75} /></span>
                <span class="name"><span class="its">{l.name}</span><span class="dim small mono">{l.path}</span></span>
                <button class="button" onclick={() => openKnown(l.path, l.name)} disabled={!!busy}>Open</button>
              </div>
            {/each}
          </section>
        {/if}
        {#if !look && !marks && listing}
          <h3 class="section-label">Removed libraries</h3>
          <section class="card">
            {#each known?.removed ?? [] as l (l.path)}
              <div class="chosen">
                <span class="icon"><BookImage size={20} strokeWidth={1.75} /></span>
                <span class="name"
                  ><span class="its">{l.name}</span><span class="dim small mono">{l.path}</span>
                  {#if l.missing}<span class="dim small">Folder not found</span>{/if}</span
                >
                {#if !l.missing}
                  <button class="button" onclick={() => openKnown(l.path, l.name)} disabled={!!busy}>Restore</button>
                {/if}
              </div>
            {/each}
            {#each files as m (m.name)}
              <div class="chosen">
                <span class="icon"><FileClock size={20} strokeWidth={1.75} /></span>
                <span class="name"
                  ><span class="its">{m.library.split('/').pop()}</span><span class="dim small"
                    >{count(m.photos, 'photo')}, {count(m.edits, 'edit')}{m.layouts ? `, ${count(m.layouts, 'layout')}` : ''}, saved {m.written.slice(0, 10)}</span
                  ></span
                >
                <button class="button" onclick={() => run('Restoring...', () => putBack(m))} disabled={!!busy}
                  >Restore</button
                >
              </div>
            {/each}
            <div class="chosen">
              <span class="name">From a saved file</span>
              <button class="button" onclick={() => fileInput?.click()} disabled={!!busy}>Choose</button>
            </div>
          </section>
        {:else if !look && !marks}
          <p class="dim small say">
            To restore a previously removed library
            <button class="link" onclick={offer} disabled={!!busy}>Click Here</button>
          </p>
        {:else if !look && marks}
          <p class="small say">Read {count(marks.photos, 'photo')}. Choose the folder they are in.</p>
        {/if}
      {/if}
    </div>
  </div>

  <div class="foot">
    <div class="column">
      {#if error}<p class="error small" role="alert">{error}</p>{/if}
      {#if busy || look}
        <div class="last">
          <span class="dim small" role="status">{busy || (choosing ? said(choices) : '')}</span>
          {#if look}
            <button class="button primary" onclick={add} disabled={!!busy}
              >{choosing ? 'Add and index' : 'Add'}</button
            >
          {/if}
        </div>
      {/if}
    </div>
  </div>
  <input bind:this={fileInput} type="file" accept=".json,application/json" onchange={upload} hidden />
  <BottomCard bind:this={card} />
</dialog>
<FolderPicker bind:this={picker} />

<style>
  .page[open] {
    display: flex;
    flex-direction: column;
    width: 100vw;
    max-width: none;
    height: 100dvh;
    max-height: none;
    margin: 0;
    border-radius: 0;
    background: var(--bg);
  }
  .window-head {
    flex: none;
    border-top: env(safe-area-inset-top) solid transparent; /* below the phone's clock */
  }
  .window-head > span {
    min-width: 44px;
    min-height: 44px;
  }
  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: var(--pad);
  }
  .column {
    width: 100%;
    max-width: 660px;
    margin-inline: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .section-label {
    margin: 10px 4px 0;
  }
  p {
    margin: 0;
    line-height: 1.45;
  }
  .card {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
  }
  .tips {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  .tips .card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 11px 14px;
  }
  .num {
    flex: none;
    width: 32px;
    height: 32px;
    fill: var(--accent);
    font-family: var(--font-head);
  }
  .num circle {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.5;
  }
  .tip {
    display: flex;
    flex-direction: column;
    line-height: 1.35;
  }
  .tip b,
  .gone b {
    font-weight: 600;
  }
  @media (min-width: 640px) {
    .tips {
      grid-template-columns: repeat(3, 1fr);
    }
    .tips .card {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
      padding: 14px;
    }
  }
  .chosen {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 58px;
    padding: 8px 14px;
  }
  .chosen + .chosen {
    border-top: var(--hairline);
  }
  .icon {
    flex: none;
    display: grid;
    color: var(--accent);
  }
  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }
  .its {
    overflow-wrap: anywhere;
  }
  .button {
    flex: none;
  }
  .small {
    font-size: 0.8rem;
  }
  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  .say {
    margin: 0 4px;
  }
  .gone {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 14px;
  }
  .gone .keys {
    justify-content: flex-end;
    margin-top: 6px;
  }

  /* A folder: on a narrow screen its keys go under its name when the two
     do not fit side by side. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    column-gap: 8px;
    min-height: 56px;
    padding: 5px 10px 7px calc(4px + var(--depth) * 20px);
    box-shadow: var(--groove);
  }
  .what {
    flex: 1 1 140px;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .keys {
    flex: none;
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .twist {
    flex: none;
    width: 32px;
    height: 44px;
    display: grid;
    place-items: center;
    color: var(--fg-dim);
  }
  .twist :global(svg) {
    transition: transform 0.15s ease-out;
  }
  .twist[aria-expanded='true'] :global(svg) {
    transform: rotate(90deg);
  }
  .twist.none {
    visibility: hidden;
  }
  .hk,
  .exclude {
    height: 40px;
    min-height: 0;
    padding-inline: 0;
  }
  /* RX-UI: the hardware key, a copy of scanRx's (its app.css), here for the
     accent's light only. A square cap with an LED bar (<i class="led">) above
     its label: a setting that is on glows. Kept to this page: the editor's
     switches are .hk too, with an LED of their own in the middle. */
  .hk {
    width: 58px;
    padding-top: 8px;
    color: var(--key-ink);
    font-size: 0.78rem;
    font-weight: 600;
    user-select: none;
  }
  .led {
    position: absolute;
    top: 5px;
    left: 50%;
    width: 12px;
    height: 3px;
    margin-left: -6px;
    border-radius: 2px;
    background: rgb(0 0 0 / 0.22);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }
  .hk.on .led {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }
  .exclude {
    width: 84px;
  }
  .row.out {
    background: var(--fill);
  }
  .row.out .icon,
  .row.out .its {
    opacity: 0.5;
  }
  .row.out .icon {
    color: var(--fg-dim);
  }
  .row.out .its {
    text-decoration: line-through;
  }
  .link {
    color: var(--accent);
    font-weight: 600;
    padding: 6px 2px;
  }
  .foot:has(p, .last) {
    flex: none;
    padding: 10px var(--pad) calc(12px + env(safe-area-inset-bottom));
    background: var(--card);
    border-top: var(--hairline);
  }
  .last {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .error {
    color: var(--danger);
  }
  @media (prefers-reduced-motion: reduce) {
    .twist :global(svg) {
      transition: none;
    }
  }
</style>
