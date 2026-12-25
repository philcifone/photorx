<script lang="ts">
  // The Raw toolbox card (D-62, option A, Phil, 2026-12-04; named so
  // 2026-12-05): on a raw only, beside
  // Canvas where glitchRx has its Encoding card. One button opens the Raw
  // screen (RawTool), as Crop opens the crop screen; it lights while the
  // raw's settings differ from the camera's, and says what they are.
  import Aperture from '@lucide/svelte/icons/aperture';
  import { app } from '../lib/app.svelte';

  /** A smush (0.16.0) is a picture of the developed raw: it stays as it is. */
  const smushed = $derived(!!app.recipe.smush);

  const signed = (v: number, digits = 0) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v).toFixed(digits)}`;

  /** What the settings are, short: "4800 K · +0.7 EV", or "As shot". */
  const summary = $derived.by(() => {
    const d = app.recipe.develop ?? {};
    const parts: string[] = [];
    if (d.temperature !== undefined) parts.push(`${Math.round(d.temperature)} K`);
    if (d.tint !== undefined) parts.push(`tint ${signed(d.tint)}`);
    if (d.exposure) parts.push(`${signed(d.exposure, 2)} EV`);
    if (d.highlights) parts.push(`HL ${signed(Math.round(d.highlights))}`);
    if (d.shadows) parts.push(`SH ${signed(Math.round(d.shadows))}`);
    if (d.whites) parts.push(`WP ${signed(Math.round(d.whites))}`);
    if (d.blacks) parts.push(`BP ${signed(Math.round(d.blacks))}`);
    if (d.dehaze) parts.push(`dehaze ${signed(Math.round(d.dehaze))}`);
    if (d.vibrance) parts.push(`vib ${signed(Math.round(d.vibrance))}`);
    if (d.saturation) parts.push(`sat ${signed(Math.round(d.saturation))}`);
    if (d.curve) parts.push('curve');
    if (d.rebuild_highlights) parts.push('rebuilt');
    if (d.sharpen) parts.push(`sharpen ${Math.round(d.sharpen)}`);
    if (d.noise || d.color_noise) parts.push('NR');
    return parts.length ? parts.join(' · ') : 'As shot';
  });
</script>

<div class="col">
  <h3 class="section-label">Raw toolbox</h3>
  <section class="card" aria-label="Raw toolbox">
    <button
      class="tool raised"
      class:on={app.rawChanged}
      onclick={() => app.startRaw()}
      disabled={!!app.cropping || smushed}
      title={smushed
        ? 'Smushed: the raw settings are in the smushed picture; unsmush to change them'
        : "Raw toolbox: the sensor's white balance, tone, color, sharpening and noise"}
      aria-label="Raw toolbox: {summary}"
    >
      <Aperture size={18} strokeWidth={1.75} />
      <span class="what">{summary}</span>
    </button>
  </section>
</div>

<style>
  /* As the Canvas card beside it (PhotoTools). */
  .card {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    padding: 10px;
  }

  /* The key fills its card, its words in the middle. */
  .tool {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 36px;
    padding: 4px 12px 4px 10px;
    font-size: 0.9rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .tool :global(svg) {
    color: var(--accent);
    flex: none;
  }

  .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* On: the raw is developed differently from the camera's settings. */
  .tool.on {
    color: var(--accent);
  }
</style>
