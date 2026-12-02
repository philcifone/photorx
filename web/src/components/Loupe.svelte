<!-- One photo, full screen, on the neutral stage. Arrow keys or a swipe
     move through the folder; Escape, Space or Enter go back to the grid.

     Phone gestures (option A, Phil, 2026-12-01; D-33): tap the left or
     right quarter to go back or on, double tap the middle to pick, flick
     down to reject, swipe sideways to move. Undo is a key on the cull bar
     and Ctrl+Z (D-32), not a gesture. What the double tap does is a
     setting (D-34); pick by default.

     The header is one translucent bar (Phil, 2026-12-01) holding X, the
     name and Info; X and Info are soft keys standing on it, like the cull
     bar's on their deck. X stays down a moment (CLOSE_MS) before the loupe
     closes, so the press is seen.
     The grid thumbnail shows at once (it is already cached) and the sharper
     preview replaces it when it arrives.

     Feedback for a decision (D-31, Phil, 2026-12-01): the key goes down,
     the mark is stamped softly on the photo, and moving on drifts the
     photo out and the next one in, so a near-identical frame still reads
     as a new photo. Gentle on purpose: seen a thousand times a session.
     Sizes and timings are the --st-* and --sl-* tokens in app.css. -->
<script lang="ts">
  import { ChevronLeft, ChevronRight, Flag, FlagOff, Info, Undo2, X } from '@lucide/svelte';
  import { cubicInOut } from 'svelte/easing';
  import { thumbUrl, type DecisionPatch, type Photo } from '../lib/api';
  import { doubleTapPatch, keyAction, keyFor, stampFor, type DoubleTap, type Stamp } from '../lib/cull';
  import { Presser } from '../lib/press.svelte';
  import CullBar from './CullBar.svelte';
  import ExifPanel from './ExifPanel.svelte';
  import PositionLine from './PositionLine.svelte';

  let {
    photos,
    index,
    onmove,
    onclose,
    ondecide,
    canUndo,
    onundo,
    doubleTap,
  }: {
    photos: Photo[];
    index: number;
    onmove: (index: number) => void;
    onclose: () => void;
    /** Change the current photo's decision, then maybe move on. */
    ondecide: (patch: DecisionPatch, advance: boolean) => void;
    canUndo: boolean;
    /** Undo the last change; returns whether there was one. */
    onundo: () => boolean;
    doubleTap: DoubleTap;
  } = $props();

  // The header's keys (X and Info), pressed like the cull bar's.
  const header = new Presser();
  const CLOSE_MS = 160;
  let closing = false;

  /** Press X, then close once the press has been seen. */
  function close() {
    if (closing) return;
    closing = true;
    header.press('close', CLOSE_MS);
    setTimeout(onclose, still ? 0 : CLOSE_MS);
  }

  const photo = $derived(photos[index]);
  let bar = $state<CullBar>();

  // --- feedback ------------------------------------------------------------

  const still =
    typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  /** A token from app.css as a number: times in ms, lengths as written.
   *  Times are read with their unit, because the build minifies `240ms`
   *  to `.24s` (a plain parseFloat read that as 0.24 ms). */
  function token(name: string, fallback: number): number {
    const raw = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
    const v = parseFloat(raw);
    if (!Number.isFinite(v)) return fallback;
    return raw.endsWith('ms') ? v : raw.endsWith('s') ? v * 1000 : v;
  }

  // The stamp on the photo: which photo, what mark, and a counter so a
  // second press on the same photo restarts it.
  let stamp = $state<{ id: number; n: number; mark: Stamp } | null>(null);
  let stamps = 0;

  /** Pass the change on, then stamp its mark (if it sets one). In that
   *  order: a press during the wait before moving on first finishes the
   *  move (App.svelte), so `photo` is then the photo it was applied to. */
  function decide(patch: DecisionPatch, advance: boolean) {
    ondecide(patch, advance);
    showStamp(stampFor(patch));
  }

  /** Undo, then stamp the undo mark on the photo it went back to. */
  function undo() {
    bar?.press('undo');
    if (onundo()) showStamp({ kind: 'undo' });
  }

  function showStamp(mark: Stamp | null) {
    if (mark && !still) {
      const n = ++stamps;
      stamp = { id: photo.id, n, mark };
      setTimeout(() => {
        if (stamp?.n === n) stamp = null;
      }, token('--st-dur', 825) + 50);
    }
  }

  // Which way the last move went, for the drift: 1 forward, -1 back.
  let dir = $state(1);
  let shownIndex = -1; // none yet
  $effect.pre(() => {
    if (shownIndex >= 0 && index !== shownIndex) dir = index > shownIndex ? 1 : -1;
    shownIndex = index;
  });

  /** The photo drifting a little way out or in, eased both ways. `dx` is
   *  the side it moves toward (out) or comes from (in). */
  function drift(_node: Element, { dx }: { dx: number }) {
    const dist = token('--sl-dist', 4);
    return {
      duration: still ? 0 : token('--sl-dur', 240),
      easing: cubicInOut,
      css: (t: number) => `transform: translateX(${(1 - t) * dx * dist}%); opacity: ${t}`,
    };
  }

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
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyZ') {
      e.preventDefault();
      if (!e.repeat) undo();
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const cull = keyAction(e.code, e.shiftKey, photo);
    if (cull) {
      e.preventDefault();
      if (!e.repeat) {
        bar?.press(keyFor(cull.patch, photo));
        decide(cull.patch, cull.advance);
      }
      return;
    }
    if (e.code === 'KeyI') {
      header.press('info');
      toggleInfo();
    }
    else if (e.key === 'ArrowRight') go(1);
    else if (e.key === 'ArrowLeft') go(-1);
    else if (e.key === 'Escape' || e.key === ' ' || e.key === 'Enter') close();
    else return;
    e.preventDefault();
  }

  // --- touch gestures (D-33) --------------------------------------------
  //
  // One finger on the photo, read when it lifts. Touches that start on a
  // control (the bars, the info panel) are the control's own. A second
  // finger (a pinch) cancels the gesture.
  const SWIPE = 50; // px sideways to move
  const FLICK = 60; // px down to reject
  const FLICK_MS = 500; // a flick is quick; a slow drag down is not one
  const TAP = 10; // px a tap may wander
  const DOUBLE_MS = 300; // the second tap of a double tap, within this
  let touch: { x: number; y: number; t: number } | null = null;
  let fingers = 0;
  let lastTap: { x: number; y: number; t: number } | null = null;

  function down(e: PointerEvent) {
    if (e.pointerType === 'mouse') return;
    fingers++;
    const onControl = (e.target as Element).closest('button, a, header, .cull, .info');
    touch = fingers === 1 && !onControl ? { x: e.clientX, y: e.clientY, t: performance.now() } : null;
  }

  function up(e: PointerEvent) {
    if (e.pointerType === 'mouse') return;
    fingers = Math.max(0, fingers - 1);
    if (!touch) return;
    const dx = e.clientX - touch.x;
    const dy = e.clientY - touch.y;
    const dt = performance.now() - touch.t;
    touch = null;
    if (Math.abs(dx) > SWIPE && Math.abs(dx) > Math.abs(dy) * 1.5) {
      go(dx < 0 ? 1 : -1);
    } else if (dy > FLICK && dy > Math.abs(dx) * 1.5 && dt < FLICK_MS) {
      decide({ flag: photo.flag === -1 ? 0 : -1 }, false);
    } else if (Math.abs(dx) < TAP && Math.abs(dy) < TAP) {
      tap(e.clientX, e.clientY);
    }
  }

  function cancel() {
    fingers = Math.max(0, fingers - 1);
    touch = null;
  }

  /** The side quarters move at once; only the middle waits for a second
   *  tap, so moving through photos never lags. */
  function tap(x: number, y: number) {
    const w = innerWidth;
    const now = performance.now();
    if (x < w / 4) {
      lastTap = null;
      go(-1);
    } else if (x > (w * 3) / 4) {
      lastTap = null;
      go(1);
    } else if (lastTap && now - lastTap.t < DOUBLE_MS && Math.hypot(x - lastTap.x, y - lastTap.y) < 40) {
      lastTap = null;
      const { patch, key } = doubleTapPatch(doubleTap, photo);
      bar?.press(key);
      decide(patch, false);
    } else {
      lastTap = { x, y, t: now };
    }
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
  onpointercancel={cancel}
>
  {#key photo.id}
    <!-- While it drifts out, this block keeps showing its own photo (and
         stamp): Svelte stops updating a block on its way out. -->
    <div class="slide" in:drift={{ dx: dir }} out:drift={{ dx: -dir }}>
      <img class="photo" src={thumbUrl(photo.id, 'g')} alt="" aria-hidden="true" />
      <img
        class="photo sharp"
        class:shown={sharp}
        src={thumbUrl(photo.id, 'p')}
        alt={photo.name}
        onload={() => (sharp = true)}
      />
      {#if stamp && stamp.id === photo.id}
        {#key stamp.n}
          <div class="stamp-area" aria-hidden="true">
            <div class="stamp">
              {#if stamp.mark.kind === 'pick'}
                <Flag size={48} strokeWidth={1.75} fill="currentColor" />
              {:else if stamp.mark.kind === 'reject'}
                <FlagOff size={48} strokeWidth={1.75} />
              {:else if stamp.mark.kind === 'undo'}
                <Undo2 size={48} strokeWidth={1.75} />
              {:else if stamp.mark.kind === 'stars'}
                <span class="stars">{'★'.repeat(stamp.mark.n)}</span>
              {:else}
                <span class="disc" style:--c={`var(--label-${stamp.mark.color})`}></span>
              {/if}
            </div>
          </div>
        {/key}
      {/if}
    </div>
  {/key}

  <header>
    <button
      class="key"
      class:pressing={header.pressing === 'close'}
      aria-label="Back to the grid (Escape)"
      title="Back to the grid (Escape)"
      {...header.key('close', close)}
    >
      <X size={21} strokeWidth={1.75} />
    </button>
    <div class="title">
      <div class="line">
        <span class="name">{photo.name}</span>
        <span class="pos">{index + 1} / {photos.length}</span>
      </div>
      {#if photo.folder}
        <!-- In "All photos below" (D-39): where this one is from. -->
        <span class="from">{photo.folder}</span>
      {/if}
    </div>
    <button
      class="key"
      class:on={info}
      class:pressing={header.pressing === 'info'}
      aria-pressed={info}
      aria-label="Photo info (I)"
      title="Photo info (I)"
      {...header.key('info', toggleInfo)}
    >
      <Info size={21} strokeWidth={1.75} />
    </button>
    <PositionLine at={photos.length > 1 ? index / (photos.length - 1) : null} under />
  </header>

  {#if info}
    <div class="info">
      <ExifPanel id={photo.id} />
    </div>
  {/if}

  <div class="cull">
    <CullBar bind:this={bar} decision={photo} ondecide={(p) => decide(p, false)} {canUndo} onundo={undo} />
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
  .slide {
    position: absolute;
    inset: 0;
  }
  /* The photo, and the box the stamp centers in: the same padding, so the
     stamp lands on the middle of the photo itself. */
  .photo,
  .stamp-area {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    /* Room for the header above and the cull bar below. */
    padding: calc(max(6px, env(safe-area-inset-top)) + 52px) 8px calc(84px + env(safe-area-inset-bottom));
  }
  .photo {
    object-fit: contain;
  }
  .stamp-area {
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  /* The stamp (Phil's spec, 2026-12-01): a shadow with a feathered edge
     rather than a hard circle; the mark fainter and slightly softened;
     colors muted toward gray; a tiny ease in and out, no bounce. */
  .stamp {
    display: grid;
    place-items: center;
    width: var(--st-size);
    height: var(--st-size);
    border-radius: 50%;
    color: #fff;
    background: radial-gradient(closest-side, rgb(0 0 0 / var(--st-shade)) 55%, rgb(0 0 0 / 0) 100%);
    animation: stamp var(--st-dur) ease-in-out forwards;
  }
  .stamp > :global(*) {
    opacity: var(--st-icon);
    filter: blur(0.35px) drop-shadow(0 0 5px rgb(0 0 0 / 0.25));
  }
  .stars {
    display: block;
    line-height: 1;
    font-size: calc(var(--st-size) * 0.24);
    letter-spacing: 1px;
    color: color-mix(in oklab, var(--label-yellow) var(--st-sat), #8f8f8f);
  }
  .disc {
    display: block;
    width: 38%;
    height: 38%;
    border-radius: 50%;
    background: color-mix(in oklab, var(--c) var(--st-sat), #8f8f8f);
    box-shadow: 0 0 0 2px rgb(255 255 255 / 0.5);
  }
  @keyframes stamp {
    0% {
      opacity: 0;
      transform: scale(1.04);
    }
    22% {
      opacity: 1;
      transform: scale(1);
    }
    70% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: scale(1);
    }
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
    padding: max(6px, env(safe-area-inset-top)) 10px 6px;
    color: var(--fg);
    /* The family's translucent bar: the cards' color, frosted. */
    border-bottom: 1px solid var(--line);
    background: color-mix(in srgb, var(--card) 78%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
  }
  @supports not (backdrop-filter: blur(1px)) {
    header {
      background: var(--card);
    }
  }
  header .key {
    width: 38px;
    height: 38px;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.2;
  }
  .line {
    display: flex;
    gap: 10px;
    align-items: baseline;
    min-width: 0;
  }
  .from {
    opacity: 0.65;
    font-size: 0.75rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
  /* Info, when open, stays half down in the accent tint (the key shows
     its state). */
  header .key.on {
    color: var(--key-pick);
  }
  .info {
    position: absolute;
    top: calc(max(6px, env(safe-area-inset-top)) + 54px);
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
    .photo,
    .stamp-area {
      padding-bottom: calc(124px + env(safe-area-inset-bottom));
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
