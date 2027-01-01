<!-- The way to a layout, from photos: those the photo is on already, to open one,
     and a new one, which unfolds: its name and its page. The sheets are drawn to
     scale; one that is chosen fills the fields under them, and these are what is
     made, so any other size is typed right there. -->
<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import LayoutTemplate from '@lucide/svelte/icons/layout-template';
  import Plus from '@lucide/svelte/icons/plus';
  import RectangleHorizontal from '@lucide/svelte/icons/rectangle-horizontal';
  import RectangleVertical from '@lucide/svelte/icons/rectangle-vertical';
  import X from '@lucide/svelte/icons/x';
  import { onMount, untrack } from 'svelte';
  import { quartOut } from 'svelte/easing';
  import { prefersReducedMotion } from 'svelte/motion';
  import { slide } from 'svelte/transition';
  import { thumbUrl } from '../lib/api';
  import { layouts } from './layouts.svelte';
  import { sizeOfPhoto, thumbOf, type Listed } from './api';
  import { fitted, same, sizesIn } from './page';

  let { existing, onmake, onopen, oncancel }: {
    /** Those the photo is on. */
    existing: Listed[];
    onmake: (w: number, h: number, dpi: number, fit: boolean, name: string) => void;
    onopen: (id: number) => void;
    oncancel: () => void;
  } = $props();

  const photos = $derived(layouts.sizing?.photos ?? []);
  const others = $derived(layouts.sizing?.layouts.length ?? 0);
  const takes = $derived(
    [photos.length && `${photos.length} photo${photos.length > 1 ? 's' : ''}`, others && `${others} layout${others > 1 ? 's' : ''}`].filter(Boolean).join(', '),
  );
  /** One photo alone may have a page of its own size. */
  const only = $derived(photos.length === 1 && !others ? photos[0] : null);

  // With none to open there is nothing to choose first.
  let making = $state(untrack(() => !existing.length));
  let card = $state<HTMLElement>();
  const ms = () => (prefersReducedMotion.current ? 0 : 260);
  function unfold() {
    making = !making;
    if (making) setTimeout(() => card?.scrollIntoView({ block: 'start', behavior: prefersReducedMotion.current ? 'auto' : 'smooth' }), ms());
  }

  let name = $state('');
  let busy = $state(false);
  $effect(() => {
    if (layouts.error) busy = false;
  });

  // --- the page: kept in inches, typed in either ---
  let size = $state.raw<[number, number]>([5, 7]);
  let land = $state(false);
  const cm = $derived(layouts.cm);
  let w = $state(layouts.said(5));
  let h = $state(layouts.said(7));
  let dpi = $state(String(layouts.dpi));
  /** The photo's own size is chosen: one of its pixels to a dot. */
  let fit = $state(false);
  let px = $state.raw<{ w: number; h: number } | null>(null);
  let shape = $state(1.5);

  const sheets = $derived(sizesIn(cm).map(({ w, h, name }) => ({ name, sides: (land ? [h, w] : [w, h]) as [number, number], label: name.includes(' x ') && land ? name.split(' x ').reverse().join(' x ') : name })));
  const dots = $derived(Math.round(Number(dpi)));
  const dotsOk = $derived(dots >= 36 && dots <= 1200);
  const sizeOk = $derived(size.every((v) => v >= 1 && v <= 60));
  const pixels = $derived(sizeOk && dotsOk ? size.map((v) => Math.round(v * dots).toLocaleString()).join(' x ') : '');

  function set(a: number, b: number) {
    size = [a, b];
    [w, h] = [layouts.said(a), layouts.said(b)];
    if (a !== b) land = a > b;
  }
  function choose(a: number, b: number) {
    fit = false;
    set(a, b);
  }
  function chooseFit() {
    fit = true;
    if (!px || !dotsOk) return;
    const page = fitted('', px, dots);
    set(page.w, page.h);
  }
  function typed() {
    fit = false;
    const [a, b] = [w, h].map((v) => Math.round((Number(v.replace(',', '.')) / (cm ? 2.54 : 1)) * 1000) / 1000);
    size = [a, b];
    if (a && b && a !== b) land = a > b;
  }
  function turn(to: boolean) {
    const [a, b] = size;
    if (a !== b && a > b !== to) choose(b, a);
    land = to;
  }
  function unit(to: boolean) {
    layouts.setCm(to);
    if (sizeOk) [w, h] = [layouts.said(size[0]), layouts.said(size[1])];
  }
  onMount(() => {
    if (only)
      sizeOfPhoto(only.id).then(
        (p) => ((px = p), fit && chooseFit()),
        () => {}, // its page is still made right, only not said before
      );
  });

  function make(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !dotsOk || !sizeOk) return;
    busy = true;
    onmake(size[0], size[1], dots, fit, name.trim());
  }

  /** Pixels an inch, all of the sheets by one scale. */
  let wide = $state(0);
  const k = $derived(wide > 620 ? 6.6 : 6.2);
  /** A layout's sheet as large as its card has room for. */
  const within = (l: Listed) => 112 / Math.max(l.w, l.h);

  // Its keys are its own, not those of the photo or the grid under it.
  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === 'Escape') oncancel();
  }
</script>

<svelte:window onkeydowncapture={keys} />

<section class="size" aria-labelledby="size-title">
  <div class="column" bind:clientWidth={wide}>
    <div class="title">
      <span class="mark"><LayoutTemplate size={21} strokeWidth={1.75} /></span>
      <h2 id="size-title">Layouts</h2>
      <button class="raised close" onclick={oncancel} title="Not now (Escape)" aria-label="Close"><X size={20} strokeWidth={1.75} /></button>
    </div>

    {#if existing.length}
      <div class="made">
        {#each existing as l (l.id)}
          <button class="card one" onclick={() => onopen(l.id)} title="Open {l.name}">
            <span class="stage"><img style:width="{l.w * within(l)}px" style:height="{l.h * within(l)}px" src={thumbOf(l)} alt="" /></span>
            <b>{l.name}</b>
            <span class="dim">{layouts.sides(l.w, l.h)}</span>
          </button>
        {/each}
      </div>
    {/if}

    <form class="card new" bind:this={card} onsubmit={make}>
      {#snippet heading()}
        <span class="mark"><Plus size={20} strokeWidth={2} /></span>
        <h3>New layout</h3>
        {#if takes}<span class="dim">{takes}</span>{/if}
      {/snippet}
      {#if existing.length}
        <button type="button" class="head" aria-expanded={making} onclick={unfold}>{@render heading()}<span class={['chevron', { up: making }]}><ChevronDown size={18} strokeWidth={2} /></span></button>
      {:else}
        <div class="head">{@render heading()}</div>
      {/if}

      {#if making}
        <div class="body" transition:slide={{ duration: ms(), easing: quartOut }}>
          <label class="field">Name<input type="text" bind:value={name} maxlength="80" placeholder="Untitled layout" autocomplete="off" /></label>

          <div class="segmented way" role="radiogroup" aria-label="Which way">
            <button type="button" role="radio" aria-checked={!land} class={{ on: !land }} onclick={() => turn(false)} title="Portrait" aria-label="Portrait"><RectangleVertical size={21} strokeWidth={1.75} /></button>
            <button type="button" role="radio" aria-checked={land} class={{ on: land }} onclick={() => turn(true)} title="Landscape" aria-label="Landscape"><RectangleHorizontal size={21} strokeWidth={1.75} /></button>
          </div>

          <div class="stage sheets" role="radiogroup" aria-label="The page's size">
            {#if only}
              <button type="button" role="radio" aria-checked={fit} class={['sheet', { on: fit }]} onclick={chooseFit} title="A page of the photo's own size, each of its pixels printed">
                <img style:width="{(shape > 1 ? 9 : 9 * shape) * k}px" style:height="{(shape > 1 ? 9 / shape : 9) * k}px" src={thumbUrl(only, 'g')} alt="" onload={(e) => { const i = e.currentTarget as HTMLImageElement; shape = i.naturalWidth / i.naturalHeight; }} />
                <span>Fit the photo</span>
              </button>
            {/if}
            {#each sheets as { name, label, sides: [a, b] } (name)}
              {const on = $derived(!fit && same([a, b], size))}
              <button type="button" role="radio" aria-checked={on} class={['sheet', { on }]} onclick={() => choose(a, b)}><i style:width="{a * k}px" style:height="{b * k}px"></i><span>{label}</span></button>
            {/each}
          </div>

          <div class="numbers">
            <label>Width<input type="text" inputmode="decimal" bind:value={w} oninput={typed} aria-invalid={!sizeOk} /></label>
            <label>Height<input type="text" inputmode="decimal" bind:value={h} oninput={typed} aria-invalid={!sizeOk} /></label>
            <div class="segmented unit" role="radiogroup" aria-label="Unit">
              <button type="button" role="radio" aria-checked={!cm} class={{ on: !cm }} onclick={() => unit(false)}>in</button>
              <button type="button" role="radio" aria-checked={cm} class={{ on: cm }} onclick={() => unit(true)}>cm</button>
            </div>
            <label>DPI<input type="text" inputmode="numeric" bind:value={dpi} oninput={() => fit && chooseFit()} aria-invalid={!dotsOk} /></label>
          </div>

          <p class={!sizeOk || !dotsOk || layouts.error ? 'bad' : 'dim'} role="status">
            {#if !sizeOk}A page is 1 to 60 inches each way{cm ? ' (2.54 to 152.4 cm)' : ''}.
            {:else if !dotsOk}DPI is 36 to 1200.
            {:else if layouts.error}{layouts.error}
            {:else}{pixels} pixels. It can all be changed later.{/if}
          </p>

          <button class="button primary create" disabled={!sizeOk || !dotsOk || busy}>Create</button>
        </div>
      {/if}
    </form>
  </div>
</section>

<style>
  .size {
    position: fixed;
    inset: calc(var(--head-h) + env(safe-area-inset-top)) 0 0;
    z-index: 52; /* over the editor and its add tab, at 50; the top bar goes over it */
    padding: 18px 14px calc(24px + env(safe-area-inset-bottom));
    overflow-y: auto;
    background: var(--bg);
  }

  .column {
    display: grid;
    gap: 16px;
    max-width: 700px;
    margin: 0 auto;
  }

  /* As the Steps heading: a mark and the name, its key at the end. */
  .title {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 0 0 0 4px;
  }

  .mark {
    flex: none;
    display: grid;
    color: var(--accent);
  }

  h2,
  h3 {
    margin: 0;
    font-family: var(--font-head);
    font-weight: 400;
  }

  h2 {
    flex: 1;
    font-size: 1.35rem;
  }

  h3 {
    flex: 1;
    font-size: 1.12rem;
    text-align: left;
  }

  .close {
    display: grid;
    place-items: center;
    width: 40px;
    height: 36px;
    padding: 0;
  }

  .card {
    --under: var(--card);
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }

  .dim {
    color: var(--fg-dim);
    font-size: 0.86rem;
    font-variant-numeric: tabular-nums;
  }

  /* The gray photos are looked at on, sunk into the card. */
  .stage {
    border-radius: 9px;
    background: var(--stage);
    box-shadow: var(--well);
  }

  /* --- those there are --- */

  .made {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
  }

  .one {
    display: grid;
    justify-items: center;
    gap: 2px;
    min-width: 0;
    padding: 8px 8px 11px;
    color: var(--fg);
    transition: translate 0.12s;
  }

  .one:active {
    translate: 0 1px;
  }

  .one .stage {
    display: grid;
    place-items: center;
    width: 100%;
    height: 142px;
    margin-bottom: 7px;
  }

  .one b {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }

  .one img,
  .sheet img,
  .sheet i {
    display: block;
    background: #fffdf8;
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.3),
      0 4px 11px rgb(0 0 0 / 0.28);
  }

  /* --- a new one --- */

  .new {
    scroll-margin-top: 12px;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 54px;
    padding: 0 16px;
    color: var(--fg);
  }

  .chevron {
    display: grid;
    color: var(--fg-dim);
    transition: rotate 0.24s;
  }

  .chevron.up {
    rotate: 180deg;
  }

  .body {
    display: grid;
    gap: 14px;
    padding: 2px 14px 16px;
  }

  .field {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 14px;
    padding-left: 2px;
  }

  input {
    width: 100%;
    height: 40px;
    font-size: 16px; /* or an iPhone zooms in on it */
  }

  input::placeholder {
    color: var(--fg-dim);
    opacity: 0.8;
  }

  input[aria-invalid='true'] {
    outline: 1.5px solid var(--danger);
  }

  .sheets {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: flex-end;
    gap: 14px 12px;
    padding: 18px 8px 12px;
  }

  .sheet {
    display: grid;
    justify-items: center;
    gap: 9px;
    min-width: 74px;
    padding: 0;
    color: var(--stage-fg);
    font-size: 0.84rem;
    font-variant-numeric: tabular-nums;
  }

  .sheet :is(img, i) {
    outline: 2.5px solid transparent;
    outline-offset: 3px;
    transition: outline-color 0.12s;
  }

  .sheet.on :is(img, i) {
    outline-color: var(--accent);
  }

  .sheet > span {
    opacity: 0.75;
  }

  .sheet.on > span {
    font-weight: 600;
    opacity: 1;
  }

  .numbers {
    display: grid;
    grid-template-columns: 1fr 1fr 92px 1fr;
    align-items: end;
    gap: 10px;
  }

  .numbers label {
    display: grid;
    gap: 5px;
    padding-left: 1px;
    color: var(--fg-dim);
    font-size: 0.84rem;
  }

  .numbers input {
    color: var(--fg);
    text-align: center;
  }

  .way button {
    display: grid;
    place-items: center;
  }

  .unit button {
    padding: 4px 0;
  }

  p {
    margin: 0;
    text-align: center;
  }

  .bad {
    color: var(--danger);
    font-size: 0.86rem;
  }

  .create {
    min-height: 44px;
    font-size: 1.02rem;
  }

  /* All of the sheets in one row, where there is room. */
  @media (min-width: 740px) {
    .sheet {
      min-width: 62px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .chevron,
    .one {
      transition: none;
    }
  }
</style>
