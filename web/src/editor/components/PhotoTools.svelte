<script lang="ts">
  // The photo's toolbox, at the top of the step panel: crop, the zoom, and
  // the work size. They used to float over the photo, where they got in
  // the way of looking at it (Phil, 2026-11-24); here they sit with the
  // other recipe-wide settings, in a card beside the encoding's, under the
  // heading Canvas (the picture the steps run on: crop, then work size):
  // crop and zoom on top, the work size below, then More info.
  //
  // photoRx: copied from glitchRx 0.5.0 (D-56), crop alone: edit mode has
  // no zoom yet and no work size (a glitch setting), so the zoom button,
  // the work sizes and their More info are cut. The button lights while
  // the photo is cropped, and opens the crop screen again to change it.
  import CropIcon from '@lucide/svelte/icons/crop';
  import { app } from '../lib/app.svelte';

  /** Crop has the stage while it is open; the rest waits for Done. */
  const busy = $derived(!!app.cropping);
</script>

<div class="col">
<h3 class="section-label">Canvas</h3>
<section class="card tools" aria-label="Canvas">
  <div class="line">
  <button
    class="tool"
    class:on={!!app.recipe.crop}
    onclick={() => app.startCrop()}
    disabled={busy}
    title="Crop: keep part of the photo"
    aria-label="Crop"
  >
    <CropIcon size={18} strokeWidth={1.75} />
  </button>
  </div>
</section>
</div>

<style>
  .card {
    background: var(--card);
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
    gap: 4px;
  }

  .tool {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 36px; /* as tall as the encoding menu beside it */
    min-width: 40px;
    justify-content: center;
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 0.9rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .tool :global(svg) {
    color: var(--accent);
    flex: none;
  }

  /* On: the photo is cropped. */
  .tool.on {
    background: var(--accent-soft);
    color: var(--accent);
  }
</style>
