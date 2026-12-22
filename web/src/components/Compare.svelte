<!-- Compare, "winner stays" (option A, Phil, 2026-12-02; D-46): the photo
     kept so far on the left, the next one on the right. Choose the one to
     keep (the arrow toward it, or its Keep key) and the next photo comes in
     on the right; keeping the right one moves it to the left first. Made
     for choosing within a burst, and opened from the photo view with C on
     any photo and the one after it.

     Both panes zoom and pan together (Z, a pinch, a drag), so the same
     spot of two frames can be judged for focus side by side. The cull keys
     (and the cull bar) act on the chosen pane, which wears a ring; tap a
     pane or press Tab to choose the other. On a phone held upright the
     panes stack, top and bottom. -->
<script lang="ts">
  import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Flag, FlagOff, Star, X } from '@lucide/svelte';
  import type { DecisionPatch, Photo } from '../lib/api';
  import { keyAction, keyFor } from '../lib/cull';
  import { FITTED, type Focus } from '../lib/zoom';
  import CullBar from './CullBar.svelte';
  import ZoomPane from './ZoomPane.svelte';

  let {
    photos,
    start,
    onclose,
    ondecide,
    canUndo,
    onundo,
  }: {
    photos: Photo[];
    /** The photo that starts on the left; the next starts on the right. */
    start: number;
    /** Back where compare was opened from, with the photo kept last. */
    onclose: (kept: Photo) => void;
    ondecide: (photo: Photo, patch: DecisionPatch) => void;
    canUndo: boolean;
    onundo: () => boolean;
  } = $props();

  // svelte-ignore state_referenced_locally
  let left = $state(start);
  // svelte-ignore state_referenced_locally
  let right = $state<number | null>(start + 1 < photos.length ? start + 1 : null);
  /** Which pane the cull keys act on. */
  let side = $state<'left' | 'right'>('right');
  let focus = $state<Focus>(FITTED);
  let actualLeft = $state<number | null>(null);
  let actualRight = $state<number | null>(null);
  let paneLeft = $state<ZoomPane>();
  let paneRight = $state<ZoomPane>();
  let bar = $state<CullBar>();

  // Upright screens stack the panes; the keys say top and bottom then.
  let upright = $state(false);
  $effect(() => {
    const m = matchMedia('(max-aspect-ratio: 1/1)');
    upright = m.matches;
    const on = () => (upright = m.matches);
    m.addEventListener('change', on);
    return () => m.removeEventListener('change', on);
  });

  const chosenIndex = $derived(side === 'left' || right === null ? left : right);
  const chosen = $derived(photos[chosenIndex]);
  const zoomed = $derived(focus.scale > 1);
  const actual = $derived(side === 'left' ? actualLeft : actualRight);
  const percent = $derived(zoomed && actual ? Math.round((focus.scale / actual) * 100) : null);

  /** The next photo for the right, after both shown; null at the end. */
  function after(i: number): number | null {
    return i + 1 < photos.length ? i + 1 : null;
  }

  function keepLeft() {
    if (right === null) return;
    right = after(right);
    side = 'right';
  }

  function keepRight() {
    if (right === null) return;
    left = right;
    right = after(right);
    side = 'right';
  }

  // Z on the chosen pane; if its full size is still loading, again once
  // it is (both panes follow the one zoomed).
  let pendingZ = $state(false);
  function toggleZoom() {
    const p = side === 'left' || right === null ? paneLeft : paneRight;
    if (!p) return;
    pendingZ = !p.toggle(p.mouse());
  }
  $effect(() => {
    if (pendingZ && actual) {
      pendingZ = false;
      toggleZoom();
    }
  });

  function decide(patch: DecisionPatch) {
    ondecide(chosen, patch);
  }

  function undo() {
    bar?.press('undo');
    onundo();
  }

  function onkeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyZ') {
      e.preventDefault();
      if (!e.repeat) undo();
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const cull = keyAction(e.code, e.shiftKey, chosen);
    if (cull) {
      e.preventDefault();
      if (!e.repeat) {
        bar?.press(keyFor(cull.patch, chosen));
        decide(cull.patch);
      }
      return;
    }
    if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') keepLeft();
    else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') keepRight();
    else if (e.key === 'Tab') side = side === 'left' && right !== null ? 'right' : 'left';
    else if (e.code === 'KeyZ') {
      if (!e.repeat) toggleZoom();
    } else if (e.key === 'Escape' && (zoomed || pendingZ)) {
      focus = FITTED;
      pendingZ = false;
    } else if (e.key === 'Escape' || e.code === 'KeyC') onclose(photos[left]);
    else return;
    e.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

{#snippet caption(p: Photo, kept: boolean)}
  <div class="caption glass">
    <span class="who">{kept ? 'Kept' : 'Next'}</span>
    <span class="name">{p.name}</span>
    {#if p.flag === 1}
      <Flag size={13} strokeWidth={2} fill="currentColor" />
    {:else if p.flag === -1}
      <span class="reject"><FlagOff size={13} strokeWidth={2} /></span>
    {/if}
    {#if p.rating > 0}
      <span class="stars"><Star size={12} strokeWidth={2} fill="currentColor" />{p.rating}</span>
    {/if}
  </div>
{/snippet}

<div class="compare" role="dialog" aria-modal="true" aria-label="Compare" tabindex="-1">
  <header>
    <button class="icon-btn flat" aria-label="Back to the photo (Escape)" title="Back to the photo (Escape)" onclick={() => onclose(photos[left])}>
      <X size={21} strokeWidth={1.75} />
    </button>
    <div class="title">
      <span>Compare</span>
      <span class="pos">{(right ?? left) + 1} / {photos.length}</span>
    </div>
  </header>

  <div class="panes" class:upright>
    <div class="slot">
      <ZoomPane
        bind:this={paneLeft}
        photo={photos[left]}
        bind:focus
        bind:actual={actualLeft}
        chosen={side === 'left' || right === null}
        ontap={() => (side = 'left')}
      />
      {@render caption(photos[left], true)}
    </div>
    <div class="slot">
      {#if right !== null}
        <ZoomPane
          bind:this={paneRight}
          photo={photos[right]}
          bind:focus
          bind:actual={actualRight}
          chosen={side === 'right'}
          ontap={() => (side = 'right')}
        />
        {@render caption(photos[right], false)}
      {:else}
        <div class="end">
          <p>That was the last one.</p>
          <p class="dim">{photos[left].name} is the keeper.</p>
          <button class="button primary" onclick={() => onclose(photos[left])}>Back to it</button>
        </div>
      {/if}
    </div>
  </div>

  {#if zoomed || pendingZ}
    <button class="zoom-chip glass" title="Back to fitted (Z)" onclick={() => ((focus = FITTED), (pendingZ = false))}>
      {#if percent}{percent}%{:else}Loading{/if}
    </button>
  {/if}

  <div class="bottom">
    <button
      class="key keep"
      disabled={right === null}
      aria-label={upright ? 'Keep the top one (Up)' : 'Keep the left one (Left)'}
      title={upright ? 'Keep the top one (Up)' : 'Keep the left one (Left)'}
      onclick={keepLeft}
    >
      {#if upright}<ChevronUp size={20} strokeWidth={1.75} />{:else}<ChevronLeft size={20} strokeWidth={1.75} />{/if}
      <span>Keep</span>
    </button>
    <CullBar bind:this={bar} decision={chosen} ondecide={decide} {canUndo} onundo={undo} />
    <button
      class="key keep"
      disabled={right === null}
      aria-label={upright ? 'Keep the bottom one (Down)' : 'Keep the right one (Right)'}
      title={upright ? 'Keep the bottom one (Down)' : 'Keep the right one (Right)'}
      onclick={keepRight}
    >
      <span>Keep</span>
      {#if upright}<ChevronDown size={20} strokeWidth={1.75} />{:else}<ChevronRight size={20} strokeWidth={1.75} />{/if}
    </button>
  </div>
</div>

<style>
  .compare {
    position: fixed;
    inset: 0;
    z-index: 11;
    display: flex;
    flex-direction: column;
    background: var(--stage);
    outline: none;
    user-select: none;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: max(6px, env(safe-area-inset-top)) 10px 6px;
    color: var(--fg);
    border-bottom: 1px solid var(--line);
    box-shadow: var(--cast);
    background: color-mix(in srgb, var(--card) 78%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
  }
  header .icon-btn {
    min-width: 40px;
    min-height: 40px;
  }
  .title {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  .pos {
    opacity: 0.65;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  .panes {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    padding: 6px;
  }
  .panes.upright {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr 1fr;
  }
  .slot {
    position: relative;
    min-width: 0;
    min-height: 0;
    display: grid;
  }
  .caption {
    position: absolute;
    left: 8px;
    bottom: 8px;
    max-width: calc(100% - 16px);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 9px;
    border-radius: 999px;
    font-size: 0.78rem;
    pointer-events: none;
    z-index: 2;
  }
  .who {
    opacity: 0.7;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .reject {
    color: var(--label-red);
    display: inline-flex;
  }
  .stars {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    color: var(--label-yellow);
  }
  .glass {
    color: #eee;
    background: var(--glass);
    backdrop-filter: blur(12px);
  }
  .end {
    --under: var(--stage);
    display: grid;
    place-content: center;
    gap: 8px;
    text-align: center;
    color: var(--stage-fg);
  }
  .end p {
    margin: 0;
  }
  .dim {
    opacity: 0.7;
  }
  .zoom-chip {
    position: absolute;
    top: calc(max(6px, env(safe-area-inset-top)) + 60px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 3;
    padding: 4px 12px;
    border: 0;
    border-radius: 999px;
    font: inherit;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }
  .bottom {
    --under: var(--stage);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 4px 8px max(10px, env(safe-area-inset-bottom));
  }
  /* Wider than the shared square key: it carries a word. */
  .keep {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    width: auto;
    min-width: 96px;
    height: 44px;
    padding: 0 14px;
    font: inherit;
  }
  /* Narrow screens: the cull bar wraps; the Keep keys go on a row of
     their own above it, one at each end. */
  @media (max-width: 760px) {
    .bottom {
      flex-wrap: wrap;
    }
    .bottom > :global(.bar) {
      order: 3;
      flex-basis: 100%;
    }
    .keep {
      flex: 1;
      justify-content: center;
    }
  }
</style>
