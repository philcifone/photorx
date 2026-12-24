<!-- Edit mode's keys in the top bar: Undo and Redo, in photoRx's icon
     buttons. glitchRx's bar has a third, hold for the original; here the
     photo itself is held (ZoomStage), or the \ key. -->
<script lang="ts">
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import { app } from '../lib/app.svelte';
</script>

<button class="icon-btn flat" onclick={() => app.undo()} disabled={!app.canUndo} title="Undo (Ctrl+Z)" aria-label="Undo">
  <Undo2 size={20} strokeWidth={1.75} />
</button>
<button class="icon-btn flat" onclick={() => app.redo()} disabled={!app.canRedo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo">
  <Redo2 size={20} strokeWidth={1.75} />
</button>
