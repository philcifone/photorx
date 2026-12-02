<!-- The filter row above the grid (ROADMAP 2.6, option A, Phil, 2026-12-01):
     a segmented control for the flag, the five color dots, and Clear. It
     stays at the top of the stage while the grid scrolls.

     Photos you change so they no longer match stay on screen until the
     filter changes (Phil, 2026-12-01). While there are any, the filter
     control they contradict gets a red outline, and "n no longer match"
     offers to refresh the view. Phase 4's full filter bar, and "Save this
     view", grow from this row.

     Drawn as soft keys on a deck (style B, D-31), like the cull bar: the
     chosen flag option and the chosen colors are pressed in. -->
<script lang="ts">
  import type { Color, Order } from '../lib/api';
  import { COLORS } from '../lib/cull';
  import { isActive, type Filter, type FlagFilter } from '../lib/filter';
  import { DEFAULT_CELL, MAX_CELL, MIN_CELL } from '../lib/gridsize.svelte';

  let {
    filter,
    stale,
    onchange,
    onrefresh,
    cell = null,
    oncell = () => {},
    order,
    onorder,
    height = $bindable(0),
  }: {
    filter: Filter;
    /** How many photos on screen no longer match, and which parts of the
     *  filter they contradict. */
    stale: { count: number; flag: boolean; color: boolean };
    onchange: (f: Filter) => void;
    onrefresh: () => void;
    /** The grid's chosen cell width, or null for the usual rule. */
    cell?: number | null;
    /** The size slider moved (a number), or was reset (null). */
    oncell?: (px: number | null) => void;
    /** The grid's order, and choosing another. */
    order: Order;
    onorder: (o: Order) => void;
    /** Out: the row's height, so the grid can keep the highlight clear of it. */
    height?: number;
  } = $props();

  const ORDERS: { id: Order; label: string; title: string }[] = [
    { id: 'oldest', label: 'Oldest', title: 'By capture date, oldest first' },
    { id: 'newest', label: 'Newest', title: 'By capture date, newest first' },
    { id: 'name', label: 'Name', title: 'By file name' },
  ];

  const FLAGS: { id: FlagFilter; label: string }[] = [
    { id: 'all', label: 'All' },
    { id: 'pick', label: 'Picks' },
    // Phil, 2026-12-01 (option A): a fourth word; on a phone the color
    // dots move to a second row.
    { id: 'reject', label: 'Rejects' },
    { id: 'unflagged', label: 'Unflagged' },
  ];

  // Where the size slider sits: the chosen size, or the usual one.
  const value = $derived(cell ?? DEFAULT_CELL);

  function toggleColor(c: Color) {
    const colors = filter.colors.includes(c)
      ? filter.colors.filter((x) => x !== c)
      : [...filter.colors, c];
    onchange({ ...filter, colors });
  }
</script>

<!-- Two toolbars on one deck (Phil, 2026-12-01): what is shown, then how
     it is shown. Star filters will join the second. -->
<div class="bars deck" bind:offsetHeight={height}>
<div class="filter" role="toolbar" aria-label="Filter">
  <div class="keyseg" role="radiogroup" aria-label="Flag">
    {#each FLAGS as f (f.id)}
      <button
        class="key"
        role="radio"
        aria-checked={filter.flag === f.id}
        class:on={filter.flag === f.id}
        class:contradicted={stale.flag && filter.flag === f.id}
        onclick={() => onchange({ ...filter, flag: f.id })}>{f.label}</button
      >
    {/each}
  </div>

  <div class="colors" class:contradicted={stale.color} role="group" aria-label="Color labels">
    {#each COLORS as c (c)}
      <button
        class="key dot"
        class:on={filter.colors.includes(c)}
        style:--c={`var(--label-${c})`}
        style:--tint={`var(--label-${c})`}
        aria-pressed={filter.colors.includes(c)}
        aria-label={`${c} label`}
        title={`${c[0].toUpperCase()}${c.slice(1)} label`}
        onclick={() => toggleColor(c)}
      ></button>
    {/each}
  </div>

  <span class="end">
    {#if stale.count > 0}
      <button
        class="link stale"
        onclick={onrefresh}
        title="Photos you changed so they no longer match. They stay until the filter changes; refresh to take them out."
      >
        {stale.count} no longer {stale.count === 1 ? 'matches' : 'match'} · Refresh
      </button>
    {/if}
    {#if isActive(filter)}
      <button class="link" onclick={() => onchange({ flag: 'all', colors: [] })}>Clear</button>
    {/if}
  </span>
</div>
<div class="view" role="toolbar" aria-label="View">
  <!-- The grid's order, here rather than in Settings (Phil, 2026-12-01:
       too far away). Still kept on the server, so it follows you. -->
  <div class="keyseg small" role="radiogroup" aria-label="Order">
    {#each ORDERS as o (o.id)}
      <button
        class="key"
        role="radio"
        aria-checked={order === o.id}
        class:on={order === o.id}
        title={o.title}
        onclick={() => onorder(o.id)}>{o.label}</button
      >
    {/each}
  </div>
  <span class="end">
    <!-- Thumbnail size, at the row's right end (option B, Phil,
         2026-12-01). Desktops only: touch screens pinch the grid. -->
    <input
      class="size"
      type="range"
      min={MIN_CELL}
      max={MAX_CELL}
      step="1"
      {value}
      style:--pct={`${((value - MIN_CELL) / (MAX_CELL - MIN_CELL)) * 100}%`}
      aria-label="Thumbnail size"
      title="Thumbnail size. Double click for the usual size"
      oninput={(e) => oncell(Number(e.currentTarget.value))}
      ondblclick={() => oncell(null)}
    />
  </span>
</div>
</div>

<style>
  .bars {
    position: sticky;
    top: 0;
    z-index: 1;
  }
  .filter,
  .view {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px 18px;
    padding: 9px 12px 10px;
    color: var(--fg);
  }
  /* The second toolbar: a hairline above, a little shorter. */
  .view {
    padding-top: 6px;
    padding-bottom: 7px;
    border-top: 1px solid var(--line);
  }
  .keyseg.small .key {
    height: 30px;
    font-size: 0.85rem;
  }
  .keyseg {
    flex: none;
  }
  .colors {
    display: flex;
    align-items: center;
    gap: 7px;
    border-radius: 9px;
  }
  /* A key per color: an outlined dot when off, filled when on. */
  .dot {
    width: 34px;
    height: 34px;
    border-radius: 9px;
  }
  .dot::before {
    content: '';
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 2px solid var(--c);
    box-sizing: border-box;
  }
  .dot.on::before {
    background: var(--c);
  }
  /* The part of the filter that photos on screen now contradict (Phil,
     2026-12-01): outlined in Gruvbox red. */
  .contradicted {
    outline: 1.5px solid var(--label-red);
    outline-offset: 2px;
  }
  .end {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .size {
    width: 120px;
  }
  @media not ((hover: hover) and (pointer: fine)) {
    .size {
      display: none;
    }
  }
  .link {
    color: var(--accent);
    font-weight: 600;
    font-size: 0.9rem;
    padding: 6px 0;
  }
  .stale {
    color: var(--label-red);
    font-weight: 500;
  }
  @media (max-width: 480px) {
    .filter,
    .view {
      gap: 6px 8px;
      padding: 6px 8px;
    }
    .keyseg .key {
      padding: 0 9px;
    }
    .colors {
      gap: 5px;
    }
    .dot {
      width: 30px;
      height: 32px;
    }
  }
</style>
