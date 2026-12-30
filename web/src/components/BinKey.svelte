<!-- The trash can after the last photo on the strip: it takes them all off.
     The first tap slides its question out and lights it, the second does it, and
     a tap anywhere else, or Escape, takes the question back. -->
<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';

  let { onremove, onopen = () => {} }: { onremove: () => void; /** It grows: its end may be out of sight. */ onopen?: () => void } = $props();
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

<button bind:this={key} class={['raised', { asks }]} onclick={tap} aria-label={asks ? undefined : 'Remove all'} title={asks ? 'Take every photo off the strip' : 'Remove all'}>
  <Trash2 size={20} strokeWidth={1.75} />
  <span class="text" aria-hidden={!asks}><span>Remove all?</span></span>
</button>

<style>
  button {
    flex: none;
    display: flex;
    align-items: center;
    height: 46px;
    padding: 0 12px;
    color: #ece8e0;
    font-size: 0.92rem;
    white-space: nowrap;
  }

  button > :global(svg) {
    flex: none;
    color: var(--label-red);
    transition: filter 0.2s;
  }

  .asks > :global(svg) {
    filter: drop-shadow(0 0 3px var(--label-red)) drop-shadow(0 0 8px var(--label-red));
  }

  /* Its light words need a dark key, in the light theme too. */
  .asks {
    --key: #3c3836;
    --fill-strong: #4a4542; /* under a mouse */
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
