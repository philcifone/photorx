<!-- RX-UI: zoom and gestures, from glitchRx's Preview.svelte, drifted. -->
<script lang="ts">
  import { DELAY_MS } from '../../lib/work.svelte';
  // The photo on the stage, at the current zoom, with the gestures on it.
  //
  // photoRx: copied from glitchRx 0.5.0's Preview.svelte (D-56): its zoom,
  // pan and gestures, without pulls, the region band and the messages
  // (the editor shows its own); the mask painter came back in 0.8.0
  // (D-64). Gestures, the same with a finger or the mouse:
  // - a tap on a text or a shape: its card (or, on the canvas, the Canvas tab)
  // - a tap: full view and back (as in Photos), once it is clear the tap
  //   is not the first of two
  // - press and hold: the original, until released
  // - double tap, the zoom button in the Canvas card or Z: fit to 100% and
  //   back
  // - two fingers: pinch to zoom, and pan; ctrl + wheel or a trackpad pinch
  //   zooms too
  // - zoomed in, one finger (or the middle mouse button) pans, so does the
  //   wheel
  // - on the lens (Lens.svelte), one finger moves it
  //
  // Zoomed in, the picture underneath is the preview enlarged (soft), with
  // a sharp patch on top: the visible part cut from the full-resolution
  // render, asked for once the view holds still.
  import { onMount, untrack } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { photoRect } from 'rx-ui/mask';
  import { matrix3d } from 'rx-ui/tilt';
  import { clampView, pan, pinch, placement, spread, wheelZoom, type Point, type Spread, type View } from '../lib/view';
  import MaskPainter from 'rx-ui/MaskPainter.svelte';
  import CollageStage from 'rx-ui/CollageStage.svelte';
  import PaperLayer from 'rx-ui/PaperLayer.svelte';
  import ThingLayer from 'rx-ui/ThingLayer.svelte';
  import ThingStage from 'rx-ui/ThingStage.svelte';
  import ClipMarks from './ClipMarks.svelte';
  import { clipping } from '../lib/clipping.svelte';
  import PickPainter from './PickPainter.svelte';
  import Lens from './Lens.svelte';
  import SpotPainter from './SpotPainter.svelte';

  /** What to show before the first preview arrives (the saved thumbnail). */
  let { fallback, alt }: { fallback: string; alt: string } = $props();
  let box: HTMLDivElement;
  // While a mask is edited (D-64, glitchRx's Preview), one finger works
  // the mask tool instead, and the zoom stays put between strokes; two
  // fingers still pinch and pan.
  // photoRx (0.13.0): or Retouch's spots, which take one finger the same way.
  let painter = $state<ReturnType<typeof MaskPainter> | ReturnType<typeof SpotPainter> | ReturnType<typeof PickPainter>>();
  // (0.18.0) Or a Collage's copies, which take only what lands on them: one
  // finger beside them pans, or holds for the original, and two zoom.
  let copies = $state<ReturnType<typeof CollageStage>>();
  // (0.19.0) So does an open text step's box.
  let words = $state<ReturnType<typeof ThingStage>>();
  const tool = $derived<Pick<ReturnType<typeof MaskPainter>, 'move' | 'up' | 'cancel' | 'leave'> | undefined>(copies ?? words ?? painter);
  // (0.19.0) Or the pipette, whatever else is open.
  const drawing = $derived(app.drawing || !!app.pipette);
  const PICK = {
    gray: 'Gray point: move to something neutral gray, then Enter',
    color: 'Color: move to the color to change, then Enter',
    zone: 'Zone: move to the part to change, then Enter',
    dots: 'Press the photo and drag up or down',
  };
  /** The cursor the painter asks for while masking. */
  let paintCursor = $state('default');

  onMount(() => {
    // Tell the store how big the stage is, so the zoom fits it.
    const ro = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      app.setViewport(Math.round(width), Math.round(height), window.devicePixelRatio || 1);
    });
    ro.observe(box);
    // Listeners that must be able to cancel: Svelte adds wheel listeners as
    // passive. Safari's own pinch events would zoom the whole page.
    const noPageZoom = (e: Event) => e.preventDefault();
    box.addEventListener('wheel', wheel, { passive: false });
    box.addEventListener('gesturestart', noPageZoom);
    box.addEventListener('gesturechange', noPageZoom);
    return () => {
      app.closeLens();
      ro.disconnect();
      box.removeEventListener('wheel', wheel);
      box.removeEventListener('gesturestart', noPageZoom);
      box.removeEventListener('gesturechange', noPageZoom);
    };
  });

  const g = $derived(app.geometry);
  /** Where the picture sits on the stage, in CSS pixels. */
  const rect = $derived(g ? placement(app.view, g) : null);
  /** photoRx: the same for the picture shown, which keeps its own shape until
   *  the render of a new crop, turn or frame replaces it (`rect` is already
   *  the new one's). */
  const shownRect = $derived.by(() => {
    const sg = app.shownGeometry;
    return sg ? placement(clampView(app.view, sg), sg) : null;
  });
  /** The canvas it lies on, drawn here and not by the server. Out of the way
   *  while the original is held up. */
  const paper = $derived(app.comparing ? undefined : app.stagePaper);
  // A text's card opened or closed on a tilted photo: the stage goes level for
  // it, and tilts again after.
  let level = untrack(() => app.unframed && !!app.thingStep);
  $effect(() => {
    const now = app.unframed && !!app.thingStep;
    if (now === level) return;
    level = now;
    untrack(() => app.restage());
  });
  /** The whole photo's place on the stage, reaching past a crop: masks are shares of the photo. */
  const maskRect = $derived(rect && app.maskFrame ? photoRect(rect, app.maskFrame) : rect);
  // Sharpen-in (D-80, options page 8 B): while the first render comes
  // (a raw develops first), the stand-in goes slightly soft after 200 ms
  // (a CSS delay, below), and the render, when it comes, sharpens out of
  // that softness. `waitedLong` keeps a quick open from blurring at all.
  let waitedLong = $state(false);
  $effect(() => {
    if (rect || app.dormant) return;
    waitedLong = false;
    const t = setTimeout(() => (waitedLong = true), DELAY_MS);
    return () => clearTimeout(t);
  });
  const shown = $derived(app.comparing && app.originalUrl ? app.originalUrl : (app.imageUrl ?? app.stored?.url ?? fallback));
  /** The sharp patch to lay on top, if it is current. */
  // photoRx: at fit too, when the preview is soft (a tight crop).
  const patch = $derived(
    !app.zoomed && !app.softAtFit
      ? null
      : app.comparing
        ? app.zoomed
          ? app.originalPatch
          : null
        : app.patch &&
            app.fitsShown(app.patch.place) &&
            (app.patch.rev >= app.imageRevision || app.patch.live) &&
            (!app.standIn || app.patch.rev >= app.standIn.rev)
          ? app.patch
          : null,
  );
  /** Past 100%, photo pixels show as squares rather than blurred. */
  const pixelated = $derived(!!g && app.view.z > g.z100 * 1.01);

  // -------------------------------------------------------------------------
  // Gestures. The stage captures each pointer, so a drag that leaves it
  // still ends here.

  const HOLD_MS = 250; // press this long for the original
  const SLOP = 8; // pixels a tap may wander
  const PAINT_SLOP = 3; // and a finger about to paint: a short stroke is a stroke
  const PAINT_HOLD_MS = 450; // longer, so a slow start still paints
  const DOUBLE_TAP_MS = 300;

  type Gesture =
    | { kind: 'press'; start: Point; timer: number } // a tap, a hold, or the start of a pan
    | { kind: 'wait'; start: Point; timer: number; e: PointerEvent } // mask hidden: a hold, or paint
    | { kind: 'pan'; last: Point }
    | { kind: 'hold' } // showing the original
    | { kind: 'paint' } // the mask painter has it
    | { kind: 'pair' } // two fingers on a Collage's copy
    | { kind: 'pinch'; last: Spread } // the fingers at the last move
    | { kind: 'spent' }; // fingers still down after a pinch: ignored until all lift
  let gesture: Gesture | null = null;
  /** Fingers (or the mouse) down on the stage, in stage pixels. */
  const points = new Map<number, Point>();
  let lastTap: { t: number; p: Point } | null = null;
  let panning = $state(false);

  function onStage(e: PointerEvent | WheelEvent): Point {
    const b = box.getBoundingClientRect();
    return { x: e.clientX - b.left, y: e.clientY - b.top };
  }

  function twoFingers(): Spread {
    const [a, b] = [...points.values()];
    return spread(a, b);
  }

  /** The two fingers down, as a Collage's copies take them. */
  function pairOf(): [[number, number], [number, number]] {
    const [a, b] = [...points.values()];
    return [
      [a.x, a.y],
      [b.x, b.y],
    ];
  }

  /** Whatever one finger was doing stops: a stroke is dropped, the original hides. */
  function stopOne() {
    if (gesture?.kind === 'press' || gesture?.kind === 'wait') clearTimeout(gesture.timer);
    if (gesture?.kind === 'hold') app.compare(false);
    if (gesture?.kind === 'paint') tool?.cancel();
  }

  function down(e: PointerEvent) {
    // photoRx: taps count before the size is known (a dormant raw), so a
    // double tap can zoom it (app.toggleZoom waits for the size); moves
    // need the size, and check for it.
    if ((e.target as HTMLElement).closest('button')) return;
    if (e.pointerType === 'mouse' && e.button !== 0 && e.button !== 1) return;
    // The first finger of a new touch (or the mouse): no other pointer can
    // be down, so any still listed lost their lift on the way (a lift
    // outside the page, a browser gesture). Left in, a stale finger would
    // turn every later touch into a pinch against it.
    if (e.isPrimary && points.size) {
      stopOne();
      points.clear();
      gesture = null;
      panning = false;
    }
    box.setPointerCapture(e.pointerId);
    const p = onStage(e);
    points.set(e.pointerId, p);
    if (points.size === 2) {
      stopOne();
      gesture = copies?.pair(...pairOf()) ? { kind: 'pair' } : { kind: 'pinch', last: twoFingers() };
      return;
    }
    if (points.size > 2) return;
    if (e.button === 1) {
      e.preventDefault(); // no autoscroll
      gesture = { kind: 'pan', last: p };
      panning = true;
    } else if (app.masking && painter && !app.tool.show) {
      // The mask is hidden to look at the picture, so a finger held still
      // shows the original, as anywhere else. Moving or lifting paints.
      const timer = window.setTimeout(() => {
        if (gesture?.kind !== 'wait') return;
        gesture = { kind: 'hold' };
        app.compare(true);
      }, PAINT_HOLD_MS);
      gesture = { kind: 'wait', start: p, timer, e };
    } else if (copies?.down(e) || words?.down(e)) {
      gesture = { kind: 'paint' };
    } else if (drawing && !app.placing) {
      gesture = painter ? { kind: 'paint' } : { kind: 'spent' };
      painter?.down(e);
    } else {
      const timer = window.setTimeout(() => {
        if (gesture?.kind !== 'press') return;
        gesture = { kind: 'hold' };
        app.compare(true);
      }, HOLD_MS);
      gesture = { kind: 'press', start: p, timer };
    }
  }

  function move(e: PointerEvent) {
    if (!points.has(e.pointerId)) {
      // The mouse moving with no button down: the brush outline, the cursor.
      if (drawing) tool?.move(e);
      return;
    }
    const p = onStage(e);
    points.set(e.pointerId, p);
    if (!gesture || !g) return;
    switch (gesture.kind) {
      case 'pair':
        if (points.size >= 2) copies?.pairMove(...pairOf());
        break;
      case 'pinch':
        // Step by step from the last move, not from where the pinch began:
        // past the zoom's limits a pinch reverses at once instead of
        // waiting for the fingers to come back, and a stage resized
        // meanwhile cannot make the picture jump.
        if (points.size >= 2) {
          const now = twoFingers();
          app.setView(pinch(app.view, gesture.last, now, g));
          gesture = { kind: 'pinch', last: now };
        }
        break;
      case 'wait':
        if (Math.hypot(p.x - gesture.start.x, p.y - gesture.start.y) <= PAINT_SLOP) break;
        clearTimeout(gesture.timer);
        painter?.down(gesture.e);
        gesture = { kind: 'paint' };
        painter?.move(e);
        break;
      case 'paint':
        tool?.move(e);
        break;
      case 'press':
        if (Math.hypot(p.x - gesture.start.x, p.y - gesture.start.y) <= SLOP) break;
        clearTimeout(gesture.timer);
        // A drag, not a tap or a hold: it pans (by the whole move so far),
        // unless at fit, where there is nothing to pan.
        if (app.zoomed) {
          panning = true;
          gesture = panBy({ kind: 'pan', last: gesture.start }, p);
        } else {
          gesture = { kind: 'spent' };
        }
        break;
      case 'pan':
        gesture = panBy(gesture, p);
        break;
    }
  }

  function panBy(pan_: { kind: 'pan'; last: Point }, p: Point): Gesture {
    if (g) app.setView(pan(app.view, p.x - pan_.last.x, p.y - pan_.last.y, g));
    return { kind: 'pan', last: p };
  }

  function up(e: PointerEvent) {
    if (!points.has(e.pointerId)) return;
    points.delete(e.pointerId);
    const was = gesture;
    if (was?.kind === 'pair') copies?.pairEnd();
    if (points.size === 0) {
      gesture = null;
      panning = false;
    } else if (was?.kind === 'pinch' || was?.kind === 'pair') {
      gesture = { kind: 'spent' }; // one finger left: wait for it to lift
    }
    // Cancelled by the browser, or the capture lost with the finger still
    // down: no tap, and a stroke is dropped.
    const cancelled = e.type !== 'pointerup';
    if (was?.kind === 'paint') {
      if (cancelled) tool?.cancel();
      else tool?.up(e);
    } else if (was?.kind === 'wait') {
      clearTimeout(was.timer);
      if (!cancelled) {
        painter?.down(was.e);
        painter?.up(e);
      }
    } else if (was?.kind === 'hold') {
      app.compare(false);
    } else if (was?.kind === 'press') {
      clearTimeout(was.timer);
      if (!cancelled) tap(onStage(e));
    }
  }

  /**
   * Two taps close together toggle the zoom about where they landed. One
   * tap alone toggles full view, but only once the second has had its
   * chance not to come, so a double tap never flashes the panels.
   */
  let singleTimer = 0;
  function tap(p: Point) {
    const now = performance.now();
    const near = lastTap && now - lastTap.t < DOUBLE_TAP_MS && Math.hypot(p.x - lastTap.p.x, p.y - lastTap.p.y) < 30;
    lastTap = near ? null : { t: now, p };
    clearTimeout(singleTimer);
    if (near) {
      app.toggleZoom(p);
    } else {
      singleTimer = window.setTimeout(() => {
        lastTap = null;
        // On a text or a shape: that is in hand. With the panels away there is no
        // card to show, so a tap brings them back first.
        if (!app.fullView && shownRect && app.pickThing([p.x - shownRect.x, p.y - shownRect.y], shownRect)) return;
        if (!drawing && !app.cropping && !app.rawing) app.fullView = !app.fullView;
      }, DOUBLE_TAP_MS);
    }
  }

  function wheel(e: WheelEvent) {
    if (!g) return;
    e.preventDefault();
    // Lines and pages to pixels, roughly, for mice that report them.
    const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? box.clientHeight : 1;
    if (e.ctrlKey || e.metaKey) {
      // A trackpad pinch arrives as ctrl + wheel.
      app.setView(wheelZoom(app.view, e.deltaY * unit, onStage(e), g));
    } else if (app.zoomed) {
      app.setView(pan(app.view, -e.deltaX * unit, -e.deltaY * unit, g));
    }
  }

  const cursor = $derived(drawing && !(app.placing && paintCursor === 'default') ? paintCursor : panning ? 'grabbing' : app.zoomed ? 'grab' : 'default');
</script>

<div
  class="box"
  bind:this={box}
  style:cursor
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onlostpointercapture={up}
  onpointerleave={() => tool?.leave()}
  oncontextmenu={(e) => e.preventDefault()}
  role="img"
  aria-label={alt}
>
  {#if rect && shownRect}
    {#if paper && g}<PaperLayer {paper} photo={shownRect} stage={g.box} side="under" />{/if}
    {#if app.standIn && !(app.comparing && app.originalUrl)}
      <!-- photoRx: just cropped: the crop screen's picture, cut here. -->
      {@const s = app.standIn}
      <div
        class="picture cut"
        style:left="{shownRect.x}px"
        style:top="{shownRect.y}px"
        style:width="{shownRect.w}px"
        style:height="{shownRect.h}px"
      >
        <img
          src={s.url}
          alt=""
          draggable="false"
          style:width="{s.size.w}px"
          style:height="{s.size.h}px"
          style:transform="scale({shownRect.w / s.crop.w}) translate({-s.crop.x}px, {-s.crop.y}px) {s.matrix
            ? matrix3d(s.matrix)
            : ''}"
        />
      </div>
    {:else}
      <img
        class="picture"
        class:sharpen={waitedLong}
        src={shown}
        alt=""
        draggable="false"
        style:left="{shownRect.x}px"
        style:top="{shownRect.y}px"
        style:width="{shownRect.w}px"
        style:height="{shownRect.h}px"
      />
    {/if}
    {#if app.zoomed && !app.comparing && app.fitsShown(app.stagePlace)}
      <!-- photoRx (0.17.0): sharp pieces made around the view (the zoom
           prefetch), under the patch, so a pan shows them at once. -->
      {#each app.pieces as piece (piece.url)}
        <img
          class="picture patch"
          class:pixelated
          src={piece.url}
          alt=""
          draggable="false"
          style:left="{rect.x + piece.rect.x * rect.w}px"
          style:top="{rect.y + piece.rect.y * rect.h}px"
          style:width="{piece.rect.w * rect.w}px"
          style:height="{piece.rect.h * rect.h}px"
        />
      {/each}
    {/if}
    {#if patch}
      <!-- Part of the full-resolution render, placed over the same part of
           the picture; it moves with a pan until the next one arrives. -->
      <img
        class="picture patch"
        class:pixelated
        src={patch.url}
        alt=""
        draggable="false"
        style:left="{shownRect.x + patch.rect.x * shownRect.w}px"
        style:top="{shownRect.y + patch.rect.y * shownRect.h}px"
        style:width="{patch.rect.w * shownRect.w}px"
        style:height="{patch.rect.h * shownRect.h}px"
      />
    {/if}
    {#if (clipping.low || clipping.high) && !app.comparing && !app.standIn && app.imageUrl}
      <!-- The histogram's lights: what is clipped, over the picture, and
           over its sharp part from that part's own pixels. -->
      <ClipMarks src={app.imageUrl} x={shownRect.x} y={shownRect.y} w={shownRect.w} h={shownRect.h} />
      {#if patch}
        <ClipMarks
          src={patch.url}
          x={shownRect.x + patch.rect.x * shownRect.w}
          y={shownRect.y + patch.rect.y * shownRect.h}
          w={patch.rect.w * shownRect.w}
          h={patch.rect.h * shownRect.h}
        />
      {/if}
    {/if}
    {#if app.rawing && app.clipped.show && app.clipped.url && !app.comparing}
      <!-- photoRx (D-67): the raw's clipped areas, striped. The stripes are
           the page's, so they stay the same size at any zoom; the server's
           map only says where. -->
      <div
        class="clipped"
        aria-hidden="true"
        style:left="{rect.x}px"
        style:top="{rect.y}px"
        style:width="{rect.w}px"
        style:height="{rect.h}px"
        style:--map="url({app.clipped.url})"
      ></div>
    {/if}
    {#if app.zoneMap.uid && app.zoneMap.url && !app.comparing && !app.masking && !app.cutting}
      <!-- photoRx (D-67): Zone EQ's map in place of the picture, so Size
           can be judged: regions should be even, borders sharp. -->
      <img
        class="zone-map"
        src={app.zoneMap.url}
        alt=""
        draggable="false"
        style:left="{rect.x}px"
        style:top="{rect.y}px"
        style:width="{rect.w}px"
        style:height="{rect.h}px"
      />
    {/if}
    {#if paper && g}<PaperLayer {paper} photo={shownRect} stage={g.box} side="over" faded={app.canvasFaded} />{/if}
    {#if app.cutting && g && maskRect}
      <!-- Where the other pieces are; the fingers are the painter's. -->
      <CollageStage host={app} rect={maskRect} visible={rect} stage={g.box} hidden={app.comparing} />
    {/if}
    {#if app.pipette && g && !app.comparing}
      <PickPainter
        bind:this={painter}
        bind:cursor={paintCursor}
        rect={shownRect}
        stage={g.box}
        label={PICK[app.pipette]}
        drag={app.dotPick
          ? {
              start: (x, y) => void app.grabDot(x, y),
              by: (up) => app.dragDot(up),
              end: () => app.dropDot(),
              said: app.dotPick.said,
            }
          : undefined}
        onpick={(x, y) => void (app.pipette === 'gray' ? app.pickNeutral(x, y) : app.pickColor(x, y))}
        oncancel={() => app.dropPipette()}
      />
    {:else if app.masking && app.maskTarget && g && maskRect}
      <!-- The painter measures against the whole photo, which reaches past
           a crop: masks are shares of the photo. So does a feather, since
           photoRx crops after its steps. -->
      <MaskPainter
        bind:this={painter}
        bind:cursor={paintCursor}
        host={app}
        rect={maskRect}
        visible={rect}
        stage={g.box}
        hidden={app.comparing}
      />
    {:else if app.retouching && !app.comparing && app.retouchTarget && g && maskRect}
      <!-- photoRx: spots are shares of the whole photo too. -->
      <SpotPainter bind:this={painter} bind:cursor={paintCursor} uid={app.retouching} rect={maskRect} stage={g.box} />
    {:else if app.placing && g && maskRect}
      <CollageStage
        bind:this={copies}
        bind:cursor={paintCursor}
        host={app}
        rect={maskRect}
        visible={rect}
        stage={g.box}
        hidden={app.comparing}
      />
    {:else if app.thingStep && !app.comparing && !app.fullView && g && maskRect}
      {@const step = app.thingStep}
      {#if app.heldStep?.uid === step.uid && shownRect}<ThingLayer it={step.it} on={maskRect} clip={shownRect} stage={g.box} opacity={app.heldStep.opacity} />{/if}
      <ThingStage bind:this={words} it={step.it} rect={maskRect} onchange={(it, done) => app.setThing(step.uid, it, done)} onlift={(up) => app.holdThing(up ? step.uid : null)} ontap={([x, y]) => shownRect && app.pickThing([x - shownRect.x, y - shownRect.y], shownRect)} />
    {/if}
    {#if app.lens && app.shownGeometry && !app.standIn && !drawing && !app.placing}
      <!-- Away while the fingers have other work: a finger's own magnifier
           is there for that. -->
      <Lens g={app.shownGeometry} src={shown} />
    {/if}
  {:else}
    <!-- photoRx: the picture's size is not known until the first preview:
         fitted by the browser meanwhile. -->
    <!-- A dormant raw (not developed until a tool is touched) shows its
         preview picture plainly: nothing is on its way. -->
    <img class="waiting" class:soft={!app.dormant} src={shown} alt="" draggable="false" />
  {/if}
</div>

<style>
  /* Show clipped (D-67): diagonal stripes, video's "zebras", black and
     white so they read on any photo and are not mistaken for a red in it
     or the masks' red overlay. */
  .zone-map {
    position: absolute;
    pointer-events: none;
  }

  .clipped {
    position: absolute;
    pointer-events: none;
    background: repeating-linear-gradient(
      135deg,
      rgb(255 255 255 / 0.9) 0 4px,
      rgb(0 0 0 / 0.75) 4px 8px
    );
    mask-image: var(--map);
    mask-size: 100% 100%;
    -webkit-mask-image: var(--map);
    -webkit-mask-size: 100% 100%;
  }

  .box {
    position: absolute;
    inset: 0;
    overflow: hidden;
    /* The stage handles pinch and pan itself. */
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
  }

  /* Placed by the view; may be far larger than the stage when zoomed. */
  .picture {
    position: absolute;
    max-width: none;
    display: block;
    pointer-events: none;
  }

  .cut {
    overflow: hidden;
  }

  .cut img {
    position: absolute;
    left: 0;
    top: 0;
    max-width: none;
    transform-origin: 0 0;
  }

  .patch.pixelated {
    image-rendering: pixelated;
  }

  .waiting {
    width: 100%;
    height: 100%;
    object-fit: contain;
    pointer-events: none;
  }
  .waiting.soft {
    animation: soften 0.3s ease-out 0.2s both;
  }
  @keyframes soften {
    from {
      filter: blur(0);
    }
    to {
      filter: blur(3px);
    }
  }
  .picture.sharpen {
    animation: sharpen 0.35s ease-out both;
  }
  @keyframes sharpen {
    from {
      filter: blur(3px);
    }
    to {
      filter: blur(0);
    }
  }
  /* Reduced motion: soft while waiting, sharp at once after. */
  @media (prefers-reduced-motion: reduce) {
    .waiting.soft {
      animation: none;
      filter: blur(3px);
    }
    .picture.sharpen {
      animation: none;
    }
  }
</style>
