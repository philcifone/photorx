<!-- The strip under the photo, while its photos are gone through one by one. A
     tap shows a photo. A hold (or Ctrl or Shift with a click) starts marking
     several, and then a tap adds or takes out, as in the grid: the keys below
     work on those with the outline. The small box marks them all, or none. What has
     the outline has an X, to take it off the strip, and several a trash can. Each
     shows its flag, stars and label. -->
<script lang="ts">
  import Flag from '@lucide/svelte/icons/flag';
  import FlagOff from '@lucide/svelte/icons/flag-off';
  import Star from '@lucide/svelte/icons/star';
  import Square from '@lucide/svelte/icons/square';
  import SquareCheck from '@lucide/svelte/icons/square-check';
  import SquareMinus from '@lucide/svelte/icons/square-minus';
  import { hold } from 'rx-ui/hold';
  import { prefersReducedMotion } from 'svelte/motion';
  import PhotoWell from '../layouts/PhotoWell.svelte';
  import { thumbUrl } from '../lib/api';
  import { keyOf, type Kept } from '../lib/strip';

  import BinKey from './BinKey.svelte';
  import StripX from './StripX.svelte';

  let { list, at, many, onshow, onmark, onall, onremove }: {
    list: readonly Kept[];
    at: number;
    many: ReadonlySet<string>;
    onshow: (i: number) => void;
    onmark: (i: number, run: boolean) => void;
    /** Mark all of them, or with all marked none. */
    onall: () => void;
    /** Take these off the strip. */
    onremove: (gone: Kept[]) => void;
  } = $props();

  // A whole library may be on it: a stretch of it at a time is drawn.
  const STRETCH = 400;
  const from = $derived(Math.floor(at / STRETCH) * STRETCH);
  const drawn = $derived(list.slice(from, from + STRETCH));
  const rest = $derived(list.length - from - drawn.length);
  const whole = $derived(many.size === list.length);

  function tap(i: number, e: MouseEvent) {
    if (e.shiftKey) onmark(i, true);
    else if (many.size || e.ctrlKey || e.metaKey) onmark(i, false);
    else onshow(i);
  }

  // The one in view is in sight, and near the middle where there is room.
  let first = true;
  let start: HTMLElement;
  $effect(() => {
    const row = start.parentElement!;
    const el = row.querySelector<HTMLElement>(`[data-n="${at}"]`);
    if (!el) return;
    const left = el.offsetLeft + el.offsetWidth / 2 - row.clientWidth / 2;
    row.scrollTo({ left, behavior: first || prefersReducedMotion.current ? 'auto' : 'smooth' });
    first = false;
  });
</script>

<div class={['frames', { some: many.size > 0 }]}>
  <PhotoWell>
    <i bind:this={start}></i>
    {#if from}<span class="more">{from.toLocaleString()} before</span>{/if}
    {#each drawn as e, k (keyOf(e))}
      {const i = $derived(from + k)}
      {const on = $derived(many.size ? many.has(keyOf(e)) : i === at)}
      <div class={['th', { on, now: many.size > 0 && i === at, no: e.cell.flag === -1 }]} data-n={i}>
        <button
          class="face"
          aria-pressed={many.size ? on : undefined}
          aria-current={i === at ? 'true' : undefined}
          aria-label={e.one.name}
          title={e.one.name}
          onclick={(ev) => tap(i, ev)}
          oncontextmenu={(ev) => ev.preventDefault()}
          {@attach hold(() => onmark(i, false))}
        >
          <img src={thumbUrl(e.one, 'g')} alt="" draggable="false" loading="lazy" />
        </button>
        {#if e.cell.color}<i class="label" style:background="var(--label-{e.cell.color})"></i>{/if}
        {#if e.cell.flag || e.cell.rating}
          <span class="badge">
            {#if e.cell.flag === 1}<Flag size={11} strokeWidth={2} fill="currentColor" />{:else if e.cell.flag === -1}<span class="reject"><FlagOff size={11} strokeWidth={2} /></span>{/if}
            {#if e.cell.rating}<span class="stars"><Star size={10} strokeWidth={2} fill="currentColor" />{e.cell.rating}</span>{/if}
          </span>
        {/if}
        {#if on}<StripX says="Take {e.one.name} off the strip" onclick={() => onremove([e])} />{/if}
      </div>
    {/each}
    {#if rest > 0}<span class="more">{rest.toLocaleString()} more</span>{/if}
    {#snippet end()}
      {#if many.size > 1}<BinKey n={many.size} onremove={() => onremove(list.filter((e) => many.has(keyOf(e))))} />{/if}
      <button class="key call go" aria-pressed={whole} onclick={onall} title={whole ? 'Mark none' : 'Mark them all'} aria-label={whole ? 'Mark none' : 'Mark them all'}>
        {#if whole}<SquareCheck size={21} strokeWidth={2} />{:else if many.size}<SquareMinus size={21} strokeWidth={2} />{:else}<Square size={21} strokeWidth={2} />{/if}
      </button>
    {/snippet}
  </PhotoWell>
</div>

<style>
  /* As wide as the keys under it, however many photos there are. */
  .frames {
    width: 0;
    min-width: 100%;
  }

  .frames :global(.bar) {
    padding: 8px 10px 2px;
    background: none;
    box-shadow: none;
  }

  /* Until its picture is here, the shape of most. */
  .th img {
    aspect-ratio: auto 3 / 2;
  }

  .th {
    transition: opacity 0.15s;
  }

  .on {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .some .th:not(.on) {
    opacity: 0.42;
  }

  /* The grid's marks, small, at its foot: flag and stars in a pill, and the label
     a bar along the edge. */
  .label {
    position: absolute;
    inset: auto 0 0;
    height: 3px;
    border-radius: 0 0 3px 3px;
    pointer-events: none;
  }

  .badge {
    position: absolute;
    bottom: 5px;
    left: 50%;
    translate: -50% 0;
    display: flex;
    align-items: center;
    gap: 2px;
    height: 15px;
    padding: 0 3px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.62);
    color: #fff;
    font-size: 0.68rem;
    line-height: 1;
    pointer-events: none;
  }

  .badge > span {
    display: inline-flex;
    align-items: center;
    gap: 1px;
  }

  .reject {
    color: var(--label-red);
  }

  .stars {
    color: var(--label-yellow);
  }

  .no img {
    opacity: 0.45;
  }

  /* Which of the marked ones is in view. */
  .now::after {
    content: '';
    position: absolute;
    left: 22%;
    right: 22%;
    bottom: -6px;
    height: 3px;
    border-radius: 2px;
    background: var(--accent);
  }

  .more {
    flex: none;
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.86rem;
    white-space: nowrap;
  }
</style>
