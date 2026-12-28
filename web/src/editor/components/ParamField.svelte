<!-- RX-UI: a parameter's control, also in glitchRx, drifted. -->
<script lang="ts">
  // Editor for one effect parameter, chosen by its kind:
  //   int / float  slider (log scale for wide ranges) + exact number
  //   choice       a segmented control when the options fit on one line
  //                (as drawings for wave shapes), a dropdown otherwise
  //                (Phil wants to see the options)
  //   set          a row of toggles (color dots for color ranges)
  //   size         text (rows, px, % or bytes) + log slider for rows, px and %
  //   region       one two-handle slider while both ends are percents, + text;
  //                dragging draws the band on the preview
  //   curve        a curve editor (CurveField) + text
  //   spots        photoRx: Retouch's spots (SpotsField), placed on the photo
  // Sliders update the preview live and record one history entry on release.
  import type { Snippet } from 'svelte';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import { app } from '../lib/app.svelte';
  import { hold } from 'rx-ui/hold';
  import { percentScale, pxScale, rowsScale, sliderScale } from 'rx-ui/slider';
  import type { ParamInfo } from '../lib/types';
  import DualRange from 'rx-ui/DualRange.svelte';
  import InfoKey from 'rx-ui/InfoKey.svelte';
  import { valueChars } from 'rx-ui/rowfit';
  import SliderRow from 'rx-ui/SliderRow.svelte';
  import CurveField from './CurveField.svelte';
  import SetField from './SetField.svelte';
  import SpotsField from './SpotsField.svelte';
  import { DRAWINGS, drawn } from '../lib/waves';
  import { settingLabel, settingStep } from '../lib/labels';
  import { mixed } from '../lib/tabs';
  import { showsHelp } from '../lib/plain';

  let {
    uid,
    spec,
    value,
    label,
    help,
    targets,
    labels = [],
  }: {
    uid: string;
    spec: ParamInfo;
    value: string | undefined;
    /** The name shown, when not the parameter's own (a tab's `hue` for `reds_hue`). */
    label?: string;
    /** The help line, when not the parameter's own. */
    help?: string;
    /** Several settings edited together (Hue and saturation's colors), with
     *  their tabs' names for the help line; `spec` is the first's. As
     *  glitchRx 0.11.0's. */
    targets?: string[];
    labels?: string[];
  } = $props();

  /** The settings this field sets: one, or several alike. */
  const names = $derived(targets?.length ? targets : [spec.name]);
  /** Several with different values: the field reads "mixed" (option 2A). */
  const mix = $derived.by(() => {
    if (names.length < 2) return null;
    const m = mixed(names, labels, spec, app.step(uid)?.params ?? {});
    return m.value === null ? m : null;
  });
  const text = $derived(
    names.length > 1 ? (mix ? spec.default : (app.step(uid)?.params[names[0]] ?? spec.default)) : (value ?? spec.default),
  );
  const overridden = $derived(
    names.length > 1 ? names.some((n) => app.step(uid)?.params[n] !== undefined) : value !== undefined,
  );
  const shownHelp = $derived(mix ? mix.each : (help ?? spec.help));
  /** photoRx: common tools go without the line (plain.ts), except while it
   *  gives the values several tabs differ in. */
  const helps = $derived(!!mix || showsHelp(app.step(uid)?.effect, spec.name));
  const id = $derived(`${uid}-${spec.name}`);
  /** Its name held: the picture (and the control) show the default. */
  const peeking = $derived(app.defaultPeek?.uid === uid && app.defaultPeek.name === spec.name);
  /** photoRx: a label of its own where the saved name reads poorly (labels.ts). */
  const own = $derived(settingLabel(app.step(uid)?.effect, label ?? spec.name));

  /** What it does shows under its name, after a tap on the (i). */
  let helpOpen = $state(false);

  const numeric = $derived(spec.kind === 'int' || spec.kind === 'float');
  const scale = $derived(numeric ? sliderScale(spec.min ?? 0, spec.max ?? 1, spec.kind === 'int') : null);

  /** photoRx: a slider that moves in steps of its own (a paper's half grades). */
  const notch = $derived(settingStep(app.step(uid)?.effect, spec.name));
  const notched = (v: number) => (notch ? Math.round(v / notch) * notch : v);

  /** Live update while dragging; history is recorded on `change`. */
  const live = (v: string) =>
    names.length > 1 ? app.setParams(uid, names, v, false) : app.setParam(uid, spec.name, v, false);
  const set = (v: string | null) =>
    names.length > 1 ? app.setParams(uid, names, v, true) : app.setParam(uid, spec.name, v, true);

  /**
   * Apply a typed value, then show the canonical one. Without the reset, a
   * field could keep showing text that was rejected or normalized (an
   * invalid number reads as "" and falls back to the default), because the
   * bound value itself did not change.
   */
  function commitField(el: HTMLInputElement) {
    if (el.type === 'number' && el.value === '' && el.validity.badInput) {
      el.value = text; // not a number: keep the current value
      return;
    }
    set(el.value);
    el.value = text;
  }

  // Size: a value in rows or percent gets a log slider in that unit.
  const pct = (s: string) => {
    const m = /^\s*([\d.]+)\s*%\s*$/.exec(s);
    return m ? Number(m[1]) : null;
  };
  const pxs = (s: string) => {
    const m = /^\s*(\d+)\s*px\s*$/.exec(s);
    return m ? Number(m[1]) : null;
  };
  const rows = (s: string) => {
    const m = /^\s*([\d.]+)\s*rows?\s*$/.exec(s);
    return m ? Number(m[1]) : null;
  };
  const sizeSlider = $derived.by(() => {
    if (spec.kind !== 'size') return null;
    const p = pct(text);
    // The default gets a tick only when it is in the same unit.
    if (p !== null) {
      const d = pct(spec.default);
      return { scale: percentScale, value: p, unit: '%', dflt: d === null ? null : Math.round(percentScale.toSlider(d)) };
    }
    const x = pxs(text);
    if (x !== null) {
      const d = pxs(spec.default);
      return { scale: pxScale, value: x, unit: 'px', dflt: d === null ? null : Math.round(pxScale.toSlider(d)) };
    }
    const r = rows(text);
    if (r !== null) {
      const d = rows(spec.default);
      return { scale: rowsScale, value: r, unit: 'rows', dflt: d === null ? null : Math.round(rowsScale.toSlider(d)) };
    }
    return null;
  });

  /**
   * Choices as a segmented control when they fit a phone's card: a few
   * short words, or up to five drawings. Longer lists keep the dropdown.
   * The numbers are mirrored by the core's `every_choice_fits_the_tabs`
   * test (effects/mod.rs); change both together.
   */
  const pictures = $derived(drawn(spec.choices ?? []));
  const segmented = $derived.by(() => {
    const c = spec.choices ?? [];
    return spec.kind === 'choice' && c.length <= 5 && (pictures || c.join('').length <= 28);
  });

  /** Live value from a slider position; the default exactly when on its tick. */
  function slide(p: number, dflt: number | null, value: () => string) {
    live(p === dflt ? spec.default : value());
  }

  // Region: START:END with both ends in percent gets two sliders.
  const region = $derived.by(() => {
    if (spec.kind !== 'region') return null;
    const [a, b] = text.split(':');
    const s = pct(a ?? '');
    const e = pct(b ?? '');
    return s === null || e === null ? null : { s, e };
  });

  /** Live region change from a handle; the preview draws the band. */
  function dragRegion(s: number, e: number) {
    app.showRegion(s, e);
    live(`${s}%:${e}%`);
  }

  function endRegion() {
    app.commit();
    app.hideRegion();
  }
</script>

{#snippet row(slider: { pos: number; dflt: number | null; at: (p: number) => string } | null, type: 'number' | 'text', span?: Snippet)}
  <SliderRow
    name={own ?? label ?? spec.name}
    label="{spec.name} slider"
    pos={slider?.pos}
    defaultPos={slider?.dflt}
    oninput={(p) => slider && slide(p, slider.dflt, () => slider.at(p))}
    onchange={() => app.commit()}
    onreset={() => set(null)}
    value={mix ? '' : text}
    rest={!overridden}
    chars={Math.max(valueChars(spec, text), mix ? 5 : 0)}
    field={{
      id,
      type,
      min: numeric ? spec.min : undefined,
      max: numeric ? spec.max : undefined,
      step: spec.kind === 'int' ? 1 : numeric ? (notch ?? 0.01) : undefined,
      placeholder: mix ? 'mixed' : undefined,
      onchange: commitField,
    }}
    help={helps ? shownHelp : undefined}
    title={helps ? undefined : shownHelp}
    onpeek={() => app.peekDefault(uid, spec.name)}
    onpeekend={() => app.endDefaultPeek()}
    {peeking}
    children={span}
  />
{/snippet}

{#snippet band()}
  {#if region}
    <DualRange
      lo={region.s}
      hi={region.e}
      labelLo="region start (percent from the top)"
      labelHi="region end (percent from the top)"
      oninput={dragRegion}
      onchange={endRegion}
    />
  {/if}
{/snippet}

{#if numeric && scale}
  {@render row({ pos: scale.toSlider(Number(text)), dflt: Math.round(scale.toSlider(Number(spec.default))), at: (p) => String(notched(scale.fromSlider(p))) }, 'number')}
{:else if spec.kind === 'size' && sizeSlider}
  {@const sl = sizeSlider}
  {@render row({ pos: sl.scale.toSlider(sl.value), dflt: sl.dflt, at: (p) => `${sl.scale.fromSlider(p)}${sl.unit}` }, 'text')}
{:else if region}
  {@render row(null, 'text', band)}
{:else}
<div class="field">
  <div class="top">
    <!-- Hold the name to see the picture with this setting at its default;
         let go for the value again (a peek, not a change). -->
    <label
      for={id}
      title={`${shownHelp}\nHold to see the default`}
      class:own={!!own}
      class:peeking
      class:moved={overridden || peeking}
      {@attach hold(() => app.peekDefault(uid, spec.name), { onend: () => app.endDefaultPeek() })}
    >{own ?? label ?? spec.name}</label>
    {#if helps}<InfoKey bind:open={helpOpen} name={own ?? label ?? spec.name} title={shownHelp} />{/if}
    <span class="space"></span>
    <!-- It stays when at the default (dimmed), so the row never changes height. -->
    <button
      class="icon reset"
      onclick={() => set(null)}
      disabled={!overridden}
      title="Back to the default ({spec.default})"
      aria-label="Reset {spec.name}"
    >
      <RotateCcw size={14} strokeWidth={2} />
    </button>
  </div>
  {#if helps && helpOpen}<p class="help">{shownHelp}</p>{/if}

  {#if spec.kind === 'choice' && segmented}
    <div class="segmented choice" role="radiogroup" aria-label={spec.name}>
      {#each spec.choices ?? [] as c (c)}
        <button
          role="radio"
          aria-checked={text === c}
          aria-label={pictures ? c : undefined}
          title={pictures ? c : undefined}
          class:on={text === c}
          onclick={() => set(c === spec.default ? null : c)}
        >
          {#if pictures}
            <svg class="wave" viewBox="0 0 24 24" aria-hidden="true"><path d={DRAWINGS[c]} /></svg>
          {:else}{c}{/if}
        </button>
      {/each}
    </div>
  {:else if spec.kind === 'choice'}
    <select {id} value={text} onchange={(e) => set(e.currentTarget.value)}>
      {#each spec.choices ?? [] as c (c)}<option value={c}>{c}</option>{/each}
    </select>
  {:else if spec.kind === 'set'}
    <SetField {id} options={spec.choices ?? []} {text} onchange={(v) => set(v)} />
  {:else if spec.kind === 'curve' || spec.kind === 'eq-curve'}
    <CurveField {uid} {text} eq={spec.kind === 'eq-curve'} oninput={live} onchange={(v) => set(v)} />
    <input
      {id}
      class="num wide"
      type="text"
      value={text}
      onchange={(e) => commitField(e.currentTarget)}
      spellcheck="false"
      autocomplete="off"
      aria-label="{spec.name} as text"
    />
  {:else if spec.kind === 'spots'}
    <!-- photoRx (0.13.0): Retouch's spots, placed on the photo. -->
    <SpotsField {uid} />
  {:else if spec.kind === 'size' || spec.kind === 'region'}
    <!-- One a slider cannot show (bytes, rows): typed. -->
    <input
      {id}
      class="num"
      type="text"
      value={text}
      onchange={(e) => commitField(e.currentTarget)}
      spellcheck="false"
      autocomplete="off"
    />
  {/if}
</div>
{/if}

<style>
  /* A wave drawing in a tab: Lucide's stroke, the text's color. */
  .wave {
    display: block;
    width: 26px;
    height: 22px;
    margin: 0 auto;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.75;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  label {
    font-size: 0.85rem;
    color: var(--fg-dim);
    text-transform: capitalize;
    /* Held for a peek: no text selection or callout under the finger. */
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    transition: color 0.15s ease;
  }

  /* A setting away from its default can be held for a peek. */
  label.moved {
    cursor: pointer;
  }

  label.peeking {
    color: var(--accent);
  }

  /* A label of photoRx's own is written as it should read. */
  label.own {
    text-transform: none;
  }

  .space {
    flex: 1;
  }

  .help {
    margin: 0;
    font-size: 0.8rem;
    line-height: 1.35;
    color: var(--fg-dim);
  }

  .reset:disabled {
    opacity: 0.3;
  }

  .reset {
    min-height: 24px;
    min-width: 24px;
    padding: 3px;
    align-self: center;
  }

  /* Every option in view, the card's width. */
  .choice {
    display: flex;
    width: 100%;
  }

  .choice button {
    flex: 1;
    min-width: 0;
    padding-left: 2px;
    padding-right: 2px;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }

  .num {
    width: 8ch;
    flex: none;
    text-align: right;
  }

  /* A curve's text form, for exact or pasted values. */
  .num.wide[type='text'] {
    width: 100%;
    text-align: left;
    font-size: 0.8rem;
  }

  .num[type='text'] {
    width: 10ch;
  }

  @media (pointer: coarse) {
    .reset {
      min-height: 32px;
      min-width: 32px;
    }
  }
</style>
