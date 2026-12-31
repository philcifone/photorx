<!-- The film key: a strip of photos and how many are on it. Lit while the strip shows. -->
<script lang="ts">
  import FilmMark from './FilmMark.svelte';
  let { n, on, says, onclick }: { n: number; /** Left out where it only brings the strip back. */ on?: boolean; says: string; onclick: () => void } = $props();
</script>

<button class={['raised glow film', { lit: on }]} aria-pressed={on} aria-label="{says}: {n}" title={says} {onclick}>
  <FilmMark size={20} strokeWidth={1.5} /><b>{n.toLocaleString()}</b>
</button>

<style>
  .film {
    display: flex;
    align-items: center;
    gap: 7px;
    width: auto;
    height: 34px;
    min-height: 0;
    margin: 0 4px 0 8px;
    padding: 0 11px 0 9px;
  }
  /* So many lines close together glow far more than one of Lucide's. */
  .film.raised.glow.lit > :global(svg) {
    filter: drop-shadow(0 0 2px color-mix(in srgb, var(--accent) 35%, transparent));
  }
  .film b {
    font-size: 0.9rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
