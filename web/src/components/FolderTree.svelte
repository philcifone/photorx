<!-- The library's folders as they are on disk, with photo counts. A row
     selects its folder; the chevron opens or closes it. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { ChevronRight } from '@lucide/svelte';
  import type { TreeNode } from '../lib/tree';

  let {
    root,
    libraryName,
    selected,
    onselect,
  }: {
    root: TreeNode;
    libraryName: string;
    selected: number | null;
    onselect: (id: number) => void;
  } = $props();

  // Open folders by id. The root starts open (read once, on purpose: a
  // rescan rebuilds the tree but should not reset what is open).
  let open = $state(new Set<number>([untrack(() => root.folder.id)]));

  function toggle(id: number) {
    const next = new Set(open);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    open = next;
  }
</script>

{#snippet row(node: TreeNode, depth: number)}
  {@const id = node.folder.id}
  {@const isOpen = open.has(id)}
  <li>
    <div class="row" class:selected={selected === id} style:--depth={depth}>
      {#if node.children.length}
        <button
          class="chev"
          class:open={isOpen}
          aria-label={isOpen ? 'Close folder' : 'Open folder'}
          aria-expanded={isOpen}
          onclick={() => toggle(id)}
        >
          <ChevronRight size={16} strokeWidth={1.75} />
        </button>
      {:else}
        <span class="chev"></span>
      {/if}
      <button class="name" onclick={() => onselect(id)}>
        <span class="label">{depth === 0 ? libraryName : node.name}</span>
        <span class="count">{node.total.toLocaleString()}</span>
      </button>
    </div>
    {#if isOpen && node.children.length}
      <ul>
        {#each node.children as child (child.folder.id)}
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
