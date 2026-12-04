<script lang="ts">
  // The crop screen with photoRx's geometry modes (D-58, option 1, Phil,
  // 2026-12-04): Crop | Straighten | Perspective, as Photos does it. The
  // crop screen itself is glitchRx's (CropTool, copied, with optional
  // hooks); this adds the mode switch and the rulers, which set the first
  // Straighten or Perspective step (or a new one at the top of the list).
  // Crop applies the frame and the dials as one undo step; Cancel puts
  // both back.
  //
  // In Straighten and Perspective the whole moved photo shows, the parts
  // the turn cuts away dimmed around the frame, as Crop shows the photo
  // around its frame (Phil, 2026-12-04). The picture is the edit without
  // its geometry steps, drawn through the matrix the server works out for
  // them (photo pixel to result pixel) as a CSS transform: a 3 x 3
  // projective matrix is a 4 x 4 matrix3d with the z row and column left
  // alone. A dial waits only for that arithmetic, never for a render.
  import CropTool from './CropTool.svelte';
  import Ruler from './Ruler.svelte';
  import { app, type GeometryMode } from '../lib/app.svelte';

  const MODES: { id: GeometryMode; label: string }[] = [
    { id: 'crop', label: 'Crop' },
    { id: 'straighten', label: 'Straighten' },
    { id: 'perspective', label: 'Perspective' },
  ];

  /** Room around the frame in Straighten and Perspective, a share of each side. */
  const MARGIN = 0.14;

  const mode = $derived(app.cropping?.mode ?? 'crop');
  const angle = $derived(app.geometryValue('straighten', 'angle'));
  const vertical = $derived(app.geometryValue('perspective', 'vertical'));
  const horizontal = $derived(app.geometryValue('perspective', 'horizontal'));

  /** The moved photo, when this mode draws it: its picture and matrix. */
  const moved = $derived.by(() => {
    const c = app.cropping;
    const size = app.photoSize;
    if (!c || !size || mode === 'crop' || !c.flatUrl || !c.matrix) return null;
    const m = c.matrix.map((row) => row.map((v) => v / c.matrix![2][2]));
    // The frame stays put while a dial moves, with room around it for what
    // the turn cuts away (as Photos does): fitting the moved photo's
    // outline instead would zoom in and out under the finger. A hard tilt's
    // far corners may run off the screen.
    const { w, h } = size;
    const fit = { x: -MARGIN * w, y: -MARGIN * h, w: w * (1 + 2 * MARGIN), h: h * (1 + 2 * MARGIN) };
    // matrix3d lists columns: x, y, z (untouched), then the constants.
    const css = [m[0][0], m[1][0], 0, m[2][0], m[0][1], m[1][1], 0, m[2][1], 0, 0, 1, 0, m[0][2], m[1][2], 0, m[2][2]];
    return { url: c.flatUrl, w, h, fit, matrix: `matrix3d(${css.join(',')})` };
  });

  const degrees = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(1)}°`;
  const signed = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v)}`;

  function reset() {
    app.setGeometry('straighten', 'angle', 0);
    app.setGeometry('perspective', 'vertical', 0);
    app.setGeometry('perspective', 'horizontal', 0);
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
        onchange={(v) => app.setGeometry('straighten', 'angle', v)}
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
        onchange={(v) => app.setGeometry('perspective', 'vertical', v)}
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
        onchange={(v) => app.setGeometry('perspective', 'horizontal', v)}
      />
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
  <div class="segmented modes" role="radiogroup" aria-label="Crop screen">
    {#each MODES as m (m.id)}
      <button role="radio" aria-checked={mode === m.id} class:on={mode === m.id} onclick={() => app.setGeometryMode(m.id)}>
        {m.label}
      </button>
    {/each}
  </div>
{/snippet}

<CropTool
  row={mode === 'crop' ? undefined : dials}
  tools={modes}
  fine={mode === 'straighten'}
  fit={moved?.fit ?? null}
  picture={moved ? drawn : undefined}
  onreset={reset}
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

  .modes button {
    font-size: 0.85rem;
  }
</style>
