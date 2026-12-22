<!-- One photo in compare (D-46), zoomed and panned together with the other
     pane: both share a `focus` (a scale and the spot at the middle, as
     fractions of the photo; lib/zoom.ts), so the same spot of two frames
     sits side by side whatever their shapes.

     A pinch zooms, a drag moves (when zoomed), Ctrl and the wheel zoom at
     the cursor; a tap without moving is reported (it chooses the pane).
     Like the loupe, the grid thumbnail shows first, then the preview, then
     the full-size picture once zoomed. -->
<script lang="ts">
  import { thumbUrl, type Photo } from '../lib/api';
  import {
    actualScale,
    focusOf,
    pan,
    rect,
    viewFor,
    zoomAt,
    FITTED,
    SNAP,
    type Focus,
    type Rect,
    type Size,
  } from '../lib/zoom';

  let {
    photo,
    focus = $bindable(FITTED),
    actual = $bindable(null),
    chosen = false,
    ontap = () => {},
  }: {
    photo: Photo;
    /** Shared with the other pane. */
    focus?: Focus;
    /** Out: this photo's 100%, as a scale, once its full size is known. */
    actual?: number | null;
    /** The pane the cull keys act on: it wears a ring. */
    chosen?: boolean;
    ontap?: () => void;
  } = $props();

  let el = $state<HTMLDivElement>();
  let boxW = $state(0);
  let boxH = $state(0);
  const box = $derived<Size>({ w: boxW, h: boxH });
  let pic = $state<Size | null>(null);
  let full = $state<Size | null>(null);
  let sharp = $state(false);
  let fullShown = $state(false);
  let wantFull = $state(false);

  const view = $derived(pic ? viewFor(focus, box, pic) : null);
  const placed = $derived<Rect | null>(view && pic ? rect(view, box, pic) : null);
  const maxScale = $derived(actual ? Math.max(2, actual * 2) : 8);

  $effect(() => {
    actual = pic && full ? actualScale(box, pic, full, window.devicePixelRatio || 1) : null;
  });
  // Zoomed in, from either pane: fetch the full size.
  $effect(() => {
    if (focus.scale > 1) wantFull = true;
  });
  // A new photo in this pane starts over (the shared zoom stays).
  $effect(() => {
    void photo.id;
    pic = null;
    full = null;
    sharp = false;
    fullShown = false;
  });

  function place(r: Rect | null): string {
    return r ? `left:${r.x}px;top:${r.y}px;width:${r.w}px;height:${r.h}px` : '';
  }

  function local(x: number, y: number) {
    const b = el?.getBoundingClientRect();
    return b ? { x: x - b.left, y: y - b.top } : { x, y };
  }

  /** Zoom this pane to `scale` at `at`; the other follows. */
  export function zoomTo(scale: number, at?: { x: number; y: number }) {
    if (!pic || !view) return;
    const v = zoomAt(view, Math.min(scale, maxScale), at ?? { x: box.w / 2, y: box.h / 2 }, box, pic);
    focus = v.scale > 1 ? focusOf(v, box, pic) : FITTED;
  }

  /** Z: 100% at `at`, or back to fitted. False when the full size is not
   *  known yet (the caller asks again once it is). */
  export function toggle(at?: { x: number; y: number }): boolean {
    if (focus.scale > 1) {
      focus = FITTED;
      return true;
    }
    wantFull = true;
    if (!actual) return false;
    zoomTo(Math.max(actual, 2), at);
    return true;
  }

  /** The mouse position in this pane, for Z. */
  export function mouse(): { x: number; y: number } | undefined {
    return lastMouse ?? undefined;
  }
  let lastMouse: { x: number; y: number } | null = null;

  // --- gestures ---------------------------------------------------------------

  const TAP = 10;
  const pointers = new Map<number, { x: number; y: number }>();
  let start: { x: number; y: number } | null = null;
  let moved = false;
  let pinch: { dist: number; mid: { x: number; y: number } } | null = null;

  function down(e: PointerEvent) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pointers.size === 1) {
      start = { x: e.clientX, y: e.clientY };
      moved = false;
    } else {
      start = null;
      const [a, b] = [...pointers.values()];
      pinch = { dist: Math.hypot(a.x - b.x, a.y - b.y), mid: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 } };
    }
  }

  function move(e: PointerEvent) {
    if (e.pointerType === 'mouse') lastMouse = local(e.clientX, e.clientY);
    const was = pointers.get(e.pointerId);
    if (!was || !pic || !view) return;
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pinch && pointers.size >= 2) {
      const [a, b] = [...pointers.values()];
      const dist = Math.hypot(a.x - b.x, a.y - b.y);
      const mid = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
      if (pinch.dist > 0) {
        let v = zoomAt(view, Math.min(view.scale * (dist / pinch.dist), maxScale), local(mid.x, mid.y), box, pic);
        if (v.scale > 1) v = pan(v, mid.x - pinch.mid.x, mid.y - pinch.mid.y, box, pic);
        focus = v.scale > 1 ? focusOf(v, box, pic) : FITTED;
      }
      pinch = { dist, mid };
    } else if (pointers.size === 1) {
      if (start && Math.hypot(e.clientX - start.x, e.clientY - start.y) > TAP) moved = true;
      if (focus.scale > 1) focus = focusOf(pan(view, e.clientX - was.x, e.clientY - was.y, box, pic), box, pic);
    }
  }

  function up(e: PointerEvent) {
    if (!pointers.delete(e.pointerId)) return;
    if (pinch) {
      if (pointers.size < 2) pinch = null;
      if (focus.scale < SNAP) focus = FITTED;
      return;
    }
    if (start && !moved) ontap();
    start = null;
  }

  function cancel(e: PointerEvent) {
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
    start = null;
  }

  // Ctrl and the wheel (a trackpad pinch). Not passive, so the page does
  // not zoom instead.
  $effect(() => {
    const node = el;
    if (!node) return;
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      zoomTo(focus.scale * Math.exp(-e.deltaY * 0.01), local(e.clientX, e.clientY));
    };
    node.addEventListener('wheel', wheel, { passive: false });
    return () => node.removeEventListener('wheel', wheel);
  });
</script>

<div
  class="pane"
  class:chosen
  class:zoomed={focus.scale > 1}
  bind:this={el}
  bind:clientWidth={boxW}
  bind:clientHeight={boxH}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={cancel}
  onpointerleave={(e) => {
    if (e.pointerType === 'mouse') lastMouse = null;
  }}
  role="img"
  aria-label={photo.name}
>
  {#key photo.id}
    <img
      class="picture"
      class:placed
      style={place(placed)}
      src={thumbUrl(photo, 'g')}
      alt=""
      draggable="false"
      onload={(e) => {
        const img = e.currentTarget as HTMLImageElement;
        if (!pic && img.naturalWidth > 0) pic = { w: img.naturalWidth, h: img.naturalHeight };
      }}
    />
    <img
      class="picture sharp"
      class:placed
      class:shown={sharp}
      style={place(placed)}
      src={thumbUrl(photo, 'p')}
      alt=""
      draggable="false"
      onload={() => (sharp = true)}
    />
    {#if wantFull}
      <img
        class="picture sharp"
        class:placed
        class:shown={fullShown}
        style={place(placed)}
        src={thumbUrl(photo, 'f')}
        alt=""
        draggable="false"
        onload={(e) => {
          const img = e.currentTarget as HTMLImageElement;
          full = { w: img.naturalWidth, h: img.naturalHeight };
          fullShown = true;
        }}
      />
    {/if}
  {/key}
</div>

<style>
  .pane {
    position: relative;
    overflow: hidden;
    min-width: 0;
    min-height: 0;
    touch-action: none;
    user-select: none;
    border-radius: 6px;
  }
  /* The pane the keys act on: a ring inside it, as the grid's current cell. */
  .pane.chosen::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 1;
    border-radius: inherit;
    pointer-events: none;
    box-shadow:
      inset 0 0 0 3px var(--accent),
      inset 0 0 0 4px rgb(255 255 255 / 0.85);
  }
  .pane.zoomed {
    cursor: grab;
  }
  .picture {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    max-width: none;
    pointer-events: none;
  }
  .picture.placed {
    inset: auto;
  }
  .sharp {
    opacity: 0;
  }
  .sharp.shown {
    opacity: 1;
  }
</style>
