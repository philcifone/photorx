<!-- The bottom bar of the grid and the photo view, which opens to the
     photo's details (ExifPanel). One bar for both, so it stays open from
     photo to photo, and from the grid into the photo view and back.

     It is one drawer, as wide as the window: closed, all but its top line is
     below the window's foot, and opening slides it up. It covers nothing
     once it is there: the page keeps `room` px free for it. It passes over
     the grid on its way, which gives up the room (and takes it back) only
     while the drawer hides that; the photo view moves along with it. -->
<script lang="ts" module>
  /** How long it takes: the photo view's own motion keeps to it. */
  export const SLIDE = { phone: 300, desktop: 375 };
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import { Aperture } from '@lucide/svelte';
  import type { Photo, PhotoDetail } from '../lib/api';
  import { formatLabel, formatSize } from '../lib/exif';
  import BarLine from './BarLine.svelte';
  import ExifPanel, { details } from './ExifPanel.svelte';
  import FileName from './FileName.svelte';
  import { extension, rawFirst } from '../lib/stack';

  interface Props {
    /** The photo it shows: the open one, or the grid's current one. */
    photo: Photo | null;
    /** Its shot's files, when a RAW and its JPEG are one cell. */
    files?: Photo[];
    /** It is a dupe: of which photo, and to remove it. */
    dupe?: { of: string; remove: () => void } | null;
    /** The photos either side, fetched ahead (ExifPanel). */
    near: number[];
    /** Enter in an empty keyword field: on to the next photo. */
    onnext: (dir: 1 | -1) => void;
    /** In the photo view: a lit aperture at the right says the photo is
     *  edited. In the grid each photo has its own (Grid). */
    marked?: boolean;
    open: boolean;
    ontoggle: () => void;
    /** Out: the room it takes at the window's foot, in px, where it is going. */
    room?: number;
    /** Out: the same, but only once it has arrived. */
    settledRoom?: number;
  }
  let {
    photo,
    files = [],
    dupe = null,
    near,
    onnext,
    marked = false,
    open,
    ontoggle,
    room = $bindable(0),
    settledRoom = $bindable(0),
  }: Props = $props();

  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let innerWidth = $state(window.innerWidth);
  let innerHeight = $state(window.innerHeight);
  const phone = $derived(innerWidth <= 760);
  const slide = $derived(calm ? 0 : phone ? SLIDE.phone : SLIDE.desktop);

  let lineH = $state(0);
  let homeH = $state(0); // an iPhone's home bar, below the closed line
  const closedH = $derived(lineH + homeH);
  // A set height, not its content's: the photos either side have more or
  // less to say, and the page must not jump from one to the next.
  const openH = $derived(Math.round(phone ? innerHeight * 0.42 : Math.min(256, innerHeight * 0.45)));

  /** It has arrived where `open` says. */
  // svelte-ignore state_referenced_locally
  let up = $state(open); // open and still
  // svelte-ignore state_referenced_locally
  let shown = $state(open); // any of its inside on screen
  $effect(() => {
    if (open) shown = true;
    else up = false;
    const t = setTimeout(() => {
      up = open;
      shown = open;
    }, slide);
    return () => clearTimeout(t);
  });
  $effect(() => {
    room = open ? openH : closedH;
    settledRoom = up ? openH : closedH;
  });

  // A phone's text field has the cursor: it stands taller, so the field is
  // clear of the keyboard, over the photo rather than squeezing it.
  let writing = $state(false);
  const isField = (t: EventTarget | null) => t instanceof HTMLElement && t.matches('input, textarea');
  $effect(() => {
    if (!open) writing = false;
  });

  // The line's facts. The name and format are known at once; the sizes come
  // with the photo's details, which the panel then has ready too.
  let facts = $state.raw<PhotoDetail | null>(null);
  $effect(() => {
    const id = photo?.id;
    facts = null;
    if (id === undefined) return;
    details(id)
      .then((d) => {
        if (photo?.id === id) facts = d;
      })
      .catch(() => {}); // the line does without
  });

  let panel = $state<ReturnType<typeof ExifPanel>>();
  /** Put the cursor in the keyword field (K), once it is on the page. */
  export async function focusKeywords() {
    await tick();
    panel?.focusKeywords();
  }
</script>

<svelte:window bind:innerWidth bind:innerHeight />

<section
  class="bar"
  class:open
  id="info-bar"
  aria-label="Metadata & Keywords"
  style:height={writing && phone ? '78%' : `${openH}px`}
  style:--closed-h="{closedH}px"
  style:--slide="{slide}ms"
>
  <div class="front" data-foot bind:offsetHeight={lineH}>
    <BarLine {open} {ontoggle} controls={shown ? 'info-inside' : undefined}>
      {#if photo}
        {#if files.length > 1}
          {@const [first, ...rest] = rawFirst(files)}
          <!-- Both files are what is worked on here; Edit opens the raw. -->
          <FileName name={first.name} />
          <span class="with">& {rest.map((f) => `.${extension(f.name)}`).join(' ')}</span>
        {:else}<FileName name={photo.name} />{/if}
        {#if facts?.width && facts.height}<span class="wide">{facts.width}x{facts.height}</span>{/if}
        {#if files.length < 2}<span>{formatLabel(photo.kind)}{#if facts}, {formatSize(facts.size)}{/if}</span>{/if}
        {#if marked && photo.edited}
          <span class="edited" role="img" aria-label="Edited" title="Edited"
            ><Aperture size={18} strokeWidth={1.75} /></span
          >
        {/if}
      {:else}
        <span>Metadata &amp; Keywords</span>
      {/if}
    </BarLine>
  </div>
  <div class="home" bind:offsetHeight={homeH}></div>
  {#if shown}
    <div
      class="inside"
      id="info-inside"
      inert={!open}
      onfocusin={(e) => (writing = isField(e.target))}
      onfocusout={(e) => {
        if (!isField(e.relatedTarget)) writing = false;
      }}
    >
      {#if photo}
        <ExifPanel bind:this={panel} id={photo.id} {dupe} {near} {onnext} />
      {:else}
        <p class="none">Choose a photo to see its details.</p>
      {/if}
    </div>
  {/if}
</section>

<style>
  /* One name with the file's before it: no gap of its own. */
  .with {
    margin-left: -9px;
    font-weight: 600;
    color: var(--fg);
  }
  .bar {
    --lift: 0;
    position: fixed;
    inset: auto 0 0;
    z-index: 11; /* the photo view is 10 */
    display: flex;
    flex-direction: column;
    background: linear-gradient(var(--bar), var(--bar)) var(--bg);
    transform: translateY(calc(100% - var(--closed-h)));
    /* The curve is a sine's ease in and out, as the editor's drawer. */
    transition:
      transform var(--slide) cubic-bezier(0.37, 0, 0.63, 1),
      height 0.3s ease-out;
    will-change: transform;
  }
  .bar.open {
    --lift: 1;
    transform: none;
  }
  .bar :global(.opener svg) {
    transition: transform var(--slide) cubic-bezier(0.37, 0, 0.63, 1);
  }
  .front {
    --line-foot: 6px;
    flex: none;
  }
  /* Only measured: what the home bar needs beyond the line's own foot. */
  .home {
    position: absolute;
    visibility: hidden;
    height: max(0px, env(safe-area-inset-bottom) - 6px);
  }
  .inside {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding-bottom: env(safe-area-inset-bottom);
    /* Wide enough, the panel stands in columns (ExifPanel). */
    container: info / inline-size;
  }
  /* Lit as the open folder's icon is (FolderRow). It is taller than the
     line's text, and must not make the line so. */
  .edited {
    display: flex;
    margin: -4px 0 -4px auto;
    color: var(--accent);
    filter: drop-shadow(0 0 3px color-mix(in srgb, var(--accent) 65%, transparent))
      drop-shadow(0 0 6px color-mix(in srgb, var(--accent) 35%, transparent));
  }
  .none {
    margin: 0;
    padding: 10px var(--pad);
    color: var(--fg-dim);
    font-size: 0.85rem;
  }
  @media (max-width: 760px) {
    .wide {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar {
      transition: none;
    }
  }
</style>
