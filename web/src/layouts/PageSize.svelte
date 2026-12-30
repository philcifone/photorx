<!-- What size a new layout's page is: sheets drawn to scale, or one's own. For a
     photo that is on layouts already, those first, to open one. -->
<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import FileCheck from '@lucide/svelte/icons/file-check';
  import Ruler from '@lucide/svelte/icons/ruler';
  import X from '@lucide/svelte/icons/x';
  import { tip } from 'rx-ui/hold';
  import { thumbUrl } from '../lib/api';
  import { layouts } from './layouts.svelte';
  import { thumbOf, type Listed } from './api';
  import { SIZES } from './page';

  let { existing, onmake, onopen, oncancel }: { /** Those the photo is on. */ existing: Listed[]; onmake: (w: number, h: number, dpi: number, fit: boolean) => void; onopen: (id: number) => void; oncancel: () => void } = $props();
  /** One photo alone may have a page of its own size. */
  const only = $derived(layouts.sizing?.photos.length === 1 && !layouts.sizing.layouts.length ? layouts.sizing.photos[0] : null);
  let shape = $state(1.5);
  let busy = $state(false);
  $effect(() => {
    if (layouts.error) busy = false;
  });
  function make(w: number, h: number, fit = false) {
    busy = true;
    onmake(w, h, dots, fit);
  }
  let wide = $state(0);
  let land = $state(false);
  let custom = $state(false);
  let w = $state('5');
  let h = $state('7');
  let cm = $state(false);
  let dpi = $state(String(layouts.dpi));
  /** Pixels an inch, all of the sheets by one scale. */
  const k = $derived(wide > 700 ? 20 : 12);
  const sheets = $derived(SIZES.map(([a, b]) => (land ? [b, a] : [a, b])));
  const dots = $derived(Math.round(Number(dpi)));
  const dotsOk = $derived(dots >= 36 && dots <= 1200);
  const own = $derived([w, h].map((v) => Math.round((Number(v.replace(',', '.')) / (cm ? 2.54 : 1)) * 1000) / 1000));
  const ownOk = $derived(own.every((v) => v >= 1 && v <= 60));

  // Its keys are its own, not those of the photo or the grid under it.
  function keys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === 'Escape') oncancel();
  }
</script>

<svelte:window onkeydowncapture={keys} />

<section class="size" bind:clientWidth={wide} aria-labelledby="size-title">
  <div class="head">
    {#if custom}
      <button class="icon-btn flat" onclick={() => (custom = false)} title="Back to the sheets" aria-label="Back to the sheets" {@attach tip}><ArrowLeft size={22} strokeWidth={1.75} /></button>
    {/if}
    <h2 id="size-title">{custom ? 'Custom size' : existing.length ? 'Existing layouts' : 'What size is the page?'}</h2>
    <button class="icon-btn flat" onclick={oncancel} title="Not now (Escape)" aria-label="Close"><X size={20} strokeWidth={1.75} /></button>
  </div>
  {#if existing.length && !custom}
    <div class="papers">
      {#each existing as l (l.id)}
        <button class="paper" onclick={() => onopen(l.id)}><span style:width="{l.w * k}px" style:height="{l.h * k}px"><img src={thumbOf(l)} alt="" /></span><b>{l.name}</b></button>
      {/each}
    </div>
    <h2>Create a new one</h2>
  {/if}
  <p class="dim">The size can be changed later.</p>

  {#if custom}
    <div class="card form">
      <label>Width<input type="text" inputmode="decimal" bind:value={w} /></label>
      <label>Height<input type="text" inputmode="decimal" bind:value={h} /></label>
      <div class="segmented" role="radiogroup" aria-label="Unit">
        <button role="radio" aria-checked={!cm} class={{ on: !cm }} onclick={() => (cm = false)}>in</button>
        <button role="radio" aria-checked={cm} class={{ on: cm }} onclick={() => (cm = true)}>cm</button>
      </div>
    </div>
    {#if !ownOk}<p class="bad" role="status">A page is 1 to 60 inches each way{cm ? ' (2.54 to 152.4 cm)' : ''}.</p>{/if}
  {:else}
    <div class="segmented turn" role="radiogroup" aria-label="Which way">
      <button role="radio" aria-checked={!land} class={{ on: !land }} onclick={() => (land = false)}>Portrait</button>
      <button role="radio" aria-checked={land} class={{ on: land }} onclick={() => (land = true)}>Landscape</button>
    </div>
    <div class="papers">
      {#if only}
        <button class="paper" disabled={!dotsOk || busy} onclick={() => make(5, 7, true)} title="A page of the photo's own size, each of its pixels printed">
          <span style:width="{(shape > 1 ? 10 : 10 * shape) * k}px" style:height="{(shape > 1 ? 10 / shape : 10) * k}px"><img src={thumbUrl(only, 'g')} alt="" onload={(e) => { const i = e.currentTarget as HTMLImageElement; shape = i.naturalWidth / i.naturalHeight; }} /></span><b>Fit the photo</b>
        </button>
      {/if}
      {#each sheets as [a, b] (`${a}x${b}`)}
        <button class="paper" disabled={!dotsOk || busy} onclick={() => make(a, b)}><span style:width="{a * k}px" style:height="{b * k}px"></span><b>{a} x {b}</b></button>
      {/each}
      <button class="paper own" onclick={() => (custom = true)}><span style:width="{5 * k}px" style:height="{7 * k}px"><Ruler size={22} strokeWidth={1.75} /></span><b>Custom</b></button>
    </div>
  {/if}

  <div class="card form">
    <label>DPI<input type="text" inputmode="numeric" bind:value={dpi} /></label>
    <span class="dim">300 for prints</span>
    {#if custom}
      <button class="raised glow lit make" disabled={!ownOk || !dotsOk} onclick={() => make(own[0], own[1])} title="Make the page" aria-label="Make the page" {@attach tip}><FileCheck size={22} strokeWidth={1.75} /></button>
    {/if}
  </div>
  {#if !dotsOk}<p class="bad" role="status">DPI is 36 to 1200.</p>{/if}
  {#if layouts.error}<p class="bad" role="status">{layouts.error}</p>{/if}
</section>

<style>
  .size {
    position: fixed;
    inset: calc(var(--bar-h) + env(safe-area-inset-top)) 0 0;
    z-index: 52; /* over the editor and its add tab, at 50 */
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
    padding: 30px 18px calc(24px + env(safe-area-inset-bottom));
    overflow-y: auto;
    background: var(--bg);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  h2 {
    margin: 0;
    font-size: 1.3rem;
  }

  p {
    margin: 0;
  }

  .dim {
    color: var(--fg-dim);
  }

  .bad {
    color: var(--danger);
    font-size: 0.9rem;
  }

  .turn {
    width: 240px;
  }

  .papers {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: flex-end;
    gap: 20px 24px;
    max-width: 960px;
    margin: 8px 0;
  }

  .paper {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    min-width: 78px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg);
    font-size: 0.92rem;
  }

  .paper b {
    max-width: 170px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }

  .paper > span {
    display: grid;
    place-items: center;
    background: #fffdf8;
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.3),
      0 5px 14px rgb(0 0 0 / 0.28);
    transition: translate 0.12s;
  }

  .paper img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .paper:hover > span {
    translate: 0 -3px;
  }

  .paper:active > span {
    translate: 0 2px;
  }

  .own > span {
    border: 2px dashed var(--fg-dim);
    background: none;
    box-shadow: none;
    color: var(--accent);
  }

  .form {
    --under: var(--card);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 12px 16px;
    padding: 12px 16px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised);
  }

  label {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  input {
    width: 72px;
    height: 38px;
    font-size: 16px;
    text-align: center;
  }

  .make {
    display: grid;
    place-items: center;
    width: 56px;
    height: 44px;
    padding: 0;
  }
</style>
