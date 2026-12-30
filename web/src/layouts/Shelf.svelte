<!-- Layouts, to open one or start another: a photo's, from its Layout key, or every
     one, from the strip's. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import XMark from 'rx-ui/XMark.svelte';
  import { strip } from '../lib/strip.svelte';
  import { lower } from '../lib/rise';
  import { thumbOf, type Listed } from './api';
  import { layouts } from './layouts.svelte';

  let { list, onopen, onnew }: { list: Listed[]; onopen: (id: number) => void; onnew: () => void } = $props();
  const of = $derived(layouts.shelf?.of);
  let dialog = $state<HTMLDialogElement>();
  /** Asked before it goes for good. */
  let sure = $state<number | null>(null);

  $effect(() => {
    if (!dialog) return;
    if (layouts.shelf && !dialog.open) {
      sure = null;
      void layouts.refresh();
      dialog.showModal();
    } else if (!layouts.shelf && dialog.open) void lower(dialog);
  });
</script>

<dialog class="rises" bind:this={dialog} aria-labelledby="shelf-title" onclose={() => (layouts.shelf = null)} oncancel={(e) => (e.preventDefault(), (layouts.shelf = null))} onclick={(e) => e.target === dialog && (layouts.shelf = null)}>
  <div class="window-head closes">
    <h2 id="shelf-title">{of ? `Layouts of ${of.name}` : 'Layouts'}</h2>
    <button class="icon-btn flat" onclick={() => (layouts.shelf = null)} title="Close" aria-label="Close"><XMark /></button>
  </div>
  <div class="pages">
    <button class="page" onclick={onnew}>
      <span class="spot blank"><Plus size={26} strokeWidth={1.75} /></span>
      <b>New</b>
      <span class="dim">{of ? 'With this photo' : strip.list.length ? "The strip's photos" : 'Pick photos'}</span>
    </button>
    {#each list as l (l.id)}
      <div class="kept">
        <button class="page" onclick={() => onopen(l.id)}>
          <span class="spot"><img src={thumbOf(l)} alt="" style:aspect-ratio="{l.w} / {l.h}" style:width={l.w >= l.h ? '104px' : 'auto'} style:height={l.h > l.w ? '104px' : 'auto'} /></span>
          <b>{l.name}</b>
          <span class="dim">{l.w} x {l.h} in</span>
        </button>
        {#if sure === l.id}
          <button class="button danger" onclick={() => ((sure = null), layouts.remove(l.id))}>Delete it</button>
        {:else}
          <button class="icon-btn flat bin" onclick={() => (sure = l.id)} title="Delete" aria-label="Delete {l.name}"><Trash2 size={16} strokeWidth={1.75} /></button>
        {/if}
      </div>
    {/each}
  </div>
  {#if sure !== null}<p class="dim note">The layout goes for good. Your photos and what was exported from it stay.</p>{/if}
</dialog>

<style>
  .pages {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 18px 14px;
    padding: 8px 18px 22px;
    max-height: 66dvh;
    overflow-y: auto;
  }

  .page {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg);
    font-size: 0.88rem;
    line-height: 1.25;
    text-align: center;
  }

  .page b {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 600;
  }

  .spot {
    display: grid;
    place-items: center;
    width: 104px;
    height: 104px;
    margin-bottom: 4px;
  }

  .spot img {
    background: #fff;
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.3),
      0 4px 12px rgb(0 0 0 / 0.28);
  }

  .blank {
    border: 2px dashed var(--line);
    border-radius: 8px;
    color: var(--accent);
  }

  .kept {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .bin {
    color: var(--fg-dim);
  }

  .dim {
    color: var(--fg-dim);
  }

  .note {
    margin: 0;
    padding: 0 18px 18px;
    font-size: 0.88rem;
  }
</style>
