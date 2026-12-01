<!-- One photo, full screen, on the neutral stage. Arrow keys or a swipe
     move through the folder; Escape, Space or Enter go back to the grid.
     The grid thumbnail shows at once (it is already cached) and the sharper
     preview replaces it when it arrives. -->
<script lang="ts">
  import { ChevronLeft, ChevronRight, Info, X } from '@lucide/svelte';
  import { thumbUrl, type DecisionPatch, type Photo } from '../lib/api';
  import { keyAction } from '../lib/cull';
  import CullBar from './CullBar.svelte';
  import ExifPanel from './ExifPanel.svelte';

  let {
    photos,
    index,
    onmove,
    onclose,
    ondecide,
  }: {
    photos: Photo[];
    index: number;
    onmove: (index: number) => void;
    onclose: () => void;
    /** Change the current photo's decision, then maybe move on. */
    ondecide: (patch: DecisionPatch, advance: boolean) => void;
  } = $props();

  const photo = $derived(photos[index]);

  // The info panel stays open or closed across photos and visits, per
  // device. Storage can be unavailable (private mode); then it just
  // starts closed.
  const INFO_KEY = 'photorx.info';
  let info = $state(readInfo());
  function readInfo(): boolean {
    try {
      return localStorage.getItem(INFO_KEY) === '1';
    } catch {
      return false;
    }
  }
  function toggleInfo() {
    info = !info;
    try {
      localStorage.setItem(INFO_KEY, info ? '1' : '0');
    } catch {
      /* not remembered; fine */
    }
  }
  let sharp = $state(false); // the preview tier has loaded

  // Reset on every photo change, and warm the neighbors' previews so
  // moving through a folder feels instant.
  $effect(() => {
    void photo.id;
    sharp = false;
    for (const n of [index + 1, index - 1]) {
      if (photos[n]) new Image().src = thumbUrl(photos[n].id, 'p');
    }
  });

  function go(delta: number) {
    const next = index + delta;
    if (next >= 0 && next < photos.length) onmove(next);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const cull = keyAction(e.code, e.shiftKey, photo);
    if (cull) {
      e.preventDefault();
      if (!e.repeat) ondecide(cull.patch, cull.advance);
      return;
    }
    if (e.code === 'KeyI') toggleInfo();
    else if (e.key === 'ArrowRight') go(1);
    else if (e.key === 'ArrowLeft') go(-1);
    else if (e.key === 'Escape' || e.key === ' ' || e.key === 'Enter') onclose();
    else return;
    e.preventDefault();
  }

  // Horizontal swipe: a press that ends 50+ px to one side, mostly sideways.
  let start: { x: number; y: number } | null = null;
  function down(e: PointerEvent) {
    if (e.pointerType !== 'mouse') start = { x: e.clientX, y: e.clientY };
  }
  function up(e: PointerEvent) {
    if (!start) return;
    const dx = e.clientX - start.x;
    const dy = e.clientY - start.y;
    start = null;
    if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(dy) * 1.5) go(dx < 0 ? 1 : -1);
  }
</script>

<svelte:window {onkeydown} />

<div
  class="loupe"
  role="dialog"
  aria-modal="true"
  aria-label={photo.name}
  tabindex="-1"
  onpointerdown={down}
  onpointerup={up}
  onpointercancel={() => (start = null)}
>
  {#key photo.id}
    <img class="photo" src={thumbUrl(photo.id, 'g')} alt="" aria-hidden="true" />
    <img
      class="photo sharp"
      class:shown={sharp}
      src={thumbUrl(photo.id, 'p')}
      alt={photo.name}
      onload={() => (sharp = true)}
    />
  {/key}

  <header>
    <button class="icon-btn glass" aria-label="Back to the grid" onclick={onclose}>
      <X size={22} strokeWidth={1.75} />
    </button>
    <div class="title">
      <span class="name">{photo.name}</span>
      <span class="pos">{index + 1} / {photos.length}</span>
    </div>
    <button
      class="icon-btn glass info-btn"
      class:on={info}
      aria-pressed={info}
      aria-label="Photo info (I)"
      title="Photo info (I)"
      onclick={toggleInfo}
    >
      <Info size={22} strokeWidth={1.75} />
    </button>
  </header>

  {#if info}
    <div class="info">
      <ExifPanel id={photo.id} />
    </div>
  {/if}

  <div class="cull">
    <CullBar decision={photo} ondecide={(p) => ondecide(p, false)} />
  </div>

  <button class="icon-btn glass side left" aria-label="Previous" disabled={index === 0} onclick={() => go(-1)}>
    <ChevronLeft size={26} strokeWidth={1.75} />
  </button>
  <button
    class="icon-btn glass side right"
    aria-label="Next"
    disabled={index === photos.length - 1}
    onclick={() => go(1)}
  >
    <ChevronRight size={26} strokeWidth={1.75} />
  </button>
</div>

<style>
  .loupe {
    position: fixed;
    inset: 0;
    z-index: 10;
    background: var(--stage);
    touch-action: pinch-zoom;
    user-select: none;
    outline: none;
  }
  .photo {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    /* Room for the header above and the cull bar below. */
    padding: max(56px, env(safe-area-inset-top)) 8px calc(72px + env(safe-area-inset-bottom));
  }
  .sharp {
    opacity: 0;
  }
  .sharp.shown {
    opacity: 1;
  }
  header {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: max(6px, env(safe-area-inset-top)) 8px 6px;
    color: var(--stage-fg);
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pos {
    opacity: 0.65;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  /* Lit when the panel is open: the button shows the state it changes. */
  .info-btn.on {
    color: var(--accent-fg);
    background: var(--accent);
  }
  .info {
    position: absolute;
    top: calc(max(6px, env(safe-area-inset-top)) + 52px);
    right: 8px;
    left: 8px;
    bottom: calc(72px + env(safe-area-inset-bottom));
    display: flex;
    justify-content: flex-end;
    align-items: flex-start;
    pointer-events: none;
  }
  .info > :global(*) {
    pointer-events: auto;
  }
  @media (max-width: 560px) {
    .info {
      bottom: calc(118px + env(safe-area-inset-bottom));
    }
  }
  .glass {
    color: #eee;
    background: var(--glass);
    backdrop-filter: blur(12px);
  }
  .cull {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: max(10px, env(safe-area-inset-bottom));
    display: flex;
    justify-content: center;
  }
  /* Narrow screens: the bar wraps to two rows, so leave it more room. */
  @media (max-width: 560px) {
    .photo {
      padding-bottom: calc(118px + env(safe-area-inset-bottom));
    }
  }
  .side {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
  }
  .left {
    left: 8px;
  }
  .right {
    right: 8px;
  }
  /* Phones swipe instead; the arrows would cover the photo. */
  @media (hover: none) {
    .side {
      display: none;
    }
  }
</style>
