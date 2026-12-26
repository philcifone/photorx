<!-- The chosen folder's subfolders that hold photos, as a card on the
     stage. Shown above the grid, so a folder with no photos of its own
     (upload/, a year folder) leads somewhere instead of an empty page.

     Its rows are the folder list's (FolderRow): the first opens every photo
     below (D-39), and its chevron folds the rest away, which would push the
     photos off the screen where there are many. Remembered for each folder. -->
<script lang="ts">
  import { Images } from '@lucide/svelte';
  import FolderRow from './FolderRow.svelte';
  import type { Folder as FolderInfo } from '../lib/api';
  import { folded, toggleFolded } from '../lib/folded.svelte';
  import { nameOf } from '../lib/tree';

  let {
    id,
    nodes,
    total,
    onselect,
    onall,
    height = $bindable(0),
  }: {
    /** The folder whose subfolders they are. */
    id: number;
    nodes: FolderInfo[];
    /** Photos in the folder and everything below it. */
    total: number;
    onselect: (id: number) => void;
    /** Open "All photos below" (D-39). */
    onall: () => void;
    /** Out: its height, which moves the grid under it. */
    height?: number;
  } = $props();

  const open = $derived(!folded.has(id));
</script>

<div class="shelf" bind:offsetHeight={height}>
<ul class="listcard" aria-label="Subfolders">
  <li>
    <FolderRow
      name="View all folder and subfolder images"
      wrap
      icon={Images}
      count={total}
      expanded={open}
      toggleLabel={open ? 'Hide the subfolders' : 'Show the subfolders'}
      onopen={onall}
      ontoggle={() => toggleFolded(id)}
    />
  </li>
  {#if open}
    {#each nodes as node (node.id)}
      <li>
        <FolderRow name={nameOf(node.path)} count={node.total} depth={1} onopen={() => onselect(node.id)} />
      </li>
    {/each}
  {/if}
</ul>
</div>

<style>
  /* The folder list's color, as this is a piece of it: the neutral gray is for
     what lies behind photos. */
  .shelf {
    --under: color-mix(in srgb, var(--track) var(--track-ink), var(--bg));
    padding: 12px;
    background: var(--under);
    color: var(--fg);
  }
  ul {
    max-width: 640px;
  }
</style>
