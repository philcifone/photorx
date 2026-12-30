<!-- The trash can after the last photo on the strip: it takes them all off. A
     faint icon lying in the well, red once there are enough to be worth it
     (`ready`). The first tap slides its question out and lights it, the second does it, and
     a tap anywhere else, or Escape, takes the question back. -->
<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';

  let { ready, onremove, onopen = () => {} }: { ready: boolean; onremove: () => void; /** It grows: its end may be out of sight. */ onopen?: () => void } = $props();
  let asks = $state(false);
  let key: HTMLElement;

  function tap() {
    if (asks) return onremove();
    asks = true;
    onopen();
  }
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

<button bind:this={key} class={{ asks, ready }} onclick={tap} aria-label={asks ? undefined : 'Remove all'} title={asks ? 'Take every photo off the strip' : 'Remove all'}>
  <Trash2 size={20} strokeWidth={1.75} />
  <span class="text" aria-hidden={!asks}><span>Remove all?</span></span>
</button>

<style>
  button {
    flex: none;
    display: flex;
    align-items: center;
    height: 46px;
    padding: 0 10px;
    color: var(--key-ink);
    font-size: 0.92rem;
    white-space: nowrap;
  }

  button > :global(svg) {
    flex: none;
    opacity: 0.4;
    transition:
      color 0.2s,
      opacity 0.2s,
      filter 0.2s;
  }

  .ready > :global(svg) {
    color: color-mix(in srgb, var(--label-red) 85%, #000);
    opacity: 0.85;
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
