<script lang="ts">
  // The photo's toolbox, at the top of the step panel: crop, the zoom, and
  // the work size. They used to float over the photo, where they got in
  // the way of looking at it (Phil, 2026-11-24); here they sit with the
  // other recipe-wide settings, in a card beside the encoding's, under the
  // heading Canvas (the picture the steps run on: crop, then work size):
  // crop and zoom on top, the work size below, then More info.
  //
  // photoRx: copied from glitchRx 0.5.0 (D-56), crop and zoom: the work
  // size (a glitch setting) and its More info are cut. Both are hardware keys
  // whose icon is the light (rx-ui's .glow): Crop's is lit while the photo is
  // cropped, and opens the crop screen again to change it; the magnifier's
  // while zoomed in, by the key, a double tap or a pinch alike. How far is
  // beside the heading, so the keys keep their size.
  import CropIcon from '@lucide/svelte/icons/crop';
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import { app } from '../lib/app.svelte';
  import { percent } from '../lib/view';

  /** Alone on its row (no Raw card beside it): the card runs the panel's
   *  width with its heading inside, as the Steps card under it. */
  let { wide = false }: { wide?: boolean } = $props();

  const g = $derived(app.geometry);
  /** Crop has the stage while it is open; the rest waits for Done. */
  const busy = $derived(!!app.cropping);
</script>

{#snippet heading()}
  <h3 class={wide ? 'serif' : 'section-label'}>Canvas{#if app.zoomed && g}<span class="far">&nbsp;· {percent(app.view, g)}%</span>{/if}</h3>
{/snippet}

<div class="col">
{#if !wide}{@render heading()}{/if}
<section class="card" class:wide aria-label="Canvas">
  {#if wide}{@render heading()}{/if}
  <div class="line">
  <button
    class="tool raised glow opens"
    class:lit={!!app.recipe.crop}
    onclick={() => app.startCrop()}
    disabled={busy}
    title="Crop: keep part of the photo"
    aria-label="Crop"
  >
    <CropIcon size={18} strokeWidth={1.75} />
  </button>
  <button
    class="tool raised glow"
    class:lit={app.zoomed}
    onclick={() => app.toggleZoom()}
    disabled={busy || !app.doc}
    title={app.zoomed
      ? 'Back to fit (Z, or double tap)'
      : 'Zoom to 100% (Z, or double tap; pinch to zoom). Press and hold the photo for the original.'}
    aria-label="Zoom to 100%"
    aria-pressed={app.zoomed}
  >
    <ZoomIn size={18} strokeWidth={1.75} />
  </button>
  </div>
</section>
</div>

<style>
  /* The same card as the list's keys', under it (StepStack). */
  .card {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    padding: 10px;
  }

  .wide {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-left: 14px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tool {
    display: grid;
    place-items: center;
    width: 40px;
    min-height: 36px; /* as tall as the Raw toolbox's beside it */
    padding: 0;
  }

  /* The heading may run past its card's width, without widening it. */
  h3 {
    white-space: nowrap;
  }

  /* Inside its card it is a title, as the Steps card's under it. */
  .wide h3 {
    margin: 0;
    font-size: 1.05rem;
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
