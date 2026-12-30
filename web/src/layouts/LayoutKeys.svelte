<!-- The top bar's keys while a layout is open. -->
<script lang="ts">
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { layouts } from './layouts.svelte';
</script>

<button class="icon-btn flat" disabled={!layouts.page.items.some((i) => i.kind === 'photo')} onclick={() => layouts.arrange()} title="Arrange the photos. Press again for another way" aria-label="Arrange the photos"><LayoutGrid size={20} strokeWidth={1.75} /></button>
<button class="icon-btn flat" disabled={!layouts.canUndo} onclick={layouts.undo} title="Undo (Ctrl+Z)" aria-label="Undo"><Undo2 size={20} strokeWidth={1.75} /></button>
<button class="icon-btn flat" disabled={!layouts.canRedo} onclick={layouts.redo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo"><Redo2 size={20} strokeWidth={1.75} /></button>
