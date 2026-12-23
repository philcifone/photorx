<script lang="ts">
  // The photo's toolbox, at the top of the step panel: crop, the zoom, and
  // the work size. They used to float over the photo, where they got in
  // the way of looking at it (Phil, 2026-11-24); here they sit with the
  // other recipe-wide settings, in a card beside the encoding's, under the
  // heading Canvas (the picture the steps run on: crop, then work size):
  // crop and zoom on top, the work size below, then More info.
  //
  // photoRx: copied from glitchRx 0.5.0 (D-56), crop and zoom: the work
  // size (a glitch setting) and its More info are cut. Crop is a hardware
  // key (~/.claude/patterns/keys.md, as glitchRx's): its LED is lit while the
  // photo is cropped, and it opens the crop screen again to change it.
  import CropIcon from '@lucide/svelte/icons/crop';
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import ZoomOut from '@lucide/svelte/icons/zoom-out';
  import { app } from '../lib/app.svelte';
  import { percent } from '../lib/view';

  const g = $derived(app.geometry);
  /** Crop has the stage while it is open; the rest waits for Done. */
  const busy = $derived(!!app.cropping);
</script>

<div class="col">
<h3 class="section-label">Canvas</h3>
<section class="card tools" aria-label="Canvas">
  <div class="line">
  <button
    class="tool raised hk"
    class:lit={!!app.recipe.crop}
    onclick={() => app.startCrop()}
    disabled={busy}
    title="Crop: keep part of the photo"
    aria-label="Crop"
  >
    <i class="led"></i>
    <CropIcon size={18} strokeWidth={1.75} />
  </button>
  <button
    class="tool raised zoom"
    class:on={app.zoomed}
    onclick={() => app.toggleZoom()}
    disabled={busy || !app.doc}
    title={app.zoomed
      ? 'Back to fit (Z, or double tap)'
      : 'Zoom to 100% (Z, or double tap; pinch to zoom). Press and hold the photo for the original.'}
    aria-label={app.zoomed ? 'Zoom to fit' : 'Zoom to 100%'}
  >
    {#if app.zoomed && g}
      <ZoomOut size={18} strokeWidth={1.75} />
      <span>{percent(app.view, g)}%</span>
    {:else}
      <ZoomIn size={18} strokeWidth={1.75} />
    {/if}
  </button>
  </div>
</section>
</div>

<style>
  .card {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    padding: 10px 12px;
  }

  .tools {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 8px;
    padding: 10px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tool {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 36px; /* as tall as the encoding menu beside it */
    min-width: 40px;
    justify-content: center;
    padding: 4px 10px;
    font-size: 0.9rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .tool :global(svg) {
    color: var(--accent);
    flex: none;
  }

  /* On: zoomed in. */
  .tool.on {
    color: var(--accent);
  }

  /* Crop: the icon under an LED bar, which only a crop lights. */
  .hk {
    position: relative;
    padding: 10px 10px 2px;
  }

  .led {
    position: absolute;
    top: 5px;
    left: 50%;
    width: 14px;
    height: 3px;
    margin-left: -7px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--fg) 24%, transparent);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }

  .lit .led {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }
</style>
