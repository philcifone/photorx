<!-- Edit mode's keys in the top bar: hold to see the original, Undo and
     Redo. glitchRx keeps the same three in its top bar (TopBar.svelte, its
     `.tools`); these are photoRx's, in photoRx's icon buttons, with
     glitchRx's compare disc: held, it fills at once, one change and no
     fades (a dim, a fade and a color change overlapped on iOS and showed
     the icon twice, Phil, 2026-11-24 in glitchRx). -->
<script lang="ts">
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import SquareSplitHorizontal from '@lucide/svelte/icons/square-split-horizontal';
  import { app } from '../lib/app.svelte';
</script>

<button
  class="icon-btn flat compare"
  class:on={app.comparing}
  onpointerdown={(e) => {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    app.compare(true);
  }}
  onpointerup={() => app.compare(false)}
  onpointercancel={() => app.compare(false)}
  onlostpointercapture={() => app.compare(false)}
  oncontextmenu={(e) => e.preventDefault()}
  title="Hold to see the original (or hold the \ key)"
  aria-label="Hold to see the original"
>
  <span class="disc"><SquareSplitHorizontal size={20} strokeWidth={1.75} /></span>
</button>
<button class="icon-btn flat" onclick={() => app.undo()} disabled={!app.canUndo} title="Undo (Ctrl+Z)" aria-label="Undo">
  <Undo2 size={20} strokeWidth={1.75} />
</button>
<button class="icon-btn flat" onclick={() => app.redo()} disabled={!app.canRedo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo">
  <Redo2 size={20} strokeWidth={1.75} />
</button>

<style>
  .compare,
  .compare:hover {
    background: none;
    touch-action: none;
    -webkit-touch-callout: none;
    -webkit-user-select: none;
    user-select: none;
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
</style>
