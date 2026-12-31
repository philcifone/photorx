<!-- A list's heading (rx-ui's ListBar) that shows the app at work: Steps on the edit
     page, Layers on a layout's. A gap runs through its line, in place of rx-ui's glow:
     the working line's own segment the other way round, in time with it
     (WorkingLine.svelte), a little shorter. -->
<script lang="ts">
  import ListBar from 'rx-ui/ListBar.svelte';
  import type { ComponentProps } from 'svelte';
  import { work } from '../../lib/work.svelte';

  let props: Omit<ComponentProps<typeof ListBar>, 'working' | 'beat'> = $props();
  let box: HTMLElement;

  // The working line may have begun before this was here: the gap joins it.
  $effect(() => {
    if (!work.shown) return;
    const next = requestAnimationFrame(() => {
      const at = document.querySelector('.line.on .seg')?.getAnimations()[0]?.currentTime;
      const [gap] = box.querySelector('.line-shine')?.getAnimations() ?? [];
      if (gap && typeof at === 'number') gap.currentTime = at % 1400;
    });
    return () => cancelAnimationFrame(next);
  });
</script>

<div class="head" bind:this={box}><ListBar {...props} working={work.shown} /></div>

<style>
  @media (prefers-reduced-motion: no-preference) {
    .head :global(.list-bar.running .title-line) {
      overflow: hidden;
    }
    .head :global(.list-bar.running .shine) {
      animation: none;
    }
    .head :global(.list-bar.running .line-shine) {
      inset: -1px auto -1px 0;
      width: 15%;
      background: var(--card);
      box-shadow: none;
      opacity: 1;
      animation: gap 1.4s cubic-bezier(0.45, 0, 0.55, 1) infinite;
    }
  }
  /* From off one end to off the other (100 / 15 of its own width). */
  @keyframes -global-gap {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(667%);
    }
  }
</style>
