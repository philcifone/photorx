<script lang="ts">
  // The crop screen with photoRx's geometry modes (D-58, option 1, Phil,
  // 2026-12-04): Crop | Straighten | Perspective, as Photos does it. The
  // crop screen itself is glitchRx's (CropTool, copied, with optional
  // hooks); this adds the mode switch and the rulers, which set the first
  // Straighten or Perspective step (or a new one at the top of the list).
  // Crop applies the frame and the dials as one undo step; Cancel puts
  // both back.
  //
  // While a turn renders, the picture already on screen is turned by the
  // difference, enlarged just enough to fill the frame (the same rule the
  // server's warp follows), so the dial answers at once.
  import CropTool from './CropTool.svelte';
  import Ruler from './Ruler.svelte';
  import { app, type GeometryMode } from '../lib/app.svelte';

  const MODES: { id: GeometryMode; label: string }[] = [
    { id: 'crop', label: 'Crop' },
    { id: 'straighten', label: 'Straighten' },
    { id: 'perspective', label: 'Perspective' },
  ];

  const mode = $derived(app.cropping?.mode ?? 'crop');
  const angle = $derived(app.geometryValue('straighten', 'angle'));
  const vertical = $derived(app.geometryValue('perspective', 'vertical'));
  const horizontal = $derived(app.geometryValue('perspective', 'horizontal'));

  /** The live turn: the rest of the angle the picture was not rendered at. */
  const transform = $derived.by(() => {
    const c = app.cropping;
    const size = app.photoSize;
    if (!c || !size) return '';
    const d = angle - c.shownAngle;
    if (Math.abs(d) < 1e-6) return '';
    // The smallest enlargement that keeps a w x h frame inside the turned
    // picture: the frame turned back must fit, so its bounding box sets it.
    const t = (Math.abs(d) * Math.PI) / 180;
    const [cos, sin] = [Math.cos(t), Math.sin(t)];
    const { w, h } = size;
    const fill = Math.max((w * cos + h * sin) / w, (w * sin + h * cos) / h);
    return `rotate(${d}deg) scale(${fill})`;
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
  {transform}
  onreset={reset}
/>

<style>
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
