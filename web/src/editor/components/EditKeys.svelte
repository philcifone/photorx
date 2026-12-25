<!-- Edit mode's keys in the top bar: Undo and Redo, in photoRx's icon
     buttons. While a mask is worked on, glitchRx's bar for it: "Mask" (or
     "Copies", for a Collage's), and a key to hold for the original, since
     holding the photo paints. Otherwise
     the photo itself is held (ZoomStage), or the \ key. -->
<script lang="ts">
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import SquareSplitHorizontal from '@lucide/svelte/icons/square-split-horizontal';
  import { app } from '../lib/app.svelte';
</script>

{#if app.maskTarget || app.placing}
  <span class="kind" role="status">{app.placing ? 'Copies' : 'Mask'}</span>
  <button
    class="icon-btn flat compare"
    class:on={app.comparing}
    onpointerdown={(e) => {
      e.currentTarget.setPointerCapture(e.pointerId);
      app.compare(true);
    }}
    onpointerup={() => app.compare(false)}
    onpointercancel={() => app.compare(false)}
    onlostpointercapture={() => app.compare(false)}
    oncontextmenu={(e) => e.preventDefault()}
    title="Hold to see the original (or hold the \ key)"
    aria-label="Hold to see the original"
  >
    <!-- The disc that fills while held: a circle centered on the icon,
         whatever shape the button's touch area is. -->
    <span class="disc"><SquareSplitHorizontal size={20} strokeWidth={1.75} /></span>
  </button>
{/if}
<button class="icon-btn flat" onclick={() => app.undo()} disabled={!app.canUndo} title="Undo (Ctrl+Z)" aria-label="Undo">
  <Undo2 size={20} strokeWidth={1.75} />
</button>
<button class="icon-btn flat" onclick={() => app.redo()} disabled={!app.canRedo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo">
  <Redo2 size={20} strokeWidth={1.75} />
</button>

<style>
  .kind {
    flex: none;
    /* A caption, as the panel's (.section-label), and as bright as a name. */
    font-size: 0.85rem;
    font-weight: 500;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    padding: 0 4px 0 8px;
  }

  /* Held, its disc fills at once: one change, no fades (as glitchRx's, where
     a dim and a fade together showed the icon twice on iOS). */
  .compare,
  .compare:active:not(:disabled) {
    opacity: 1;
    transition: none;
    touch-action: none;
    -webkit-touch-callout: none;
  }

  .disc {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
  }

  .compare.on .disc {
    background: var(--accent);
    color: var(--accent-fg);
  }

  /* No room for the word beside the folder's tab; the panel says it too. */
  @media (max-width: 389px) {
    .kind {
      display: none;
    }
  }
</style>
