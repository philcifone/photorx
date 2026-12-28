<!-- RX-UI: the curve editor, also in glitchRx, drifted. -->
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
  // With `hue` (photoRx D-67) it edits one of Hue EQ's three
  // curves: across, the hue circle (a ramp of the hues runs under it); up,
  // the change, none along the middle. The two ends are the same color, so
  // they move together, and the line wraps round from the last point to
  // the first. Neutrals EQ's curves (temperature, tint) run across the
  // brightness instead, black to white, without wrapping. Either way the
  // box is wide (the card's full width, about half as tall), so the colors
  // across have room (Phil, 2026-12-05: "the color fields are too narrow").
  //
  // With `dots` (Print, Gray Mix; lib/dots.ts) the points are given and stay
  // put: they go up and down only. A tap beside them sends the nearest one
  // there, a double tap puts one back, and there is nothing to add or remove.
  import type { Snippet } from 'svelte';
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
    zoneGray,
    zoneStops,
    zoneUnder,
    detailShare,
    parseCurve,
    periodicFn,
    withPoint,
    withoutPoints,
    type CurvePoint,
    type HueCurve,
  } from '../lib/curve';
  import { app } from '../lib/app.svelte';
  import { dotsOf, nearestDot, withDot, type DotScale } from '../lib/dots';
  import type { Histogram } from '../lib/api';
  import { countsFor, histogramPath } from '../lib/histogram';

  let {
    uid,
    text,
    eq = false,
    hue,
    dots,
    lit = null,
    histogram,
    channel = 'rgb',
    ghosts = [],
    keys,
    oninput,
    onchange,
  }: {
    /** The step, for its histogram. */
    uid: string;
    text: string;
    /** The `eq` effect's gain curve rather than a tone curve. */
    eq?: boolean;
    /** One of the hue curves rather than a tone curve. */
    hue?: HueCurve;
    /** A curve whose dots stay put. */
    dots?: DotScale;
    /** With `dots`: the one under the finger on the photo. */
    lit?: number | null;
    /** Where the histogram comes from, if not the step's input (the Raw
     *  screen's curve: the raw before its curve). */
    histogram?: () => Promise<Histogram | null>;
    /** Which channel's histogram shows behind the curve (Curves' open tab). */
    channel?: string;
    /** The step's other changed curves, drawn faintly behind this one
     *  (Curves' tabs, option 4B, as glitchRx 0.11.0's); only this one
     *  takes touches. */
    ghosts?: { text: string; channel: string }[];
    /** With `dots`: the card's keys (the map, the pipette), at the end of
     *  the line under the curve. */
    keys?: Snippet;
    /** Live change while dragging. */
    oninput: (v: string) => void;
    /** A finished change, recorded in history. */
    onchange: (v: string) => void;
  } = $props();

  /** Flat along the middle when nothing changes (eq, hue), with ends
   *  that stay at the edges; a diagonal otherwise. */
  const flat = $derived(eq || !!hue || !!dots);
  /** The card's full width, about half as tall. */
  const wide = $derived(!!hue || !!dots);
  /** Round the hue circle (hue, saturation, brightness), not along the
   *  brightness (Neutrals EQ's curves). */
  const round = $derived(!!dots?.round || hue === 'hue' || hue === 'saturation' || hue === 'brightness');
  /** How the line runs through the points: one round the circle wraps. */
  const draw = $derived(round ? periodicFn : curveFn);
  /** The box's height in curve units: a hue curve's box is wide and low. */
  const VH = $derived(wide ? 120 : 255);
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
  const points = $derived(dots ? dotsOf(text, dots) : (parseCurve(text) ?? IDENTITY));
  /** Vertical lines in eighths; horizontal ones too, or for eq every 6 dB
   * (32 steps), stronger every 12. */
  const EIGHTHS = [1, 2, 3, 4, 5, 6, 7].map((k) => ({ at: (k * 255) / 8, major: k % 2 === 0 }));
  /** Dots that stay put stand on lines of their own. */
  const VGRID = $derived(dots ? dots.at.map((at) => ({ at, major: false })) : EIGHTHS);
  const HGRID = $derived(
    flat ? [1, 2, 3, 5, 6, 7].map((k) => ({ at: k * 32, major: k % 2 === 0 })) : EIGHTHS,
  );

  /** The current point: filled, its numbers shown. */
  let selected = $state(-1);
  // Dragged on the photo, a dot is the current one here too.
  $effect(() => {
    if (lit !== null) selected = lit;
  });
  const sel = $derived(selected >= 0 && selected < points.length ? points[selected] : null);
  /** Points marked by holding them, for the trash. */
  let marked = $state<number[]>([]);
  /** Marks still in range (an undo can take points away under them). */
  const marks = $derived(marked.filter((i) => i < points.length));
  /** The point under a finger right now. */
  let pressed = $state(-1);

  /** A curve as an SVG path, sampled every two input steps. */
  function pathOf(pts: CurvePoint[]): string {
    const f = draw(pts);
    let d = '';
    for (let x = 0; x <= 256; x += 2) {
      const xi = Math.min(x, 255);
      d += `${d ? 'L' : 'M'}${xi},${sy(f(xi)).toFixed(2)}`;
    }
    return d;
  }
  const path = $derived(pathOf(points));
  /** The other changed curves, as faint paths in their channel's color. */
  const ghostPaths = $derived(
    ghosts.flatMap((g) => {
      const pts = parseCurve(g.text);
      return pts ? [{ d: pathOf(pts), channel: g.channel }] : [];
    }),
  );

  // The histogram of the picture reaching this step, behind the curve, as
  // in Photoshop: refreshed a moment after each new preview, since the
  // steps before this one may have changed it.
  let hist = $state<Histogram | null>(null);
  let histTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    void app.imageRevision;
    void app.doc?.id;
    clearTimeout(histTimer);
    // A gain against size has nothing for a histogram to show; a hue
    // curve shows the photo's colors instead (D-67).
    if (eq) return;
    histTimer = setTimeout(async () => {
      // The photo's colors for the Hue EQ and Neutrals EQ curves, its zones for
      // Zone EQ; Detail EQ has only the brightness behind it.
      const colors = dots ? dots.spread === 'hues' : !!hue && hue !== 'zones' && hue !== 'detail';
      const zones = hue === 'zones' || dots?.spread === 'zones';
      hist = await (histogram ? histogram() : app.histogram(uid, colors, zones));
    }, 250);
    return () => clearTimeout(histTimer);
  });

  /** The histogram as a filled shape under a 255 x 255 box. */
  const histPath = $derived(hist && !flat ? histogramPath(countsFor(hist, channel), 255) : '');

  // photoRx, Hue EQ and Neutrals EQ (D-67): the photo's own colors behind the curve, a
  // soft hill at each hue (or, for Neutrals EQ, each brightness of its grays)
  // filled with the colors themselves, so the curve says where the photo's
  // greens actually sit. Square roots, so a little of a color still shows
  // beside a lot of another.
  const spreadPath = $derived.by(() => {
    const v = !wide ? undefined : round ? hist?.hues : hue === 'zones' || dots ? hist?.zones : hist?.grays;
    if (!v?.length) return '';
    const n = v.length;
    const at = (i: number) => (round ? v[(i + n) % n] : v[Math.min(n - 1, Math.max(0, i))]);
    // A little smoothing over neighbors, round the circle for hues.
    const soft = v.map((_, i) => Math.sqrt((at(i - 1) + 2 * at(i) + at(i + 1)) / 4));
    const top = Math.max(...soft);
    if (!top) return '';
    const yOf = (k: number) => VH - (k / top) * VH * 0.85;
    // Each bin at its middle; the ends meet the edges (wrapping for hues).
    const edge = round ? (soft[0] + soft[n - 1]) / 2 : null;
    let d = `M0,${VH}L0,${yOf(edge ?? soft[0]).toFixed(1)}`;
    soft.forEach((k, i) => (d += `L${(((i + 0.5) * 255) / n).toFixed(1)},${yOf(k).toFixed(1)}`));
    return `${d}L255,${yOf(edge ?? soft[n - 1]).toFixed(1)}L255,${VH}Z`;
  });
  /** An id for this editor's gradients (several may be on the page). */
  const gid = $derived(`cf-${uid}-${hue ?? (dots ? 'dots' : 'tone')}`);
  /** Up the left side of a Neutrals EQ curve, what up and down mean. */
  const GUIDE: Record<'temperature' | 'tint' | 'zones', [string, string]> = {
    temperature: ['oklch(0.68 0.13 250)', 'oklch(0.78 0.13 70)'],
    tint: ['oklch(0.7 0.14 150)', 'oklch(0.68 0.15 330)'],
    // Zone EQ: darker below, brighter above.
    zones: ['oklch(0.3 0 0)', 'oklch(0.97 0 0)'],
  };
  /** The curve has a guide up its side (Neutrals EQ, Zone EQ). */
  const guide = $derived(hue === 'temperature' || hue === 'tint' || hue === 'zones' ? GUIDE[hue] : null);

  // Where the color last picked on the photo sits, marked, with its point
  // chosen so its numbers show.
  const marker = $derived(
    app.colorPicked && app.colorPicked.uid === uid && app.colorPicked.curve === hue ? app.colorPicked : null,
  );
  $effect(() => {
    const m = marker;
    if (!m) return;
    const i = points.findIndex(([x]) => Math.abs(x - m.x) <= 3);
    if (i >= 0) selected = i;
  });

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
    if (dots) return; // nothing to mark: none can be removed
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
    if (dots) {
      const v = withDot(text, dots, i, y);
      if (v === text) return;
      press.changed = true;
      selected = i;
      return oninput(v);
    }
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
    if (dots) {
      selected = nearestDot(dots, p[0]);
      return onchange(withDot(text, dots, selected, p[1]));
    }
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
    if (!dots && (shift || marks.length)) {
      toggleMark(i);
      return;
    }
    const now = performance.now();
    if (lastTap.i === i && now - lastTap.t < DOUBLE_MS) {
      lastTap = { i: -1, t: 0 };
      if (dots) {
        selected = i;
        return onchange(withDot(text, dots, i, 128));
      }
      remove([i]);
      return;
    }
    lastTap = { i, t: now };
    selected = i;
  }

  function toggleMark(i: number) {
    marked = marks.includes(i) ? marks.filter((m) => m !== i) : [...marks, i];
  }

  /** The same ramp as SVG gradient stops, for the photo's colors. */
  const RAMP_STOPS = Array.from({ length: 13 }, (_, k) => ({ at: k / 12, color: hueSwatch((k * 255) / 12) }));
  /** Zone EQ's ramp: the gray of each zone, a stop every stop. */
  const ZONE_RAMP = Array.from({ length: 9 }, (_, k) => ({ at: k / 8, color: zoneGray((k * 255) / 8) }));
  const ZONE_CSS = ZONE_RAMP.map((s) => `${s.color} ${(s.at * 100).toFixed(1)}%`).join(', ');
  /** The hue ramp under a hue curve: a stop every 30 degrees. */
  const RAMP = Array.from({ length: 13 }, (_, k) => `${hueSwatch((k * 255) / 12)} ${((k / 12) * 100).toFixed(2)}%`).join(', ');
  /** What up and down do, for the line under a hue curve. */
  const HINT: Record<HueCurve, string> = {
    hue: 'Up turns it one way round, down the other.',
    saturation: 'Up is more colorful, down less.',
    brightness: 'Up is lighter, down darker.',
    temperature: 'Up warms the grays there, down cools them.',
    tint: 'Up turns the grays there magenta, down green.',
    zones: 'Up brightens that zone, down darkens it.',
    detail: 'Up brings that size out, down softens it.',
  };
  /** Detail EQ: a size across, in pixels of the photo as cropped. */
  const detailPx = (x: number) => {
    const c = app.canvasSize;
    return c ? Math.max(1, Math.round(detailShare(x) * Math.max(c.w, c.h))) : null;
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
  const doomed = $derived(dots ? [] : removable(marks.length ? marks : sel ? [selected] : []));
</script>

<div class="curve">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="box"
    class:wide
    style:aspect-ratio={wide ? `${SPAN} / ${VH + 2 * PAD}` : undefined}
    class:grabbing={pressed >= 0}
    bind:this={box}
    role="application"
    aria-label={dots
      ? `${dots.label}: drag a dot up or down, double-tap to put it back`
      : `${eq
      ? 'Gain by size of detail'
      : hue === 'zones'
        ? 'Brightness by zone'
        : hue === 'detail'
          ? 'Contrast by size of detail'
        : hue
          ? `${hue[0].toUpperCase()}${hue.slice(1)} ${round ? 'by hue' : 'of the grays by brightness'}`
          : 'Tone curve'}: tap to add a point; drag one to move it, double-tap to remove it, hold to mark several`}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={end}
    onpointercancel={() => end(null)}
    oncontextmenu={(e) => e.preventDefault()}
  >
    <svg bind:this={svg} viewBox="{-PAD} {-PAD} {SPAN} {VH + 2 * PAD}" aria-hidden="true">
      <rect class="bg" x="0" y="0" width="255" height={VH} rx="6" />
      {#if histPath}<path class="hist {channel}" d={histPath} />{/if}
      {#if wide}
        <defs>
          <linearGradient id="{gid}-across" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="255" y2="0">
            {#if dots}
              {#each dots.ramp as color, k (k)}<stop offset={k / (dots.ramp.length - 1)} style:stop-color={color} />{/each}
            {:else if round}
              {#each RAMP_STOPS as st (st.at)}<stop offset={st.at} style:stop-color={st.color} />{/each}
            {:else if hue === 'zones'}
              {#each ZONE_RAMP as st (st.at)}<stop offset={st.at} style:stop-color={st.color} />{/each}
            {:else}
              <stop offset="0" style:stop-color="oklab(0.08 0 0)" />
              <stop offset="1" style:stop-color="oklab(1 0 0)" />
            {/if}
          </linearGradient>
          {#if guide}
            <linearGradient id="{gid}-up" x1="0" y1="1" x2="0" y2="0">
              <stop offset="0" style:stop-color={guide[0]} />
              <stop offset="0.5" style:stop-color="oklch(0.72 0 0)" />
              <stop offset="1" style:stop-color={guide[1]} />
            </linearGradient>
          {/if}
        </defs>
        {#if spreadPath}<path class="spread" d={spreadPath} fill="url(#{gid}-across)" />{/if}
        {#if guide}
          <!-- In the left margin: cooler or greener below, warmer or more
               magenta above (Phil, 2026-12-05: "a color guide"). -->
          <rect class="guide" x={-PAD + 0.5} y="0" width="4" height={VH} rx="2" fill="url(#{gid}-up)" />
        {/if}
        {#if marker}
          <line
            class="marker"
            x1={marker.x}
            y1="0"
            x2={marker.x}
            y2={VH}
            style:stroke="rgb({marker.rgb.join(' ')})"
          />
        {/if}
      {/if}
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
      {#each ghostPaths as g (g.channel)}<path class="ghost {g.channel}" d={g.d} />{/each}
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
  {#if hue === 'detail'}
    <!-- Detail EQ: which end is which, in words (sizes have no color). -->
    <div class="ends" style:--pad="{(PAD / SPAN) * 100}%" aria-hidden="true">
      <span>Large shapes</span><span>Fine texture</span>
    </div>
  {:else if dots}
    <div class="ramp" style:--pad="{(PAD / SPAN) * 100}%" aria-hidden="true">
      <div style:background="linear-gradient(to right, {dots.ramp.join(', ')})"></div>
    </div>
    {#if dots.marks}
      <div class="marks" aria-hidden="true">
        {#each dots.marks as m, i (i)}<span class:on={i === selected} style:left="{left(dots.at[i])}%">{m}</span>{/each}
      </div>
    {/if}
  {:else if hue}
    <!-- Which color is where: the hues across, as the curve reads them. -->
    <div class="ramp" style:--pad="{(PAD / SPAN) * 100}%" aria-hidden="true">
      <div
        style:background="linear-gradient(to right, {round ? RAMP : hue === 'zones' ? ZONE_CSS : 'oklab(0 0 0), oklab(1 0 0)'})"
      ></div>
    </div>
  {/if}
  <div class="info">
    {#if dots}
      {#if sel}
        {@const d = dots.say(selected, sel[1])}
        <span class="swatch" style:background={d.color}></span>
        <span class="dim">{d.what}</span>
        <span class="v">{d.much}</span>
      {:else}
        <span class="dim">{dots.hint}</span>
      {/if}
      {#if keys}<span class="grow"></span>{@render keys()}{/if}
    {:else if marks.length}
      <span class="v">{marks.length}</span>
      <span class="dim">marked</span>
    {:else if sel && hue === 'detail'}
      {@const px = detailPx(sel[0])}
      {#if px}<span class="dim">About {px.toLocaleString('en-US')} px</span>{/if}
      <span class="v">{hueChange(hue, sel[1])}</span>
    {:else if sel && hue === 'zones'}
      <span class="swatch" style:background={zoneGray(sel[0], zoneStops(sel[1]))}></span>
      <span class="dim">{zoneUnder(sel[0]).toFixed(1)} stops under white</span>
      <span class="v">{hueChange(hue, sel[1])}</span>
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
      <span class="dim"
        >{round
          ? 'Tap the line where a color sits, then drag.'
          : hue === 'zones'
            ? 'Tap the line at a zone, then drag.'
            : hue === 'detail'
              ? 'Large shapes at the left, fine texture at the right.'
              : 'Tap the line at a brightness, then drag.'}
        {HINT[hue]}</span
      >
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

  /* The photo's colors (D-67), quiet behind the grid and the line. */
  .spread {
    opacity: 0.5;
    stroke: var(--fg-dim);
    stroke-width: 0.5;
    stroke-opacity: 0.5;
  }

  .guide {
    opacity: 0.9;
  }

  /* Where the color picked on the photo sits: its own color, outlined so
     it shows on any background. */
  .marker {
    stroke-width: 2.5;
    stroke-linecap: round;
    paint-order: stroke;
    filter: drop-shadow(0 0 0.6px rgb(0 0 0 / 0.6));
  }

  .diag {
    stroke: var(--fg-dim);
    stroke-width: 0.75;
    stroke-dasharray: 3 4;
    opacity: 0.6;
  }

  /* Another tab's curve: thin and faint, in its channel's color. */
  .ghost {
    fill: none;
    stroke: var(--fg-dim);
    stroke-width: 1.25;
    stroke-linejoin: round;
    opacity: 0.55;
  }

  .ghost.red {
    stroke: #cc241d;
  }

  .ghost.green {
    stroke: #98971a;
  }

  .ghost.blue {
    stroke: #458588;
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

  /* A mark under each dot, on the curve's own scale. */
  .marks {
    position: relative;
    height: 1.1em;
    margin-top: -3px;
    font-size: 0.72rem;
    line-height: 1.1;
    color: var(--fg-dim);
  }

  .marks span {
    position: absolute;
    transform: translateX(-50%);
  }

  .marks .on {
    color: var(--accent);
    font-weight: 600;
  }

  .ends {
    display: flex;
    justify-content: space-between;
    margin: -4px var(--pad) 0;
    font-size: 0.75rem;
    color: var(--fg-dim);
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
