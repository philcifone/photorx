<script lang="ts">
  // The pipette on the stage: Raw's gray point, and the colors and zones of
  // Hue EQ, Neutrals EQ and Zone EQ. As with the mask and spot painters, the
  // stage owns the gestures (two fingers pinch and pan) and hands this one the
  // one-finger ones.
  //
  // A finger goes down anywhere and slides: the magnifier shows the pixel under
  // it, its color round the rim, and lifting takes it. A mouse sees the same
  // beside the pointer as it moves, and a click takes it. By keyboard, the
  // arrows move the point, Enter takes it. Escape puts the pipette away, and so
  // does its own key.
  //
  // With `drag` (Print, Gray Mix) it does not pick and go: a press finds the
  // dot for the spot, and dragging up or down moves that dot, for as long as
  // the pipette is out. Nothing is magnified, so the change shows.
  import { onMount } from 'svelte';
  import Magnifier from 'rx-ui/Magnifier.svelte';
  import { app } from '../lib/app.svelte';

  type Box = { x: number; y: number; w: number; h: number };
  let {
    rect,
    stage,
    label,
    onpick,
    drag,
    oncancel,
    cursor = $bindable('crosshair'),
  }: {
    /** Where the picture shown sits on the stage. */
    rect: Box;
    stage: { w: number; h: number };
    /** What is being picked, for a screen reader. */
    label: string;
    /** The spot, in shares of the picture shown. */
    onpick: (x: number, y: number) => void;
    /** Drag from a spot instead: what to do, and what the spot is called. */
    drag?: { start: (x: number, y: number) => void; by: (up: number) => void; end: () => void; said: string };
    oncancel: () => void;
    cursor?: string;
  } = $props();

  const TIMES = 7;
  let root = $state<HTMLDivElement>();
  let at = $state.raw<{ x: number; y: number } | null>(null);
  let beside = $state(false);
  /** A press is under way: only its lift picks. */
  let held = false;

  function look(e: PointerEvent) {
    const b = root!.getBoundingClientRect();
    beside = e.pointerType === 'mouse';
    at = onPhoto({ x: e.clientX - b.left, y: e.clientY - b.top });
  }
  /** Kept to the photo, a hair inside, so there is always a pixel. */
  const onPhoto = (p: { x: number; y: number }) => ({
    x: Math.min(rect.x + rect.w - 0.5, Math.max(rect.x + 0.5, p.x)),
    y: Math.min(rect.y + rect.h - 0.5, Math.max(rect.y + 0.5, p.y)),
  });
  const share = (p: { x: number; y: number }): [number, number] => [(p.x - rect.x) / rect.w, (p.y - rect.y) / rect.h];
  function take() {
    if (at && !drag) onpick(...share(at));
    else if (at) {
      drag!.start(...share(at));
      drag!.end();
    }
  }

  $effect(() => {
    cursor = drag ? 'ns-resize' : 'crosshair';
  });
  /** Where a drag began, on the page. */
  let from = 0;

  export function down(e: PointerEvent) {
    held = true;
    look(e);
    from = e.clientY;
    if (drag && at) drag.start(...share(at));
  }
  export function move(e: PointerEvent) {
    if (drag) {
      if (held) drag.by(from - e.clientY);
      return;
    }
    look(e);
  }
  export function up(e: PointerEvent) {
    if (!held) return;
    held = false;
    if (drag) return drag.end();
    look(e);
    take();
  }
  /** A second finger came down, to zoom: nothing is picked. */
  export function cancel() {
    if (held) drag?.end();
    held = false;
    at = null;
  }
  export function leave() {
    if (!held) at = null;
  }

  // The keys come here while the pipette is out, before the editor's own.
  onMount(() => root?.focus({ preventScroll: true }));
  function key(e: KeyboardEvent) {
    const by = e.shiftKey ? 10 : 1;
    const step = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (step) {
      const from = at ?? { x: stage.w / 2, y: stage.h / 2 };
      beside = true;
      at = onPhoto({ x: from.x + step[0], y: from.y + step[1] });
    } else if (e.key === 'Enter' && at) take();
    else if (e.key === 'Escape') oncancel();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  const spoken = $derived(
    at ? `${Math.round((100 * (at.x - rect.x)) / rect.w)}% across, ${Math.round((100 * (at.y - rect.y)) / rect.h)}% down` : 'No spot yet',
  );
</script>

<div
  class="pipette"
  bind:this={root}
  onkeydown={key}
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuenow={at ? Math.round((100 * (at.x - rect.x)) / rect.w) : 0}
  aria-valuetext={spoken}
>
  {#if drag}
    {#if at && drag.said}
      <b class="spot" style:left="{at.x}px" style:top="{at.y}px"><span>{drag.said}</span></b>
    {/if}
  {:else}
  <Magnifier {at} {stage} {beside} from={root?.parentElement} times={TIMES} pixels rev={[app.imageUrl, app.patch]} />
  {/if}
</div>

<style>
  .pipette {
    position: absolute;
    inset: 0;
    outline: none;
    pointer-events: none;
  }

  /* The spot a drag started from: a ring, and its name above the finger. */
  .spot {
    position: absolute;
    width: 18px;
    height: 18px;
    margin: -9px 0 0 -9px;
    border: 2px solid #fff;
    border-radius: 50%;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5);
  }

  .spot span {
    position: absolute;
    left: 50%;
    bottom: 34px;
    transform: translateX(-50%);
    padding: 3px 9px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.72);
    color: #fff;
    font-size: 0.8rem;
    font-weight: 500;
    white-space: nowrap;
  }
</style>
