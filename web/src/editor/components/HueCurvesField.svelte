<script lang="ts">
  // The Hue curves step's three curves (photoRx D-67, option A): one
  // editor, with tabs for which curve it shows. A dot on a tab says that
  // curve is not flat, so a change on another tab is not forgotten. The
  // tab is the card's own, not part of the recipe or its history.
  import { app } from '../lib/app.svelte';
  import { parseCurve, type HueCurve } from '../lib/curve';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, specs, params }: { uid: string; specs: ParamInfo[]; params: Record<string, string> } = $props();

  const LABEL: Record<HueCurve, string> = { hue: 'Hue', saturation: 'Saturation', brightness: 'Brightness' };

  let tab = $state<HueCurve>('hue');
  const spec = $derived(specs.find((s) => s.name === tab) ?? specs[0]);
  const text = $derived(params[spec.name] ?? spec.default);

  /** Whether a curve changes anything: any point off the middle. */
  const changed = (name: string) => (parseCurve(params[name] ?? '') ?? []).some(([, y]) => y !== 128);

  /** Live update while dragging; history is recorded on `change`. */
  const live = (v: string) => app.setParam(uid, spec.name, v, false);
  const set = (v: string | null) => app.setParam(uid, spec.name, v, true);
</script>

<div class="hue-curves">
  <div class="segmented" role="tablist" aria-label="Which curve">
    {#each specs as s (s.name)}
      {@const name = s.name as HueCurve}
      <button role="tab" aria-selected={tab === name} class:on={tab === name} onclick={() => (tab = name)} title={s.help}>
        {LABEL[name] ?? s.name}
        {#if changed(name)}<span class="dot" aria-label="changed"></span>{/if}
      </button>
    {/each}
  </div>
  {#key tab}
    <CurveField {uid} {text} hue={tab} oninput={live} onchange={(v) => set(v)} />
  {/key}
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
    aria-label="{LABEL[tab]} curve as text"
  />
</div>

<style>
  .hue-curves {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .segmented button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 4px 6px;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  /* The curve's text form, for exact or pasted values (as Curves'). */
  .num {
    width: 100%;
    font-size: 0.8rem;
  }

  /* iPhones zoom the page into any field set under 16px. */
  @media (pointer: coarse) {
    .num {
      font-size: 16px;
    }
  }
</style>
