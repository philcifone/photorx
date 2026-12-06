<script lang="ts">
  // The curves of Hue EQ and Neutrals EQ (photoRx D-67, option A): one
  // editor, with a tab per curve the step has. Hue EQ's Hue, Saturation
  // and Brightness run round the hue circle; Neutrals EQ's Temperature and
  // Tint along the brightness (a tab of Hue EQ until Phil made it a step of
  // its own, 2026-12-05). A dot on a tab says its curve is not flat, so a
  // change on another tab is not forgotten. The tabs are the card's own,
  // not part of the recipe or its history.
  //
  // The pipette arms the color picker (the gray-point picker's loupe): the
  // color under it, as it reaches this step, puts a point on the open
  // curve where that color sits, ready to drag.
  import Pipette from '@lucide/svelte/icons/pipette';
  import { app } from '../lib/app.svelte';
  import { parseCurve, type HueCurve } from '../lib/curve';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, specs, params }: { uid: string; specs: ParamInfo[]; params: Record<string, string> } = $props();

  const TABS: { id: HueCurve; label: string }[] = [
    { id: 'hue', label: 'Hue' },
    { id: 'saturation', label: 'Saturation' },
    { id: 'brightness', label: 'Brightness' },
    { id: 'temperature', label: 'Temperature' },
    { id: 'tint', label: 'Tint' },
  ];

  /** The tabs for this step's curves. */
  const tabs = $derived(TABS.filter((t) => specs.some((s) => s.name === t.id)));
  let chosen = $state<HueCurve | null>(null);
  /** The curve on show: the one chosen, or the step's first. */
  const curve = $derived<HueCurve>(chosen ?? tabs[0]?.id ?? 'hue');
  /** Neutrals EQ's curves run along the brightness and tint grays. */
  const grays = $derived(curve === 'temperature' || curve === 'tint');
  const spec = $derived(specs.find((s) => s.name === curve) ?? specs[0]);
  const text = $derived(params[spec.name] ?? spec.default);

  /** Whether a curve changes anything: any point off the middle. */
  const changed = (name: string) => (parseCurve(params[name] ?? '') ?? []).some(([, y]) => y !== 128);

  /** The picker, armed for this curve; and why the last pick did nothing. */
  const armed = $derived(!!app.colorPick && app.colorPick.uid === uid && app.colorPick.curve === curve && !app.colorPick.note);
  const note = $derived(app.colorPick?.uid === uid ? app.colorPick.note : null);

  /** Live update while dragging; history is recorded on `change`. */
  const live = (v: string) => app.setParam(uid, spec.name, v, false);
  const set = (v: string | null) => app.setParam(uid, spec.name, v, true);
</script>

<div class="hue-curves">
  <div class="segmented" role="tablist" aria-label="Which curve">
    {#each tabs as t (t.id)}
      <button role="tab" aria-selected={curve === t.id} class:on={curve === t.id} onclick={() => (chosen = t.id)}>
        {t.label}
        {#if changed(t.id)}<span class="dot" aria-label="changed"></span>{/if}
      </button>
    {/each}
  </div>
  {#key curve}
    <CurveField {uid} {text} hue={curve} oninput={live} onchange={(v) => set(v)} />
  {/key}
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
      aria-label="{spec.name} curve as text"
    />
    <button
      class="icon"
      class:on={armed}
      onclick={() => app.toggleColorPick(uid, curve)}
      title={grays
        ? 'Pick a gray on the photo: drag the loupe onto it'
        : 'Pick a color on the photo: drag the loupe onto it'}
      aria-label="Pick on the photo"
      aria-pressed={armed}
    >
      <Pipette size={18} strokeWidth={1.75} />
    </button>
  </div>
</div>

<style>
  .hue-curves {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* Three tabs share a phone's width: tighter than the usual segments. */
  .segmented button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 4px 4px;
    font-size: 0.85rem;
  }

  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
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
