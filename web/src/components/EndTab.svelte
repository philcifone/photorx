<!-- The green tab where there is more than one thing to do with what is chosen:
     its icon goes straight to Edit, and the arrow beside it pulls a drawer down
     with Edit and the rest, as the name tab's does (PullTab). A new place to
     take photos to is one more line. -->
<script lang="ts" module>
  import type { Component } from 'svelte';

  export interface Way {
    name: string;
    title: string;
    Icon: Component<{ size?: number; strokeWidth?: number }>;
    enabled: boolean;
    /** It looks off, but a press still says why. */
    off?: boolean;
    run: () => void;
  }
</script>

<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import HangingTab from './HangingTab.svelte';
  import { Pull } from '../lib/pull.svelte';

  let { ways, width, depth, safe, inset, slim }: {
    /** The first is what the icon does. */
    ways: Way[];
    width: number;
    /** The tab's depth below the status bar, and the status bar's height. */
    depth: number;
    safe: number;
    /** How far in the tab's curve comes, level with the words: they stand in the
     *  middle of the rest. */
    inset: number;
    /** A phone's: the icon without its word. */
    slim: boolean;
  } = $props();

  const pull = new Pull(() => safe);
  const h = $derived(depth + safe * (1 - Math.min(1, pull.at)));
  const [first] = $derived(ways);
  const none = $derived(!ways.some((w) => w.enabled));
  // What it worked on is gone: nothing left to choose in it.
  $effect(() => {
    if (none && pull.open) pull.settle(false);
  });
</script>

<svelte:window onkeydowncapture={pull.escape} />

{#if pull.open}<button class="behind" tabindex="-1" aria-label="Close the menu" onclick={() => pull.settle(false)}></button>{/if}
<div class="pull" style:translate="0 {pull.at * pull.drawer}px" style:--safe="{safe}px">
  <div class={['drawer', { shut: pull.at <= 0 }]} bind:clientHeight={pull.drawer} inert={!pull.open} role="group" aria-label="What to do with them">
    {#each ways as { name, title, Icon, enabled, off, run } (name)}
      <button class={['line', { off }]} disabled={!enabled} {title} onclick={() => (pull.settle(false), run())}><Icon size={19} strokeWidth={1.75} /><span>{name}</span></button>
    {/each}
  </div>
  <!-- The drag is the finger's way to do what the button inside does. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={['tab end', { off: none || first.off }]}
    style:height="{h}px"
    style:--cap-pad="{h - depth}px 0 4px {inset}px"
    onpointerdown={pull.onpointerdown}
    onpointermove={pull.onpointermove}
    onpointerup={pull.onpointerup}
    onpointercancel={pull.onpointerup}
  >
    <HangingTab id="tab-ways" w={width} {h} visible={depth} flip>
      <button class="first" disabled={!first.enabled} title={first.title} aria-label={first.name} onclick={() => (pull.settle(false), first.run())}>
        <first.Icon size={slim ? 21.5 : 18.5} strokeWidth={1.6} />{#if !slim}<span class="label">{first.name}</span>{/if}
      </button>
      <button class="handle" disabled={none} aria-expanded={pull.open} title="More to do with them" aria-label="More to do with them" onclick={(e) => e.detail === 0 && pull.settle(!pull.open)}>
        <span class={['chevron', { up: pull.open }]}><ChevronDown size={18} strokeWidth={2} /></span>
      </button>
    </HangingTab>
  </div>
</div>

<style>
  .pull {
    position: absolute;
    z-index: 2;
    top: 0;
    right: 0;
    width: 100%;
    pointer-events: none;
  }

  .behind {
    position: fixed;
    inset: 0;
    z-index: 1;
    background: rgb(0 0 0 / 0.28);
  }

  .end {
    --tab-face: var(--accent);
    position: relative;
    color: var(--accent-fg);
    font-weight: 600;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
  }

  .end.off {
    --tab-face: color-mix(in srgb, var(--accent) 45%, var(--fg-dim));
    /* Not see-through: an icon's lines would show darker where they cross. */
    color: color-mix(in srgb, var(--accent-fg) 60%, var(--tab-face));
  }

  .end :global(.words) {
    gap: 0;
  }

  .first,
  .handle {
    display: flex;
    align-items: center;
    height: var(--bar-h);
    padding: 0;
    color: inherit;
    font: inherit;
  }

  /* The two halves meet midway between the icon and the arrow, each a finger
     wide, and take what is beyond them at either end. */
  .first {
    gap: 6px;
    padding: 0 12px 0 26px;
    margin-left: -14px;
  }
  /* A thin icon in the words' full black is too strong for its size. */
  .first > :global(svg) {
    color: color-mix(in srgb, currentColor 84%, var(--tab-face));
  }

  .label {
    font-family: var(--font-head);
    font-weight: 400;
  }

  .handle {
    padding: 0 13px 0 12px;
    margin-right: -2px; /* to the screen's edge */
  }

  :is(.first, .handle):focus-visible {
    outline: 2px solid var(--accent-fg);
    outline-offset: -6px;
    border-radius: 10px;
  }

  .chevron {
    display: inline-flex;
    opacity: 0.75;
    transition: rotate 0.24s;
  }
  .chevron.up {
    rotate: 180deg;
  }

  /* The tab's green, which hangs from its foot. */
  .drawer {
    position: absolute;
    bottom: 100%;
    right: 0;
    min-width: calc(100% + 44px);
    padding: calc(var(--safe) + 8px) env(safe-area-inset-right) 2px 0;
    background: var(--accent);
    color: var(--accent-fg);
    border-bottom-left-radius: 14px;
    /* To the left only: below hangs the tab. */
    box-shadow: -5px 0 10px -3px rgb(0 0 0 / 0.5);
    pointer-events: auto;
  }
  /* Shut, it is just off the screen, where its shadow would still reach in. */
  .drawer.shut {
    box-shadow: none;
  }
  /* More of it above, for a pull past its end. */
  .drawer::before {
    content: '';
    position: absolute;
    inset: auto 0 100%;
    height: 60px;
    background: inherit;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 46px;
    padding: 0 18px;
    color: inherit;
    font-weight: 500;
    text-align: left;
    white-space: nowrap;
  }
  .line:is(:disabled, .off) {
    opacity: 0.5;
  }
  .line:active:not(:disabled) {
    background: rgb(0 0 0 / 0.1);
  }

  @media (prefers-reduced-motion: reduce) {
    .chevron {
      transition: none;
    }
  }
</style>
