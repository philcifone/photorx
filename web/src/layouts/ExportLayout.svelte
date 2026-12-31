<!-- A layout to a file: a PDF, with other layouts among its pages, or a picture. The
     pages are listed as in Export (PdfPages), and the server makes them the same way. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import XMark from 'rx-ui/XMark.svelte';
  import PdfPages from '../components/PdfPages.svelte';
  import { lower } from '../lib/rise';
  import { exportAs, thumbOf, type Format } from './api';
  import { layouts } from './layouts.svelte';
  import LedKey from './LedKey.svelte';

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

  $effect(() => {
    if (!dialog) return;
    if (layouts.exporting && !dialog.open) {
      why = '';
      order = id === undefined ? [] : [id];
      adding = false;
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
      const { files } = await exportAs(id, as, as === 'pdf' ? pages.map((p) => p.id) : [], as === 'pdf' && beside);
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
    <button class={['button primary', { busy: working }]} disabled={working} onclick={save}>{#if working}<i class="run"></i>{/if}{working ? 'Saving' : 'Export'}</button>
  </div>
  <div class="body scroll-well">
    <div class="segmented" role="radiogroup" aria-label="Kind of file">
      {#each FORMATS as f (f)}<button role="radio" aria-checked={as === f} class={{ on: as === f }} onclick={() => (as = f)}>{f.toUpperCase()}</button>{/each}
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
      <img class="own" src={thumbOf(own)} alt="" />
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
    max-height: 180px;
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
