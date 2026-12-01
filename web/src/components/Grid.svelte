<!-- Thumbnails of one folder on the neutral stage. Images load lazily, so
     the server only renders what scrolls into view. Phase 1 replaces this
     with a virtualized grid for very large folders (SPEC 7). -->
<script lang="ts">
  import { Flag, FlagOff, Star } from '@lucide/svelte';
  import { thumbUrl, type Photo } from '../lib/api';

  let { photos, onopen }: { photos: Photo[]; onopen: (index: number) => void } = $props();

  // Photos whose thumbnail could not be made (unsupported or damaged).
  let failed = $state(new Set<number>());
</script>

<div class="grid">
  {#each photos as photo, i (photo.id)}
    <button class="cell" class:rejected={photo.flag === -1} title={photo.name} onclick={() => onopen(i)}>
      <span class="frame">
        {#if failed.has(photo.id)}
          <span class="placeholder">{photo.name}</span>
        {:else}
          <img
            src={thumbUrl(photo.id, 'g')}
            alt={photo.name}
            loading="lazy"
            decoding="async"
            onerror={() => (failed = new Set(failed).add(photo.id))}
          />
        {/if}
      </span>
      <!-- The marks sit below the photo, never on it (Phil, 2026-11-30). The
           row is there even when empty, so every grid row lines up. The
           badges' look is still provisional (phase 2 options round). -->
      <span class="marks">
        {#if photo.flag !== 0 || photo.rating > 0 || photo.color}
        <span class="badges">
          {#if photo.flag === 1}
            <span class="pick"><Flag size={13} strokeWidth={2} fill="currentColor" /></span>
          {:else if photo.flag === -1}
            <span class="reject"><FlagOff size={13} strokeWidth={2} /></span>
          {/if}
          {#if photo.rating > 0}
            <span class="stars"><Star size={12} strokeWidth={2} fill="currentColor" />{photo.rating}</span>
          {/if}
          {#if photo.color}
            <span class="dot" style:background={`var(--label-${photo.color})`}></span>
          {/if}
        </span>
        {/if}
      </span>
    </button>
  {/each}
</div>

<style>
  /* Cells touch, and each draws a hairline on its right and bottom edge,
     so the grid reads as a table of cells and every row of marks clearly
     belongs to the photo above it (Phil, 2026-11-30). Borders on the cells,
     not a colored gap, so a short last row leaves no colored holes. */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  }
  @media (max-width: 480px) {
    .grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  .cell {
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 8px 8px 4px;
    border-right: 1px solid var(--stage-line);
    border-bottom: 1px solid var(--stage-line);
  }
  /* A square for the photo; the marks row follows it. */
  .frame {
    position: relative;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
  }
  .marks {
    height: 22px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding-top: 4px;
  }
  .cell:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  @media (hover: hover) {
    .cell:hover {
      background: rgb(255 255 255 / 0.06);
    }
  }
  /* The image fills the square frame and object-fit letterboxes it, so
     portrait and landscape photos both show whole. (A percentage
     max-height inside a grid cell is ignored by Safari, which cropped
     portrait photos on the iPhone; this works everywhere.) */
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  /* Off looks off (design.md rule 8): rejected photos are dimmed. */
  .rejected img {
    opacity: 0.35;
  }
  .badges {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 2px 6px;
    border-radius: 9px;
    background: rgb(0 0 0 / 0.55);
    color: #eee;
    font-size: 0.75rem;
    line-height: 1;
  }
  .badges > span {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 16px;
  }
  .pick {
    color: var(--label-green);
  }
  .reject {
    color: var(--label-red);
  }
  .stars {
    color: var(--label-yellow);
  }
  .dot {
    width: 10px;
    height: 10px !important;
    border-radius: 50%;
  }
  .placeholder {
    color: var(--stage-fg);
    opacity: 0.6;
    font-size: 0.75rem;
    word-break: break-all;
    text-align: center;
  }
</style>
