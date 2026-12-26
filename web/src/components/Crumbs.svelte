<!-- The breadcrumbs, a row under the top bar: Folders / trips / rome, and the
     open photo at the end. Every step but the last goes there. Too long for
     the screen, the row scrolls sideways and starts at its end, the part
     that tells pages apart, fading out at the left.

     Its height is --crumbs-h (app.css), which is 0 on a page without it. -->
<script lang="ts">
  import type { Crumb } from '../lib/crumbs';

  let { crumbs, onback }: { crumbs: Crumb[]; onback: () => void } = $props();

  let row = $state<HTMLElement>();
  let width = $state(0);
  /** Something is scrolled off at the left. */
  let cut = $state(false);
  // By its words: the list is made anew on every poll of the library, which
  // must not take back a row the finger has scrolled.
  const words = $derived(crumbs.map((c) => c.label).join('/'));
  $effect(() => {
    void [words, width];
    if (!row) return;
    row.scrollLeft = row.scrollWidth;
    cut = row.scrollLeft > 1;
  });
</script>

<nav class="breadcrumbs" aria-label="Where you are">
  <ol class:cut bind:this={row} bind:clientWidth={width} onscroll={() => (cut = (row?.scrollLeft ?? 0) > 1)}>
    {#each crumbs as c, i (i)}
      <li>
        {#if c.back}
          <button onclick={onback}>{c.label}</button>
        {:else if c.href}
          <a href={c.href}>{c.label}</a>
        {:else}
          <span aria-current={i === crumbs.length - 1 ? 'page' : undefined}>{c.label}</span>
        {/if}
        {#if c.from}<span class="from">in {c.from}</span>{/if}
      </li>
    {/each}
  </ol>
</nav>

<style>
  .breadcrumbs {
    height: var(--crumbs-h);
    box-sizing: border-box;
    padding: 0 env(safe-area-inset-right) 0 env(safe-area-inset-left);
    border-bottom: 1px solid var(--line);
    /* As the bar: the cards' color, frosted. */
    background: color-mix(in srgb, var(--card) 78%, transparent);
    backdrop-filter: saturate(180%) blur(20px);
    box-shadow: var(--cast);
    font-family: var(--font);
    font-size: 0.9rem;
  }
  @supports not (backdrop-filter: blur(1px)) {
    .breadcrumbs {
      background: var(--card);
    }
  }
  ol {
    display: flex;
    height: 100%;
    margin: 0;
    padding: 0 10px;
    list-style: none;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: none;
    white-space: nowrap;
  }
  ol::-webkit-scrollbar {
    display: none;
  }
  ol.cut {
    mask-image: linear-gradient(to right, transparent, #000 28px);
  }
  li {
    flex: none;
    display: flex;
    align-items: stretch;
  }
  li + li::before {
    content: '/';
    align-self: center;
    padding-top: 4px;
    color: var(--fg-dim);
    opacity: 0.6;
  }
  /* The whole height of the row takes the finger. The words are a little
     low in it: the bar's tabs hang into its top. */
  a,
  button,
  span {
    display: flex;
    align-items: center;
    min-height: 0;
    padding: 4px 6px 0;
    font: inherit;
    text-decoration: none;
    color: var(--fg-dim);
  }
  a,
  button {
    color: var(--accent);
  }
  a:active,
  button:active {
    opacity: 0.6;
  }
  [aria-current] {
    color: var(--fg);
  }
  .from {
    padding-left: 0;
    opacity: 0.75;
    font-size: 0.8rem;
  }
</style>
