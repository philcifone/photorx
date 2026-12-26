<!-- RX-UI: a row of a folder list, a near copy of glitchRx's. -->
<!-- One row of a folder list, the same in the tree (FolderTree), the open
     folder's subfolders (Subfolders) and the folder picker (DirList): an
     icon, the name, how many photos, a chevron. The list around the rows is
     a `.listcard` (depth-photorx.css), which draws the card and the grooves.

     The chevron says what a tap does. `go`: the whole row leads into the
     folder, its chevron at the right. Else the row is one of the tree's, its
     chevron at the left, and with `ontoggle` it has two parts: the name leads
     to the folder, and everything beside it, chevron, count and blank, opens
     the folder in place. A row with nothing to open is all name.

     With `onexclude`, a folder can be left out of the library (D-38): the eye
     that shows on hover, a right click, or press and hold on a phone. -->
<script lang="ts">
  import { ChevronRight, EyeOff, Folder } from '@lucide/svelte';
  import type { Component } from 'svelte';

  let {
    name,
    icon: Icon = Folder,
    count = null,
    depth = 0,
    selected = false,
    go = false,
    expanded = false,
    title,
    label,
    onopen,
    ontoggle = null,
    toggleLabel,
    wrap = false,
    onexclude = null,
  }: {
    name: string;
    icon?: Component<any>;
    /** Photos in it and below it; null shows none. */
    count?: number | null;
    /** How many levels in, in the tree. */
    depth?: number;
    /** What the grid is showing. */
    selected?: boolean;
    go?: boolean;
    expanded?: boolean;
    title?: string;
    /** Read out instead of the name and count. */
    label?: string;
    onopen: () => void;
    ontoggle?: (() => void) | null;
    /** What the chevron does, read out, where the name does not say. */
    toggleLabel?: string;
    /** A name too long takes a second line, rather than being cut. */
    wrap?: boolean;
    onexclude?: (() => void) | null;
  } = $props();

  // Press and hold, for touch (iOS raises no context menu for it).
  const HOLD_MS = 500;
  const SLOP = 10; // px a finger may wander and still be holding
  let hold: { timer: ReturnType<typeof setTimeout>; x: number; y: number } | null = null;
  // A hold that fired: the click that follows the finger lifting is not a
  // selection.
  let held = false;

  function holdStart(e: PointerEvent) {
    // Any new press starts fresh (a hold whose click never came, because
    // the dialog took the finger, must not swallow the next tap).
    held = false;
    holdEnd();
    if (e.pointerType !== 'touch' || !onexclude) return;
    hold = {
      x: e.clientX,
      y: e.clientY,
      timer: setTimeout(() => {
        hold = null;
        held = true;
        onexclude?.();
      }, HOLD_MS),
    };
  }
  function holdMove(e: PointerEvent) {
    if (hold && Math.hypot(e.clientX - hold.x, e.clientY - hold.y) > SLOP) holdEnd();
  }
  function holdEnd() {
    if (hold) clearTimeout(hold.timer);
    hold = null;
  }
  function open() {
    if (held) {
      held = false;
      return;
    }
    onopen();
  }
  function toggle() {
    if (held) held = false;
    else ontoggle?.();
  }
  /** Right click, and Android's long press (which raises a context menu
   *  as well as the hold above; the dialog opens once): the same question. */
  function menu(e: MouseEvent) {
    if (!onexclude) return;
    e.preventDefault();
    onexclude();
  }
</script>

{#snippet total()}{#if count !== null}<span class="count">{count.toLocaleString()}</span>{/if}{/snippet}

<div class={['row', { selected, tree: !go, parent: ontoggle }]} style:--depth={depth}>
  {#if ontoggle}
    <button
      class="toggle"
      class:expanded
      aria-label={toggleLabel ?? (expanded ? `Close ${name}` : `Open ${name} here`)}
      aria-expanded={expanded}
      onclick={() => ontoggle?.()}
    >
      <ChevronRight size={18} strokeWidth={1.75} />
    </button>
  {/if}
  <button
    class="open"
    {title}
    aria-label={label ?? (ontoggle && count !== null ? `${name} ${count.toLocaleString()}` : undefined)}
    aria-current={selected ? 'page' : undefined}
    onclick={open}
    onpointerdown={holdStart}
    onpointermove={holdMove}
    onpointerup={holdEnd}
    onpointercancel={holdEnd}
    oncontextmenu={menu}
  >
    <span class="icon"><Icon size={20} strokeWidth={1.75} /></span>
    <span class="name" class:wrap>{name}</span>
    {#if !ontoggle}{@render total()}{/if}
    {#if go}<span class="end"><ChevronRight size={18} strokeWidth={1.75} /></span>{/if}
  </button>
  {#if ontoggle}
    <!-- More room for the chevron's tap: the keyboard and a screen reader
         have the chevron itself. -->
    <button
      class="blank"
      tabindex="-1"
      aria-hidden="true"
      onclick={toggle}
      onpointerdown={holdStart}
      onpointermove={holdMove}
      onpointerup={holdEnd}
      onpointercancel={holdEnd}
      oncontextmenu={menu}
    >
      {@render total()}
    </button>
  {/if}
  {#if onexclude}
    <button
      class="exclude"
      title="Exclude from the library"
      aria-label={`Exclude ${name} from the library`}
      onclick={() => onexclude?.()}
    >
      <EyeOff size={16} strokeWidth={1.75} />
    </button>
  {/if}
</div>

<style>
  .row {
    --end-w: 40px; /* the chevron's room */
    --edge: 16px;
    --step: 16px; /* a level in */
    display: flex;
    align-items: stretch;
    min-height: var(--touch);
    /* The groove between this row and the one above (.listcard). */
    box-shadow: var(--groove);
  }
  /* What the grid shows: the row sits pressed into the card, darker and with no
     color of its own, and its folder is lit in it, as a key's icon is
     (.raised.glow in depth.css), and filled, to be found at a glance. */
  .row.selected {
    background: color-mix(in srgb, var(--track) calc(var(--track-ink) * 2), var(--plate));
    box-shadow: var(--pressed-in);
  }
  .row.selected .icon {
    filter: drop-shadow(0 0 3px var(--accent)) drop-shadow(0 0 7px color-mix(in srgb, var(--accent) 60%, transparent));
  }
  .row.selected .icon :global(svg) {
    fill: color-mix(in srgb, var(--accent) 45%, transparent);
  }
  /* Scrolled to, it is not hard against the list's edge. */
  .open {
    scroll-margin: 14px;
  }
  /* Pressed: into the card, as long as the finger is down. */
  .row:has(.open:active) {
    background: color-mix(in srgb, var(--track) var(--track-ink), var(--plate));
    box-shadow: var(--pressed-in);
  }

  button {
    color: inherit;
    border-radius: 0;
    background: none;
    font-weight: 400;
  }
  .open {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 0 0 calc(var(--edge) + var(--depth) * var(--step));
    text-align: left;
    color: var(--fg);
    /* Press and hold must not raise iOS's own callout or select the text. */
    -webkit-touch-callout: none;
    user-select: none;
    -webkit-user-select: none;
  }
  /* In the tree the chevron's room is at the left, whether there is one or
     not, so the icons line up. */
  .tree .open {
    padding: 0 var(--edge) 0 calc(var(--end-w) + var(--depth) * var(--step));
  }
  .tree.parent .open {
    flex: 0 1 auto;
    padding: 0 12px 0 0;
  }
  .toggle {
    flex: none;
    width: calc(var(--end-w) + var(--depth) * var(--step));
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 11px 0 0;
    color: var(--fg-dim);
  }
  .blank {
    flex: 1 0 auto;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 var(--edge) 0 0;
    -webkit-touch-callout: none;
    user-select: none;
    -webkit-user-select: none;
  }
  .icon {
    flex: none;
    display: grid;
    color: var(--accent);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name.wrap {
    white-space: normal;
    line-height: 1.25;
    text-wrap: balance;
  }
  .count {
    flex: none;
    color: var(--fg-dim);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  .end {
    flex: none;
    width: var(--end-w);
    display: grid;
    place-items: center;
    color: var(--fg-dim);
  }
  /* The gap before the count's chevron is the slot's own. */
  .open > .end {
    margin-left: -12px;
  }
  .toggle :global(svg) {
    transition: transform 0.15s ease-out;
  }
  .toggle.expanded :global(svg) {
    transform: rotate(90deg);
  }

  /* Shown on hover (and keyboard focus) only; touch uses press and hold. */
  .exclude {
    flex: none;
    width: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
    color: var(--fg-dim);
  }
  .exclude:focus-visible {
    width: 32px;
  }
  .open:focus-visible,
  .toggle:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -3px;
    border-radius: 8px;
  }

  /* With a mouse: closer rows, the tree being a narrow column. */
  @media (hover: hover) and (pointer: fine) {
    .row {
      --end-w: 32px;
      --edge: 12px;
      --step: 14px;
      min-height: 40px;
    }
    .open {
      gap: 10px;
    }
    .toggle {
      padding-right: 7px;
    }
    .open > .end {
      margin-left: -10px;
    }
    .row:not(.selected):not(:has(.open:active)):hover {
      background: var(--fill);
    }
    .row:hover .exclude {
      width: 32px;
    }
    .row:hover :is(.blank, .tree .open):has(+ .exclude) {
      padding-right: 0;
    }
    /* What each part does shows under the mouse: the name leads somewhere. */
    .parent .open:hover .name {
      text-decoration: underline;
      text-decoration-color: var(--fg-dim);
      text-underline-offset: 3px;
    }
    .row:has(.blank:hover) .toggle {
      color: var(--fg);
    }
    .exclude:hover,
    .toggle:hover {
      color: var(--fg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .toggle :global(svg) {
      transition: none;
    }
  }
</style>
