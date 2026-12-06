<script lang="ts">
  // The Raw screen's bar (D-62, Phil, 2026-12-04): the raw sensor's
  // settings, opened from the Raw card as Crop opens the crop screen. It
  // sits under the stage, which stays the editor's own: the whole edit,
  // steps included (Phil: a later step may lose highlights that only the
  // raw can bring back; switching steps off shows the raw alone), sharp,
  // zoomable, and held for the original as ever. Every move re-renders it.
  // Done keeps the settings as one undo step; Cancel puts them back;
  // Reset is the raw as the camera shot it.
  //
  // The pipette arms the gray-point picker: a loupe over the picture
  // (Loupe.svelte), dragged onto something neutral grey and confirmed with
  // its check.
  //
  // The Curve key (D-67, option B) opens the Curves step's editor under
  // the dials: a tone curve last in the raw's tone, at full precision,
  // drawn over the raw's histogram before the curve.
  //
  // The Detail key (D-67, option B of the second brief) opens the sensor's
  // repairs: rebuilt highlights and the clipped areas shown, with noise
  // reduction to come, and lens corrections' place when they do.
  import Aperture from '@lucide/svelte/icons/aperture';
  import Pipette from '@lucide/svelte/icons/pipette';
  import X from '@lucide/svelte/icons/x';
  import CurveField from './CurveField.svelte';
  import CurvesIcon from './CurvesIcon.svelte';
  import RawSlider from './RawSlider.svelte';
  import { app } from '../lib/app.svelte';

  /** photoRx: in a phone's bottom sheet rather than under the stage
   *  (Editor.svelte): the sheet is the panel, and it scrolls. */
  let { sheet = false }: { sheet?: boolean } = $props();

  const signed = (v: number, digits = 0) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(digits)}`;
  /** A camera's tint may have a tenth; a dialled one is whole. */
  const tint = (v: number) => signed(v, Number.isInteger(v) ? 0 : 1);

  const white = $derived(app.rawWhite ?? { temperature: 5500, tint: 0 });
  const picking = $derived(!!app.rawing?.picking);

  /** The settings' control: plain sliders (Phil, 2026-12-05). The
   *  tick-mark dials are kept (Ruler.svelte, same settings): import Ruler
   *  and set `Dial = Ruler` to have them back. */
  const Dial = RawSlider;

  /** The raw's curve, if it has one. */
  const curve = $derived(app.recipe.develop?.curve);
  /** Whether the curve editor is open: at first, if there is a curve. */
  let curveOpen = $state(!!app.recipe.develop?.curve);

  /** Whether any of the Detail section's settings is set. */
  const detailSet = $derived.by(() => {
    const d = app.recipe.develop;
    return !!(d?.rebuild_highlights || d?.noise || d?.color_noise);
  });
  /** Whether the Detail section is open: at first, if something in it is set. */
  let detailOpen = $state(
    !!(app.recipe.develop?.rebuild_highlights || app.recipe.develop?.noise || app.recipe.develop?.color_noise),
  );

  function key(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      // Escape puts the loupe away first, then leaves.
      if (picking) app.togglePicker();
      else app.cancelRaw();
    } else if (e.key === 'Enter' && !picking && !(e.target as HTMLElement | null)?.closest('button')) {
      e.preventDefault();
      app.applyRaw();
    }
  }
</script>

<svelte:window onkeydown={key} />

<div class="bar" class:sheet role="group" aria-label="Raw sensor">
  <div class="row head">
    <h3 class="section-label">Raw sensor</h3>
    {#if app.rawing?.note}<span class="note" role="status">{app.rawing.note}</span>{/if}
    <button
      class="icon"
      class:on={picking}
      onclick={() => app.togglePicker()}
      title="Gray point: drag the loupe onto something neutral grey"
      aria-label="Gray point picker"
      aria-pressed={picking}
    >
      <Pipette size={20} strokeWidth={1.75} />
    </button>
    <button
      class="icon"
      class:on={curveOpen}
      onclick={() => (curveOpen = !curveOpen)}
      title="Tone curve"
      aria-label="Tone curve"
      aria-expanded={curveOpen}
    >
      <CurvesIcon size={20} strokeWidth={1.75} />
      {#if curve && !curveOpen}<span class="dot" aria-label="changed"></span>{/if}
    </button>
    <button
      class="icon"
      class:on={detailOpen}
      onclick={() => (detailOpen = !detailOpen)}
      title="Detail: highlights and noise"
      aria-label="Detail"
      aria-expanded={detailOpen}
    >
      <Aperture size={20} strokeWidth={1.75} />
      {#if (detailSet || app.clipped.show) && !detailOpen}<span class="dot" aria-label="changed"></span>{/if}
    </button>
  </div>
  <div class="dials">
    <Dial
      label="Temperature"
      value={app.rawValue('temperature')}
      min={2000}
      max={15000}
      step={50}
      tick={100}
      major={10}
      home={white.temperature}
      log
      format={(v) => `${Math.round(v)} K`}
      onchange={(v) => app.setRaw('temperature', v)}
    />
    <Dial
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
    <div class="wide">
      <Dial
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
    </div>
    <Dial
      label="Highlights"
      value={app.rawValue('highlights')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('highlights', v)}
    />
    <Dial
      label="Shadows"
      value={app.rawValue('shadows')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('shadows', v)}
    />
    <Dial
      label="Whites"
      value={app.rawValue('whites')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('whites', v)}
    />
    <Dial
      label="Blacks"
      value={app.rawValue('blacks')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('blacks', v)}
    />
    <!-- Dehaze, Vibrance and Saturation (D-67): the same engines as the
         steps of those names, run before the tone. Dehaze takes the full
         row so the color pair stays side by side. -->
    <div class="wide">
      <Dial
        label="Dehaze"
        value={app.rawValue('dehaze')}
        min={-100}
        max={100}
        step={1}
        tick={5}
        major={4}
        format={(v) => signed(v)}
        onchange={(v) => app.setRaw('dehaze', v)}
      />
    </div>
    <Dial
      label="Vibrance"
      value={app.rawValue('vibrance')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('vibrance', v)}
    />
    <Dial
      label="Saturation"
      value={app.rawValue('saturation')}
      min={-100}
      max={100}
      step={1}
      tick={5}
      major={4}
      format={(v) => signed(v)}
      onchange={(v) => app.setRaw('saturation', v)}
    />
  </div>
  {#if curveOpen}
    <div class="curve">
      <CurveField
        uid="raw"
        text={curve ?? '0:0/255:255'}
        histogram={() => app.rawHistogram()}
        oninput={(v) => app.setRawCurve(v)}
        onchange={(v) => app.setRawCurve(v)}
      />
    </div>
  {/if}
  {#if detailOpen}
    <div class="detail" role="group" aria-label="Detail">
      <!-- Noise reduction (D-67), cleaned before the tone; most visible
           zoomed in, as the preview's pixels already average several. -->
      <div class="dials">
        <Dial
          label="Noise"
          value={app.rawValue('noise')}
          min={0}
          max={100}
          step={1}
          tick={5}
          major={4}
          onchange={(v) => app.setRaw('noise', v)}
        />
        <Dial
          label="Color noise"
          value={app.rawValue('color_noise')}
          min={0}
          max={100}
          step={1}
          tick={5}
          major={4}
          onchange={(v) => app.setRaw('color_noise', v)}
        />
      </div>
      <label class="option">
        <span class="text">
          <span>Rebuild highlights</span>
          <span class="dim small">Clipped color from the channels that held</span>
        </span>
        <input
          type="checkbox"
          class="switch"
          checked={!!app.recipe.develop?.rebuild_highlights}
          onchange={(e) => app.setRebuild(e.currentTarget.checked)}
        />
      </label>
      <label class="option">
        <span class="text">
          <span>Show clipped</span>
          <span class="dim small">Stripes where the sensor ran out</span>
        </span>
        <input type="checkbox" class="switch" checked={app.clipped.show} onchange={() => app.toggleClipped()} />
      </label>
    </div>
  {/if}
  <div class="row">
    <button class="icon" onclick={() => app.cancelRaw()} title="Cancel" aria-label="Cancel"><X size={20} strokeWidth={1.75} /></button>
    <button class="plain" onclick={() => app.resetRaw()}>Reset</button>
    <span class="grow"></span>
    <button class="primary" onclick={() => app.applyRaw()}>Done</button>
  </div>
</div>

<style>
  /* Under the stage, as the crop screen's bar (CropTool). */
  .bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 12px 10px;
    background: var(--bar);
    backdrop-filter: saturate(180%) blur(16px);
    border-top: var(--hairline);
    z-index: 3;
  }

  /* In the sheet: its background, and scrolling when it is pulled low. */
  .bar.sheet {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    background: none;
    backdrop-filter: none;
    border-top: none;
    padding-top: 0;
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

  .note {
    font-size: 0.85rem;
    color: var(--muted, inherit);
  }

  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  /* A curve set while its editor is closed (as Hue curves' tabs). */
  .icon {
    position: relative;
  }

  .dot {
    position: absolute;
    top: 6px;
    right: 6px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  /* The Detail section: settings rows, as in Settings, under a hairline. */
  .detail {
    display: flex;
    flex-direction: column;
    border-top: var(--hairline);
    padding-top: 4px;
  }

  .option {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 2px 4px;
  }

  .option .text {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .small {
    font-size: 0.8rem;
  }

  /* The editor keeps its own square size, centered under the dials. */
  .curve {
    display: flex;
    flex-direction: column;
    padding: 4px 0;
  }

  .grow {
    flex: 1;
  }

  /* White balance a pair, exposure across, then highlights and shadows,
     whites and blacks;
     one a row on a narrow phone. */
  .dials {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 16px;
  }

  .wide {
    grid-column: 1 / -1;
  }

  @media (max-width: 380px) {
    .dials {
      grid-template-columns: 1fr;
    }
  }
</style>
