<!-- RX-UI: a dark well of photos in a row, with a green key at its end if it has one, in
     the well too, as scanRx's PDF strip has (DocumentStage). The one strip there is: under
     the grid (Strip), under the photos one by one (CullStrip) and on a layout's page
     (LayoutPage), which say what a tap does and add their own marks and key.

     What is in hand has the outline, and a red trash can that takes it off (never a
     file: on a layout it takes the photo off the page too). A hold, or Ctrl or
     Shift with a click, starts marking several, and then a tap adds or takes out; a
     trash can after the last photo takes those off. -->
<script lang="ts" module>
  export interface Frame {
    name: string;
    /** Its picture; null when the photo is missing. */
    url: string | null;
    /** What a tap on it does, when that is not plain. */
    title?: string;
    label?: string;
    /** What its trash can says. */
    off: string;
  }
</script>

<script lang="ts" generics="T">
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { hold } from 'rx-ui/hold';
  import { tick, untrack, type Snippet } from 'svelte';
  import { flip } from 'svelte/animate';
  import type { Attachment } from 'svelte/attachments';
  import { quartOut } from 'svelte/easing';
  import { prefersReducedMotion } from 'svelte/motion';
  import { SvelteSet } from 'svelte/reactivity';
  import BinKey from './BinKey.svelte';

  let { list, key, about, at, many, inView = false, before = 0, after = 0, ontap, onmark, onremove, onclear, grab, faint, over, empty, end }: {
    /** Those drawn. */
    list: readonly T[];
    key: (t: T) => string;
    about: (t: T) => Frame;
    /** The one in hand, by its key, and those marked. */
    at: string | null;
    many: ReadonlySet<string>;
    /** The one in hand is the one shown above: it is kept near the middle. */
    inView?: boolean;
    /** So many more on either side, not drawn. */
    before?: number;
    after?: number;
    /** A plain tap, with none marked. */
    ontap: (key: string) => void;
    /** Mark it, or not any more; with `run`, all from the one in hand to it. */
    onmark: (key: string, run: boolean) => void;
    onremove: (keys: ReadonlySet<string>) => void;
    /** Photos are gathered here: the last one put on comes into sight, and from the
     *  fourth on the trash can is there for all of them. */
    onclear?: () => void;
    /** Instead of the hold: it can be dragged, and says itself when it is held. */
    grab?: (key: string) => Attachment<HTMLElement>;
    faint?: (t: T) => boolean;
    /** What lies on a photo: its marks. */
    over?: Snippet<[T]>;
    /** With nothing on it. */
    empty?: Snippet;
    /** The key at its end. */
    end?: Snippet;
  } = $props();

  /** Pictures that did not come, by address: their names stand in, as in the grid. */
  const shut = new SvelteSet<string>();

  function tap(k: string, e: MouseEvent) {
    if (many.size || e.shiftKey || e.ctrlKey || e.metaKey) onmark(k, e.shiftKey);
    else ontap(k);
  }

  // Photos come and go as scanRx's do on its strip. More than a few at once are
  // simply there, or gone.
  const FEW = 12;
  const ARRIVE_MS = 420;
  const APART_MS = 90;
  let had = new Set<string>();
  let jump = false;
  $effect.pre(() => {
    const now = new Set(list.map(key));
    const stay = [...now].filter((k) => had.has(k)).length;
    jump = now.size + had.size - 2 * stay > FEW;
    had = now;
  });
  const still = () => prefersReducedMotion.current || jump;
  // Several at once come one after another.
  let arriving = 0;
  function arrivalDelay() {
    if (!arriving) setTimeout(() => (arriving = 0));
    return arriving++ * APART_MS;
  }
  function arrive(node: HTMLElement) {
    const w = node.offsetWidth;
    return {
      delay: still() ? 0 : arrivalDelay(),
      duration: still() ? 0 : ARRIVE_MS,
      easing: quartOut,
      css: (t: number, u: number) => `width: ${t * w}px; margin-right: ${-8 * u}px; transform: translateX(${u * 70}px); opacity: ${Math.min(1, t / 0.6)}`,
    };
  }
  function leave(node: HTMLElement) {
    const w = node.offsetWidth;
    return {
      duration: still() ? 0 : 180,
      css: (t: number, u: number) => `width: ${t * w}px; margin-right: ${-8 * u}px; opacity: ${t}; transform: scale(${0.9 + 0.1 * t})`,
    };
  }

  /** From so many on, the trash can for all: fewer are as soon taken off one by one. */
  const ENOUGH = 4;
  const n = $derived(before + list.length + after);
  // It waits for the photo that brings it to have settled, or the two push each
  // other as they come. The row then follows it into sight.
  let bin = $state(untrack(() => n >= ENOUGH));
  let drew = untrack(() => n);
  $effect(() => {
    const added = n - drew;
    drew = n;
    if (!onclear || n < ENOUGH) bin = false;
    else if (!untrack(() => bin)) {
      const show = () => {
        bin = true;
        void tick().then(follow);
      };
      const timer = setTimeout(show, prefersReducedMotion.current || added > FEW ? 0 : ARRIVE_MS + Math.max(0, added - 1) * APART_MS + 40);
      return () => clearTimeout(timer);
    }
  });

  // The last one put on it comes into sight, followed while the row grows.
  let row = $state<HTMLElement>();
  let following = 0;
  function follow() {
    cancelAnimationFrame(following);
    if (!row) return;
    const until = performance.now() + 700;
    const step = () => {
      if (!row) return;
      const by = row.scrollWidth - row.clientWidth - row.scrollLeft;
      if (by > 0) row.scrollLeft += prefersReducedMotion.current ? by : Math.max(1, by * 0.25);
      if (performance.now() < until) following = requestAnimationFrame(step);
    };
    following = requestAnimationFrame(step);
  }
  let long = 0;
  $effect(() => {
    const more = n > long;
    long = n;
    if (more && onclear) void tick().then(follow);
    return () => cancelAnimationFrame(following);
  });

  // The one in view is in sight, and near the middle where there is room.
  let first = true;
  $effect(() => {
    if (!inView || !row || at === null) return;
    const el = row.querySelector<HTMLElement>(`[data-key="${at}"]`);
    if (!el) return;
    let left = el.offsetLeft + el.offsetWidth / 2 - row.clientWidth / 2;
    // Those before it that are just going still have their width.
    for (const gone of row.querySelectorAll<HTMLElement>('.th[inert]')) if (gone.offsetLeft < el.offsetLeft) left -= gone.offsetWidth + 8;
    row.scrollTo({ left, behavior: first || prefersReducedMotion.current ? 'auto' : 'smooth' });
    first = false;
  });
</script>

<div class="deck bar">
  <div class={['well', { keyless: !end }]}>
    <div class={['row', { some: many.size > 0 }]} bind:this={row}>
      {#if before}<span class="more">{before.toLocaleString()} before</span>{/if}
      {#each list as t (key(t))}
        {const k = $derived(key(t))}
        {const it = $derived(about(t))}
        {const on = $derived(many.size ? many.has(k) : k === at)}
        <div class={['th', { on, now: inView && many.size > 0 && k === at, faint: faint?.(t) }]} data-key={k} in:arrive out:leave animate:flip={{ duration: still() ? 0 : 200, easing: quartOut }}>
          <button
            class="face"
            aria-pressed={many.size || onclear ? on : undefined}
            aria-current={inView && k === at ? 'true' : undefined}
            aria-label={it.label ?? it.name}
            title={it.title ?? it.name}
            onclick={(e) => tap(k, e)}
            oncontextmenu={(e) => e.preventDefault()}
            {@attach grab ? grab(k) : hold(() => onmark(k, false))}
          >
            {#if it.url === null}<span class="gone">Missing</span>{:else if shut.has(it.url)}<span class="gone">{it.name}</span>{:else}<img src={it.url} alt="" draggable="false" loading={inView ? 'lazy' : undefined} onerror={() => it.url && shut.add(it.url)} />{/if}
          </button>
          {@render over?.(t)}
          {#if on}<button class="bin" title={it.off} aria-label={it.off} onclick={() => onremove(new Set([k]))}><Trash2 size={13} strokeWidth={2} /></button>{/if}
        </div>
      {/each}
      {#if after}<span class="more">{after.toLocaleString()} more</span>{/if}
      {#if many.size > 1}<BinKey n={many.size} onremove={() => onremove(many)} />{:else if onclear && bin && n >= ENOUGH}<BinKey onremove={onclear} />{/if}
      {#if !n}{@render empty?.()}{/if}
    </div>
    {@render end?.()}
  </div>
</div>

<style>
  .bar {
    flex: none;
    padding: 8px 12px;
  }

  .well {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px 0 5px;
    border-radius: 12px;
    /* One opaque color: what is pinned in it hides what goes by under it. */
    --under: color-mix(in srgb, #000 calc(var(--well-floor, 0.3) * 100%), var(--deck));
    background: var(--under);
    position: relative;
    isolation: isolate;
  }

  .keyless {
    padding-right: 5px;
  }

  :global([data-theme='light']) .well {
    --under: #b9b6ab;
  }

  /* Its shade and light lie over what is in it, so nothing pinned there cuts
     into them. */
  .well::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 2;
    border-radius: inherit;
    box-shadow: var(--well);
    pointer-events: none;
  }

  .row {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 68px;
    margin: 2px 0; /* clear of the well's own shade and light */
    padding: 6px;
    overflow-x: auto;
    scrollbar-width: none;
    touch-action: pan-x;
  }

  .bar :global(.go) {
    flex: none;
    width: 46px;
    height: 42px;
    padding: 0;
    /* Its face and its side together in the middle. */
    margin: 0 var(--key-dx) var(--key-dy) 0;
  }

  .bar :global(.go:disabled) {
    opacity: 0.45;
  }

  .th {
    position: relative;
    flex: none;
    height: 56px;
    padding: 0;
    border: 0;
    border-radius: 3px;
    background: none;
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.45);
    user-select: none;
    -webkit-user-select: none;
  }

  /* The photo itself: the trash can beside it is a button of its own. */
  .th > .face {
    display: block;
    height: 100%;
    padding: 0;
    border: 0;
    border-radius: inherit;
    background: none;
  }

  .bin {
    position: absolute;
    z-index: 1;
    top: -5px;
    left: -5px;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    min-width: 0;
    min-height: 0;
    padding: 0;
    border-radius: 50%;
    background: var(--card);
    color: var(--label-red);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.45);
  }

  /* A bigger target than it looks. */
  .bin::before {
    content: '';
    position: absolute;
    inset: -7px;
  }

  .th img {
    display: block;
    height: 100%;
    width: auto;
    aspect-ratio: auto 3 / 2; /* until it is here, the shape of most */
    min-width: 34px;
    max-width: 100px;
    object-fit: cover;
    border-radius: inherit;
    -webkit-touch-callout: none;
  }

  .th {
    transition: opacity 0.15s;
  }

  .on {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .some .th:not(.on) {
    opacity: 0.42;
  }

  .faint > .face {
    opacity: 0.45;
  }

  /* Which of the marked ones is in view. */
  .now::after {
    content: '';
    position: absolute;
    left: 22%;
    right: 22%;
    bottom: -6px;
    height: 3px;
    border-radius: 2px;
    background: var(--accent);
  }

  .more {
    flex: none;
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.86rem;
    white-space: nowrap;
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
    overflow: hidden;
    line-height: 1.15;
    text-align: center;
    word-break: break-all;
  }
</style>
