<!-- The position line (0.4.0; option C, Phil, 2026-12-01): a short marker
     sliding along a faint track across the top, showing where you are
     between the first and last photo shown. Position only: not picks, not
     progress through decisions. In the grid it follows the scroll, along
     the stage's top edge, under the breadcrumbs; in the photo view it shows the
     open photo, in the same place (Phil, 2026-12-01). It reads as "where", not "how far", so the
     marker is a fixed short length rather than a bar that fills. On
     a page without breadcrumbs it ends at the green tab, tucked a little
     under it, so the last photo's marker still shows. -->
<script lang="ts">
  let {
    at,
    end = 0,
    start = 0,
    wide = false,
  }: {
    /** Where, from 0 (the first photo) to 1 (the last); null hides it. */
    at: number | null;
    /** How far from the right edge it stops, px (lineEnd in edgetab.ts). */
    end?: number;
    /** Where the folder column ends, px from the left (not on a phone). */
    start?: number;
    /** The whole screen's width: no folder column (the photo view). */
    wide?: boolean;
  } = $props();
</script>

{#if at !== null}
  <div class="line" class:wide style:--start="{start}px" style:right="{end}px" aria-hidden="true">
    <span class="marker" style:--at={Math.min(1, Math.max(0, at))}></span>
  </div>
{/if}

<style>
  /* The stage's top edge, below the top bar and its breadcrumbs. */
  .line {
    position: fixed;
    top: calc(var(--head-h) + env(safe-area-inset-top));
    left: var(--start); /* beside the folder column */
    right: 0;
    height: 2px;
    z-index: 1;
    background: rgb(0 0 0 / 0.08); /* the track: faint on the gray surround */
    pointer-events: none;
  }
  .line.wide {
    left: 0;
    background: rgb(128 128 128 / 0.18);
  }
  @media (max-width: 720px) {
    .line {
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
