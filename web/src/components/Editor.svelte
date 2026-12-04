<!-- Edit mode (SPEC section 15; layout option A, Phil, 2026-12-04):
     glitchRx's editor in photoRx's clothes. The photo on the neutral gray
     stage, its steps in a column beside it, the tools in a rail at the
     right edge, and a strip of the folder's photos under the photo. On a
     phone: the photo above, the tools in a row, the steps below.

     An edit is a list of steps, replayed on the original every time: the
     library's file is never written (SPEC section 2). While a setting
     moves, the server renders the unsaved steps on the photo's preview
     (`POST .../render`, a few tens of milliseconds); when it settles, the
     change is recorded for undo and saved a moment later.

     Keys: Escape back to the photos; Left and Right, the previous and next
     photo; Ctrl+Z and Ctrl+Shift+Z, undo and redo; hold \ (or press and
     hold the photo) to see the original. -->
<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte';
  import { getEdit, renderEdit, saveEdit, thumbUrl, type Photo, type StepData, type ToolInfo } from '../lib/api';
  import { History, moved, newStep, withParam, without } from '../lib/steps';
  import { GROUPS, toolIcon } from '../lib/toolicons';
  import StepCard from './StepCard.svelte';

  let {
    photos,
    index,
    tools,
    onmove,
    onclose,
    onsaved,
  }: {
    photos: Photo[];
    index: number;
    tools: ToolInfo[];
    /** Go to another photo of the list, staying in edit mode. */
    onmove: (i: number) => void;
    onclose: () => void;
    /** An edit was saved (or removed: null), for the grid's thumbnail. */
    onsaved: (id: number, edited: number | null) => void;
  } = $props();

  const photo = $derived(photos[index]);
  const toolOf = (id: string) => tools.find((t) => t.id === id) ?? null;

  /** The steps being edited, and which photo they belong to (null while
   *  loading: nothing is saved or rendered then). */
  let steps = $state<StepData[]>([]);
  let loadedFor = $state<number | null>(null);
  let history = new History();
  let canUndo = $state(false);
  let canRedo = $state(false);
  let error = $state<string | null>(null);

  // --- loading ---------------------------------------------------------------

  $effect(() => {
    const id = photo.id;
    load(id);
    return () => {
      // Leaving this photo (or edit mode): save what is waiting, now.
      flushSave();
      dropPreview();
      dropOriginal();
    };
  });

  async function load(id: number) {
    loadedFor = null;
    steps = [];
    history = new History();
    syncHistory();
    error = null;
    try {
      const e = await getEdit(id);
      if (photo.id !== id) return; // moved on meanwhile
      steps = e.steps;
      loadedFor = id;
    } catch (e) {
      error = String(e);
    }
  }

  // --- the live preview ----------------------------------------------------
  //
  // Until something changes, the stage shows the saved edit's preview (the
  // server's thumbnail). Each change asks for a render; while one is on its
  // way, further changes only mark it stale, and one more render follows
  // with the latest steps. So a slider dragged fast never queues up dozens.

  let preview = $state<string | null>(null);
  let rendering = false;
  let stale = false;

  function dropPreview() {
    if (preview) URL.revokeObjectURL(preview);
    preview = null;
  }

  async function requestRender() {
    if (loadedFor === null) return;
    if (rendering) {
      stale = true;
      return;
    }
    rendering = true;
    const id = loadedFor;
    try {
      const blob = await renderEdit(id, $state.snapshot(steps));
      if (loadedFor === id) {
        dropPreview();
        preview = URL.createObjectURL(blob);
        error = null;
      }
    } catch (e) {
      if (loadedFor === id) error = String(e);
    } finally {
      rendering = false;
      if (stale) {
        stale = false;
        requestRender();
      }
    }
  }

  // --- the original, held ---------------------------------------------------

  let original = $state<string | null>(null);
  let holding = $state(false);

  function dropOriginal() {
    if (original) URL.revokeObjectURL(original);
    original = null;
    holding = false;
  }

  async function hold(on: boolean) {
    holding = on;
    if (on && !original && loadedFor !== null) {
      const id = loadedFor;
      // No steps: the photo as it is.
      const blob = await renderEdit(id, []);
      if (loadedFor === id) original = URL.createObjectURL(blob);
    }
  }

  const shownSrc = $derived(
    holding && original ? original : (preview ?? thumbUrl(photo, 'p')),
  );

  // --- saving ----------------------------------------------------------------

  const SAVE_MS = 600;
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let pending: { id: number; steps: StepData[] } | null = null;
  let status = $state<'saved' | 'saving' | ''>('');

  function scheduleSave() {
    if (loadedFor === null) return;
    pending = { id: loadedFor, steps: $state.snapshot(steps) };
    status = 'saving';
    clearTimeout(saveTimer);
    saveTimer = setTimeout(flushSave, SAVE_MS);
  }

  async function flushSave() {
    clearTimeout(saveTimer);
    const p = pending;
    pending = null;
    if (!p) return;
    try {
      const saved = await saveEdit(p.id, p.steps);
      onsaved(p.id, saved.updated_at);
      if (loadedFor === p.id && !pending) status = 'saved';
    } catch (e) {
      error = `Not saved: ${e}`;
      status = '';
    }
  }

  // --- changes ---------------------------------------------------------------

  function syncHistory() {
    canUndo = history.canUndo;
    canRedo = history.canRedo;
  }

  /** The steps before a drag started, recorded when it ends. */
  let dragFrom: StepData[] | null = null;

  /** Replace the steps: preview always; record and save when settled. */
  function apply(next: StepData[], settled: boolean) {
    if (loadedFor === null) return;
    if (settled) {
      const before = dragFrom ?? $state.snapshot(steps);
      dragFrom = null;
      // A change that changes nothing (a reset of a setting already at
      // its default, a second "change" for one drag) is not an undo step.
      if (JSON.stringify(before) === JSON.stringify(next)) {
        steps = next;
        return;
      }
      history.record(before);
      syncHistory();
    } else if (!dragFrom) {
      dragFrom = $state.snapshot(steps);
    }
    steps = next;
    requestRender();
    if (settled) scheduleSave();
  }

  function add(tool: ToolInfo) {
    apply([...steps, newStep(tool)], true);
    // Bring the new card into view.
    queueMicrotask(() => list?.lastElementChild?.scrollIntoView({ behavior: 'smooth', block: 'nearest' }));
  }

  function undo() {
    const s = history.undo($state.snapshot(steps));
    if (!s) return;
    steps = s;
    syncHistory();
    requestRender();
    scheduleSave();
  }

  function redo() {
    const s = history.redo($state.snapshot(steps));
    if (!s) return;
    steps = s;
    syncHistory();
    requestRender();
    scheduleSave();
  }

  // --- keys ------------------------------------------------------------------

  function onkey(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    const inField = !!t?.closest('input, textarea, select');
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyZ') {
      e.preventDefault();
      if (e.shiftKey) redo();
      else undo();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.code === 'KeyY') {
      e.preventDefault();
      redo();
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      onclose();
    } else if (e.key === '\\' && !e.repeat) {
      e.preventDefault();
      hold(true);
    } else if (!inField && e.key === 'ArrowLeft' && index > 0) {
      e.preventDefault();
      onmove(index - 1);
    } else if (!inField && e.key === 'ArrowRight' && index < photos.length - 1) {
      e.preventDefault();
      onmove(index + 1);
    }
  }

  function onkeyup(e: KeyboardEvent) {
    if (e.key === '\\') hold(false);
  }

  // --- the strip ---------------------------------------------------------------

  /** The photos around this one: enough to scroll through, not a folder of
   *  thousands at once. */
  const STRIP = 40;
  const stripFrom = $derived(Math.max(0, index - STRIP));
  const strip = $derived(photos.slice(stripFrom, index + STRIP + 1));
  let stripEl = $state<HTMLElement>();
  let list = $state<HTMLElement>();

  $effect(() => {
    void index;
    stripEl?.querySelector('.current')?.scrollIntoView({ block: 'nearest', inline: 'center' });
  });
</script>

<svelte:window onkeydown={onkey} {onkeyup} />

<section class="editor" aria-label="Edit {photo.name}">
  <div
    class="stage"
    role="img"
    aria-label={holding ? 'The original' : 'The edited photo'}
    onpointerdown={(e) => {
      if (e.button === 0) hold(true);
    }}
    onpointerup={() => hold(false)}
    onpointerleave={() => hold(false)}
    onpointercancel={() => hold(false)}
    oncontextmenu={(e) => e.preventDefault()}
  >
    {#key photo.id}
      <img src={shownSrc} alt={photo.name} draggable="false" />
    {/key}
    {#if holding}<span class="chip">Original</span>{/if}
    <button
      class="icon-btn glass side left"
      aria-label="Previous photo"
      disabled={index === 0}
      onpointerdown={(e) => e.stopPropagation()}
      onclick={() => onmove(index - 1)}
    >
      <ChevronLeft size={24} strokeWidth={1.75} />
    </button>
    <button
      class="icon-btn glass side right"
      aria-label="Next photo"
      disabled={index === photos.length - 1}
      onpointerdown={(e) => e.stopPropagation()}
      onclick={() => onmove(index + 1)}
    >
      <ChevronRight size={24} strokeWidth={1.75} />
    </button>
  </div>

  <div class="strip" bind:this={stripEl} aria-label="Photos">
    {#each strip as p, k (p.id)}
      {@const i = stripFrom + k}
      <button
        class="thumb"
        class:current={i === index}
        aria-label={p.name}
        aria-current={i === index}
        onclick={() => onmove(i)}
      >
        <img src={thumbUrl(p, 'g')} alt="" loading="lazy" draggable="false" />
      </button>
    {/each}
  </div>

  <aside class="steps" aria-label="Steps">
    <header>
      <h2>Steps</h2>
      <span class="status" class:error={!!error} title={error ?? ''}>
        {error ? 'Something went wrong' : status === 'saving' ? 'Saving' : status === 'saved' ? 'Saved' : ''}
      </span>
    </header>
    <p class="name" title={photo.name}>{photo.name}</p>
    {#if loadedFor !== null && steps.length === 0}
      <p class="empty">No steps yet. Add one from the tools.</p>
    {/if}
    <div class="list" bind:this={list}>
      {#each steps as step, i (i)}
        <StepCard
          {step}
          tool={step.locked ? null : toolOf(step.effect)}
          first={i === 0}
          last={i === steps.length - 1}
          oninput={(name, v) => apply(withParam(steps, i, name, v), false)}
          onchange={(name, v) => apply(withParam(steps, i, name, v), true)}
          onmove={(by) => apply(moved(steps, i, by), true)}
          onremove={() => apply(without(steps, i), true)}
        />
      {/each}
    </div>
    {#if error}<p class="error-text">{error}</p>{/if}
    <footer>
      <button class="key wide" disabled={!canUndo} onclick={undo} title="Undo (Ctrl+Z)">Undo</button>
      <button class="key wide" disabled={!canRedo} onclick={redo} title="Redo (Ctrl+Shift+Z)">Redo</button>
    </footer>
  </aside>

  <nav class="rail" aria-label="Tools">
    {#each GROUPS as g (g.name)}
      <div class="group" role="group" aria-label={g.name}>
        <span class="gname">{g.name}</span>
        {#each g.tools.map(toolOf).filter((t) => t !== null) as tool (tool.id)}
          {@const Icon = toolIcon(tool.id)}
          <button
            class="tool"
            disabled={loadedFor === null}
            onclick={() => add(tool)}
            title="{tool.name}: {tool.summary}"
            aria-label="Add {tool.name}"
          >
            <Icon size={22} strokeWidth={1.75} />
            <span class="tname">{tool.name}</span>
          </button>
        {/each}
      </div>
    {/each}
  </nav>
</section>

<style>
  /* Under the top bar, whose green tab and back arrow serve edit mode. */
  .editor {
    position: fixed;
    inset: calc(var(--bar-h) + env(safe-area-inset-top)) 0 0 0;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 340px 76px;
    grid-template-rows: minmax(0, 1fr) 84px;
    grid-template-areas:
      'stage steps rail'
      'strip steps rail';
    background: var(--bg);
  }

  /* The neutral gray behind the photo, as in the grid and photo view. */
  .stage {
    grid-area: stage;
    position: relative;
    display: grid;
    place-items: center;
    background: var(--stage);
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    touch-action: manipulation;
  }
  .stage img {
    max-width: calc(100% - 32px);
    max-height: calc(100% - 32px);
    object-fit: contain;
    pointer-events: none;
  }
  .chip {
    position: absolute;
    top: 12px;
    left: 50%;
    translate: -50% 0;
    padding: 4px 12px;
    border-radius: 999px;
    background: rgb(0 0 0 / 0.55);
    color: #fff;
    font-size: 0.85rem;
  }
  .side {
    position: absolute;
    top: 50%;
    translate: 0 -50%;
  }
  .side.left {
    left: 8px;
  }
  .side.right {
    right: 8px;
  }

  .strip {
    grid-area: strip;
    display: flex;
    gap: 6px;
    padding: 8px 10px;
    overflow-x: auto;
    background: var(--stage);
    border-top: 1px solid color-mix(in srgb, var(--stage-fg) 12%, transparent);
    scrollbar-width: thin;
  }
  .thumb {
    flex: none;
    height: 100%;
    aspect-ratio: 1;
    padding: 0;
    border-radius: 6px;
    overflow: hidden;
    opacity: 0.7;
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .thumb.current {
    opacity: 1;
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .steps {
    grid-area: steps;
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-left: var(--hairline);
    background: var(--bg);
  }
  .steps header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 14px 14px 0;
  }
  h2 {
    margin: 0;
    font-family: var(--font-head);
    font-weight: 400;
    font-size: 1.25rem;
  }
  .status {
    font-size: 0.8rem;
    color: var(--fg-dim);
  }
  .status.error,
  .error-text {
    color: var(--label-red);
  }
  .name {
    margin: 2px 14px 8px;
    font-size: 0.85rem;
    color: var(--fg-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .empty {
    margin: 8px 14px;
    color: var(--fg-dim);
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0 12px 12px;
  }
  .error-text {
    margin: 0 14px 8px;
    font-size: 0.85rem;
  }
  footer {
    display: flex;
    gap: 8px;
    padding: 10px 12px calc(10px + env(safe-area-inset-bottom));
    border-top: var(--hairline);
  }
  .key.wide {
    flex: 1;
    width: auto;
    height: 36px;
    font-size: 0.9rem;
  }

  /* The tool rail, at the window's right edge, as glitchRx's. */
  .rail {
    grid-area: rail;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 12px 6px;
    overflow-y: auto;
    border-left: var(--hairline);
    background: var(--card);
  }
  .group {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
  }
  .gname {
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--fg-dim);
    text-align: center;
  }
  .tool {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 8px 2px;
    border-radius: var(--radius);
    color: var(--accent);
  }
  .tool:hover:not(:disabled) {
    background: var(--fill);
  }
  .tool:disabled {
    opacity: 0.4;
  }
  .tname {
    font-size: 0.68rem;
    line-height: 1.15;
    color: var(--fg);
    text-align: center;
  }

  /* Phones: the photo above, the tools in a row, the steps below. The
     strip gives way to the arrows on the photo. */
  @media (max-width: 760px) {
    .editor {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 46fr) auto minmax(0, 54fr);
      grid-template-areas:
        'stage'
        'rail'
        'steps';
    }
    .strip {
      display: none;
    }
    .rail {
      flex-direction: row;
      gap: 12px;
      padding: 6px 8px;
      border-left: none;
      border-bottom: var(--hairline);
      overflow-x: auto;
      overflow-y: hidden;
    }
    .group {
      flex-direction: row;
      align-items: center;
    }
    .gname {
      writing-mode: vertical-rl;
      rotate: 180deg;
    }
    .tool {
      min-width: 64px;
    }
    .steps {
      border-left: none;
    }
    .stage img {
      max-width: calc(100% - 8px);
      max-height: calc(100% - 8px);
    }
  }
  @media (hover: hover) and (pointer: fine) and (min-width: 761px) {
    .side {
      opacity: 0;
      transition: opacity 0.15s;
    }
    .stage:hover .side {
      opacity: 1;
    }
  }
</style>
