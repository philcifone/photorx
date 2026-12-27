<script lang="ts">
  import ApertureMotion from '../../components/ApertureMotion.svelte';
  // The Raw toolbox (D-62, Phil, 2026-12-04): the raw sensor's settings,
  // opened from the Raw card. It takes the steps' place in the panel, on a
  // phone as on a desktop, while the stage stays the editor's own: the
  // whole edit, steps included (Phil: a later step may lose highlights that
  // only the raw can bring back; switching steps off shows the raw alone),
  // sharp, zoomable, and held for the original as ever. Every move
  // re-renders it. Leaving always keeps the settings, as one undo step
  // (Phil, 2026-12-05: no Cancel; what is set here is never thrown away on
  // the way out): Done, or Escape. Reset, under the last card, is the raw
  // as the camera shot it; Undo after leaving takes the whole visit back.
  //
  // Its settings are five cards in the steps' style (docs/options/
  // raw-toolbox), each folding to a line saying what it changed; which are
  // open is remembered on the device. Every slider has a row of its own.
  //
  // - White balance: its key arms the pipette (PickPainter.svelte):
  //   slide on the photo to something neutral gray and let go.
  // - Curves: the Curves step's editor (D-67), a tone curve last in the
  //   raw's tone, at full precision, drawn over the raw's histogram before
  //   the curve. Folded, the card shows the curve in small.
  // - Detail: also Dehaze and the sensor's repairs, rebuilt highlights and
  //   the clipped areas shown.
  //
  // The steps' top row stays, Raw toolbox and Canvas: its Raw toolbox key,
  // now Done, is the way in and the way out, and the zoom, the lens and Crop
  // work here as there. The cards scroll under it.
  import type { Component } from 'svelte';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Focus from '@lucide/svelte/icons/focus';
  import Palette from '@lucide/svelte/icons/palette';
  import Pipette from '@lucide/svelte/icons/pipette';
  import Sun from '@lucide/svelte/icons/sun';
  import Thermometer from '@lucide/svelte/icons/thermometer';
  import CurveField from './CurveField.svelte';
  import CurvesIcon from './CurvesIcon.svelte';
  import PhotoTools from './PhotoTools.svelte';
  import RawCard from './RawCard.svelte';
  import RawSlider from './RawSlider.svelte';
  import { app } from '../lib/app.svelte';
  import { curveFn, parseCurve } from '../lib/curve';
  import type { RawSetting } from '../lib/types';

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

  type Card = 'white' | 'light' | 'curves' | 'color' | 'detail';
  const CARDS: { id: Card; name: string; icon: Component<any>; settings: RawSetting[] }[] = [
    { id: 'white', name: 'White balance', icon: Thermometer, settings: ['temperature', 'tint'] },
    { id: 'light', name: 'Light', icon: Sun, settings: ['exposure', 'highlights', 'shadows', 'whites', 'blacks'] },
    { id: 'curves', name: 'Curves', icon: CurvesIcon, settings: [] },
    { id: 'color', name: 'Color', icon: Palette, settings: ['vibrance', 'saturation'] },
    { id: 'detail', name: 'Detail', icon: Focus, settings: ['sharpen', 'noise', 'color_noise', 'dehaze'] },
  ];
  const OPEN_KEY = 'photorx.raw.open';
  /** The cards open: Light at first, then as left on this device. */
  let open = $state<Card[]>(readOpen());
  function readOpen(): Card[] {
    try {
      const v = JSON.parse(localStorage.getItem(OPEN_KEY) ?? 'null');
      if (Array.isArray(v)) return v.filter((g) => CARDS.some((x) => x.id === g));
    } catch {
      // Unreadable or private browsing: the first visit's.
    }
    return ['light'];
  }
  function fold(g: Card) {
    // The picker's key goes out of sight with its card, so the pipette goes too.
    if (g === 'white' && picking && open.includes(g)) app.togglePicker();
    open = open.includes(g) ? open.filter((x) => x !== g) : [...open, g];
    try {
      localStorage.setItem(OPEN_KEY, JSON.stringify(open));
    } catch {
      // Remembered for this visit only.
    }
  }

  /** A folded card's line: what it changed, or that it is as shot. */
  function summary(c: (typeof CARDS)[number]): string {
    const parts = c.settings
      .filter((k) => Math.abs(app.rawValue(k) - home(k)) > 1e-6)
      .map((k) => {
        const s = SPECS[k];
        const v = (s.format ?? String)(app.rawValue(k));
        // Their units say what these two are.
        return k === 'exposure' || k === 'temperature' ? v : `${s.label.toLowerCase()} ${v}`;
      });
    if (c.id === 'detail') {
      if (app.recipe.develop?.rebuild_highlights) parts.push('rebuilt');
      if (app.clipped.show) parts.push('clipped shown');
    }
    return parts.join(' · ') || 'As shot';
  }

  /** The curve in small, for its folded card: a path in a 30 by 20 box. */
  const mini = $derived.by(() => {
    const points = curve ? parseCurve(curve) : null;
    if (!points) return '';
    const f = curveFn(points);
    return Array.from({ length: 15 }, (_, i) => {
      const y = 19 - (f((i / 14) * 255) / 255) * 18;
      return `${i ? 'L' : 'M'}${i * 2 + 1},${y.toFixed(1)}`;
    }).join('');
  });

  function key(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest('input[type="text"], input[type="number"], textarea') && e.key !== 'Escape' && e.key !== 'Enter') return;
    if (e.key === 'Escape') {
      e.preventDefault();
      // Escape puts the pipette or the lens away first, then leaves,
      // keeping the settings as Done does.
      if (picking) app.togglePicker();
      else if (app.lens) app.closeLens();
      else app.applyRaw();
    } else if (e.key === 'Enter' && !picking && !t?.closest('button, .lens')) {
      e.preventDefault();
      app.applyRaw();
    } else if (e.key.toLowerCase() === 'z' && !e.repeat && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      app.toggleZoom();
    }
  }
</script>

<svelte:window onkeydown={key} />

<div class="tool" role="group" aria-label="Raw toolbox">
  <div class="head lip">
    <RawCard />
    <PhotoTools />
    {#if app.rawing?.note}<span class="note" role="status">{app.rawing.note}</span>{/if}
  </div>

  <div class="settings scroll-well">
    {#if !app.rawWhite}
      <!-- The raw is being read (it develops on the first touch, about two
           seconds): its settings start from the camera's, so they wait. -->
      <div class="reading" role="status">
        <ApertureMotion size={56} label="Reading the raw" />
        <span class="dim small">Reading the raw</span>
      </div>
    {:else}
      {#each CARDS as c (c.id)}
        {@const isOpen = open.includes(c.id)}
        <article class="card" class:open={isOpen}>
          <button class="card-head" onclick={() => fold(c.id)} aria-expanded={isOpen}>
            <span class="glyph"><c.icon size={18} strokeWidth={1.75} /></span>
            <span class="card-name">{c.name}</span>
            <span class="card-sum">
              {#if isOpen}{:else if c.id === 'curves' && mini}
                <svg viewBox="0 0 30 20" role="img" aria-label="Changed"><path d={mini} /></svg>
              {:else}{summary(c)}{/if}
            </span>
            <span class="chev"><ChevronDown size={18} strokeWidth={1.75} /></span>
          </button>
          {#if isOpen}
            <div class="card-body">
              {#if c.id === 'white'}
                <button
                  class="button gray"
                  class:on={picking}
                  onclick={() => app.togglePicker()}
                  aria-pressed={picking}
                  title="Pick a gray point: slide to something neutral gray and let go"
                  aria-label="Pick a gray point"
                >
                  <Pipette size={17} strokeWidth={1.75} />
                </button>
              {/if}
              {#each c.settings as k (k)}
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
              {/each}
              {#if c.id === 'curves'}
                <CurveField
                  uid="raw"
                  text={curve ?? '0:0/255:255'}
                  histogram={() => app.rawHistogram()}
                  oninput={(v) => app.setRawCurve(v)}
                  onchange={(v) => app.setRawCurve(v)}
                />
              {:else if c.id === 'detail'}
                <div class="repairs" role="group" aria-label="Highlights">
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
            </div>
          {/if}
        </article>
      {/each}
      <button class="plain reset" onclick={() => app.resetRaw()}>Reset</button>
    {/if}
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

  /* The steps' top row (StepStack's .top), in the very same place. */
  .head {
    flex: none;
    position: relative; /* over the settings that scroll under it */
    z-index: 2;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px;
    padding: 12px 24px 12px var(--pad);
    --under: var(--pane, var(--bg));
    background: var(--under);
  }

  .head :global(.col) {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .head :global(.col > .section-label) {
    margin: 0 4px;
  }

  .note {
    grid-column: 1 / -1;
    font-size: 0.85rem;
    color: var(--muted, inherit);
  }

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
    padding: 10px var(--pad) calc(var(--pad) + env(safe-area-inset-bottom));
  }

  .reading {
    display: grid;
    justify-items: center;
    gap: 10px;
    padding: 28px 0;
    color: var(--fg);
  }

  /* A grouped card, as a step's (StepCard). */
  .card {
    flex: none;
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .card-head {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    min-height: 44px;
    padding: 6px 10px 6px 14px;
    text-align: left;
    background: none;
    border-radius: 0;
  }

  .glyph {
    display: inline-flex;
    color: var(--accent);
  }

  /* In the heading face, as a step card's name (Phil, 2026-12-06). */
  .card-name {
    flex: none;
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

  .card-sum svg {
    width: 30px;
    height: 20px;
    vertical-align: middle;
  }

  .card-sum path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.75;
    stroke-linecap: round;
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
    padding: 0 14px 10px;
  }

  .gray {
    align-self: flex-start;
    min-height: 36px;
    margin: 2px 0 8px;
    padding: 4px 14px;
  }

  .gray :global(svg) {
    color: var(--accent);
  }

  /* Pressed in while the pipette is out, as every key that is on. */
  .gray.on {
    --face: color-mix(in srgb, var(--accent) 16%, var(--key));
  }

  /* The sensor's repairs: settings rows, as in Settings, under a hairline. */
  .repairs {
    display: flex;
    flex-direction: column;
    border-top: var(--hairline);
    margin-top: 6px;
    padding-top: 2px;
  }

  .option {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 48px;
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

  .reset {
    align-self: flex-start;
  }

  @media (prefers-reduced-motion: reduce) {
    .chev {
      transition: none;
    }
  }
</style>
