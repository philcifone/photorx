<!-- RX-UI: a strip of film, three frames long: the strip's mark. Lucide's film is
     one frame. Takes Lucide's size and strokeWidth, as rx-ui's EaselMark does. -->
<script lang="ts">
  let { size = 20, strokeWidth = 1.75 }: { size?: number | string; strokeWidth?: number | string } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"><rect width="20" height="16" x="2" y="4" rx="2" /><path d="M2 8h20M2 16h20M8.67 4v16M15.33 4v16M5.33 4v4M12 4v4M18.67 4v4M5.33 16v4M12 16v4M18.67 16v4" /></svg>
