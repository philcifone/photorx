<!-- RX-UI: a layout's layers being edited, as the steps are (StepEditList): each on
     one line, a circle to select it, a grip to drag it. Held, a row lifts; the bar
     at the foot takes them all, removes, duplicates, or is done. No groups and no
     smush here, so the bar is this one and not rx-ui's EditBar. -->
<script lang="ts">
  import Circle from '@lucide/svelte/icons/circle';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import Copy from '@lucide/svelte/icons/copy';
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import Square from '@lucide/svelte/icons/square';
  import SquareCheck from '@lucide/svelte/icons/square-check';
  import SquareMinus from '@lucide/svelte/icons/square-minus';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import DoneKey from 'rx-ui/DoneKey.svelte';
  import { closeGap } from 'rx-ui/closegap';
  import { dragRows } from 'rx-ui/dragrows';
  import { tip } from 'rx-ui/hold';
  import type { Component } from 'svelte';
  import { flip } from 'svelte/animate';
  import { layouts } from './layouts.svelte';
  import type { Item } from './page';

  let { picked = $bindable(), anchor, iconOf, called, ondone }: {
    /** The layers selected, by id. */
    picked: string[];
    /** The panel: the bar is at its foot, under the list and not in it, so that
     *  it stands still while the list is pulled past its end. */
    anchor: HTMLElement | undefined;
    iconOf: (it: Item) => Component<{ size?: number; strokeWidth?: number }>;
    called: (it: Item) => string;
    ondone: () => void;
  } = $props();

  const items = $derived(layouts.page.items);
  const live = $derived(picked.filter((id) => items.some((i) => i.id === id)));
  const all = $derived(live.length > 0 && live.length === items.length);
  const toggle = (id: string) => (picked = live.includes(id) ? live.filter((p) => p !== id) : [...live, id]);

  let list: HTMLElement;
  let foot: HTMLElement;
  const atFoot = (node: HTMLElement) => {
    anchor?.append(node);
    return () => node.remove();
  };
  let held = $state<string | null>(null);
  // dragrows would group two rows held over each other. In one locked group they
  // only pass, which is all layers do.
  const ALL = 'all';
  type Row = { uid: string; group: string };
  const inOrder = (rows: Row[], done: boolean) => layouts.set({ ...layouts.page, items: rows.flatMap((r) => layouts.page.items.find((i) => i.id === r.uid) ?? []) }, done);
  const rows = dragRows<Row>({
    steps: () => layouts.page.items.map((i) => ({ uid: i.id, group: ALL })),
    locked: () => true,
    onlift: () => {},
    onstate: (s) => {
      held = s?.id ?? null;
      if (!s) layouts.set(layouts.page); // put back: nothing for Undo
    },
    show: (r) => inOrder(r, false),
    drop: (r) => inOrder(r, true),
    label: () => '',
    // Held on its card to get here, and let go at once: selected.
    onstill: (h) => (picked = [h.id]),
    bars: () => ({ above: list.parentElement?.querySelector('.bar-top'), below: foot }),
  });

  function remove() {
    const gone = new Set(live);
    const cards = live.flatMap((id) => list.querySelector<HTMLElement>(`[data-drag="step:${id}"]`) ?? []);
    closeGap(cards, list.closest<HTMLElement>('.scroll-well'), () => {
      layouts.dropAll(gone);
      picked = [];
      if (!layouts.page.items.length) ondone();
    });
  }
  const duplicate = () => (picked = layouts.duplicate(new Set(live)));

  function onkeydown(e: KeyboardEvent) {
    const t = e.target as HTMLElement | null;
    if (held || t?.closest('input, textarea, select') || document.querySelector('dialog[open]')) return;
    if (e.key === 'Escape') ondone();
    else if ((e.key === 'Delete' || e.key === 'Backspace') && live.length) remove();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onkeydowncapture={onkeydown} />

<div bind:this={list} class={['edit', { dragging: held }]} {@attach rows}>
  <ol data-drag="group:{ALL}">
    {#each items as it (it.id)}
      {const Icon = $derived(iconOf(it))}
      {const sel = $derived(live.includes(it.id))}
      <li animate:flip={{ duration: held === it.id ? 0 : 160 }} data-drag="step:{it.id}" class={{ 'drag-gap': held === it.id }}>
        <div class={['row', { sel, off: it.off }]}>
          <button class="pick" onclick={() => toggle(it.id)} role="checkbox" aria-checked={sel} aria-label="Select {called(it)}">
            {#if sel}<CircleCheck size={22} strokeWidth={1.75} />{:else}<Circle size={22} strokeWidth={1.5} />{/if}
          </button>
          <button class="what" onclick={() => toggle(it.id)} tabindex="-1">
            <Icon size={17} strokeWidth={1.75} /><span class="serif">{called(it)}</span>{#if it.off}<span class="dim tag">off</span>{/if}
          </button>
          <span class="grip" role="button" tabindex="-1" aria-label="Drag {called(it)}"><GripVertical size={20} strokeWidth={1.75} /></span>
        </div>
      </li>
    {/each}
  </ol>
</div>

<!-- Moved to the panel's foot; this placeholder stays behind. -->
<div class="home">
<div class="foot lip-up" data-foot bind:this={foot} {@attach atFoot} role="toolbar" aria-label="Selected layers">
  <button class="icon" {@attach tip} onclick={() => (picked = all ? [] : items.map((i) => i.id))} role="checkbox" aria-checked={all ? 'true' : live.length ? 'mixed' : 'false'} title={all ? 'Select none' : 'Select all'} aria-label={all ? 'Select none' : 'Select all'}>
    {#if all}<SquareCheck size={22} strokeWidth={1.75} />{:else if live.length}<SquareMinus size={22} strokeWidth={1.75} />{:else}<Square size={22} strokeWidth={1.75} />{/if}
  </button>
  <span class="grow"></span>
  <button class="icon danger" {@attach tip} onclick={remove} disabled={!live.length} title="Remove the selected layers (undo brings them back)" aria-label="Remove the selected layers"><Trash2 size={19} strokeWidth={1.75} /></button>
  <button class="icon" {@attach tip} onclick={duplicate} disabled={!live.length} title="Duplicate the selected layers" aria-label="Duplicate the selected layers"><Copy size={19} strokeWidth={1.75} /></button>
  <DoneKey foot {tip} title="Done: back to the cards" onclick={ondone} />
</div>
</div>

<style>
  /* StepEditList's looks. */
  .edit {
    position: relative; /* rows measure their place against it */
  }

  .dragging {
    user-select: none;
    -webkit-user-select: none;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    --under: var(--card);
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 48px;
    padding: 0 4px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
    transition:
      box-shadow 0.22s var(--ease, ease),
      transform 0.22s var(--ease, ease);
    -webkit-user-select: none;
    user-select: none;
    -webkit-touch-callout: none;
  }

  /* A green ring inside the edge, and the row sinks a little. */
  .sel {
    box-shadow:
      inset 0 0 0 2.5px var(--accent),
      var(--raised-low);
    transform: scale(0.975);
  }

  .off .what {
    opacity: 0.5;
  }

  .pick {
    flex: none;
    min-height: 44px;
    padding: 0 6px;
    background: none;
    color: var(--accent);
  }

  .what {
    flex: 1;
    min-width: 0;
    justify-content: flex-start;
    gap: 8px;
    min-height: 44px;
    padding: 0 4px;
    background: none;
    font-weight: 400;
  }

  .what:hover:not(:disabled) {
    background: none;
  }

  .what :global(svg) {
    flex: none;
    color: var(--accent);
  }

  .serif {
    overflow: hidden;
    font-size: 1rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag {
    font-size: 0.75rem;
  }

  .grip {
    flex: none;
    display: grid;
    place-items: center;
    width: 44px;
    min-height: 44px;
    color: var(--fg-dim);
    cursor: grab;
  }

  .home {
    display: contents;
  }

  /* EditBar's looks. */
  .foot {
    --under: var(--pane, var(--bg));
    flex: none;
    position: relative;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 8px 18px calc(8px + env(safe-area-inset-bottom));
    background: var(--under);
    box-shadow: inset 0 1px 0 rgb(255 255 255 / calc(var(--well-light) * var(--track-share)));
  }

  .grow {
    flex: 1;
  }
</style>
