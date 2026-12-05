<!-- The loupe's info panel (SPEC 7): what Phil wrote about the photo
     (title, caption, keywords, notes; MetaFields, D-66), then its EXIF and
     file details.
     It follows the photo as you move. Details are fetched once per photo
     and kept for the session. Placement is provisional: a card under the
     loupe's header, right-aligned on wide screens. -->
<script lang="ts" module>
  import type { PhotoDetail } from '../lib/api';

  // Module level, so it outlives the panel: closing and reopening it, or
  // moving back to a photo, shows the details at once.
  const cache = new Map<number, PhotoDetail>();
</script>

<script lang="ts">
  import { getPhoto, type Described } from '../lib/api';
  import { infoRows } from '../lib/exif';
  import MetaFields from './MetaFields.svelte';

  let { id }: { id: number } = $props();

  // Raw: the details are replaced whole, never changed in place, so they
  // need no deep proxy.
  let detail = $state.raw<PhotoDetail | null>(null);
  let failed = $state(false);

  // Depends on `id` only. It must not read `detail` back after setting it:
  // that made the effect depend on its own output and loop (Svelte's
  // effect_update_depth_exceeded), so the cache hit is checked locally.
  $effect(() => {
    const want = id;
    const hit = cache.get(want);
    failed = false;
    detail = hit ?? null;
    if (hit) return;
    getPhoto(want)
      .then((d) => {
        cache.set(want, d);
        if (id === want) detail = d;
      })
      .catch(() => {
        if (id === want) failed = true;
      });
  });

  const rows = $derived(detail ? infoRows(detail) : []);

  /** A save came back: keep the cache current (the photo may be left by now). */
  function saved(photo: number, d: Described) {
    const hit = cache.get(photo);
    if (hit) cache.set(photo, { ...hit, ...d });
    if (detail?.id === photo) detail = { ...detail, ...d };
  }

  let fields = $state<ReturnType<typeof MetaFields>>();
  /** Put the cursor in the keyword field (the loupe's K key). */
  export function focusKeywords() {
    fields?.focusKeywords();
  }
</script>

<section class="panel" aria-label="Photo info">
  {#if detail}
    <!-- Remade per photo, so its fields start from that photo. -->
    {#key detail.id}
      <MetaFields bind:this={fields} id={detail.id} described={detail} onsaved={saved} />
    {/key}
    <dl>
      {#each rows as row (row.label)}
        <dt>{row.label}</dt>
        <dd>{row.value}</dd>
      {/each}
    </dl>
    {#if !detail.taken_at && !detail.model}
      <p class="none">No camera data in this file.</p>
    {/if}
  {:else if failed}
    <p class="none">Could not load the details.</p>
  {:else}
    <p class="none">Loading...</p>
  {/if}
</section>

<style>
  .panel {
    width: min(340px, 100%);
    max-height: 100%;
    overflow-y: auto;
    padding: 10px 14px;
    border-radius: var(--radius-lg);
    /* Frosted like the loupe's top bar (Phil, 2026-12-01): the cards'
       color, so it shows in both themes against the gray stage. */
    border: 1px solid var(--line);
    background: color-mix(in srgb, var(--card) 78%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
    box-shadow: 0 6px 20px var(--deck-shadow);
    color: var(--fg);
    font-size: 0.85rem;
  }
  @supports not (backdrop-filter: blur(1px)) {
    .panel {
      background: var(--card);
    }
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 12px;
    margin: 0;
  }
  dt {
    color: var(--fg-dim);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .none {
    margin: 0;
    color: var(--fg-dim);
  }
</style>
