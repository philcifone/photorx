<!-- RX-UI: a row of a folder list, a near copy of glitchRx's. -->
<!-- One row of a folder list, the same in the tree (FolderTree), the open
     folder's subfolders (Subfolders) and the folder picker (DirList): an
     icon, the name, how many photos, a chevron. The list around the rows is
     a `.listcard` (depth-photorx.css), which draws the card and the grooves.

     The chevron says what a tap does. `go`: the row leads into the folder,
     and the chevron is part of it. `ontoggle`: the chevron is its own button
     and opens the folder in place, turning down.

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
  /** Right click, and Android's long press (which raises a context menu
   *  as well as the hold above; the dialog opens once): the same question. */
  function menu(e: MouseEvent) {
    if (!onexclude) return;
    e.preventDefault();
    onexclude();
  }
</script>

<div class="row" class:selected style:--depth={depth}>
  <button
    class="open"
    {title}
    aria-label={label}
    aria-current={selected ? 'page' : undefined}
    onclick={open}
    onpointerdown={holdStart}
    onpointermove={holdMove}
    onpointerup={holdEnd}
    onpointercancel={holdEnd}
    oncontextmenu={menu}
  >
    <span class="icon"><Icon size={20} strokeWidth={1.75} /></span>
    <span class="name">{name}</span>
    {#if count !== null}<span class="count">{count.toLocaleString()}</span>{/if}
    {#if go}<span class="end"><ChevronRight size={18} strokeWidth={1.75} /></span>{/if}
  </button>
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
  {#if ontoggle}
    <button
      class="end toggle"
      class:expanded
      aria-label={expanded ? `Close ${name}` : `Open ${name} here`}
      aria-expanded={expanded}
      onclick={() => ontoggle?.()}
    >
      <ChevronRight size={18} strokeWidth={1.75} />
    </button>
  {:else if !go}
    <!-- Nothing to open: the counts still line up. -->
    <span class="end"></span>
  {/if}
</div>

<style>
  .row {
    --end-w: 40px;
    display: flex;
    align-items: stretch;
    min-height: var(--touch);
    /* The groove between this row and the one above (.listcard). */
    box-shadow: var(--groove);
  }
  /* What the grid shows: the row sits pressed into the card, tinted. */
  .row.selected {
    background: color-mix(in srgb, var(--accent) 16%, var(--plate));
    box-shadow: var(--pressed-in);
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
    padding: 0 0 0 calc(16px + var(--depth) * 16px);
    text-align: left;
    color: var(--fg);
    /* Press and hold must not raise iOS's own callout or select the text. */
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
      min-height: 40px;
    }
    .open {
      gap: 10px;
      padding-left: calc(12px + var(--depth) * 14px);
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
