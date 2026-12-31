<!-- RX-UI: one fill for whatever has a color: Color or Gradient, with its
     direction, length and middle. Grown from ShapeCard's own fill. -->
<script lang="ts">
  import SliderRow from 'rx-ui/SliderRow.svelte';
  import Swatches from 'rx-ui/Swatches.svelte';
  import type { Fill, Gradient } from './page';

  interface Props {
    fill: Fill | undefined;
    label: string;
    /** It can have none, said so. */
    none?: string;
    /** The color it takes when it had none. */
    start?: string;
    /** A change; `done` false while a finger is still down. */
    onchange: (fill: Fill | undefined, done: boolean) => void;
  }
  let { fill, label, none, start = '#d79921', onchange }: Props = $props();

  type Kind = 'none' | 'color' | 'gradient';
  const kind = $derived<Kind>(!fill ? 'none' : typeof fill === 'string' ? 'color' : 'gradient');
  const kinds = $derived<{ id: Kind; name: string }[]>([...(none ? [{ id: 'none' as const, name: none }] : []), { id: 'color', name: 'Color' }, { id: 'gradient', name: 'Gradient' }]);
  const first = $derived(!fill ? start : typeof fill === 'string' ? fill : fill.from);
  /** The gradient it had, for coming back to it. */
  let last: Gradient | null = null;

  function turnTo(to: Kind) {
    if (to === kind) return;
    if (fill && typeof fill !== 'string') last = fill;
    if (to === 'none') onchange(undefined, true);
    else if (to === 'color') onchange(first, true);
    else onchange({ ...(last ?? { to: first === '#b23a2e' ? '#d79921' : '#b23a2e' }), from: first }, true);
  }
  const g = $derived(fill && typeof fill !== 'string' ? fill : null);
  const change = (patch: Partial<Gradient>, done: boolean) => g && onchange({ ...g, ...patch }, done);
  const pct = (v: number) => `${Math.round(v * 100)}%`;
</script>

<div class="fill">
  <div class="segmented" role="radiogroup" aria-label={label}>
    {#each kinds as k (k.id)}
      <button role="radio" aria-checked={kind === k.id} class={{ on: kind === k.id }} onclick={() => turnTo(k.id)}>{k.name}</button>
    {/each}
  </div>
  {#if fill}<Swatches value={first} {label} onpick={(c, done) => (g ? change({ from: c }, done) : onchange(c, done))} />{/if}
  {#if g}
    <Swatches value={g.to} label="The far color" onpick={(to, done) => change({ to }, done)} />
    <div>
      <SliderRow
        name="Direction"
        pos={(g.turn ?? 0) + 180}
        max={360}
        defaultPos={180}
        middle
        value="{g.turn ?? 0}°"
        chars={5}
        rest={!g.turn}
        oninput={(p) => change({ turn: p - 180 || undefined }, false)}
        onchange={() => change({}, true)}
        onreset={() => change({ turn: undefined }, true)}
      />
      <SliderRow
        name="Length"
        pos={Math.round((g.len ?? 1) * 100)}
        max={200}
        defaultPos={100}
        value={pct(g.len ?? 1)}
        chars={5}
        rest={g.len === undefined || g.len === 1}
        oninput={(p) => change({ len: p / 100 }, false)}
        onchange={() => change({}, true)}
        onreset={() => change({ len: undefined }, true)}
      />
      <SliderRow
        name="Middle"
        pos={Math.round((g.mid ?? 0.5) * 100)}
        max={100}
        defaultPos={50}
        middle
        value={pct(g.mid ?? 0.5)}
        chars={5}
        rest={g.mid === undefined || g.mid === 0.5}
        oninput={(p) => change({ mid: p / 100 }, false)}
        onchange={() => change({}, true)}
        onreset={() => change({ mid: undefined }, true)}
      />
    </div>
  {/if}
</div>

<style>
  .fill {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
  }
</style>
