<!-- The info panel (SPEC 7): what Phil wrote about the photo
     (title, caption, keywords, notes; MetaFields, D-66), then its EXIF and
     file details.
     It follows the photo as you move. Details are fetched once per photo
     and kept for the session.

     It fills the opened bottom bar, the editor's (Editor) or the grid's and
     photo view's (InfoBar), so it has no surface of its own. In a wide bar
     (a container named `info`) it stands in columns. -->
<script lang="ts" module>
  import { getPhoto, type PhotoDetail } from '../lib/api';

  // Module level, so it outlives the panel: closing and reopening it, or
  // moving back to a photo, shows the details at once.
  const cache = new Map<number, PhotoDetail>();

  /** On their way: the bar's line and the panel ask for the same photo. */
  const asked = new Map<number, Promise<PhotoDetail>>();

  /** A photo's details, from here if they were fetched before. */
  export async function details(id: number): Promise<PhotoDetail> {
    const hit = cache.get(id);
    if (hit) return hit;
    let p = asked.get(id);
    if (!p) {
      p = getPhoto(id).finally(() => asked.delete(id));
      asked.set(id, p);
    }
    const d = await p;
    if (!cache.has(id)) cache.set(id, d);
    return d;
  }

  /** Drop these photos' details (changed elsewhere: the selection sheet,
   *  an undo), so the panel fetches them again. */
  export function forgetDetails(ids: number[]): void {
    for (const id of ids) cache.delete(id);
  }

  /** Drop every photo's details (a keyword renamed or deleted). */
  export function forgetAllDetails(): void {
    cache.clear();
  }
</script>

<script lang="ts">
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import type { Described } from '../lib/api';
  import { infoRows, type InfoRow } from '../lib/exif';
  import MetaFields from './MetaFields.svelte';

  interface Props {
    id: number;
    /** It is a dupe: of which photo, and to remove it. */
    dupe?: { of: string; remove: () => void } | null;
    /** The photos either side, whose details are fetched ahead so moving
     *  on while keywording shows the next one at once. */
    near?: number[];
    /** Enter in an empty keyword field (MetaFields). */
    onnext?: (dir: 1 | -1) => void;
    /** More rows, after the photo's own. */
    extra?: InfoRow[];
  }
  let { id, dupe = null, near = [], onnext, extra = [] }: Props = $props();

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
    details(want)
      .then((d) => {
        if (id === want) detail = d;
      })
      .catch(() => {
        if (id === want) failed = true;
      });
  });

  // Fetch the neighbors ahead, quietly (a failure shows when one is opened).
  $effect(() => {
    for (const n of near) {
      details(n).catch(() => {});
    }
  });

  const rows = $derived(detail ? [...infoRows(detail), ...extra] : []);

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

<section class="panel" aria-label="Metadata & Keywords">
  <!-- Always in place, so its keyword field keeps the cursor from photo
       to photo; it waits while a photo's details load. -->
  <div class="written">
    <MetaFields bind:this={fields} {id} described={detail?.id === id ? detail : null} onsaved={saved} {onnext} />
  </div>
  <div class="file">
    {#if dupe}
      <div class="dupe">
        <span>Dupe of {dupe.of}</span>
        {#key id}<ConfirmKeys title="Remove this dupe" Icon={Trash2} choices={[{ name: 'Remove dupe', title: 'With its edit and stars. The photo and its file stay', act: dupe.remove }]} />{/key}
      </div>
    {/if}
    {#if detail}
      <dl>
        {#each rows as row (row.label)}
          <dt>{row.label}</dt>
          <dd>{row.value}</dd>
        {/each}
      </dl>
      {#if !detail.taken_at && !detail.model && !detail.scan}
        <p class="none">No camera data in this file.</p>
      {/if}
    {:else if failed}
      <p class="none">Could not load the details.</p>
    {:else}
      <p class="none">Loading...</p>
    {/if}
  </div>
</section>

<style>
  .panel {
    padding: 10px var(--pad) 16px;
    color: var(--fg);
    font-size: 0.85rem;
  }
  .dupe {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 10px;
  }
  .dupe > span {
    min-width: 0;
    overflow-wrap: anywhere;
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

  /* A wide bar: what was written at the left, the file's rows beside it. */
  @container info (min-width: 760px) {
    .panel {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr);
      gap: 0 40px;
    }
    .written {
      --meta-line: none;
    }
    dl {
      grid-template-columns: auto minmax(0, 1fr) auto minmax(0, 1fr);
      gap: 6px 16px;
    }
  }
</style>
