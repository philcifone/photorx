<!-- The green tab over photos. With one way on, a tap goes there. With more, a tap or
     a pull brings a drawer down with them, as the name tab's does (PullTab). A new
     place to take photos to is one more line. -->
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
  import HangingTab from './HangingTab.svelte';
  import { Pull } from '../lib/pull.svelte';

  let { ways, width, depth, safe, inset, slim }: {
    /** The first gives the tab its icon and word. */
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
  const many = $derived(ways.length > 1);
  const none = $derived(!ways.some((w) => w.enabled));
  // What it worked on is gone: nothing left to choose in it.
  $effect(() => {
    if ((none || !many) && pull.open) pull.settle(false);
  });
</script>

<svelte:window onkeydowncapture={pull.escape} />

{#if pull.open}<button class="behind" tabindex="-1" aria-label="Close the menu" onclick={() => pull.settle(false)}></button>{/if}
<div class="pull" style:translate="0 {pull.at * pull.drawer}px" style:--safe="{safe}px" style:--tab-w="{width}px">
  <div class={['drawer', { shut: pull.at <= 0 }]} bind:clientHeight={pull.drawer} inert={!pull.open} role="group" aria-label="What to do with them">
    {#each ways as { name, title, Icon, enabled, off, run } (name)}
      <button class={['line', { off }]} disabled={!enabled} {title} onclick={() => (pull.settle(false), run())}><Icon size={19} strokeWidth={1.75} /><span>{name}</span></button>
    {/each}
  </div>
  <!-- The drag is the finger's way to do what the button inside does. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={['tab end', { off: none || (many ? ways.every((w) => w.off || !w.enabled) : first.off) }]}
    style:height="{h}px"
    style:--cap-pad="{h - depth}px 0 4px {inset}px"
    onpointerdown={pull.onpointerdown}
    onpointermove={pull.onpointermove}
    onpointerup={pull.onpointerup}
    onpointercancel={pull.onpointerup}
  >
    <HangingTab id="tab-ways" w={width} {h} visible={depth} flip>
      <!-- With a drawer the taps are Pull's; a key's press has no pointer. -->
      <button
        class={['first', { handle: many }]}
        disabled={many ? none : !first.enabled}
        aria-expanded={many ? pull.open : undefined}
        title={many ? ways.map((w) => w.name).join(' or ') : first.title}
        aria-label={many ? ways.map((w) => w.name).join(' or ') : first.name}
        onclick={(e) => (many ? e.detail === 0 && pull.settle(!pull.open) : first.run())}
      >
        <first.Icon size={slim ? 21.5 : 18.5} strokeWidth={1.6} />{#if !slim}<span class="label">{first.name}</span>{/if}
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

  /* All of the tab, wherever its icon is. */
  .first {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: var(--bar-h);
    padding: 0;
    color: inherit;
    font: inherit;
  }
  /* A thin icon in the words' full black is too strong for its size. */
  .first > :global(svg) {
    color: color-mix(in srgb, currentColor 84%, var(--tab-face));
  }

  .label {
    font-family: var(--font-head);
    font-weight: 400;
  }

  .first:focus-visible {
    outline: 2px solid var(--accent-fg);
    outline-offset: -6px;
    border-radius: 10px;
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

  /* Its lit edge, down the side and along the foot to where the tab's own goes on. */
  .drawer::after {
    content: '';
    position: absolute;
    /* It fades out over the first of the tab's, so the two meet without a step. */
    inset: -60px calc(var(--tab-w) - 10px) 0 0;
    mask-image: linear-gradient(to left, transparent, #000 16px);
    border: solid rgb(var(--green-light) / var(--scan-lit));
    border-width: 0 0 1px 1px;
    border-bottom-left-radius: 14px;
    pointer-events: none;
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
</style>
