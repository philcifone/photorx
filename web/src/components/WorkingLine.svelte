<!-- RX-UI: the working line, a near copy of glitchRx's. -->
<!-- The working line (0.14.0, D-80, options page 8 A): while photoRx is
     busy with something you are waiting for (lib/work.svelte.ts), a short
     green segment glides along the stage's top edge, under the top bar,
     where the position line sits. One signal for the whole app; it never
     covers the photo. Where it is known how far along the work is
     (lib/waits.svelte.ts), the line is filled as far as that instead. On a
     phone the crop screen covers the top bar, so the line goes to the top of
     the screen meanwhile. With reduced motion it stands still, at half
     strength, in the middle. -->
<script lang="ts">
  import { waits } from '../lib/waits.svelte';
  import { work } from '../lib/work.svelte';

  /** On from the start of the work until the pass under way when it ends has
   *  reached the other side: never cut off, as the Steps heading's gap is not
   *  (StepStack.svelte, which keeps in time with this one). */
  let running = $state(false);
  let seg: HTMLElement;
  $effect(() => {
    if (work.shown) running = true;
    // Standing still (reduced motion), it has no pass to finish.
    else if (!seg.getAnimations().length) running = false;
  });
  function passed() {
    if (!work.shown) running = false;
  }
</script>

<div class={['line', { on: running || waits.part !== null, known: waits.part !== null }]} role="status" aria-live="polite">
  <span class="visually-hidden">{work.shown ? 'Working' : ''}</span>
  <span class="seg" aria-hidden="true" bind:this={seg} onanimationiteration={passed}></span>
  {#if waits.part !== null}<span class="far" aria-hidden="true" style:transform="scaleX({waits.part})"></span>{/if}
</div>

<style>
  .line {
    position: fixed;
    top: calc(var(--head-h) + env(safe-area-inset-top));
    left: 0;
    right: 0;
    height: 2px;
    z-index: 1; /* over the position line and the editor, which come before
                   it in the page; behind the top bar's tabs (2), whose
                   domed foot it would cross */
    overflow: hidden;
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.2s ease;
  }
  @media (max-width: 760px) {
    :global(body:has(.editor.cropping)) .line {
      top: env(safe-area-inset-top); /* below the phone's own clock */
      z-index: 4; /* the crop screen is 3 (Editor.svelte) */
    }
  }
  .line.on {
    opacity: 1;
  }
  .seg {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 22%;
    border-radius: 1px;
    background: var(--accent);
    transform: translateX(-100%);
  }
  .known {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .known .seg {
    visibility: hidden;
  }
  .far {
    position: absolute;
    inset: 0;
    background: var(--accent);
    transform-origin: 0 50%;
    transition: transform 0.3s ease-out;
  }
  .on .seg {
    animation: glide 1.4s cubic-bezier(0.45, 0, 0.55, 1) infinite;
  }
  /* From off the left edge to off the right (100 / 22 of its own width). A
     transform, not `left`: it keeps gliding while the page itself is held up. */
  @keyframes glide {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(455%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .seg {
      animation: none !important;
      transform: none;
      left: 39%;
      opacity: 0.6;
    }
  }
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
