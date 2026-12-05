<script lang="ts">
  // The Raw screen (D-62, Phil, 2026-12-04): the raw sensor's settings on
  // a screen of their own, opened from the Raw card as Crop opens the crop
  // screen, and laid out like it: the picture above, a bar of dials below.
  //
  // The picture is the whole edit, steps included (Phil: a later step may
  // lose highlights that only the raw can bring back; turning steps off
  // shows the raw alone). Every move re-renders it live. Done keeps the
  // settings as one undo step; Cancel puts them back; Reset is the raw as
  // the camera shot it.
  //
  // The gray-point picker (the pipette): armed, the next tap on the
  // picture sets the white balance that makes that spot neutral grey. The
  // server follows the spot back through the crop and the frame to the
  // sensor's data.
  import Pipette from '@lucide/svelte/icons/pipette';
  import X from '@lucide/svelte/icons/x';
  import Ruler from './Ruler.svelte';
  import { app } from '../lib/app.svelte';

  const signed = (v: number, digits = 0) =>
    `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(digits)}`;
  /** A camera's tint may have a tenth; a dialled one is whole. */
  const tint = (v: number) => signed(v, Number.isInteger(v) ? 0 : 1);

  const white = $derived(app.rawWhite ?? { temperature: 5500, tint: 0 });
  const picking = $derived(!!app.rawing?.picking);

  // The picture, fitted into the area as `object-fit: contain` would, so a
  // tap can be turned into shares of it.
  let aw = $state(0);
  let ah = $state(0);
  const img = $derived.by(() => {
    const p = app.previewSize;
    if (!p || aw <= 0 || ah <= 0) return null;
    const scale = Math.min(aw / p.w, ah / p.h);
    const w = p.w * scale;
    const h = p.h * scale;
    return { x: (aw - w) / 2, y: (ah - h) / 2, w, h };
  });

  function tap(e: PointerEvent) {
    if (!picking || !img) return;
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const x = (e.clientX - box.left - img.x) / img.w;
    const y = (e.clientY - box.top - img.y) / img.h;
    if (x < 0 || x > 1 || y < 0 || y > 1) return;
    void app.pickNeutral(x, y);
  }

  function key(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      // Escape disarms the picker first, then leaves.
      if (picking) app.togglePicker();
      else app.cancelRaw();
    } else if (e.key === 'Enter' && !(e.target as HTMLElement | null)?.closest('button')) {
      e.preventDefault();
      app.applyRaw();
    }
  }
</script>

<svelte:window onkeydown={key} />

<!-- The stage's own gestures (zoom, hold for the original) stay out. -->
<div class="raw" onpointerdown={(e) => e.stopPropagation()} role="presentation">
  <div
    class="area"
    class:picking
    bind:clientWidth={aw}
    bind:clientHeight={ah}
    onpointerup={tap}
    role="presentation"
  >
    {#if app.imageUrl && img}
      <img
        src={app.imageUrl}
        alt="The edit, with the raw's settings"
        draggable="false"
        style:left="{img.x}px"
        style:top="{img.y}px"
        style:width="{img.w}px"
        style:height="{img.h}px"
      />
    {/if}
    {#if app.rawing?.note}
      <span class="note" role="status">{app.rawing.note}</span>
    {/if}
  </div>

  <div class="bar">
    <div class="row head">
      <h3 class="section-label">Raw sensor</h3>
      <button
        class="icon"
        class:on={picking}
        onclick={() => app.togglePicker()}
        title="Gray point: tap something that should be neutral grey"
        aria-label="Gray point picker"
        aria-pressed={picking}
      >
        <Pipette size={20} strokeWidth={1.75} />
      </button>
    </div>
    <div class="dials">
      <Ruler
        label="Temperature"
        value={app.rawValue('temperature')}
        min={2000}
        max={15000}
        step={50}
        tick={100}
        major={10}
        home={white.temperature}
        format={(v) => `${Math.round(v)} K`}
        onchange={(v) => app.setRaw('temperature', v)}
      />
      <Ruler
        label="Tint"
        value={app.rawValue('tint')}
        min={-100}
        max={100}
        step={1}
        tick={5}
        major={4}
        home={white.tint}
        format={tint}
        onchange={(v) => app.setRaw('tint', v)}
      />
      <Ruler
        label="Exposure"
        value={app.rawValue('exposure')}
        min={-5}
        max={5}
        step={0.05}
        tick={0.1}
        major={10}
        format={(v) => `${signed(v, 2)} EV`}
        onchange={(v) => app.setRaw('exposure', v)}
      />
      <Ruler
        label="Highlights"
        value={app.rawValue('highlights')}
        min={0}
        max={100}
        step={1}
        tick={5}
        major={4}
        onchange={(v) => app.setRaw('highlights', v)}
      />
    </div>
    <div class="row">
      <button class="icon" onclick={() => app.cancelRaw()} title="Cancel" aria-label="Cancel"><X size={20} strokeWidth={1.75} /></button>
      <button class="plain" onclick={() => app.resetRaw()}>Reset</button>
      <span class="grow"></span>
      <button class="primary" onclick={() => app.applyRaw()}>Done</button>
    </div>
  </div>
</div>

<style>
  /* As the crop screen (CropTool): over the stage, the photo's neutral
     surround, the translucent bar below. */
  .raw {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    z-index: 3;
    background: var(--stage, var(--bg));
  }

  .area {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 12px;
    touch-action: none;
  }

  .area.picking {
    cursor: crosshair;
  }

  .area img {
    position: absolute;
    max-width: none;
    user-select: none;
    pointer-events: none;
  }

  .note {
    position: absolute;
    left: 50%;
    bottom: 8px;
    transform: translateX(-50%);
    padding: 6px 12px;
    border-radius: 999px;
    background: var(--glass);
    color: #fff;
    font-size: 0.85rem;
    white-space: nowrap;
    pointer-events: none;
  }

  .bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 12px 10px;
    background: var(--bar);
    backdrop-filter: saturate(180%) blur(16px);
    border-top: var(--hairline);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .head .section-label {
    flex: 1;
    margin: 0 4px;
  }

  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .grow {
    flex: 1;
  }

  /* Two dials a row where there is room, one on a phone. */
  .dials {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 16px;
  }

  @media (max-width: 540px) {
    .dials {
      grid-template-columns: 1fr;
    }
  }
</style>
