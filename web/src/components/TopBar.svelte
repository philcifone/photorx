<!-- RX-UI: the bar and its tabs, copied in all three apps. -->
<!-- The family top bar (~/.claude/patterns/top-bar.md; chosen by Phil,
     2026-11-30): "photoRx" in a dark tab hanging from the top-left corner,
     then a frosted bar in the cards' color with the folder's count, rescan,
     the theme toggle and Settings, and at the right the name tab's
     mirror image in green: the main action. Edit, on the current photo;
     in edit mode, Export the edited photo (D-49, Phil, 2026-12-04; it was
     Export from 2026-12-01, which moved to the filter rows). While a mask
     is worked on it is Done, a check, as glitchRx's: a stray tap up there
     ends the mask rather than opening Export. Where photos are chosen it has
     more than one way on (`ways`: Edit, Layout; EndTab.svelte), and while they
     are chosen for a layout it is Add.

     Where you are is the row under it, the breadcrumbs (Crumbs.svelte). The
     same bar stands over the grid, the photo view and edit mode.

     On phones the name tab pulls down a menu with the theme, Settings and
     all folders, which leave the bar (PullTab.svelte). Export becomes an icon.

     The tabs are drawn by HangingTab.svelte; measuring them is as in
     glitchRx's TopBar.svelte. -->
<script lang="ts">
  import { Check, Download, FolderDown, Moon, Settings, Sun } from '@lucide/svelte';
  import FunnelX from '@lucide/svelte/icons/funnel-x';
  import X from '@lucide/svelte/icons/x';
  import { MediaQuery } from 'svelte/reactivity';
  import Crumbs from './Crumbs.svelte';
  import EndTab, { type Way } from './EndTab.svelte';
  import HangingTab from './HangingTab.svelte';
  import PullTab from './PullTab.svelte';
  import { curveInset, hangingCurve, lineEnd, widthAround } from '../lib/edgetab';
  import type { Crumb } from '../lib/crumbs';
  import { waits } from '../lib/waits.svelte';
  import WaitRow from './WaitRow.svelte';
  import { setTheme, theme } from '../lib/theme.svelte';
  import type { Snippet } from 'svelte';
  import LibraryKey from './LibraryKey.svelte';
  import ScanKey from './ScanKey.svelte';
  import { libraries } from '../lib/libraries.svelte';
  import type { ComponentProps } from 'svelte';

  let {
    crumbs,
    onback,
    count,
    unit = 'photos',
    total = null,
    onclear,
    away,
    scan,
    onsettings,
    action,
    version = '',
    tools = null,
    film,
    over = false,
    covered = false,
    tabEdge = $bindable(0),
  }: {
    /** Where you are (lib/crumbs.ts); none on the folder list. */
    crumbs: Crumb[];
    /** Leave the open photo, or edit mode, for the grid. */
    onback: () => void;
    /** Photos showing in the open folder (hidden when 0, and on a phone in
     *  edit mode, where the row under the photo says how many). */
    count: number;
    /** What they are. */
    unit?: string;
    /** All photos in the folder, when a filter shows fewer: "50 of 1,237". */
    total?: number | null;
    /** The grid is filtered: the count is a key that shows everything again. */
    onclear?: () => void;
    /** Somewhere else than the folder list. */
    away: boolean;
    /** The arrows, and the window they open (ScanKey). */
    scan: Omit<ComponentProps<typeof ScanKey>, 'size'>;
    onsettings: () => void;
    /** The green tab: the ways on from the photos chosen (Edit, or a drawer of them), or one
     *  thing: Export in edit mode (D-49), Done, Import at a card. */
    action: { ways: Way[] } | { kind: 'export' | 'done' | 'import'; enabled: boolean; title: string; run: () => void };
    /** The server's, at the foot of the phone's menu. */
    version?: string;
    /** The film key, in the middle of the bar. */
    film?: Snippet;
    /** At a photo: its keys, where Rescan is (Compare; EditKeys). */
    tools?: Snippet | null;
    /** Over the photo view, which covers the page. */
    over?: boolean;
    /** Over a page that covers even the editor (layouts/PageSize). */
    covered?: boolean;
    /** Out: where the position line stops, px from the right (lineEnd). */
    tabEdge?: number;
  } = $props();

  // The tabs are measured, because their depth changes in a home-screen app
  // (they reach up behind the status bar), and the curve is drawn to fit.
  const DEPTH = 48; // px below the safe area: the bar's 44, and 4 more (the family's 44/48, as glitchRx, 2026-12-01; was 52/58)
  let tabH = $state(DEPTH);
  let endW = $state(140);
  let nameW = $state(140);
  // The curve leaves the green tab room for its icon on phones.
  const curve = $derived(hangingCurve(tabH, Math.min(52, endW - 24)));
  $effect(() => {
    tabEdge = lineEnd(endW, curve.s);
  });

  /** One column (App.svelte): the name tab pulls down. */
  const phone = new MediaQuery('max-width: 720px');
  let pullW = $state(114);
  let filmW = $state(0);

  // Its word gone, the green tab is made to its icon: a square of its face as
  // wide as the tab is deep, between the screen's edge and the curve, with the
  // icon in the middle, as far from the curve as from the other three sides.
  const slim = new MediaQuery('max-width: 599px');
  const slimW = $derived(slim.current ? widthAround(DEPTH, tabH, tabH - DEPTH / 2) : 0);

  // The toggle shows the theme it switches to: a moon in light mode, a sun
  // in dark. It is a shortcut; Settings also offers System.
  const dark = $derived(theme.current === 'dark');
  function toggleTheme() {
    setTheme(dark ? 'light' : 'dark');
  }
</script>

<header
  id="top-bar"
  class={{ 'over-photo': tools !== null, over, covered }}
  style:--name-w={phone.current ? `${pullW}px` : null}
  style:--end-w={slimW ? `${slimW.toFixed(1)}px` : null}
  style:--flare="{curve.s.toFixed(2)}px"
  style:--tab-h="{DEPTH}px"
>
  {#if phone.current}
    <PullTab
      {away}
      {onsettings}
      {version}
      depth={DEPTH}
      safe={Math.max(0, tabH - DEPTH)}
      bind:width={pullW}
    />
  {:else}
    <a class="tab name" href="#/" title="All folders" bind:clientWidth={nameW}>
      <HangingTab id="tab-name" w={nameW} h={tabH} visible={DEPTH}><h1>photoRx</h1></HangingTab>
    </a>
  {/if}

  <div class="middle">
    {#if film}
      <!-- In the middle of the whole bar, or as near as the keys leave it room. -->
      <i class="lead" style:--half="{filmW / 2}px"></i>
      <div class="film-at" bind:clientWidth={filmW}>{@render film()}</div>
    {/if}
    <div class="keys">
      {#if tools && phone.current}
        <!-- Editing on a phone: the row under the photo says how many. -->
      {:else if onclear}
        <!-- Beside the film key on a phone there is no room for a second number. -->
        {@const said = total !== null ? `${count.toLocaleString()} of ${total.toLocaleString()}` : `${count.toLocaleString()} ${unit}`}
        <button class={['raised clear', { long: said.length > 10, longer: said.length > 12 }]} onclick={onclear} title="Clear the filter" aria-label="{said}. Clear the filter">
          {#if film && phone.current}<FunnelX size={17} strokeWidth={1.75} />{:else}<span>{count.toLocaleString()}<span class="rest">{said.slice(count.toLocaleString().length)}</span></span><X size={15} strokeWidth={2} />{/if}
          <i class="reach"></i>
        </button>
      {:else if film && phone.current}
        <!-- No room beside the film key, whose own number it would be taken for. -->
      {:else if total !== null}
        <span class="count">{count.toLocaleString()} of {total.toLocaleString()}</span>
      {:else if count > 0}
        <span class="count">{count.toLocaleString()}<span class="unit">{' '}{unit}</span></span>
      {/if}
      {#if tools}
        {@render tools()}
      {:else}
        <!-- Smaller on a phone, where it stands alone beside Edit. -->
        <ScanKey {...scan} size={phone.current ? 17 : 20} />
      {/if}
      {#if !phone.current}
        {#if libraries.several}<LibraryKey />{/if}
        <button
          class="icon-btn flat"
          aria-label={dark ? 'Light theme' : 'Dark theme'}
          title={dark ? 'Light theme' : 'Dark theme'}
          onclick={toggleTheme}
        >
          {#if dark}
            <Sun size={20} strokeWidth={1.75} />
          {:else}
            <Moon size={20} strokeWidth={1.75} />
          {/if}
        </button>
        <button class="icon-btn flat" aria-label="Settings" title="Settings" onclick={onsettings}>
          <Settings size={20} strokeWidth={1.75} />
        </button>
      {/if}
    </div>
  </div>

  <!-- The main action, in the name tab's mirror image, green. -->
  <div class="spot" bind:clientWidth={endW} bind:clientHeight={tabH}>
    {#if 'ways' in action}
      <EndTab ways={action.ways} width={endW} depth={DEPTH} safe={Math.max(0, tabH - DEPTH)} inset={curveInset(tabH, curve, tabH - DEPTH / 2)} slim={slim.current} />
    {:else}
      <button
        class="tab end"
        disabled={!action.enabled}
        onclick={action.run}
        title={action.title}
        aria-label={{ export: 'Export', done: 'Done', import: 'Import' }[action.kind]}
      >
        <HangingTab id="tab-end" w={endW} h={tabH} visible={DEPTH} flip>
          {#if action.kind === 'import'}
            <FolderDown size={phone.current ? 22 : 18.5} strokeWidth={1.8} /><span class="label">Import</span>
          {:else if action.kind === 'done'}
            <Check size={20} strokeWidth={2} /><span class="label">Done</span>
          {:else}
            <Download size={18} strokeWidth={2} /><span class="label">Export</span>
          {/if}
        </HangingTab>
      </button>
    {/if}
  </div>

  {#if crumbs.length}
    <div class="path">{#if waits.said}<WaitRow wait={waits.said} />{:else}<Crumbs {crumbs} {onback} />{/if}</div>
  {/if}
</header>

<style>
  header {
    /* To the screen's edges on a phone held sideways too: its camera is at the
       middle of that edge, below the bar, so nothing here makes room for it. */
    /* The name tab is sized for its word; --bar-h comes from app.css. */
    --name-w: 140px;
    --end-w: 140px;
    --safe-top: env(safe-area-inset-top);

    /* Fixed, not a grid item: in a home-screen app on iOS, a bar that is
       part of the layout draws blurred on start (iOS's own top-edge
       effect), and a fixed one does not (tested on Phil's iPhone,
       2026-12-19; ~/.claude/patterns/pwa.md). The shell's 'bar' row is
       kept, empty, the same height, so nothing below it moves. */
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2; /* the tab hangs over the content below */
    display: grid;
    grid-template-columns:
      var(--name-w)
      minmax(0, 1fr)
      var(--end-w);
    grid-template-rows: var(--bar-h) auto;
    align-items: center;
    padding-top: var(--safe-top);
    color: var(--fg);
  }
  header.over {
    z-index: 11; /* the photo view is 10 */
  }

  header.covered {
    z-index: 53; /* the page of layouts is 52 */
  }

  /* The breadcrumbs, behind the tabs' feet, which hang over them. */
  .path {
    grid-column: 1 / -1;
    grid-row: 2;
    min-width: 0;
    position: relative;
    z-index: -1;
  }

  /* The bar: the cards' color, frosted, on a layer behind the contents. It
     runs from under one tab's flat part to under the other's, so none
     shows around the curves. */
  header::before {
    content: '';
    position: absolute;
    inset: 0 max(0px, var(--end-w) - var(--flare) - 6px) var(--crumbs-h) max(0px, var(--name-w) - var(--flare) - 6px);
    z-index: -1;
    border-bottom: 1px solid var(--line);
    background: color-mix(in srgb, var(--card) 78%, transparent);
    box-shadow: var(--cast);
    backdrop-filter: saturate(180%) blur(20px);
  }
  @supports not (backdrop-filter: blur(1px)) {
    header::before {
      background: var(--card);
    }
  }

  /* ---- The tabs -------------------------------------------------- */

  .tab,
  .spot {
    position: relative;
    align-self: start;
    width: 100%;
    /* Up through the safe area (home-screen mode) and down past the bar. */
    margin-top: calc(-1 * var(--safe-top));
    height: calc(var(--tab-h) + var(--safe-top));
    /* The words: level with the bar's, in its middle rather than the
       tab's, and centered on the visible body, the screen's edge to the
       curve's middle. */
    --foot: calc(var(--tab-h) - var(--bar-h));
  }

  /* The dark page color and a light grey, the same in both themes. */
  .name {
    --tab-face: #1d2021;
    --cap-pad: var(--safe-top) calc(var(--flare) / 2) var(--foot) 0;
    grid-column: 1;
    color: #d5c4a1;
    text-decoration: none;
  }
  .name h1 {
    font-size: 1.15rem;
    white-space: nowrap;
  }
  .name:focus-visible {
    outline: none;
  }
  .name:focus-visible h1 {
    outline: 2px solid var(--accent);
    outline-offset: 4px;
    border-radius: 6px;
  }

  .spot {
    grid-column: 3;
    grid-row: 1;
  }
  /* The main action: the name tab's mirror image, in the accent. */
  .end {
    --tab-face: var(--accent);
    --cap-pad: var(--safe-top) 0 var(--foot) calc(var(--flare) / 2);
    margin-top: 0;
    color: var(--accent-fg);
    font-weight: 600;
    /* Only the painted tab takes taps (HangingTab.svelte). */
    pointer-events: none;
  }
  /* The tab's word in the heading face, as glitchRx's (its D-104;
     Phil, 2026-12-07). */
  .end .label {
    font-family: var(--font-head);
    font-weight: 400;
  }
  .end:disabled {
    --tab-face: color-mix(in srgb, var(--accent) 45%, var(--fg-dim));
    /* Not see-through: an icon's lines would show darker where they cross. */
    color: color-mix(in srgb, var(--accent-fg) 60%, var(--tab-face));
    cursor: default;
  }
  .end:focus-visible {
    outline: none;
  }
  .end:focus-visible :global(.words) {
    outline: 2px solid var(--accent-fg);
    outline-offset: 4px;
    border-radius: 6px;
  }

  /* At a photo nothing falls on it: the photo view and the editor draw the
     head's shadow under the photo. */
  .over-photo .path :global(.breadcrumbs) {
    box-shadow: none;
  }

  /* ---- The bar's contents ---------------------------------------- */

  .middle {
    grid-column: 2;
    min-width: 0;
    display: flex;
    align-items: center;
    --gap: 8px;
    gap: var(--gap);
    padding: 0 4px 0 var(--before);
    --before: 8px;
  }
  .lead {
    flex: 0 1 calc(50vw - var(--name-w) - var(--before) - var(--half));
    margin-right: calc(-1 * var(--gap));
  }
  .film-at {
    flex: none;
  }
  .count {
    flex: none;
    color: var(--fg-dim);
    font-size: 0.85rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .clear {
    flex: none;
    display: flex;
    align-items: center;
    gap: 5px;
    height: 31px; /* as the film key beside it */
    margin-right: 4px;
    padding: 0 8px 0 10px;
    color: var(--fg);
    font-size: 0.85rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  /* Where the whole of it has no room: "1,237", not "1,237 of 2,409". */
  @media (max-width: 429px) {
    .longer .rest {
      display: none;
    }
  }
  @media (max-width: 374px) {
    .long .rest {
      display: none;
    }
  }
  @media (max-width: 339px) {
    .clear .rest {
      display: none;
    }
  }
  /* A bigger target than it looks (the key's ::before and ::after draw it). */
  .clear .reach {
    position: absolute;
    inset: -7px -4px;
  }
  .clear :global(svg) {
    color: var(--accent);
  }
  .keys {
    flex: none;
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: inherit;
  }

  /* ---- Phones ------------------------------------------------------ */

  /* Phones: Export becomes a narrower tab around its icon. */
  @media (max-width: 599px) {
    .end {
      --cap-pad: var(--safe-top) 0 0 calc(var(--end-w) - var(--tab-h));
    }
    .end .label {
      display: none;
    }
  }
  @media (max-width: 429px) {
    .middle {
      --gap: 0px;
      --before: 2px;
      padding-right: 2px;
    }
    /* "1,237", not "1,237 photos". */
    .unit {
      display: none;
    }
  }
  /* The narrowest phones: the film key and Undo and Redo stay clear of the green tab. */
  @media (max-width: 359px) {
    .middle :global(.icon-btn) {
      min-width: 34px;
    }
    .film-at :global(.film) {
      gap: 4px;
      padding: 0 6px 0 5px;
    }
  }
</style>
