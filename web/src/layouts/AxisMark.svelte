<!-- Across and up: the two sides a page is measured by. Takes Lucide's size and
     strokeWidth, as rx-ui's EaselMark does. -->
<script lang="ts">
  let { size = 20, strokeWidth = 1.75 }: { size?: number | string; strokeWidth?: number | string } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width={strokeWidth} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"
  ><path d="M5 3v16h16M2 6l3-3 3 3M18 16l3 3-3 3M10 19v-2M15 19v-2M5 14h2M5 9h2" /></svg
>
