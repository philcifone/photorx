<!-- The first scan of a library, at the top of the folder list: how many
     photos it has found. Nobody knows yet how many there are, so the bar
     only shows that it goes on. -->
<script lang="ts">
  let { library, photos }: { library: string; photos: number } = $props();
</script>

<section class="card">
  <div class="line">
    <b>Indexing {library}</b>
    <span class="dim small">{photos.toLocaleString()} {photos === 1 ? 'photo' : 'photos'}</span>
  </div>
  <div class="bar" role="progressbar" aria-label={`Indexing ${library}`}><i></i></div>
</section>

<style>
  .card {
    margin: 8px 12px 4px;
    padding: 12px 14px 14px;
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: var(--raised-low);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 2px 12px;
  }
  b {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .small {
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 5px;
    margin-top: 9px;
    border-radius: 3px;
    overflow: hidden;
    background: var(--fill-strong);
  }
  i {
    display: block;
    width: 34%;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    animation: glide 1.8s ease-in-out infinite alternate;
  }
  @keyframes glide {
    to {
      transform: translateX(194%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    i {
      animation: none;
    }
  }
</style>
