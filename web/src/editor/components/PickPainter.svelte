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
  import { onMount } from 'svelte';
  import Magnifier from 'rx-ui/Magnifier.svelte';
  import { app } from '../lib/app.svelte';

  type Box = { x: number; y: number; w: number; h: number };
  let {
    rect,
    stage,
    label,
    onpick,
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
  function take() {
    if (at) onpick((at.x - rect.x) / rect.w, (at.y - rect.y) / rect.h);
  }

  export function down(e: PointerEvent) {
    held = true;
    look(e);
  }
  export function move(e: PointerEvent) {
    look(e);
  }
  export function up(e: PointerEvent) {
    if (!held) return;
    held = false;
    look(e);
    take();
  }
  /** A second finger came down, to zoom: nothing is picked. */
  export function cancel() {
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
  <Magnifier {at} {stage} {beside} from={root?.parentElement} times={TIMES} pixels rev={[app.imageUrl, app.patch]} />
</div>

<style>
  .pipette {
    position: absolute;
    inset: 0;
    outline: none;
    pointer-events: none;
  }
</style>
