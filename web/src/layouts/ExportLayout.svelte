<!-- A layout to a file: a PDF, with other layouts among its pages, or a picture. The
     pages are listed as in Export (PdfPages), and the server makes them the same way. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import XMark from 'rx-ui/XMark.svelte';
  import PdfPages from '../components/PdfPages.svelte';
  import { lower } from '../lib/rise';
  import { exportAs, read, thumbOf, type Format } from './api';
  import { layouts } from './layouts.svelte';
  import LedKey from './LedKey.svelte';
  import { resizedPage, same, sizesIn, type Page } from './page';

  let { onsaved }: { onsaved: (files: string[]) => void } = $props();
  let dialog = $state<HTMLDialogElement>();
  let as = $state<Format>('pdf');
  let beside = $state(true);
  /** The PDF's pages, in order: this layout, and others. */
  let order = $state.raw<number[]>([]);
  let adding = $state(false);
  let working = $state(false);
  let why = $state('');
  const FORMATS: Format[] = ['pdf', 'jpeg', 'png', 'tiff'];
  const id = $derived(layouts.open?.id);
  const listed = $derived(order.flatMap((n) => layouts.list.find((l) => l.id === n) ?? []));
  const pages = $derived(listed.map((l) => ({ key: `l${l.id}`, id: l.id, name: l.name, thumb: thumbOf(l) })));
  const own = $derived(layouts.list.find((l) => l.id === id));
  const others = $derived(layouts.list.filter((l) => !order.includes(l.id)));

  // --- another size, for these files alone: the page is laid out for it as Canvas
  // would (resizedPage), and the layout stays as it is ---
  const page = $derived(layouts.page);
  const land = $derived(page.w > page.h);
  /** One of the standard ones by its name, `own` or `other`. */
  let choice = $state('own');
  let typed = $state<[string, string]>(['5', '7']);
  const sizes = $derived(sizesIn(layouts.cm).filter((s) => !same([s.w, s.h], [Math.min(page.w, page.h), Math.max(page.w, page.h)])));
  const inches = (v: string) => Math.round((Number(v.replace(',', '.')) / (layouts.cm ? 2.54 : 1)) * 1000) / 1000;
  /** Its short side and its long one, in inches; undefined for the layout's own. */
  const size = $derived.by((): [number, number] | undefined => {
    const s = sizes.find((s) => s.name === choice);
    if (s) return [s.w, s.h];
    if (choice !== 'other') return undefined;
    const [a, b] = typed.map(inches);
    return [Math.min(a, b), Math.max(a, b)];
  });
  const sizeOk = $derived(!size || size.every((v) => v >= 1 && v <= 60));
  /** A page at that size, the way round it is. */
  const at = (p: Page): Page => (!size ? p : p.w > p.h ? resizedPage(p, size[1], size[0]) : resizedPage(p, size[0], size[1]));
  const out = $derived(sizeOk ? at(page) : page);
  /** Behind the small picture, for the room another shape leaves. A gradient: about. */
  const fill = $derived(typeof page.fill === 'object' ? `linear-gradient(${page.fill.from}, ${page.fill.to})` : page.fill);

  /** Every page of the file at that size. */
  async function sized(ids: number[]) {
    if (!size) return undefined;
    const all = await Promise.all(ids.map(async (n) => [n, at(n === id ? page : (await read(n)).page)] as const));
    const name = choice === 'other' ? size.map(layouts.said).join('x') : choice.replaceAll(' ', '');
    return { name, pages: Object.fromEntries(all) };
  }

  $effect(() => {
    if (!dialog) return;
    if (layouts.exporting && !dialog.open) {
      why = '';
      order = id === undefined ? [] : [id];
      adding = false;
      choice = 'own';
      // Its last change first, or an older page would be written.
      void layouts.flush().then(() => layouts.refresh());
      dialog.showModal();
    } else if (!layouts.exporting && dialog.open) void lower(dialog);
  });

  async function save() {
    if (id === undefined || working) return;
    working = true;
    why = '';
    try {
      await layouts.flush();
      if (layouts.error) throw new Error(layouts.error);
      const all = as === 'pdf' ? pages.map((p) => p.id) : [id];
      const { files } = await exportAs(id, as, all, as === 'pdf' && beside, await sized(all));
      layouts.exporting = false;
      void layouts.refresh();
      onsaved(files);
    } catch (e) {
      why = e instanceof Error ? e.message : String(e);
    } finally {
      working = false;
    }
  }
</script>

<dialog class="rises" bind:this={dialog} aria-labelledby="exp-title" onclose={() => (layouts.exporting = false)} oncancel={(e) => (e.preventDefault(), (layouts.exporting = false))}>
  <div class="window-head lip">
    <button class="icon-btn flat" onclick={() => (layouts.exporting = false)} title="Close" aria-label="Close"><XMark /></button>
    <h2 id="exp-title">{as === 'pdf' ? `PDF of ${pages.length} page${pages.length === 1 ? '' : 's'}` : 'Export'}</h2>
    <button class={['button primary', { busy: working }]} disabled={working || !sizeOk} onclick={save}>{#if working}<i class="run"></i>{/if}{working ? 'Saving' : 'Export'}</button>
  </div>
  <div class="body scroll-well">
    <div class="segmented" role="radiogroup" aria-label="Kind of file">
      {#each FORMATS as f (f)}<button role="radio" aria-checked={as === f} class={{ on: as === f }} onclick={() => (as = f)}>{f.toUpperCase()}</button>{/each}
    </div>
    <div class="card">
      <div class="line">
        <span>Size</span>
        <select bind:value={choice} aria-label="Size">
          <option value="own">Its own, {layouts.sides(page.w, page.h)}</option>
          {#each sizes as s (s.name)}<option value={s.name}>{land && s.name.includes(' x ') ? s.name.split(' x ').reverse().join(' x ') : s.name}</option>{/each}
          <option value="other">Another size</option>
        </select>
      </div>
      {#if choice === 'other'}
        <div class="line sides">
          <input type="text" inputmode="decimal" bind:value={typed[0]} onfocus={(e) => e.currentTarget.select()} aria-label="One side" autocomplete="off" />
          <span class="dim">x</span>
          <input type="text" inputmode="decimal" bind:value={typed[1]} onfocus={(e) => e.currentTarget.select()} aria-label="The other side" autocomplete="off" />
          <span class="dim">{layouts.cm ? 'cm' : 'in'}</span>
        </div>
      {/if}
      <p class="dim">
        {#if !sizeOk}{layouts.cm ? '2.54 to 152.4 cm' : '1 to 60 inches'} a side.{:else}{Math.round(out.w * out.dpi).toLocaleString()} x {Math.round(out.h * out.dpi).toLocaleString()} pixels at {out.dpi} dpi.{#if size}{' '}All of the page, in the middle; the layout stays as it is.{/if}{/if}
      </p>
    </div>
    {#if as === 'pdf'}
      <PdfPages {pages} keep="l{id}" stays="the layout stays" onchange={(p) => (order = p.map((l) => l.id))} />
      {#if adding}
        <p class="dim">Which one is next?</p>
        <div class="others">
          {#each others as l (l.id)}
            <button onclick={() => ((order = [...order, l.id]), (adding = false))}><span class="spot"><img src={thumbOf(l)} alt="" /></span><span>{l.name}</span></button>
          {/each}
        </div>
      {:else if others.length}
        <button class="button add" onclick={() => (adding = true)}><Plus size={18} strokeWidth={1.75} />Add a layout</button>
      {/if}
      <div class="line">
        <span>A JPEG beside it<br /><span class="dim">With your export folder inside the library, it shows among your photos, to star and label. A PDF can't.</span></span>
        <LedKey on={beside} label="A JPEG beside it" onclick={() => (beside = !beside)} />
      </div>
    {:else if own}
      <!-- As the file will be: all of the page, in the middle of that size. -->
      <img class="own" src={thumbOf(own)} alt="" style:aspect-ratio="{out.w} / {out.h}" style:background={fill} />
    {/if}
    <p class="dim">Saved to the layouts folder, in your export folder.</p>
    {#if !layouts.page.fill && (as === 'pdf' || as === 'jpeg')}<p class="dim">The page is clear. It stays so in a PNG or TIFF; here it is white.</p>{/if}
    {#if why}<p class="bad" role="status">{why}</p>{/if}
  </div>
</dialog>

<style>
  .body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
    max-height: calc(100dvh - 120px);
    padding: 14px 18px 20px;
    overflow-y: auto;
  }

  .card {
    --under: var(--card);
    display: grid;
    gap: 6px;
    padding: 8px 14px 12px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }

  .card .line {
    min-height: 40px;
  }

  .card .sides {
    justify-content: flex-end;
    gap: 10px;
  }

  .sides input {
    width: 72px;
    font-size: 16px; /* smaller, and an iPhone zooms the page to it */
    text-align: center;
  }

  .others {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }

  .others button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    width: 92px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--fg);
    font-size: 0.86rem;
    text-align: center;
  }

  .spot {
    display: grid;
    place-items: center;
    width: 92px;
    height: 92px;
  }

  .spot img {
    max-width: 92px;
    max-height: 92px;
    box-shadow: 0 2px 9px rgb(0 0 0 / 0.35);
  }

  .own {
    justify-self: center;
    max-width: 100%;
    height: 180px;
    object-fit: contain;
    box-shadow: 0 2px 9px rgb(0 0 0 / 0.35);
  }

  .add {
    justify-self: start;
  }

  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  .dim {
    color: var(--fg-dim);
    font-size: 0.88rem;
  }

  p {
    margin: 0;
  }

  .bad {
    color: var(--danger);
  }
</style>
