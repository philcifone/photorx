<!-- The chosen folder's subfolders that hold photos, as a card on the
     stage. Shown above the grid, so a folder with no photos of its own
     (upload/, a year folder) leads somewhere instead of an empty page. -->
<script lang="ts">
  import { Images } from '@lucide/svelte';
  import FolderRow from './FolderRow.svelte';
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

<ul class="listcard" aria-label="Subfolders">
  <!-- First: every photo below, in one grid (D-39; wording Phil, 2026-12-01). -->
  <li>
    <FolderRow name="View all pictures in this folder" icon={Images} count={total} go onopen={onall} />
  </li>
  {#each nodes as node (node.id)}
    <li>
      <FolderRow name={nameOf(node.path)} count={node.total} go onopen={() => onselect(node.id)} />
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 12px;
    max-width: 640px;
  }
</style>
