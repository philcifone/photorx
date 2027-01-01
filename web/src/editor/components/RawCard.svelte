<script lang="ts">
  // The Raw toolbox card (D-62, option A, Phil, 2026-12-04; named so
  // 2026-12-05): on a raw only, beside
  // Canvas where glitchRx has its Encoding card. One button opens the Raw
  // screen (RawTool), as Crop opens the crop screen; its icon lights (.glow)
  // while the raw's settings differ from the camera's, and says what they are.
  //
  // While smushed it is locked, for the smush is a picture of the developed
  // raw. The key says so (a lock, "Smushed"); a tap turns it into Unsmush for a
  // few seconds, and a second tap does that, which gives the toolbox back.
  // The toolbox keeps this row at its top, so the same key, in the same
  // place, reads Done there and goes back to the steps.
  import Aperture from '@lucide/svelte/icons/aperture';
  import Check from '@lucide/svelte/icons/check';
  import Lock from '@lucide/svelte/icons/lock';
  import UnfoldVertical from '@lucide/svelte/icons/unfold-vertical';
  import { app } from '../lib/app.svelte';

  const smushed = $derived(!!app.recipe.smush);
  /** A one-way smush kept no steps: only Undo brings them back. */
  const kept = $derived(!!app.recipe.smush?.jams.length);

  /** How long the key offers Unsmush after a tap on the lock. */
  const OFFER_MS = 5000;
  let offered = $state(false);
  const offer = $derived(offered && kept);
  $effect(() => {
    if (!offered) return;
    const t = setTimeout(() => (offered = false), OFFER_MS);
    return () => clearTimeout(t);
  });

  function unlock() {
    if (offer) {
      offered = false;
      app.unsmush();
    } else if (kept) {
      offered = true;
      app.flash('Raw settings are locked while smushed: tap again to unsmush');
    } else {
      app.flash('Raw settings are locked: this smush is one-way, only Undo brings its steps back');
    }
  }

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
    else if (d.color_noise === 0) parts.push('no NR');
    return parts.length ? parts.join(' · ') : 'As shot';
  });
</script>

<div class="col">
  <h3 class="section-label">Raw toolbox</h3>
  <section aria-label="Raw toolbox">
    {#if smushed}
      <button
        class="tool raised glow"
        class:lit={offer}
        onclick={unlock}
        disabled={!!app.cropping}
        title={kept ? 'Locked while smushed: unsmush to change the raw settings' : 'Locked: a one-way smush holds the raw settings'}
        aria-label={offer ? 'Unsmush, to unlock the raw toolbox' : 'Raw toolbox: locked while smushed'}
      >
        {#if offer}<UnfoldVertical size={18} strokeWidth={1.75} />{:else}<Lock size={16} strokeWidth={1.75} />{/if}
        <span class="what">{offer ? 'Unsmush' : 'Smushed'}</span>
      </button>
    {:else if app.rawing}
      <button class="tool raised glow lit" onclick={() => app.applyRaw()} title="Done: keep the settings and go back to the steps">
        <Check size={18} strokeWidth={1.75} />
        <span class="what">Done</span>
      </button>
    {:else}
      <button
        class="tool raised glow opens"
        class:lit={app.rawChanged}
        onclick={() => app.startRaw()}
        disabled={!!app.cropping}
        title="Raw toolbox: the sensor's white balance, tone, color, sharpening and noise"
        aria-label="Raw toolbox: {summary}"
      >
        <Aperture size={18} strokeWidth={1.75} />
        <span class="what">{summary}</span>
      </button>
    {/if}
  </section>
</div>

<style>
  /* As Canvas beside it (PhotoTools). */
  .section-label {
    font-size: 0.9rem;
  }

  /* The key stands on the panel itself, as the Canvas keys beside it do
     (PhotoTools), and fills its column, its words in the middle. */
  .tool {
    display: flex;
    width: 100%;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 38px; /* as the Canvas keys, and level with them in their well */
    margin: 5px 0;
    padding: 4px 12px 4px 8px;
    font-size: 0.95rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .tool :global(svg) {
    flex: none;
  }

  .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
