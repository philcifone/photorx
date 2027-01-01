<!-- Keys (`.tool`) side by side in a well: a panel's Canvas (CanvasKeys), which they
     fill, and a photo's card on a layout (LayoutList), where they are `square` and the
     well is as wide as they are. -->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { square = false, children }: { square?: boolean; children: Snippet } = $props();
</script>

<div class={['keywell', { square }]}>{@render children()}</div>

<style>
  .keywell {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px;
    border-radius: 9px;
    background: color-mix(in srgb, #000 calc(var(--well-floor) * 60%), var(--under, var(--bg)));
    box-shadow: var(--well);
  }

  .keywell > :global(.tool) {
    display: grid;
    place-items: center;
    flex: 1;
    min-width: 0;
    min-height: 38px;
    padding: 0;
  }

  .square {
    width: fit-content;
  }

  .square > :global(.tool) {
    flex: none;
    width: 40px;
  }
</style>
