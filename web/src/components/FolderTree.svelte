<!-- The library's folders as they are on disk, with photo counts. A row
     selects its folder; the chevron opens or closes it. A folder's
     subfolders are fetched when it is first opened (`ontoggle`), so a
     library of 100,000 folders costs no more than one of ten. -->
<script lang="ts">
  import { ChevronRight } from '@lucide/svelte';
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
  } = $props();
</script>

{#snippet row(folder: Folder, depth: number)}
  {@const id = folder.id}
  {@const isOpen = open.has(id)}
  {@const children = levels.get(id) ?? []}
  <li>
    <div class="row" class:selected={selected === id} style:--depth={depth}>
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
      <button class="name" onclick={() => onselect(id)}>
        <span class="label">{depth === 0 ? libraryName : nameOf(folder.path)}</span>
        <span class="count">{folder.total.toLocaleString()}</span>
      </button>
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
  <ul>{@render row(root, 0)}</ul>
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
  .count {
    color: var(--fg-dim);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  @media (hover: hover) {
    .row:not(.selected):hover {
      background: var(--fill);
    }
  }
</style>
