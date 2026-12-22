<script lang="ts">
  // The gray-point picker's loupe (D-62, Phil, 2026-12-04): a circle that
  // magnifies the picture under it, crosshairs meeting on the pixel that
  // is read. It appears in the middle of the picture when the pipette is
  // pressed; drag it (the handle at its foot says so) onto something that
  // should be neutral grey, then press the check at its top right. A
  // finger never has to land on the exact pixel, as a plain tap would.
  //
  // The magnified pixels are the sharpest picture showing at that spot:
  // the full-resolution patch where there is one (zoomed in, or settled
  // at fit), else the preview, drawn as a background scaled up with
  // hard pixel edges. Where the loupe sits is kept as shares of the
  // picture, so a pan or zoom under it keeps it on the same spot.
  //
  // photoRx, D-67: the Hue EQ and Neutrals EQ color picker uses it too, with its own
  // words and its own use for the spot (`onpick`); Escape puts it away.
  import Check from '@lucide/svelte/icons/check';
  import Move from '@lucide/svelte/icons/move';
  import { onMount } from 'svelte';
  import { app } from '../lib/app.svelte';

  interface Props {
    /** The element holding the stage's pictures (`.picture`). */
    host: HTMLElement;
    /** What to do with the spot, in shares of the picture as shown. */
    onpick: (x: number, y: number) => void;
    /** Escape: put the loupe away. */
    oncancel?: () => void;
    /** What the loupe is for, for a screen reader. */
    label?: string;
    /** The check's words. */
    use?: string;
  }
  let {
    host,
    onpick,
    oncancel,
    label = 'Gray point: drag onto something neutral grey, then press the check',
    use = 'Use this spot as grey',
  }: Props = $props();

  /** The circle's size, and how much it magnifies, in screen pixels. */
  const SIZE = 132;
  const ZOOM = 8;

  /** The spot read, as shares of the picture as shown. */
  let at = $state({ x: 0.5, y: 0.5 });
  /** Re-measured on every move and whenever the view changes. */
  let frame = $state(0);

  /** The base picture's box on screen, relative to the host. */
  function pictureBox(): DOMRect | null {
    const img = host.querySelector<HTMLImageElement>('img.picture:not(.patch)');
    return img ? img.getBoundingClientRect() : null;
  }

  // Start in the middle of what is visible of the picture (all of it at
  // fit; the part on screen when zoomed in).
  onMount(() => {
    const p = pictureBox();
    const h = host.getBoundingClientRect();
    if (p) {
      const l = Math.max(p.left, h.left);
      const r = Math.min(p.right, h.right);
      const t = Math.max(p.top, h.top);
      const b = Math.min(p.bottom, h.bottom);
      at = { x: ((l + r) / 2 - p.left) / p.width, y: ((t + b) / 2 - p.top) / p.height };
    }
  });

  /** Where the loupe is on screen, and what it shows there. */
  const view = $derived.by(() => {
    // Depend on what moves the picture under the loupe.
    void frame;
    void app.view;
    void app.box;
    void app.patch;
    void app.imageUrl;
    const p = pictureBox();
    if (!p) return null;
    const h = host.getBoundingClientRect();
    const sx = p.left + at.x * p.width;
    const sy = p.top + at.y * p.height;
    // The sharpest picture under the spot: the patch if it covers it.
    let src: { url: string; box: DOMRect; w: number; h: number } | null = null;
    for (const img of host.querySelectorAll<HTMLImageElement>('img.picture')) {
      const b = img.getBoundingClientRect();
      if (!img.naturalWidth || sx < b.left || sx > b.right || sy < b.top || sy > b.bottom) continue;
      // Later images lie on top (the patch over the preview).
      src = { url: img.src, box: b, w: img.naturalWidth, h: img.naturalHeight };
    }
    if (!src) return null;
    // The pixel under the crosshairs, in that image's own pixels.
    const px = Math.floor(((sx - src.box.left) / src.box.width) * src.w);
    const py = Math.floor(((sy - src.box.top) / src.box.height) * src.h);
    return {
      left: sx - h.left,
      top: sy - h.top,
      url: src.url,
      size: `${src.w * ZOOM}px ${src.h * ZOOM}px`,
      // That pixel's middle at the circle's middle.
      pos: `${SIZE / 2 - (px + 0.5) * ZOOM}px ${SIZE / 2 - (py + 0.5) * ZOOM}px`,
    };
  });

  let drag: { id: number; x: number; y: number; from: { x: number; y: number } } | null = null;

  function down(e: PointerEvent) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, from: { ...at } };
  }

  function move(e: PointerEvent) {
    if (!drag || e.pointerId !== drag.id) return;
    const p = pictureBox();
    if (!p) return;
    const clamp = (v: number) => Math.min(1, Math.max(0, v));
    at = {
      x: clamp(drag.from.x + (e.clientX - drag.x) / p.width),
      y: clamp(drag.from.y + (e.clientY - drag.y) / p.height),
    };
    frame++;
  }

  function up(e: PointerEvent) {
    if (drag && e.pointerId === drag.id) drag = null;
  }

  /** Arrow keys nudge it a pixel of the screen (Shift: ten). */
  function key(e: KeyboardEvent) {
    const p = pictureBox();
    if (!p) return;
    const by = e.shiftKey ? 10 : 1;
    const d = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (d) {
      e.preventDefault();
      e.stopPropagation();
      at = { x: Math.min(1, Math.max(0, at.x + d[0] / p.width)), y: Math.min(1, Math.max(0, at.y + d[1] / p.height)) };
      frame++;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      e.stopPropagation();
      submit();
    } else if (e.key === 'Escape' && oncancel) {
      e.preventDefault();
      e.stopPropagation();
      oncancel();
    }
  }

  function submit() {
    onpick(at.x, at.y);
  }
</script>

<svelte:window onresize={() => frame++} />

{#if view}
  <div
    class="loupe"
    style:left="{view.left}px"
    style:top="{view.top}px"
    style:--size="{SIZE}px"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onkeydown={key}
    role="slider"
    tabindex="0"
    aria-label={label}
    aria-valuetext="{Math.round(at.x * 100)}% across, {Math.round(at.y * 100)}% down"
    aria-valuenow={Math.round(at.x * 100)}
  >
    <div
      class="lens"
      style:background-image="url({view.url})"
      style:background-size={view.size}
      style:background-position={view.pos}
    >
      <span class="hair h"></span>
      <span class="hair v"></span>
      <span class="pixel" style:width="{ZOOM}px" style:height="{ZOOM}px"></span>
    </div>
    <span class="handle" aria-hidden="true"><Move size={16} strokeWidth={1.75} /></span>
    <button
      class="ok"
      onpointerdown={(e) => e.stopPropagation()}
      onclick={submit}
      title={use}
      aria-label={use}
    >
      <Check size={18} strokeWidth={2.25} />
    </button>
  </div>
{/if}

<style>
  /* Centered on the spot read. */
  .loupe {
    position: absolute;
    width: var(--size);
    height: var(--size);
    margin: calc(var(--size) / -2) 0 0 calc(var(--size) / -2);
    z-index: 4;
    touch-action: none;
    cursor: grab;
  }

  .loupe:active {
    cursor: grabbing;
  }

  .lens {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    overflow: hidden;
    background-color: var(--stage);
    background-repeat: no-repeat;
    image-rendering: pixelated;
    border: 3px solid #fff;
    box-shadow:
      0 0 0 1px rgb(0 0 0 / 0.35),
      0 6px 18px rgb(0 0 0 / 0.35);
  }

  /* Crosshairs with a gap at the middle, so the pixel itself shows. */
  .hair {
    position: absolute;
    background: rgb(255 255 255 / 0.85);
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.3);
  }

  .hair.h {
    left: 0;
    right: 0;
    top: 50%;
    height: 1px;
    mask: linear-gradient(to right, #000 calc(50% - 10px), transparent calc(50% - 10px) calc(50% + 10px), #000 calc(50% + 10px));
  }

  .hair.v {
    top: 0;
    bottom: 0;
    left: 50%;
    width: 1px;
    mask: linear-gradient(to bottom, #000 calc(50% - 10px), transparent calc(50% - 10px) calc(50% + 10px), #000 calc(50% + 10px));
  }

  /* The pixel read, outlined. */
  .pixel {
    position: absolute;
    left: 50%;
    top: 50%;
    translate: -50% -50%;
    outline: 1px solid #fff;
    box-shadow: 0 0 0 2px rgb(0 0 0 / 0.45);
  }

  /* The drag handle at the circle's foot. */
  .handle {
    position: absolute;
    left: 50%;
    bottom: -14px;
    translate: -50% 0;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--glass);
    color: #fff;
    box-shadow: 0 2px 6px rgb(0 0 0 / 0.3);
  }

  /* The check at its top right. */
  .ok {
    position: absolute;
    right: -10px;
    top: -10px;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    padding: 0;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent, #fff);
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.35);
  }
</style>
