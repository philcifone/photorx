<!-- What is on a layout's page: the page itself, what can be added, then its layers,
     as the edit page lists its steps (StepStack): their heading with its keys, the
     background, and each thing as a card in the order it is laid down, so the last
     is on top. A tap on a card's name opens its settings, its LED shows or hides it,
     and held it lifts into Edit mode (LayerEdit). -->
<script lang="ts">
  import Aperture from '@lucide/svelte/icons/aperture';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import Circle from '@lucide/svelte/icons/circle';
  import Copy from '@lucide/svelte/icons/copy';
  import Crop from '@lucide/svelte/icons/crop';
  import FileIcon from '@lucide/svelte/icons/file';
  import FlipHorizontal2 from '@lucide/svelte/icons/flip-horizontal-2';
  import ImageIcon from '@lucide/svelte/icons/image';
  import Lasso from '@lucide/svelte/icons/lasso';
  import Layers from '@lucide/svelte/icons/layers';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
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
  import { closeGap } from 'rx-ui/closegap';
  import { liftInto } from 'rx-ui/dragrows';
  import { tip } from 'rx-ui/hold';
  import { newText } from 'rx-ui/letters';
  import { SLIDER_STEPS } from 'rx-ui/slider';
  import { tick, untrack, type Snippet } from 'svelte';
  import EdgeTab from '../editor/components/EdgeTab.svelte';
  import ListHead from '../editor/components/ListHead.svelte';
  import { edgeTab } from '../editor/lib/edgetab.svelte';
  import FillCard from './FillCard.svelte';
  import LayerEdit from './LayerEdit.svelte';
  import LedKey from './LedKey.svelte';
  import type { Arm } from './LayoutStage.svelte';
  import { layouts } from './layouts.svelte';
  import { OVER, SIZES, clamp, freshId, nameOf, percent, resizedPage, zoomOf, zoomed, type Fill, type Item, type PhotoItem, type ShapeItem } from './page';

  let { arm = $bindable(null), cropping = $bindable(false), anchor, away, head, onedit, ondelete }: { arm?: Arm; cropping?: boolean; /** The panel: the add tab stands at its foot. */ anchor: HTMLElement | undefined; /** No add tab now. */ away: boolean; /** The Canvas keys, over it all. */ head: Snippet; onedit: (slot: string) => void; ondelete: () => void } = $props();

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
  /** The layers whose cards are open. Picking one closes the one before it, unless
   *  several were opened together. */
  let opened = $state.raw<ReadonlySet<string>>(new Set());
  const items = $derived(page.items);
  $effect(() => {
    const id = layouts.sel;
    untrack(() => {
      const many = opened.size > 1;
      if (id === null) {
        if (!many) opened = new Set();
        return;
      }
      opened = new Set(many ? [...opened, id] : [id]);
      if (!many) other = null;
      stopEditing();
      // Picked on the page: its card comes into sight.
      void tick().then(() => list?.querySelector(`[data-row="${id}"]`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }));
    });
  });

  // --- the heading's keys: every card folded or opened, and Edit mode ---
  const LAYERS = { one: 'layer', many: 'layers' };
  const folded = $derived(other !== 'background' && !items.some((i) => opened.has(i.id)));
  function fold() {
    const open = folded;
    layouts.sel = null;
    cropping = false;
    opened = new Set(open ? items.map((i) => i.id) : []);
    if (other !== 'page') other = open ? 'background' : null;
  }
  let editing = $state(false);
  let picked = $state<string[]>([]);
  function startEditing() {
    layouts.sel = arm = null;
    cropping = false;
    picked = [];
    editing = true;
  }
  function stopEditing() {
    editing = false;
    picked = [];
  }

  // --- the add tab, the edit page's, with these few in its one column ---
  /** What is drawn on the page. Another is a line here, and what LayoutStage's
   *  `drew` makes of it. */
  const SHAPES = [
    { id: 'rect', name: 'Rectangle', Icon: Square },
    { id: 'ellipse', name: 'Ellipse', Icon: Circle },
    { id: 'loop', name: 'Loop', Icon: Lasso },
    { id: 'line', name: 'Line', Icon: Minus },
  ] as const;
  const tools = $derived([...SHAPES.map((s) => ({ ...s, on: arm === s.id })), { id: 'text', name: 'Text', Icon: Type }]);
  function add(id: string) {
    if (id === 'text') return addText();
    const shape = SHAPES.find((s) => s.id === id)?.id ?? null;
    arm = arm === shape ? null : shape;
  }
  let top = $state<HTMLElement>();
  /** What stands above the tab keeps its width; with the page's settings open all of
   *  it is pushed down beside the tab, and makes room as the layers do. */
  const clear = $derived(!edgeTab.tight && other !== 'page');
  const iconOf = (it: Item) => (it.kind === 'photo' ? (layouts.slotOf(it.slot)?.layout_id ? LayoutTemplate : ImageIcon) : it.kind === 'text' ? Type : it.rule ? Minus : it.shape === 'rect' ? Square : it.shape === 'ellipse' ? Circle : Lasso);
  const called = (it: Item) => (it.kind === 'photo' ? (layouts.slotOf(it.slot)?.name ?? 'Photo') : nameOf(it));

  function pick(id: string) {
    cropping = false;
    if (arm === 'cut') arm = null;
    if (!opened.has(id)) return void (layouts.sel = id);
    opened = new Set([...opened].filter((o) => o !== id));
    if (layouts.sel === id) layouts.sel = null;
  }
  /** Crop and Cut out work on the photo in hand: this one, now. */
  function inHand(it: Item, act: () => void) {
    if (layouts.sel === it.id) return act();
    layouts.sel = it.id;
    cropping = false;
    arm = null;
    act();
  }
  /** Its card slips away as the list closes its gap. */
  function remove(it: Item) {
    const card = list.querySelector<HTMLElement>(`[data-row="${it.id}"]`);
    closeGap(card ? [card] : [], list.closest<HTMLElement>('.scroll-well'), () => layouts.drop(it.id));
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
  // Either can be None, but not both, or there would be nothing to see: the one
  // left takes over.
  const THIN = 0.004;
  function setInside(it: ShapeItem, fill: Fill | undefined, done: boolean) {
    layouts.change({ ...it, fill, ...(!fill && !it.line ? { line: THIN, line_color: '#161616' } : {}) }, done);
  }
  function setBorder(it: ShapeItem, color: Fill | undefined, done: boolean) {
    layouts.change({ ...it, line: color ? it.line || THIN : undefined, line_color: color, ...(!color && !it.fill ? { fill: it.line_color } : {}) }, done);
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
  {const mine = $derived(layouts.sel === it.id)}
  {const slot = $derived(layouts.slotOf(it.slot))}
  {#if slot?.missing}<p class="dim">The photo's file is missing. It keeps its place here until the file is back.</p>{/if}
  {#if slot?.changed && !slot.missing}
    <button class="raised glow lit wide" onclick={() => layouts.update(it.slot)}><RefreshCw size={17} strokeWidth={1.75} />Update: its edit changed in the library</button>
  {/if}
  <div class="keys four">
    <button class="raised" disabled={slot?.missing} onclick={() => onedit(it.slot)} title={slot?.layout_id ? 'Open that layout' : "Edit this layout's copy"}><Aperture size={18} strokeWidth={1.75} />Edit</button>
    <button class={['raised glow', { lit: mine && cropping }]} aria-pressed={mine && cropping} onclick={() => inHand(it, () => (cropping = !cropping))}><Crop size={18} strokeWidth={1.75} />Crop</button>
    <button class={['raised glow', { lit: mine && arm === 'cut' }]} aria-pressed={mine && arm === 'cut'} onclick={() => inHand(it, () => (arm = arm === 'cut' ? null : 'cut'))} title="Draw round the part that stays"><Scissors size={18} strokeWidth={1.75} />Cut out</button>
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
  {#if mine && cropping}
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
  <FillCard fill={it.line ? it.line_color : undefined} label="Border" none="None" onchange={(f, done) => setBorder(it, f, done)} />
  {#if it.line}
    <SliderRow
      name="Width"
      pos={Math.round(Math.sqrt(it.line / THICK) * SLIDER_STEPS)}
      max={SLIDER_STEPS}
      value={lineText(it.line)}
      chars={4}
      at={(p) => lineText(lineAt(p))}
      oninput={(p) => layouts.change({ ...it, line: Math.max(0.0005, lineAt(p)) }, false)}
      onchange={settle}
    />
  {/if}
{/snippet}

<div class="list" bind:this={list}>
  <div class={['canvas', { clear }]}>{@render head()}</div>
  <div class={['item', { clear }]}>
    <div class="head">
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
        <div class="line"><span>Landscape</span><LedKey label="Landscape" on={land} disabled={page.w === page.h} onclick={() => resize(page.h, page.w)} /></div>
        <label class="line">DPI<input class="short" type="text" inputmode="numeric" bind:value={dpi} onchange={setDpi} /></label>
        <div class="line"><span>Bleed and crop marks<br /><span class="dim">For a print shop: 1/8 inch more on every side</span></span><LedKey label="Bleed and crop marks" on={!!page.bleed} onclick={() => layouts.set({ ...page, bleed: page.bleed ? undefined : true })} /></div>
        <button class="raised wide" disabled={!items.some((i) => i.kind === 'photo' && !i.cut && !i.off)} onclick={() => layouts.arrange()} title="In even rows, as large as they go. Press again for another way"><LayoutGrid size={17} strokeWidth={1.75} />Arrange the photos</button>
        {#if sure}
          <p class="dim">The layout goes for good. Your photos and what was exported from it stay.</p>
          <div class="keys two"><button class="raised" onclick={() => (sure = false)}>Keep it</button><button class="button danger" onclick={ondelete}>Delete it</button></div>
        {:else}
          <button class="raised wide" onclick={() => (sure = true)}><Trash2 size={17} strokeWidth={1.75} />Delete this layout</button>
        {/if}
      </div>
    {/if}
  </div>

  <div class={['bar-top', { lip: editing, clear }]} bind:this={top}>
    <ListHead name="Layers" Icon={Layers} words={LAYERS} any={items.length > 0} {editing} selected={picked.length} {folded} onfold={fold} onedit={() => (editing ? stopEditing() : startEditing())} onunsmush={() => {}} />
  </div>

  {#if editing}
    <LayerEdit bind:picked {iconOf} {called} ondone={stopEditing} />
  {:else}
  <div class="item">
    <div class="head">
      <button class="name" aria-expanded={other === 'background'} onclick={() => flip('background')}><FileIcon size={18} strokeWidth={1.75} /><span>Background</span></button>
      <span class="dot" style:background={typeof page.fill === 'string' ? page.fill : `linear-gradient(${page.fill.from}, ${page.fill.to})`}></span>
    </div>
    {#if other === 'background'}
      <div class="body"><FillCard fill={page.fill} label="Background" onchange={(f, done) => f && layouts.set({ ...page, fill: f }, done)} /></div>
    {/if}
  </div>

  {#each items as it, i (it.id)}
    {const Icon = $derived(iconOf(it))}
    {const name = $derived(called(it))}
    {const open = $derived(opened.has(it.id))}
    {const on = $derived(it.kind === 'photo' ? layouts.copies(it.slot) : [])}
    {const scale = $derived(it.kind === 'photo' ? layouts.scale(it) : null)}
    <div class={['item', { hid: it.off, mine: layouts.sel === it.id && opened.size > 1 }]} data-row={it.id}>
      <!-- Held (not on its LED): Edit mode, with this one already lifted. -->
      <div class="head" {@attach liftInto({ kind: 'step', id: it.id }, startEditing, 'label')}>
        <span class="n">{i + 1}</span>
        <button class="name" onclick={() => pick(it.id)} aria-expanded={open}><Icon size={18} strokeWidth={1.75} /><span>{name}</span>{#if on.length > 1}<em>{on.findIndex((i) => i.id === it.id) + 1} of {on.length}</em>{/if}</button>
        {#if scale !== null}<span class={['facts', { over: scale > OVER }]}>{percent(scale)}</span>{/if}
        {#if it.kind === 'photo' && layouts.slotOf(it.slot)?.changed}<span class="new" title="Its edit changed in the library"><RefreshCw size={15} strokeWidth={2} /></span>{/if}
        <LedKey label="Show {name}" title={it.off ? 'Show it' : 'Hide it'} on={!it.off} onclick={() => layouts.change({ ...it, off: it.off ? undefined : true })} />
      </div>
      {#if open}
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
            <button class="icon" {@attach tip} onclick={() => layouts.shift(it.id, -1)} disabled={i === 0} title="Move up: further back" aria-label="Move {name} up"><ChevronUp size={20} strokeWidth={1.75} /></button>
            <button class="icon" {@attach tip} onclick={() => layouts.shift(it.id, 1)} disabled={i === items.length - 1} title="Move down: nearer the front" aria-label="Move {name} down"><ChevronDown size={20} strokeWidth={1.75} /></button>
            <button class="icon" {@attach tip} onclick={() => layouts.another(it)} title="Duplicate (Ctrl+D)" aria-label="Duplicate {name}"><Copy size={18} strokeWidth={1.75} /></button>
            <span class="grow"></span>
            <button class="icon danger" {@attach tip} onclick={() => remove(it)} title="Delete" aria-label="Delete {name}"><Trash2 size={18} strokeWidth={1.75} /></button>
          </div>
        </div>
      {/if}
    </div>
  {/each}
  {/if}
</div>
<EdgeTab {anchor} {top} {tools} any={items.length > 0} adds="Add to the page" away={away || editing} onpick={add} />

<style>
  /* As tall as its pane at least, so Edit mode's bar is at the foot. */
  .list {
    display: flex;
    flex-direction: column;
    min-height: 100%;
  }

  .list > * {
    flex: none;
  }

  .canvas {
    margin-bottom: 8px;
  }

  /* The heading stays in reach in Edit mode, on the panel's own color, as
     StepStack's does. */
  .bar-top {
    margin-bottom: 10px;
  }

  .bar-top.lip.lip {
    --under: var(--pane, var(--bg));
    position: sticky;
    top: -12px;
    z-index: 2;
    margin: -6px -24px 4px calc(-1 * var(--pad));
    padding: 6px 24px 6px var(--pad);
    background: var(--under);
  }

  /* CanvasTray's looks, and the steps' cards'. */
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .grow {
    flex: 1;
  }

  .item {
    --under: var(--card);
    margin: 0 0 10px;
    border-radius: var(--radius-lg, 14px);
    background: var(--card);
    box-shadow: var(--raised-low, var(--raised));
  }

  .mine {
    outline: 2px solid var(--accent);
  }

  .head {
    position: relative;
    gap: 2px;
    min-height: 48px;
    padding: 0 12px;
    -webkit-user-select: none;
    user-select: none;
    -webkit-touch-callout: none;
  }

  /* Held, it sinks a little on its way into Edit mode. */
  .item {
    transition: transform 0.15s;
  }

  .item:has(> .head:global(.pressing)) {
    transform: scale(0.98);
    transition: transform 0.45s ease-in;
  }

  .n {
    flex: none;
    min-width: 1.6em;
    color: var(--fg-dim);
    font-size: 0.8rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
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
    color: var(--accent);
  }

  /* The whole heading can be tapped, but for its LED. */
  .name::after {
    content: '';
    position: absolute;
    inset: 0;
  }

  .name:hover:not(:disabled) {
    background: none;
  }

  .hid .name {
    opacity: 0.45;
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
    align-items: center;
    gap: 6px;
    margin-bottom: -8px;
    border-top: var(--hairline);
    padding-top: 6px;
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
