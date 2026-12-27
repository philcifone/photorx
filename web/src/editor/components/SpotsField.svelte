<script lang="ts">
  // photoRx (0.13.0): Retouch's spots in its step card. The spots are placed
  // on the photo (SpotPainter); here: start and finish placing them, how
  // many there are, their size, and the picked one's Heal or Clone, or its
  // removal.
  import MousePointerClick from '@lucide/svelte/icons/mouse-pointer-click';
  import Check from '@lucide/svelte/icons/check';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { app } from '../lib/app.svelte';
  import { sliderScale } from 'rx-ui/slider';
  import { DEFAULT_FEATHER, DEFAULT_RADIUS, SIZE_STEPS, sizeFromSlider, sizeText, sizeToSlider } from '../lib/spots';
  import SliderRow from 'rx-ui/SliderRow.svelte';

  /** Feather and opacity as percents on the editor's own sliders. */
  const pct = sliderScale(0, 100, true);

  let { uid }: { uid: string } = $props();

  const spots = $derived(app.spots(uid));
  const placing = $derived(app.retouching === uid);
  const picked = $derived(placing && app.activeSpot !== null ? spots[app.activeSpot] : undefined);
  /** The picked spot's radius, or the next one's when none is picked. */
  const radius = $derived(picked?.r ?? app.spotRadius);
  function setSize(r: number, commit: boolean) {
    if (picked && app.activeSpot !== null) app.updateSpot(uid, app.activeSpot, { r }, commit);
    else {
      app.spotRadius = r;
      app.sizingSpot = !commit;
    }
  }
  const count = $derived.by(() => {
    const strokes = spots.filter((s) => s.path).length;
    const n = (k: number, one: string) => `${k} ${one}${k === 1 ? '' : 's'}`;
    return [spots.length > strokes || !strokes ? n(spots.length - strokes, 'spot') : '', strokes ? n(strokes, 'stroke') : ''].filter(Boolean).join(', ');
  });
  const what = $derived(picked?.path ? 'stroke' : 'spot');
</script>

{#snippet size()}
  <SliderRow
    name="Size"
    label={picked ? `Size of the picked ${what}` : `Size of the next ${app.spotBrush ? 'stroke' : 'spot'}`}
    pos={sizeToSlider(radius)}
    max={SIZE_STEPS}
    defaultPos={Math.round(sizeToSlider(DEFAULT_RADIUS))}
    value={sizeText(radius)}
    rest={radius === DEFAULT_RADIUS}
    chars={5}
    oninput={(p) => setSize(sizeFromSlider(p), false)}
    onchange={() => (picked ? app.commit() : (app.sizingSpot = false))}
    onreset={() => setSize(DEFAULT_RADIUS, true)}
  />
{/snippet}

<div class="spots-field">
  <div class="row">
    {#if placing}
      <button class="plain" onclick={() => app.stopRetouching()}>
        <Check size={16} strokeWidth={1.75} />
        Done
      </button>
    {:else}
      <button class="plain" onclick={() => app.startRetouching(uid)} disabled={!!app.cropping || !!app.rawing}>
        <MousePointerClick size={16} strokeWidth={1.75} />
        Place spots
      </button>
    {/if}
    <span class="grow dim count">{count}</span>
  </div>
  {#if placing}
    <div class="segmented" role="radiogroup" aria-label="Retouch with">
      <button role="radio" aria-checked={!app.spotBrush} class:on={!app.spotBrush} onclick={() => (app.spotBrush = false)}>Spot</button>
      <button role="radio" aria-checked={app.spotBrush} class:on={app.spotBrush} onclick={() => (app.spotBrush = true)}>Brush</button>
    </div>
    <p class="note dim">
      {#if app.spotBrush}
        Paint along a hair or a wire. Tap a stroke to pick it, then drag it, or its dashed source, to move it.
      {:else}
        Tap a blemish to place a spot, or drag to draw a bigger one. Drag a circle to move it, its edge to size it.
      {/if}
    </p>
    {#if app.spotNote}<p class="note warn">{app.spotNote}</p>{/if}
  {/if}
  {#if picked && app.activeSpot !== null}
    {@const i = app.activeSpot}
    <div class="row">
      {#if picked.path}
        <span class="dim">Clone stroke</span>
      {:else}
      <div class="segmented" role="radiogroup" aria-label="The picked spot">
        <button role="radio" aria-checked={picked.heal} class:on={picked.heal} onclick={() => app.updateSpot(uid, i, { heal: true })}>
          Heal
        </button>
        <button role="radio" aria-checked={!picked.heal} class:on={!picked.heal} onclick={() => app.updateSpot(uid, i, { heal: false })}>
          Clone
        </button>
      </div>
      {/if}
      <span class="grow"></span>
      <button class="icon" onclick={() => app.removeSpot(uid, i)} title="Remove the picked {what} (Delete)" aria-label="Remove the picked {what}">
        <Trash2 size={17} strokeWidth={1.75} />
      </button>
    </div>
    {@render size()}
    <!-- The picked spot's soft edge and strength; new spots take the last set. -->
    {#each [{ key: 'feather', label: 'Feather', value: picked.feather, dflt: DEFAULT_FEATHER }, { key: 'opacity', label: 'Opacity', value: picked.opacity, dflt: 1 }] as f (f.key)}
      <SliderRow
        name={f.label}
        label="{f.label} of the picked {what}"
        pos={pct.toSlider(Math.round(f.value * 100))}
        defaultPos={Math.round(pct.toSlider(f.dflt * 100))}
        value="{Math.round(f.value * 100)}%"
        rest={f.value === f.dflt}
        chars={4}
        oninput={(p) => app.updateSpot(uid, i, { [f.key]: pct.fromSlider(p) / 100 }, false)}
        onchange={() => app.commit()}
        onreset={() => app.updateSpot(uid, i, { [f.key]: f.dflt })}
      />
    {/each}
  {:else if placing}
    {@render size()}
  {/if}
</div>

<style>
  .spots-field {
    display: flex;
    flex-direction: column;
    --row-gap: 8px;
    gap: var(--row-gap);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .grow {
    flex: 1;
  }

  .count {
    font-size: 0.85rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .note {
    margin: 0;
    font-size: 0.8rem;
    line-height: 1.35;
  }

  .warn {
    color: var(--warn, var(--red));
  }

  .segmented {
    flex: none;
  }
</style>
