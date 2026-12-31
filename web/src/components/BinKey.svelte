<!-- The trash can at a strip's end: it takes every photo off, or with `n` those marked. In
     the grid's it lies in the well after the last one and goes by with them. The first tap slides its
     question out and lights it, the second does it; left alone for a few
     seconds, or with a tap anywhere else or Escape, it takes the question back. -->
<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { fade } from 'svelte/transition';

  let { n, onremove }: { /** So many are marked, and only those go. */ n?: number; onremove: () => void } = $props();
  const all = $derived(n === undefined ? 'Remove all' : `Remove ${n}`);

  /** How long the question stands. */
  const ASKS_MS = 3500;
  let asks = $state(false);
  let key: HTMLElement;

  function tap() {
    if (asks) return onremove();
    asks = true;
    // It is the row's last: the words come into sight as they slide out.
    const row = key.parentElement!;
    const until = performance.now() + 400;
    const follow = () => {
      row.scrollLeft = row.scrollWidth;
      if (asks && performance.now() < until) requestAnimationFrame(follow);
    };
    requestAnimationFrame(follow);
  }
  $effect(() => {
    if (!asks) return;
    const timer = setTimeout(() => (asks = false), ASKS_MS);
    return () => clearTimeout(timer);
  });
  function elsewhere(e: PointerEvent) {
    if (asks && !key.contains(e.target as Node)) asks = false;
  }
  function escape(e: KeyboardEvent) {
    if (!asks || e.key !== 'Escape') return;
    e.stopPropagation(); // not also out of select mode
    asks = false;
  }
</script>

<svelte:window onpointerdowncapture={elsewhere} onkeydowncapture={escape} />

<button bind:this={key} class={{ asks }} in:fade={{ duration: 200 }} onclick={tap} aria-label={asks ? undefined : all} title={asks ? (n === undefined ? 'Take every photo off the strip' : 'Take those marked off the strip') : all}>
  <Trash2 size={20} strokeWidth={1.75} />
  <span class="text" aria-hidden={!asks}><span>{all}?</span></span>
</button>

<style>
  button {
    flex: none;
    display: flex;
    align-items: center;
    align-self: stretch;
    padding: 0 8px;
    color: var(--key-ink);
    font-size: 0.92rem;
    white-space: nowrap;
  }

  /* It lies in the well itself, on a layout's page too, whose keys have a face. */
  button,
  button:hover:not(:disabled) {
    background: none;
  }

  button > :global(svg) {
    flex: none;
    color: color-mix(in srgb, var(--label-red) 85%, #000);
    opacity: 0.85;
    transition:
      color 0.2s,
      opacity 0.2s,
      filter 0.2s;
  }

  .asks {
    color: var(--fg);
  }

  .asks > :global(svg) {
    color: var(--label-red);
    opacity: 1;
    filter: drop-shadow(0 0 3px var(--label-red)) drop-shadow(0 0 8px var(--label-red));
  }

  /* As wide as its words once asked: a grid's row can grow from nothing. */
  .text {
    display: grid;
    grid-template-columns: 0fr;
    opacity: 0;
    transition:
      grid-template-columns 0.26s cubic-bezier(0.25, 1, 0.5, 1),
      opacity 0.2s;
  }

  .text > span {
    min-width: 0;
    overflow: hidden;
  }

  .asks .text {
    grid-template-columns: 1fr;
    opacity: 1;
  }

  .asks .text > span {
    padding-left: 9px;
  }

  @media (prefers-reduced-motion: reduce) {
    .text,
    button > :global(svg) {
      transition: none;
    }
  }
</style>
