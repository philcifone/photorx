<script lang="ts">
  // Detail EQ's curve (photoRx D-67, option B): the size of detail across,
  // large shapes at the left and fine texture at the right; up brings a
  // size out, down softens it. The picture's brightness is drawn behind
  // it, and the curve as text under it. Midtones, the step's other
  // setting, is an ordinary slider under this.
  import { app } from '../lib/app.svelte';
  import type { ParamInfo } from '../lib/types';
  import CurveField from './CurveField.svelte';

  let { uid, spec, params }: { uid: string; spec: ParamInfo; params: Record<string, string> } = $props();

  const text = $derived(params[spec.name] ?? spec.default);

  /** Live update while dragging; history is recorded on `change`. */
  const live = (v: string) => app.setParam(uid, spec.name, v, false);
  const set = (v: string | null) => app.setParam(uid, spec.name, v, true);
</script>

<div class="detail">
  <CurveField {uid} {text} hue="detail" oninput={live} onchange={(v) => set(v)} />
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
    aria-label="Detail curve as text"
  />
</div>

<style>
  .detail {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* The curve's text form, for exact or pasted values (as Curves'). */
  .num {
    min-width: 0;
    font-size: 0.8rem;
  }

  /* iPhones zoom the page into any field set under 16px. */
  @media (pointer: coarse) {
    .num {
      font-size: 16px;
    }
  }
</style>
