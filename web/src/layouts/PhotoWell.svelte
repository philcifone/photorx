<!-- A dark well of photos in a row, with a lit key at its end: the photos picked
     for a layout, and a layout's own strip. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children, end, start }: { children: Snippet; end: Snippet; start?: Snippet } = $props();
</script>

<div class="deck bar">
  {@render start?.()}
  <div class="well"><div class="row">{@render children()}</div></div>
  {@render end()}
</div>

<style>
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
  }

  .well {
    flex: 1;
    min-width: 0;
    border-radius: 8px;
    background: color-mix(in srgb, #000 calc(var(--well-floor, 0.3) * 100%), var(--deck));
    box-shadow: var(--well);
  }

  :global([data-theme='light']) .well {
    background: #b9b6ab;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 64px;
    padding: 9px;
    overflow-x: auto;
    scrollbar-width: none;
    touch-action: pan-x;
  }

  .bar :global(.go) {
    flex: none;
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    padding: 0;
  }

  .row :global(.th) {
    position: relative;
    flex: none;
    height: 46px;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: none;
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.45);
    user-select: none;
    -webkit-user-select: none;
  }

  .row :global(.th img) {
    display: block;
    height: 100%;
    width: auto;
    min-width: 30px;
    max-width: 92px;
    object-fit: cover;
    border-radius: inherit;
    -webkit-touch-callout: none;
  }
</style>
