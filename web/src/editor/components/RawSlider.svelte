<script lang="ts">
  // A Raw sensor setting as the editor's plain slider (Phil, 2026-12-05:
  // "switch to plain sliders but save the tick marks"). It takes the same
  // settings as the tick-mark dial (Ruler.svelte, still used by the crop
  // screen), so RawTool can go back to the dials by changing one line.
  // `tick` and `major` are the dial's and are ignored here.
  //
  // On one line: the name, the slider, the value. The name and the value
  // have fixed widths, the longest's ("Temperature", "+0.35 EV"), so the
  // sliders line up from card to card and do not move as a value changes.
  //
  // - drag, or double tap for the resting value (the camera's own white
  //   balance, 0 for the rest), with a light snap onto it, as every slider
  // - arrow keys by one step, Shift + arrow by ten, Home to rest
  // - `log`: positions spread by ratio rather than difference, for the
  //   temperature, where 2000 to 3000 K is as big a change as 10000 to
  //   15000 K; daylight (5500 K) then sits near the middle
  import RangeInput from './RangeInput.svelte';
  import { SLIDER_STEPS } from 'rx-ui/slider';

  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    /** The smallest change. */
    step: number;
    /** The dial's tick spacing (unused here). */
    tick?: number;
    major?: number;
    format?: (v: number) => string;
    /** Where it rests: double tap and Home go here. */
    home?: number;
    /** A ratio scale (see the comment above). */
    log?: boolean;
    onchange: (v: number) => void;
  }
  let { label, value, min, max, step, format = (v) => String(v), home = 0, log = false, onchange }: Props =
    $props();

  const clamp = (v: number) => Math.min(max, Math.max(min, v));
  /** Decimals in the step (0.05 has two), so sums like 0.1 + 0.2 come out clean. */
  const digits = $derived((String(step).split('.')[1] ?? '').length);
  const round = (v: number) => Number((Math.round(clamp(v) / step) * step).toFixed(digits));

  const toPos = (v: number) =>
    log
      ? (Math.log(clamp(v) / min) / Math.log(max / min)) * SLIDER_STEPS
      : ((clamp(v) - min) / (max - min)) * SLIDER_STEPS;
  const fromPos = (p: number) =>
    log ? min * Math.pow(max / min, p / SLIDER_STEPS) : min + (p / SLIDER_STEPS) * (max - min);

  function set(v: number) {
    if (v !== value) onchange(v);
  }

  function key(e: KeyboardEvent) {
    const by = e.shiftKey ? 10 * step : step;
    let next: number | null = null;
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next = round(value + by);
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next = round(value - by);
    else if (e.key === 'Home') next = home;
    if (next === null) return;
    e.preventDefault();
    set(next);
  }
</script>

<div class="raw-slider">
  <span class="name">{label}</span>
  <RangeInput
    pos={toPos(value)}
    defaultPos={toPos(home)}
    {label}
    valuetext={format(value)}
    oninput={(p) => set(Math.abs(p - toPos(home)) < 0.5 ? home : round(fromPos(p)))}
    onchange={() => {}}
    onreset={() => set(home)}
    onkeydown={key}
  />
  <span class="value" class:zero={value === home}>{format(value)}</span>
</div>

<style>
  .raw-slider {
    display: grid;
    grid-template-columns: 5.9em minmax(0, 1fr) 4.3em;
    align-items: center;
    gap: 8px;
    min-width: 0;
    min-height: 36px;
    font-size: 0.85rem;
  }

  /* As the dial's readout: the name dim, the value bright when set. */
  .name,
  .value.zero {
    color: var(--fg-dim);
  }

  .value {
    text-align: right;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
