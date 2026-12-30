<!-- The strip (SPEC 16): what is selected, from any folder, along the foot of
     the grid. A tap on a photo takes it off, the trash can after the last one
     takes them all; the arrow goes to them one by one, where they are culled,
     exported and given keywords. Edit and Layout are the green tab's. -->
<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import X from '@lucide/svelte/icons/x';
  import { tick } from 'svelte';
  import { flip } from 'svelte/animate';
  import { quartOut } from 'svelte/easing';
  import { prefersReducedMotion } from 'svelte/motion';
  import { thumbOf } from '../layouts/api';
  import { layouts } from '../layouts/layouts.svelte';
  import PhotoWell from '../layouts/PhotoWell.svelte';
  import { thumbUrl } from '../lib/api';
  import { strip } from '../lib/strip.svelte';
  import { keyOf } from '../lib/strip';
  import BinKey from './BinKey.svelte';

  let { onview, onleave }: { onview: () => void; /** Put it away. */ onleave: () => void } = $props();

  const TAB = 'M 0 32 C 12.6 32 10.4 0 23 0 L 37 0 C 49.6 0 47.4 32 60 32 Z';

  /** The most drawn: a whole library may be on it. */
  const MOST = 120;
  const drawn = $derived(strip.list.slice(-MOST));
  const n = $derived(strip.list.length);

  // RX-UI: photos come and go as scanRx's do on its strip (DocumentStage). More
  // than a few at once are simply there, or gone.
  const FEW = 12;
  let had = 0;
  const still = () => prefersReducedMotion.current || Math.abs(strip.list.length - had) > FEW;
  /** Before its picture is here it is as wide as most. */
  const widthOf = (node: HTMLElement) => (node.querySelector('img')?.complete ? node.offsetWidth : 69);
  function arrive(node: HTMLElement) {
    const w = widthOf(node);
    return {
      duration: still() ? 0 : 420,
      easing: quartOut,
      css: (t: number, u: number) => `width: ${t * w}px; margin-right: ${-8 * u}px; transform: translateX(${u * 70}px); opacity: ${Math.min(1, t / 0.6)}`,
    };
  }
  function leave(node: HTMLElement) {
    const w = node.offsetWidth;
    return {
      duration: still() ? 0 : 180,
      css: (t: number, u: number) => `width: ${t * w}px; margin-right: ${-8 * u}px; opacity: ${t}; transform: scale(${0.9 + 0.1 * t})`,
    };
  }

  // The last one put on it comes into sight, the trash can after it does not:
  // it is there for who goes to the end. Followed while the row grows.
  let last = $state<HTMLElement>();
  let following = 0;
  function follow(toEnd: boolean) {
    cancelAnimationFrame(following);
    const row = last?.parentElement;
    if (!row || !last) return;
    const until = performance.now() + 700;
    const step = () => {
      if (!last?.isConnected) return;
      const to = Math.min(row.scrollWidth - row.clientWidth, toEnd ? 1e6 : last.offsetLeft - row.clientWidth + 9);
      const by = to - row.scrollLeft;
      if (by > 0) row.scrollLeft += prefersReducedMotion.current ? by : Math.max(1, by * 0.25);
      if (performance.now() < until) following = requestAnimationFrame(step);
    };
    following = requestAnimationFrame(step);
  }
  $effect(() => {
    const more = n > had;
    had = n;
    if (more) void tick().then(() => follow(false));
    return () => cancelAnimationFrame(following);
  });
</script>

<div class="strip">
  {#if !n && !layouts.adding}
    <!-- The add tab's shape and shading (editor's EdgeTab) on its side, small:
         it comes out from behind the strip. -->
    <button class="tab away" onclick={onleave} title="Stop selecting (Escape)" aria-label="Put the strip away">
      <svg viewBox="0 0 60 32" aria-hidden="true">
        <defs>
          <linearGradient id="away-dome" x1="0" x2="0" y1="0" y2="1">
            <stop offset="0" class="up-top" />
            <stop offset="0.5" class="no-light" />
            <stop offset="0.5" class="no-shade" />
            <stop offset="1" class="up-foot" />
          </linearGradient>
          <linearGradient id="away-lit" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2="26">
            <stop offset="0" class="lit-top" />
            <stop offset="1" class="no-light" />
          </linearGradient>
          <clipPath id="away-clip"><path d={TAB} /></clipPath>
        </defs>
        <path class="face" d={TAB} />
        <path fill="url(#away-dome)" d={TAB} />
        <path fill="none" stroke="url(#away-lit)" stroke-width="2" clip-path="url(#away-clip)" d={TAB} />
      </svg>
      <X size={18} strokeWidth={2.5} />
    </button>
  {/if}
  <PhotoWell>
    {#if n > MOST}<span class="hint">{(n - MOST).toLocaleString()} more</span>{/if}
    {#each drawn as e (keyOf(e))}
      {const name = $derived(e.kind === 'photo' ? e.one.name : e.layout.name)}
      <button class="th" onclick={() => strip.take(e)} title="Take {name} off" aria-label="Take {name} off" in:arrive out:leave animate:flip={{ duration: 200, easing: quartOut }}>
        <img src={e.kind === 'photo' ? thumbUrl(e.one, 'g') : thumbOf(e.layout)} alt="" draggable="false" />
        <span class="x"><X size={11} strokeWidth={2.5} /></span>
      </button>
    {/each}
    <i bind:this={last}></i>
    {#if n}<BinKey ready={n > 3} onremove={() => strip.clear()} onopen={() => follow(true)} />{:else}<span class="hint">Tap photos to add to film strip</span>{/if}
    {#snippet end()}
      {#if !layouts.adding}
        <button class="raised go" disabled={!strip.photos.length} onclick={onview} title="Go through them one by one" aria-label="Go through them one by one"><ArrowRight size={24} strokeWidth={1.75} /></button>
      {/if}
    {/snippet}
  </PhotoWell>
</div>

<style>
  .strip {
    position: relative;
    isolation: isolate;
    flex: none;
    color: var(--fg);
    box-shadow: 0 -4px 14px rgb(0 0 0 / 0.25);
  }

  .away {
    --light: var(--green-light);
    --shade: var(--green-shade);
    --curve: var(--scan-curve);
    --lit: var(--scan-lit);
    position: absolute;
    z-index: -1; /* behind the strip's own deck and its lit edge */
    left: 8px;
    bottom: calc(100% - 1.5px);
    display: grid;
    place-items: center;
    width: 60px;
    height: 32px;
    padding: 0;
    color: var(--accent-fg);
    touch-action: manipulation;
  }

  /* A bigger target than it looks. */
  .away::before {
    content: '';
    position: absolute;
    inset: -10px 0 0;
  }

  .away > svg:first-child {
    position: absolute;
    inset: 0;
  }

  .face {
    fill: var(--accent);
  }

  .away > :global(svg:last-child) {
    position: relative;
  }

  /* Photos coming in slide over the trash can. */
  .th {
    z-index: 1;
  }

  .hint {
    flex: none;
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.86rem;
    white-space: nowrap;
    opacity: 0.5;
  }

  .strip :global(.go) {
    color: var(--accent);
  }

  .strip :global(.go:disabled) {
    color: color-mix(in srgb, var(--fg) 45%, transparent);
  }

  .x {
    position: absolute;
    top: -5px;
    right: -5px;
    display: grid;
    place-items: center;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: var(--card);
    color: var(--fg);
  }
</style>
