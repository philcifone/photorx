<script lang="ts">
  // A layout's page on its stage, and what fingers do to it.
  //
  // A tap picks a thing and a drag moves it, settling on the page's middle, its
  // margin and the other things. The square handle makes it larger, the round one
  // turns it. A pinch looks closer, a tap twice beside everything shows it all
  // again. With a shape armed a drag draws it; with `cut`, a line drawn round part
  // of the photo in hand cuts it out. While a photo is cropped, a drag slides it in
  // its frame and the square handle changes the frame. A photo in hand has a red trash
  // can at its corner, as in the strip, which takes it off the page and no further.
  // A thing can lie wholly beside the page, faint and in a frame; enough of it to take
  // hold of stays in view.
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { untrack } from 'svelte';
  import { letters } from 'rx-ui/letters';
  import { drawnShape, type Rect } from 'rx-ui/paper';
  import type { Pt } from 'rx-ui/shapes';
  import { drawBeside, drawPage, linesOf } from './draw';
  import PageLens from './PageLens.svelte';
  import { layouts } from './layouts.svelte';
  import { OVER, beside, clamp, percent, boxFor, cutAlong, drawnLine, freshId, lands, middle, movedBy, placedPhoto, pulledTo, reined, slid, snap, turned, type Item, type PhotoItem } from './page';

  export type Arm = 'line' | 'rect' | 'ellipse' | 'loop' | 'cut' | null;
  let { arm = $bindable(null), cropping = $bindable(false), lens = $bindable(null), note = '' }: { arm?: Arm; cropping?: boolean; /** What the lens looks at, as shares of the page; null while it is away. */ lens?: Pt | null; note?: string } = $props();

  let root: HTMLDivElement;
  let canvas = $state<HTMLCanvasElement>();
  let sw = $state(0);
  let sh = $state(0);
  const dpr = window.devicePixelRatio || 1;
  const PAD = 26;
  /** From the thing's edge to the handle that turns it. */
  const REACH = 30;

  const page = $derived(layouts.page);
  let view = $state({ z: 1, x: 0, y: 0 });
  const at = $derived.by<Rect>(() => {
    const s = Math.max(1, Math.min((sw - 2 * PAD) / page.w, (sh - 2 * PAD) / page.h)) * view.z;
    const [w, h] = [page.w * s, page.h * s];
    return { x: sw / 2 + view.x - w / 2, y: sh / 2 + view.y - h / 2, w, h };
  });
  /** The stage, in the page's pixels. */
  const room = $derived<Rect>({ x: -at.x, y: -at.y, w: sw, h: sh });
  /** A thing as it is shown: one put beside the page on a wider screen is still in view
   *  on this one. Where it lies is only changed by moving it. */
  const shown = <T extends Item>(it: T): T => (view.z === 1 && sw && sh && beside(it, at, linesOf(it)) ? reined(it, at, room, linesOf(it)) : it);
  const item = $derived(layouts.item && !layouts.item.off ? shown(layouts.item) : null);
  const parked = $derived(page.items.filter((i) => !i.off && beside(i, at, linesOf(i))).map(shown));
  /** The zoom at which one dot of the page is a pixel of the screen. */
  const z100 = $derived((page.w * page.dpi) / dpr / (at.w / view.z));
  const most = $derived(Math.max(8, z100 * 2));
  /** How far it is zoomed in, in percent; null while the whole page shows. */
  export const far = (): number | null => (view.z > 1 ? Math.round((view.z / z100) * 100) : null);
  /** To 100% and back, about the thing in hand or the middle. A page that is that
   *  large already goes to twice its size. */
  export function toggleZoom(): void {
    if (view.z > 1) return void fit();
    const c: Pt = item && box ? [at.x + box.x + box.w / 2, at.y + box.y + box.h / 2] : [sw / 2, sh / 2];
    look(view, z100 > 1.2 ? z100 : 2, c);
  }
  /** All of the page again. */
  export function fit(): void {
    view = { z: 1, x: 0, y: 0 };
  }
  $effect(() => {
    if (view.z > 1 || lens) untrack(() => layouts.sharper());
  });
  const box = $derived(item ? boxFor(item, at, linesOf(item)) : null);
  const corner = (b: Rect, it: Item): Pt => turned(it.kind === 'text' || (it.kind === 'shape' && it.rule) ? [b.x + b.w, b.y + b.h / 2] : [b.x + b.w, b.y + b.h], middle(b), it.angle ?? 0);
  const onStem = (b: Rect, it: Item, y: number): Pt => turned([b.x + b.w / 2, y], middle(b), it.angle ?? 0);
  type Side = 'above' | 'below' | 'inside';
  const stemEnd = (b: Rect, side: Side) => (side === 'above' ? b.y - REACH : side === 'below' ? b.y + b.h + REACH : b.y + REACH);
  /** The side its handle is on: above, or where that is off the stage, below or inside.
   *  It stays while it turns. */
  let turning = $state<Side | null>(null);
  const side = $derived.by<Side>(() => {
    if (turning) return turning;
    if (!box || !item) return 'above';
    const seen = (s: Side) => {
      const [x, y] = onStem(box, item, stemEnd(box, s));
      return x + at.x > 12 && x + at.x < sw - 12 && y + at.y > 12 && y + at.y < sh - 12;
    };
    return (['above', 'below', 'inside'] as const).find(seen) ?? 'above';
  });
  const knob = (b: Rect, it: Item): Pt => onStem(b, it, stemEnd(b, side));

  /** Where the trash can of the photo in hand is: its upper left corner, as in the
   *  strip, or the next one that is on the stage. Never the one that sizes it. */
  const bin = $derived.by<Pt | null>(() => {
    if (!box || item?.kind !== 'photo' || arm || cropping) return null;
    // Further out on a tiny one, or a finger after the handle would find it instead.
    const out = Math.max(4, 28 - (box.w + box.h) / 2);
    const [c, l, t, r, b] = [middle(box), box.x - out, box.y - out, box.x + box.w + out, box.y + box.h + out];
    const corners = ([[l, t], [r, t], [l, b]] as Pt[]).map((p): Pt => {
      const q = turned(p, c, item.angle ?? 0);
      return [q[0] + at.x, q[1] + at.y];
    });
    const [x, y] = corners.find(([x, y]) => x > 14 && y > 14 && x < sw - 14 && y < sh - 14) ?? corners[0];
    return [clamp(x, 16, sw - 16), clamp(y, 16, sh - 16)];
  });

  /** What the tag on the photo in hand says: how large it prints, and which of
   *  its places on the page this is. */
  const tag = $derived.by(() => {
    if (!box || item?.kind !== 'photo' || arm || cropping || beside(item, at)) return null;
    const scale = layouts.scale(item);
    const on = layouts.copies(item.slot);
    const which = on.length > 1 ? `${on.findIndex((i) => i.id === item.id) + 1} of ${on.length}` : '';
    // At its upper left, or as near as the stage has room.
    const c = middle(box);
    const corners = ([[box.x, box.y], [box.x + box.w, box.y], [box.x + box.w, box.y + box.h], [box.x, box.y + box.h]] as Pt[]).map((p) => turned(p, c, item.angle ?? 0));
    const x = Math.min(...corners.map((p) => p[0])) + at.x + 6;
    const y = Math.min(...corners.map((p) => p[1])) + at.y + 6;
    const [tx, ty] = [clamp(x, 6, sw - 120), clamp(y, 6, sh - 34)];
    // Beside the trash can, not under it.
    const hidden = bin && Math.abs(bin[1] - ty - 11) < 26 && bin[0] > tx - 16 && bin[0] < tx + 90;
    return scale !== null || which ? { scale, which, x: hidden ? bin[0] + 17 : tx, y: ty } : null;
  });

  let guides = $state.raw<{ x?: number; y?: number }>({});
  let line = $state.raw<Pt[]>([]);
  let said = $state('');
  const label = $derived(
    said || (arm === 'cut' ? 'Draw round what stays' : arm === 'loop' ? 'Draw round it. Tap to cancel' : arm ? 'Drag to draw it. Tap to cancel' : cropping ? 'Drag the photo in its frame' : note),
  );

  $effect(() => {
    if (!canvas || !sw || !sh) return;
    canvas.width = Math.round(sw * dpr);
    canvas.height = Math.round(sh * dpr);
    letters.arrived();
    void layouts.arrived;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawBeside(ctx, parked, at, layouts.picture);
    drawPage(ctx, page, at, layouts.picture);
  });

  // --- fingers ---------------------------------------------------------------

  type Drag = { kind: 'move' | 'size' | 'turn' | 'slide'; it: Item; start: Pt; at: Rect; moved: boolean; /** Begun on its trash can. */ bin?: boolean } | { kind: 'draw'; at: Rect; start: Pt; moved: boolean } | { kind: 'pan'; view: typeof view; start: Pt; moved: boolean };
  const down = new Map<number, Pt>();
  let drag: Drag | null = null;
  let pinch: { view: typeof view; apart: number; mid: Pt } | null = null;
  let tapped = 0;
  let hover = $state('default');

  const place = (e: PointerEvent | WheelEvent | { clientX: number; clientY: number }): Pt => {
    const b = root.getBoundingClientRect();
    return [e.clientX - b.left, e.clientY - b.top];
  };
  const onPage = (p: Pt, on = at): Pt => [p[0] - on.x, p[1] - on.y];
  const between = () => {
    const [a, b] = [...down.values()];
    return { apart: Math.max(8, Math.hypot(a[0] - b[0], a[1] - b[1])), mid: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] as Pt };
  };

  /** Where on the page a point of the screen is, as shares of it; null beside it. */
  export function spot(clientX: number, clientY: number): Pt | null {
    const on = place({ clientX, clientY });
    // Zoomed in, the page goes on past the stage.
    if (on[0] < 0 || on[1] < 0 || on[0] > sw || on[1] > sh) return null;
    const p = onPage(on);
    const q: Pt = [p[0] / at.w, p[1] / at.h];
    return q.every((v) => v >= 0 && v <= 1) ? q : null;
  }

  /** How large a photo put on the page now would be on the screen. */
  export function landing(slot: string): { w: number; h: number } {
    const [w, h] = placedPhoto(slot, layouts.ratio(slot), page).size;
    const long = Math.max(at.w, at.h);
    return { w: w * long, h: h * long };
  }

  function grab(q: Pt, slack: number): 'size' | 'turn' | null {
    if (!item || !box) return null;
    const far = (h: Pt) => Math.hypot(q[0] - h[0], q[1] - h[1]);
    if (far(corner(box, item)) < slack) return 'size';
    if (!cropping && far(knob(box, item)) < slack) return 'turn';
    return null;
  }
  /** The one in hand first, then from the top down. */
  function under(q: Pt, slack: number): Item | null {
    if (item && lands(item, q, at, slack, linesOf(item))) return item;
    if (cropping) return null;
    return [...page.items].reverse().map(shown).find((i) => !i.off && lands(i, q, at, slack, linesOf(i))) ?? null;
  }

  function undo() {
    if (drag?.moved && 'it' in drag) layouts.change(drag.it);
    drag = null;
    turning = null;
    line = [];
    guides = {};
    said = '';
  }

  function pressed(e: PointerEvent) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    e.preventDefault();
    (document.activeElement as HTMLElement | null)?.blur();
    if (e.isPrimary) {
      down.clear();
      drag = pinch = null;
    }
    root.setPointerCapture(e.pointerId);
    const p = place(e);
    down.set(e.pointerId, p);
    if (down.size === 2) {
      // A second finger: what the first began was not meant.
      undo();
      pinch = { view: { ...view }, ...between() };
      return;
    }
    if (down.size > 2) return;
    const slack = e.pointerType === 'mouse' ? 12 : 22;
    const q = onPage(p);
    if (arm) {
      drag = { kind: 'draw', at, start: q, moved: false };
      line = [q];
      return;
    }
    // The trash can lies on the photo, which can be dragged by it too: near the edge it
    // may cover all there is to take hold of.
    if (item && (e.target as Element).closest('.bin')) {
      drag = { kind: 'move', it: item, start: p, at, moved: false, bin: true };
      return;
    }
    const handle = grab(q, slack);
    if (handle && item) {
      drag = { kind: handle, it: item, start: p, at, moved: false };
      if (handle === 'turn') turning = side;
      return;
    }
    const found = under(q, slack);
    const twice = e.timeStamp - tapped < 320;
    tapped = e.timeStamp;
    if (found) {
      if (layouts.sel !== found.id) cropping = false;
      layouts.sel = found.id;
      drag = { kind: cropping ? 'slide' : 'move', it: found, start: p, at, moved: false };
      return;
    }
    if (twice) fit();
    layouts.sel = null;
    cropping = false;
    if (view.z > 1) drag = { kind: 'pan', view: { ...view }, start: p, moved: false };
  }

  /** The lines things settle on: the page's, and the others' edges and middles. */
  function linesFor(it: Item, side: 'x' | 'y'): number[] {
    const [size, margin] = side === 'x' ? [at.w, (0.25 / page.w) * at.w] : [at.h, (0.25 / page.h) * at.h];
    const others = page.items.flatMap((i) => {
      if (i.id === it.id || i.off || i.angle || beside(i, at, linesOf(i))) return [];
      const b = boxFor(i, at, linesOf(i));
      return side === 'x' ? [b.x, b.x + b.w / 2, b.x + b.w] : [b.y, b.y + b.h / 2, b.y + b.h];
    });
    return [0, margin, size / 2, size - margin, size, ...others];
  }

  function dragged(e: PointerEvent) {
    const p = place(e);
    if (!down.has(e.pointerId)) {
      if (e.pointerType === 'mouse') hover = cursorAt(onPage(p));
      return;
    }
    down.set(e.pointerId, p);
    if (pinch) {
      if (down.size < 2) return;
      const now = between();
      look(pinch.view, now.apart / pinch.apart, pinch.mid, [now.mid[0] - pinch.mid[0], now.mid[1] - pinch.mid[1]]);
      return;
    }
    if (!drag) return;
    if (drag.kind === 'draw') {
      const on = drag.at;
      const more = (e.getCoalescedEvents?.() ?? [e]).map((ev) => onPage(place(ev), on));
      drag.moved = true;
      line = arm === 'rect' || arm === 'ellipse' || arm === 'line' ? [line[0], more.at(-1) ?? line[0]] : [...line, ...more];
      return;
    }
    const [dx, dy] = [p[0] - drag.start[0], p[1] - drag.start[1]];
    // A few pixels of wobble is still a tap.
    if (!drag.moved && Math.hypot(dx, dy) < 4) return;
    drag.moved = true;
    if (drag.kind === 'pan') return look(drag.view, 1, drag.start, [dx, dy]);
    const { it, at: on } = drag;
    const lines = linesOf(it);
    if (drag.kind === 'slide') {
      layouts.change(slid(it as PhotoItem, dx, dy, on), false);
    } else if (drag.kind === 'turn') {
      const c = middle(boxFor(it, on, lines));
      const q = onPage(p, on);
      const up = (Math.atan2(q[0] - c[0], c[1] - q[1]) * 180) / Math.PI;
      const raw = turning !== 'below' ? up : up > 0 ? up - 180 : up + 180;
      const near = Math.round(raw / 45) * 45;
      const angle = Math.abs(raw - near) < 3 ? near : Math.round(raw * 2) / 2;
      said = `${angle}°`;
      layouts.change({ ...it, angle: angle || undefined }, false);
    } else if (drag.kind === 'size') {
      let to = onPage(p, on);
      if (!it.angle && it.kind !== 'text') {
        const x = snap([to[0]], linesFor(it, 'x'), 6);
        const y = snap([to[1]], linesFor(it, 'y'), 6);
        // A photo keeps its shape, so one side alone may settle.
        const one = it.kind === 'photo' && !cropping;
        to = [to[0] + (x?.[0] ?? 0), to[1] + (y && !(one && x) ? y[0] : 0)];
        guides = { x: x?.[1], y: one && x ? undefined : y?.[1] };
      }
      const next = pulledTo(it, to, on, cropping, lines);
      const b = boxFor(next, on, lines);
      said = layouts.sides((b.w / on.w) * page.w, (b.h / on.h) * page.h);
      layouts.change(next, false);
    } else {
      let next = movedBy(it, dx, dy, on, lines);
      if (!it.angle) {
        const b = boxFor(next, on, lines);
        const x = snap([b.x, b.x + b.w / 2, b.x + b.w], linesFor(it, 'x'), 6);
        const y = snap([b.y, b.y + b.h / 2, b.y + b.h], linesFor(it, 'y'), 6);
        guides = { x: x?.[1], y: y?.[1] };
        if (x || y) next = movedBy(next, x?.[0] ?? 0, y?.[0] ?? 0, on, lines);
      }
      // Off the page if they like, but never where it could not be taken hold of again.
      layouts.change(reined(next, on, room, lines), false);
    }
  }

  function released(e: PointerEvent) {
    down.delete(e.pointerId);
    if (pinch) {
      if (!down.size) pinch = null;
      return;
    }
    const d = drag;
    drag = null;
    turning = null;
    if (e.type === 'pointercancel') {
      if (d?.moved && 'it' in d) layouts.change(d.it);
    } else if (d?.kind === 'draw') {
      drew(d.at);
    } else if (d?.moved && 'it' in d) {
      const it = layouts.item;
      if (it) layouts.change(reined(it, d.at, room, linesOf(it)));
      else layouts.set(layouts.page);
    } else if (d && 'bin' in d) {
      layouts.drop(d.it.id);
    }
    line = [];
    guides = {};
    said = '';
  }

  function drew(on: Rect) {
    const far = Math.max(...line.map((q) => Math.hypot(q[0] - line[0][0], q[1] - line[0][1])));
    // A tap: nothing drawn after all.
    if (far < 8 && arm !== 'cut') arm = null;
    if (far < 8 || !arm) return;
    if (arm === 'cut') {
      const next = item?.kind === 'photo' ? cutAlong(item, line, on) : null;
      if (next) layouts.change(next);
    } else if (arm === 'line') {
      layouts.put(drawnLine(line[0], line[1], on));
    } else {
      const made = drawnShape(arm, line, on);
      if (made) {
        const { off: _o, ...figure } = made;
        layouts.put({ ...figure, id: freshId() } as Item);
      }
    }
    arm = null;
  }

  /** Look closer by `k` about `p`, moved by `by`; no further out than all of it. */
  function look(was: typeof view, k: number, p: Pt, by: Pt = [0, 0]) {
    const z = Math.min(most, Math.max(1, was.z * k));
    if (z <= 1.001) return void fit();
    const q = z / was.z;
    const to = (v: number, from: number, size: number, move: number) => {
      const next = from - size / 2 + move - (from - size / 2 - v) * q;
      const most = size * z * 0.5;
      return Math.min(most, Math.max(-most, next));
    };
    view = { z, x: to(was.x, p[0], sw, by[0]), y: to(was.y, p[1], sh, by[1]) };
  }
  const wheel = (el: HTMLElement) => {
    const on = (e: WheelEvent) => {
      e.preventDefault();
      // A trackpad's pinch comes as a wheel with Ctrl.
      look(view, Math.exp(-e.deltaY * (e.ctrlKey ? 0.01 : 0.0015)), place(e));
    };
    el.addEventListener('wheel', on, { passive: false });
    return () => el.removeEventListener('wheel', on);
  };

  function cursorAt(q: Pt): string {
    if (arm) return 'crosshair';
    const h = grab(q, 12);
    if (h) return h === 'turn' ? 'grab' : item?.kind === 'text' ? 'ew-resize' : 'nwse-resize';
    return under(q, 12) ? 'move' : 'default';
  }
  const drawing = $derived(line.length > 1 && (arm === 'rect' || arm === 'ellipse') ? { x: Math.min(line[0][0], line[1][0]), y: Math.min(line[0][1], line[1][1]), w: Math.abs(line[0][0] - line[1][0]), h: Math.abs(line[0][1] - line[1][1]) } : null);
</script>

<div
  class="stage"
  bind:this={root}
  bind:clientWidth={sw}
  bind:clientHeight={sh}
  style:cursor={hover}
  onpointerdown={pressed}
  onpointermove={dragged}
  onpointerup={released}
  onpointercancel={released}
  role="presentation"
  {@attach wheel}
>
  <div class="sheet" style:left="{at.x}px" style:top="{at.y}px" style:width="{at.w}px" style:height="{at.h}px"></div>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <svg aria-hidden="true">
    <g transform="translate({at.x} {at.y})">
      {#if guides.x !== undefined}<line class="guide" x1={guides.x} x2={guides.x} y1="0" y2={at.h} />{/if}
      {#if guides.y !== undefined}<line class="guide" y1={guides.y} y2={guides.y} x1="0" x2={at.w} />{/if}
      {#each parked as it (it.id)}
        {const b = $derived(boxFor(it, at, linesOf(it)))}
        {#if it.id !== item?.id}<rect class="beside" x={b.x} y={b.y} width={b.w} height={b.h} transform="rotate({it.angle ?? 0} {b.x + b.w / 2} {b.y + b.h / 2})" />{/if}
      {/each}
      {#if item && box && !arm}
        {const [c, k] = $derived([corner(box, item), knob(box, item)])}
        {const top = $derived(onStem(box, item, side === 'below' ? box.y + box.h : box.y))}
        <g transform="rotate({item.angle ?? 0} {box.x + box.w / 2} {box.y + box.h / 2})">
          <rect class="halo" x={box.x} y={box.y} width={box.w} height={box.h} />
          <rect class={['box', { cropping }]} x={box.x} y={box.y} width={box.w} height={box.h} />
        </g>
        {#if !cropping}
          <line class="halo" x1={top[0]} y1={top[1]} x2={k[0]} y2={k[1]} />
          <line class="stem" x1={top[0]} y1={top[1]} x2={k[0]} y2={k[1]} />
          <circle cx={k[0]} cy={k[1]} r="8" />
        {/if}
        <rect class="grab" x={c[0] - 7.5} y={c[1] - 7.5} width="15" height="15" rx="4" />
      {/if}
      {#if drawing && arm === 'ellipse'}
        <ellipse class="drawn" cx={drawing.x + drawing.w / 2} cy={drawing.y + drawing.h / 2} rx={drawing.w / 2} ry={drawing.h / 2} />
      {:else if drawing}
        <rect class="drawn" x={drawing.x} y={drawing.y} width={drawing.w} height={drawing.h} />
      {:else if line.length > 1}
        <polyline class="drawn" points={line.map((p) => p.join()).join(' ')} />
      {/if}
    </g>
  </svg>
  {#if tag}
    <div class={['tag', { big: (tag.scale ?? 0) > OVER }]} style:left="{tag.x}px" style:top="{tag.y}px">
      {#if tag.scale !== null}<span>{percent(tag.scale)}</span>{/if}
      {#if tag.scale !== null && tag.which}<i></i>{/if}
      {#if tag.which}<span>{tag.which}</span>{/if}
    </div>
  {/if}
  {#if bin && item?.kind === 'photo'}
    {const name = $derived(layouts.slotOf(item.slot)?.name ?? 'Photo')}
    <!-- A finger's tap on it is the stage's (pressed, released); a key's click its own. -->
    <button class="bin" style:left="{bin[0]}px" style:top="{bin[1]}px" title="Take it off the page (it stays in the strip)" aria-label="Take {name} off the page" onclick={(e) => e.detail === 0 && item && layouts.drop(item.id)}><Trash2 size={15} strokeWidth={2} /></button>
  {/if}
  {#if lens}<PageLens bind:spot={lens} {at} z={view.z < z100 * 0.7 ? z100 / view.z : 2} stage={{ w: sw, h: sh }} />{/if}
  {#if label}<div class="say" role="status">{label}</div>{/if}
</div>

<style>
  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: var(--stage);
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }

  .sheet {
    position: absolute;
    box-shadow:
      0 1px 3px rgb(0 0 0 / 0.35),
      0 6px 20px rgb(0 0 0 / 0.3);
  }

  canvas,
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }

  svg {
    fill: none;
    overflow: visible;
  }

  .halo {
    stroke: rgb(0 0 0 / 0.55);
    stroke-width: 3;
  }

  .box,
  .stem {
    stroke: #fff;
    stroke-width: 1.25;
  }

  .beside {
    stroke: #fff;
    stroke-width: 1.25;
    stroke-opacity: 0.6;
  }

  .cropping {
    stroke-dasharray: 5 4;
  }

  circle,
  .grab {
    fill: #fff;
    stroke: var(--accent);
    stroke-width: 2.5;
  }

  .guide {
    stroke: #d79921;
    stroke-width: 1.5;
  }

  .drawn {
    stroke: var(--accent);
    stroke-width: 2.5;
  }

  .tag {
    position: absolute;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 2px 7px;
    border-radius: 5px;
    background: rgb(0 0 0 / 0.68);
    color: #fff;
    font-size: 0.76rem;
    font-weight: 600;
    line-height: 1.5;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    pointer-events: none;
  }

  .tag i {
    width: 1px;
    height: 11px;
    background: currentColor;
    opacity: 0.45;
  }

  .big {
    background: #fabd2f;
    color: #1d2021;
  }

  /* The strip's (FilmStrip), a little larger. */
  .bin {
    position: absolute;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    min-width: 0;
    min-height: 0;
    padding: 0;
    border-radius: 50%;
    background: var(--card);
    color: var(--label-red);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.45);
    transform: translate(-50%, -50%);
    cursor: pointer;
  }

  /* A bigger target than it looks. */
  .bin::before {
    content: '';
    position: absolute;
    inset: -7px;
  }

  .say {
    position: absolute;
    left: 50%;
    bottom: 10px;
    transform: translateX(-50%);
    padding: 4px 13px;
    border-radius: 99px;
    background: rgb(20 20 20 / 0.78);
    color: #eee;
    font-size: 0.8rem;
    white-space: nowrap;
    pointer-events: none;
  }
</style>
