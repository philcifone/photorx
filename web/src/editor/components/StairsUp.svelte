<!--
  Up the stairs: a step to a place above. Lucide Lab's stairs-arrow-up-right
  (ISC), which the Lucide package leaves out. Takes Lucide's size and
  strokeWidth, so it stands among Lucide's icons.
-->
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
  aria-hidden="true"><path d="m3 11 9-9" /><path d="M8 2h4v4" /><path d="M2 20h5v-5h5v-5h5V5h5" /></svg>
