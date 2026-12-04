<!-- One step of an edit (SPEC 15.6, option A, Phil, 2026-12-04): a card in
     the steps column, after glitchRx's step cards: the tool's icon and
     name, keys to move it up or down and to remove it, then a control for
     each setting. Sliders show their value; a double click (or tap on the
     value) puts a setting back to its default.

     Changes come out two ways, as in glitchRx: `oninput` while a slider or
     a curve point moves (the preview follows), `onchange` when it settles
     (recorded for undo and saved). -->
<script lang="ts">
  import { ChevronDown, ChevronUp, Lock, X } from '@lucide/svelte';
  import type { ParamInfo, StepData, ToolInfo } from '../lib/api';
  import {
    choiceLabel,
    fromSlider,
    labelOf,
    shown,
    SLIDER_MAX,
    toSlider,
    valueOf,
  } from '../lib/steps';
  import CurveField from './CurveField.svelte';
  import { toolIcon } from '../lib/toolicons';

  let {
    step,
    tool,
    first,
    last,
    oninput,
    onchange,
    onmove,
    onremove,
  }: {
    step: StepData;
    /** Null for a step photoRx does not offer (a glitchRx step): locked. */
    tool: ToolInfo | null;
    first: boolean;
    last: boolean;
    /** A setting moving: preview it. */
    oninput: (name: string, value: string) => void;
    /** A setting settled: record and save it. */
    onchange: (name: string, value: string) => void;
    onmove: (by: number) => void;
    onremove: () => void;
  } = $props();

  const Icon = $derived(toolIcon(step.effect));
  const title = $derived(tool?.name ?? step.effect);

  /** A number setting as it reads beside its slider. */
  function shownValue(p: ParamInfo, v: string): string {
    if (p.name === 'opacity') return `${Math.round(Number(v) * 100)}%`;
    return v;
  }

  /** Toggle one family in an HSL color set; "all" stands alone. */
  function toggleSet(p: ParamInfo, c: string) {
    const now = valueOf(step, p);
    if (c === 'all') return onchange(p.name, 'all');
    const have = now === 'all' ? [] : now.split('+');
    const next = have.includes(c) ? have.filter((x) => x !== c) : [...have, c];
    // In the tool's own order, so the file reads the same however chosen.
    const ordered = (p.choices ?? []).filter((x) => next.includes(x));
    onchange(p.name, ordered.length ? ordered.join('+') : 'all');
  }
</script>

<article class="step" class:locked={!tool}>
  <header>
    <span class="icon"><Icon size={18} strokeWidth={1.75} /></span>
    <h3>{title}</h3>
    {#if tool}
      <button class="icon-btn small" disabled={first} onclick={() => onmove(-1)} aria-label="Move up" title="Move up">
        <ChevronUp size={18} strokeWidth={1.75} />
      </button>
      <button class="icon-btn small" disabled={last} onclick={() => onmove(1)} aria-label="Move down" title="Move down">
        <ChevronDown size={18} strokeWidth={1.75} />
      </button>
    {:else}
      <span class="note" title="Only editable in glitchRx"><Lock size={14} strokeWidth={1.75} /> glitchRx</span>
    {/if}
    <button class="icon-btn small" onclick={onremove} aria-label="Remove {title}" title="Remove this step">
      <X size={18} strokeWidth={1.75} />
    </button>
  </header>

  {#if tool}
    <div class="fields">
      {#each tool.params.filter((p) => shown(step, p, tool)) as p (p.name)}
        {@const v = valueOf(step, p)}
        {#if p.kind === 'int' || p.kind === 'float'}
          {@const pos = toSlider(p, Number(v))}
          <label class="field" title={p.help}>
            <span class="row">
              <span class="name">{labelOf(p.name)}</span>
              <button
                class="value"
                class:changed={v !== p.default}
                onclick={() => onchange(p.name, p.default)}
                title="Back to {shownValue(p, p.default)}"
                aria-label="{labelOf(p.name)} {shownValue(p, v)}. Reset">{shownValue(p, v)}</button
              >
            </span>
            <input
              type="range"
              min="0"
              max={SLIDER_MAX}
              step="1"
              value={pos}
              style:--pct="{(pos / SLIDER_MAX) * 100}%"
              aria-label={labelOf(p.name)}
              oninput={(e) => oninput(p.name, fromSlider(p, Number(e.currentTarget.value)))}
              onchange={(e) => onchange(p.name, fromSlider(p, Number(e.currentTarget.value)))}
              ondblclick={() => onchange(p.name, p.default)}
            />
          </label>
        {:else if p.kind === 'choice'}
          <div class="field" title={p.help}>
            <span class="name">{labelOf(p.name)}</span>
            <div class="choices" role="radiogroup" aria-label={labelOf(p.name)}>
              {#each p.choices ?? [] as c (c)}
                <button
                  class="key"
                  class:on={v === c}
                  role="radio"
                  aria-checked={v === c}
                  onclick={() => onchange(p.name, c)}>{choiceLabel(c)}</button
                >
              {/each}
            </div>
          </div>
        {:else if p.kind === 'set'}
          <div class="field" title={p.help}>
            <span class="name">{labelOf(p.name)}</span>
            <div class="choices" role="group" aria-label={labelOf(p.name)}>
              <button class="key" class:on={v === 'all'} aria-pressed={v === 'all'} onclick={() => toggleSet(p, 'all')}
                >All</button
              >
              {#each p.choices ?? [] as c (c)}
                {@const on = v.split('+').includes(c)}
                <button class="key" class:on aria-pressed={on} onclick={() => toggleSet(p, c)}>{choiceLabel(c)}</button>
              {/each}
            </div>
          </div>
        {:else if p.kind === 'curve'}
          <div class="field">
            <CurveField text={v} oninput={(t) => oninput(p.name, t)} onchange={(t) => onchange(p.name, t)} />
          </div>
        {/if}
      {/each}
    </div>
  {:else}
    <p class="locked-note">Made in glitchRx: kept and shown, only editable there.</p>
  {/if}
</article>

<style>
  .step {
    background: var(--card);
    border-radius: var(--radius-lg);
    padding: 6px 12px 12px;
  }
  .step.locked {
    opacity: 0.6;
  }
  header {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .icon {
    display: inline-grid;
    place-items: center;
    width: 28px;
    color: var(--accent);
  }
  h3 {
    flex: 1;
    margin: 0;
    font-family: var(--font);
    font-size: 1rem;
    font-weight: 600;
  }
  .icon-btn.small {
    min-width: 34px;
    min-height: 34px;
  }
  .note {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 0.8rem;
    color: var(--fg-dim);
  }
  .fields {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 4px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .name {
    font-size: 0.85rem;
    color: var(--fg-dim);
  }
  /* The value: dim at the default, the text color once changed; a tap
     puts it back. */
  .value {
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    color: var(--fg-dim);
    padding: 2px 4px;
    border-radius: 6px;
  }
  .value.changed {
    color: var(--fg);
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .choices .key {
    width: auto;
    min-width: 0;
    height: 32px;
    padding: 0 10px;
    border-radius: 8px;
    font-size: 0.85rem;
  }
  .locked-note {
    margin: 4px 0 0;
    font-size: 0.85rem;
    color: var(--fg-dim);
  }
</style>
