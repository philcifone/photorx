<!-- The desktop bar's key for the Libraries menu. -->
<script lang="ts">
  import { Library } from '@lucide/svelte';
  import LibraryMenu from './LibraryMenu.svelte';
  import { libraries } from '../lib/libraries.svelte';

  let open = $state(false);
  let box: HTMLElement;

  /** A press anywhere else closes it. */
  function elsewhere(e: PointerEvent) {
    if (open && !box.contains(e.target as Node)) open = false;
  }
  function key(e: KeyboardEvent) {
    if (!open || e.key !== 'Escape') return;
    e.stopPropagation();
    open = false;
  }
</script>

<svelte:window onpointerdowncapture={elsewhere} onkeydowncapture={key} />

<div class="box" bind:this={box}>
  <button
    class="icon-btn flat"
    aria-label="Libraries"
    title="Libraries"
    aria-expanded={open}
    onclick={() => {
      open = !open;
      if (open) libraries.load();
    }}
  >
    <Library size={20} strokeWidth={1.75} />
  </button>
  {#if open}<div class="pop"><LibraryMenu onpick={() => (open = false)} /></div>{/if}
</div>

<style>
  .box {
    position: relative;
    display: flex;
  }
  /* Under its key, over the page. */
  .pop {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 5;
    width: max-content;
    min-width: 180px;
    max-width: 320px;
    max-height: 70dvh;
    overflow-y: auto;
    padding: 4px 0;
    border: var(--hairline);
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: 0 10px 34px rgb(0 0 0 / 0.35);
  }
</style>
