<script lang="ts">
  // Gray Mix: the curve field with seven dots that stay put, a color each,
  // over the photo's own colors, and the pipette: press a color on the photo
  // and drag up or down. Below, the filters and films: a key only moves the
  // dots above it, which are then yours to change.
  import Pipette from '@lucide/svelte/icons/pipette';
  import { app } from '../lib/app.svelte';
  import { GLASSES, GRAYS, glassCurve, glassOf } from '../lib/grays';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, spec, params }: { uid: string; spec: ParamInfo; params: Record<string, string> } = $props();

  const text = $derived(params[spec.name] ?? spec.default);
  const pick = $derived(app.dotPick?.uid === uid ? app.dotPick : null);
  const scale = $derived(pick ? { ...GRAYS, hint: 'Press a color on the photo, drag up or down.' } : GRAYS);
  const current = $derived(glassOf(text));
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
      class:on={!!pick}
      onclick={() => app.toggleDotPick(uid, spec.name, GRAYS)}
      title="Change a color from the photo: press it and drag up or down"
      aria-label="Drag on the photo"
      aria-pressed={!!pick}
    >
      <Pipette size={18} strokeWidth={1.75} />
    </button>
  {/snippet}
</CurveField>
<div class="keys" role="group" aria-label="Filters and films">
  {#each GLASSES as g (g.id)}
    <button
      class="raised"
      class:on={current === g.id}
      aria-pressed={current === g.id}
      aria-label={g.name}
      title={g.name}
      onclick={() => app.setParam(uid, spec.name, glassCurve(g))}
    >
      {#if g.short}{g.short}{:else}<i style:background={g.glass}></i>{/if}
    </button>
  {/each}
</div>

<style>
  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .keys {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: 6px;
  }

  .keys button {
    min-width: 0;
    min-height: 38px;
    padding: 0;
    font-size: 0.7rem;
    font-weight: 500;
    color: var(--fg);
  }

  .keys .on {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  /* A round of colored glass; no filter is an empty ring. */
  .keys i {
    display: block;
    margin: auto;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg) 35%, transparent);
  }
</style>
