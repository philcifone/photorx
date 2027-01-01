<!-- RX-UI: the pages of a PDF before it is made, as scanRx lists them (PdfSheet):
     each a small picture and its name, with up, down and out. -->
<script lang="ts" generics="T extends { key: string; name: string; thumb: string }">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import XMark from 'rx-ui/XMark.svelte';
  import { flip } from 'svelte/animate';
  import { moved } from '../lib/book';

  let { pages, keep, stays, onchange }: {
    pages: readonly T[];
    /** The page that cannot be taken out, by its key. */
    keep?: string;
    /** Where one taken out still is: "it stays on the strip". */
    stays: string;
    onchange: (pages: T[]) => void;
  } = $props();
</script>

<ol>
  {#each pages as p, i (p.key)}
    <li animate:flip={{ duration: 180 }}>
      <img src={p.thumb} alt="" loading="lazy" />
      <span class="name">{p.name}</span>
      <button class="icon-btn" onclick={() => onchange(moved(pages, i, -1))} disabled={i === 0} title="Earlier in the PDF" aria-label="Move {p.name} up"><ChevronUp size={20} strokeWidth={1.75} /></button>
      <button class="icon-btn" onclick={() => onchange(moved(pages, i, 1))} disabled={i === pages.length - 1} title="Later in the PDF" aria-label="Move {p.name} down"><ChevronDown size={20} strokeWidth={1.75} /></button>
      <button class="icon-btn out" onclick={() => onchange(pages.filter((x) => x !== p))} disabled={p.key === keep || pages.length === 1} title="Take it out of the PDF ({stays})" aria-label="Take {p.name} out of the PDF"><XMark size={18} strokeWidth={1.75} /></button>
    </li>
  {/each}
</ol>

<style>
  ol {
    --under: var(--card);
    flex: none; /* in a scrolling column it keeps its height */
    display: grid;
    /* The window's width: a long name is cut short, not the keys after it. */
    grid-template-columns: minmax(0, 1fr);
    gap: 2px;
    margin: 0;
    padding: 6px;
    list-style: none;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }

  li {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  img {
    flex: none;
    width: 40px;
    height: 40px;
    margin-right: 6px;
    border-radius: 3px;
    background: var(--stage); /* a white page shows on a white card */
    object-fit: contain;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: 0.9rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .icon-btn {
    color: var(--fg);
  }

  .out {
    color: var(--label-red);
  }
</style>
