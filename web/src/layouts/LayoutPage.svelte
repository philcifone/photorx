<!-- Layouts (SPEC 16): one page of a fixed size, with whole photos, words and shapes
     on it. The page on its stage, the layout's photos in a strip (a page on one that is
     on it, green while it shows) that the film key puts away, and the list of what is
     on the page: beside the stage on a desktop, its width dragged, and under it on a
     phone, a sheet with the edit page's handle. -->
<script lang="ts">
  import CropScreen from 'rx-ui/CropScreen.svelte';
  import type { Pt } from 'rx-ui/shapes';
  import FileIcon from '@lucide/svelte/icons/file';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Handle from 'rx-ui/Handle.svelte';
  import { SHARES, type Place } from 'rx-ui/pane';
  import { MediaQuery } from 'svelte/reactivity';
  import Splitter from '../components/Splitter.svelte';
  import '../editor/editor.css';
  import { edgeTab } from '../editor/lib/edgetab.svelte';
  import FilmStrip from '../components/FilmStrip.svelte';
  import { marked } from '../lib/strip';
  import { tuck } from '../lib/tuck';
  import { STEPS } from '../lib/panelwidth';
  import Carried from './Carried.svelte';
  import LayoutList from './LayoutList.svelte';
  import LayoutStage, { type Arm } from './LayoutStage.svelte';
  import PageTool from './PageTool.svelte';
  import PageTop, { type Pane } from './PageTop.svelte';
  import { pictureUrl, type Slot } from './api';
  import { carry } from './carry';
  import { layouts } from './layouts.svelte';
  import { croppedPage } from './page';
  import { PageCrop } from './pagecrop.svelte';

  let { onadd, onedit, onleave, ondelete }: { onadd: () => void; onedit: (slot: string) => void; onleave: () => void; ondelete: () => void } = $props();

  let stage = $state<LayoutStage>();
  let arm = $state<Arm>(null);
  let cropping = $state(false);
  /** What the lens looks at, and where it last did. */
  let lens = $state<Pt | null>(null);
  let lensLast: Pt = [0.5, 0.5];
  function setLens(on: boolean) {
    if (lens) lensLast = lens;
    lens = on ? lensLast : null;
  }
  /** The page's settings, or its background, are in the layers' place. */
  let pane = $state<Pane>(null);
  function togglePane(to: Pane) {
    pane = pane === to ? null : to;
    layouts.sel = arm = null;
    cropping = false;
  }
  // Something picked on the page: back to the layers, where its card is.
  $effect(() => {
    if (layouts.sel === null) return;
    pane = null;
    marks = new Set();
  });
  /** The page in the crop screen. */
  let framing = $state.raw<PageCrop | null>(null);
  function cropPage() {
    layouts.sel = arm = null;
    cropping = false;
    setLens(false);
    framing = new PageCrop(layouts.page, layouts.picture, (part) => {
      framing = null;
      if (!part) return;
      layouts.set(croppedPage(layouts.page, part));
      stage?.fit();
    });
  }
  const note = $derived(!layouts.page.items.length && layouts.slots.length ? 'Tap a photo below, or drag it here' : '');

  // --- the sheet, on a phone: the edit page's (Editor.svelte), row for row ---
  const phone = new MediaQuery('max-width: 760px');
  let place = $state<Place>('normal');
  /** The page's share while a finger drags the handle. */
  let share = $state<number | null>(null);
  /** Pulled up it stops lower while the strip shows (.filmed), or there would be no page. */
  const shares = $derived({ ...SHARES, expanded: layouts.film ? 38 : SHARES.expanded });
  let above = $state<HTMLElement>();
  let sheet = $state<HTMLElement>();
  const rows = $derived(share === null || !phone.current ? undefined : `minmax(0, ${share}fr) minmax(var(--peek), ${100 - share}fr)`);
  let panelW = $state(STEPS.start);
  let resizing = $state(false);

  let body = $state<HTMLElement>();

  // Several of them marked, to take off together. A photo in hand here is one in hand
  // on the page, so with one mark left it stays a mark.
  let marks = $state.raw<ReadonlySet<string>>(new Set());
  let last: string | null = null;
  const inHand = $derived(layouts.item?.kind === 'photo' ? layouts.item.slot : null);
  function mark(slot: string, run: boolean) {
    if (marks.size === 1 && marks.has(slot)) return void (marks = new Set());
    const keys = layouts.slots.map((s) => s.slot);
    const next = marked(keys, { at: keys.indexOf((marks.size ? last : inHand) ?? ''), many: marks }, keys.indexOf(slot), run);
    last = keys[next.at] ?? slot;
    layouts.sel = null;
    marks = next.many.size ? next.many : new Set([last]);
  }
  function takeOff(slots: ReadonlySet<string>) {
    layouts.putAway(slots);
    marks = new Set([...marks].filter((m) => !slots.has(m)));
  }

  // --- the strip: a tap puts a photo on the page, a drag puts it where it is let
  // go. A finger holds it first, or it scrolls the strip (carry.ts). ---
  let ghost = $state.raw<{ slot: string; url: string; from: DOMRect; start: Pt; at: Pt; land: { w: number; h: number } | null; back: boolean } | null>(null);
  const small = (s: Slot) => pictureUrl(layouts.open!.id, s, 320);
  const taking = (slot: string) =>
    carry({
      onlift: (node, x, y) => (ghost = { slot, url: small(layouts.slotOf(slot)!), from: node.getBoundingClientRect(), start: [x, y], at: [x, y], land: null, back: false }),
      onmove(x, y) {
        if (ghost) ghost = { ...ghost, at: [x, y], land: stage?.spot(x, y) ? (ghost.land ?? stage.landing(slot)) : null };
      },
      onend(to) {
        const at = to && stage?.spot(...to);
        if (at) {
          ghost = null;
          layouts.place(slot, at);
        } else if (ghost) ghost = { ...ghost, back: true };
      },
      onheld: () => mark(slot, false),
    });

  function onkeydown(e: KeyboardEvent) {
    // The crop screen has its own, and the add tab's column its Escape.
    if (e.defaultPrevented || framing || edgeTab.open || layouts.exporting || document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    if (pane && e.key === 'Escape') {
      t?.blur(); // what is typed counts
      pane = null;
      return e.preventDefault();
    }
    if (t?.closest('input, textarea, select')) return;
    const it = layouts.item;
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.code === 'KeyZ') (e.shiftKey ? layouts.redo : layouts.undo)();
    else if (mod && e.code === 'KeyD' && it) layouts.another(it);
    else if (mod) return;
    else if ((e.key === 'Delete' || e.key === 'Backspace') && it) layouts.drop(it.id);
    else if (e.key.toLowerCase() === 'z' && !e.repeat) stage?.toggleZoom();
    else if (e.key === 'Escape') {
      if (lens) setLens(false);
      else if (arm) arm = null;
      else if (cropping) cropping = false;
      else if (marks.size) marks = new Set();
      else if (layouts.sel) layouts.sel = null;
      else onleave();
    } else return;
    e.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div class={['editor layout', phone.current && place, { filmed: layouts.film, framing, grabbing: share !== null || resizing }]} style:--panel-w="{panelW}px" style:grid-template-rows={rows}>
  {#if layouts.open}
    <div class={['left', { bare: !layouts.film }]} bind:this={above}>
      {#if layouts.error}<div class="told bad" role="status">{layouts.error}</div>{/if}
      {#if layouts.changed.length}
        <div class="told">
          <span>{layouts.changed.length === 1 ? '1 photo has' : `${layouts.changed.length} photos have`} changed in the library</span>
          <button class="raised" onclick={() => layouts.update()}><RefreshCw size={16} strokeWidth={1.75} />{layouts.changed.length === 1 ? 'Update' : 'Update all'}</button>
        </div>
      {/if}
      <LayoutStage bind:this={stage} bind:arm bind:cropping bind:lens {note} />
      {#if layouts.film}
        <div class="filmstrip" out:tuck>
          <FilmStrip
            list={layouts.slots}
            key={(s) => s.slot}
            about={(s) => ({
              name: s.name,
              url: s.missing ? null : small(s),
              title: layouts.copies(s.slot).length ? `${s.name}, on the page. Drag it there for one more (with a finger, hold it first)` : `Put ${s.name} on the page`,
              label: layouts.copies(s.slot).length ? `${s.name}, on the page` : `Put ${s.name} on the page`,
              off: `Take ${s.name} off this layout (Undo brings it back)`,
            })}
            at={inHand}
            many={marks}
            ontap={(slot) => layouts.tapped(slot)}
            onmark={mark}
            onremove={takeOff}
            grab={taking}
            faint={(s) => ghost?.slot === s.slot}
          >
            {#snippet over(s)}
              {const on = $derived(layouts.copies(s.slot))}
              {#if s.changed}<span class="chg"><RefreshCw size={12} strokeWidth={2.4} /></span>{:else if on.length}<span class={['onpage', { seen: on.some((i) => !i.off) }]}><FileIcon size={13} strokeWidth={2.4} /></span>{/if}
            {/snippet}
            {#snippet empty()}<span class="none">Add photos with the green tab</span>{/snippet}
          </FilmStrip>
        </div>
      {/if}
      {#if framing}<div class="frame-page"><CropScreen host={framing} /></div>{/if}
    </div>
    <aside class="sheet one-pane" bind:this={sheet} aria-label="On the page">
      <div class="resizer"><Splitter panel={STEPS} edge="left" label="Panel width" bind:width={panelW} bind:held={resizing} /></div>
      <div class="grabber">
        <Handle {place} {shares} onplace={(p) => (place = p)} ondrag={(s) => (share = s)} picture={above} pane={sheet} labels={{ down: 'Show the layers', expanded: 'Shrink the panel', normal: 'Expand the panel' }} />
      </div>
      {#snippet head()}<PageTop open={pane} onopen={togglePane} far={stage?.far() ?? null} lens={!!lens} oncrop={cropPage} onzoom={() => stage?.toggleZoom()} onlens={setLens} />{/snippet}
      <div class="sheet-body well-frame" bind:this={body} inert={!!framing || phone.current && place === 'down' && share === null}>
        {#if pane}<PageTool what={pane} {head} {ondelete} />{/if}
        <!-- Kept while the page's settings have its place, so it comes back as it was. -->
        <div class={['side scroll-well tab-room', { aside: pane, 'tab-drag': edgeTab.drag !== null, 'tab-gentle': edgeTab.gentle }]} style:--room={edgeTab.room}>
          <LayoutList bind:arm bind:cropping anchor={body} away={!!framing || pane !== null || layouts.exporting} {head} {onadd} {onedit} />
        </div>
      </div>
    </aside>
  {:else}
    <p class="wait">{layouts.loading ? 'Loading...' : layouts.error || 'No such layout.'}</p>
  {/if}
</div>
{#if ghost}{#key ghost.start}<Carried {...ghost} onback={() => (ghost = null)} />{/key}{/if}

<style>
  .none {
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.86rem;
    opacity: 0.5;
  }

  .layout {
    position: fixed;
    inset: calc(var(--head-h) + env(safe-area-inset-top)) 0 0;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) var(--panel-w, 380px);
    grid-template-rows: minmax(0, 1fr);
    background: var(--bg);
    transition: grid-template-rows 0.38s cubic-bezier(0.32, 0.72, 0, 1);
  }

  /* Cropping the page, as the edit page's crop: it has the panel's room, and a phone
     whole, over the top bar. */
  .framing {
    grid-template-columns: minmax(0, 1fr) 0px;
  }
  .framing .sheet {
    border-left: 0;
  }
  .framing .sheet-body {
    opacity: 0;
  }
  .frame-page {
    position: absolute;
    inset: 0;
    z-index: 5;
  }
  /* A page is not tilted or turned: the crop screen's keys for those. */
  .frame-page :global(:is(.tilts, .row:has(> [aria-label='What to work on']))) {
    display: none;
  }

  .left {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--deck);
  }

  /* The finger leads while dragging. */
  .grabbing {
    transition: none;
  }

  .bare {
    background: var(--stage);
  }

  .sheet {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border-left: var(--hairline);
  }

  .sheet-body {
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    transition: opacity 0.25s cubic-bezier(0.32, 0.72, 0, 1);
  }

  .side {
    --pad: 14px;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--fill-strong) transparent;
    padding: 12px var(--pad) calc(16px + env(safe-area-inset-bottom));
  }

  .side.aside {
    display: none;
  }

  /* Edit mode's bar is under the list, on the edge: a little room, for the last row
     to clear the fade over the bar. */
  .sheet-body:has(> :global([role='toolbar'])) .side {
    padding-bottom: 16px;
  }

  .grabber {
    display: none;
  }

  @media (max-width: 760px) {
    .layout {
      --peek: calc(22px + env(safe-area-inset-bottom));
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 52fr) minmax(var(--peek), 48fr);
    }
    .layout.expanded {
      grid-template-rows: minmax(0, 22fr) minmax(var(--peek), 78fr);
    }
    .layout.expanded.filmed {
      grid-template-rows: minmax(0, 38fr) minmax(var(--peek), 62fr);
    }
    .layout.framing.framing {
      --peek: 0px;
      --crop-head: env(safe-area-inset-top);
      --crop-foot: max(10px, env(safe-area-inset-bottom));
      inset: 0;
      z-index: 3; /* the top bar is 2 */
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 100fr) minmax(0, 0fr);
    }
    .framing.framing .sheet {
      margin-top: 0;
      box-shadow: none;
    }
    .layout.down {
      grid-template-rows: minmax(0, 100fr) minmax(var(--peek), 0fr);
    }

    /* The sheet's rounded top lies over the foot of what is above it. */
    .left {
      padding-bottom: var(--radius-window);
    }
    .sheet {
      z-index: 1;
      margin-top: calc(-1 * var(--radius-window));
      border-left: 0;
      border-radius: var(--radius-window) var(--radius-window) 0 0;
      box-shadow: var(--rims), 0 -4px 20px rgb(0 0 0 / var(--raised-shadow));
      overflow: hidden;
    }
    /* The strip and what shows round the sheet's corners are one plate: no edge under
       the strip, and no shade of the sheet's on it. */
    .filmstrip :global(.deck) {
      box-shadow: inset 0 var(--raised-rim-w) 0 rgb(255 255 255 / var(--raised-rim));
    }
    .filmed .sheet {
      box-shadow: var(--rims);
    }
    .grabber {
      --radius-lg: var(--radius-window);
      display: block;
      flex: none;
    }
    .resizer {
      display: none;
    }
    .down:not(.grabbing) .sheet-body {
      opacity: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .layout,
    .sheet-body {
      transition: none;
    }
  }

  .told {
    --under: var(--card);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 14px;
    background: var(--card);
    border-bottom: var(--hairline);
    font-size: 0.88rem;
  }

  .told .raised {
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 34px;
    padding: 0 12px;
  }

  .bad {
    color: var(--danger);
  }

  .wait {
    grid-column: 1 / -1;
    place-self: center;
    color: var(--fg-dim);
  }

  .filmstrip {
    flex: none;
  }

  /* On the page: its icon in green, or gray while it is hidden there. No glow. */
  .onpage {
    position: absolute;
    pointer-events: none;
    top: -6px;
    right: -6px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: var(--card);
    box-shadow: 0 0 0 1px var(--line);
    color: var(--fg-dim);
  }

  .seen {
    color: var(--accent);
  }

  .seen :global(svg) {
    fill: color-mix(in srgb, var(--accent) 30%, transparent);
  }

  .chg {
    position: absolute;
    pointer-events: none;
    top: -5px;
    right: -5px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fabd2f;
    color: #1d2021;
  }
</style>
