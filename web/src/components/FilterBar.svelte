<!-- The filter row above the grid (ROADMAP 2.6, option A, Phil, 2026-12-01):
     a segmented control for the flag, the five color dots, and Clear. It
     stays at the top of the stage while the grid scrolls.

     Photos you change so they no longer match stay on screen until the
     filter changes (Phil, 2026-12-01). While there are any, the filter
     control they contradict gets a red outline, and "n no longer match"
     offers to refresh the view. Phase 4's full filter bar, and "Save this
     view", grow from this row.

     Drawn as soft keys on a deck (style B, D-31), like the cull bar: the
     chosen flag option and the chosen colors are pressed in. The keys stand
     on the deck itself, all one height, with no well around any group
     (docs/options/raw-toolbox, 10). -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Aperture, CircleSlash, Copy, Flag, FlagOff, LayoutTemplate, Search, Star, Tag } from '@lucide/svelte';
  import type { Color, Order } from '../lib/api';
  import { COLORS } from '../lib/cull';
  import { findSummary, finds, isActive, NO_FILTER, type Filter, type FlagFilter } from '../lib/filter';
  import { DEFAULT_CELL, MAX_CELL, MIN_CELL } from '../lib/gridsize.svelte';

  let {
    filter,
    stale,
    onchange,
    onrefresh,
    onkeywords,
    onfind,
    cell = null,
    oncell = () => {},
    order,
    onorder,
    height = $bindable(0),
    selectedCount = 0,
    onclearselection = () => {},
    off = false,
    head,
  }: {
    filter: Filter;
    /** How many photos on screen no longer match, and which parts of the
     *  filter they contradict. */
    stale: { count: number; flag: boolean; color: boolean; stars: boolean; edited: boolean; keyword: boolean; find: boolean };
    onchange: (f: Filter) => void;
    onrefresh: () => void;
    /** The Keyword key: the keyword list, to filter by one (D-66). */
    onkeywords: () => void;
    /** The search key: the Find sheet (0.11.0, D-68). */
    onfind: () => void;
    /** The grid's chosen cell width, or null for the usual rule. */
    cell?: number | null;
    /** The size slider moved (a number), or was reset (null). */
    oncell?: (px: number | null) => void;
    /** The grid's order, and choosing another. */
    order: Order;
    onorder: (o: Order) => void;
    /** Out: the row's height, so the grid can keep the highlight clear of it. */
    height?: number;
    /** How many photos are selected in the grid (D-51), and deselecting. */
    selectedCount?: number;
    onclearselection?: () => void;
    /** The rows rest, dimmed and out of reach: a folder with no photos of its own. */
    off?: boolean;
    /** A row above the filter, on the same deck: select mode's header,
     *  under the top bar rather than over it (Phil, 2026-12-04). */
    head?: Snippet;
  } = $props();

  // The sort key's two states: what it says, and what a tap does.
  const ORDER_KEY: Record<Order, { label: string; title: string; next: Order }> = {
    oldest: { label: 'Oldest', title: 'Oldest first. Tap for newest first', next: 'newest' },
    newest: { label: 'Newest', title: 'Newest first. Tap for oldest first', next: 'oldest' },
  };

  // Icons rather than words, to save room (Phil, 2026-12-01): the cull
  // bar's flags for Picks and Rejects, a slashed circle for Unflagged.
  // "All" stays a word. The words stay as tooltips and for screen readers.
  const FLAGS: { id: FlagFilter; label: string; icon?: typeof Flag }[] = [
    { id: 'all', label: 'All' },
    { id: 'pick', label: 'Picks', icon: Flag },
    { id: 'reject', label: 'Rejects', icon: FlagOff },
    { id: 'unflagged', label: 'Unflagged', icon: CircleSlash },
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

<!-- The selection, Refresh and Clear: after the filter on a desktop, at
     the end of the view toolbar on a phone. -->
{#snippet filterEnd()}
  {#if selectedCount > 0}
    <!-- Deselect (D-51), as Escape does. -->
    <button class="link" onclick={onclearselection} title="Deselect (Escape)">
      {selectedCount} selected · Clear
    </button>
  {/if}
  {#if stale.count > 0}
    <button
      class="link stale"
      onclick={onrefresh}
      title="Photos you changed so they no longer match. They stay until the filter changes; refresh to take them out."
    >
      {stale.count} no longer {stale.count === 1 ? 'matches' : 'match'} · Refresh
    </button>
  {/if}
{/snippet}
{#snippet clear()}
  {#if isActive(filter)}
    <button class="link" onclick={() => onchange(NO_FILTER)}>Clear</button>
  {/if}
{/snippet}

<!-- Dupes only: the grid badge's icon. Last in its row: after the size on a
     desktop, after Find on a phone. -->
{#snippet dupes()}
  <button
    class="raised glow editedkey"
    class:lit={filter.dupes}
    aria-pressed={!!filter.dupes}
    aria-label="Dupes"
    title="Dupes only"
    onclick={() => onchange({ ...filter, dupes: filter.dupes ? undefined : true })}
  >
    <Copy size={18} strokeWidth={1.75} />
  </button>
{/snippet}

<!-- Two toolbars on one deck (Phil, 2026-12-01): what is shown, then how
     it is shown. Star filters will join the second. -->
<div class="bars deck" bind:offsetHeight={height}>
{@render head?.()}
<div class="rest" class:off inert={off}>
<div class="filter" role="toolbar" aria-label="Filter">
  <div class="flags" role="radiogroup" aria-label="Flag">
    {#each FLAGS as f (f.id)}
      <button
        class="key"
        role="radio"
        aria-checked={filter.flag === f.id}
        class:on={filter.flag === f.id}
        class:contradicted={stale.flag && filter.flag === f.id}
        class:icon={f.icon}
        aria-label={f.label}
        title={f.label}
        onclick={() => onchange({ ...filter, flag: f.id })}
      >
        {#if f.icon}
          <!-- Filled while chosen, as the cull bar's pick flag is when set. -->
          <f.icon
            size={19}
            strokeWidth={1.75}
            fill={f.id === 'pick' && filter.flag === f.id ? 'currentColor' : 'none'}
          />
        {:else}
          {f.label}
        {/if}
      </button>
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
        onclick={() => toggleColor(c)}><span class="label-dot"></span></button
      >
    {/each}
  </div>

  <!-- What was made here: edited photos only (the grid badge's own icon, which
       glows while on), layouts only, or with both lit the two together. -->
  <div class="made" role="group" aria-label="Edited and layouts">
  <button
    class="raised glow editedkey"
    class:lit={filter.edited}
    class:contradicted={stale.edited}
    aria-pressed={!!filter.edited}
    aria-label="Edited"
    title="Edited photos only"
    onclick={() => onchange({ ...filter, edited: filter.edited ? undefined : true })}
  >
    <Aperture size={18} strokeWidth={1.75} />
  </button>
  <button
    class="raised glow editedkey"
    class:lit={filter.layouts}
    aria-pressed={!!filter.layouts}
    aria-label="Layouts"
    title="Layouts"
    onclick={() => onchange({ ...filter, layouts: filter.layouts ? undefined : true })}
  >
    <LayoutTemplate size={18} strokeWidth={1.75} />
  </button>
  </div>

  <span class="end wide-only">{@render filterEnd()}{@render clear()}</span>
</div>
<div class="view" role="toolbar" aria-label="View">
  <!-- The grid's order, here rather than in Settings (Phil, 2026-12-01:
       too far away). One key that says the order and flips it (Phil: date
       only, no drop-down), the same on every screen. Still kept on the
       server, so it follows you. -->
  <button
    class="key sortkey"
    title={ORDER_KEY[order].title}
    aria-label={`Order: ${ORDER_KEY[order].title}`}
    onclick={() => onorder(ORDER_KEY[order].next)}>{ORDER_KEY[order].label}</button
  >
  <!-- Stars: at least so many (Phil, 2026-12-01). The cull bar's star keys:
       lit up to the one chosen; tapping it again shows every rating. -->
  <div class="stars" class:contradicted={stale.stars} role="radiogroup" aria-label="Stars">
    {#each [1, 2, 3, 4, 5] as n (n)}
      <button
        class="key star"
        class:on={filter.stars >= n}
        role="radio"
        aria-checked={filter.stars === n}
        aria-label={`${n} star${n > 1 ? 's' : ''} or more`}
        title={`${n} star${n > 1 ? 's' : ''} or more`}
        onclick={() => onchange({ ...filter, stars: filter.stars === n ? 0 : n })}
      >
        <Star size={17} strokeWidth={1.75} fill={filter.stars >= n ? 'currentColor' : 'none'} />
      </button>
    {/each}
  </div>
  <div class="words" role="group" aria-label="Keyword and find">
  <!-- A keyword (D-66): the list opens to choose one; chosen, the key
       says its last level and stays pressed in. -->
  <button
    class="key kwkey"
    class:on={!!filter.keyword}
    class:contradicted={stale.keyword}
    aria-pressed={!!filter.keyword}
    title={filter.keyword ? `Keyword: ${filter.keyword} (and under it). Tap to change` : 'Filter by keyword'}
    aria-label={filter.keyword ? `Keyword filter: ${filter.keyword}. Change` : 'Filter by keyword'}
    onclick={onkeywords}
  >
    <Tag size={17} strokeWidth={1.75} />
    {#if filter.keyword}<span class="kwname">{filter.keyword.split('/').at(-1)}</span>{/if}
  </button>
  <!-- Find (0.11.0, D-68): words, file types, cameras, lenses and dates,
       in a sheet; set, the key says what it finds and stays pressed in,
       as the keyword key does. -->
  <button
    class="key kwkey findkey"
    class:on={finds(filter)}
    class:contradicted={stale.find}
    aria-pressed={finds(filter)}
    title={finds(filter) ? `Finding: ${findSummary(filter)}. Tap to change (/)` : 'Find by words, file type, camera, lens or date (/)'}
    aria-label={finds(filter) ? `Find: ${findSummary(filter)}. Change` : 'Find'}
    onclick={onfind}
  >
    <Search size={17} strokeWidth={1.75} />
    {#if finds(filter)}<span class="kwname">{findSummary(filter)}</span>{/if}
  </button>
  <span class="narrow-only dupekey">{@render dupes()}</span>
  <!-- On a phone here, where it moves nothing. -->
  <span class="narrow-only clear">{@render clear()}</span>
  </div>
  <span class="end">
    <span class="narrow-only">{@render filterEnd()}</span>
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
    <span class="wide-only">{@render dupes()}</span>
  </span>
</div>
</div>
</div>

<style>
  .bars {
    position: sticky;
    top: 0;
    z-index: 1;
  }
  .rest {
    transition: opacity 0.2s;
  }
  /* Resting (see `off`). */
  .rest.off {
    opacity: 0.4;
    filter: saturate(0.4);
  }
  /* 12 px above the keys and 12 below them. The two rows stand closer
     together than that. */
  .filter,
  .view {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px 22px;
    padding: 12px 12px 9px;
    color: var(--fg);
  }
  .key {
    height: 34px;
  }
  /* The second toolbar: a hairline above, a little shorter. */
  .view {
    padding-top: 6px;
    padding-bottom: 12px;
    border-top: 1px solid var(--line);
  }
  .stars {
    display: flex;
    align-items: center;
    gap: 4px;
    border-radius: var(--radius);
  }
  .star {
    width: 32px;
    --tint: var(--label-yellow);
  }
  /* Lit stars as on the cull bar: Gruvbox's darker yellow on a light key. */
  .star.on {
    color: #d79921;
  }
  :global(:root[data-theme='dark']) .star.on {
    color: var(--label-yellow);
  }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme='light'])) .star.on {
      color: var(--label-yellow);
    }
  }
  .words {
    display: flex;
    min-width: 0;
    gap: 5px;
  }
  .flags {
    flex: none;
    display: flex;
    gap: 5px;
  }
  .flags .key {
    width: auto;
    padding: 0 12px;
    font-size: 0.9rem;
  }
  .flags .key.on {
    font-weight: 600;
  }
  /* An icon key: square-ish, like the cull bar's. */
  .flags .key.icon {
    width: 40px;
    padding: 0;
  }
  .made {
    display: flex;
    gap: 5px;
  }
  .editedkey {
    display: grid;
    place-items: center;
    flex: none;
    width: 40px;
    height: 34px;
    padding: 0;
  }
  .sortkey {
    width: auto;
    min-width: 76px;
    padding: 0 12px;
    font-size: 0.9rem;
  }
  /* The keyword key: an icon, and the keyword's last level once chosen. */
  .kwkey {
    display: flex;
    align-items: center;
    width: auto;
    min-width: 34px;
    max-width: 11em;
    padding: 0 9px;
    gap: 5px;
    font-size: 0.85rem;
  }
  .findkey {
    max-width: 14em;
  }
  .kwname {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .colors {
    display: flex;
    align-items: center;
    gap: 5px;
    border-radius: var(--radius);
  }
  /* A key per color, its circle as the cull bar's (app.css .label-dot). */
  .dot {
    width: 34px;
  }
  .dot .label-dot {
    width: 14px;
    height: 14px;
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
  .narrow-only {
    display: none;
  }
  @media (max-width: 720px) {
    .wide-only {
      display: none;
    }
    .narrow-only {
      display: flex;
      align-items: center;
      gap: 14px;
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
  /* One column (App.svelte): both rows fill the screen, on the same eleven
     columns: 4 flags, 5 colors, 2 made here; the order's 2, 5 stars, and 4 for
     the keyword and search. A group of n is n columns and the gaps between. */
  @media (max-width: 720px) {
    .filter,
    .view {
      --gap: 4px;
      gap: 8px 10px;
      padding: 6px 8px 12px;
    }
    .filter {
      padding: 12px 8px 6px;
    }
    .flags,
    .colors,
    .made,
    .stars,
    .words,
    .view > .sortkey {
      flex: var(--n) 1 calc((var(--n) - 1) * var(--gap));
      min-width: 0;
      gap: var(--gap);
    }
    .made,
    .view > .sortkey {
      --n: 2;
    }
    .flags,
    .words {
      --n: 4;
    }
    .colors,
    .stars {
      --n: 5;
    }
    .flags .key,
    .flags .key.icon,
    .editedkey,
    .dot,
    .star {
      flex: 1 1 0;
      width: 0;
      min-width: 0;
      padding: 0;
    }
    .sortkey {
      padding: 0;
    }
    /* A keyword or a search takes what room its name needs of the two. */
    .kwkey {
      flex: 1 1 auto;
      justify-content: center;
      max-width: none;
      padding: 0 6px;
    }
    .dupekey {
      flex: 1 1 0;
      min-width: 32px;
    }
    .clear {
      flex: none;
      padding: 0 2px 0 5px;
    }
    .clear:not(:has(.link)) {
      display: none;
    }
    /* On a line of its own, when there is something to say. */
    .view > .end {
      flex: 1 0 100%;
      justify-content: flex-end;
    }
    .view > .end:not(:has(.link)) {
      display: none;
    }
  }
  @media (max-width: 389px) {
    .filter,
    .view {
      --gap: 3px;
      column-gap: 8px;
    }
  }
</style>
