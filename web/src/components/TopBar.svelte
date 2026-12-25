<!-- RX-UI: the bar and its tabs, copied in all three apps. -->
<!-- The family top bar (~/.claude/patterns/top-bar.md; chosen by Phil,
     2026-11-30): "photoRx" in a dark tab hanging from the top-left corner,
     then a frosted bar in the cards' color with the folder, its count,
     rescan, the theme toggle and Settings, and at the right the name tab's
     mirror image in green: the main action. Edit, on the current photo;
     in edit mode, Export the edited photo (D-49, Phil, 2026-12-04; it was
     Export from 2026-12-01, which moved to the filter rows). While a mask
     is worked on it is Done, a check, as glitchRx's: a stray tap up there
     ends the mask rather than opening Export.

     On phones the name tab says where you are: photoRx on the folder list,
     else the folder's name, with the way back on it. It pulls down a menu
     with the theme, Settings and all folders, which leave the bar
     (PullTab.svelte). Export becomes an icon.

     The tabs are drawn by HangingTab.svelte; measuring them is as in
     glitchRx's TopBar.svelte. -->
<script lang="ts">
  import { Check, ChevronLeft, Download, Moon, PencilSparkles, RefreshCw, Settings, Sun } from '@lucide/svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import HangingTab from './HangingTab.svelte';
  import PullTab from './PullTab.svelte';
  import { hangingCurve, lineEnd } from '../lib/edgetab';
  import { setTheme, theme } from '../lib/theme.svelte';
  import type { Snippet } from 'svelte';

  let {
    where,
    count,
    total = null,
    inFolder,
    upHref,
    scanning,
    onrescan,
    onsettings,
    action,
    onback = null,
    version = '',
    tools = null,
    tabEdge = $bindable(0),
  }: {
    /** The open folder's path, or '' on the folder list. */
    where: string;
    /** Photos showing in the open folder (hidden when 0, and on a phone in
     *  edit mode, where the row under the photo says how many). */
    count: number;
    /** All photos in the folder, when a filter shows fewer: "50 of 1,237". */
    total?: number | null;
    inFolder: boolean;
    /** Where the phone's back arrow goes: up one folder. */
    upHref: string;
    scanning: boolean;
    onrescan: () => void;
    onsettings: () => void;
    /** The green tab: Edit, or in edit mode Export (D-49), or Done. */
    action: { kind: 'edit' | 'export' | 'done'; enabled: boolean; title: string; run: () => void };
    /** In edit mode: the back arrow leaves it, on every screen size. */
    onback?: (() => void) | null;
    /** The server's, at the foot of the phone's menu. */
    version?: string;
    /** In edit mode: its keys (EditKeys), where Rescan is. */
    tools?: Snippet | null;
    /** Out: where the position line stops, px from the right (lineEnd). */
    tabEdge?: number;
  } = $props();

  // The tabs are measured, because their depth changes in a home-screen app
  // (they reach up behind the status bar), and the curve is drawn to fit.
  // Measured on the green tab, which always shows: on phones inside a folder the
  // name tab is hidden and would measure 0.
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
  let barW = $state(390);
  let keysW = $state(90);
  let pullW = $state(114);

  // On phones, the folder's own name rather than a path cut off midway.
  const leaf = $derived(where.slice(where.lastIndexOf('/') + 1));

  // The toggle shows the theme it switches to: a moon in light mode, a sun
  // in dark. It is a shortcut; Settings also offers System.
  const dark = $derived(theme.current === 'dark');
  function toggleTheme() {
    setTheme(dark ? 'light' : 'dark');
  }
</script>

<header
  class={{ 'over-photo': tools !== null }}
  bind:clientWidth={barW}
  style:--name-w={phone.current ? `${pullW}px` : null}
  style:--flare="{curve.s.toFixed(2)}px"
  style:--tab-h="{DEPTH}px"
>
  {#if phone.current}
    <PullTab
      name={inFolder ? leaf : ''}
      {upHref}
      {onback}
      {onsettings}
      {version}
      most={barW - endW - keysW - 8}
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
    {#if onback && !phone.current}
      <button class="icon-btn flat back" onclick={onback} aria-label="Back to the photos" title="Back to the photos (Escape)">
        <ChevronLeft size={22} strokeWidth={1.75} />
      </button>
    {/if}
    <span class="where" title={where}>{phone.current ? '' : where}</span>
    <div class="keys" bind:clientWidth={keysW}>
      {#if tools && phone.current}
        <!-- Editing on a phone: the row under the photo says how many. -->
      {:else if total !== null}
        <span class="count">{count.toLocaleString()} of {total.toLocaleString()}</span>
      {:else if count > 0}
        <span class="count">{count.toLocaleString()}<span class="unit">{' '}photos</span></span>
      {/if}
      {#if tools}
        {@render tools()}
      {:else}
        <button
          class="icon-btn flat"
          class:spinning={scanning}
          aria-label={scanning ? 'Scanning the library' : 'Rescan the library'}
          title={scanning ? 'Scanning...' : 'Rescan the library'}
          disabled={scanning}
          onclick={onrescan}
        >
          <RefreshCw size={20} strokeWidth={1.75} />
        </button>
      {/if}
      {#if !phone.current}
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
  <button
    class="tab end"
    bind:clientWidth={endW}
    bind:clientHeight={tabH}
    disabled={!action.enabled}
    onclick={action.run}
    title={action.title}
    aria-label={{ edit: 'Edit', export: 'Export', done: 'Done' }[action.kind]}
  >
    <HangingTab id="tab-end" w={endW} h={tabH} visible={DEPTH} flip>
      {#if action.kind === 'edit'}
        <PencilSparkles size={18} strokeWidth={2} /><span class="label">Edit</span>
      {:else if action.kind === 'done'}
        <Check size={20} strokeWidth={2} /><span class="label">Done</span>
      {:else}
        <Download size={18} strokeWidth={2} /><span class="label">Export</span>
      {/if}
    </HangingTab>
  </button>
</header>

<style>
  header {
    /* The name tab is sized for its word; --bar-h comes from app.css. */
    --name-w: 140px;
    --end-w: 140px;
    --safe-top: env(safe-area-inset-top);
    --safe-left: env(safe-area-inset-left);
    --safe-right: env(safe-area-inset-right);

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
      calc(var(--name-w) + var(--safe-left))
      minmax(0, 1fr)
      calc(var(--end-w) + var(--safe-right));
    grid-template-rows: var(--bar-h);
    align-items: center;
    padding-top: var(--safe-top);
    color: var(--fg);
  }

  /* The bar: the cards' color, frosted, on a layer behind the contents. It
     runs from under one tab's flat part to under the other's, so none
     shows around the curves. */
  header::before {
    content: '';
    position: absolute;
    inset: 0 calc(var(--safe-right) + max(0px, var(--end-w) - var(--flare) - 6px)) 0
      calc(var(--safe-left) + max(0px, var(--name-w) - var(--flare) - 6px));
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

  .tab {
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
    --cap-pad: var(--safe-top) calc(var(--flare) / 2) var(--foot) var(--safe-left);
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

  /* The main action: the name tab's mirror image, in the accent. */
  .end {
    --tab-face: var(--accent);
    --cap-pad: var(--safe-top) var(--safe-right) var(--foot) calc(var(--flare) / 2);
    grid-column: 3;
    grid-row: 1;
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
    color: color-mix(in srgb, var(--accent-fg) 60%, transparent);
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

  /* In edit mode the bar is at a photo, and nothing falls on it: the editor
     draws the bar's shadow under the photo, and a tab's ends with its side,
     4px under its face. On a phone the photo starts at the face's foot, so the
     side ends there too: dark and see-through, it reads as a shadow. The menu
     pulled down does cast one. On a wide screen the green tab is over the
     steps' panel, and keeps its. */
  .over-photo::before {
    box-shadow: none;
  }
  .over-photo :global(:is(.name.tab, .pull:not(.out) .tab) .side) {
    clip-path: inset(-40px -40px -4px);
  }
  @media (max-width: 760px) {
    .over-photo .end :global(.side),
    .over-photo :global(.pull:not(.out) .tab .side) {
      clip-path: inset(-40px -40px 0);
    }
  }

  /* ---- The bar's contents ---------------------------------------- */

  .middle {
    grid-column: 2;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 4px 0 8px;
  }
  .where {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--fg-dim);
  }
  .count {
    flex: none;
    color: var(--fg-dim);
    font-size: 0.85rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .keys {
    flex: none;
    display: flex;
    align-items: center;
    gap: inherit;
  }
  .spinning :global(svg) {
    animation: spin 1s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* ---- Phones ------------------------------------------------------ */

  /* Phones: Export becomes a narrower tab around its icon. */
  @media (max-width: 599px) {
    header {
      --end-w: 68px;
    }
    .label {
      display: none;
    }
  }
  @media (max-width: 429px) {
    header {
      --end-w: 64px;
    }
    .middle {
      gap: 0;
      padding: 0 2px;
    }
    /* "1,237", not "1,237 photos": the folder's name needs the room. */
    .unit {
      display: none;
    }
  }
</style>
