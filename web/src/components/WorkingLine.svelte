<!-- RX-UI: the working line, a near copy of glitchRx's. -->
<!-- The working line (0.14.0, D-80, options page 8 A): while photoRx is
     busy with something you are waiting for (lib/work.svelte.ts), a short
     green segment glides along the stage's top edge, under the top bar,
     where the position line sits. One signal for the whole app; it never
     covers the photo. With reduced motion it stands still, at half
     strength, in the middle. -->
<script lang="ts">
  import { work } from '../lib/work.svelte';
</script>

<div class="line" class:on={work.shown} role="status" aria-live="polite">
  <span class="visually-hidden">{work.shown ? 'Working' : ''}</span>
  <span class="seg" aria-hidden="true"></span>
</div>

<style>
  .line {
    position: fixed;
    top: calc(var(--bar-h) + env(safe-area-inset-top));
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
  .line.on {
    opacity: 1;
  }
  .seg {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 22%;
    border-radius: 1px;
    background: var(--accent);
    animation: glide 1.4s cubic-bezier(0.45, 0, 0.55, 1) infinite;
    animation-play-state: paused;
  }
  .on .seg {
    animation-play-state: running;
  }
  /* From off the left edge to off the right. */
  @keyframes glide {
    from {
      left: -22%;
    }
    to {
      left: 100%;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .seg {
      animation: none;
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
