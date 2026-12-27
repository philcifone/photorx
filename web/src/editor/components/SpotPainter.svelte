<script lang="ts">
  // photoRx (0.13.0): Retouch's spots on the stage. An SVG over the whole
  // stage draws each spot (a solid circle), its source (a dashed one) and
  // the line between; the picked spot gets a handle on its edge.
  //
  // As with the mask painter, the stage owns the gestures (two fingers
  // pinch and pan) and hands this component one-finger ones:
  // - a tap on the photo places a spot there with the last size, and the
  //   server picks its source; a drag from an empty place draws one, the
  //   drag's length its radius;
  // - drag a spot or its source to move it, the edge to size it;
  // - a tap on a spot picks it (Heal or Clone, Delete in the step card).
  // With the brush in hand a drag paints a stroke instead, over anything but
  // the picked one, which it moves; a tap picks, or puts the pick away.
  // Drags follow the recipe uncommitted, so the preview keeps up; the
  // release is one undo step.
  import Magnifier from 'rx-ui/Magnifier.svelte';
  import { app } from '../lib/app.svelte';
  import { hitSpot, MIN_RADIUS, moved, thin, type Spot, type SpotHit } from '../lib/spots';

  let {
    uid,
    rect,
    stage,
    cursor = $bindable('crosshair'),
  }: {
    /** The Retouch step. */
    uid: string;
    /** Where the whole photo sits on the stage: spots are shares of it. */
    rect: { x: number; y: number; w: number; h: number };
    stage: { w: number; h: number };
    /** The mouse cursor the stage should show. */
    cursor?: string;
  } = $props();

  let root = $state<SVGSVGElement>();
  const spots = $derived(app.spots(uid));
  const long = $derived(Math.max(rect.w, rect.h));
  const SLOP = 8;

  type Drag =
    | { kind: 'paint'; points: { x: number; y: number }[]; hit: SpotHit }
    | { kind: 'new'; start: { x: number; y: number }; r: number; moved: boolean }
    | { kind: 'move'; hit: NonNullable<SpotHit>; start: { x: number; y: number }; was: Spot };
  let drag = $state<Drag | null>(null);

  function onStage(e: PointerEvent): { x: number; y: number } {
    const b = root!.getBoundingClientRect();
    return { x: e.clientX - b.left, y: e.clientY - b.top };
  }
  const toShare = (p: { x: number; y: number }) => ({ x: (p.x - rect.x) / rect.w, y: (p.y - rect.y) / rect.h });
  const onPhoto = (p: { x: number; y: number }) => {
    const s = toShare(p);
    return s.x >= 0 && s.x <= 1 && s.y >= 0 && s.y <= 1;
  };
  const slop = (e: PointerEvent) => (e.pointerType === 'mouse' ? 6 : 14);

  export function down(e: PointerEvent) {
    const p = onStage(e);
    const hit = hitSpot(spots, p, rect, slop(e));
    if (app.spotBrush && hit?.index !== app.activeSpot) {
      if (onPhoto(p)) drag = { kind: 'paint', points: [p], hit };
    } else if (hit) {
      app.activeSpot = hit.index;
      drag = { kind: 'move', hit, start: p, was: spots[hit.index] };
    } else if (onPhoto(p)) {
      drag = { kind: 'new', start: p, r: 0, moved: false };
    }
  }

  export function move(e: PointerEvent) {
    const p = onStage(e);
    if (!drag) {
      // Hovering: the cursor says what a press would do.
      const hit = hitSpot(spots, p, rect, slop(e));
      cursor = !hit ? (onPhoto(p) ? 'crosshair' : 'default') : hit.part === 'edge' ? 'nesw-resize' : 'move';
      return;
    }
    if (drag.kind === 'paint') {
      const last = drag.points[drag.points.length - 1];
      if (Math.hypot(p.x - last.x, p.y - last.y) >= 1.5) drag = { ...drag, points: [...drag.points, p] };
      lookAt(e, p);
      return;
    }
    if (drag.kind === 'new') {
      const d = Math.hypot(p.x - drag.start.x, p.y - drag.start.y);
      if (d > SLOP) drag = { ...drag, moved: true, r: d };
      if (drag.moved) lookAt(e, p);
      return;
    }
    const { hit, start, was } = drag;
    const dx = (p.x - start.x) / rect.w;
    const dy = (p.y - start.y) / rect.h;
    if (hit.part === 'spot') app.updateSpot(uid, hit.index, moved(was, dx, dy), false);
    else if (hit.part === 'source') app.updateSpot(uid, hit.index, { sx: was.sx + dx, sy: was.sy + dy }, false);
    else {
      const cx = rect.x + was.x * rect.w;
      const cy = rect.y + was.y * rect.h;
      app.updateSpot(uid, hit.index, { r: Math.hypot(p.x - cx, p.y - cy) / long }, false);
    }
    // The middle of what is moved, which a finger holds off-center; sizing, the edge.
    const now = app.spots(uid)[hit.index];
    // A stroke is held anywhere along it, so there the finger's own place.
    if (now) lookAt(e, hit.part === 'edge' || now.path ? p : px(hit.part === 'spot' ? [now.x, now.y] : [now.sx, now.sy]));
  }

  export function up(e: PointerEvent) {
    const d = drag;
    drag = glass = null;
    if (!d) return;
    if (d.kind === 'paint') {
      const [a, b] = [d.points[0], d.points[d.points.length - 1]];
      const far = d.points.some((q) => Math.hypot(q.x - a.x, q.y - a.y) > SLOP);
      if (!far) {
        app.activeSpot = d.hit?.index ?? null;
        return;
      }
      // Half a pixel of the stage, so what is saved is what was drawn.
      const [first, ...rest] = thin([...d.points.slice(0, -1), b], 0.5).map(toShare);
      void app.placeSpot(uid, first.x, first.y, rest.map((q): [number, number] => [q.x, q.y]));
      return;
    }
    if (d.kind === 'new') {
      const at = toShare(d.start);
      if (d.moved) app.spotRadius = Math.max(MIN_RADIUS, d.r / long);
      void app.placeSpot(uid, at.x, at.y);
      return;
    }
    // Commit where the drag ended (a press without a move just picks it).
    const now = app.spots(uid)[d.hit.index];
    const p = onStage(e);
    if (now && Math.hypot(p.x - d.start.x, p.y - d.start.y) > 1) app.updateSpot(uid, d.hit.index, now, true);
  }

  export function cancel() {
    const d = drag;
    drag = glass = null;
    // Put a dragged spot back where it was.
    if (d?.kind === 'move') app.updateSpot(uid, d.hit.index, d.was, false);
  }

  export function leave() {
    if (!drag) cursor = 'default';
  }

  // The magnifier (rx-ui), for a finger.
  let glass = $state.raw<{ x: number; y: number } | null>(null);
  const px = ([x, y]: number[]) => ({ x: rect.x + x * rect.w, y: rect.y + y * rect.h });
  function lookAt(e: PointerEvent, p: { x: number; y: number }) {
    if (app.tool.magnifier && e.pointerType !== 'mouse') glass = p;
  }
  /** The circles again, over the photo in it. */
  function inGlass(ctx: CanvasRenderingContext2D) {
    ctx.strokeStyle = '#fff';
    ctx.lineWidth = 0.7;
    const ring = (x: number, y: number, r: number, dash: number[] = []) => {
      ctx.setLineDash(dash);
      ctx.beginPath();
      ctx.arc(x, y, r, 0, 2 * Math.PI);
      ctx.stroke();
    };
    if (drag?.kind === 'paint') ring(glass!.x, glass!.y, app.spotRadius * long);
    if (drag?.kind === 'new') ring(drag.start.x, drag.start.y, drag.r);
    for (const s of spots) {
      if (s.path) continue;
      const g = shape(s);
      ring(g.c.x, g.c.y, g.r);
      ring(g.src.x, g.src.y, g.r, [2, 1.5]);
    }
  }

  /** A stroke's line on the stage, as SVG points, moved by a distance. */
  const line = (s: Spot, dx = 0, dy = 0) =>
    [[s.x, s.y], ...(s.path ?? [])].map(([x, y]) => `${rect.x + (x + dx) * rect.w},${rect.y + (y + dy) * rect.h}`).join(' ');

  /** A spot's circles and the line between, in stage pixels. */
  function shape(s: Spot) {
    const c = { x: rect.x + s.x * rect.w, y: rect.y + s.y * rect.h };
    const src = { x: rect.x + s.sx * rect.w, y: rect.y + s.sy * rect.h };
    const r = s.r * long;
    const d = Math.hypot(src.x - c.x, src.y - c.y);
    // The line runs between the circles, not across them.
    const line =
      d > 2 * r + 4
        ? {
            x1: src.x + ((c.x - src.x) * r) / d,
            y1: src.y + ((c.y - src.y) * r) / d,
            x2: c.x - ((c.x - src.x) * r) / d,
            y2: c.y - ((c.y - src.y) * r) / d,
          }
        : null;
    return { c, src, r, line };
  }
</script>

<svg class="spots" bind:this={root} aria-label="Retouch spots">
  <defs>
    <pattern id="rt-dash" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <rect width="4" height="7" fill="#fff" />
    </pattern>
  </defs>
  {#each spots as s, i (i)}
    {@const g = shape(s)}
    {@const on = app.activeSpot === i}
    {#if s.path}
      <!-- Outlined by a mask: the line at its width, less the same line a
           little thinner. The source's outline is cut into dashes by stripes. -->
      {#snippet band(id: string, points: string, fill: string, edge: number)}
        <mask {id} maskUnits="userSpaceOnUse" x="0" y="0" width={stage.w} height={stage.h}>
          <polyline {points} stroke="#fff" stroke-width={2 * g.r + edge} />
          <polyline {points} stroke="#000" stroke-width={Math.max(0.01, 2 * g.r - edge)} />
        </mask>
        <rect width={stage.w} height={stage.h} {fill} mask="url(#{id})" />
      {/snippet}
      <g class:on class="stroke">
        {#if on}
          {@render band(`rt-${i}-sh`, line(s, s.sx - s.x, s.sy - s.y), 'rgb(0 0 0 / 0.55)', 3.75)}
          {@render band(`rt-${i}-s`, line(s, s.sx - s.x, s.sy - s.y), 'url(#rt-dash)', 1.75)}
        {/if}
        {@render band(`rt-${i}-h`, line(s), 'rgb(0 0 0 / 0.55)', on ? 3.75 : 3.25)}
        {@render band(`rt-${i}-l`, line(s), '#fff', on ? 1.75 : 1.25)}
      </g>
    {:else}
    <g class:on>
      {#if g.line}
        <line class="halo" x1={g.line.x1} y1={g.line.y1} x2={g.line.x2} y2={g.line.y2} />
        <line x1={g.line.x1} y1={g.line.y1} x2={g.line.x2} y2={g.line.y2} />
      {/if}
      <circle class="halo" cx={g.src.x} cy={g.src.y} r={g.r} />
      <circle class="source" cx={g.src.x} cy={g.src.y} r={g.r} />
      <circle class="halo" cx={g.c.x} cy={g.c.y} r={g.r} />
      <circle cx={g.c.x} cy={g.c.y} r={g.r} />
      {#if on}
        <!-- The sizing handle, on the right of the spot's edge. -->
        <circle class="handle" cx={g.c.x + g.r} cy={g.c.y} r="5" />
      {/if}
    </g>
    {/if}
  {/each}
  {#if app.sizingSpot}
    <!-- No spot picked: the next one's size, in the middle for now. -->
    <circle class="halo" cx={stage.w / 2} cy={stage.h / 2} r={app.spotRadius * long} />
    <circle class="drawing" cx={stage.w / 2} cy={stage.h / 2} r={app.spotRadius * long} />
  {/if}
  {#if drag?.kind === 'paint'}
    <polyline class="wet" points={drag.points.map((q) => `${q.x},${q.y}`).join(' ')} stroke-width={app.spotRadius * 2 * long} />
  {/if}
  {#if drag?.kind === 'new' && drag.moved}
    <circle class="halo" cx={drag.start.x} cy={drag.start.y} r={drag.r} />
    <circle class="drawing" cx={drag.start.x} cy={drag.start.y} r={drag.r} />
  {/if}
</svg>
<Magnifier at={glass} {stage} from={root?.parentElement} paint={inGlass} rev={app.imageUrl} />

<style>
  .spots {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    pointer-events: none;
  }

  /* White lines on a dark halo read on any photo, light or dark. */
  circle,
  line {
    fill: none;
    stroke: #fff;
    stroke-width: 1.25;
    opacity: 0.75;
  }

  polyline {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .stroke {
    opacity: 0.75;
  }

  .stroke.on {
    opacity: 1;
  }

  /* The stroke being painted. */
  .wet {
    stroke: rgb(255 255 255 / 0.45);
  }

  .halo {
    stroke: rgba(0, 0, 0, 0.55);
    stroke-width: 3.25;
    opacity: 1;
  }

  .source {
    stroke-dasharray: 4 3;
  }

  .on circle,
  .on line,
  .drawing {
    opacity: 1;
    stroke-width: 1.75;
  }

  .on .halo {
    stroke-width: 3.75;
  }

  .handle {
    fill: #fff;
    stroke: rgba(0, 0, 0, 0.55);
    stroke-width: 1.25;
  }
</style>
