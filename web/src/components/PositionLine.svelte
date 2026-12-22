<!-- The position line (0.4.0; option C, Phil, 2026-12-01): a short marker
     sliding along a faint track across the top, showing where you are
     between the first and last photo shown. Position only: not picks, not
     progress through decisions. In the grid it follows the scroll, along
     the stage's top edge; in the photo view it shows the open photo, just
     under the header with X and the name (Phil, 2026-12-01). It reads as "where", not "how far", so the
     marker is a fixed short length rather than a bar that fills. It ends at
     the green tab, tucked a little under it, so the last photo's marker
     still shows. -->
<script lang="ts">
  let {
    at,
    end = 0,
    under = false,
  }: {
    /** Where, from 0 (the first photo) to 1 (the last); null hides it. */
    at: number | null;
    /** How far from the right edge it stops, px (lineEnd in edgetab.ts). */
    end?: number;
    /** Along the bottom edge of the element it is placed in (the photo
     *  view's header), instead of the stage's top. */
    under?: boolean;
  } = $props();
</script>

{#if at !== null}
  <div class="line" class:under style:right="{end}px" aria-hidden="true">
    <span class="marker" style:--at={Math.min(1, Math.max(0, at))}></span>
  </div>
{/if}

<style>
  /* The stage's top edge, below the top bar (whose tabs hang over it). */
  .line {
    position: fixed;
    top: calc(var(--bar-h) + env(safe-area-inset-top));
    left: 280px; /* the folder column */
    right: 0;
    height: 2px;
    z-index: 1;
    background: rgb(0 0 0 / 0.08); /* the track: faint on the gray surround */
    pointer-events: none;
  }
  .line.under {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: 0; /* behind the Edit tab, which comes after it in the page */
    background: rgb(128 128 128 / 0.18);
  }
  @media (max-width: 720px) {
    .line:not(.under) {
      left: 0;
    }
  }
  .marker {
    --w: 36px;
    position: absolute;
    top: 0;
    bottom: 0;
    width: var(--w);
    left: calc((100% - var(--w)) * var(--at));
    border-radius: 1px;
    background: var(--accent);
    opacity: 0.75;
    transition: left 120ms ease-out;
  }
  @media (prefers-reduced-motion: reduce) {
    .marker {
      transition: none;
    }
  }
</style>
