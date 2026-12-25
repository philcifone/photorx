<script lang="ts">
  // The crop screen with photoRx's geometry modes (D-58, option 1, Phil,
  // 2026-12-04): Crop | Straighten | Perspective, as Photos does it. The
  // crop screen itself is glitchRx's (CropTool, copied, with optional
  // hooks); this adds the mode switch and the rulers, which set the
  // edit's frame: its turn and tilts, kept with the crop rather than as
  // steps (docs/briefs/geometry.md, Phil, 2026-12-04). Crop applies the
  // crop and the dials as one undo step; Cancel puts both back.
  //
  // In Straighten and Perspective the whole moved photo shows, the parts
  // the turn cuts away dimmed around the crop, as Crop shows the photo
  // around it (Phil, 2026-12-04). The picture is the edit without its
  // frame, drawn through the matrix the server works out for the frame
  // (photo pixel to result pixel) as a CSS transform: a 3 x 3
  // projective matrix is a 4 x 4 matrix3d with the z row and column left
  // alone. A dial waits only for that arithmetic, never for a render.
  import PenLine from '@lucide/svelte/icons/pen-line';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import RotateCw from '@lucide/svelte/icons/rotate-cw';
  import CropTool from './CropTool.svelte';
  import Ruler from './Ruler.svelte';
  import { app, type GeometryMode } from '../lib/app.svelte';
  import { MAX_LINES, invert, mapLine, type Line } from '../lib/upright';
  import { levelMatrix, matrix3d } from '../lib/view';

  const MODES: { id: GeometryMode; label: string }[] = [
    { id: 'crop', label: 'Crop' },
    { id: 'straighten', label: 'Straighten' },
    { id: 'perspective', label: 'Perspective' },
  ];

  /** Room around the frame in Straighten and Perspective, a share of each side. */
  const MARGIN = 0.14;

  const mode = $derived(app.cropping?.mode ?? 'crop');
  const angle = $derived(app.frameValue('angle'));
  const vertical = $derived(app.frameValue('vertical'));
  const horizontal = $derived(app.frameValue('horizontal'));

  /** The moved photo, when this mode draws it: its picture and matrix. */
  const moved = $derived.by(() => {
    const c = app.cropping;
    const size = app.photoSize;
    if (!c || !size || mode === 'crop' || !c.flatUrl || !c.matrix) return null;
    const m = levelMatrix(c.matrix);
    // The frame stays put while a dial moves, with room around it for what
    // the turn cuts away (as Photos does): fitting the moved photo's
    // outline instead would zoom in and out under the finger. A hard tilt's
    // far corners may run off the screen.
    const { w, h } = size;
    const fit = { x: -MARGIN * w, y: -MARGIN * h, w: w * (1 + 2 * MARGIN), h: h * (1 + 2 * MARGIN) };
    return { url: c.flatUrl, w, h, fit, m, matrix: matrix3d(m) };
  });

  // ---------------------------------------------------------------------
  // photoRx (0.13.0): guided upright, in Perspective. Draw lines along
  // edges that should be straight up or level (steep ones count as
  // vertical); from two lines on, the dials are set to make them so, and
  // still fine-tune after. Lines are a tool, not saved: kept in the
  // photo's pixels while the screen is open, so they stay on their edges
  // as the frame moves.

  let drawing = $state(false);
  let lines = $state<Line[]>([]);
  /** The line being drawn, in the framed picture's pixels. */
  let pending = $state<{ id: number; line: Line } | null>(null);
  let note = $state<string | null>(null);
  let solving = $state(false);

  // Leaving Perspective puts the lines away.
  $effect(() => {
    if (mode !== 'perspective') {
      drawing = false;
      lines = [];
      pending = null;
      note = null;
    }
  });

  const hint = $derived(
    note ??
      (solving
        ? 'Working it out…'
        : lines.length === 0
          ? 'Draw along two edges that should be straight up or level.'
          : lines.length === 1
            ? 'One more line.'
            : `${lines.length} lines: the dials are set to make them straight.`),
  );

  type At = { x: number; y: number; scale: number };
  /** A pointer's place in the framed picture's pixels. */
  function inPicture(e: PointerEvent, at: At): [number, number] {
    const b = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return [(e.clientX - b.left - at.x) / at.scale, (e.clientY - b.top - at.y) / at.scale];
  }

  function lineDown(e: PointerEvent, at: At) {
    if (pending || solving) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const [x, y] = inPicture(e, at);
    pending = { id: e.pointerId, line: [x, y, x, y] };
  }

  function lineMove(e: PointerEvent, at: At) {
    if (!pending || e.pointerId !== pending.id) return;
    e.stopPropagation();
    const [x, y] = inPicture(e, at);
    pending = { ...pending, line: [pending.line[0], pending.line[1], x, y] };
  }

  async function lineUp(e: PointerEvent, at: At) {
    if (!pending || e.pointerId !== pending.id) return;
    e.stopPropagation();
    const drawn = pending.line;
    pending = null;
    const back = moved ? invert(moved.m) : null;
    // A tap, or a stroke too short to have a direction: nothing.
    if (!back || Math.hypot(drawn[2] - drawn[0], drawn[3] - drawn[1]) * at.scale < 24) return;
    lines = [...lines, mapLine(back, drawn)].slice(-MAX_LINES);
    note = null;
    if (lines.length >= 2) await solve();
  }

  async function solve() {
    if (!moved) return;
    const m = moved.m;
    solving = true;
    try {
      await app.uprightFrom(lines.map((l) => mapLine(m, l)));
    } catch (err) {
      note = err instanceof Error ? err.message : String(err);
    } finally {
      solving = false;
    }
  }

  function toggleDrawing() {
    drawing = !drawing;
    pending = null;
    if (!drawing) {
      lines = [];
      note = null;
    }
  }

  const degrees = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(1)}°`;
  const signed = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v)}`;

  /** Everything this screen sets, back to how the photo came: the dials here
   *  and the turn (CropTool has cleared the crop). */
  function reset() {
    app.setFrame('angle', 0);
    app.setFrame('vertical', 0);
    app.setFrame('horizontal', 0);
    if (app.recipe.frame?.turns) {
      // The guide lines lie on the photo as it was turned.
      lines = [];
      pending = null;
      note = null;
      app.unturn();
    }
    app.refreshCrop();
  }
</script>

{#snippet dials()}
  {#if mode === 'straighten'}
    <div class="dials">
      <Ruler
        label="Angle"
        value={angle}
        min={-45}
        max={45}
        step={0.1}
        tick={1}
        major={5}
        format={degrees}
        onchange={(v) => app.setFrame('angle', v)}
      />
    </div>
  {:else}
    <div class="dials two">
      <Ruler
        label="Vertical"
        value={vertical}
        min={-100}
        max={100}
        step={1}
        tick={5}
        major={4}
        format={signed}
        onchange={(v) => app.setFrame('vertical', v)}
      />
      <Ruler
        label="Horizontal"
        value={horizontal}
        min={-100}
        max={100}
        step={1}
        tick={5}
        major={4}
        format={signed}
        onchange={(v) => app.setFrame('horizontal', v)}
      />
      <div class="guides">
        <button class="plain" class:on={drawing} aria-pressed={drawing} onclick={toggleDrawing} disabled={!moved}>
          <PenLine size={16} strokeWidth={1.75} />
          {drawing ? 'Done' : 'Draw lines'}
        </button>
        {#if drawing}<span class="dim hint" aria-live="polite">{hint}</span>{/if}
      </div>
    </div>
  {/if}
{/snippet}

{#snippet guideLines(at: At)}
  {#if drawing && moved}
    {@const m = moved.m}
    {@const px = (l: Line) => [at.x + l[0] * at.scale, at.y + l[1] * at.scale, at.x + l[2] * at.scale, at.y + l[3] * at.scale]}
    <div
      class="draw"
      role="presentation"
      aria-label="Draw lines along edges that should be straight"
      onpointerdown={(e) => lineDown(e, at)}
      onpointermove={(e) => lineMove(e, at)}
      onpointerup={(e) => lineUp(e, at)}
      onpointercancel={() => (pending = null)}
    >
      <svg class="lines" aria-hidden="true">
        {#each lines as l, i (i)}
          {@const p = px(mapLine(m, l))}
          <line class="halo" x1={p[0]} y1={p[1]} x2={p[2]} y2={p[3]} />
          <line x1={p[0]} y1={p[1]} x2={p[2]} y2={p[3]} />
        {/each}
        {#if pending}
          {@const p = px(pending.line)}
          <line class="halo" x1={p[0]} y1={p[1]} x2={p[2]} y2={p[3]} />
          <line class="new" x1={p[0]} y1={p[1]} x2={p[2]} y2={p[3]} />
        {/if}
      </svg>
    </div>
  {/if}
{/snippet}

{#snippet drawn(at: { x: number; y: number; scale: number })}
  {#if moved}
    <img
      class="moved"
      src={moved.url}
      alt="The whole edit, turned and tilted"
      draggable="false"
      style:width="{moved.w}px"
      style:height="{moved.h}px"
      style:transform="translate({at.x}px, {at.y}px) scale({at.scale}) {moved.matrix}"
    />
  {/if}
{/snippet}

{#snippet modes()}
  <div class="mode-row">
    <div class="segmented modes" role="radiogroup" aria-label="Crop screen">
      {#each MODES as m (m.id)}
        <button role="radio" aria-checked={mode === m.id} class:on={mode === m.id} onclick={() => app.setGeometryMode(m.id)}>
          {m.label}
        </button>
      {/each}
    </div>
    <!-- photoRx: quarter turns (lib/turn.ts), in Crop mode (Phil, 2026-12-19). -->
    {#if mode === 'crop'}
      {@const why = app.canTurn ? undefined : 'Not on a picture smushed without its steps'}
      <button class="icon" onclick={() => app.turnPhoto(-1)} disabled={!app.canTurn} aria-label="Turn left" title={why ?? 'Turn left'}>
        <RotateCcw size={20} strokeWidth={1.75} />
      </button>
      <button class="icon" onclick={() => app.turnPhoto(1)} disabled={!app.canTurn} aria-label="Turn right" title={why ?? 'Turn right'}>
        <RotateCw size={20} strokeWidth={1.75} />
      </button>
    {/if}
  </div>
{/snippet}

<CropTool
  row={mode === 'crop' ? undefined : dials}
  tools={modes}
  fine={mode === 'straighten'}
  fit={moved?.fit ?? null}
  picture={moved ? drawn : undefined}
  overlay={mode === 'perspective' ? guideLines : undefined}
  onreset={reset}
  spin={moved ? 0 : app.cropSpin}
/>

<style>
  /* Placed by its transform alone: from the area's top left. */
  .moved {
    position: absolute;
    left: 0;
    top: 0;
    max-width: none;
    transform-origin: 0 0;
    pointer-events: none;
  }

  .dials {
    display: grid;
    gap: 4px 16px;
    min-height: 54px;
  }

  /* Two dials side by side where there is room, stacked on a phone. */
  .dials.two {
    grid-template-columns: 1fr 1fr;
  }

  @media (max-width: 540px) {
    .dials.two {
      grid-template-columns: 1fr;
    }
  }

  /* Guided upright: a row across both dials. */
  .guides {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .guides .hint {
    font-size: 0.8rem;
    line-height: 1.3;
  }

  /* Over the whole area while drawing: the frame's own handles wait. */
  .draw {
    position: absolute;
    inset: 0;
    cursor: crosshair;
    touch-action: none;
    z-index: 2;
  }

  .lines {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
  }

  /* The accent on a dark halo: reads on any photo. */
  .lines line {
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linecap: round;
  }

  .lines line.new {
    stroke-dasharray: 6 4;
  }

  .lines line.halo {
    stroke: rgba(0, 0, 0, 0.5);
    stroke-width: 4;
  }

  .modes button {
    font-size: 0.85rem;
  }

  /* The modes, and in Crop the turn buttons at their right. */
  .mode-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .mode-row .modes {
    flex: 1;
    min-width: 0;
  }
</style>
