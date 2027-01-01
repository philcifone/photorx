<!-- Thumbnails of one folder on the neutral stage, virtualized (SPEC 7): only
     the rows in view, plus a few above and below, exist in the page. A
     10,000-photo folder costs the same as a 50-photo one.

     How: the grid is a tall empty box as high as all its rows would be. The
     rows in view are drawn inside it, moved down to where they belong. The
     row height is measured from a drawn cell (all rows are the same
     height), so CSS stays the one place that decides a cell's size. -->
<script lang="ts">
  import { askWhy, opens } from '../lib/theirs';
  import { fadeIn } from '../lib/fade';
  import { untrack } from 'svelte';
  import { Aperture, Copy, Flag, FlagOff, LayoutTemplate, Plus, Star } from '@lucide/svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import { KINDS, thumbUrl, type Photo } from '../lib/api';
  import type { Mismatch } from '../lib/filter';
  import { columnsFor, pinchRange, visibleRows } from '../lib/virtual';
  import { MIN_CELL } from '../lib/gridsize.svelte';
  import type { GroupView } from '../lib/group';
  import type { Choose } from '../lib/select';
  import { thumbOf, type Listed } from '../layouts/api';
  import { cellAt as whatAt, placeOf } from '../lib/under';
  import { ThumbQueue } from '../lib/thumbqueue';

  let {
    away,
    photos,
    scroller,
    current = null,
    mismatchOf = () => null,
    labels = [],
    groupOf = () => null,
    dupesOf = () => null,
    ontoggle = () => {},
    cell = null,
    oncell = () => {},
    topInset = 0,
    above = 0,
    columns = $bindable(1),
    firstVisible = $bindable(0),
    onopen,
    selected = new Set(),
    selecting = false,
    opening = null,
    onchoose = (i) => onopen(i),
    onhold,
    onmenu,
    onsweep,
    marked = false,
    under = () => null,
    anyUnder = false,
    onunder = () => {},
    onlayout = () => {},
    layoutsOn,
    lead = null,
    onnew,
  }: {
    /** The library's drive is not there. */
    away: boolean;
    photos: Photo[];
    /** The element that scrolls (the stage), whose scroll position we follow. */
    scroller: HTMLElement | undefined;
    /** The current photo: the one last chosen, open in the loupe, or last
     *  open. The grid keeps it in view. */
    current?: number | null;
    /** Which parts of the filter a photo no longer matches (null: it
     *  matches, or there is no filter). Such photos stay, marked. */
    mismatchOf?: (p: Photo) => Mismatch | null;
    /** File kinds whose thumbnails wear a label (a setting). */
    labels?: string[];
    /** The stack or burst a photo stands for or belongs to (D-22, D-46):
     *  a closed one is drawn as a pile, with its label in the corner. */
    groupOf?: (p: Photo) => GroupView | null;
    /** Its dupes' badge, at the photo's bottom right. */
    dupesOf?: (p: Photo) => GroupView | null;
    /** A group's label was tapped: open or close it. */
    ontoggle?: (key: string) => void;
    /** The chosen cell width in px, or null for the usual rule. */
    cell?: number | null;
    /** A pinch chose a new cell width. */
    oncell?: (px: number) => void;
    /** Height of what sits stuck over the grid's top (the filter row). */
    topInset?: number;
    /** Height of what stands above the grid and can fold away (the subfolders). */
    above?: number;
    /** Out: columns now, for moving the highlight up and down. */
    columns?: number;
    /** Out: the first photo in view, where the highlight starts. */
    firstVisible?: number;
    onopen: (index: number) => void;
    /** The selected photos' ids (D-51): each wears the green ring. */
    selected?: ReadonlySet<number>;
    /** Select mode (D-51): the ring is light gray instead, or the
     *  photo's color label, so a color set from the bar shows on it. */
    selecting?: boolean;
    /** The cell whose photo is loading to open (it sinks, as when held). */
    opening?: number | null;
    /** A cell was tapped or clicked (the caller decides: select or open). */
    onchoose?: (index: number, how: Choose) => void;
    /** A cell was held down by a finger: start select mode on it. */
    onhold?: (index: number) => void;
    /** A right click on a cell, or the keyboard's menu key: where. */
    onmenu?: (index: number, x: number, y: number) => void;
    /** A drag across the grid (0.11.0): select the run of cells from
     *  `from` to `to`, added to what was selected when it began if `add`.
     *  `phase` says whether it is starting (note the selection), moving,
     *  or done (only then may the highlight move: moved while sweeping,
     *  keeping it in view would scroll the grid under the pointer). */
    onsweep?: (from: number, to: number, add: boolean, phase: 'start' | 'move' | 'end') => void;
    /** Draw where the cursor is: the keyboard moves it, and taps select. */
    marked?: boolean;
    /** The layouts a photo is on, and whether they show as cells after it: its
     *  label at the top left. `anyUnder`: some photo's do. */
    under?: (p: Photo) => { list: Listed[]; open: boolean } | null;
    anyUnder?: boolean;
    onunder?: (p: Photo) => void;
    /** A layout's cell was tapped. */
    onlayout?: (l: Listed) => void;
    /** Those selected, while selecting. */
    layoutsOn?: ReadonlySet<number>;
    /** Layouts as cells before the photos (the filter's Layouts), and with
     *  `onnew` a blank one first, to start another. */
    lead?: Listed[] | null;
    onnew?: () => void;
  } = $props();

  // Layouts unfolded are cells between the photos' (lib/under.ts): after the
  // photo, or the last file of its RAW and JPEG shot, or its last dupe, when those
  // are unfolded too.
  const extras = $derived.by(() => {
    const out: { after: number; n: number; list: Listed[]; photo: Photo }[] = [];
    if (!anyUnder) return out;
    photos.forEach((photo, i) => {
      const u = under(photo);
      if (!u?.open) return;
      const g = groupOf(photo);
      const files = g?.open && !g.key.startsWith('burst:') ? g.key : null;
      const d = dupesOf(photo);
      const dupes = d?.open ? d.key : null;
      const same = (p: Photo | undefined) => !!p && ((files && groupOf(p)?.key === files) || (dupes && dupesOf(p)?.key === dupes));
      let after = i;
      while (same(photos[after + 1])) after++;
      const last = out.at(-1);
      if (last?.after === after) {
        last.list = [...new Set([...last.list, ...u.list])];
        last.n = last.list.length;
      } else out.push({ after, n: u.list.length, list: u.list, photo });
    });
    return out;
  });
  const blank = $derived(lead && onnew ? 1 : 0);
  const leads = $derived(blank + (lead?.length ?? 0));
  const places = $derived(leads + photos.length + extras.reduce((n, e) => n + e.n, 0));

  // Whether the last press was a finger (or pen) rather than a mouse: a
  // tap and a click select differently (lib/select.ts). Read from
  // pointerdown, since not every browser's click says what made it.
  let touched = false;
  function chosen(i: number, e: MouseEvent) {
    // The click a long press or a sweep ends with is not a tap.
    if (held || swept) {
      held = false;
      swept = false;
      return;
    }
    // Enter or Space on a focused cell (a click with no pointer): open it.
    if (e.detail === 0) return onopen(i);
    onchoose(i, { touch: touched, toggle: e.ctrlKey || e.metaKey, range: e.shiftKey });
  }

  // A long press (a finger held still on a cell) starts select mode
  // (D-51). A finger that moves first is scrolling, and the browser then
  // cancels the pointer, which cancels the press. So does the page scrolling
  // under it, however that began: an iPhone's scroll bar is dragged by holding
  // it first, over the cells at the right edge, where no hold starts at all.
  const HOLD_MS = 600;
  const BAR = 30; // px
  const SLOP = 10; // px a finger may wander and still be holding
  let hold: { x: number; y: number; timer: ReturnType<typeof setTimeout> } | null = null;
  let held = false;
  let holding = $state<number | null>(null); // the cell sinking under the finger

  function pressed(i: number, e: PointerEvent) {
    touched = e.pointerType !== 'mouse';
    held = false;
    swept = false;
    letGo();
    if (!touched && e.button === 0 && onsweep) {
      // A mouse press may become a sweep once it moves to another cell.
      sweep = {
        from: i,
        to: i,
        x: e.clientX,
        y: e.clientY,
        add: e.ctrlKey || e.metaKey || e.shiftKey || selecting,
        on: false,
        touch: false,
      };
      return;
    }
    if (!touched || !onhold) return;
    if (box && e.clientX > box.getBoundingClientRect().right - BAR) return;
    holding = i;
    const timer = setTimeout(() => {
      hold = null;
      holding = null;
      held = true;
      navigator.vibrate?.(10);
      // In select mode, keep the finger down and slide: the run it crosses is
      // selected too (Google Photos' gesture), and the page does not scroll.
      // The hold that starts select mode takes the one photo only.
      const slides = selecting;
      onhold(i);
      if (!slides || !onsweep) return;
      sweep = { from: i, to: i, x: 0, y: 0, add: true, on: true, touch: true };
      onsweep(i, i, true, 'start');
    }, HOLD_MS);
    hold = { x: e.clientX, y: e.clientY, timer };
  }

  function wandered(e: PointerEvent) {
    if (hold && Math.hypot(e.clientX - hold.x, e.clientY - hold.y) > SLOP) letGo();
  }

  function letGo() {
    if (hold) clearTimeout(hold.timer);
    hold = null;
    holding = null;
  }

  // --- sweeping: selecting a run by dragging across it (0.11.0) ---------
  //
  // A mouse drag from one cell to another, or in select mode a finger held
  // and then slid, selects every cell between where it began
  // and where it is, in the grid's order (a run, as Shift-click makes, not
  // a rectangle). Near the top or bottom edge the grid scrolls by itself,
  // faster the closer the pointer is. The cell under the pointer is found
  // by its `data-i`, so it works however the grid is laid out.
  const SWEEP_START = 6; // px a mouse moves before a press is a sweep
  const EDGE = 56; // px from an edge where scrolling starts
  let sweep: {
    from: number;
    to: number;
    x: number;
    y: number;
    add: boolean;
    /** Sweeping (the mouse has moved far enough, or the hold fired). */
    on: boolean;
    touch: boolean;
  } | null = null;
  let swept = false;
  let pointer = { x: 0, y: 0 }; // where the pointer is, for scrolling
  let scrolling = 0; // the edge-scroll frame, if running

  /** The cell under a point, if any. */
  function cellAt(x: number, y: number): number | null {
    const el = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-i]');
    const i = el ? Number(el.dataset.i) : NaN;
    return Number.isInteger(i) ? i : null;
  }

  /** The pointer moved: follow it with the run. */
  function sweepTo(x: number, y: number) {
    if (!sweep) return;
    pointer = { x, y };
    if (!sweep.on) {
      if (Math.hypot(x - sweep.x, y - sweep.y) < SWEEP_START) return;
      sweep.on = true;
      onsweep?.(sweep.from, sweep.from, sweep.add, 'start');
    }
    const i = cellAt(x, y);
    if (i !== null && i !== sweep.to) {
      sweep.to = i;
      onsweep?.(sweep.from, i, sweep.add, 'move');
    }
    edgeScroll();
  }

  /** Scroll while the pointer is near the top or bottom edge. */
  function edgeScroll() {
    if (scrolling || !scroller) return;
    const step = () => {
      scrolling = 0;
      if (!sweep?.on || !scroller) return;
      const r = scroller.getBoundingClientRect();
      const top = r.top + topInset;
      const y = pointer.y;
      const d = y < top + EDGE ? -(top + EDGE - y) : y > r.bottom - EDGE ? y - (r.bottom - EDGE) : 0;
      if (!d) return;
      scroller.scrollTop += Math.max(-24, Math.min(24, d / 3));
      // The grid moved under a still pointer: the run follows it.
      const i = cellAt(pointer.x, Math.max(top + 1, Math.min(r.bottom - 1, y)));
      if (i !== null && i !== sweep.to) {
        sweep.to = i;
        onsweep?.(sweep.from, i, sweep.add, 'move');
      }
      scrolling = requestAnimationFrame(step);
    };
    scrolling = requestAnimationFrame(step);
  }

  function endSweep() {
    if (sweep?.on) {
      swept = !sweep.touch; // the click a mouse sweep ends with
      onsweep?.(sweep.from, sweep.to, sweep.add, 'end');
    }
    sweep = null;
    cancelAnimationFrame(scrolling);
    scrolling = 0;
  }

  // The mouse's sweep is followed on the window, so it carries on over the
  // filter row and past the grid's edges.
  $effect(() => {
    const move = (e: PointerEvent) => {
      if (sweep && !sweep.touch && e.pointerType === 'mouse') sweepTo(e.clientX, e.clientY);
    };
    const up = (e: PointerEvent) => {
      if (sweep && !sweep.touch && e.pointerType === 'mouse') endSweep();
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
    return () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', up);
    };
  });

  // A finger's sweep: from the touch events, which the page can stop from
  // scrolling (the finger held still for the hold, so no scroll has begun).
  function touchSweep(e: TouchEvent) {
    if (!sweep?.touch || e.touches.length !== 1) return;
    e.preventDefault();
    const t = e.touches[0];
    sweepTo(t.clientX, t.clientY);
  }
  function touchSweepEnd() {
    if (sweep?.touch) endSweep();
  }

  // Photos whose thumbnail could not be made (unsupported or damaged).
  let failed = $state(new Set<number>());
  // Those not made for want of the drive are asked for again once it is back.
  $effect(() => {
    if (!away) failed = new Set();
  });

  // The label a photo wears, if its kind is switched on.
  const labelOf = $derived.by(() => {
    const on = new Map(KINDS.filter((k) => labels.includes(k.id)).map((k) => [k.id, k.label]));
    return (p: Photo) => on.get(p.kind);
  });

  // A label sits on the photo's own top-right corner, not the square's:
  // the thumbnail is fit inside the square, so its corner is known only
  // from its shape. Each thumbnail's width / height, once loaded.
  const shapes = new SvelteMap<number, number>();

  /** The photo's own box in its square, for the shadow it casts: the
   *  square's insets, from its shape. */
  function lifted(r: number): string {
    return r >= 1 ? `${(50 - 50 / r).toFixed(2)}% 0` : `0 ${(50 - 50 * r).toFixed(2)}%`;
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
  let boxTop = $state(0); // where the box starts inside the scroller

  const OVERSCAN = 3; // rows drawn beyond the view, each way

  const cols = $derived(columnsFor(width, cell));
  const rows = $derived(Math.ceil(places / cols));
  // Before anything is drawn, a guess: the square plus padding, marks row
  // and border (8 + 4 + 22 + 1 = 35, less the 16 of side padding).
  let rowHeight = $state(0);
  const estimate = $derived(width / cols + 19);
  const rowH = $derived(rowHeight || estimate);
  const range = $derived(visibleRows(scrollTop - boxTop, viewHeight, rowH, rows, OVERSCAN));
  const first = $derived(range.start * cols);
  const slice = $derived(
    Array.from({ length: Math.max(0, Math.min(places, range.end * cols) - first) }, (_, j) => {
      const place = first + j;
      if (place < leads) {
        const layout = lead![place - blank] ?? null;
        return { photo: null, i: -1, place, layout, key: layout ? `k${layout.id}` : 'new' };
      }
      const c = whatAt(place - leads, extras);
      const layout = c.k === null ? null : extras[c.of].list[c.k];
      return { photo: photos[c.i], i: c.i, place, layout, key: layout ? `l${extras[c.of].photo.id}/${layout.id}` : `${photos[c.i].id}` };
    }),
  );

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
    thumbs.scrolled(scrollTop, viewHeight);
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
    // Not passive: a sweep stops the page scrolling under the finger.
    el.addEventListener('touchmove', touchSweep, { passive: false });
    el.addEventListener('touchend', touchSweepEnd, opts);
    el.addEventListener('touchcancel', touchSweepEnd, opts);
    window.addEventListener('scroll', letGo, { passive: true, capture: true });
    return () => {
      el.removeEventListener('touchstart', touchstart);
      el.removeEventListener('touchmove', touchmove);
      el.removeEventListener('touchend', touchend);
      el.removeEventListener('touchcancel', touchend);
      el.removeEventListener('touchmove', touchSweep);
      el.removeEventListener('touchend', touchSweepEnd);
      el.removeEventListener('touchcancel', touchSweepEnd);
      window.removeEventListener('scroll', letGo, { capture: true });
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
    void above;
    measure();
  });

  // Thumbnails load by the grid's own queue, those in view first.
  const thumbs = new ThumbQueue();
  $effect(() => {
    const top = scrollTop - boxTop;
    const from = Math.max(0, Math.floor((top + topInset) / rowH)) * cols;
    thumbs.look(from, Math.max(from, Math.ceil((top + viewHeight) / rowH) * cols));
  });

  // Report the layout to the keyboard handler (App.svelte).
  $effect(() => {
    columns = cols;
  });
  $effect(() => {
    const top = Math.max(0, scrollTop + topInset - boxTop);
    firstVisible = Math.max(0, Math.min(photos.length - 1, whatAt(Math.max(0, Math.ceil(top / rowH) * cols - leads), extras).i));
  });

  // Keep the current photo in view, so closing the loupe lands on it.
  // Scrolls only when the photo's row is off screen; again when the grid
  // gets shorter (the bottom bar opened over it).
  let lastHeight = 0;
  $effect(() => {
    const shorter = viewHeight < lastHeight;
    lastHeight = viewHeight;
    if (shorter) untrack(showCurrent);
  });
  $effect(() => {
    void current;
    void scroller;
    untrack(showCurrent);
  });
  function showCurrent() {
    const i = current;
    if (i === null || !scroller) return;
    const top = boxTop + Math.floor((leads + placeOf(i, extras)) / cols) * rowH;
    if (top < scroller.scrollTop + topInset) scroller.scrollTop = top - topInset;
    else if (top + rowH > scroller.scrollTop + scroller.clientHeight)
      scroller.scrollTop = top + rowH - scroller.clientHeight;
  }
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
    {#each slice as { photo, i, place, layout, key } (key)}
      {#if layout}
        {@const on = !!layoutsOn?.has(layout.id)}
        {@const at = corner(-layout.id)}
        <!-- A layout: of the photo before it, unfolded, or one of all of them. -->
        <div class="slot">
          <button class={['cell part', { selected: on, selecting }]} aria-pressed={layoutsOn ? on : undefined} title={layout.name} onclick={() => onlayout(layout)}>
            <span class="frame">
              <span class="pile">
                <img
                  draggable="false"
                  alt=""
                  decoding="async"
                  use:fadeIn
                  use:thumbs.load={{ url: thumbOf(layout), index: place }}
                  onload={(e) => {
                    const img = e.currentTarget as HTMLImageElement;
                    if (img.naturalHeight) shapes.set(-layout.id, img.naturalWidth / img.naturalHeight);
                  }}
                />
                {#if at}<span class="kind left icon open" style:top={at.top} style:left={at.right}><LayoutTemplate size={13} strokeWidth={2} /></span>{/if}
              </span>
            </span>
            <span class="marks name">{layout.name}</span>
          </button>
        </div>
      {:else if !photo}
        <div class="slot">
          <button class="cell part" onclick={onnew} title="Start a new layout">
            <span class="frame"><span class="blank"><Plus size={26} strokeWidth={1.75} /></span></span>
            <span class="marks name">New layout</span>
          </button>
        </div>
      {:else}
      {@const off = mismatchOf(photo)}
      {@const g = groupOf(photo)}
      {@const label = g ? null : labelOf(photo)}
      {@const l = under(photo)}
      {@const d = dupesOf(photo)}
      {@const at = g || label || l || d ? corner(photo.id) : null}
      <div class="slot">
        <button
          class="cell"
          class:rejected={photo.flag === -1}
          class:selected={selected.has(photo.id)}
          class:selecting
          class:at={marked && current === i}
          style:--ring={selecting && photo.color ? `var(--label-${photo.color})` : null}
          aria-pressed={selected.has(photo.id)}
          data-i={i}
          title={photo.name}
          class:holding={holding === i || opening === i}
          onpointerdown={(e) => pressed(i, e)}
          onpointermove={wandered}
          onpointerup={letGo}
          onpointercancel={letGo}
          oncontextmenu={(e) => {
            if (!touched && e.shiftKey) return; // the browser's own
            e.preventDefault();
            if (!touched) onmenu?.(i, e.clientX, e.clientY);
          }}
          onclick={(e) => chosen(i, e)}
        >
          <span class="frame">
            {#if failed.has(photo.id)}
              <span class="placeholder">{photo.name}</span>
            {:else}
              <!-- A stack or burst is its cover with a label; the card-pile
                   look was tried and dropped (Phil, 2026-12-03). -->
              {@const shape = shapes.get(photo.id)}
              <span class="pile">
                {#if shape}<span class="lift" style:inset={lifted(shape)}></span>{/if}
                <img
                  draggable="false"
                  alt={photo.name}
                  decoding="async"
                  use:fadeIn
                  use:thumbs.load={{ url: thumbUrl(photo, 'g'), index: place }}
                  onload={(e) => {
                    const img = e.currentTarget as HTMLImageElement;
                    opens(photo.id);
                    if (img.naturalHeight)
                      shapes.set(photo.id, img.naturalWidth / img.naturalHeight);
                  }}
                  onerror={() => {
                    failed = new Set(failed).add(photo.id);
                    void askWhy(photo.id);
                  }}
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
            {#if photo.flag !== 0 || photo.rating > 0 || photo.edited}
              <span class="badges" class:contradicts={off?.flag || off?.stars || off?.edited}>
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
                {#if photo.edited}
                  <!-- Edit's own icon, lit (Phil, 2026-12-26). -->
                  <span class="edited" role="img" aria-label="Edited"><Aperture size={13} strokeWidth={2} /></span>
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
        {#if g && at && !failed.has(photo.id)}
          <!-- The group's label, a key of its own beside the cell (a
               button cannot hold another): tap to show what is in it, tap
               again (on any of them) to fold them back. -->
          <span class="over">
            <span class="pile">
              <button
                class="kind stack"
                class:open={g.open}
                class:mixed={g.mixed}
                style:top={at.top}
                style:right={at.right}
                title={g.title}
                aria-label={g.title}
                aria-expanded={g.open}
                onclick={() => ontoggle(g.key)}>{g.label}</button
              >
            </span>
          </span>
        {/if}
        {#if d && at && !failed.has(photo.id)}
          <!-- Its dupes, at the bottom: shown and folded apart from the RAW and JPEG. -->
          <span class="over">
            <span class="pile">
              <button class={['kind stack icon', { open: d.open }]} style:bottom={at.top} style:right={at.right} title={d.title} aria-label={d.title} aria-expanded={d.open} onclick={() => ontoggle(d.key)}
                ><Copy size={13} strokeWidth={2} />{d.label}</button
              >
            </span>
          </span>
        {/if}
        {#if l && at && !failed.has(photo.id)}
          <!-- Its layouts, at the other corner: a key of its own, so both can be
               open at once. -->
          {@const says = `${l.list.length === 1 ? 'A layout' : `${l.list.length} layouts`} with this photo: ${l.open ? 'fold back' : 'show'}`}
          <span class="over">
            <span class="pile">
              <button class={['kind stack left icon', { open: l.open }]} style:top={at.top} style:left={at.right} title={says} aria-label={says} aria-expanded={l.open} onclick={() => onunder(photo)}
                ><LayoutTemplate size={13} strokeWidth={2} />{l.list.length > 1 ? l.list.length : ''}</button
              >
            </span>
          </span>
        {/if}
      </div>
      {/if}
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
    /* A long press is select mode's, not the browser's image menu. */
    -webkit-touch-callout: none;
    -webkit-user-select: none;
    user-select: none;
  }
  /* Held down by a finger: the photo sinks a little as select mode nears. */
  .cell .frame {
    transition: transform 450ms ease-out;
  }
  .cell.holding .frame {
    transform: scale(0.94);
  }
  @media (prefers-reduced-motion: reduce) {
    .cell .frame {
      transition: none;
    }
  }
  /* A square for the photo; the marks row follows it. */
  .frame {
    position: relative;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
  }
  /* A thumbnail still being made (lib/fade.ts): a soft band of light
     sweeps across the empty square every 1.6 s, on the neutral surround.
     With reduced motion, a still, faint fill instead. */
  .frame:global(.coming) {
    overflow: hidden;
    background: rgb(128 128 128 / 0.1);
  }
  .frame:global(.coming)::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(
      100deg,
      transparent 30%,
      rgb(255 255 255 / 0.14) 50%,
      transparent 70%
    );
    transform: translateX(-100%);
    animation: sheen 1.6s ease-in-out infinite;
  }
  @keyframes sheen {
    to {
      transform: translateX(100%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .frame:global(.coming)::after {
      animation: none;
      transform: none;
      background: rgb(255 255 255 / 0.05);
    }
  }
  .marks {
    height: 22px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding-top: 4px;
  }
  /* A selected photo (D-51): a green ring inside the cell, so it never
     covers the neighbors' dividers, with a white inner edge so it shows on
     the light gray too (Phil, 2026-12-01). */
  .cell.selected {
    box-shadow:
      inset 0 0 0 3px var(--accent),
      inset 0 0 0 4px rgb(255 255 255 / 0.85);
  }
  /* Select mode (Phil, 2026-12-04): gray, not the accent, which a
     green label would hide in; a color label set while selecting colors
     the ring, and leaving select mode leaves only the label's own bar. */
  .cell.selected.selecting {
    box-shadow:
      inset 0 0 0 3px var(--ring, var(--pick-ring)),
      inset 0 0 0 4px var(--pick-edge),
      inset 0 3px 8px 2px var(--pick-well);
    background: var(--pick-well);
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
  /* The photo's area in its square, where a label is placed. */
  .pile {
    position: absolute;
    inset: 0;
  }
  /* The shadow a photo casts on the stage (rx-ui's depth.css --cast): a box
     of the photo's own shape under it, so nothing lies on the picture. A
     box-shadow, not a drop-shadow filter, which would slow scrolling. */
  .lift {
    position: absolute;
    box-shadow: var(--cast);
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
  /* Layouts and dupes: an icon, as tall as the words of the other label. */
  .kind.icon {
    display: flex;
    align-items: center;
    gap: 3px;
    min-height: 16px;
    padding: 1px 4px;
  }
  .blank {
    display: grid;
    place-items: center;
    width: 64%;
    aspect-ratio: 0.8;
    border: 2px dashed color-mix(in srgb, var(--stage-fg) 55%, transparent);
    border-radius: 6px;
    color: var(--accent);
  }
  .part {
    background: rgb(128 128 128 / 0.14);
  }
  .name {
    display: block;
    overflow: hidden;
    color: var(--stage-fg);
    font-size: 0.75rem;
    line-height: 18px;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The keyboard's cursor while taps select. */
  .cell.at {
    outline: 2px dashed var(--accent);
    outline-offset: -6px;
  }
  .kind.left.open,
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
  .rejected img,
  .rejected .lift {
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
  /* Lit, as an icon that is on is in the panels, but softly: there may be many.
     The light is a gradient behind it, not a drop-shadow filter, which would
     slow scrolling. The same green in both themes: the pill is always dark. */
  .edited {
    position: relative;
    color: #b8bb26;
  }
  .edited::before {
    content: '';
    position: absolute;
    inset: -3px -5px;
    background: radial-gradient(closest-side, rgb(184 187 38 / 0.28), transparent);
  }
  .edited :global(svg) {
    position: relative;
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
