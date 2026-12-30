<!-- The strip under the photo, while its photos are gone through one by one. A
     tap shows a photo. A hold (or Ctrl or Shift with a click) starts marking
     several, and then a tap adds or takes out, as in the grid: the keys below
     work on those with the outline. The small box marks them all, or none. -->
<script lang="ts">
  import Square from '@lucide/svelte/icons/square';
  import SquareCheck from '@lucide/svelte/icons/square-check';
  import SquareMinus from '@lucide/svelte/icons/square-minus';
  import { hold } from 'rx-ui/hold';
  import { prefersReducedMotion } from 'svelte/motion';
  import PhotoWell from '../layouts/PhotoWell.svelte';
  import { thumbUrl } from '../lib/api';
  import { keyOf, type Kept } from '../lib/strip';

  let { list, at, many, onshow, onmark, onall }: {
    list: readonly Kept[];
    at: number;
    many: ReadonlySet<string>;
    onshow: (i: number) => void;
    onmark: (i: number, run: boolean) => void;
    /** Mark all of them, or with all marked none. */
    onall: () => void;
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
      <button
        class={['th', { on, now: many.size > 0 && i === at }]}
        data-n={i}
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
    {/each}
    {#if rest > 0}<span class="more">{rest.toLocaleString()} more</span>{/if}
    {#snippet end()}
      <button class={['raised glow all', { lit: many.size > 0 }]} aria-pressed={whole} onclick={onall} title={whole ? 'Mark none' : 'Mark them all'} aria-label={whole ? 'Mark none' : 'Mark them all'}>
        {#if whole}<SquareCheck size={18} strokeWidth={1.75} />{:else if many.size}<SquareMinus size={18} strokeWidth={1.75} />{:else}<Square size={18} strokeWidth={1.75} />{/if}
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
    padding: 10px 10px 2px;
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
    outline: 2.5px solid var(--accent);
    outline-offset: 1.5px;
  }

  .some .th:not(.on) {
    opacity: 0.42;
  }

  /* Which of the marked ones is in view. */
  .now::after {
    content: '';
    position: absolute;
    left: 22%;
    right: 22%;
    bottom: -7px;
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

  .all {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    padding: 0;
  }
</style>
