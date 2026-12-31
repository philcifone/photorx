<!-- The Canvas card at the top of a panel: its keys (`.tool`) in a well, and beside
     its name how far the stage is zoomed in. The edit page's (PhotoTools) and a
     layout's (layouts/PageTools). `wide` is alone on its row: the name on the left, the
     keys on the right, as the list's heading under it. -->
<script lang="ts">
  import EaselMark from 'rx-ui/EaselMark.svelte';
  import type { Snippet } from 'svelte';

  let { wide = false, far = null, children }: { wide?: boolean; /** In percent; null while it all shows. */ far?: number | null; children: Snippet } = $props();
</script>

{#snippet heading()}
  <h3 class={wide ? 'serif' : 'section-label'}>Canvas{#if far !== null}<span class="far">&nbsp;· {far}%</span>{/if}</h3>
{/snippet}

<div class="col">
{#if !wide}{@render heading()}{/if}
<section class:wide aria-label="Canvas">
  {#if wide}
    <span class="mark"><EaselMark size={20} strokeWidth={1.75} /></span>
    {@render heading()}
    <span class="title-line"></span>
  {/if}
  <div class="line">{@render children()}</div>
</section>
</div>

<style>
  /* Beside the Raw toolbox the keys stand on the panel itself. Alone on the row
     they have a card, the Steps card's twin (rx-ui's ListBar). */
  .wide {
    --under: var(--card);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 10px 10px 14px;
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
  }

  .wide .line > :global(.tool) {
    flex: none;
    width: 40px;
  }

  .mark {
    flex: none;
    display: grid;
    color: var(--accent);
  }

  /* The keys in a well of their own, as the photos of the strip are. */
  .line {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px;
    border-radius: 9px;
    background: color-mix(in srgb, #000 calc(var(--well-floor) * 60%), var(--under, var(--bg)));
    box-shadow: var(--well);
  }

  .line > :global(.tool) {
    display: grid;
    place-items: center;
    flex: 1;
    min-width: 0;
    min-height: 38px;
    padding: 0;
  }

  /* The heading never widens what it is over: it may run past it. */
  h3 {
    white-space: nowrap;
  }

  .section-label {
    width: 0;
    font-size: 0.9rem; /* and Raw toolbox's beside it (RawCard) */
  }

  /* Alone, it is a title, as the Steps card's under it. */
  .wide h3 {
    margin: 0;
    font-size: 1.25rem;
    font-weight: 400;
  }

  .wide .far {
    font-family: var(--font);
    font-size: 0.85rem;
  }

  .far {
    color: var(--accent);
    font-variant-numeric: tabular-nums;
  }
</style>
