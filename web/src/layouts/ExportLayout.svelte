<!-- A layout to a file: a PDF, with other layouts as its next pages, or a picture. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import XMark from 'rx-ui/XMark.svelte';
  import { lower } from '../lib/rise';
  import { exportAs, thumbOf, type Format } from './api';
  import { layouts } from './layouts.svelte';

  let { onsaved }: { onsaved: (files: string[]) => void } = $props();
  let dialog = $state<HTMLDialogElement>();
  let as = $state<Format>('pdf');
  let beside = $state(true);
  let then = $state.raw<number[]>([]);
  let adding = $state(false);
  let working = $state(false);
  let why = $state('');
  const FORMATS: Format[] = ['pdf', 'jpeg', 'png', 'tiff'];
  const id = $derived(layouts.open?.id);
  const pages = $derived([id, ...(as === 'pdf' ? then : [])].flatMap((n) => layouts.list.find((l) => l.id === n) ?? []));
  const others = $derived(layouts.list.filter((l) => l.id !== id && !then.includes(l.id)));

  $effect(() => {
    if (!dialog) return;
    if (layouts.exporting && !dialog.open) {
      why = '';
      then = [];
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
      const { files } = await exportAs(id, as, as === 'pdf' ? then : [], as === 'pdf' && beside);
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
  <div class="window-head closes">
    <h2 id="exp-title">Export</h2>
    <button class="icon-btn flat" onclick={() => (layouts.exporting = false)} title="Close" aria-label="Close"><XMark /></button>
  </div>
  <div class="body">
    <div class="segmented" role="radiogroup" aria-label="Kind of file">
      {#each FORMATS as f (f)}<button role="radio" aria-checked={as === f} class={{ on: as === f }} onclick={() => (as = f)}>{f.toUpperCase()}</button>{/each}
    </div>
    <div class="pages">
      {#each pages as l, i (l.id)}
        <div class="page">
          <span class="spot"><img src={thumbOf(l)} alt="" /></span>
          <span>{as === 'pdf' ? `Page ${i + 1}` : l.name}</span>
          {#if i}<button class="icon-btn flat" onclick={() => (then = then.filter((n) => n !== l.id))} title="Take it out" aria-label="Take {l.name} out"><X size={16} strokeWidth={1.75} /></button>{/if}
        </div>
      {/each}
      {#if as === 'pdf' && others.length && !adding}
        <button class="page" onclick={() => (adding = true)}><span class="spot blank"><Plus size={24} strokeWidth={1.75} /></span><span>Add a layout</span></button>
      {/if}
    </div>
    {#if adding && as === 'pdf'}
      <p class="dim">Which one is next?</p>
      <div class="pages">
        {#each others as l (l.id)}
          <button class="page" onclick={() => ((then = [...then, l.id]), (adding = false))}><span class="spot"><img src={thumbOf(l)} alt="" /></span><span>{l.name}</span></button>
        {/each}
      </div>
    {/if}
    {#if as === 'pdf'}
      <label class="line">
        <span>A JPEG beside it<br /><span class="dim">With your export folder inside the library, it shows among your photos, to star and label. A PDF can't.</span></span>
        <input type="checkbox" class="switch" bind:checked={beside} />
      </label>
    {/if}
    <p class="dim">Saved to the layouts folder, in your export folder.</p>
    {#if !layouts.page.fill && (as === 'pdf' || as === 'jpeg')}<p class="dim">The page is clear. It stays so in a PNG or TIFF; here it is white.</p>{/if}
    {#if why}<p class="bad" role="status">{why}</p>{/if}
    <div class="end"><button class="button primary" disabled={working} onclick={save}>{working ? 'Saving' : 'Save'}</button></div>
  </div>
</dialog>

<style>
  .body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
    padding: 6px 18px 20px;
  }

  .pages {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }

  .page {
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

  .blank {
    border: 2px dashed var(--line);
    border-radius: 8px;
    color: var(--accent);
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

  .end {
    display: flex;
    justify-content: flex-end;
  }
</style>
