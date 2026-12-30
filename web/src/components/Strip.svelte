<!-- The strip (SPEC 16): what is selected, from any folder, along the foot of
     the grid, and the drawer of tools that work on it. The key at its end opens
     the drawer; a tap on a photo takes it out. A new tool is one more line in
     TOOLS. -->
<script lang="ts">
  import Aperture from '@lucide/svelte/icons/aperture';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Download from '@lucide/svelte/icons/download';
  import Eraser from '@lucide/svelte/icons/eraser';
  import Eye from '@lucide/svelte/icons/eye';
  import LayoutTemplate from '@lucide/svelte/icons/layout-template';
  import Tag from '@lucide/svelte/icons/tag';
  import Wrench from '@lucide/svelte/icons/wrench';
  import X from '@lucide/svelte/icons/x';
  import { tick } from 'svelte';
  import { thumbOf } from '../layouts/api';
  import { layouts } from '../layouts/layouts.svelte';
  import PhotoWell from '../layouts/PhotoWell.svelte';
  import { thumbUrl, type Decision, type DecisionPatch } from '../lib/api';
  import { strip } from '../lib/strip.svelte';
  import { keyOf } from '../lib/strip';
  import CullBar from './CullBar.svelte';

  let {
    decision,
    ondecide,
    canUndo,
    onundo,
    onturn,
    onview,
    onedit,
    onlayout,
    onexport,
    onkeywords,
    onstopadding,
  }: {
    /** What all of its photos share: a key is lit only when all have it. */
    decision: Decision;
    ondecide: (p: DecisionPatch) => void;
    canUndo: boolean;
    onundo: () => void;
    onturn: () => void;
    onview: () => void;
    onedit: () => void;
    onlayout: () => void;
    onexport: () => void;
    onkeywords: () => void;
    /** Back to the layout they were being picked for. */
    onstopadding: () => void;
  } = $props();

  /** The most drawn: a whole library may be on it. */
  const MOST = 120;
  const drawn = $derived(strip.list.slice(-MOST));
  const n = $derived(strip.list.length);
  const none = $derived(!strip.photos.length);

  const TOOLS = $derived([
    { name: 'View', Icon: Eye, run: onview, off: !n, title: 'View them one by one' },
    { name: 'Edit', Icon: Aperture, run: onedit, off: !n, title: 'Edit them one by one' },
    // With nothing on the strip, the layouts there are.
    { name: 'Layout', Icon: LayoutTemplate, run: onlayout, off: !!layouts.adding && !n, title: layouts.adding ? `Add them to ${layouts.adding.name}` : n ? 'Put them on a page' : 'Your layouts' },
    { name: 'Export', Icon: Download, run: onexport, off: !n, title: 'Export them' },
    { name: 'Keywords', Icon: Tag, run: onkeywords, off: none, title: 'Keywords for all of them' },
  ]);

  // The last one put on it is in sight.
  let last = $state<HTMLElement>();
  let had = 0;
  $effect(() => {
    const more = n > had;
    had = n;
    if (more) void tick().then(() => last?.parentElement?.scrollTo({ left: 1e6, behavior: 'smooth' }));
  });
</script>

<div class="strip">
  {#if strip.tools}
    <div class="drawer deck">
      {#if layouts.adding}
        <div class="adding">
          <span>Tap photos, then Layout, to add them to <b>{layouts.adding.name}</b></span>
          <button class="icon-btn flat" onclick={onstopadding} title="Back to the layout" aria-label="Back to the layout"><X size={18} strokeWidth={1.75} /></button>
        </div>
      {/if}
      <div class="tools" role="toolbar" aria-label="What to do with them">
        {#each TOOLS as { name, Icon, run, off, title } (name)}
          <button class="raised tool" disabled={off} onclick={run} {title}><Icon size={20} strokeWidth={1.75} /><span>{name}</span></button>
        {/each}
        <button class="raised tool" disabled={!n} onclick={() => strip.clear()} title="Take everything off the strip"><Eraser size={20} strokeWidth={1.75} /><span>Clear</span></button>
      </div>
      {#if !layouts.adding}<div class={['cull', { off: none }]} inert={none}><CullBar {decision} {ondecide} {canUndo} {onundo} {onturn} /></div>{/if}
    </div>
  {/if}
  <PhotoWell>
    {#if n > MOST}<span class="hint">{(n - MOST).toLocaleString()} more</span>{/if}
    {#each drawn as e (keyOf(e))}
      {const name = $derived(e.kind === 'photo' ? e.one.name : e.layout.name)}
      <button class="th" onclick={() => strip.take(e)} title="Take {name} off" aria-label="Take {name} off">
        <img src={e.kind === 'photo' ? thumbUrl(e.one, 'g') : thumbOf(e.layout)} alt="" draggable="false" loading="lazy" />
        <span class="x"><X size={11} strokeWidth={2.5} /></span>
      </button>
    {:else}
      <span class="hint">Tap photos, in any folder</span>
    {/each}
    <i bind:this={last}></i>
    {#snippet end()}
      <button class={['raised glow go', { lit: strip.tools }]} aria-expanded={strip.tools} onclick={() => (strip.tools = !strip.tools)} title={strip.tools ? 'Close the tools' : 'What to do with them'} aria-label="Tools">
        {#if strip.tools}<ChevronDown size={24} strokeWidth={1.75} />{:else}<Wrench size={22} strokeWidth={1.75} />{/if}
      </button>
    {/snippet}
  </PhotoWell>
</div>

<style>
  .strip {
    position: relative;
    flex: none;
    color: var(--fg);
    background: var(--deck);
    box-shadow: 0 -4px 14px rgb(0 0 0 / 0.25);
  }

  .drawer {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 12px;
    padding-bottom: 4px;
    box-shadow: none;
  }

  .tools {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 84px));
    justify-content: center;
    gap: 8px;
    width: 100%;
  }

  .tool {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-width: 0;
    padding: 9px 0 7px;
    font-size: 0.74rem;
  }

  .tool :global(svg) {
    color: var(--accent);
  }

  .tool:disabled {
    opacity: 0.45;
  }

  /* On the drawer's deck, not a window of its own. */
  .cull :global(.bar) {
    padding: 4px 0;
    background: none;
    box-shadow: none;
  }

  .cull.off {
    opacity: 0.45;
  }

  .adding {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.88rem;
  }

  .hint {
    flex: none;
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.9rem;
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
    .th {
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
