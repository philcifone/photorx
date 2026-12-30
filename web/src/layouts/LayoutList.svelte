<!-- What is on a layout's page, as the crop screen's Canvas tab lists its things
     (rx-ui's CanvasTray): the background, then each thing in the order it is laid
     down, so the last is on top. A row is dragged by its grip, its LED shows or
     hides it, and a tap on its name opens its settings. -->
<script lang="ts">
  import Aperture from '@lucide/svelte/icons/aperture';
  import Circle from '@lucide/svelte/icons/circle';
  import Copy from '@lucide/svelte/icons/copy';
  import Crop from '@lucide/svelte/icons/crop';
  import FileIcon from '@lucide/svelte/icons/file';
  import FlipHorizontal2 from '@lucide/svelte/icons/flip-horizontal-2';
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import ImageIcon from '@lucide/svelte/icons/image';
  import Lasso from '@lucide/svelte/icons/lasso';
  import LayoutTemplate from '@lucide/svelte/icons/layout-template';
  import Minus from '@lucide/svelte/icons/minus';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Ruler from '@lucide/svelte/icons/ruler';
  import Scissors from '@lucide/svelte/icons/scissors';
  import Square from '@lucide/svelte/icons/square';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Type from '@lucide/svelte/icons/type';
  import SliderRow from 'rx-ui/SliderRow.svelte';
  import TextCard from 'rx-ui/TextCard.svelte';
  import { tip } from 'rx-ui/hold';
  import { newText } from 'rx-ui/letters';
  import { SLIDER_STEPS } from 'rx-ui/slider';
  import { tick } from 'svelte';
  import FillCard from './FillCard.svelte';
  import type { Arm } from './LayoutStage.svelte';
  import { layouts } from './layouts.svelte';
  import { OVER, SIZES, clamp, freshId, nameOf, percent, resizedPage, zoomOf, zoomed, type Fill, type Item, type PhotoItem, type ShapeItem } from './page';

  let { arm = $bindable(null), cropping = $bindable(false), onedit, ondelete }: { arm?: Arm; cropping?: boolean; onedit: (slot: string) => void; ondelete: () => void } = $props();

  const page = $derived(layouts.page);
  let list: HTMLElement;
  /** Which of the two rows that are no things is open. */
  let other = $state<'page' | 'background' | null>(null);
  /** Asked before the layout goes for good. */
  let sure = $state(false);
  const flip = (which: 'page' | 'background') => {
    sure = false;
    other = other === which ? null : which;
    layouts.sel = null;
    cropping = false;
  };
  $effect(() => {
    const id = layouts.sel;
    if (id === null) return;
    other = null;
    // Picked on the page: its card comes into sight.
    void tick().then(() => list?.querySelector(`[data-row="${id}"]`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }));
  });

  /** What the Add row draws with. Another is a line here, and what LayoutStage's
   *  `drew` makes of it. */
  const SHAPES = [
    { id: 'rect', name: 'Rectangle', Icon: Square },
    { id: 'ellipse', name: 'Ellipse', Icon: Circle },
    { id: 'loop', name: 'Loop', Icon: Lasso },
    { id: 'line', name: 'Line', Icon: Minus },
  ] as const;
  const iconOf = (it: Item) => (it.kind === 'photo' ? (layouts.slotOf(it.slot)?.layout_id ? LayoutTemplate : ImageIcon) : it.kind === 'text' ? Type : it.rule ? Minus : it.shape === 'rect' ? Square : it.shape === 'ellipse' ? Circle : Lasso);
  const called = (it: Item) => (it.kind === 'photo' ? (layouts.slotOf(it.slot)?.name ?? 'Photo') : nameOf(it));

  function pick(id: string) {
    cropping = false;
    if (arm === 'cut') arm = null;
    layouts.sel = layouts.sel === id ? null : id;
  }
  function addText() {
    arm = null;
    layouts.put({ id: freshId(), kind: 'text', color: '#161616', ...newText('Text', page.w, page.h) });
  }

  // --- the page's size ---
  let w = $state('');
  let h = $state('');
  let dpi = $state('');
  $effect(() => {
    [w, h, dpi] = [String(page.w), String(page.h), String(page.dpi)];
  });
  function resize(a: number, b: number) {
    if (a >= 1 && a <= 60 && b >= 1 && b <= 60) {
      if (a !== page.w || b !== page.h) layouts.set(resizedPage(page, a, b));
    } else [w, h] = [String(page.w), String(page.h)];
  }
  const typed = () => resize(Number(w.replace(',', '.')), Number(h.replace(',', '.')));
  function setDpi() {
    const n = Math.round(Number(dpi));
    if (n >= 36 && n <= 1200) layouts.set({ ...page, dpi: n });
    else dpi = String(page.dpi);
  }
  const land = $derived(page.w > page.h);

  // --- a shape's border: finer steps where it is thin ---
  const THICK = 0.1;
  const lineAt = (pos: number) => Math.round(THICK * (pos / SLIDER_STEPS) ** 2 * 1e5) / 1e5;
  const lineText = (v: number) => (v * 100).toFixed(1);
  function setInside(it: ShapeItem, fill: Fill | undefined, done: boolean) {
    // With neither, there would be nothing to see.
    layouts.change({ ...it, fill, ...(!fill && !it.line ? { line: 0.004, line_color: '#161616' } : {}) }, done);
  }
  function setLine(it: ShapeItem, line: number) {
    if (!line && !it.fill) return;
    layouts.change({ ...it, line: line || undefined, line_color: line ? (it.line_color ?? '#161616') : undefined }, false);
  }
  /** Its printed size, as sides of the page. */
  const inches = (it: PhotoItem) => it.size.map((v) => Number((v * Math.max(page.w, page.h)).toFixed(2))).join(' x ');
  const settle = () => layouts.set(layouts.page);

  /** A photo whole in its frame again: the frame grows back about its middle. */
  function uncrop(it: PhotoItem) {
    const [, , cw, ch] = it.crop ?? [0, 0, 1, 1];
    cropping = false;
    layouts.change({ ...it, crop: undefined, size: [it.size[0] / cw, it.size[1] / ch] });
  }
  /** Zoom's slider: 1 to 8 times, finer where it is near 1. */
  const zoomAt = (p: number) => 8 ** (p / SLIDER_STEPS);

  // --- dragging a row by its grip ---
  let held = $state<string | null>(null);
  function lift(e: PointerEvent, it: Item) {
    if (held !== null || (e.pointerType === 'mouse' && e.button !== 0)) return;
    e.preventDefault();
    const grip = e.currentTarget as HTMLElement;
    list.setPointerCapture(e.pointerId);
    layouts.sel = null;
    cropping = false;
    held = it.id;
    const was = page;
    const pane = grip.closest<HTMLElement>('.scroll-well');
    let [y, raf] = [e.clientY, 0];
    function frame() {
      raf = requestAnimationFrame(frame);
      const p = pane?.getBoundingClientRect();
      if (pane && p) pane.scrollTop += y < p.top + 36 ? -7 : y > p.bottom - 36 ? 7 : 0;
      const others = layouts.page.items.filter((i) => i.id !== it.id);
      const at = others.filter((i) => {
        const b = list.querySelector(`[data-row="${i.id}"]`)?.getBoundingClientRect();
        return b && y > b.top + b.height / 2;
      }).length;
      if (layouts.page.items.indexOf(layouts.page.items.find((i) => i.id === it.id)!) !== at) layouts.set({ ...layouts.page, items: [...others.slice(0, at), it, ...others.slice(at)] }, false);
    }
    const move = (ev: PointerEvent) => ev.pointerId === e.pointerId && (y = ev.clientY);
    const end = (ev: PointerEvent) => {
      if (ev.pointerId !== e.pointerId) return;
      cancelAnimationFrame(raf);
      layouts.set(ev.type === 'pointercancel' ? was : layouts.page);
      held = null;
      removeEventListener('pointermove', move);
      removeEventListener('pointerup', end);
      removeEventListener('pointercancel', end);
    };
    addEventListener('pointermove', move);
    addEventListener('pointerup', end);
    addEventListener('pointercancel', end);
    raf = requestAnimationFrame(frame);
  }
</script>

{#snippet turn(it: Item)}
  <SliderRow
    name="Turn"
    pos={Math.round((it.angle ?? 0) + 180)}
    max={360}
    defaultPos={180}
    middle
    value="{it.angle ?? 0}°"
    chars={6}
    rest={!it.angle}
    oninput={(p) => layouts.change({ ...it, angle: p - 180 || undefined }, false)}
    onchange={settle}
    onreset={() => layouts.change({ ...it, angle: undefined })}
  />
{/snippet}

{#snippet photoCard(it: PhotoItem)}
  {const slot = $derived(layouts.slotOf(it.slot))}
  {#if slot?.missing}<p class="dim">The photo's file is missing. It keeps its place here until the file is back.</p>{/if}
  {#if slot?.changed && !slot.missing}
    <button class="raised glow lit wide" onclick={() => layouts.update(it.slot)}><RefreshCw size={17} strokeWidth={1.75} />Update: its edit changed in the library</button>
  {/if}
  <div class="keys four">
    <button class="raised" disabled={slot?.missing} onclick={() => onedit(it.slot)} title={slot?.layout_id ? 'Open that layout' : "Edit this layout's copy"}><Aperture size={18} strokeWidth={1.75} />Edit</button>
    <button class={['raised glow', { lit: cropping }]} aria-pressed={cropping} onclick={() => (cropping = !cropping)}><Crop size={18} strokeWidth={1.75} />Crop</button>
    <button class={['raised glow', { lit: arm === 'cut' }]} aria-pressed={arm === 'cut'} onclick={() => (arm = arm === 'cut' ? null : 'cut')} title="Draw round the part that stays"><Scissors size={18} strokeWidth={1.75} />Cut out</button>
    <button class={['raised glow', { lit: it.flip }]} aria-pressed={!!it.flip} onclick={() => layouts.change({ ...it, flip: it.flip ? undefined : true })}><FlipHorizontal2 size={18} strokeWidth={1.75} />Flip</button>
  </div>
  {const scale = $derived(layouts.scale(it))}
  <div>
    <div class="fact"><span class="dim">Size</span><span>{inches(it)} in</span></div>
    {#if scale !== null}
      <div class="fact"><span class="dim">Scale</span><span class={{ over: scale > OVER }}>{percent(scale)}</span></div>
      {#if scale > OVER}<p class="dim">Larger than its pixels: it prints at {Math.round(page.dpi / scale)} DPI.</p>{/if}
    {/if}
  </div>
  {#if cropping}
    <SliderRow
      name="Zoom"
      pos={Math.round((Math.log(clamp(zoomOf(it), 1, 8)) / Math.log(8)) * SLIDER_STEPS)}
      max={SLIDER_STEPS}
      value={zoomOf(it).toFixed(2)}
      chars={4}
      rest={zoomOf(it) <= 1.001}
      oninput={(p) => layouts.change(zoomed(it, zoomAt(p)), false)}
      onchange={settle}
    />
  {/if}
  {#if it.crop || it.cut}
    <div class="keys">
      {#if it.crop}<button class="raised" onclick={() => uncrop(it)}>Whole photo</button>{/if}
      {#if it.cut}<button class="raised" onclick={() => layouts.change({ ...it, cut: undefined })}>Undo the cutout</button>{/if}
    </div>
  {/if}
{/snippet}

{#snippet lineCard(it: ShapeItem & { size: number[] })}
  <SliderRow
    name="Width"
    pos={Math.round(Math.sqrt(it.size[1] / THICK) * SLIDER_STEPS)}
    max={SLIDER_STEPS}
    value={lineText(it.size[1])}
    chars={4}
    at={(p) => lineText(lineAt(p))}
    oninput={(p) => layouts.change({ ...it, size: [it.size[0], Math.max(0.0005, lineAt(p))] } as ShapeItem, false)}
    onchange={settle}
  />
  <FillCard fill={it.fill} label="The line's color" onchange={(f, done) => f && layouts.change({ ...it, fill: f }, done)} />
{/snippet}

{#snippet shapeCard(it: ShapeItem)}
  {#if it.shape !== 'path'}
    <div class="segmented" role="radiogroup" aria-label="Shape">
      <button role="radio" aria-checked={it.shape === 'rect'} class={{ on: it.shape === 'rect' }} onclick={() => layouts.change({ ...it, shape: 'rect' })}>Rectangle</button>
      <button role="radio" aria-checked={it.shape === 'ellipse'} class={{ on: it.shape === 'ellipse' }} onclick={() => layouts.change({ ...it, shape: 'ellipse' })}>Ellipse</button>
    </div>
  {/if}
  <h4>Inside</h4>
  <FillCard fill={it.fill} label="Inside" none="None" onchange={(f, done) => setInside(it, f, done)} />
  <h4>Border</h4>
  <SliderRow
    name="Width"
    pos={Math.round(Math.sqrt((it.line ?? 0) / THICK) * SLIDER_STEPS)}
    max={SLIDER_STEPS}
    value={lineText(it.line ?? 0)}
    chars={4}
    rest={!it.line}
    at={(p) => lineText(lineAt(p))}
    oninput={(p) => setLine(it, lineAt(p))}
    onchange={settle}
  />
  {#if it.line}<FillCard fill={it.line_color} label="The border's color" onchange={(f, done) => layouts.change({ ...it, line_color: f }, done)} />{/if}
{/snippet}

<div class="list" bind:this={list}>
  <div class="item">
    <div class="head">
      <span class="grip none"></span>
      <button class="name" aria-expanded={other === 'page'} onclick={() => flip('page')}><Ruler size={18} strokeWidth={1.75} /><span>{layouts.name}</span></button>
      <span class="facts">{page.w} x {page.h} in</span>
    </div>
    {#if other === 'page'}
      <div class="body">
        <label class="line">Name<input type="text" value={layouts.name} maxlength="120" onchange={(e) => layouts.rename(e.currentTarget.value)} /></label>
        <div class="chips">
          {#each SIZES.map(([a, b]) => (land ? [b, a] : [a, b])) as [a, b] (`${a}x${b}`)}
            <button class={['raised glow', { lit: a === page.w && b === page.h }]} onclick={() => resize(a, b)}>{a} x {b}</button>
          {/each}
        </div>
        <div class="line">
          <span>Inches</span>
          <span class="pair"><input type="text" inputmode="decimal" aria-label="Width in inches" bind:value={w} onchange={typed} /> x <input type="text" inputmode="decimal" aria-label="Height in inches" bind:value={h} onchange={typed} /></span>
        </div>
        <div class="line"><span>Landscape</span><input type="checkbox" class="switch" aria-label="Landscape" checked={land} disabled={page.w === page.h} onchange={() => resize(page.h, page.w)} /></div>
        <label class="line">DPI<input class="short" type="text" inputmode="numeric" bind:value={dpi} onchange={setDpi} /></label>
        <label class="line"><span>Bleed and crop marks<br /><span class="dim">For a print shop: 1/8 inch more on every side</span></span><input type="checkbox" class="switch" checked={!!page.bleed} onchange={() => layouts.set({ ...page, bleed: page.bleed ? undefined : true })} /></label>
        {#if sure}
          <p class="dim">The layout goes for good. Your photos and what was exported from it stay.</p>
          <div class="keys two"><button class="raised" onclick={() => (sure = false)}>Keep it</button><button class="button danger" onclick={ondelete}>Delete it</button></div>
        {:else}
          <button class="raised wide" onclick={() => (sure = true)}><Trash2 size={17} strokeWidth={1.75} />Delete this layout</button>
        {/if}
      </div>
    {/if}
  </div>

  <div class="adds">
    <span class="grow">Add</span>
    {#each SHAPES as { id, name, Icon } (id)}
      <button class={['raised glow', { lit: arm === id }]} aria-pressed={arm === id} onclick={() => (arm = arm === id ? null : id)} title={name} aria-label={name} {@attach tip}><Icon size={19} strokeWidth={1.75} /></button>
    {/each}
    <button class="raised glow" onclick={addText} title="Text" aria-label="Text" {@attach tip}><Type size={19} strokeWidth={1.75} /></button>
  </div>

  <div class="item">
    <div class="head">
      <span class="grip none"></span>
      <button class="name" aria-expanded={other === 'background'} onclick={() => flip('background')}><FileIcon size={18} strokeWidth={1.75} /><span>Background</span></button>
      <span class="dot" style:background={typeof page.fill === 'string' ? page.fill : `linear-gradient(${page.fill.from}, ${page.fill.to})`}></span>
    </div>
    {#if other === 'background'}
      <div class="body"><FillCard fill={page.fill} label="Background" onchange={(f, done) => f && layouts.set({ ...page, fill: f }, done)} /></div>
    {/if}
  </div>

  {#each page.items as it (it.id)}
    {const Icon = $derived(iconOf(it))}
    {const name = $derived(called(it))}
    {const mine = $derived(layouts.sel === it.id)}
    {const on = $derived(it.kind === 'photo' ? layouts.copies(it.slot) : [])}
    {const scale = $derived(it.kind === 'photo' ? layouts.scale(it) : null)}
    <div class={['item', { hid: it.off, held: held === it.id }]} data-row={it.id}>
      <div class="head">
        <span class="grip" onpointerdown={(e) => lift(e, it)} role="presentation" title="Drag up or down: the last is on top"><GripVertical size={18} strokeWidth={1.75} /></span>
        <button class="name" onclick={() => pick(it.id)} aria-expanded={mine}><Icon size={18} strokeWidth={1.75} /><span>{name}</span>{#if on.length > 1}<em>{on.findIndex((i) => i.id === it.id) + 1} of {on.length}</em>{/if}</button>
        {#if scale !== null}<span class={['facts', { over: scale > OVER }]}>{percent(scale)}</span>{/if}
        {#if it.kind === 'photo' && layouts.slotOf(it.slot)?.changed}<span class="new" title="Its edit changed in the library"><RefreshCw size={15} strokeWidth={2} /></span>{/if}
        <button class={['raised hk', { lit: !it.off }]} role="switch" aria-checked={!it.off} aria-label="Show {name}" title="Show it" onclick={() => layouts.change({ ...it, off: it.off ? undefined : true })}><i class="led"></i></button>
      </div>
      {#if mine}
        <div class="body">
          {#if it.kind === 'photo'}
            {@render photoCard(it)}
          {:else if it.kind === 'text'}
            <TextCard text={it} onchange={(patch, done) => layouts.change({ ...it, ...patch, color: it.color }, done)} />
            <FillCard fill={it.color} label="The words' color" onchange={(f, done) => f && layouts.change({ ...it, color: f }, done)} />
          {:else if it.rule && it.shape === 'rect'}
            {@render lineCard(it)}
          {:else}
            {@render shapeCard(it)}
          {/if}
          {@render turn(it)}
          <div class="ends">
            <button class="raised copy" onclick={() => layouts.another(it)} title="Duplicate (Ctrl+D)" aria-label="Duplicate {name}" {@attach tip}><Copy size={18} strokeWidth={1.75} /></button>
            <button class="icon danger" onclick={() => layouts.drop(it.id)} title="Delete" aria-label="Delete {name}" {@attach tip}><Trash2 size={18} strokeWidth={1.75} /></button>
          </div>
        </div>
      {/if}
    </div>
  {/each}
</div>

<style>
  /* CanvasTray's own looks, from here to `.body`. */
  .adds,
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .adds {
    margin: 2px 2px 12px;
  }

  .adds .raised {
    display: grid;
    place-items: center;
    width: 48px;
    height: 40px;
    padding: 0;
  }

  .grow {
    flex: 1;
    font-size: 0.85rem;
    color: var(--fg-dim);
  }

  .item {
    --under: var(--card);
    margin: 0 0 10px;
    border-radius: var(--radius-lg, 14px);
    background: var(--card);
    box-shadow: var(--raised-low, var(--raised));
  }

  .held {
    outline: 2.5px solid var(--accent);
  }

  .head {
    gap: 2px;
    min-height: 46px;
    padding: 0 10px 0 2px;
  }

  .grip {
    flex: none;
    display: grid;
    place-items: center;
    width: 34px;
    min-height: 44px;
    color: var(--fg-dim);
    cursor: grab;
    touch-action: none;
  }

  .grip.none {
    width: 14px;
    cursor: default;
  }

  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: flex-start;
    gap: 9px;
    min-height: 44px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg);
    font-family: var(--font-head, inherit);
    font-size: 1.05rem;
    text-align: left;
  }

  .name span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name :global(svg) {
    flex: none;
    color: var(--fg-dim);
  }

  .hid .name {
    opacity: 0.45;
  }

  .hk {
    flex: none;
    display: grid;
    place-items: center;
    width: 44px;
    height: 26px;
    min-width: 0;
    min-height: 0;
    padding: 0;
  }

  .led {
    width: 20px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--fg) 24%, transparent);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }

  .lit .led {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }

  .dot {
    flex: none;
    width: 24px;
    height: 24px;
    margin-right: 7px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(128 128 128 / 0.55);
  }

  .ends {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .ends .copy {
    display: grid;
    place-items: center;
    width: 46px;
    height: 38px;
    padding: 0;
  }

  .body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
    padding: 2px 14px 14px;
  }

  /* A layout's own. */
  .facts {
    flex: none;
    margin-right: 6px;
    color: var(--fg-dim);
    font-size: 0.88rem;
  }

  .name em {
    flex: none;
    color: var(--fg-dim);
    font-family: var(--font);
    font-size: 0.78rem;
    font-style: normal;
  }

  .fact {
    display: flex;
    justify-content: space-between;
    gap: 14px;
    font-size: 0.9rem;
    line-height: 1.7;
    font-variant-numeric: tabular-nums;
  }

  /* Printed larger than its pixels. */
  .over {
    color: #b57614;
  }
  :global([data-theme='dark']) .over {
    color: #fabd2f;
  }

  .new {
    flex: none;
    display: grid;
    margin-right: 8px;
    color: var(--label-yellow);
  }

  h4 {
    margin: 4px 0 -4px;
    font-size: 0.95rem;
  }

  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    min-height: 40px;
  }

  .line input[type='text'] {
    min-width: 0;
    height: 38px;
    font-size: 16px;
  }

  .pair input,
  .line .short {
    width: 68px;
    text-align: center;
  }

  .dim {
    margin: 0;
    color: var(--fg-dim);
    font-size: 0.86rem;
  }

  .chips,
  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .chips .raised,
  .keys .raised,
  .wide {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 38px;
    padding: 0 12px;
  }

  .four {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }

  .keys .raised {
    flex: 1 1 auto;
  }
</style>
