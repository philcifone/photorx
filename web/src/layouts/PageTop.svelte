<!-- The top row of a layout's panel, as the edit page's on a raw: Page, whose key opens
     the page's settings (PageTool) and there reads Done, beside Canvas. -->
<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import type { ComponentProps } from 'svelte';
  import AxisMark from './AxisMark.svelte';
  import PageTools from './PageTools.svelte';
  import { layouts } from './layouts.svelte';

  let { open, onpage, ...tools }: { /** Its settings show. */ open: boolean; onpage: () => void } & ComponentProps<typeof PageTools> = $props();
  const size = $derived(layouts.sides(layouts.page.w, layouts.page.h));
</script>

<div class="top">
  <div class="col">
    <h3 class="section-label">Page</h3>
    {#if open}
      <button class="tool raised glow lit" onclick={onpage} title="Done: back to the layers"><Check size={18} strokeWidth={1.75} /><span>Done</span></button>
    {:else}
      <button class="tool raised glow opens" onclick={onpage} title="The page: its name, size, DPI and bleed" aria-label="Page: {size}"><AxisMark size={18} /><span>{size}</span></button>
    {/if}
  </div>
  <PageTools {...tools} />
</div>

<style>
  /* StepStack's .top, and RawCard's key. */
  .top {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .top :global(.col) {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .top :global(.col > .section-label) {
    margin: 0 4px;
    font-size: 0.9rem;
  }

  .tool {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 38px; /* level with the Canvas keys in their well */
    margin: 5px 0;
    padding: 4px 12px 4px 8px;
    font-size: 0.95rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .tool :global(svg) {
    flex: none;
  }

  .tool span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
