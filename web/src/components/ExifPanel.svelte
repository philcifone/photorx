<!-- The loupe's info panel (SPEC 7): the photo's EXIF and file details.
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
  import { getPhoto } from '../lib/api';
  import { infoRows } from '../lib/exif';

  let { id }: { id: number } = $props();

  let detail = $state<PhotoDetail | null>(null);
  let failed = $state(false);

  $effect(() => {
    const want = id;
    failed = false;
    detail = cache.get(want) ?? null;
    if (detail) return;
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
</script>

<section class="panel" aria-label="Photo info">
  {#if detail}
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
    background: var(--glass);
    backdrop-filter: blur(16px);
    color: #eee;
    font-size: 0.85rem;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 12px;
    margin: 0;
  }
  dt {
    color: rgb(238 238 238 / 0.6);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-variant-numeric: tabular-nums;
  }
  .none {
    margin: 0;
    color: rgb(238 238 238 / 0.7);
  }
</style>
