<!-- One photo, full screen, on the neutral stage. Arrow keys or a swipe
     move through the folder; Escape, Space or Enter go back to the grid.

     Phone gestures (option A, Phil, 2026-12-01; D-33): tap the left or
     right quarter to go back or on, double tap the middle to pick, flick
     down to reject, swipe sideways to move. Undo is a key on the cull bar
     and Ctrl+Z (D-32), not a gesture. What the double tap does is a
     setting (D-34); pick by default.

     The header is one translucent bar (Phil, 2026-12-01) holding X, the
     name and Info; X and Info are soft keys standing on it, like the cull
     bar's on their deck. X stays down a moment (CLOSE_MS) before the loupe
     closes, so the press is seen.
     The grid thumbnail shows at once (it is already cached) and the sharper
     preview replaces it when it arrives.

     Feedback for a decision (D-31, Phil, 2026-12-01): the key goes down,
     the mark is stamped softly on the photo, and moving on drifts the
     photo out and the next one in, so a near-identical frame still reads
     as a new photo. Gentle on purpose: seen a thousand times a session.
     Sizes and timings are the --st-* and --sl-* tokens in app.css.

     Zoom (D-46): Z toggles between fitted and 100% (one photo pixel per
     screen pixel) at the cursor; a pinch zooms between the fingers, Ctrl
     and the wheel (a trackpad pinch) at the cursor. Zoomed, a drag moves
     the photo, the side taps and swipes stand down, and the chip at the
     top says how far in it is and goes back to fitted. The full-size
     picture loads on the first zoom; until then the preview stands in.
     The math is in lib/zoom.ts. -->
<script lang="ts">
  import { work, DELAY_MS } from '../lib/work.svelte';
  import { ChevronLeft, ChevronRight, Columns2, Flag, FlagOff, Info, PencilSparkles, Undo2, X } from '@lucide/svelte';
  import { hangingCurve, hangingPath } from '../lib/edgetab';
  import { tick } from 'svelte';
  import { cubicInOut } from 'svelte/easing';
  import { thumbUrl, type DecisionPatch, type Photo } from '../lib/api';
  import { actualScale, clamp, fitted, pan, rect, SNAP, zoomAt, type Rect, type Size, type View } from '../lib/zoom';
  import { doubleTapPatch, keyAction, keyFor, stampFor, type DoubleTap, type Stamp } from '../lib/cull';
  import { Presser } from '../lib/press.svelte';
  import CullBar from './CullBar.svelte';
  import ExifPanel from './ExifPanel.svelte';
  import PositionLine from './PositionLine.svelte';

  let {
    photos,
    index,
    onmove,
    onclose,
    ondecide,
    canUndo,
    onundo,
    doubleTap,
    oncompare,
    onedit,
    onturn,
  }: {
    photos: Photo[];
    index: number;
    onmove: (index: number) => void;
    onclose: () => void;
    /** Change the current photo's decision, then maybe move on. */
    ondecide: (patch: DecisionPatch, advance: boolean) => void;
    canUndo: boolean;
    /** Undo the last change; returns whether there was one. */
    onundo: () => boolean;
    doubleTap: DoubleTap;
    /** Compare this photo with the next (D-46). */
    oncompare: () => void;
    /** Open this photo in edit mode (D-49). */
    onedit: () => void;
    /** photoRx: turn this photo a quarter turn (1 clockwise, -1 not). */
    onturn?: (dir: 1 | -1) => void;
  } = $props();

  // The header's keys (X and Info), pressed like the cull bar's.
  const header = new Presser();

  // The Edit tab: the top bar's green tab, hanging at the header's right
  // end (Phil, 2026-12-04). Measured, so its curve fits its depth, which
  // grows with the safe area in a home-screen app.
  let editH = $state(56);
  let editW = $state(124);
  const editCurve = $derived.by(() => {
    const { s, k } = hangingCurve(editH, Math.min(52, editW - 24));
    return { s, path: hangingPath(editH, s, k), box: `0 0 ${(s + 1).toFixed(2)} ${editH}` };
  });
  const CLOSE_MS = 160;
  let closing = false;

  /** Press X, then close once the press has been seen. */
  function close() {
    if (closing) return;
    closing = true;
    header.press('close', CLOSE_MS);
    setTimeout(onclose, still ? 0 : CLOSE_MS);
  }

  /** Edit waits like close: on a phone the photo view leaves on the
   *  finger's lift, and the click the browser sends after it would land on
   *  whatever lay under the Edit key (the top bar's Settings). Waiting
   *  keeps that click on the photo view. Always waits, even with reduced
   *  motion: the wait is for the click, not an animation. */
  function edit() {
    if (closing) return;
    closing = true;
    header.press('edit', CLOSE_MS);
    setTimeout(onedit, CLOSE_MS);
  }

  const photo = $derived(photos[index]);
  let bar = $state<CullBar>();

  // --- feedback ------------------------------------------------------------

  const still =
    typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  /** A token from app.css as a number: times in ms, lengths as written.
   *  Times are read with their unit, because the build minifies `240ms`
   *  to `.24s` (a plain parseFloat read that as 0.24 ms). */
  function token(name: string, fallback: number): number {
    const raw = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
    const v = parseFloat(raw);
    if (!Number.isFinite(v)) return fallback;
    return raw.endsWith('ms') ? v : raw.endsWith('s') ? v * 1000 : v;
  }

  // The stamp on the photo: which photo, what mark, and a counter so a
  // second press on the same photo restarts it.
  let stamp = $state<{ id: number; n: number; mark: Stamp } | null>(null);
  let stamps = 0;

  /** Pass the change on, then stamp its mark (if it sets one). In that
   *  order: a press during the wait before moving on first finishes the
   *  move (App.svelte), so `photo` is then the photo it was applied to. */
  function decide(patch: DecisionPatch, advance: boolean) {
    ondecide(patch, advance);
    showStamp(stampFor(patch));
  }

  /** Undo, then stamp the undo mark on the photo it went back to. */
  function undo() {
    bar?.press('undo');
    if (onundo()) showStamp({ kind: 'undo' });
  }

  function showStamp(mark: Stamp | null) {
    if (mark && !still) {
      const n = ++stamps;
      stamp = { id: photo.id, n, mark };
      setTimeout(() => {
        if (stamp?.n === n) stamp = null;
      }, token('--st-dur', 825) + 50);
    }
  }

  // Which way the last move went, for the drift: 1 forward, -1 back.
  let dir = $state(1);
  let shownIndex = -1; // none yet
  $effect.pre(() => {
    if (shownIndex >= 0 && index !== shownIndex) dir = index > shownIndex ? 1 : -1;
    shownIndex = index;
  });

  /** The photo drifting a little way out or in, eased both ways. `dx` is
   *  the side it moves toward (out) or comes from (in). */
  function drift(_node: Element, { dx }: { dx: number }) {
    const dist = token('--sl-dist', 4);
    return {
      duration: still ? 0 : token('--sl-dur', 240),
      easing: cubicInOut,
      css: (t: number) => `transform: translateX(${(1 - t) * dx * dist}%); opacity: ${t}`,
    };
  }

  // The info panel stays open or closed across photos and visits, per
  // device. Storage can be unavailable (private mode); then it just
  // starts closed.
  const INFO_KEY = 'photorx.info';
  let info = $state(readInfo());
  let panel = $state<ReturnType<typeof ExifPanel>>();
  function readInfo(): boolean {
    try {
      return localStorage.getItem(INFO_KEY) === '1';
    } catch {
      return false;
    }
  }
  function toggleInfo() {
    info = !info;
    try {
      localStorage.setItem(INFO_KEY, info ? '1' : '0');
    } catch {
      /* not remembered; fine */
    }
  }
  let sharp = $state(false); // the preview tier has loaded
  // Sharpen-in (D-80, options page 8 B): when the better picture takes
  // longer than 200 ms, the one under it goes slightly soft and the better
  // one fades in over it, so the swap reads as sharpening, not a jump.
  // Quick loads (cached) never go soft. `soft` is the grid thumbnail while
  // the preview comes; `softZoom` the preview while the full size does.
  let soft = $state(false);
  let softZoom = $state(false);

  // --- zoom (D-46) -----------------------------------------------------------

  let viewEl = $state<HTMLDivElement>();
  let boxW = $state(0);
  let boxH = $state(0);
  const box = $derived<Size>({ w: boxW, h: boxH });
  /** The photo's shape, from the grid thumbnail (already cached, so known
   *  at once). Until then, and if it fails, the photo fills the box. */
  let pic = $state<Size | null>(null);
  /** The full-size picture's pixel size, once it has loaded. */
  let full = $state<Size | null>(null);
  let wantFull = $state(false); // asked for, on the first zoom
  let fullShown = $state(false);
  /** The zoomed view; null when fitted (which follows the box's size). */
  let zoom = $state<View | null>(null);
  /** A Z press waiting for the full size, to know where 100% is. */
  let pendingZ = $state<{ x: number; y: number } | null>(null);

  const view = $derived<View | null>(zoom ?? (pic ? fitted(box, pic) : null));
  const placed = $derived<Rect | null>(view && pic ? rect(view, box, pic) : null);
  const zoomed = $derived(zoom !== null);
  const dpr = () => window.devicePixelRatio || 1;
  /** 100%, as a scale; the preview's shape stands in for its size. */
  const actual = $derived(pic && full ? actualScale(box, pic, full, dpr()) : null);
  /** How far in it may go: twice 100%, and at least 2x the fitted size. */
  const maxScale = $derived(actual ? Math.max(2, actual * 2) : 8);
  const percent = $derived(zoom && actual ? Math.round((zoom.scale / actual) * 100) : null);

  function place(r: Rect | null): string {
    return r ? `left:${r.x}px;top:${r.y}px;width:${r.w}px;height:${r.h}px` : '';
  }

  /** A point on the screen, in the box's coordinates. */
  function local(x: number, y: number): { x: number; y: number } {
    const b = viewEl?.getBoundingClientRect();
    return b ? { x: x - b.left, y: y - b.top } : { x, y };
  }

  function setZoom(scale: number, at: { x: number; y: number }) {
    if (!pic || !view) return;
    if (scale > 1) wantFull = true;
    const next = zoomAt(view, Math.min(scale, maxScale), at, box, pic);
    zoom = next.scale > 1 ? next : null;
  }

  function unzoom() {
    zoom = null;
    pendingZ = null;
  }

  /** Z: fitted to 100% at `at`, or back to fitted. */
  function toggleZoom(at: { x: number; y: number }) {
    if (zoomed || pendingZ) return unzoom();
    if (!pic) return;
    if (actual) setZoom(Math.max(actual, 2), at);
    else {
      // 100% needs the full size; zoom once it is here.
      wantFull = true;
      pendingZ = at;
    }
  }

  function fullLoaded(e: Event) {
    const img = e.currentTarget as HTMLImageElement;
    full = { w: img.naturalWidth, h: img.naturalHeight };
    fullShown = true;
    if (pendingZ && actual) {
      const at = pendingZ;
      pendingZ = null;
      setZoom(Math.max(actual, 2), at);
    }
  }

  /** The last mouse position over the photo, where Z zooms in. */
  let mouse: { x: number; y: number } | null = null;
  function zoomPoint(): { x: number; y: number } {
    return mouse ?? { x: box.w / 2, y: box.h / 2 };
  }

  // Ctrl and the wheel, which is also how a trackpad pinch arrives. Not
  // passive, so the page itself does not zoom.
  $effect(() => {
    const el = viewEl?.parentElement;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      const s = (zoom?.scale ?? 1) * Math.exp(-e.deltaY * 0.01);
      setZoom(s < SNAP && e.deltaY > 0 ? 1 : s, local(e.clientX, e.clientY));
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  });

  // The full size on the first zoom: soft, and the working line, if it
  // takes a while (a raw develops first).
  $effect(() => {
    if (!wantFull || fullShown) {
      softZoom = false;
      return;
    }
    const end = work.begin();
    const t = setTimeout(() => (softZoom = true), DELAY_MS);
    return () => {
      clearTimeout(t);
      end();
    };
  });

  // A zoomed photo stays inside its bounds when the window changes.
  $effect(() => {
    const z = zoom;
    if (z && pic && box.w > 0) {
      const c = clamp(z, box, pic);
      if (c.x !== z.x || c.y !== z.y) zoom = c;
    }
  });

  // Reset on every photo change, and warm the neighbors' previews so
  // moving through a folder feels instant. photoRx: and when its edit
  // changes here (Turn), whose picture may be another shape.
  $effect(() => {
    void photo.id;
    void photo.edited;
    sharp = false;
    soft = false;
    pic = null;
    full = null;
    wantFull = false;
    fullShown = false;
    zoom = null;
    pendingZ = null;
    for (const n of [index + 1, index - 1]) {
      if (photos[n]) new Image().src = thumbUrl(photos[n], 'p');
    }
    const t = setTimeout(() => {
      if (!sharp) soft = true;
    }, DELAY_MS);
    return () => clearTimeout(t);
  });

  function go(delta: number) {
    const next = index + delta;
    if (next >= 0 && next < photos.length) onmove(next);
  }

  function onkeydown(e: KeyboardEvent) {
    // Typing in the info panel (a title, a keyword) is the field's own:
    // no culling key, arrow or Escape may act on it.
    if ((e.target as HTMLElement | null)?.closest?.('input, textarea, select')) return;
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyZ') {
      e.preventDefault();
      if (!e.repeat) undo();
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const cull = keyAction(e.code, e.shiftKey, photo);
    if (cull) {
      e.preventDefault();
      if (!e.repeat) {
        bar?.press(keyFor(cull.patch, photo));
        decide(cull.patch, cull.advance);
      }
      return;
    }
    // photoRx: ] turns right, [ left (the deck's Turn key).
    if ((e.code === 'BracketRight' || e.code === 'BracketLeft') && onturn) {
      e.preventDefault();
      if (!e.repeat) {
        bar?.press('turn');
        onturn(e.code === 'BracketRight' ? 1 : -1);
      }
      return;
    }
    if (e.code === 'KeyE') {
      if (!e.repeat) edit();
    } else if (e.code === 'KeyC') {
      if (!e.repeat && index + 1 < photos.length) {
        header.press('compare');
        oncompare();
      }
    } else if (e.code === 'KeyZ') {
      if (!e.repeat) toggleZoom(zoomPoint());
    } else if (e.key === 'Escape' && (zoomed || pendingZ)) {
      unzoom();
    } else if (e.code === 'KeyI') {
      header.press('info');
      toggleInfo();
    } else if (e.code === 'KeyK') {
      // Keywords (D-66): the info panel opens if need be, the cursor in
      // its keyword field.
      if (!info) {
        header.press('info');
        toggleInfo();
      }
      void tick().then(() => panel?.focusKeywords());
    }
    else if (e.key === 'ArrowRight') go(1);
    else if (e.key === 'ArrowLeft') go(-1);
    else if (e.key === 'Escape' || e.key === ' ' || e.key === 'Enter') close();
    else return;
    e.preventDefault();
  }

  // --- touch gestures (D-33), drags and pinches ---------------------------
  //
  // One finger on the photo, read when it lifts. Touches that start on a
  // control (the bars, the info panel) are the control's own. A second
  // finger makes it a pinch. Zoomed, one finger (or the mouse) drags the
  // photo instead, and only the double tap still acts.
  const SWIPE = 50; // px sideways to move
  const FLICK = 60; // px down to reject
  const FLICK_MS = 500; // a flick is quick; a slow drag down is not one
  const TAP = 10; // px a tap may wander
  const DOUBLE_MS = 300; // the second tap of a double tap, within this
  let touch: { x: number; y: number; t: number; zoomed: boolean } | null = null;
  let lastTap: { x: number; y: number; t: number } | null = null;
  /** Pointers down on the photo, where each was last. */
  const pointers = new Map<number, { x: number; y: number }>();
  let pinch: { dist: number; mid: { x: number; y: number } } | null = null;
  let dragged = false;

  function two(): [{ x: number; y: number }, { x: number; y: number }] {
    const [a, b] = [...pointers.values()];
    return [a, b];
  }

  function down(e: PointerEvent) {
    const onControl = (e.target as Element).closest('button, a, header, .cull, .info');
    if (onControl) return;
    if (e.pointerType === 'mouse') {
      if (e.button !== 0 || !zoomed) return;
      // Keep the drag when the mouse leaves the window.
      (e.currentTarget as Element).setPointerCapture(e.pointerId);
    }
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    dragged = false;
    if (pointers.size === 1) {
      touch =
        e.pointerType === 'mouse' ? null : { x: e.clientX, y: e.clientY, t: performance.now(), zoomed };
    } else {
      // A second finger: a pinch, never a tap or swipe.
      touch = null;
      lastTap = null;
      const [a, b] = two();
      pinch = { dist: Math.hypot(a.x - b.x, a.y - b.y), mid: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 } };
    }
  }

  function move(e: PointerEvent) {
    if (e.pointerType === 'mouse') mouse = local(e.clientX, e.clientY);
    const was = pointers.get(e.pointerId);
    if (!was) return;
    pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pinch && pointers.size >= 2) {
      const [a, b] = two();
      const dist = Math.hypot(a.x - b.x, a.y - b.y);
      const mid = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
      if (pinch.dist > 0 && view && pic) {
        // Scale about the midpoint, then follow the midpoint as it moves.
        setZoom(view.scale * (dist / pinch.dist), local(mid.x, mid.y));
        if (zoom) zoom = pan(zoom, mid.x - pinch.mid.x, mid.y - pinch.mid.y, box, pic);
      }
      pinch = { dist, mid };
    } else if (zoom && pic && pointers.size === 1) {
      zoom = pan(zoom, e.clientX - was.x, e.clientY - was.y, box, pic);
      if (Math.hypot(e.clientX - (touch?.x ?? was.x), e.clientY - (touch?.y ?? was.y)) > TAP) dragged = true;
    }
  }

  function up(e: PointerEvent) {
    if (!pointers.delete(e.pointerId)) return;
    if (pinch) {
      if (pointers.size < 2) pinch = null;
      // A pinch that ends just past fitted settles there.
      if (zoom && zoom.scale < SNAP) unzoom();
      return;
    }
    if (!touch) return;
    const dx = e.clientX - touch.x;
    const dy = e.clientY - touch.y;
    const dt = performance.now() - touch.t;
    const wasZoomed = touch.zoomed;
    touch = null;
    if (wasZoomed) {
      // Zoomed: a drag only moved the photo; a tap may still be a double tap.
      if (!dragged && Math.abs(dx) < TAP && Math.abs(dy) < TAP) tap(e.clientX, e.clientY, true);
    } else if (Math.abs(dx) > SWIPE && Math.abs(dx) > Math.abs(dy) * 1.5) {
      go(dx < 0 ? 1 : -1);
    } else if (dy > FLICK && dy > Math.abs(dx) * 1.5 && dt < FLICK_MS) {
      decide({ flag: photo.flag === -1 ? 0 : -1 }, false);
    } else if (Math.abs(dx) < TAP && Math.abs(dy) < TAP) {
      tap(e.clientX, e.clientY, false);
    }
  }

  function cancel(e: PointerEvent) {
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
    touch = null;
  }

  /** The side quarters move at once; only the middle waits for a second
   *  tap, so moving through photos never lags. */
  function tap(x: number, y: number, zoomedIn: boolean) {
    const w = innerWidth;
    const now = performance.now();
    // Zoomed, there are no side taps: the whole photo is the middle.
    if (!zoomedIn && x < w / 4) {
      lastTap = null;
      go(-1);
    } else if (!zoomedIn && x > (w * 3) / 4) {
      lastTap = null;
      go(1);
    } else if (lastTap && now - lastTap.t < DOUBLE_MS && Math.hypot(x - lastTap.x, y - lastTap.y) < 40) {
      lastTap = null;
      const { patch, key } = doubleTapPatch(doubleTap, photo);
      bar?.press(key);
      decide(patch, false);
    } else {
      lastTap = { x, y, t: now };
    }
  }
</script>

<svelte:window {onkeydown} />

<div
  class="loupe"
  class:zoomed
  role="dialog"
  aria-modal="true"
  aria-label={photo.name}
  tabindex="-1"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={cancel}
  onpointerleave={(e) => {
    if (e.pointerType === 'mouse') mouse = null;
  }}
>
  <!-- The box the photo is fitted into, between the header and the cull
       bar. Zoomed, the photo runs on under both (they are translucent). -->
  <div class="box" bind:this={viewEl} bind:clientWidth={boxW} bind:clientHeight={boxH}>
    {#key photo.id}
      <!-- While it drifts out, this block keeps showing its own photo (and
           stamp): Svelte stops updating a block on its way out. -->
      <div class="slide" in:drift={{ dx: dir }} out:drift={{ dx: -dir }}>
        <img
          class="photo"
          class:placed
          class:soft={soft && !sharp}
          style={place(placed)}
          src={thumbUrl(photo, 'g')}
          alt=""
          aria-hidden="true"
          draggable="false"
          onload={(e) => {
            const img = e.currentTarget as HTMLImageElement;
            if (!pic && img.naturalWidth > 0) pic = { w: img.naturalWidth, h: img.naturalHeight };
          }}
        />
        <img
          class="photo sharp"
          class:placed
          class:shown={sharp}
          class:soft={softZoom}
          style={place(placed)}
          src={thumbUrl(photo, 'p')}
          alt={photo.name}
          draggable="false"
          onload={() => (sharp = true)}
        />
        {#if wantFull}
          <img
            class="photo sharp"
            class:placed
            class:shown={fullShown}
            style={place(placed)}
            src={thumbUrl(photo, 'f')}
            alt=""
            aria-hidden="true"
            draggable="false"
            onload={fullLoaded}
          />
        {/if}
        {#if stamp && stamp.id === photo.id}
          {#key stamp.n}
            <div class="stamp-area" aria-hidden="true">
              <div class="stamp">
                {#if stamp.mark.kind === 'pick'}
                  <Flag size={48} strokeWidth={1.75} fill="currentColor" />
                {:else if stamp.mark.kind === 'reject'}
                  <FlagOff size={48} strokeWidth={1.75} />
                {:else if stamp.mark.kind === 'undo'}
                  <Undo2 size={48} strokeWidth={1.75} />
                {:else if stamp.mark.kind === 'stars'}
                  <span class="stars">{'★'.repeat(stamp.mark.n)}</span>
                {:else}
                  <span class="disc" style:--c={`var(--label-${stamp.mark.color})`}></span>
                {/if}
              </div>
            </div>
          {/key}
        {/if}
      </div>
    {/key}
  </div>

  <header>
    <button
      class="icon-btn"
      class:pressing={header.pressing === 'close'}
      aria-label="Back to the grid (Escape)"
      title="Back to the grid (Escape)"
      {...header.key('close', close)}
    >
      <X size={19} strokeWidth={1.75} />
    </button>
    <div class="title">
      <div class="line">
        <span class="name">{photo.name}</span>
      </div>
      {#if photo.folder}
        <!-- In "All photos below" (D-39): where this one is from. -->
        <span class="from">{photo.folder}</span>
      {/if}
    </div>
    <button
      class="icon-btn"
      class:pressing={header.pressing === 'compare'}
      disabled={index + 1 >= photos.length}
      aria-label="Compare with the next (C)"
      title="Compare with the next (C)"
      {...header.key('compare', oncompare)}
    >
      <Columns2 size={19} strokeWidth={1.75} />
    </button>
    <button
      class="icon-btn"
      class:on={info}
      class:pressing={header.pressing === 'info'}
      aria-pressed={info}
      aria-label="Photo info (I)"
      title="Photo info (I)"
      {...header.key('info', toggleInfo)}
    >
      <Info size={19} strokeWidth={1.75} />
    </button>
    <!-- Edit, as the top bar's green tab: hanging from the top right. -->
    <button
      class="edit-tab"
      class:pressing={header.pressing === 'edit'}
      style:--flare="{editCurve.s.toFixed(2)}px"
      bind:clientHeight={editH}
      bind:clientWidth={editW}
      aria-label="Edit (E)"
      title="Edit (E)"
      {...header.key('edit', edit)}
    >
      <svg viewBox={editCurve.box} preserveAspectRatio="none" aria-hidden="true"><path d={editCurve.path} /></svg>
      <span class="in"><PencilSparkles size={18} strokeWidth={2} /><span class="label">Edit</span></span>
    </button>
    <PositionLine at={photos.length > 1 ? index / (photos.length - 1) : null} under />
  </header>

  {#if zoomed || pendingZ}
    <button
      class="zoom-chip glass"
      aria-label={`Zoomed${percent ? ` to ${percent}%` : ''}. Back to fitted (Z)`}
      title="Back to fitted (Z)"
      onclick={unzoom}
    >
      {#if percent}{percent}%{:else}Loading{/if}
    </button>
  {/if}

  {#if info}
    <div class="info">
      <ExifPanel
        bind:this={panel}
        id={photo.id}
        near={[photos[index + 1]?.id, photos[index - 1]?.id].filter((n) => n !== undefined)}
        onnext={go}
      />
    </div>
  {/if}

  <div class="cull">
    <CullBar
      bind:this={bar}
      decision={photo}
      ondecide={(p) => decide(p, false)}
      {canUndo}
      onundo={undo}
      onturn={onturn && (() => onturn(1))}
    />
  </div>

  <button class="icon-btn glass side left" aria-label="Previous" disabled={index === 0} onclick={() => go(-1)}>
    <ChevronLeft size={26} strokeWidth={1.75} />
  </button>
  <button
    class="icon-btn glass side right"
    aria-label="Next"
    disabled={index === photos.length - 1}
    onclick={() => go(1)}
  >
    <ChevronRight size={26} strokeWidth={1.75} />
  </button>
</div>

<style>
  .loupe {
    position: fixed;
    inset: 0;
    z-index: 10;
    background: var(--stage);
    /* Pinches are photoRx's own (zoom), not the page's. */
    touch-action: none;
    user-select: none;
    outline: none;
    overflow: hidden;
  }
  .loupe.zoomed {
    cursor: grab;
  }
  .loupe.zoomed:active {
    cursor: grabbing;
  }
  /* The box the photo fits in: room for the header above and the cull bar
     below. */
  .box {
    position: absolute;
    top: calc(env(safe-area-inset-top) + var(--bar-h) + 8px);
    left: 8px;
    right: 8px;
    bottom: calc(84px + env(safe-area-inset-bottom));
  }
  .slide {
    position: absolute;
    inset: 0;
  }
  /* The photo fills the box until its shape is known, then is placed
     exactly (lib/zoom.ts), drawn at its size so zoom stays sharp. */
  .photo,
  .stamp-area {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .photo {
    object-fit: contain;
    max-width: none;
    -webkit-user-drag: none;
  }
  .photo.placed {
    inset: auto;
  }
  .stamp-area {
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  .zoom-chip {
    position: absolute;
    top: calc(env(safe-area-inset-top) + var(--bar-h) + 16px);
    left: 50%;
    transform: translateX(-50%);
    padding: 4px 12px;
    border: 0;
    border-radius: 999px;
    font: inherit;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }
  /* The stamp (Phil's spec, 2026-12-01): a shadow with a feathered edge
     rather than a hard circle; the mark fainter and slightly softened;
     colors muted toward gray; a tiny ease in and out, no bounce. */
  .stamp {
    display: grid;
    place-items: center;
    width: var(--st-size);
    height: var(--st-size);
    border-radius: 50%;
    color: #fff;
    background: radial-gradient(closest-side, rgb(0 0 0 / var(--st-shade)) 55%, rgb(0 0 0 / 0) 100%);
    animation: stamp var(--st-dur) ease-in-out forwards;
  }
  .stamp > :global(*) {
    opacity: var(--st-icon);
    filter: blur(0.35px) drop-shadow(0 0 5px rgb(0 0 0 / 0.25));
  }
  .stars {
    display: block;
    line-height: 1;
    font-size: calc(var(--st-size) * 0.24);
    letter-spacing: 1px;
    color: color-mix(in oklab, var(--label-yellow) var(--st-sat), #8f8f8f);
  }
  .disc {
    display: block;
    width: 38%;
    height: 38%;
    border-radius: 50%;
    background: color-mix(in oklab, var(--c) var(--st-sat), #8f8f8f);
    box-shadow: 0 0 0 2px rgb(255 255 255 / 0.5);
  }
  @keyframes stamp {
    0% {
      opacity: 0;
      transform: scale(1.04);
    }
    22% {
      opacity: 1;
      transform: scale(1);
    }
    70% {
      opacity: 1;
    }
    100% {
      opacity: 0;
      transform: scale(1);
    }
  }
  .sharp {
    opacity: 0;
  }
  /* One rule for both, so neither transition overrides the other. */
  .photo {
    transition:
      filter 0.3s ease-out,
      opacity 0.26s ease-out;
  }
  /* Slightly soft while the better picture comes (see `soft`). */
  .photo.soft {
    filter: blur(3px);
  }
  @media (prefers-reduced-motion: reduce) {
    .sharp,
    .photo {
      transition: none;
    }
  }
  .sharp.shown {
    opacity: 1;
  }
  header {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    /* The family bar's height, as the grid's top bar (TopBar.svelte;
       Phil, 2026-12-05: the two were 51 and 44 px), under the safe area. */
    box-sizing: border-box;
    height: calc(var(--bar-h) + env(safe-area-inset-top));
    padding: env(safe-area-inset-top) 10px 0;
    color: var(--fg);
    /* The family's translucent bar: the cards' color, frosted. */
    border-bottom: 1px solid var(--line);
    background: color-mix(in srgb, var(--card) 78%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
  }
  @supports not (backdrop-filter: blur(1px)) {
    header {
      background: var(--card);
    }
  }
  /* Plain icons, as the grid's top bar (Phil, 2026-12-06); a little
     under the touch size, so the bar keeps its 44 px. */
  header .icon-btn {
    min-width: 40px;
    min-height: 40px;
  }
  /* Room at the right end for the Edit tab, so no key sits under it. */
  header {
    --edit-w: 124px;
    padding-right: calc(var(--edit-w) + env(safe-area-inset-right) + 4px);
  }

  /* ---- Edit: the top bar's green tab (TopBar.svelte's .end) ------- */
  .edit-tab {
    --fill: var(--accent);
    position: absolute;
    top: 0;
    right: 0;
    /* The header's depth and 4 px more: it hangs a little below the bar,
       as the top bar's tabs do. */
    height: calc(100% + 4px);
    width: calc(var(--edit-w) + env(safe-area-inset-right));
    padding: env(safe-area-inset-top) env(safe-area-inset-right) 4px calc(var(--flare) / 2);
    display: grid;
    justify-items: center;
    align-items: center;
    border: none;
    background: none;
    color: var(--accent-fg);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
    filter: drop-shadow(0 2px 6px rgb(0 0 0 / 0.25));
    /* Only the painted tab takes taps, not the corner above its curve. */
    pointer-events: none;
  }
  /* The flat part, after the curve... */
  .edit-tab::before {
    content: '';
    position: absolute;
    inset: 0 0 0 var(--flare);
    background: var(--fill);
  }
  /* ...and the curve, mirrored: it opens toward the keys. */
  .edit-tab svg {
    position: absolute;
    top: 0;
    left: 0;
    width: calc(var(--flare) + 1px);
    height: 100%;
    fill: var(--fill);
    transform: scaleX(-1);
  }
  .edit-tab::before,
  .edit-tab svg path,
  .edit-tab .in {
    pointer-events: auto;
  }
  .edit-tab .in {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    transition: transform 0.08s;
  }
  /* Pressed: the words go down a step, as a key does. */
  .edit-tab.pressing .in {
    transform: translateY(1px);
    opacity: 0.8;
  }
  .edit-tab:focus-visible {
    outline: none;
  }
  .edit-tab:focus-visible .in {
    outline: 2px solid var(--accent-fg);
    outline-offset: 4px;
    border-radius: 6px;
  }
  /* Phones: the icon alone, as the top bar's tab. */
  @media (max-width: 599px) {
    header {
      --edit-w: 68px;
    }
    .edit-tab .label {
      display: none;
    }
  }
  @media (max-width: 429px) {
    header {
      --edit-w: 64px;
    }
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.2;
  }
  .line {
    display: flex;
    gap: 10px;
    align-items: baseline;
    min-width: 0;
  }
  .from {
    opacity: 0.65;
    font-size: 0.75rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Info, when open, sits on the accent's soft fill (it shows its state). */
  header .icon-btn.on {
    background: var(--accent-soft);
  }
  header .icon-btn.pressing {
    background: var(--fill-strong);
  }
  .info {
    position: absolute;
    top: calc(env(safe-area-inset-top) + var(--bar-h) + 10px);
    right: 8px;
    left: 8px;
    bottom: calc(72px + env(safe-area-inset-bottom));
    display: flex;
    justify-content: flex-end;
    align-items: flex-start;
    pointer-events: none;
  }
  .info > :global(*) {
    pointer-events: auto;
  }
  @media (max-width: 560px) {
    .info {
      bottom: calc(118px + env(safe-area-inset-bottom));
    }
  }
  .glass {
    color: #eee;
    background: var(--glass);
    backdrop-filter: blur(12px);
  }
  .cull {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: max(10px, env(safe-area-inset-bottom));
    display: flex;
    justify-content: center;
  }
  /* Narrow screens: the bar wraps to two rows, so leave it more room. */
  @media (max-width: 560px) {
    .box {
      bottom: calc(124px + env(safe-area-inset-bottom));
    }
  }
  .side {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
  }
  .left {
    left: 8px;
  }
  .right {
    right: 8px;
  }
  /* Phones swipe instead; the arrows would cover the photo. */
  @media (hover: none) {
    .side {
      display: none;
    }
  }
</style>
