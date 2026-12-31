<!-- The top bar's keys while a layout is open: its strip, shown or not, and Undo. -->
<script lang="ts">
  import Redo2 from '@lucide/svelte/icons/redo-2';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import FilmKey from '../components/FilmKey.svelte';
  import { layouts } from './layouts.svelte';
</script>

{#if layouts.open}<FilmKey n={layouts.slots.length} on={layouts.film} says={layouts.film ? 'Hide the strip' : 'Show the strip'} onclick={layouts.toggleFilm} />{/if}
<button class="icon-btn flat" disabled={!layouts.canUndo} onclick={layouts.undo} title="Undo (Ctrl+Z)" aria-label="Undo"><Undo2 size={20} strokeWidth={1.75} /></button>
<button class="icon-btn flat" disabled={!layouts.canRedo} onclick={layouts.redo} title="Redo (Ctrl+Shift+Z)" aria-label="Redo"><Redo2 size={20} strokeWidth={1.75} /></button>
