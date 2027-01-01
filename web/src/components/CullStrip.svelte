<!-- The strip under the photo, while its photos are gone through one by one: a tap
     shows a photo, and the keys below work on those with the outline. The small box
     marks them all, or none. Each shows its flag, stars and label. -->
<script lang="ts">
  import Flag from '@lucide/svelte/icons/flag';
  import FlagOff from '@lucide/svelte/icons/flag-off';
  import Star from '@lucide/svelte/icons/star';
  import Square from '@lucide/svelte/icons/square';
  import SquareCheck from '@lucide/svelte/icons/square-check';
  import SquareMinus from '@lucide/svelte/icons/square-minus';
  import { thumbUrl } from '../lib/api';
  import { keyOf, type Kept } from '../lib/strip';
  import FilmStrip from './FilmStrip.svelte';

  let { list, at, many, onshow, onmark, onall, onremove }: {
    list: readonly Kept[];
    at: number;
    many: ReadonlySet<string>;
    onshow: (i: number) => void;
    onmark: (i: number, run: boolean) => void;
    /** Mark all of them, or with all marked none. */
    onall: () => void;
    /** Take these off the strip. */
    onremove: (gone: ReadonlySet<string>) => void;
  } = $props();

  // A whole library may be on it: a stretch of it at a time is drawn.
  const STRETCH = 400;
  const from = $derived(Math.floor(at / STRETCH) * STRETCH);
  const drawn = $derived(list.slice(from, from + STRETCH));
  const whole = $derived(many.size === list.length);
  const placeOf = (key: string) => list.findIndex((e) => keyOf(e) === key);
</script>

<div class="frames">
  <FilmStrip
    list={drawn}
    key={keyOf}
    about={(e) => ({ name: e.one.name, url: thumbUrl(e.one, 'g'), off: `Take ${e.one.name} off the strip` })}
    at={keyOf(list[at])}
    {many}
    inView
    before={from}
    after={list.length - from - drawn.length}
    ontap={(k) => onshow(placeOf(k))}
    onmark={(k, run) => onmark(placeOf(k), run)}
    {onremove}
    faint={(e) => e.cell.flag === -1}
  >
    {#snippet over(e)}
      {#if e.cell.color}<i class="label" style:background="var(--label-{e.cell.color})"></i>{/if}
      {#if e.cell.flag || e.cell.rating}
        <span class="badge">
          {#if e.cell.flag === 1}<Flag size={11} strokeWidth={2} fill="currentColor" />{:else if e.cell.flag === -1}<span class="reject"><FlagOff size={11} strokeWidth={2} /></span>{/if}
          {#if e.cell.rating}<span class="stars"><Star size={10} strokeWidth={2} fill="currentColor" />{e.cell.rating}</span>{/if}
        </span>
      {/if}
    {/snippet}
    {#snippet end()}
      <button class="key call go" aria-pressed={whole} onclick={onall} title={whole ? 'Mark none' : 'Mark them all'} aria-label={whole ? 'Mark none' : 'Mark them all'}>
        {#if whole}<SquareCheck size={21} strokeWidth={2} />{:else if many.size}<SquareMinus size={21} strokeWidth={2} />{:else}<Square size={21} strokeWidth={2} />{/if}
      </button>
    {/snippet}
  </FilmStrip>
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
</style>
