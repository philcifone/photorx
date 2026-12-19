<!-- The family top bar (~/.claude/patterns/top-bar.md; chosen by Phil,
     2026-11-30): "photoRx" in a dark tab hanging from the top-left corner,
     then a frosted bar in the cards' color with the folder, its count,
     rescan, the theme toggle and Settings, and at the right the name tab's
     mirror image in green: the main action. Edit, on the current photo;
     in edit mode, Export the edited photo (D-49, Phil, 2026-12-04; it was
     Export from 2026-12-01, which moved to the filter rows).

     On phones, inside a folder, the back arrow takes the name tab's place,
     so the folder's name gets the room; the tab shows on the folder list.
     Export becomes an icon, and the theme toggle leaves the bar (it is in
     Settings).

     The tab's shape and measuring are as in glitchRx's TopBar.svelte. -->
<script lang="ts">
  import { ChevronLeft, Download, Moon, PencilSparkles, RefreshCw, Settings, Sun } from '@lucide/svelte';
  import { hangingCurve, hangingPath } from '../lib/edgetab';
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
    tools = null,
  }: {
    /** The open folder's path, or '' on the folder list. */
    where: string;
    /** Photos showing in the open folder (hidden when 0). */
    count: number;
    /** All photos in the folder, when a filter shows fewer: "50 of 1,237". */
    total?: number | null;
    inFolder: boolean;
    /** Where the phone's back arrow goes: up one folder. */
    upHref: string;
    scanning: boolean;
    onrescan: () => void;
    onsettings: () => void;
    /** The green tab: Edit, or in edit mode Export (D-49). */
    action: { kind: 'edit' | 'export'; enabled: boolean; title: string; run: () => void };
    /** In edit mode: the back arrow leaves it, on every screen size. */
    onback?: (() => void) | null;
    /** In edit mode: its keys (compare, undo, redo), where Rescan is. */
    tools?: Snippet | null;
  } = $props();

  // The tabs are measured, because their depth changes in a home-screen app
  // (they reach up behind the status bar), and the curve is drawn to fit.
  // Measured on the green tab, which always shows: on phones inside a folder the
  // name tab is hidden and would measure 0.
  const DEPTH = 48; // px below the safe area: the bar's 44, and 4 more (the family's 44/48, as glitchRx, 2026-12-01; was 52/58)
  let tabH = $state(DEPTH);
  let endW = $state(140);
  // The curve leaves the green tab room for its icon on phones.
  const curve = $derived.by(() => {
    const { s, k } = hangingCurve(tabH, Math.min(52, endW - 24));
    return { s, path: hangingPath(tabH, s, k), box: `0 0 ${(s + 1).toFixed(2)} ${tabH}` };
  });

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
  class:in-folder={inFolder}
  style:--flare="{curve.s.toFixed(2)}px"
  style:--tab-h="{DEPTH}px"
>
  <a class="tab name" href="#/" title="All folders">
    <svg viewBox={curve.box} preserveAspectRatio="none" aria-hidden="true"
      ><path d={curve.path} /></svg
    >
    <h1>photoRx</h1>
  </a>

  <div class="middle">
    {#if onback}
      <button class="icon-btn back always" onclick={onback} aria-label="Back to the photos" title="Back to the photos (Escape)">
        <ChevronLeft size={22} strokeWidth={1.75} />
      </button>
    {:else if inFolder}
      <a class="icon-btn back" href={upHref} aria-label="Up one folder">
        <ChevronLeft size={22} strokeWidth={1.75} />
      </a>
    {/if}
    <span class="where" title={where}>
      <span class="full">{where}</span><span class="leaf">{leaf}</span>
    </span>
    {#if total !== null}
      <span class="count">{count.toLocaleString()} of {total.toLocaleString()}</span>
    {:else if count > 0}
      <span class="count">{count.toLocaleString()}<span class="unit">{' '}photos</span></span>
    {/if}
    {#if tools}
      {@render tools()}
    {:else}
    <button
      class="icon-btn"
      class:spinning={scanning}
      aria-label={scanning ? 'Scanning the library' : 'Rescan the library'}
      title={scanning ? 'Scanning...' : 'Rescan the library'}
      disabled={scanning}
      onclick={onrescan}
    >
      <RefreshCw size={20} strokeWidth={1.75} />
    </button>
    {/if}
    <button
      class="icon-btn theme"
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
    <button class="icon-btn" aria-label="Settings" title="Settings" onclick={onsettings}>
      <Settings size={20} strokeWidth={1.75} />
    </button>
  </div>

  <!-- The main action, in the name tab's mirror image, green. -->
  <button
    class="tab end"
    bind:clientWidth={endW}
    bind:clientHeight={tabH}
    disabled={!action.enabled}
    onclick={action.run}
    title={action.title}
    aria-label={action.kind === 'edit' ? 'Edit' : 'Export'}
  >
    <svg viewBox={curve.box} preserveAspectRatio="none" aria-hidden="true"
      ><path d={curve.path} /></svg
    >
    <span class="in">
      {#if action.kind === 'edit'}
        <PencilSparkles size={18} strokeWidth={2} /><span class="label">Edit</span>
      {:else}
        <Download size={18} strokeWidth={2} /><span class="label">Export</span>
      {/if}
    </span>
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
    backdrop-filter: saturate(180%) blur(20px);
  }
  @supports not (backdrop-filter: blur(1px)) {
    header::before {
      background: var(--card);
    }
  }

  /* ---- The name tab ---------------------------------------------- */

  .tab {
    position: relative;
    align-self: start;
    /* Up through the safe area (home-screen mode) and down past the bar. */
    margin-top: calc(-1 * var(--safe-top));
    height: calc(var(--tab-h) + var(--safe-top));
    padding-top: var(--safe-top);
    display: grid;
    align-items: center;
    filter: drop-shadow(0 2px 6px rgb(0 0 0 / 0.25));
  }
  /* The flat part, up to where the curve starts... */
  .tab::before {
    content: '';
    position: absolute;
    inset: 0 var(--flare) 0 0;
    background: var(--fill);
  }
  /* ...and the curve, its own fixed length. */
  .tab svg {
    position: absolute;
    top: 0;
    left: calc(100% - var(--flare) - 1px);
    width: calc(var(--flare) + 1px);
    height: 100%;
    fill: var(--fill);
  }

  /* The dark page color and a light grey, the same in both themes.
     Centered on the visible body: the screen edge to the curve's middle. */
  .name {
    --fill: #1d2021;
    grid-column: 1;
    padding-left: var(--safe-left);
    padding-right: calc(var(--flare) / 2);
    justify-items: center;
    color: #d5c4a1;
    text-decoration: none;
  }
  /* Level with the bar's words: in the bar's middle, not the tab's. */
  .name h1 {
    position: relative;
    margin: 0 0 calc(var(--tab-h) - var(--bar-h));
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

  /* ---- Export: the name tab's mirror image, in the accent ---------- */

  .end {
    --fill: var(--accent);
    grid-column: 3;
    grid-row: 1;
    padding: var(--safe-top) var(--safe-right) 0 calc(var(--flare) / 2);
    justify-items: center;
    /* Safari does not lay a button's contents out as a grid, so the label
       would sit at the start; centered text centers it there too (the
       label is inline-flex). */
    text-align: center;
    color: var(--accent-fg);
    font-weight: 600;
    /* Only the painted tab takes taps, not the empty corner above its
       curve. (Taps on the parts still reach the button's handler.) */
    pointer-events: none;
  }
  .end::before {
    inset: 0 0 0 var(--flare);
  }
  /* The tab's word in the heading face, as glitchRx's (its D-104;
     Phil, 2026-12-07). */
  .end .label {
    font-family: var(--font-head);
    font-weight: 400;
  }
  .end svg {
    left: 0;
    transform: scaleX(-1);
  }
  .end::before,
  .end svg path,
  .end .in {
    pointer-events: auto;
  }
  .end .in {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-bottom: calc(var(--tab-h) - var(--bar-h));
  }
  .end:disabled {
    --fill: color-mix(in srgb, var(--accent) 45%, var(--fg-dim));
    cursor: default;
  }
  .end:disabled .in {
    opacity: 0.6;
  }
  .end:focus-visible {
    outline: none;
  }
  .end:focus-visible .in {
    outline: 2px solid var(--accent-fg);
    outline-offset: 4px;
    border-radius: 6px;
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
  .back,
  .leaf {
    display: none;
  }
  /* Edit mode's way back shows on every screen. */
  .back.always {
    display: inline-grid;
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

  /* Phones: Export becomes a narrower tab around its icon, and the theme
     toggle leaves the bar for Settings (Phil, 2026-12-01). */
  @media (max-width: 599px) {
    header {
      --name-w: 122px;
      --end-w: 68px;
    }
    .label,
    .theme {
      display: none;
    }
  }
  @media (max-width: 429px) {
    header {
      --name-w: 114px;
      --end-w: 64px;
    }
    .name h1 {
      font-size: 1.08rem;
    }
    .middle {
      gap: 4px;
    }
    /* "1,237", not "1,237 photos": the folder's name needs the room. */
    .unit {
      display: none;
    }
  }
  @media (max-width: 359px) {
    header {
      --name-w: 98px;
    }
    .name h1 {
      font-size: 0.98rem;
    }
  }
  /* In a folder on a phone (the one-column layout, App.svelte): the back
     arrow instead of the name tab, and the bar runs edge to edge. */
  @media (max-width: 720px) {
    .in-folder {
      grid-template-columns: minmax(0, 1fr) calc(var(--end-w) + var(--safe-right));
    }
    .in-folder::before {
      inset: 0 calc(var(--safe-right) + max(0px, var(--end-w) - var(--flare) - 6px)) 0 0;
    }
    .in-folder .end {
      grid-column: 2;
    }
    .in-folder .name {
      display: none;
    }
    .in-folder .middle {
      grid-column: 1;
      padding-left: calc(2px + var(--safe-left));
    }
    .in-folder .back {
      display: inline-grid;
    }
    .full {
      display: none;
    }
    .leaf {
      display: inline;
    }
  }
</style>
