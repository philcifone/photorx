<!-- A camera's card, opened like a folder: its photos by day, the new ones
     chosen. A tap takes or leaves one; a day's head, the whole day. Import is
     the bar's green tab (App.svelte). Nothing here is in the library yet, so
     there are no flags or stars, and nothing on the card is ever changed. -->
<script lang="ts">
  import { Check } from '@lucide/svelte';
  import { cardThumb } from '../lib/api';
  import { dayName, gigabytes, type Cell } from '../lib/card';
  import { importing } from '../lib/import.svelte';
  import { ThumbQueue } from '../lib/thumbqueue';

  let { oneject }: { oneject: () => void } = $props();

  let show = $state<'new' | 'all'>('new');
  const p = $derived(importing.photos);
  const days = $derived(
    importing.days
      .map((d) => ({ ...d, all: d.cells, cells: show === 'all' ? d.cells : d.cells.filter((c) => !c.here) }))
      .filter((d) => d.cells.length),
  );
  const bytes = $derived(importing.chosen.flatMap((c) => c.files).reduce((n, f) => n + f.size, 0));
  const nothingNew = $derived(!!p?.read && importing.cells.length > 0 && importing.cells.every((c) => c.here));

  // The grid's queue: a few at a time, from the top. A card is slow, and reads
  // for pictures scrolled past would hold up the copy, and Eject.
  const thumbs = new ThumbQueue();
  const places = $derived(new Map(importing.cells.map((c, i) => [c.key, i])));

  /** Loads a cell's picture while it is on screen, or nearly. What to load is
   *  asked for then, so the list filling in does not start it over. */
  function whenSeen(what: () => { url: string; index: number }) {
    return (img: HTMLImageElement) => {
      let turn: { destroy: () => void } | null = null;
      const eye = new IntersectionObserver(
        ([e]) => {
          if (e.isIntersecting) turn ??= thumbs.load(img, what());
          else {
            turn?.destroy();
            turn = null;
          }
        },
        { rootMargin: '150px' },
      );
      eye.observe(img);
      return () => {
        eye.disconnect();
        turn?.destroy();
      };
    };
  }

  /** "12 new, 3 here" */
  function note(cells: Cell[]): string {
    const here = cells.filter((c) => c.here).length;
    if (here === cells.length) return 'all here';
    return `${(cells.length - here).toLocaleString()} new${here ? `, ${here.toLocaleString()} here` : ''}`;
  }
</script>

<div class="head">
  <div class="text">
    {#if p && importing.cells.length}
      <b>{importing.chosen.length.toLocaleString()} of {importing.cells.length.toLocaleString()} chosen</b>
      <span class="dim small">
        {#if !p.read}Reading the card, {p.shots.length.toLocaleString()} of {p.total.toLocaleString()}
        {:else}{gigabytes(bytes)}{#if importing.videos.length}, and {importing.videos.length} {importing.videos.length === 1 ? 'video' : 'videos'}{/if}{/if}
      </span>
    {:else}
      <b>{importing.card?.name ?? 'Card'}</b>
    {/if}
  </div>
  <div class="segmented" role="group" aria-label="Which photos to show">
    <button class={{ on: show === 'new' }} aria-pressed={show === 'new'} onclick={() => (show = 'new')}>New</button>
    <button class={{ on: show === 'all' }} aria-pressed={show === 'all'} onclick={() => (show = 'all')}>All</button>
  </div>
  <button class="button" onclick={oneject} disabled={importing.running}>Eject</button>
</div>

{#if importing.error}
  <p class="note" role="alert">
    {importing.error}
    {#if importing.open}<button class="link" onclick={() => importing.open && importing.read(importing.open)}>Try again</button>{/if}
  </p>
{:else if !p}
  <p class="note">Opening the card...</p>
{:else if p.read && !importing.cells.length}
  <p class="note">No photos on this card.</p>
{:else}
  {#if p.read_only}<p class="note">The library is read-only on this computer, so nothing can be imported.</p>{/if}
  {#if nothingNew && show === 'new'}<p class="note">Nothing new: every photo here is in the library. To import some again, choose All.</p>{/if}
  {#each days as d (d.date)}
    <!-- The new ones; a day with none, seen under All, can be had again. -->
    {@const fresh = d.all.filter((c) => !c.here)}
    {@const free = fresh.length ? fresh : d.all}
    {@const on = free.every((c) => importing.has(c))}
    <section>
      <button class="day" aria-pressed={on} onclick={() => importing.take(free, !on)}>
        <span class={['tick', { on }]}>{#if on}<Check size={14} strokeWidth={2.5} />{/if}</span>
        <b>{dayName(d.date)}</b>
        <span class="dim small">{note(d.all)}</span>
      </button>
      <div class="cells">
        {#each d.cells as c (c.key)}
          {@const has = importing.has(c)}
          <button
            class={['cell', { on: has, here: c.here }]}
            aria-pressed={has}
            aria-label="{c.name}, {c.kinds}{c.here ? ', here already' : ''}"
            title="{c.name} ({c.kinds})"
            onclick={() => importing.take([c], !has)}
          >
            <img alt="" decoding="async" draggable="false" {@attach whenSeen(() => ({ url: cardThumb(importing.open ?? '', c.face.path), index: places.get(c.key) ?? 0 }))} />
            <span class={['tick', { on: has }]}>{#if has}<Check size={14} strokeWidth={2.5} />{/if}</span>
            {#if c.here}<span class="said">Here already</span>
            {:else if c.before}<span class="said">Deleted before</span>{/if}
          </button>
        {/each}
      </div>
    </section>
  {/each}
{/if}

<style>
  .head {
    --under: var(--card);
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    background: var(--card);
    color: var(--fg);
    box-shadow: var(--cast);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    font-variant-numeric: tabular-nums;
  }
  .small {
    font-size: 0.8rem;
  }
  .note {
    margin: 0;
    padding: var(--pad);
    color: var(--stage-fg);
  }
  .link {
    padding: 4px 6px;
    color: var(--accent);
    font-weight: 600;
  }
  /* A card can hold thousands: days off screen are not laid out. */
  section {
    content-visibility: auto;
    contain-intrinsic-size: auto 600px;
  }
  .day {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: var(--touch);
    padding: 6px 12px;
    color: var(--stage-fg);
    text-align: left;
    font-weight: 400;
  }
  .day .dim {
    margin-left: auto;
    color: inherit;
    opacity: 0.7;
  }
  .cells {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(30%, 150px), 1fr));
    gap: 4px;
    padding: 0 4px 12px;
  }
  .cell {
    position: relative;
    aspect-ratio: 1;
    padding: 0;
    overflow: hidden;
    border-radius: 6px;
    background: rgb(0 0 0 / 0.12);
  }
  /* Nothing to show yet: no broken-picture mark. */
  .cell img:not([src]) {
    visibility: hidden;
  }
  .cell img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    opacity: 0.45;
    transition: opacity 0.12s;
  }
  .cell.on img {
    opacity: 1;
  }
  .cell.here img {
    opacity: 0.25;
  }
  .cell:focus-visible {
    outline-offset: -2px;
  }
  .tick {
    flex: none;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    color: inherit;
  }
  .cell .tick {
    position: absolute;
    top: 6px;
    right: 6px;
    color: #fff;
    background: rgb(0 0 0 / 0.35);
  }
  .tick.on,
  .cell .tick.on {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent, #1d2021);
  }
  .said {
    position: absolute;
    left: 6px;
    bottom: 6px;
    padding: 2px 6px;
    border-radius: 5px;
    background: rgb(0 0 0 / 0.6);
    color: #fff;
    font-size: 0.72rem;
  }
</style>
