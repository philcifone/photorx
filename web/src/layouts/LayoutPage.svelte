<!-- Layouts (SPEC 16): one page of a fixed size, with whole photos, words and shapes
     on it. The page on its stage, the layout's photos in a strip, and the list of
     what is on the page, as the Canvas tab has it: beside the stage on a desktop,
     under it on a phone. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import '../editor/editor.css';
  import LayoutList from './LayoutList.svelte';
  import LayoutStage, { type Arm } from './LayoutStage.svelte';
  import PhotoWell from './PhotoWell.svelte';
  import { pictureUrl } from './api';
  import { layouts } from './layouts.svelte';

  let { onadd, onedit, onleave }: { onadd: () => void; onedit: (slot: string) => void; onleave: () => void } = $props();

  let stage = $state<LayoutStage>();
  let arm = $state<Arm>(null);
  let cropping = $state(false);
  const used = $derived(new Set(layouts.page.items.flatMap((i) => (i.kind === 'photo' ? [i.slot] : []))));
  const note = $derived(!layouts.page.items.length && layouts.slots.length ? 'Tap a photo below, or drag it here' : '');

  // --- the strip: a tap puts a photo on the page, a drag puts it where it is let go ---
  let ghost = $state.raw<{ url: string; x: number; y: number } | null>(null);
  let dragged = false;
  function take(e: PointerEvent, slot: string, url: string) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    dragged = false;
    const [x, y] = [e.clientX, e.clientY];
    const el = e.currentTarget as HTMLElement;
    const move = (ev: PointerEvent) => {
      if (ev.pointerId !== e.pointerId) return;
      const far = Math.hypot(ev.clientX - x, ev.clientY - y);
      // Along the strip, a finger scrolls it: the browser takes that one.
      if (!ghost && far < 9) return;
      if (!ghost) el.setPointerCapture(e.pointerId);
      dragged = true;
      ghost = { url, x: ev.clientX, y: ev.clientY };
    };
    const end = (ev: PointerEvent) => {
      if (ev.pointerId !== e.pointerId) return;
      removeEventListener('pointermove', move);
      removeEventListener('pointerup', end);
      removeEventListener('pointercancel', end);
      const at = ghost && ev.type === 'pointerup' ? stage?.spot(ev.clientX, ev.clientY) : null;
      ghost = null;
      if (at) layouts.place(slot, at);
    };
    addEventListener('pointermove', move);
    addEventListener('pointerup', end);
    addEventListener('pointercancel', end);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.defaultPrevented || layouts.exporting || document.querySelector('dialog[open]')) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest('input, textarea, select')) return;
    const it = layouts.item;
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.code === 'KeyZ') (e.shiftKey ? layouts.redo : layouts.undo)();
    else if (mod && e.code === 'KeyD' && it) layouts.another(it);
    else if (mod) return;
    else if ((e.key === 'Delete' || e.key === 'Backspace') && it) layouts.drop(it.id);
    else if (e.key === 'Escape') {
      if (arm) arm = null;
      else if (cropping) cropping = false;
      else if (layouts.sel) layouts.sel = null;
      else onleave();
    } else return;
    e.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<div class="editor layout">
  {#if layouts.open}
    <div class="left">
      {#if layouts.error}<div class="told bad" role="status">{layouts.error}</div>{/if}
      {#if layouts.changed.length}
        <div class="told">
          <span>{layouts.changed.length === 1 ? '1 photo has' : `${layouts.changed.length} photos have`} changed in the library</span>
          <button class="raised" onclick={() => layouts.update()}><RefreshCw size={16} strokeWidth={1.75} />{layouts.changed.length === 1 ? 'Update' : 'Update all'}</button>
        </div>
      {/if}
      <LayoutStage bind:this={stage} bind:arm bind:cropping {note} />
      <PhotoWell>
        {#each layouts.slots as s (s.slot)}
          {const url = $derived(pictureUrl(layouts.open.id, s, 320))}
          <button
            class={['th', { on: used.has(s.slot), cur: layouts.item?.kind === 'photo' && layouts.item.slot === s.slot }]}
            onpointerdown={(e) => take(e, s.slot, url)}
            onclick={() => !dragged && layouts.place(s.slot)}
            title="Put {s.name} on the page"
            aria-label="Put {s.name} on the page"
          >
            {#if s.missing}<span class="gone">Missing</span>{:else}<img src={url} alt="" draggable="false" />{/if}
            {#if s.changed}<span class="chg"><RefreshCw size={12} strokeWidth={2.4} /></span>{:else if used.has(s.slot)}<i class="led"></i>{/if}
          </button>
        {/each}
        {#snippet end()}
          <button class="raised glow lit go" onclick={onadd} title="Add photos" aria-label="Add photos"><Plus size={24} strokeWidth={1.75} /></button>
        {/snippet}
      </PhotoWell>
    </div>
    <div class="side scroll-well"><LayoutList bind:arm bind:cropping {onedit} /></div>
  {:else}
    <p class="wait">{layouts.loading ? 'Loading...' : layouts.error || 'No such layout.'}</p>
  {/if}
</div>
{#if ghost}<img class="ghost" src={ghost.url} alt="" style:left="{ghost.x}px" style:top="{ghost.y}px" />{/if}

<style>
  .layout {
    position: fixed;
    inset: calc(var(--head-h) + env(safe-area-inset-top)) 0 0;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 380px;
    grid-template-rows: minmax(0, 1fr);
    background: var(--bg);
  }

  .left {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--deck);
  }

  .side {
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 14px 14px calc(20px + env(safe-area-inset-bottom));
    border-left: var(--hairline);
  }

  @media (max-width: 720px) {
    .layout {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 11fr) minmax(0, 9fr);
    }
    .side {
      padding: 12px 12px calc(16px + env(safe-area-inset-bottom));
      border-left: 0;
      border-top: var(--hairline);
    }
  }

  .told {
    --under: var(--card);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 14px;
    background: var(--card);
    border-bottom: var(--hairline);
    font-size: 0.88rem;
  }

  .told .raised {
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 34px;
    padding: 0 12px;
  }

  .bad {
    color: var(--danger);
  }

  .wait {
    grid-column: 1 / -1;
    place-self: center;
    color: var(--fg-dim);
  }

  .cur {
    outline: 2.5px solid var(--accent);
    outline-offset: 1px;
  }

  .led {
    position: absolute;
    right: 4px;
    bottom: 4px;
    width: 13px;
    height: 4px;
    border-radius: 2px;
    background: var(--accent);
    box-shadow: 0 0 6px var(--accent);
  }

  .chg {
    position: absolute;
    top: -5px;
    right: -5px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fabd2f;
    color: #1d2021;
  }

  .gone {
    display: grid;
    place-items: center;
    width: 66px;
    height: 100%;
    border-radius: inherit;
    background: #7a7a7a;
    color: #fff;
    font-size: 0.75rem;
  }

  .ghost {
    position: fixed;
    z-index: 60;
    height: 90px;
    translate: -50% -60%;
    opacity: 0.88;
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.45);
    pointer-events: none;
  }
</style>
