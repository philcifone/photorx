<script lang="ts">
  // A step's blend settings: opacity, and the mask that decides where the
  // step's result shows.
  //
  // photoRx: copied from glitchRx (ec60229), opacity only. The mask half
  // (glitchRx's components, painting, copy and paste) comes with masks in
  // photoRx 0.8.0, from glitchRx again (SPEC D-47).
  import { app } from '../lib/app.svelte';
  import type { StepState } from '../lib/types';

  let { step }: { step: StepState } = $props();

  const uid = $derived(step.uid);
  const opacity = $derived(app.opacity(step));
</script>

<section class="group" aria-label="Blend">
  <h3 class="section-label">Blend</h3>

  <div class="row">
    <span class="lbl">Opacity</span>
    <input
      type="range"
      min="0"
      max="100"
      step="1"
      value={Math.round(opacity * 100)}
      style:--pct="{opacity * 100}%"
      oninput={(e) => app.setOpacity(uid, Number(e.currentTarget.value) / 100, false)}
      onchange={() => app.commit()}
      aria-label="Opacity"
    />
    <span class="val">{Math.round(opacity * 100)}%</span>
  </div>
</section>

<style>
  .group {
    border-top: var(--hairline);
    padding: 12px 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .row input[type='range'] {
    flex: 1;
    min-width: 0;
  }

  .lbl {
    flex: none;
    width: 5.2em;
    font-size: 0.9rem;
    font-weight: 500;
  }

  .val {
    flex: none;
    min-width: 4.5ch;
    text-align: right;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    color: var(--fg-dim);
  }
</style>
