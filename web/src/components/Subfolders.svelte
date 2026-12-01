<!-- The chosen folder's subfolders that hold photos, as a grouped list on
     the stage. Shown above the grid, so a folder with no photos of its own
     (upload/, a year folder) leads somewhere instead of an empty page. -->
<script lang="ts">
  import { ChevronRight, Folder, Images } from '@lucide/svelte';
  import type { Folder as FolderInfo } from '../lib/api';
  import { nameOf } from '../lib/tree';

  let {
    nodes,
    total,
    onselect,
    onall,
  }: {
    nodes: FolderInfo[];
    /** Photos in the folder and everything below it. */
    total: number;
    onselect: (id: number) => void;
    /** Open "All photos below" (D-39). */
    onall: () => void;
  } = $props();
</script>

<ul class="group" aria-label="Subfolders">
  <!-- First: every photo below, in one grid (D-39; wording Phil, 2026-12-01). -->
  <li>
    <button onclick={onall}>
      <Images size={20} strokeWidth={1.75} />
      <span class="name">View all photos from this directory</span>
      <span class="count">{total.toLocaleString()}</span>
      <ChevronRight size={18} strokeWidth={1.75} />
    </button>
  </li>
  {#each nodes as node (node.id)}
    <li>
      <button onclick={() => onselect(node.id)}>
        <Folder size={20} strokeWidth={1.75} />
        <span class="name">{nameOf(node.path)}</span>
        <span class="count">{node.total.toLocaleString()}</span>
        <ChevronRight size={18} strokeWidth={1.75} />
      </button>
    </li>
  {/each}
</ul>

<style>
  .group {
    list-style: none;
    margin: 12px;
    padding: 0;
    background: var(--card);
    border-radius: var(--radius-lg);
    overflow: hidden;
    max-width: 640px;
  }
  li + li {
    border-top: var(--hairline);
  }
  button {
    width: 100%;
    min-height: var(--touch);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 12px 0 16px;
    text-align: left;
    color: var(--fg);
  }
  button > :global(svg:first-child) {
    color: var(--accent);
    flex: none;
  }
  button > :global(svg:last-child) {
    color: var(--fg-dim);
    flex: none;
  }
  .name {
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
    button:hover {
      background: var(--fill);
    }
  }
</style>
