<!-- The filter row above the grid (ROADMAP 2.6, option A, Phil, 2026-12-01):
     a segmented control for the flag, the five color dots, and Clear. It
     stays at the top of the stage while the grid scrolls.

     Photos you change so they no longer match stay on screen until the
     filter changes (Phil, 2026-12-01). While there are any, the filter
     control they contradict gets a red outline, and "n no longer match"
     offers to refresh the view. Phase 4's full filter bar, and "Save this
     view", grow from this row. -->
<script lang="ts">
  import type { Color } from '../lib/api';
  import { COLORS } from '../lib/cull';
  import { isActive, type Filter, type FlagFilter } from '../lib/filter';

  let {
    filter,
    stale,
    onchange,
    onrefresh,
    height = $bindable(0),
  }: {
    filter: Filter;
    /** How many photos on screen no longer match, and which parts of the
     *  filter they contradict. */
    stale: { count: number; flag: boolean; color: boolean };
    onchange: (f: Filter) => void;
    onrefresh: () => void;
    /** Out: the row's height, so the grid can keep the highlight clear of it. */
    height?: number;
  } = $props();

  const FLAGS: { id: FlagFilter; label: string }[] = [
    { id: 'all', label: 'All' },
    { id: 'pick', label: 'Picks' },
    { id: 'unflagged', label: 'Unflagged' },
  ];

  function toggleColor(c: Color) {
    const colors = filter.colors.includes(c)
      ? filter.colors.filter((x) => x !== c)
      : [...filter.colors, c];
    onchange({ ...filter, colors });
  }
</script>

<div class="filter" role="toolbar" aria-label="Filter" bind:offsetHeight={height}>
  <div class="segmented" role="radiogroup"
    aria-label="Flag"
  >
    {#each FLAGS as f (f.id)}
      <button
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
        class="dot"
        class:on={filter.colors.includes(c)}
        style:--c={`var(--label-${c})`}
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

<style>
  .filter {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
    padding: 8px 12px;
    color: var(--fg);
    border-bottom: var(--hairline);
    background: color-mix(in srgb, var(--card) 85%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
  }
  .segmented {
    flex: none;
  }
  .colors {
    display: flex;
    align-items: center;
    gap: 2px;
    border-radius: 9px;
  }
  /* A dot per color: outlined when off, filled with a ring when on. Each
     has a full touch target around a small mark. */
  .dot {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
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
    width: 16px;
    height: 16px;
    background: var(--c);
    box-shadow: 0 0 0 2px var(--card), 0 0 0 3.5px var(--c);
  }
  /* The part of the filter that photos on screen now contradict (Phil,
     2026-12-01): outlined in Gruvbox red. */
  .contradicted {
    outline: 1.5px solid var(--label-red);
    outline-offset: 1px;
  }
  .end {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 14px;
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
    .filter {
      gap: 6px 8px;
      padding: 6px 8px;
    }
    .segmented button {
      padding: 4px 8px;
    }
    .dot {
      width: 28px;
    }
  }
</style>
