<!-- The X on a photo of a strip that is in hand: it takes that one off. In the grid's
     strip the whole photo does that, and wears only its looks (PhotoWell's .x). -->
<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  let { says, onclick }: { says: string; onclick: () => void } = $props();
</script>

<button class="x" title={says} aria-label={says} {onclick}><X size={11} strokeWidth={2.5} /></button>
