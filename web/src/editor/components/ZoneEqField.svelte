<script lang="ts">
  // Zone EQ's curve (photoRx D-67, layout C): the zones across, deep
  // shadow (8 stops under white) to white, with a gray ramp under them and
  // the photo's own zones behind the curve; up brightens a zone, down
  // darkens it, up to 2 stops. Under it, the curve as text, the map key and
  // the pipette.
  //
  // The map key shows the step's map on the stage in place of the picture:
  // the zones as the step measures them, after the edge-aware blur. Size
  // (the step's other setting, an ordinary slider under this) is judged by
  // it: regions should come out even, their borders sharp.
  //
  // The pipette arms the Hue EQ and Neutrals EQ picker: the spot's zone (its region's, as
  // the map has it) gets a point, ready to drag.
  import Contrast from '@lucide/svelte/icons/contrast';
  import Pipette from '@lucide/svelte/icons/pipette';
  import { app } from '../lib/app.svelte';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, spec, params }: { uid: string; spec: ParamInfo; params: Record<string, string> } = $props();

  const text = $derived(params[spec.name] ?? spec.default);
  const armed = $derived(!!app.colorPick && app.colorPick.uid === uid && app.colorPick.curve === 'zones' && !app.colorPick.note);
  const note = $derived(app.colorPick?.uid === uid ? app.colorPick.note : null);
  const mapOn = $derived(app.zoneMap.uid === uid);

  // The map goes when the card closes or the step goes.
  $effect(() => () => app.hideZoneMap(uid));

  /** Live update while dragging; history is recorded on `change`. */
  const live = (v: string) => app.setParam(uid, spec.name, v, false);
  const set = (v: string | null) => app.setParam(uid, spec.name, v, true);
</script>

<div class="zones">
  <CurveField {uid} {text} hue="zones" oninput={live} onchange={(v) => set(v)} />
  {#if note}<p class="note" role="status">{note}</p>{/if}
  <div class="row">
    <input
      class="num"
      type="text"
      value={text}
      onchange={(e) => {
        set(e.currentTarget.value);
        e.currentTarget.value = text;
      }}
      spellcheck="false"
      autocomplete="off"
      aria-label="Zone curve as text"
    />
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
      class:on={armed}
      onclick={() => app.toggleColorPick(uid, 'zones')}
      title="Pick a zone on the photo: drag the loupe onto it"
      aria-label="Pick on the photo"
      aria-pressed={armed}
    >
      <Pipette size={18} strokeWidth={1.75} />
    </button>
  </div>
</div>

<style>
  .zones {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* The curve's text form, for exact or pasted values (as Curves'). */
  .num {
    flex: 1;
    min-width: 0;
    font-size: 0.8rem;
  }

  .icon.on {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .note {
    margin: 0;
    color: var(--fg-dim);
    font-size: 0.85rem;
  }

  /* iPhones zoom the page into any field set under 16px. */
  @media (pointer: coarse) {
    .num {
      font-size: 16px;
    }
  }
</style>
