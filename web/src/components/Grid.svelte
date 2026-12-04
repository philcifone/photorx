<!-- Thumbnails of one folder on the neutral stage, virtualized (SPEC 7): only
     the rows in view, plus a few above and below, exist in the page. A
     10,000-photo folder costs the same as a 50-photo one.

     How: the grid is a tall empty box as high as all its rows would be. The
     rows in view are drawn inside it, moved down to where they belong. The
     row height is measured from a drawn cell (all rows are the same
     height), so CSS stays the one place that decides a cell's size. -->
<script lang="ts">
  import { fadeIn } from '../lib/fade';
  import { untrack } from 'svelte';
  import { Flag, FlagOff, Star } from '@lucide/svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import { KINDS, thumbUrl, type Photo } from '../lib/api';
  import type { Mismatch } from '../lib/filter';
  import { columnsFor, pinchRange, visibleRows } from '../lib/virtual';
  import { MIN_CELL } from '../lib/gridsize.svelte';
  import { formats, mixed, type Stack } from '../lib/stack';

  let {
    photos,
    scroller,
    current = null,
    mismatchOf = () => null,
    labels = [],
    stackOf = new Map(),
    ontogglestack = () => {},
    cell = null,
    oncell = () => {},
    topInset = 0,
    columns = $bindable(1),
    firstVisible = $bindable(0),
    onopen,
  }: {
    photos: Photo[];
    /** The element that scrolls (the stage), whose scroll position we follow. */
    scroller: HTMLElement | undefined;
    /** The current photo: highlighted, open in the loupe, or last open.
     *  It wears a ring, and the grid keeps it in view. */
    current?: number | null;
    /** Which parts of the filter a photo no longer matches (null: it
     *  matches, or there is no filter). Such photos stay, marked. */
    mismatchOf?: (p: Photo) => Mismatch | null;
    /** File kinds whose thumbnails wear a label (a setting). */
    labels?: string[];
    /** The stack each stacked photo is in (D-22): a closed stack shows as
     *  its cover, drawn as a pile, with its formats in the corner. */
    stackOf?: Map<number, Stack>;
    /** The stack's label was tapped: open or close it. */
    ontogglestack?: (key: string) => void;
    /** The chosen cell width in px, or null for the usual rule. */
    cell?: number | null;
    /** A pinch chose a new cell width. */
    oncell?: (px: number) => void;
    /** Height of what sits stuck over the grid's top (the filter row). */
    topInset?: number;
    /** Out: columns now, for moving the highlight up and down. */
    columns?: number;
    /** Out: the first photo in view, where the highlight starts. */
    firstVisible?: number;
    onopen: (index: number) => void;
  } = $props();

  // Photos whose thumbnail could not be made (unsupported or damaged).
  let failed = $state(new Set<number>());

  // The label a photo wears, if its kind is switched on.
  const labelOf = $derived.by(() => {
    const on = new Map(KINDS.filter((k) => labels.includes(k.id)).map((k) => [k.id, k.label]));
    return (p: Photo) => on.get(p.kind);
  });

  // A label sits on the photo's own top-right corner, not the square's:
  // the thumbnail is fit inside the square, so its corner is known only
  // from its shape. Each labeled thumbnail's width / height, once loaded.
  const shapes = new SvelteMap<number, number>();

  /** How many card edges show behind a closed stack's cover: one per
   *  further file, up to three, so a burst of eight still leaves room for
   *  the photo. */
  const MAX_EDGES = 3;
  function edgesOf(s: Stack | undefined): number {
    return s && !s.open ? Math.min(s.files.length - 1, MAX_EDGES) : 0;
  }

  /** The photo's own rectangle in its square, from its shape, as CSS
   *  percentages: where a stack's card edges are drawn. */
  function photoRect(id: number): string | null {
    const r = shapes.get(id);
    if (r === undefined) return null;
    const [w, h] = r > 1 ? [100, 100 / r] : [r * 100, 100];
    return `left:${(100 - w) / 2}%;top:${(100 - h) / 2}%;width:${w}%;height:${h}%`;
  }

  /** Where a label goes in the square, as CSS percentages of its side. */
  function corner(id: number): { top: string; right: string } | null {
    const r = shapes.get(id);
    if (r === undefined) return null;
    // Wide: full width, centered vertically; tall: full height, centered
    // across. The gap above (or beside) is half of what the photo leaves.
    const top = r > 1 ? ((1 - 1 / r) / 2) * 100 : 0;
    const right = r < 1 ? ((1 - r) / 2) * 100 : 0;
    return { top: `${top}%`, right: `${right}%` };
  }

  let box = $state<HTMLElement>(); // the tall box
  let width = $state(0); // the box's width, from bind:clientWidth
  let scrollTop = $state(0);
  let viewHeight = $state(0);
  let boxTop = 0; // where the box starts inside the scroller

  const OVERSCAN = 3; // rows drawn beyond the view, each way

  const cols = $derived(columnsFor(width, cell));
  const rows = $derived(Math.ceil(photos.length / cols));
  // Before anything is drawn, a guess: the square plus padding, marks row
  // and border (8 + 4 + 22 + 1 = 35, less the 16 of side padding).
  let rowHeight = $state(0);
  const estimate = $derived(width / cols + 19);
  const rowH = $derived(rowHeight || estimate);
  const range = $derived(visibleRows(scrollTop - boxTop, viewHeight, rowH, rows, OVERSCAN));
  const first = $derived(range.start * cols);
  const slice = $derived(photos.slice(first, range.end * cols));

  // Measure a drawn cell after each render. Effects run after the DOM is
  // updated, so the cell is current. A cell's height never depends on this
  // number, so measuring cannot feed back into itself. (An earlier version
  // divided the drawn grid's height by its row count; the two came from
  // different renders and the estimate swung wildly.)
  $effect(() => {
    void slice;
    void width;
    const h = box?.querySelector<HTMLElement>('.cell')?.offsetHeight ?? 0;
    if (h > 0 && Math.abs(h - rowHeight) > 0.5) rowHeight = h;
  });

  // The first photo in view, kept while scrolling, so a change of size
  // can bring it back to the top (anchoring, as a browser does for text).
  let anchor = 0;
  let lastCols = 0;
  let reanchorUntil = 0; // while re-anchoring, our own scrolls move nothing

  /** Read where things are. Cheap: two rects and two numbers. */
  function measure() {
    if (!scroller || !box) return;
    boxTop =
      box.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
    scrollTop = scroller.scrollTop;
    viewHeight = scroller.clientHeight;
    if (performance.now() > reanchorUntil) {
      const top = scrollTop + topInset - boxTop;
      anchor = top > 0 ? Math.floor(top / rowH) * cols : 0;
    }
  }

  // After a change of size: keep the anchor photo's row at the top. The
  // row height is first estimated, then measured, so this runs again for
  // a moment as it settles.
  $effect(() => {
    const c = cols;
    const h = rowH;
    untrack(() => {
      if (c !== lastCols) {
        if (lastCols && anchor > 0) reanchorUntil = performance.now() + 400;
        lastCols = c;
        rowHeight = 0; // measured again at the new size
      }
      if (scroller && performance.now() < reanchorUntil)
        scroller.scrollTop = boxTop + Math.floor(anchor / c) * h - topInset;
    });
  });

  // Pinch to change the size (touch screens): each step of about a third
  // further apart (or closer) is one column fewer (or more).
  let pinch: { d: number } | null = null;
  const spread = (t: TouchList) =>
    Math.hypot(t[0].clientX - t[1].clientX, t[0].clientY - t[1].clientY);
  function touchstart(e: TouchEvent) {
    pinch = e.touches.length === 2 ? { d: spread(e.touches) } : null;
  }
  function touchmove(e: TouchEvent) {
    if (!pinch || e.touches.length !== 2 || width <= 0) return;
    const d = spread(e.touches);
    const step = d > pinch.d * 1.3 ? -1 : d < pinch.d / 1.3 ? 1 : 0;
    if (!step) return;
    pinch.d = d;
    const [lo, hi] = pinchRange(width, MIN_CELL);
    const next = Math.min(hi, Math.max(lo, cols + step));
    if (next !== cols) oncell(width / next);
  }
  function touchend(e: TouchEvent) {
    if (e.touches.length < 2) pinch = null;
  }
  // Listened for on the box directly: a pinch is a gesture on the grid as
  // a whole, not a control of its own (the cells are the controls).
  $effect(() => {
    const el = box;
    if (!el) return;
    const opts = { passive: true };
    el.addEventListener('touchstart', touchstart, opts);
    el.addEventListener('touchmove', touchmove, opts);
    el.addEventListener('touchend', touchend, opts);
    el.addEventListener('touchcancel', touchend, opts);
    return () => {
      el.removeEventListener('touchstart', touchstart);
      el.removeEventListener('touchmove', touchmove);
      el.removeEventListener('touchend', touchend);
      el.removeEventListener('touchcancel', touchend);
    };
  });

  $effect(() => {
    const el = scroller;
    if (!el) return;
    measure();
    el.addEventListener('scroll', measure, { passive: true });
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => {
      el.removeEventListener('scroll', measure);
      ro.disconnect();
    };
  });

  // Content above the grid (the subfolder list) can change height.
  $effect(() => {
    void photos;
    void width;
    measure();
  });

  // Report the layout to the keyboard handler (App.svelte).
  $effect(() => {
    columns = cols;
  });
  $effect(() => {
    const top = Math.max(0, scrollTop + topInset - boxTop);
    firstVisible = Math.min(photos.length - 1, Math.ceil(top / rowH) * cols);
  });

  // Keep the current photo in view, so closing the loupe lands on it.
  // Scrolls only when the photo's row is off screen.
  $effect(() => {
    const i = current;
    if (i === null || !scroller) return;
    untrack(() => {
      const top = boxTop + Math.floor(i / cols) * rowH;
      const el = scroller!;
      if (top < el.scrollTop + topInset) el.scrollTop = top - topInset;
      else if (top + rowH > el.scrollTop + el.clientHeight)
        el.scrollTop = top + rowH - el.clientHeight;
    });
  });
</script>

<div
  class="box"
  bind:this={box}
  bind:clientWidth={width}
  style:height={`${rows * rowH}px`}
>
  <div
    class="grid"
    style:grid-template-columns={`repeat(${cols}, minmax(0, 1fr))`}
    style:transform={`translateY(${range.start * rowH}px)`}
  >
    {#each slice as photo, j (photo.id)}
      {@const i = first + j}
      {@const off = mismatchOf(photo)}
      {@const st = stackOf.get(photo.id)}
      {@const edges = edgesOf(st)}
      {@const label = st ? null : labelOf(photo)}
      {@const at = st || label ? corner(photo.id) : null}
      <div class="slot">
        <button
          class="cell"
          class:rejected={photo.flag === -1}
          class:current={i === current}
          title={photo.name}
          onclick={() => onopen(i)}
        >
          <span class="frame">
            {#if failed.has(photo.id)}
              <span class="placeholder">{photo.name}</span>
            {:else}
              <!-- A closed stack is a pile: the cover in front, a card edge
                   behind it for each further file (Phil, 2026-12-02). -->
              <span class="pile" style:--edges={edges}>
                {#if edges}
                  {@const r = photoRect(photo.id)}
                  {#if r}
                    {#each { length: edges } as _, k (k)}
                      <span class="edge" style={r} style:--k={edges - k}></span>
                    {/each}
                  {/if}
                {/if}
                <img
                  src={thumbUrl(photo.id, 'g')}
                  alt={photo.name}
                  decoding="async"
                  use:fadeIn
                  onload={(e) => {
                    const img = e.currentTarget as HTMLImageElement;
                    if ((st || labelOf(photo)) && img.naturalHeight)
                      shapes.set(photo.id, img.naturalWidth / img.naturalHeight);
                  }}
                  onerror={() => (failed = new Set(failed).add(photo.id))}
                />
                {#if label && at}
                  <!-- Over the photo, away from the marks below it (Phil,
                       2026-12-01). -->
                  <span class="kind" style:top={at.top} style:right={at.right}>{label}</span>
                {/if}
              </span>
            {/if}
          </span>
          <!-- The marks sit below the photo, never on it (Phil, 2026-11-30). The
               row is there even when empty, so every grid row lines up. The
               pill holds the flag and stars; the color label is a bar along
               the cell's bottom edge (option B, Phil, 2026-12-01). -->
          <span class="marks">
            {#if photo.flag !== 0 || photo.rating > 0}
              <span class="badges" class:contradicts={off?.flag || off?.stars}>
                {#if photo.flag === 1}
                  <span class="pick"><Flag size={13} strokeWidth={2} fill="currentColor" /></span>
                {:else if photo.flag === -1}
                  <span class="reject"><FlagOff size={13} strokeWidth={2} /></span>
                {/if}
                {#if photo.rating > 0}
                  <span class="stars"
                    ><Star size={12} strokeWidth={2} fill="currentColor" />{photo.rating}</span
                  >
                {/if}
              </span>
            {/if}
          </span>
          {#if off}
            <!-- No longer matches the filter; leaves when it changes. -->
            <span class="off" title="No longer matches the filter">*</span>
          {/if}
          {#if photo.color}
            <span class="bar" style:background={`var(--label-${photo.color})`}></span>
          {/if}
        </button>
        {#if st && at && !failed.has(photo.id)}
          <!-- The stack's formats, a key of its own beside the cell (a
               button cannot hold another): tap to show its files, tap
               again (on any of them) to fold them back. -->
          {@const odd = mixed(st)}
          <span class="over">
            <span class="pile" style:--edges={edges}>
              <button
                class="kind stack"
                class:open={st.open}
                class:mixed={odd}
                style:top={at.top}
                style:right={at.right}
                title={(st.open ? 'Fold these files into one' : 'Show the files of this shot') +
                  (odd ? '. They differ: the next decision sets them all' : '')}
                aria-label={`${formats(st)}: ${st.open ? 'fold into one' : 'show each file'}`}
                aria-expanded={st.open}
                onclick={() => ontogglestack(st.key)}>{formats(st)}</button
              >
            </span>
          </span>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .box {
    position: relative;
    /* A pinch here sizes the grid rather than zooming the page. */
    touch-action: pan-x pan-y;
  }
  /* Cells touch, and each draws a hairline on its right and bottom edge,
     so the grid reads as a table of cells and every row of marks clearly
     belongs to the photo above it (Phil, 2026-11-30). Borders on the cells,
     not a colored gap, so a short last row leaves no colored holes. The
     column count comes from lib/virtual.ts (150 px cells; 3 on phones). */
  .grid {
    position: absolute;
    inset: 0 0 auto 0;
    display: grid;
    will-change: transform;
  }
  .slot {
    position: relative; /* for a stack's label key */
    min-width: 0;
    display: flex;
  }
  .slot > .cell {
    flex: 1;
  }
  .cell {
    position: relative; /* for the color bar */
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 8px 8px 4px;
    border-right: 1px solid var(--stage-line);
    border-bottom: 1px solid var(--stage-line);
  }
  /* A square for the photo; the marks row follows it. */
  .frame {
    position: relative;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
  }
  .marks {
    height: 22px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding-top: 4px;
  }
  /* The current photo: a green ring inside the cell, so it never covers
     the neighbors' dividers, with a white inner edge so it shows on the
     light gray too (Phil, 2026-12-01). */
  .cell.current {
    box-shadow:
      inset 0 0 0 3px var(--accent),
      inset 0 0 0 4px rgb(255 255 255 / 0.85);
  }
  .cell:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  @media (hover: hover) {
    .cell:hover {
      background: rgb(255 255 255 / 0.06);
    }
  }
  /* The image fills the square frame and object-fit letterboxes it, so
     portrait and landscape photos both show whole. (A percentage
     max-height inside a grid cell is ignored by Safari, which cropped
     portrait photos on the iPhone; this works everywhere.) */
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  /* The photo's area in its square; a closed stack's is moved down and
     left by its edges, which stand out above and to the right. */
  .pile {
    position: absolute;
    inset: calc(var(--edges, 0) * 4px) calc(var(--edges, 0) * 4px) 0 0;
  }
  /* Each card a step further back and fainter: the stage's own text color
     mixed into the stage, so it reads in both themes. A hairline of the
     stage between cards keeps them apart. */
  .edge {
    position: absolute;
    transform: translate(calc(var(--k) * 4px), calc(var(--k) * -4px));
    border-radius: 2px;
    background: color-mix(in srgb, var(--stage-fg) calc(50% - var(--k) * 12%), var(--stage));
    box-shadow: 0 0 0 1px var(--stage);
  }
  /* Over the cell where its square is, for the stack's label key. */
  .over {
    position: absolute;
    top: 8px;
    left: 8px;
    right: 8px;
    aspect-ratio: 1;
    pointer-events: none;
  }
  .kind.stack {
    pointer-events: auto;
    border: 0;
    cursor: pointer;
    /* A bigger target than it looks. */
    outline: 6px solid transparent;
  }
  .kind.stack.open {
    background: var(--accent);
    color: #111;
  }
  .kind.stack.mixed {
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.85);
    border-radius: 4px;
  }
  /* A file label: small, translucent, in the photo's top-right corner. */
  .kind {
    position: absolute;
    margin: 4px;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgb(0 0 0 / 0.45);
    color: rgb(255 255 255 / 0.92);
    font-family: var(--font-mono);
    font-size: 0.62rem;
    line-height: 1.4;
    letter-spacing: 0.04em;
    pointer-events: none;
    backdrop-filter: blur(4px);
  }
  /* Off looks off (design.md rule 8): rejected photos are dimmed. */
  .rejected img {
    opacity: 0.35;
  }
  .badges {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 2px 6px;
    border-radius: 9px;
    background: rgb(0 0 0 / 0.55);
    color: #eee;
    font-size: 0.75rem;
    line-height: 1;
  }
  .badges > span {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 16px;
  }
  /* White, so no label color can be mistaken for a pick (Phil, 2026-12-01). */
  .pick {
    color: #fff;
  }
  .reject {
    color: var(--label-red);
  }
  .stars {
    color: var(--label-yellow);
  }
  /* The color label: a stripe across the cell's bottom edge, over the
     divider, away from the photo, readable at a glance while scrolling. */
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: -1px;
    height: 4px;
    pointer-events: none;
  }
  /* A photo that no longer matches the filter (Phil, 2026-12-01): a red
     asterisk at the end of the marks row, and a red outline on the flag
     pill when the flag is what changed. */
  .off {
    position: absolute;
    right: 8px;
    bottom: 5px;
    color: var(--label-red);
    font-size: 1.1rem;
    font-weight: 700;
    line-height: 1;
  }
  .badges.contradicts {
    outline: 1.5px solid var(--label-red);
  }
  .placeholder {
    color: var(--stage-fg);
    opacity: 0.6;
    font-size: 0.75rem;
    word-break: break-all;
    text-align: center;
  }
</style>
