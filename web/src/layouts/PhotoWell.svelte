<!-- RX-UI: a dark well of photos in a row, with a green key at its end, in the
     well too, as scanRx's PDF strip has (DocumentStage): the strip, under the
     grid and under the photos one by one, and a layout's own photos. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let { children, end }: { children: Snippet; end: Snippet } = $props();
</script>

<div class="deck bar">
  <div class="well">
    <div class="row">{@render children()}</div>
    {@render end()}
  </div>
</div>

<style>
  .bar {
    flex: none;
    padding: 8px 12px;
  }

  .well {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px 0 5px;
    border-radius: 12px;
    /* One opaque color: what is pinned in it hides what goes by under it. */
    --under: color-mix(in srgb, #000 calc(var(--well-floor, 0.3) * 100%), var(--deck));
    background: var(--under);
    position: relative;
    isolation: isolate;
  }

  :global([data-theme='light']) .well {
    --under: #b9b6ab;
  }

  /* Its shade and light lie over what is in it, so nothing pinned there cuts
     into them. */
  .well::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 2;
    border-radius: inherit;
    box-shadow: var(--well);
    pointer-events: none;
  }

  .row {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 68px;
    margin: 2px 0; /* clear of the well's own shade and light */
    padding: 6px;
    overflow-x: auto;
    scrollbar-width: none;
    touch-action: pan-x;
  }

  .bar :global(.go) {
    flex: none;
    width: 46px;
    height: 42px;
    padding: 0;
    /* Its face and its side together in the middle. */
    margin: 0 var(--key-dx) var(--key-dy) 0;
  }

  .bar :global(.go:disabled) {
    opacity: 0.45;
  }

  .row :global(.th) {
    position: relative;
    flex: none;
    height: 56px;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: none;
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.45);
    user-select: none;
    -webkit-user-select: none;
  }

  /* The photo itself, where the X beside it is a key of its own (StripX). */
  .row :global(.th > .face) {
    display: block;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: inherit;
    background: none;
  }

  /* What takes a photo off, the same in every strip. */
  .row :global(.x) {
    position: absolute;
    z-index: 1;
    top: -5px;
    left: -5px;
    display: grid;
    place-items: center;
    width: 17px;
    height: 17px;
    min-width: 0;
    min-height: 0;
    padding: 0;
    border-radius: 50%;
    background: var(--card);
    color: var(--fg);
  }

  /* A bigger target than it looks. */
  .row :global(button.x)::before {
    content: '';
    position: absolute;
    inset: -8px;
  }

  .row :global(.th img) {
    display: block;
    height: 100%;
    width: auto;
    min-width: 34px;
    max-width: 100px;
    object-fit: cover;
    border-radius: inherit;
    -webkit-touch-callout: none;
  }
</style>
