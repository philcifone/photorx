<!-- The phone's name tab, which is also a drawer's handle: the dark tab at
     the top left says photoRx on every page, goes to the folder list, and
     pulls a short menu down out of the top edge, as Artaraxia's phone menu
     does. It follows the finger, and let go it opens or closes the way it was
     going; a tap does the same. Only the arrow at its end takes those: the
     name is the way home. -->
<script lang="ts">
  import { BookImage, ChevronDown, ChevronRight, Folders, Moon, Settings, Sun } from '@lucide/svelte';
  import { Tween, prefersReducedMotion } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';
  import HangingTab from './HangingTab.svelte';
  import LibraryMenu from './LibraryMenu.svelte';
  import { libraries } from '../lib/libraries.svelte';
  import { hangingCurve } from '../lib/edgetab';
  import { setTheme, theme } from '../lib/theme.svelte';

  let {
    away,
    onsettings,
    version = '',
    depth,
    safe,
    width = $bindable(0),
  }: {
    /** Somewhere else than the folder list, which the menu then offers. */
    away: boolean;
    onsettings: () => void;
    version?: string;
    /** Its depth below the status bar, and the status bar's height. */
    depth: number;
    safe: number;
    /** Out: how wide it is. */
    width?: number;
  } = $props();

  const CHEVRON = 20;
  const CURVE = 26; // half the curve's run, which the words stay clear of
  let words = $state(0);
  $effect(() => {
    width = Math.max(114, words + CHEVRON + CURVE + 30);
  });

  // How far it is pulled: 0 shut, 1 open. The part of the tab behind the
  // status bar goes as the drawer, which has that room itself, comes.
  const pulled = new Tween(0, { duration: 240, easing: cubicOut });
  let open = $state(false);
  let drawer = $state(0);
  const h = $derived(depth + safe * (1 - Math.min(1, pulled.current)));
  const curve = $derived(hangingCurve(h, Math.min(52, width - 24)));

  /** The libraries, in a menu to the right of theirs in this one. */
  let choosing = $state(false);

  function settle(to: boolean) {
    if (to && !open) libraries.load();
    if (!to) choosing = false;
    open = to;
    void pulled.set(to ? 1 : 0, prefersReducedMotion.current ? { duration: 0 } : undefined);
  }

  /** Pixels of drag from shut to open. */
  const run = $derived(Math.max(1, drawer - safe));
  let drag: { y: number; from: number; moved: boolean } | null = null;
  function down(e: PointerEvent) {
    if (e.button !== 0 || !(e.target as Element).closest('.handle')) return;
    drag = { y: e.clientY, from: pulled.current, moved: false };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    const d = e.clientY - drag.y;
    if (Math.abs(d) > 6) drag.moved = true;
    if (!drag.moved) return;
    const p = Math.max(0, drag.from + d / run);
    // Past its end it gives a little, as iOS's do.
    void pulled.set(p > 1 ? 1 + (p - 1) * 0.12 : p, { duration: 0 });
  }
  function up(e: PointerEvent) {
    const was = drag;
    drag = null;
    if (!was) return;
    if (!was.moved) return settle(e.type === 'pointerup' ? !open : open);
    settle(was.from > 0.5 ? pulled.current > 0.75 : pulled.current > 0.25);
  }

  function keys(e: KeyboardEvent) {
    if (!open || e.key !== 'Escape') return;
    e.stopPropagation(); // not also what is under it
    settle(false);
  }
  const dark = $derived(theme.current === 'dark');
</script>

<svelte:window onkeydowncapture={keys} />

{#if open}<button class="behind" tabindex="-1" aria-label="Close the menu" onclick={() => settle(false)}></button>{/if}
<div class={["pull", { out: pulled.current > 0 }]} style:translate="0 {pulled.current * drawer}px" style:--safe="{safe}px">
  <nav class={['drawer', { shut: pulled.current <= 0 }]} bind:clientHeight={drawer} inert={!open} aria-label="Menu" style:min-width="{Math.max(220, width + 14)}px">
    {#if away}
      <a class="line" href="#/" onclick={() => settle(false)}><Folders size={19} strokeWidth={1.75} /><span>All folders</span></a>
    {/if}
    {#if libraries.several}
      <div class="beside">
        <button class="line" class:on={choosing} aria-expanded={choosing} onclick={() => (choosing = !choosing)}>
          <BookImage size={19} strokeWidth={1.75} /><span>Libraries</span><ChevronRight size={16} strokeWidth={1.75} />
        </button>
        {#if choosing}<div class="fly"><LibraryMenu onpick={() => settle(false)} /></div>{/if}
      </div>
    {/if}
    <button class="line" onclick={() => setTheme(dark ? 'light' : 'dark')}>
      {#if dark}<Sun size={19} strokeWidth={1.75} />{:else}<Moon size={19} strokeWidth={1.75} />{/if}
      <span>{dark ? 'Light theme' : 'Dark theme'}</span>
    </button>
    <button
      class="line"
      onclick={() => {
        settle(false);
        onsettings();
      }}
    >
      <Settings size={19} strokeWidth={1.75} /><span>Settings</span><ChevronRight size={16} strokeWidth={1.75} />
    </button>
    {#if version}<p class="version">photoRx {version}</p>{/if}
  </nav>
  <!-- The drag is the finger's way to do what the button inside does. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="tab name"
    style:width="{width}px"
    style:height="{h}px"
    style:--flare="{curve.s.toFixed(2)}px"
    style:--cap-pad="{h - depth}px {CURVE}px 4px 14px"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
  >
    <HangingTab id="tab-pull" w={width} {h} visible={depth}>
      <a class="home" href="#/" title="All folders" bind:clientWidth={words} onclick={() => settle(false)}><h1>photoRx</h1></a>
      <button class="handle" aria-expanded={open} aria-label="Menu" onclick={(e) => e.detail === 0 && settle(!open)}>
        <span class={['chevron', { up: open }]}><ChevronDown size={16} strokeWidth={2} /></span>
      </button>
    </HangingTab>
  </div>
</div>

<style>
  .pull {
    --menu: #1d2021;
    position: absolute;
    z-index: 2;
    top: 0;
    left: 0;
  }

  .behind {
    position: fixed;
    inset: 0;
    z-index: 1;
    background: rgb(0 0 0 / 0.28);
  }

  .name {
    position: relative;
    --tab-face: #1d2021;
    color: #d5c4a1;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
  }

  .name :global(.words) {
    min-width: 0;
    max-width: 100%;
    gap: 0;
  }

  .home {
    display: flex;
    align-items: center;
    height: var(--bar-h);
    color: inherit;
    text-decoration: none;
  }
  h1 {
    font-size: 1.08rem;
    white-space: nowrap;
  }
  /* The arrow is small, and what takes the finger is not: from just over
     the name's end to the tab's own (26px: CURVE). */
  .handle {
    flex: none;
    display: flex;
    align-items: center;
    height: var(--bar-h);
    margin: 0 -26px 0 -8px;
    padding: 0 26px 0 12px;
  }

  .chevron {
    flex: none;
    display: inline-flex;
    opacity: 0.7;
    transition: rotate 0.24s;
  }
  .chevron.up {
    rotate: 180deg;
  }

  /* The tab's color in both themes: the tab hangs from its foot. */
  .drawer {
    position: absolute;
    bottom: 100%;
    left: 0;
    padding: calc(var(--safe) + 8px) 0 2px env(safe-area-inset-left);
    background: var(--menu);
    color: #d5c4a1;
    border-bottom-right-radius: 14px;
    /* Its shadow falls to the right only: below hangs the tab. */
    box-shadow:
      inset -1px -1px 0 rgb(255 255 255 / 0.08),
      5px 0 10px -3px rgb(0 0 0 / 0.5);
  }
  /* Shut, it is just off the screen, where its shadow would still reach in. */
  .drawer.shut {
    box-shadow: none;
  }
  /* More of it above, for a pull past its end. */
  .drawer::before {
    content: '';
    position: absolute;
    inset: auto 0 100%;
    height: 60px;
    background: inherit;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 46px;
    padding: 0 14px 0 16px;
    color: inherit;
    text-align: left;
    text-decoration: none;
    white-space: nowrap;
  }
  .line span {
    flex: 1;
  }
  .line :global(svg:first-child) {
    color: #b8bb26;
  }
  /* Where there is no room beside the drawer it lies over its edge, as such
     menus always have. */
  .beside {
    position: relative;
  }
  .fly {
    --tick: #b8bb26;
    --w: 170px; /* beside the drawer on a phone of 390 */
    position: absolute;
    z-index: 3; /* over the tab, which comes after it */
    top: -4px;
    left: min(100% - 6px, 100vw - var(--w) - 8px);
    width: var(--w);
    max-height: 60dvh;
    overflow-y: auto;
    border-radius: var(--radius-lg);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.5);
    /* Dark in both themes, as the drawer: the dark theme's rim and grooves. */
    --rims: inset 1px 1px 0 rgb(255 255 255 / 0.12), inset -1px -1px 0 rgb(0 0 0 / 0.27);
    --track: rgb(0 0 0);
    --track-ink: 16%;
    --outline: 0.09;
    --groove-shade: 0.34;
    --groove-light: 0.055;
  }
  .line.on,
  .line:active {
    background: rgb(255 255 255 / 0.07);
  }

  .version {
    margin: 4px 16px 8px;
    font-size: 0.78rem;
    color: #928374;
  }

  @media (prefers-reduced-motion: reduce) {
    .chevron {
      transition: none;
    }
  }
</style>
