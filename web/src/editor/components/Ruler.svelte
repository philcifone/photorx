<script lang="ts">
  // A ruler dial (D-58), as in Photos' straighten: a strip of ticks slides
  // under a fixed needle as you drag it, the value above. Made for fine,
  // repeated nudges:
  // - drag (finger or mouse) to slide; a gentle stop at zero, which the
  //   value settles into when passing close (and a tick of vibration where
  //   the phone has it: Android; iOS Safari has none)
  // - the wheel or a trackpad slides it too
  // - double tap, or Home, back to zero
  // - arrow keys by one step, Shift + arrow by ten
  //
  // photoRx's own: glitchRx has no dial yet. Generic, so glitchRx can take
  // it with the crop screen's geometry modes.

  interface Props {
    /** The setting's name, for the readout and screen readers. */
    label: string;
    value: number;
    min: number;
    max: number;
    /** The smallest change (0.1 for an angle, 1 for a tilt). */
    step: number;
    /** Units between two ticks, and every how many ticks a long one. */
    tick: number;
    major: number;
    /** How the readout writes the value. */
    format?: (v: number) => string;
    /** Where it rests: the detent, double tap and Home go here (0 unless
     *  said; a raw's temperature rests at the camera's own). */
    home?: number;
    onchange: (v: number) => void;
  }
  let { label, value, min, max, step, tick, major, format = (v) => String(v), home = 0, onchange }: Props = $props();

  /** Screen pixels between ticks: a finger moves a step at a time. */
  const GAP = 12;
  const perPx = $derived(tick / GAP);
  /** How close to zero a slide is caught by it, in units. */
  const DETENT = $derived(step * 3);

  const ticks = $derived.by(() => {
    const out: { at: number; long: boolean }[] = [];
    const n = Math.round((max - min) / tick);
    for (let i = 0; i <= n; i++) {
      const v = min + i * tick;
      out.push({ at: (v - min) / tick, long: Math.round(v / tick) % major === 0 });
    }
    return out;
  });
  const width = $derived(((max - min) / tick) * GAP);
  /** The strip's shift: the value under the needle in the middle. */
  const shift = $derived(-((value - min) / tick) * GAP);

  const round = (v: number) => Math.round(v / step) * step;
  const clamp = (v: number) => Math.min(max, Math.max(min, v));

  /** Set a value (while dragging, caught by zero when close), and buzz
   *  once on arriving at zero. Keys and the wheel reach every step. */
  function set(v: number, snap = false) {
    // Home itself is kept exactly, even off the steps (a camera's 4924 K).
    let next = v === home ? home : clamp(round(v));
    if (snap && Math.abs(next - home) < DETENT) next = home;
    // Tidy floating point: 0.30000000000000004 -> 0.3.
    next = Number(next.toFixed(6));
    if (next === value) return;
    if (next === home && value !== home) navigator.vibrate?.(4);
    onchange(next);
  }

  let drag: { x: number; v: number; id: number } | null = null;
  let lastTap = 0;

  function down(e: PointerEvent) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { x: e.clientX, v: value, id: e.pointerId };
    const now = performance.now();
    if (now - lastTap < 300) set(home);
    lastTap = now;
  }

  function move(e: PointerEvent) {
    if (!drag || e.pointerId !== drag.id) return;
    // Dragging left brings larger values under the needle.
    const raw = drag.v - (e.clientX - drag.x) * perPx;
    // Leaving home takes a little more push than arriving: the stop.
    if (drag.v === home && Math.abs(raw - home) < DETENT) return;
    set(raw, true);
  }

  function up(e: PointerEvent) {
    if (drag && e.pointerId === drag.id) drag = null;
  }

  function wheel(e: WheelEvent) {
    e.preventDefault();
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    set(value + d * perPx * 0.5);
  }

  function key(e: KeyboardEvent) {
    const by = e.shiftKey ? step * 10 : step;
    if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') set(value - by);
    else if (e.key === 'ArrowRight' || e.key === 'ArrowUp') set(value + by);
    else if (e.key === 'Home') set(home);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  // The wheel must be able to cancel scrolling: Svelte adds it passive.
  function wheelable(node: HTMLElement) {
    node.addEventListener('wheel', wheel, { passive: false });
    return { destroy: () => node.removeEventListener('wheel', wheel) };
  }
</script>

<div class="ruler">
  <span class="readout" class:zero={value === home}>{label} <b>{format(value)}</b></span>
  <div
    class="track"
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuemin={min}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={format(value)}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onkeydown={key}
    use:wheelable
  >
    <svg class="strip" width={width + 2} height="28" style:transform="translateX({shift}px)" aria-hidden="true">
      {#each ticks as t (t.at)}
        <line x1={t.at * GAP + 1} x2={t.at * GAP + 1} y1={t.long ? 6 : 12} y2="26" class:long={t.long} />
      {/each}
    </svg>
    <span class="needle" aria-hidden="true"></span>
  </div>
</div>

<style>
  .ruler {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }

  .readout {
    font-size: 0.8rem;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .readout b {
    color: var(--fg);
    font-weight: 500;
  }

  .readout.zero b {
    color: var(--fg-dim);
  }

  .track {
    position: relative;
    width: 100%;
    height: 32px;
    overflow: hidden;
    touch-action: none;
    cursor: ew-resize;
    border-radius: var(--radius);
    /* The ends fade, as a dial curving away. */
    mask-image: linear-gradient(90deg, transparent, #000 22%, #000 78%, transparent);
    -webkit-mask-image: linear-gradient(90deg, transparent, #000 22%, #000 78%, transparent);
  }

  .track:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  /* The strip starts at the middle, so its zero shift puts min under the needle. */
  .strip {
    position: absolute;
    left: 50%;
    top: 2px;
    margin-left: -1px;
    /* A small ease: each step slides rather than jumps. */
    transition: transform 60ms ease-out;
  }

  line {
    stroke: var(--fg-dim);
    stroke-width: 1;
    opacity: 0.55;
  }

  line.long {
    stroke: var(--fg);
    stroke-width: 1.5;
    opacity: 0.8;
  }

  .needle {
    position: absolute;
    left: 50%;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    border-radius: 1px;
    background: var(--accent);
    pointer-events: none;
  }
</style>
