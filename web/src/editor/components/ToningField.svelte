<script lang="ts">
  // Toning: a hue and a strength for the shadows and for the highlights, the
  // balance between them, and the paper. Below, the toners as little prints
  // of the photo itself: a key only moves the four sliders above it, which
  // are then yours to change.
  import { app } from '../lib/app.svelte';
  import { TONED, TONERS, toned, tonerOf, type Toner } from '../lib/toners';
  import type { ParamInfo } from '../lib/types';
  import ParamField from './ParamField.svelte';

  let { uid, specs, params }: { uid: string; specs: ParamInfo[]; params: Record<string, string> } = $props();

  const spec = (name: string) => specs.find((s) => s.name === name)!;
  const at = (name: string) => Number(params[name] ?? spec(name).default);
  const current = $derived(tonerOf(TONED.map(at)));

  /** All four sliders at once: one change in the history. */
  function pick(t: Toner) {
    TONED.forEach((name, i) => app.setParam(uid, name, String(t.set[i]), false));
    app.commit();
  }

  // The photo's grid thumbnail, in gray, small enough for a key.
  const W = 128;
  const H = 86;
  let grays = $state.raw<Uint8ClampedArray | null>(null);
  $effect(() => {
    const src = app.doc?.small;
    grays = null;
    if (!src) return;
    const img = new Image();
    img.onload = () => {
      const c = new OffscreenCanvas(W, H).getContext('2d', { willReadFrequently: true });
      if (!c || app.doc?.small !== src) return;
      // The middle of the photo, filling the key.
      const k = Math.max(W / img.naturalWidth, H / img.naturalHeight);
      const [w, h] = [img.naturalWidth * k, img.naturalHeight * k];
      c.drawImage(img, (W - w) / 2, (H - h) / 2, w, h);
      const px = c.getImageData(0, 0, W, H).data;
      grays = new Uint8ClampedArray(W * H).map((_, i) => 0.2126 * px[4 * i] + 0.7152 * px[4 * i + 1] + 0.0722 * px[4 * i + 2]);
    };
    img.src = src;
    return () => (img.onload = null);
  });

  /** Draws a toner's print; without a thumbnail, black to white across. */
  const print = (t: Toner, paper: string) => (canvas: HTMLCanvasElement) => {
    const c = canvas.getContext('2d');
    if (!c) return;
    const table = Array.from({ length: 256 }, (_, v) => toned(v, t.set, 0, paper));
    const out = c.createImageData(W, H);
    for (let i = 0; i < W * H; i++) {
      const v = grays ? grays[i] : ((i % W) / (W - 1)) * 255;
      out.data.set([...table[Math.round(v)], 255], 4 * i);
    }
    c.putImageData(out, 0, 0);
  };
</script>

<div class="toning">
  {#each [...TONED, 'balance', 'paper'] as name (name)}
    <div class:hue={name.endsWith('_hue')}>
      <ParamField {uid} spec={spec(name)} value={params[name]} />
    </div>
  {/each}
  <div class="keys" role="group" aria-label="Toners">
    {#each TONERS as t (t.id)}
      <button class:on={current === t.id} aria-pressed={current === t.id} onclick={() => pick(t)}>
        <canvas width={W} height={H} aria-hidden="true" {@attach print(t, params.paper ?? 'white')}></canvas>
        <span>{t.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .toning {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  /* A hue's slider shows the hues, evenly bright as OKLCh has them. */
  .hue {
    --hues: linear-gradient(
      to right,
      oklch(0.68 0.12 0),
      oklch(0.68 0.12 45),
      oklch(0.68 0.12 90),
      oklch(0.68 0.12 135),
      oklch(0.68 0.12 180),
      oklch(0.68 0.12 225),
      oklch(0.68 0.12 270),
      oklch(0.68 0.12 315),
      oklch(0.68 0.12 360)
    );
  }

  .hue :global(input[type='range']::-webkit-slider-runnable-track) {
    height: 6px;
    background: var(--hues);
  }

  .hue :global(input[type='range']::-webkit-slider-thumb) {
    margin-top: -8px;
  }

  .hue :global(input[type='range']::-moz-range-track) {
    height: 6px;
    background: var(--hues);
  }

  .hue :global(input[type='range']::-moz-range-progress) {
    background: none;
  }

  /* The papers read as names. */
  .toning :global(.choice button) {
    text-transform: capitalize;
  }

  .keys {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 6px;
    margin-top: 8px;
  }

  .keys button,
  .keys button:hover:not(:disabled) {
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    min-height: 0;
    padding: 0 0 2px;
    background: none;
    font-size: 0.7rem;
    font-weight: 400;
    color: var(--fg-dim);
  }

  canvas {
    display: block;
    width: 100%;
    border-radius: 7px;
  }

  .keys .on {
    color: var(--fg);
  }

  .keys .on canvas {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
