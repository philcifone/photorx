<script lang="ts">
  // The add tab's row of looks: the open photo in each, by kind, the user's
  // own first. A tap puts one on in place of the last; the one on is ringed.
  // The strip runs right to left (EdgeTab), so the first is by the column.
  import Pencil from '@lucide/svelte/icons/pencil';
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import { tick, untrack } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { looks, PICTURE } from '../lib/looks.svelte';
  import type { Look } from '../lib/looks';

  let { shown, onpick, onlaid }: { shown: boolean; onpick: (look: Look) => void; onlaid: () => void } = $props();

  /** Taking looks out: a tap on one of the user's asks, a second removes. */
  let removing = $state(false);
  let sure = $state<string | null>(null);

  // Made again when what is under the look changes, once the row is on show.
  $effect(() => {
    if (!shown) return;
    void app.recipe;
    void looks.load();
    return () => {
      looks.hide();
      removing = false;
      sure = null;
    };
  });
  $effect(() => {
    if (!shown) return;
    void app.doc?.id;
    void app.revision;
    void looks.shelves;
    untrack(() => void looks.show());
    void tick().then(onlaid);
  });

  function tap(l: Look) {
    if (!removing) return onpick(l);
    if (l.shelf !== 'mine') return;
    if (sure !== l.key) sure = l.key;
    else {
      sure = null;
      void looks.remove(l.name).then(() => {
        if (!looks.mine.length) removing = false;
      });
    }
  }
</script>

{#each looks.shelves as s (s.id)}
  <span class="shelf" aria-hidden="true">{s.label}</span>
  {#each s.looks as l (l.key)}
    <button
      class="look"
      class:on={!removing && looks.on === l.key}
      aria-pressed={!removing && looks.on === l.key}
      aria-label={removing ? (sure === l.key ? `Remove ${l.name} for good` : `Remove ${l.name}`) : `${l.name}, ${s.label}`}
      title={l.about}
      disabled={!app.config || (removing ? s.id !== 'mine' : !!l.error)}
      onclick={() => tap(l)}
    >
      <span class="pic" style:width="{PICTURE.w}px" style:height="{PICTURE.h}px">
        {#if looks.pictures[l.key]}<img src={looks.pictures[l.key]} alt="" />{/if}
        {#if removing && s.id === 'mine'}<span class="x"><X size={16} strokeWidth={2.4} /></span>{/if}
      </span>
      <span class="name" class:sure={sure === l.key}>{sure === l.key ? 'Remove?' : l.name}</span>
    </button>
  {/each}
  {#if s.id === 'mine'}
    <button class="look edit" onclick={() => ((removing = !removing), (sure = null))} title={removing ? 'Done' : 'Remove looks of yours'}>
      {#if removing}<Check size={20} strokeWidth={1.75} />{:else}<Pencil size={18} strokeWidth={1.75} />{/if}
      <span class="name">{removing ? 'Done' : 'Edit'}</span>
    </button>
  {/if}
{/each}

<style>
  .look {
    flex: none;
    flex-direction: column;
    gap: 3px;
    padding: 4px;
    min-height: 0;
    border-radius: 10px;
    background: none;
    font-weight: 400;
  }

  .pic {
    position: relative;
    display: block;
    border-radius: 6px;
    overflow: hidden;
    background: var(--stage);
  }

  .pic img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .on .pic {
    box-shadow: 0 0 0 2px var(--card), 0 0 0 4px var(--accent);
  }

  .on .name {
    color: var(--accent);
  }

  .name {
    max-width: 74px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.66rem;
    line-height: 1.35;
  }

  .name.sure {
    color: var(--danger);
    font-weight: 600;
  }

  .x {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.5);
    color: #fff;
  }

  .edit {
    min-width: 50px;
    justify-content: center;
    color: var(--fg-dim);
  }

  /* The kind, on its side, before its looks. */
  .shelf {
    flex: none;
    align-self: center;
    writing-mode: vertical-rl;
    padding: 0 3px;
    font-size: 0.62rem;
    letter-spacing: 0.04em;
    color: var(--fg-dim);
  }
</style>
