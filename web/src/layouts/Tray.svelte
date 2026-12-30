<!-- The photos picked for a layout, over the grid's foot: picks from any folder
     lie in it until the key at its end takes them to the page. -->
<script lang="ts">
  import LayoutTemplate from '@lucide/svelte/icons/layout-template';
  import X from '@lucide/svelte/icons/x';
  import { tick } from 'svelte';
  import { thumbUrl } from '../lib/api';
  import { layouts } from './layouts.svelte';
  import PhotoWell from './PhotoWell.svelte';

  let { ondone, onstop }: { ondone: () => void; onstop: () => void } = $props();
  let row = $state<HTMLElement>();
  const n = $derived(layouts.tray.filter((p) => !p.have).length);

  // The last one picked is in sight.
  $effect(() => {
    void layouts.tray.length;
    void tick().then(() => row?.parentElement?.scrollTo({ left: 1e6, behavior: 'smooth' }));
  });
</script>

<div class="tray">
  <PhotoWell>
    {#snippet start()}
      <button class="icon-btn flat" onclick={onstop} title="Stop picking (Escape)" aria-label="Stop picking"><X size={20} strokeWidth={1.75} /></button>
    {/snippet}
    {#each layouts.tray as p (p.id)}
      <button class={['th', { have: p.have }]} disabled={p.have} onclick={() => (layouts.tray = layouts.tray.filter((q) => q.id !== p.id))} title={p.have ? `${p.name} is in the layout` : `Take ${p.name} out`} aria-label={p.have ? `${p.name}, in the layout` : `Take ${p.name} out`}>
        <img src={thumbUrl(p, 'g')} alt="" draggable="false" />
        {#if !p.have}<span class="x"><X size={11} strokeWidth={2.5} /></span>{/if}
      </button>
    {:else}
      <span class="hint">Tap photos, in any folder</span>
    {/each}
    <i bind:this={row}></i>
    {#snippet end()}
      <button class={['raised glow go', { lit: n > 0 }]} disabled={!n} onclick={ondone} title={layouts.adding === null ? 'Lay them out' : 'Add them to the layout'} aria-label={layouts.adding === null ? 'Lay them out' : 'Add them to the layout'}>
        <LayoutTemplate size={24} strokeWidth={1.75} />
      </button>
    {/snippet}
  </PhotoWell>
</div>

<style>
  .tray {
    position: fixed;
    inset: auto 0 0 var(--from, 0);
    z-index: 3;
    padding-bottom: env(safe-area-inset-bottom);
    background: var(--deck);
    box-shadow: 0 -4px 14px rgb(0 0 0 / 0.25);
  }

  .hint {
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.9rem;
  }

  .have {
    opacity: 0.55;
  }

  .x {
    position: absolute;
    top: -5px;
    right: -5px;
    display: grid;
    place-items: center;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: var(--card);
    color: var(--fg);
  }

  @media (prefers-reduced-motion: no-preference) {
    .th:not(.have) {
      animation: land 0.22s cubic-bezier(0.32, 0.72, 0, 1);
    }
    @keyframes land {
      from {
        opacity: 0;
        transform: translateY(-26px) scale(1.25);
      }
    }
  }
</style>
