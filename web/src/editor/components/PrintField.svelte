<script lang="ts">
  // Print's zones: the curve field with eleven dots that stay put, 0 (black)
  // to X (paper white), and the photo's own zones behind them. Under it, the
  // map key (the areas as this step sees them, as Zone EQ's) and the
  // pipette: press the photo and drag up or down, and that spot's zone moves.
  import Contrast from '@lucide/svelte/icons/contrast';
  import Pipette from '@lucide/svelte/icons/pipette';
  import { app } from '../lib/app.svelte';
  import { ZONES } from '../lib/zones';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, spec, params }: { uid: string; spec: ParamInfo; params: Record<string, string> } = $props();

  const text = $derived(params[spec.name] ?? spec.default);
  const pick = $derived(app.dotPick?.uid === uid ? app.dotPick : null);
  const mapOn = $derived(app.zoneMap.uid === uid);
  const scale = $derived(pick ? { ...ZONES, hint: 'Press the photo, drag up or down.' } : ZONES);

  // The map goes when the card closes or the step goes.
  $effect(() => () => app.hideZoneMap(uid));
</script>

<CurveField
  {uid}
  {text}
  dots={scale}
  lit={pick?.lit ?? null}
  oninput={(v) => app.setParam(uid, spec.name, v, false)}
  onchange={(v) => app.setParam(uid, spec.name, v, true)}
>
  {#snippet keys()}
    <button
      class="icon"
      class:on={mapOn}
      onclick={() => app.toggleZoneMap(uid)}
      title="Show the zones on the photo, as this step sees them"
      aria-label="Show the zone map"
      aria-pressed={mapOn}
    >
      <Contrast size={18} strokeWidth={1.75} />
    </button>
    <button
      class="icon"
      class:on={!!pick}
      onclick={() => app.toggleDotPick(uid, spec.name, ZONES)}
      title="Change a zone from the photo: press it and drag up or down"
      aria-label="Drag on the photo"
      aria-pressed={!!pick}
    >
      <Pipette size={18} strokeWidth={1.75} />
    </button>
  {/snippet}
</CurveField>

<style>
  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }
</style>
