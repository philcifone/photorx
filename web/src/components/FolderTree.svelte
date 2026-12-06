<!-- The library's folders as they are on disk, with photo counts. A row
     selects its folder; the chevron opens or closes it. A folder's
     subfolders are fetched when it is first opened (`ontoggle`), so a
     library of 100,000 folders costs no more than one of ten.

     Excluding a folder (D-38) is asked for from its row: the eye key that
     shows on hover, a right click, or press and hold on a phone.

     All photos heads the list (0.11.0): the whole library in one grid,
     "All photos below" the root (D-39), where a search covers
     everything. -->
<script lang="ts">
  import { ChevronRight, EyeOff, Images } from '@lucide/svelte';
  import type { Folder } from '../lib/api';
  import { nameOf } from '../lib/tree';

  let {
    root,
    levels,
    open,
    libraryName,
    selected,
    onselect,
    ontoggle,
    onexclude,
    allOpen = false,
    onall,
  }: {
    root: Folder;
    /** Subfolders of each folder fetched so far, in order. */
    levels: Map<number, Folder[]>;
    /** Open folders by id. */
    open: Set<number>;
    libraryName: string;
    selected: number | null;
    onselect: (id: number) => void;
    ontoggle: (id: number) => void;
    onexclude: (folder: Folder) => void;
    /** All photos is what the grid shows. */
    allOpen?: boolean;
    /** Open All photos. */
    onall: () => void;
  } = $props();

  // Press and hold, for touch (iOS raises no context menu for it).
  const HOLD_MS = 500;
  const SLOP = 10; // px a finger may wander and still be holding
  let hold: { timer: ReturnType<typeof setTimeout>; x: number; y: number } | null = null;
  // A hold that fired: the click that follows the finger lifting is not a
  // selection.
  let held = false;

  function holdStart(e: PointerEvent, folder: Folder) {
    // Any new press starts fresh (a hold whose click never came, because
    // the dialog took the finger, must not swallow the next tap).
    held = false;
    holdEnd();
    if (e.pointerType !== 'touch' || folder.path === '') return;
    hold = {
      x: e.clientX,
      y: e.clientY,
      timer: setTimeout(() => {
        hold = null;
        held = true;
        onexclude(folder);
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
  function select(id: number) {
    if (held) {
      held = false;
      return;
    }
    onselect(id);
  }
  /** Right click, and Android's long press (which raises a context menu
   *  as well as the hold above; the dialog opens once): the same question. */
  function menu(e: MouseEvent, folder: Folder) {
    if (folder.path === '') return;
    e.preventDefault();
    onexclude(folder);
  }
</script>

{#snippet row(folder: Folder, depth: number)}
  {@const id = folder.id}
  {@const isOpen = open.has(id)}
  {@const children = levels.get(id) ?? []}
  <li>
    <div class="row" class:selected={selected === id && !(depth === 0 && allOpen)} style:--depth={depth}>
      {#if folder.subfolders > 0}
        <button
          class="chev"
          class:open={isOpen}
          aria-label={isOpen ? 'Close folder' : 'Open folder'}
          aria-expanded={isOpen}
          onclick={() => ontoggle(id)}
        >
          <ChevronRight size={16} strokeWidth={1.75} />
        </button>
      {:else}
        <span class="chev"></span>
      {/if}
      <button
        class="name"
        onclick={() => select(id)}
        onpointerdown={(e) => holdStart(e, folder)}
        onpointermove={holdMove}
        onpointerup={holdEnd}
        onpointercancel={holdEnd}
        oncontextmenu={(e) => menu(e, folder)}
      >
        <span class="label">{depth === 0 ? libraryName : nameOf(folder.path)}</span>
        <span class="count">{folder.total.toLocaleString()}</span>
      </button>
      {#if depth > 0}
        <button
          class="exclude"
          title="Exclude from the library"
          aria-label={`Exclude ${nameOf(folder.path)} from the library`}
          onclick={() => onexclude(folder)}
        >
          <EyeOff size={16} strokeWidth={1.75} />
        </button>
      {/if}
    </div>
    {#if isOpen && children.length}
      <ul>
        {#each children as child (child.id)}
          {@render row(child, depth + 1)}
        {/each}
      </ul>
    {/if}
  </li>
{/snippet}

<nav aria-label="Folders">
  <ul>
    <li>
      <div class="row all" class:selected={allOpen} style:--depth={0}>
        <span class="chev"><Images size={17} strokeWidth={1.75} /></span>
        <button class="name" onclick={onall} aria-current={allOpen ? 'page' : undefined}>
          <span class="label">All photos</span>
          <span class="count">{root.total.toLocaleString()}</span>
        </button>
      </div>
    </li>
    {@render row(root, 0)}
  </ul>
</nav>

<style>
  nav {
    padding: 8px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    display: flex;
    align-items: center;
    padding-left: calc(var(--depth) * 14px);
    border-radius: var(--radius);
    min-height: 40px;
  }
  .row.selected {
    background: var(--accent-soft);
  }
  /* All photos: set off from the tree below it by a hairline. */
  .row.all {
    margin-bottom: 4px;
    box-shadow: 0 4px 0 -3px var(--line);
  }
  .chev {
    flex: none;
    width: 28px;
    height: 40px;
    display: grid;
    place-items: center;
    color: var(--fg-dim);
  }
  .chev :global(svg) {
    transition: transform 0.15s ease-out;
  }
  .chev.open :global(svg) {
    transform: rotate(90deg);
  }
  .name {
    /* Press and hold must not raise iOS's own callout or select the text. */
    -webkit-touch-callout: none;
    user-select: none;
    -webkit-user-select: none;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    padding-right: 10px;
    text-align: left;
  }
  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Shown on hover (and keyboard focus) only; touch uses press and hold. */
  .exclude {
    flex: none;
    width: 0;
    height: 40px;
    display: grid;
    place-items: center;
    overflow: hidden;
    color: var(--fg-dim);
    border-radius: var(--radius);
  }
  .exclude:focus-visible {
    width: 32px;
  }
  .count {
    color: var(--fg-dim);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  @media (hover: hover) {
    .row:not(.selected):hover {
      background: var(--fill);
    }
    .row:hover .exclude {
      width: 32px;
    }
    .exclude:hover {
      color: var(--fg);
      background: var(--fill-strong);
    }
  }
</style>
