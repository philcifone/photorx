<!-- The drawing of a tab that comes out from behind the strip's top edge: the add
     tab's shape and shading (editor's EdgeTab) on its side. It goes inside the tab
     itself (class `tab`), which sets its size, its color (`--face`) and its light. -->
<script lang="ts">
  let { id, w, h, top = 0 }: {
    /** Names its gradients, so it must be the only one on the page. */
    id: string;
    w: number;
    h: number;
    /** How far its top has given, pressed. */
    top?: number;
  } = $props();

  // One curve whatever its size: 23 across on a tab 32 high.
  const k = $derived(h / 32);
  const outline = $derived(
    `M 0 ${h} C ${12.6 * k} ${h} ${10.4 * k} ${top} ${23 * k} ${top} L ${w - 23 * k} ${top} C ${w - 10.4 * k} ${top} ${w - 12.6 * k} ${h} ${w} ${h} Z`,
  );
</script>

<svg viewBox="0 0 {w} {h}" aria-hidden="true">
  <defs>
    <linearGradient id="{id}-dome" x1="0" x2="0" y1="0" y2="1">
      <stop offset="0" class="up-top" />
      <stop offset="0.5" class="no-light" />
      <stop offset="0.5" class="no-shade" />
      <stop offset="1" class="up-foot" />
    </linearGradient>
    <linearGradient id="{id}-lit" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2={h - 6}>
      <stop offset="0" class="lit-top" />
      <stop offset="1" class="no-light" />
    </linearGradient>
    <clipPath id="{id}-clip"><path d={outline} /></clipPath>
  </defs>
  <path class="face" d={outline} />
  <path fill="url(#{id}-dome)" d={outline} />
  <path fill="none" stroke="url(#{id}-lit)" stroke-width="2" clip-path="url(#{id}-clip)" d={outline} />
</svg>

<style>
  svg {
    position: absolute;
    inset: 0;
  }
  .face {
    fill: var(--face, var(--accent));
  }
</style>
