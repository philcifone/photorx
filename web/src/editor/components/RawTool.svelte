<script lang="ts">
  import ApertureMotion from '../../components/ApertureMotion.svelte';
  // The Raw screen's bar (D-62, Phil, 2026-12-04): the raw sensor's
  // settings, opened from the Raw card as Crop opens the crop screen. It
  // sits under the stage, which stays the editor's own: the whole edit,
  // steps included (Phil: a later step may lose highlights that only the
  // raw can bring back; switching steps off shows the raw alone), sharp,
  // zoomable, and held for the original as ever. Every move re-renders it.
  // Leaving always keeps the settings, as one undo step (Phil, 2026-12-05:
  // no Cancel; what is set here is never thrown away on the way out):
  // Done, at the top and at the foot, or Escape. Reset is the raw as
  // the camera shot it; Undo after leaving takes the whole visit back.
  //
  // The pipette arms the gray-point picker: a loupe over the picture
  // (Loupe.svelte), dragged onto something neutral grey and confirmed with
  // its check.
  //
  // The Curve key (D-67, option B) opens the Curves step's editor under
  // the dials: a tone curve last in the raw's tone, at full precision,
  // drawn over the raw's histogram before the curve.
  //
  // On a phone every slider is in one grid (Phil, 2026-12-05: no Detail
  // key), the sensor's repairs (rebuilt highlights, the clipped areas
  // shown) as switches under it.
  //
  // On a desktop (0.14.0 slice 9, options page 1, A and S2) the toolbox
  // takes the step pane's place while it is open, as Crop takes the stage,
  // and the photo keeps the whole stage. Its settings are four cards in
  // the steps' style, Light, Color, Detail and Highlights, each folding to
  // a line saying what it changed; which are open is remembered on the
  // device.
  //
  // Its header stays put, as Edit mode's Steps header does, so the gray
  // point, the curve and Done are always in reach; the settings scroll
  // under it as a well (depth.css).
  import DoneKey from 'rx-ui/DoneKey.svelte';
  import Pipette from '@lucide/svelte/icons/pipette';
  import CurveField from './CurveField.svelte';
  import CurvesIcon from './CurvesIcon.svelte';
  import RawSlider from './RawSlider.svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import { app } from '../lib/app.svelte';
  import type { RawSetting } from '../lib/types';

  /** photoRx: in a phone's bottom sheet (Editor.svelte): the sheet is the
   *  panel. Otherwise the desktop's step pane, in cards. */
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

  /** One setting's slider: its range, steps and how its value reads. */
  interface Spec {
    label: string;
    min: number;
    max: number;
    step: number;
    tick: number;
    major: number;
    log?: boolean;
    format?: (v: number) => string;
  }
  const plus100 = { min: -100, max: 100, step: 1, tick: 5, major: 4, format: (v: number) => signed(v) };
  const zero100 = { min: 0, max: 100, step: 1, tick: 5, major: 4 };
  const SPECS: Record<RawSetting, Spec> = {
    temperature: {
      label: 'Temperature',
      min: 2000,
      max: 15000,
      step: 50,
      tick: 100,
      major: 10,
      log: true,
      format: (v) => `${Math.round(v)} K`,
    },
    tint: { ...plus100, label: 'Tint', format: tint },
    exposure: {
      label: 'Exposure',
      min: -5,
      max: 5,
      step: 0.05,
      tick: 0.1,
      major: 10,
      format: (v) => `${signed(v, 2)} EV`,
    },
    highlights: { ...plus100, label: 'Highlights' },
    shadows: { ...plus100, label: 'Shadows' },
    whites: { ...plus100, label: 'White point' },
    blacks: { ...plus100, label: 'Black point' },
    // Dehaze, Vibrance and Saturation (D-67): the same engines as the
    // steps of those names, run before the tone.
    dehaze: { ...plus100, label: 'Dehaze' },
    vibrance: { ...plus100, label: 'Vibrance' },
    saturation: { ...plus100, label: 'Saturation' },
    // Sharpen and noise reduction (D-67): most visible zoomed in, as the
    // preview's pixels already average several.
    sharpen: { ...zero100, label: 'Sharpen' },
    noise: { ...zero100, label: 'Noise' },
    color_noise: { ...zero100, label: 'Color noise' },
  };
  /** Where a setting rests: the camera's white balance, else 0. */
  const home = (k: RawSetting) => (k === 'temperature' ? white.temperature : k === 'tint' ? white.tint : 0);

  // The desktop's cards.
  type Group = 'light' | 'color' | 'detail' | 'highlights';
  const GROUPS: { id: Group; name: string; settings: RawSetting[] }[] = [
    { id: 'light', name: 'Light', settings: ['exposure', 'highlights', 'shadows', 'whites', 'blacks', 'dehaze'] },
    { id: 'color', name: 'Color', settings: ['temperature', 'tint', 'vibrance', 'saturation'] },
    { id: 'detail', name: 'Detail', settings: ['sharpen', 'noise', 'color_noise'] },
    { id: 'highlights', name: 'Highlights', settings: [] },
  ];
  const OPEN_KEY = 'photorx.raw.open';
  /** The cards open: Light at first, then as left on this device. */
  let open = $state<Group[]>(readOpen());
  function readOpen(): Group[] {
    try {
      const v = JSON.parse(localStorage.getItem(OPEN_KEY) ?? 'null');
      if (Array.isArray(v)) return v.filter((g) => GROUPS.some((x) => x.id === g));
    } catch {
      // Unreadable or private browsing: the first visit's.
    }
    return ['light'];
  }
  function fold(g: Group) {
    open = open.includes(g) ? open.filter((x) => x !== g) : [...open, g];
    try {
      localStorage.setItem(OPEN_KEY, JSON.stringify(open));
    } catch {
      // Remembered for this visit only.
    }
  }

  /** A folded card's line: what it changed, or that it is as shot. */
  function summary(g: Group): string {
    const changed = (k: RawSetting) => Math.abs(app.rawValue(k) - home(k)) > 1e-6;
    const named = (k: RawSetting) => {
      const s = SPECS[k];
      const v = (s.format ?? String)(app.rawValue(k));
      return k === 'exposure' ? v : `${s.label.toLowerCase()} ${v}`;
    };
    if (g === 'highlights') {
      const parts = [app.recipe.develop?.rebuild_highlights ? 'Rebuild on' : 'Rebuild off'];
      if (app.clipped.show) parts.push('clipped shown');
      return parts.join(' · ');
    }
    if (g === 'color') {
      const wb = changed('temperature') || changed('tint')
        ? `${Math.round(app.rawValue('temperature'))} K · tint ${tint(app.rawValue('tint'))}`
        : 'As shot';
      const rest = (['vibrance', 'saturation'] as RawSetting[]).filter(changed).map(named);
      return [wb, ...rest].join(' · ');
    }
    const settings = GROUPS.find((x) => x.id === g)!.settings;
    const parts = settings.filter(changed).map(named);
    if (g === 'light' && curve) parts.push('curve');
    return parts.length ? parts.join(' · ') : 'As shot';
  }

  function key(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      // Escape puts the loupe away first, then leaves, keeping the
      // settings as Done does.
      if (picking) app.togglePicker();
      else app.applyRaw();
    } else if (e.key === 'Enter' && !picking && !(e.target as HTMLElement | null)?.closest('button')) {
      e.preventDefault();
      app.applyRaw();
    }
  }
</script>

<svelte:window onkeydown={key} />

<div class="tool" class:sheet role="group" aria-label="Raw toolbox">
  <div class="head lip">
    <h3 class="section-label">Raw toolbox</h3>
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
      onclick={() => {
        curveOpen = !curveOpen;
        // On a desktop the curve lives in the Light card: unfold it.
        if (curveOpen && !sheet && !open.includes('light')) fold('light');
      }}
      title="Tone curve"
      aria-label="Tone curve"
      aria-expanded={curveOpen}
    >
      <CurvesIcon size={20} strokeWidth={1.75} />
      {#if curve && !curveOpen}<span class="dot" aria-label="changed"></span>{/if}
    </button>
    <!-- The foot's Done again, in reach without scrolling to it: the same
         green key as Edit mode's (rx-ui). -->
    <DoneKey title="Done: keep the settings and go back to the steps" onclick={() => app.applyRaw()} />
  </div>
  {#snippet slider(k: RawSetting)}
    {@const sp = SPECS[k]}
    <Dial
      label={sp.label}
      value={app.rawValue(k)}
      min={sp.min}
      max={sp.max}
      step={sp.step}
      tick={sp.tick}
      major={sp.major}
      home={home(k)}
      log={sp.log}
      format={sp.format}
      onchange={(v) => app.setRaw(k, v)}
    />
  {/snippet}
  {#snippet curveEditor()}
    <div class="curve">
      <CurveField
        uid="raw"
        text={curve ?? '0:0/255:255'}
        histogram={() => app.rawHistogram()}
        oninput={(v) => app.setRawCurve(v)}
        onchange={(v) => app.setRawCurve(v)}
      />
    </div>
  {/snippet}
  {#snippet repairs()}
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
  {/snippet}

  <div class="settings scroll-well">
  {#if !app.rawWhite}
    <!-- The raw is being read (it develops on the first touch, about two
         seconds): its settings start from the camera's, so they wait. -->
    <div class="reading" role="status">
      <ApertureMotion size={56} label="Reading the raw" />
      <span class="dim small">Reading the raw</span>
    </div>
  {:else if sheet}
    <!-- A phone: one grid. White balance a pair, exposure across, the tone
         in pairs, Dehaze across so the color pair stays side by side,
         Sharpen across, then the noise pair. -->
    <div class="dials">
      {@render slider('temperature')}
      {@render slider('tint')}
      <div class="wide">{@render slider('exposure')}</div>
      {@render slider('highlights')}
      {@render slider('shadows')}
      {@render slider('whites')}
      {@render slider('blacks')}
      <div class="wide">{@render slider('dehaze')}</div>
      {@render slider('vibrance')}
      {@render slider('saturation')}
      <div class="wide">{@render slider('sharpen')}</div>
      {@render slider('noise')}
      {@render slider('color_noise')}
    </div>
    {#if curveOpen}{@render curveEditor()}{/if}
    <div class="detail" role="group" aria-label="Highlights">{@render repairs()}</div>
  {:else}
    <!-- A desktop: a card per group, in the steps' style. -->
    <div class="cards">
      {#each GROUPS as g (g.id)}
        {@const isOpen = open.includes(g.id)}
        <article class="card" class:open={isOpen}>
          <button class="card-head" onclick={() => fold(g.id)} aria-expanded={isOpen}>
            <span class="card-name">{g.name}</span>
            {#if !isOpen}<span class="card-sum">{summary(g.id)}</span>{/if}
            <span class="chev"><ChevronDown size={18} strokeWidth={1.75} /></span>
          </button>
          {#if isOpen}
            <div class="card-body">
              {#each g.settings as k (k)}{@render slider(k)}{/each}
              {#if g.id === 'light' && curveOpen}{@render curveEditor()}{/if}
              {#if g.id === 'highlights'}{@render repairs()}{/if}
            </div>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
  <div class="row">
    <button class="plain" onclick={() => app.resetRaw()}>Reset</button>
    <span class="grow"></span>
    <button class="button primary" onclick={() => app.applyRaw()}>Done</button>
  </div>
  </div>
</div>

<style>
  /* The panel: the header, then the settings scrolling under it. */
  .tool {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    position: relative;
  }

  /* The shade at the panel's foot, as over the steps: .well-frame's lower
     edge alone, since the header casts the upper one. */
  .tool::after {
    content: '';
    position: absolute;
    z-index: 1;
    inset: auto 0 0;
    height: var(--lip-depth);
    pointer-events: none;
    box-shadow: var(--lip-shade-up);
  }

  /* As Edit mode's Steps header (StepStack), to the pixel. */
  .head {
    flex: none;
    position: relative; /* its shade falls over the settings */
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 2px;
    min-height: 38px;
    padding: 12px var(--pad) 6px calc(var(--pad) + 4px);
    --under: var(--bg);
    background: var(--bg);
  }

  /* In the desktop's step pane: the cards, with the steps' spacing. */
  .settings {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--fill-strong) transparent;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px var(--pad) calc(var(--pad) + env(safe-area-inset-bottom));
  }

  /* In a phone's sheet: the sliders themselves, closer together. */
  .sheet .settings {
    gap: 6px;
  }

  .cards {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  /* A grouped card, as a step's (StepCard). */
  .card {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .card-head {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 44px;
    padding: 6px 10px 6px 14px;
    text-align: left;
    background: none;
    border-radius: 0;
  }

  /* In the heading face, as a step card's name (Phil, 2026-12-06). */
  .reading {
    display: grid;
    justify-items: center;
    gap: 10px;
    padding: 28px 0;
    color: var(--fg);
  }

  .card-name {
    font-family: var(--font-head);
    font-weight: 400;
  }

  .card-sum {
    flex: 1;
    min-width: 0;
    font-size: 0.85rem;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card.open .card-name {
    flex: 1;
  }

  .chev {
    display: inline-flex;
    color: var(--fg-dim);
    transition: transform 0.15s;
    transform: rotate(-90deg);
  }

  .card.open .chev {
    transform: none;
  }

  .card-body {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 0 14px 10px;
  }

  @media (prefers-reduced-motion: reduce) {
    .chev {
      transition: none;
    }
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .head .section-label {
    flex: 1;
  }

  .note {
    font-size: 0.85rem;
    color: var(--muted, inherit);
  }

  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  /* A curve set while its editor is closed (as Hue EQ's tabs). */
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

  /* The sensor's repairs: settings rows, as in Settings, under a hairline. */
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
     the white and black points;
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
