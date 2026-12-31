<!-- The edit page's lens (editor's Lens) on a layout: hold the zoom key to take it out,
     drag it anywhere, tap the key to put it away. It shows what is under it at 100%, or
     twice as large as the page once that is there. -->
<script lang="ts">
  import type { Rect } from 'rx-ui/paper';
  import type { Pt } from 'rx-ui/shapes';
  import { drawPage } from './draw';
  import { layouts } from './layouts.svelte';
  import { clamp } from './page';

  let { spot = $bindable(), at, z, stage }: {
    /** What it looks at, as shares of the page. */
    spot: Pt;
    /** The page on the stage, and how much more the lens enlarges it. */
    at: Rect;
    z: number;
    stage: { w: number; h: number };
  } = $props();

  /** Its middle stays this far inside the stage, so it can always be grabbed. */
  const EDGE = 16;
  const dpr = window.devicePixelRatio || 1;
  const size = $derived(Math.round(Math.min(200, Math.max(150, stage.w * 0.4))));
  const on = $derived<Pt>([clamp(at.x + spot[0] * at.w, EDGE, Math.max(EDGE, stage.w - EDGE)), clamp(at.y + spot[1] * at.h, EDGE, Math.max(EDGE, stage.h - EDGE))]);
  /** The spot under it: `spot`, unless a pan took that off the screen. */
  const seen = $derived<Pt>([clamp((on[0] - at.x) / at.w, 0, 1), clamp((on[1] - at.y) / at.h, 0, 1)]);

  let canvas: HTMLCanvasElement;
  $effect(() => {
    canvas.width = canvas.height = Math.round(size * dpr);
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    void layouts.arrived;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const [w, h] = [at.w * z, at.h * z];
    drawPage(ctx, layouts.page, { x: size / 2 - seen[0] * w, y: size / 2 - seen[1] * h, w, h }, layouts.picture);
  });

  const to = (x: number, y: number) => (spot = [clamp((x - at.x) / at.w, 0, 1), clamp((y - at.y) / at.h, 0, 1)]);
  let grab = $state.raw<{ id: number; dx: number; dy: number } | null>(null);
  // The stage under it must not take these.
  function down(e: PointerEvent) {
    e.stopPropagation();
    if (grab || e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    grab = { id: e.pointerId, dx: on[0] - e.clientX, dy: on[1] - e.clientY };
  }
  function move(e: PointerEvent) {
    e.stopPropagation();
    if (e.pointerId === grab?.id) to(e.clientX + grab.dx, e.clientY + grab.dy);
  }
  function up(e: PointerEvent) {
    e.stopPropagation();
    if (e.pointerId === grab?.id) grab = null;
  }
  function key(e: KeyboardEvent) {
    const by = e.shiftKey ? 40 : 8;
    const step = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (!step) return; // Escape is the page's (LayoutPage)
    to(on[0] + step[0], on[1] + step[1]);
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div
  class={['lens', { held: grab }]}
  role="button"
  tabindex="0"
  aria-label="Magnifier: drag it, or move it with the arrow keys; Escape puts it away"
  style:width="{size}px"
  style:height="{size}px"
  style:left="{on[0] - size / 2}px"
  style:top="{on[1] - size / 2}px"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onlostpointercapture={up}
  onkeydown={key}
>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
</div>

<style>
  .lens {
    position: absolute;
    z-index: 4;
    overflow: hidden;
    border-radius: 50%;
    background: var(--stage);
    cursor: grab;
    touch-action: none;
    -webkit-touch-callout: none;
    box-shadow:
      0 0 0 2.5px white,
      0 3px 12px rgb(0 0 0 / 0.5);
  }
  .held {
    cursor: grabbing;
  }
  .lens:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 4px;
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
