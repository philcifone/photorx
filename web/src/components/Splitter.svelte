<!-- The divider at a side panel's edge: drag it to make the panel wider or
     narrower, or use the arrow keys on it; double-click to reset. It lies
     inside the panel, along the edge that faces the photos: a grab area over
     the hairline, and a green line while held or focused. The panel must be
     positioned, and hides it on a phone. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { clampWidth, savedWidth, saveWidth, type Panel } from '../lib/panelwidth';

  interface Props {
    panel: Panel;
    /** The panel's edge it is on. */
    edge: 'left' | 'right';
    label: string;
    /** Out: the panel's width, px. */
    width: number;
    /** Out: being dragged. */
    held?: boolean;
  }
  let { panel, edge, label, width = $bindable(), held = $bindable(false) }: Props = $props();

  let innerWidth = $state(window.innerWidth);
  // What was chosen: a smaller window narrows the panel only while it is small.
  let chosen = $state(untrack(() => savedWidth(panel)));
  $effect.pre(() => {
    width = clampWidth(panel, chosen, innerWidth);
  });

  let from: { x: number; w: number } | null = null;
  const out = $derived(edge === 'right' ? 1 : -1); // the way that widens it

  function set(w: number) {
    chosen = clampWidth(panel, w, innerWidth);
  }
  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    from = { x: e.clientX, w: width };
    held = true;
  }
  function move(e: PointerEvent) {
    if (from) set(from.w + (e.clientX - from.x) * out);
  }
  function up() {
    if (!from) return;
    from = null;
    held = false;
    saveWidth(panel, chosen);
  }
  function key(e: KeyboardEvent) {
    const step = (e.shiftKey ? 64 : 16) * out;
    if (e.key === 'ArrowRight') set(width + step);
    else if (e.key === 'ArrowLeft') set(width - step);
    else if (e.key === 'Home') set(panel.start);
    else return;
    // Its own: not the grid's or the photo's next and previous.
    e.preventDefault();
    e.stopPropagation();
    saveWidth(panel, chosen);
  }
</script>

<svelte:window bind:innerWidth />

<!-- A focusable separator with a value is ARIA's resizable splitter, which
     the checker does not count as interactive. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={['splitter', edge, { on: held }]}
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  aria-valuenow={width}
  aria-valuemin={panel.min}
  aria-valuemax={panel.max}
  tabindex="0"
  title="Drag to resize; double-click to reset"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  ondblclick={() => {
    set(panel.start);
    saveWidth(panel, chosen);
  }}
  onkeydown={key}
></div>

<style>
  .splitter {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 7px;
    z-index: 5;
    cursor: col-resize;
    touch-action: none;
    outline: none; /* the green line says it has the focus */
  }
  .left {
    left: 0;
  }
  .right {
    right: 0;
  }
  .splitter::after {
    content: '';
    position: absolute;
    inset: 0 auto 0 0;
    width: 2px;
    background: var(--accent);
    opacity: 0;
    transition: opacity 0.15s ease;
  }
  .right::after {
    inset: 0 0 0 auto;
  }
  .splitter.on::after,
  .splitter:focus-visible::after {
    opacity: 1;
  }
  @media (hover: hover) {
    .splitter:not(.on):not(:focus-visible):hover::after {
      opacity: 0.5;
    }
  }
</style>
