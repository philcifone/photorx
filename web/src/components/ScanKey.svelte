<!-- The arrows in the top bar: they turn while the library is scanned or
     photos are imported, and a tap opens a small window that says what is
     going on and why, with Stop; or, with nothing going on, how the last
     scan went. The scans to choose from are at its foot. -->
<script lang="ts">
  import { RefreshCw } from '@lucide/svelte';
  import type { LastScan, Scan } from '../lib/api';
  import { counted, heading, howLong, lastly, share, why } from '../lib/scan';

  let {
    scan,
    last,
    copying = null,
    here = false,
    size = 20,
    onscan,
    onstop,
    onimport,
  }: {
    scan: Scan | null;
    last: LastScan | null;
    /** An import under way: "120 of 916". */
    copying?: string | null;
    /** A folder is open, which can be scanned alone. */
    here?: boolean;
    size?: number;
    onscan: (what: 'quick' | 'here' | 'full') => void;
    onstop: () => void;
    /** Show the import's own window. */
    onimport: () => void;
  } = $props();

  let open = $state(false);
  let box: HTMLElement;
  const busy = $derived(scan !== null || copying !== null);
  const part = $derived(scan && share(scan));
  const title = $derived(
    copying ? `Importing, ${copying}` : scan ? `${heading(scan)}: ${counted(scan)}` : 'Index the library',
  );

  /** A press anywhere else closes it. */
  function elsewhere(e: PointerEvent) {
    if (open && !box.contains(e.target as Node)) open = false;
  }
  function key(e: KeyboardEvent) {
    if (!open || e.key !== 'Escape') return;
    e.stopPropagation();
    open = false;
  }
</script>

<svelte:window onpointerdowncapture={elsewhere} onkeydowncapture={key} />

<div class="scan" bind:this={box}>
  <button class="icon-btn flat" class:spinning={busy} aria-label={title} {title} aria-expanded={open} onclick={() => (open = !open)}>
    <RefreshCw {size} strokeWidth={1.75} />
  </button>
  {#if open}
    <div class="pop" role="dialog" aria-label="Indexing">
      {#if copying}
        <div class="line">
          <span class="what">Importing</span>
          <span class="dim num">{copying}</span>
          <button class="button" onclick={() => { open = false; onimport(); }}>Show</button>
        </div>
      {/if}
      {#if scan}
        <div class="line">
          <span class="what">{heading(scan)}</span>
          <span class="dim">{scan.paused ? 'Waits for the import' : howLong(scan.seconds)}</span>
          <button class="button" onclick={onstop}>Stop</button>
        </div>
        <progress max="1" value={part ?? undefined}></progress>
        <p class="num">{counted(scan)}</p>
        <p class="path mono dim" title={scan.current}><bdi>{scan.current || '/'}</bdi></p>
        <p class="dim">{why(scan)}.</p>
      {:else if !copying}
        <p class="dim">{last ? lastly(last) : 'Not checked yet'}</p>
      {/if}
      <div class="keys">
        <button class="button" title="Look for what was added, removed or renamed" onclick={() => onscan('quick')}>Quick index</button>
        {#if here}
          <button class="button" title="Read this folder and all below it again" onclick={() => onscan('here')}>This folder</button>
        {/if}
        <button class="button" title="Read every folder again; slow on a big library" onclick={() => onscan('full')}>Full index</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .scan {
    display: flex;
  }
  .spinning :global(svg) {
    animation: spin 1s linear infinite;
  }
  @media (prefers-reduced-motion: reduce) {
    .spinning :global(svg) {
      animation-duration: 6s;
    }
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  /* Under the bar, at the right: over the page, and as wide as it needs on a
     phone. */
  .pop {
    --under: var(--card);
    position: fixed;
    top: calc(env(safe-area-inset-top) + var(--bar-h) + 14px);
    right: calc(10px + env(safe-area-inset-right));
    z-index: 5;
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: min(340px, calc(100vw - 20px));
    padding: 12px 14px 14px;
    border: var(--hairline);
    border-radius: var(--radius-lg);
    background: var(--card);
    box-shadow: 0 10px 34px rgb(0 0 0 / 0.35);
    font-size: 0.9rem;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .what {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .line .dim {
    flex: 1;
    white-space: nowrap;
  }
  p {
    margin: 0;
  }
  .num {
    font-variant-numeric: tabular-nums;
  }
  /* The end of a long path says more than its start. */
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
    font-size: 0.8rem;
  }
  .mono {
    font-family: var(--font-mono);
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  .keys {
    display: flex;
    gap: 8px;
    margin-top: 4px;
    padding-top: 12px;
    border-top: var(--hairline);
  }
  .keys .button {
    flex: 1;
    padding-inline: 6px;
    white-space: nowrap;
  }
</style>
