<!-- What a right click asks for, in a card where the pointer is: the rows of the
     Libraries menu (LibraryMenu), each with its icon. A press elsewhere, Escape, a
     scroll or another window puts it away. -->
<script lang="ts" module>
  import type { Component } from 'svelte';

  export interface MenuItem {
    name: string;
    Icon: Component<any>;
    run: () => void;
  }
</script>

<script lang="ts">
  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();

  let box: HTMLElement;
  let w = $state(0);
  let h = $state(0);
  // Kept inside the window, 8 px from its edges.
  const left = $derived(Math.max(8, Math.min(x, innerWidth - w - 8)));
  const top = $derived(Math.max(8, Math.min(y, innerHeight - h - 8)));

  $effect(() => box.querySelector('button')?.focus({ preventScroll: true }));

  function key(e: KeyboardEvent) {
    const all = [...box.querySelectorAll('button')];
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) {
      const at = all.indexOf(document.activeElement as HTMLButtonElement);
      all[(at + step + all.length) % all.length].focus();
    } else if (e.key === 'Escape' || e.key === 'Tab') onclose();
    else if (e.key === 'Enter' || e.key === ' ') return e.stopPropagation(); // the row's own
    // Nothing under it hears the keys meanwhile.
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window
  onkeydowncapture={key}
  onpointerdowncapture={(e) => !box.contains(e.target as Node) && onclose()}
  onscrollcapture={onclose}
  onblur={onclose}
  onresize={onclose}
/>

<div class="menu" bind:this={box} bind:offsetWidth={w} bind:offsetHeight={h} style:left="{left}px" style:top="{top}px">
  <ul class="listcard" role="menu">
    {#each items as i (i.name)}
      <li role="none">
        <button role="menuitem" onclick={() => (onclose(), i.run())}><i.Icon size={18} strokeWidth={1.75} /> {i.name}</button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .menu {
    position: fixed;
    z-index: 30;
    min-width: 160px;
    border-radius: var(--radius-lg);
    box-shadow: 0 10px 34px rgb(0 0 0 / 0.35);
  }
  li {
    box-shadow: var(--groove);
  }
  button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 40px;
    padding: 6px 16px 6px 12px;
    color: inherit;
    text-align: left;
    white-space: nowrap;
    border-radius: 0;
    outline: none;
  }
  button :global(svg) {
    color: var(--accent);
  }
  button:hover,
  button:focus-visible {
    background: rgb(128 128 128 / 0.12);
  }
  button:active {
    background: color-mix(in srgb, var(--track) var(--track-ink), var(--plate));
    box-shadow: var(--pressed-in);
  }
</style>
