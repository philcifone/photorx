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
  import Pipette from '@lucide/svelte/icons/pipette';
  import X from '@lucide/svelte/icons/x';
  import CurveField from './CurveField.svelte';
  import CurvesIcon from './CurvesIcon.svelte';
  import Ruler from './Ruler.svelte';
  import { app } from '../lib/app.svelte';

  /** photoRx: in a phone's bottom sheet rather than under the stage
   *  (Editor.svelte): the sheet is the panel, and it scrolls. */
  let { sheet = false }: { sheet?: boolean } = $props();

  const signed = (v: number, digits = 0) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(digits)}`;
  /** A camera's tint may have a tenth; a dialled one is whole. */
  const tint = (v: number) => signed(v, Number.isInteger(v) ? 0 : 1);

  const white = $derived(app.rawWhite ?? { temperature: 5500, tint: 0 });
  const picking = $derived(!!app.rawing?.picking);

  /** The raw's curve, if it has one. */
  const curve = $derived(app.recipe.develop?.curve);
  /** Whether the curve editor is open: at first, if there is a curve. */
  let curveOpen = $state(!!app.recipe.develop?.curve);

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
    <div class="wide">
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
    </div>
    <Ruler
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
    <Ruler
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
    <!-- The ends of the tone (D-67), styled as the other dials for now:
         the bar's dials are to be looked at together (Phil, 2026-12-05). -->
    <Ruler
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
    <Ruler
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
