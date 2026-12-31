<!-- A layout's Canvas card, the top row of its panel: the page's size, whose key opens
     its settings, and its background, both in the layers' place (PageTool), where the
     same key is a check that goes back; then Crop and the magnifier (PageTools). -->
<script lang="ts" module>
  export type Pane = 'page' | 'fill' | null;
</script>

<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import PaintBucket from '@lucide/svelte/icons/paint-bucket';
  import type { ComponentProps } from 'svelte';
  import CanvasKeys from '../editor/components/CanvasKeys.svelte';
  import AxisMark from './AxisMark.svelte';
  import PageTools from './PageTools.svelte';
  import { layouts } from './layouts.svelte';

  let { open, onopen, ...tools }: { /** What shows in the layers' place. */ open: Pane; onopen: (what: Pane) => void } & ComponentProps<typeof PageTools> = $props();
  const size = $derived(layouts.sides(layouts.page.w, layouts.page.h));
  const fill = $derived(layouts.page.fill);
</script>

<div class="top">
<CanvasKeys far={tools.far}>
  <span class="size">
    {#if open === 'page'}
      <button class="tool raised glow lit" onclick={() => onopen('page')} title="Done: back to the layers"><Check size={18} strokeWidth={1.75} /><span>Done</span></button>
    {:else}
      <button class="tool raised glow opens" onclick={() => onopen('page')} title="The page: its name, size, DPI and bleed" aria-label="Page: {size}"><AxisMark size={18} /><span>{size}</span></button>
    {/if}
  </span>
  {#if open === 'fill'}
    <button class="tool raised glow lit" onclick={() => onopen('fill')} title="Done: back to the layers" aria-label="Done"><Check size={18} strokeWidth={1.75} /></button>
  {:else}
    <button class="tool raised glow opens paint" onclick={() => onopen('fill')} title="The page's background" aria-label="Background">
      <PaintBucket size={18} strokeWidth={1.75} /><i class={{ none: !fill }} style:background={!fill ? undefined : typeof fill === 'string' ? fill : `linear-gradient(90deg, ${fill.from}, ${fill.to})`}></i>
    </button>
  {/if}
  <PageTools {...tools} />
</CanvasKeys>
</div>

<style>
  /* StepStack's .top. */
  .top :global(.col) {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .top :global(.col > .section-label) {
    margin: 0 4px;
  }

  /* As wide as two of the others, for its words. */
  .size {
    flex: 2.3;
    display: flex;
    min-width: 0;
  }

  .size .tool {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-width: 0;
    min-height: 38px;
    padding: 0 8px;
    font-size: 0.95rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .size .tool :global(svg) {
    flex: none;
  }

  .size .tool span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The color it has now, beside the bucket. */
  .paint {
    grid-auto-flow: column;
    justify-content: center;
    gap: 6px;
  }

  .paint i {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--fg) 35%, transparent);
  }

  /* A clear page: the usual squares. */
  .none {
    background: conic-gradient(#b4b4b4 25%, #fff 0 50%, #b4b4b4 0 75%, #fff 0) 0 0 / 8px 8px;
  }
</style>
