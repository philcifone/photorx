<!-- The position line (0.4.0; option C, Phil, 2026-12-01): a short marker
     sliding along a faint track across the top, showing where you are
     between the first and last photo shown. Position only: not picks, not
     progress through decisions. In the grid it follows the scroll; in the
     photo view, the open photo. It reads as "where", not "how far", so the
     marker is a fixed short length rather than a bar that fills. -->
<script lang="ts">
  let {
    at,
    loupe = false,
  }: {
    /** Where, from 0 (the first photo) to 1 (the last); null hides it. */
    at: number | null;
    /** Over the photo view: along the very top of the screen. */
    loupe?: boolean;
  } = $props();
</script>

{#if at !== null}
  <div class="line" class:loupe aria-hidden="true">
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
  .line.loupe {
    top: env(safe-area-inset-top);
    left: 0;
    z-index: 11; /* over the photo view */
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
