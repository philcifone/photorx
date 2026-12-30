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
  // while zoomed in, by the key, a double tap or a pinch alike, and while the
  // lens is out, which holding the key does (Lens.svelte). How far is
  // beside the heading, so the keys keep their size. The mask shows and hides
  // Masks, the photo's masks over the steps (rx-ui's MaskList), and is lit while
  // they show. Layout opens a page with this photo on it (web/src/layouts), and is
  // lit when the photo is on one.
  import CropIcon from '@lucide/svelte/icons/crop';
  import LayoutTemplate from '@lucide/svelte/icons/layout-template';
  import EaselMark from 'rx-ui/EaselMark.svelte';
  import VenetianMask from '@lucide/svelte/icons/venetian-mask';
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import { hold } from 'rx-ui/hold';
  import { app } from '../lib/app.svelte';
  import { percent } from '../lib/view';

  /** Alone on its row (no Raw toolbox beside it): a card, the heading on the
   *  left and the keys on the right, as the Steps card under it. */
  let { wide = false }: { wide?: boolean } = $props();

  const g = $derived(app.geometry);
  /** Crop has the stage while it is open; the rest waits for Done. */
  const busy = $derived(!!app.cropping);
  const masks = $derived(app.maskListOpen && !app.rawing);
</script>

{#snippet heading()}
  <h3 class={wide ? 'serif' : 'section-label'}>Canvas{#if app.zoomed && g}<span class="far">&nbsp;· {percent(app.view, g)}%</span>{/if}</h3>
{/snippet}

<div class="col">
{#if !wide}{@render heading()}{/if}
<section class:wide aria-label="Canvas">
  {#if wide}
    <span class="mark"><EaselMark size={20} strokeWidth={1.75} /></span>
    {@render heading()}
    <span class="title-line"></span>
  {/if}
  <div class="line">
  <button
    class="tool raised glow opens"
    class:lit={app.cropChanged}
    onclick={() => app.startCrop()}
    disabled={busy}
    title="Crop: keep part of the photo"
    aria-label="Crop"
  >
    <CropIcon size={18} strokeWidth={1.75} />
  </button>
  <button
    class="tool raised glow"
    class:lit={app.zoomed || app.lens}
    onclick={() => (app.lens ? app.closeLens() : app.toggleZoom())}
    {@attach hold(() => app.openLens())}
    disabled={busy || !app.doc}
    title={app.lens
      ? 'Put the magnifier away'
      : app.zoomed
      ? 'Back to fit (Z, or double tap)'
      : 'Zoom to 100% (Z, or double tap; pinch to zoom). Hold this key for a magnifier. Press and hold the photo for the original.'}
    aria-label={app.lens ? 'Put the magnifier away' : 'Zoom to 100%'}
    aria-pressed={app.zoomed}
  >
    <ZoomIn size={18} strokeWidth={1.75} />
  </button>
  <button
    class="tool raised glow"
    class:lit={masks}
    onclick={() => {
      // The Raw toolbox lies over the steps, and Masks with them.
      if (!app.rawing) return app.toggleMaskList();
      app.applyRaw();
      if (!app.maskListOpen) app.toggleMaskList();
    }}
    disabled={busy || !app.doc}
    title={masks ? 'Hide the masks' : "Masks: this photo's, and new ones"}
    aria-label="Masks"
    aria-pressed={masks}
  >
    <VenetianMask size={18} strokeWidth={1.75} />
  </button>
  {#if app.onlay && !app.onLayout}
    <button
      class="tool raised glow opens"
      class:lit={app.layouts > 0}
      onclick={() => app.onlay?.()}
      disabled={busy || !app.doc}
      title={app.layouts ? `Its layouts (${app.layouts}), and new ones` : 'Layout: put it on a page, with a border, words or other photos'}
      aria-label="Layout"
    >
      <LayoutTemplate size={18} strokeWidth={1.75} />
    </button>
  {/if}
  </div>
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

  .wide .tool {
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

  .tool {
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
