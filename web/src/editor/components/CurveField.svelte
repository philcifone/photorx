<script lang="ts">
  // The curve editor for the `curves` adjustment, as in Photoshop or
  // Lightroom: input runs left to right, output bottom to top. Every change
  // takes a deliberate gesture (Phil, 2026-11-28):
  //
  //   - tap the line to add a point on it, leaving the shape as it was;
  //     tap anywhere else in the box to add one there, bending the curve;
  //   - drag a point to move it (the ends too: pulling the first point up
  //     lifts the blacks);
  //   - double-tap a point to remove it;
  //   - hold a point to mark it with a ring. While any are marked, a tap on
  //     a point marks or unmarks it, the trash removes them all, and a tap
  //     on empty space clears the marks. With a mouse, shift-click marks.
  //
  // Only the points take the touch for themselves (touch-action: none on
  // their handles). A swipe that starts anywhere else in the box scrolls
  // the card as usual, and the browser's pointercancel says it was not a
  // tap; so scrolling past the editor no longer adds points.
  //
  // With `eq` it edits the `eq` effect's gain curve (0.5.0) the same way,
  // with other axes: across, the size of detail (broad at the left, fine at
  // the right); up, gain, with no change along the middle. Its ends stay at
  // the edges and move only up and down, and there is no histogram.
  //
  // With `hue` (photoRx D-67) it edits one of the Hue curves step's three
  // curves: across, the hue circle (a ramp of the hues runs under it); up,
  // the change, none along the middle. The two ends are the same color, so
  // they move together, and the line wraps round from the last point to
  // the first. Its Neutrals curves (temperature, tint) run across the
  // brightness instead, black to white, without wrapping. Either way the
  // box is wide (the card's full width, about half as tall), so the colors
  // across have room (Phil, 2026-12-05: "the color fields are too narrow").
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import {
    curveFn,
    eqDb,
    eqSize,
    formatCurve,
    formatDb,
    formatSize,
    hueChange,
    hueSwatch,
    neutralSwatch,
    parseCurve,
    periodicFn,
    withPoint,
    withoutPoints,
    type CurvePoint,
    type HueCurve,
  } from '../lib/curve';
  import { app } from '../lib/app.svelte';
  import type { Histogram } from '../lib/api';
  import { countsFor, histogramPath } from '../lib/histogram';

  let {
    uid,
    text,
    eq = false,
    hue,
    oninput,
    onchange,
  }: {
    /** The step, for its histogram and channel. */
    uid: string;
    text: string;
    /** The `eq` effect's gain curve rather than a tone curve. */
    eq?: boolean;
    /** One of the hue curves rather than a tone curve. */
    hue?: HueCurve;
    /** Live change while dragging. */
    oninput: (v: string) => void;
    /** A finished change, recorded in history. */
    onchange: (v: string) => void;
  } = $props();

  /** Flat along the middle when nothing changes (eq, hue), with ends
   *  that stay at the edges; a diagonal otherwise. */
  const flat = $derived(eq || !!hue);
  /** Round the hue circle (hue, saturation, brightness), not along the
   *  brightness (the Neutrals curves). */
  const round = $derived(hue === 'hue' || hue === 'saturation' || hue === 'brightness');
  /** How the line runs through the points: one round the circle wraps. */
  const draw = $derived(round ? periodicFn : curveFn);
  /** The box's height in curve units: a hue curve's box is wide and low. */
  const VH = $derived(hue ? 120 : 255);
  /** A height on the curve (0..255, up) as drawn (down from the top). */
  const sy = (v: number) => ((255 - v) * VH) / 255;
  /** The curve that changes nothing: a diagonal, or a flat middle. */
  const IDENTITY: CurvePoint[] = $derived(
    flat
      ? [
          [0, 128],
          [255, 128],
        ]
      : [
          [0, 0],
          [255, 255],
        ],
  );
  const points = $derived(parseCurve(text) ?? IDENTITY);
  /** Vertical lines in eighths; horizontal ones too, or for eq every 6 dB
   * (32 steps), stronger every 12. */
  const VGRID = [1, 2, 3, 4, 5, 6, 7].map((k) => ({ at: (k * 255) / 8, major: k % 2 === 0 }));
  const HGRID = $derived(
    flat ? [1, 2, 3, 5, 6, 7].map((k) => ({ at: k * 32, major: k % 2 === 0 })) : VGRID,
  );

  /** The current point: filled, its numbers shown. */
  let selected = $state(-1);
  const sel = $derived(selected >= 0 && selected < points.length ? points[selected] : null);
  /** Points marked by holding them, for the trash. */
  let marked = $state<number[]>([]);
  /** Marks still in range (an undo can take points away under them). */
  const marks = $derived(marked.filter((i) => i < points.length));
  /** The point under a finger right now. */
  let pressed = $state(-1);

  /** The curve as an SVG path, sampled every two input steps. */
  const path = $derived.by(() => {
    const f = draw(points);
    let d = '';
    for (let x = 0; x <= 256; x += 2) {
      const xi = Math.min(x, 255);
      d += `${d ? 'L' : 'M'}${xi},${sy(f(xi)).toFixed(2)}`;
    }
    return d;
  });

  // The histogram of the picture reaching this step, behind the curve, as
  // in Photoshop: refreshed a moment after each new preview, since the
  // steps before this one may have changed it.
  let hist = $state<Histogram | null>(null);
  let histTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    void app.imageRevision;
    void app.doc?.id;
    clearTimeout(histTimer);
    // A gain against size, or a change by hue, has nothing for a
    // histogram to show.
    if (flat) return;
    histTimer = setTimeout(async () => {
      hist = await app.histogram(uid);
    }, 250);
    return () => clearTimeout(histTimer);
  });

  const channel = $derived(app.step(uid)?.params.channel ?? 'rgb');
  /** The histogram as a filled shape under a 255 x 255 box. */
  const histPath = $derived(hist ? histogramPath(countsFor(hist, channel), 255) : '');

  let box: HTMLDivElement;
  let svg: SVGSVGElement;

  // The view box has a margin, so points at the edges are not cut off.
  const PAD = 6;
  const SPAN = 255 + 2 * PAD;
  /** A point's place in the box, in percent across and down, for its handle. */
  const left = (x: number) => ((x + PAD) / SPAN) * 100;
  const top = (y: number) => ((sy(y) + PAD) / (VH + 2 * PAD)) * 100;

  /** How far a press may wander, in screen pixels, and still be a tap. */
  const SLOP = 6;
  /** How long a hold takes to mark a point. */
  const HOLD_MS = 450;
  /** How close two taps on one point must be to remove it. */
  const DOUBLE_MS = 350;

  /** The press in progress: on point `i`, or on empty space (-1). */
  let press: { id: number; i: number; x: number; y: number; moved: boolean; held: boolean; changed: boolean } | null =
    null;
  let holdTimer: ReturnType<typeof setTimeout> | undefined;
  /** The last tap on a point, to spot a double tap. */
  let lastTap = { i: -1, t: 0 };

  /**
   * A pointer position in curve units, 0..255 each way. The SVG's own
   * screen transform maps it, so letterboxing inside a box that is not
   * quite square cannot shift it.
   */
  function at(e: PointerEvent): CurvePoint {
    const m = svg.getScreenCTM();
    const q = m ? new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse()) : { x: 0, y: 255 };
    return [Math.min(255, Math.max(0, q.x)), Math.min(255, Math.max(0, 255 - (q.y * 255) / VH))];
  }

  function down(e: PointerEvent) {
    // One finger at a time; a second is ignored.
    if (press || e.button !== 0) return;
    const handle = (e.target as Element).closest<HTMLElement>('[data-i]');
    const i = handle ? Number(handle.dataset.i) : -1;
    press = { id: e.pointerId, i, x: e.clientX, y: e.clientY, moved: false, held: false, changed: false };
    // Empty space: only a tap in waiting. The browser may still scroll.
    if (i < 0) return;
    e.preventDefault();
    box.setPointerCapture(e.pointerId);
    pressed = i;
    clearTimeout(holdTimer);
    holdTimer = setTimeout(() => {
      if (!press || press.moved) return;
      press.held = true;
      toggleMark(press.i);
      navigator.vibrate?.(10);
    }, HOLD_MS);
  }

  function move(e: PointerEvent) {
    if (!press || e.pointerId !== press.id) return;
    if (!press.moved && Math.hypot(e.clientX - press.x, e.clientY - press.y) < SLOP) return;
    press.moved = true;
    clearTimeout(holdTimer);
    // Empty space: no longer a tap. A hold that marked a point stays a mark.
    if (press.i < 0 || press.held) return;
    const [x, y] = at(e);
    const i = press.i;
    const pts = points.map((q) => [...q] as CurvePoint);
    // Inputs keep rising: a point stays strictly between its neighbors.
    // An eq or hue curve's ends stay at the edges.
    const last = pts.length - 1;
    const end = flat && (i === 0 || i === last);
    const lo = end ? pts[i][0] : i > 0 ? pts[i - 1][0] + 1 : 0;
    const hi = end ? pts[i][0] : i < last ? pts[i + 1][0] - 1 : 255;
    pts[i] = [Math.min(hi, Math.max(lo, Math.round(x))), Math.round(y)];
    // A hue curve's ends are one color: they move together.
    if (round && end && pts[0][0] === 0 && pts[last][0] === 255) {
      pts[0][1] = pts[last][1] = Math.round(y);
    }
    const v = formatCurve(pts);
    if (v !== text) {
      press.changed = true;
      selected = i;
      oninput(v);
    }
  }

  /** The press ends; `e` is null when the browser took it (a scroll). */
  function end(e: PointerEvent | null) {
    if (!press || (e && e.pointerId !== press.id)) return;
    const { i, moved, held, changed } = press;
    press = null;
    pressed = -1;
    clearTimeout(holdTimer);
    if (changed) onchange(text);
    if (!e || moved || held) return;
    if (i < 0) tapEmpty(at(e));
    else tapPoint(i, e.shiftKey);
  }

  function tapEmpty(p: CurvePoint) {
    lastTap = { i: -1, t: 0 };
    // With points marked, a tap away clears them, and adds nothing.
    if (marks.length) {
      marked = [];
      return;
    }
    const r = withPoint(points, p, 14, draw);
    if (!r) return;
    selected = r.index;
    onchange(formatCurve(r.pts));
  }

  function tapPoint(i: number, shift: boolean) {
    if (shift || marks.length) {
      toggleMark(i);
      return;
    }
    const now = performance.now();
    if (lastTap.i === i && now - lastTap.t < DOUBLE_MS) {
      lastTap = { i: -1, t: 0 };
      remove([i]);
      return;
    }
    lastTap = { i, t: now };
    selected = i;
  }

  function toggleMark(i: number) {
    marked = marks.includes(i) ? marks.filter((m) => m !== i) : [...marks, i];
  }

  /** The hue ramp under a hue curve: a stop every 30 degrees. */
  const RAMP = Array.from({ length: 13 }, (_, k) => `${hueSwatch((k * 255) / 12)} ${((k / 12) * 100).toFixed(2)}%`).join(', ');
  /** What up and down do, for the line under a hue curve. */
  const HINT: Record<HueCurve, string> = {
    hue: 'Up turns it one way round, down the other.',
    saturation: 'Up is more colorful, down less.',
    brightness: 'Up is lighter, down darker.',
    temperature: 'Up warms the grays there, down cools them.',
    tint: 'Up turns the grays there magenta, down green.',
  };

  /** Points that may go: any, but for eq and hue not the ends. */
  const removable = (idxs: number[]) => (flat ? idxs.filter((i) => i > 0 && i < points.length - 1) : idxs);

  /** Remove points, keeping two at least. */
  function remove(idxs: number[]) {
    idxs = removable(idxs);
    if (!idxs.length) return;
    const left = withoutPoints(points, idxs);
    if (!left) return;
    onchange(formatCurve(left));
    selected = -1;
    marked = [];
  }

  /** What the trash takes: the marked points, else the current one. */
  const doomed = $derived(removable(marks.length ? marks : sel ? [selected] : []));
</script>

<div class="curve">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="box"
    class:wide={!!hue}
    style:aspect-ratio={hue ? `${SPAN} / ${VH + 2 * PAD}` : undefined}
    class:grabbing={pressed >= 0}
    bind:this={box}
    role="application"
    aria-label="{eq
      ? 'Gain by size of detail'
      : hue
        ? `${hue[0].toUpperCase()}${hue.slice(1)} ${round ? 'by hue' : 'of the grays by brightness'}`
        : 'Tone curve'}: tap to add a point; drag one to move it, double-tap to remove it, hold to mark several"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={end}
    onpointercancel={() => end(null)}
    oncontextmenu={(e) => e.preventDefault()}
  >
    <svg bind:this={svg} viewBox="{-PAD} {-PAD} {SPAN} {VH + 2 * PAD}" aria-hidden="true">
      <rect class="bg" x="0" y="0" width="255" height={VH} rx="6" />
      {#if histPath}<path class="hist {channel}" d={histPath} />{/if}
      <!-- A grid to read the curve by, in eighths with stronger quarters.
           Only to look at: points do not snap to it. -->
      {#each VGRID as g (g.at)}
        <line class="grid" class:major={g.major} x1={g.at} y1="0" x2={g.at} y2={VH} />
      {/each}
      {#each HGRID as g (g.at)}
        <line class="grid" class:major={g.major} x1="0" y1={sy(g.at)} x2="255" y2={sy(g.at)} />
      {/each}
      {#if flat}
        <line class="diag" x1="0" y1={sy(128)} x2="255" y2={sy(128)} />
      {:else}
        <line class="diag" x1="0" y1="255" x2="255" y2="0" />
      {/if}
      <path class="line" d={path} />
      {#each points as [x, y], i (i)}
        {#if marks.includes(i)}<circle class="ring" cx={x} cy={sy(y)} r="11" />{/if}
        <circle
          class="pt"
          class:on={i === selected}
          cx={x}
          cy={sy(y)}
          r={i === pressed ? 7.5 : i === selected ? 7 : 5.5}
        />
      {/each}
    </svg>
    <!-- A fingertip-sized handle over each point: the only places that keep
         the touch from scrolling. -->
    {#each points as [x, y], i (i)}
      <div class="handle" data-i={i} style:left="{left(x)}%" style:top="{top(y)}%"></div>
    {/each}
  </div>
  {#if hue}
    <!-- Which color is where: the hues across, as the curve reads them. -->
    <div class="ramp" style:--pad="{(PAD / SPAN) * 100}%" aria-hidden="true">
      <div style:background="linear-gradient(to right, {round ? RAMP : 'oklab(0 0 0), oklab(1 0 0)'})"></div>
    </div>
  {/if}
  <div class="info">
    {#if marks.length}
      <span class="v">{marks.length}</span>
      <span class="dim">marked</span>
    {:else if sel && hue}
      <span
        class="swatch"
        style:background={hue === 'temperature' || hue === 'tint' ? neutralSwatch(hue, sel[0], sel[1]) : hueSwatch(sel[0])}
      ></span>
      <span class="v">{hueChange(hue, sel[1])}</span>
    {:else if sel && eq}
      <span class="dim">Size</span> <span class="v">{formatSize(eqSize(sel[0]))} px</span>
      <span class="dim">Gain</span> <span class="v">{formatDb(eqDb(sel[1]))} dB</span>
    {:else if sel}
      <span class="dim">In</span> <span class="v">{sel[0]}</span>
      <span class="dim">Out</span> <span class="v">{sel[1]}</span>
    {:else if eq}
      <span class="dim">Broad at the left, fine at the right. Up boosts, down cuts.</span>
    {:else if hue}
      <span class="dim">{round ? 'Tap the line where a color sits, then drag.' : 'Tap the line at a brightness, then drag.'} {HINT[hue]}</span>
    {:else}
      <span class="dim">Tap to add a point. Double-tap one to remove it; hold to mark several.</span>
    {/if}
    {#if doomed.length}
      <span class="grow"></span>
      <button
        class="icon"
        onclick={() => remove(doomed)}
        disabled={points.length - doomed.length < 2}
        aria-label={doomed.length > 1 ? 'Remove the marked points' : 'Remove this point'}
        title={doomed.length > 1 ? 'Remove the marked points' : 'Remove this point'}
      >
        <Trash2 size={17} strokeWidth={1.75} />
      </button>
    {/if}
  </div>
</div>

<style>
  .curve {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  /* A little smaller than the card, so the editor and its row of numbers
     fit on a phone's half-height sheet (Phil, 2026-11-28). */
  .box {
    position: relative;
    width: min(100%, 256px);
    aspect-ratio: 1;
    align-self: center;
    /* Scrolls and pinches as the page does; only the handles opt out. */
    touch-action: manipulation;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    cursor: crosshair;
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .handle {
    position: absolute;
    width: 30px;
    height: 30px;
    margin: -15px 0 0 -15px;
    border-radius: 50%;
    touch-action: none;
    cursor: grab;
  }

  .box.grabbing,
  .box.grabbing .handle {
    cursor: grabbing;
  }

  .bg {
    fill: var(--fill);
  }

  /* The dim text color, not the hairline one: hairlines are tuned to
     barely show against a card, and the curve's fill is close to it. */
  .grid {
    stroke: var(--fg-dim);
    stroke-width: 0.6;
    opacity: 0.3;
  }

  .grid.major {
    stroke-width: 0.9;
    opacity: 0.5;
  }

  .hist {
    fill: var(--fg-dim);
    opacity: 0.22;
  }

  /* Muted Gruvbox for one channel. */
  .hist.red {
    fill: #cc241d;
  }

  .hist.green {
    fill: #98971a;
  }

  .hist.blue {
    fill: #458588;
  }

  .diag {
    stroke: var(--fg-dim);
    stroke-width: 0.75;
    stroke-dasharray: 3 4;
    opacity: 0.6;
  }

  .line {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2.25;
    stroke-linejoin: round;
  }

  .pt {
    fill: var(--card);
    stroke: var(--accent);
    stroke-width: 2;
  }

  .pt.on {
    fill: var(--accent);
  }

  /* A marked point's ring. */
  .ring {
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.5;
    animation: ring-in 0.15s ease-out;
  }

  @keyframes ring-in {
    from {
      opacity: 0;
    }
  }

  /* A hue curve's box: the card's full width, its aspect set inline. */
  .box.wide {
    width: 100%;
  }

  /* The ramp spans the curve's own width, inside the box's margin. */
  .ramp {
    width: 100%;
    align-self: center;
    margin-top: -4px;
  }

  .ramp div {
    height: 10px;
    margin: 0 var(--pad);
    border-radius: 5px;
  }

  .swatch {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.15);
  }

  .info {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 36px;
    font-size: 0.85rem;
  }

  .v {
    font-variant-numeric: tabular-nums;
    min-width: 2.2em;
  }

  .grow {
    flex: 1;
  }

  @media (prefers-reduced-motion: reduce) {
    .ring {
      animation: none;
    }
  }
</style>
