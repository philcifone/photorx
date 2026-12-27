<!-- The library's folders as they are on disk, with photo counts. A row
     selects its folder, and opens it here too (App.svelte); its chevron only
     opens or closes it here. A folder's
     subfolders are fetched when it is first opened (`ontoggle`), so a
     library of 100,000 folders costs no more than one of ten.

     Excluding a folder (D-38) is asked for from its row: a right click, or
     press and hold on a phone.

     All photos heads the list (0.11.0): the whole library in one grid,
     "All photos below" the root (D-39), where a search covers
     everything. -->
<script lang="ts">
  import { Images, CardSim } from '@lucide/svelte';
  import FolderRow from './FolderRow.svelte';
  import type { Card, Folder } from '../lib/api';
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
    cards = [],
    card = null,
    copying = null,
    oncard,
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
    /** Cameras' cards in the computer, and the open one. */
    cards?: Card[];
    card?: string | null;
    /** "98 of 212", while an import runs. */
    copying?: string | null;
    oncard?: (id: string) => void;
  } = $props();
</script>

{#snippet row(folder: Folder, depth: number)}
  {@const id = folder.id}
  {@const isOpen = open.has(id)}
  {@const children = levels.get(id) ?? []}
  <li>
    <FolderRow
      name={depth === 0 ? libraryName : nameOf(folder.path)}
      count={folder.total}
      {depth}
      selected={selected === id && !(depth === 0 && allOpen)}
      expanded={isOpen}
      onopen={() => onselect(id)}
      ontoggle={folder.subfolders > 0 ? () => ontoggle(id) : null}
      onexclude={depth > 0 ? () => onexclude(folder) : null}
    />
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
  {#if cards.length}
    <ul class="listcard cards">
      {#each cards as c (c.id)}
        <li>
          <FolderRow
            name={c.name}
            icon={CardSim}
            note={copying ?? (c.state === 'ejected' ? 'Safe to take out' : c.new === null ? (c.state === 'found' ? 'Mount and open' : 'Open') : c.new ? `${c.new.toLocaleString()} new` : 'Nothing new')}
            selected={card === c.id}
            go
            onopen={() => oncard?.(c.id)}
          />
        </li>
      {/each}
    </ul>
  {/if}
  <ul class="listcard">
    <li>
      <FolderRow name="All photos" icon={Images} count={root.total} selected={allOpen} onopen={onall} />
    </li>
    {@render row(root, 0)}
  </ul>
</nav>

<style>
  nav {
    padding: 12px;
  }
  .cards {
    margin-bottom: 12px;
  }
  /* A level inside the card: only the rows' indent sets it off. */
  ul ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  @media (hover: hover) and (pointer: fine) {
    nav {
      padding: 10px;
    }
  }
</style>
