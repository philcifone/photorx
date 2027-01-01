<!-- The page's background, or its settings, in the layers' place, as the Raw toolbox is in
     the steps'. The settings are its name, its size, DPI and bleed; and what works on the whole layout, Arrange and
     Delete. The top row stays over it (PageTop), and its Done goes back. -->
<script lang="ts">
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import RectangleHorizontal from '@lucide/svelte/icons/rectangle-horizontal';
  import RectangleVertical from '@lucide/svelte/icons/rectangle-vertical';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import type { Snippet } from 'svelte';
  import AxisMark from './AxisMark.svelte';
  import FillCard from './FillCard.svelte';
  import LedKey from './LedKey.svelte';
  import { layouts } from './layouts.svelte';
  import { resizedPage, same, sizesIn } from './page';

  let { what, head, ondelete }: { /** Its settings, or its background. */ what: 'page' | 'fill'; head: Snippet; ondelete: () => void } = $props();

  const page = $derived(layouts.page);
  const land = $derived(page.w > page.h);

  // --- the size: typed in either unit, kept in inches ---
  let w = $state('');
  let h = $state('');
  let dpi = $state('');
  const back = () => ([w, h, dpi] = [layouts.said(page.w), layouts.said(page.h), String(page.dpi)]);
  $effect(() => void back());

  const inches = (v: string) => Math.round((Number(v.replace(',', '.')) / (layouts.cm ? 2.54 : 1)) * 1000) / 1000;
  const sideOk = (v: string) => inches(v) >= 1 && inches(v) <= 60;
  const dpiOk = $derived(Math.round(Number(dpi)) >= 36 && Math.round(Number(dpi)) <= 1200);
  const least = $derived(layouts.cm ? '2.54 to 152.4 cm' : '1 to 60 inches');

  function resize(a: number, b: number) {
    if (!same([a, b], [page.w, page.h])) layouts.set(resizedPage(page, a, b));
  }
  function typed() {
    // The side that was not typed keeps its size to the last digit.
    const to = (v: string, is: number) => (v === layouts.said(is) ? is : inches(v));
    if (sideOk(w) && sideOk(h)) resize(to(w, page.w), to(h, page.h));
    else back();
  }
  function setDpi() {
    if (dpiOk) layouts.set({ ...page, dpi: Math.round(Number(dpi)) });
    else back();
  }

  // --- the sizes there are, those of the unit, the way round the page is ---
  const sizes = $derived(sizesIn(layouts.cm).map((s) => ({ ...s, sides: (land ? [s.h, s.w] : [s.w, s.h]) as [number, number] })));
  const which = $derived(sizes.findIndex((s) => same(s.sides, [page.w, page.h])));
  function choose(e: Event & { currentTarget: HTMLSelectElement }) {
    const to = sizes[Number(e.currentTarget.value)];
    if (to) resize(...to.sides);
  }

  const photos = $derived(page.items.some((i) => i.kind === 'photo' && !i.cut && !i.off));
</script>

<div class="page" role="group" aria-label={what === 'fill' ? 'The background' : 'The page'}>
  <div class="head lip">{@render head()}</div>
  <div class="settings scroll-well">
    {#if what === 'fill'}
      <div class="card fill">
        <h3>Background</h3>
        <FillCard fill={page.fill} label="Background" none="None" start="#ffffff" onchange={(f, done) => layouts.set({ ...page, fill: f }, done)} />
        {#if !page.fill}<p class="dim">Clear in a PNG or TIFF. White in a PDF or JPEG, and on paper.</p>{/if}
      </div>
    {:else}
    <div class="card"><label class="line">Name<input class="name" type="text" value={layouts.name} maxlength="120" autocomplete="off" onchange={(e) => layouts.rename(e.currentTarget.value)} /></label></div>

    <div class="card">
      <div class="line">
        <span class="mark"><AxisMark size={22} /></span>
        <input type="text" inputmode="decimal" aria-label="Width" title="Width, {least}" aria-invalid={!sideOk(w)} bind:value={w} onchange={typed} />
        <span class="dim">x</span>
        <input type="text" inputmode="decimal" aria-label="Height" title="Height, {least}" aria-invalid={!sideOk(h)} bind:value={h} onchange={typed} />
        <div class="segmented" role="radiogroup" aria-label="Unit">
          <button role="radio" aria-checked={!layouts.cm} class={{ on: !layouts.cm }} onclick={() => layouts.setCm(false)}>in</button>
          <button role="radio" aria-checked={layouts.cm} class={{ on: layouts.cm }} onclick={() => layouts.setCm(true)}>cm</button>
        </div>
      </div>
      <div class="line">
        <select aria-label="Standard sizes" value={String(which)} onchange={choose}>
          {#if which < 0}<option value="-1">Custom size</option>{/if}
          {#each sizes as s, i (s.name)}<option value={String(i)}>{land && s.name.includes(' x ') ? s.name.split(' x ').reverse().join(' x ') : s.name}</option>{/each}
        </select>
        <div class="segmented" role="radiogroup" aria-label="Which way">
          <button role="radio" aria-checked={!land} class={{ on: !land }} disabled={page.w === page.h} onclick={() => land && resize(page.h, page.w)} title="Portrait" aria-label="Portrait"><RectangleVertical size={19} strokeWidth={1.75} /></button>
          <button role="radio" aria-checked={land} class={{ on: land }} disabled={page.w === page.h} onclick={() => !land && resize(page.h, page.w)} title="Landscape" aria-label="Landscape"><RectangleHorizontal size={19} strokeWidth={1.75} /></button>
        </div>
      </div>
      <label class="line">DPI<span class="dim grow">{Math.round(page.w * page.dpi).toLocaleString()} x {Math.round(page.h * page.dpi).toLocaleString()} pixels</span><input type="text" inputmode="numeric" title="36 to 1200" aria-invalid={!dpiOk} bind:value={dpi} onchange={setDpi} /></label>
    </div>

    <div class="card">
      <div class="line"><span>Bleed and crop marks<br /><span class="dim">For a print shop: 1/8 inch more all round</span></span><LedKey label="Bleed and crop marks" on={!!page.bleed} onclick={() => layouts.set({ ...page, bleed: page.bleed ? undefined : true })} /></div>
    </div>

    <div class="ends">
      <button class="raised glow arrange" disabled={!photos} onclick={() => layouts.arrange()} title="The photos in even rows, as large as they go. Press again for another way"><LayoutGrid size={17} strokeWidth={1.75} />Arrange</button>
      <ConfirmKeys title="Delete this layout" Icon={Trash2} choices={[{ name: 'Delete layout', title: 'For good. Your photos and what was exported from it stay', act: ondelete }]} />
    </div>
    {/if}
  </div>
</div>

<style>
  /* RawTool's panel: the top row, then the settings scrolling under it. */
  .page {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .head {
    --under: var(--pane, var(--bg));
    flex: none;
    position: relative; /* over the settings that scroll under it */
    z-index: 2;
    padding: 12px 24px 8px 14px; /* where the row is over the layers */
    background: var(--under);
  }

  .settings {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    padding: 6px 24px calc(16px + env(safe-area-inset-bottom)) 14px;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--fill-strong) transparent;
  }

  .card {
    --under: var(--card);
    flex: none;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 8px 14px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }

  .fill {
    gap: 10px;
    padding: 11px 14px 14px;
  }

  h3,
  p {
    margin: 0;
  }

  h3 {
    font-size: 1.05rem;
    font-weight: 400;
  }

  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 42px;
  }

  .mark {
    flex: none;
    display: grid;
    color: var(--accent);
  }

  input {
    flex: 0 1 76px;
    width: 76px;
    min-width: 0;
    height: 38px;
    font-size: 16px; /* or an iPhone zooms in on it */
    text-align: center;
  }

  .name {
    flex: 1;
    text-align: left;
  }

  input[aria-invalid='true'] {
    outline: 1.5px solid var(--danger);
  }

  select {
    flex: 1;
    min-width: 0;
    height: 38px;
    font-size: 16px;
  }

  /* Both the same width, one under the other. */
  .segmented {
    flex: none;
    width: 104px;
    margin-left: auto;
  }

  .segmented button {
    display: grid;
    place-items: center;
    min-width: 0;
    padding: 4px 0;
  }

  .dim {
    color: var(--fg-dim);
    font-size: 0.86rem;
    font-variant-numeric: tabular-nums;
  }

  .grow {
    flex: 1;
  }

  .ends {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 40px;
  }

  .arrange {
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 34px;
    padding: 4px 13px;
    font-size: 0.92rem;
  }
</style>
