<!-- The strip (SPEC 16): what is selected, from any folder, along the foot of
     the grid. A tap puts the outline on a photo, or takes it away again. The arrow
     goes to them one by one, where they are culled, exported and given keywords;
     picked for a layout, a check adds them to it. Edit and Layout are the green
     tab's. -->
<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import { onDestroy } from 'svelte';
  import { prefersReducedMotion, Spring } from 'svelte/motion';
  import { TAB } from '../editor/lib/edgetab';
  import { thumbOf } from '../layouts/api';
  import { layouts } from '../layouts/layouts.svelte';
  import { thumbUrl } from '../lib/api';
  import { strip } from '../lib/strip.svelte';
  import { tuck } from '../lib/tuck';
  import { keyOf, marked, takenOff } from '../lib/strip';
  import FilmStrip from './FilmStrip.svelte';

  let { onview, onadd, onleave }: { onview: () => void; /** They are for a layout: put them on it. */ onadd: () => void; /** Put it away. */ onleave: () => void } = $props();

  // The X tab gives under the finger as the add tab does (EdgeTab): by as much
  // of its height, on the same spring.
  const TAB_H = 32;
  const tall = new Spring<number>(TAB_H, { stiffness: 0.3, damping: 0.7 });
  const press = (on: boolean) => tall.set(on ? (TAB_H * TAB.pressed) / TAB.width : TAB_H, { instant: prefersReducedMotion.current });
  const top = $derived(+(TAB_H - tall.current).toFixed(2));
  const outline = $derived(`M 0 32 C 12.6 32 10.4 ${top} 23 ${top} L 37 ${top} C 49.6 ${top} 47.4 32 60 32 Z`);

  /** The strip waits for it to spring back, or it would never be seen to. */
  const SPRING_MS = 130;
  let leaving: ReturnType<typeof setTimeout> | undefined;
  function away(e: MouseEvent) {
    if (leaving) return;
    if (e.detail === 0) press(true); // a key has no finger: the same press
    setTimeout(() => press(false), e.detail === 0 ? 90 : 0);
    leaving = setTimeout(onleave, prefersReducedMotion.current ? 0 : SPRING_MS + (e.detail === 0 ? 90 : 0));
  }
  onDestroy(() => clearTimeout(leaving));

  /** The most drawn: a whole library may be on it. */
  const MOST = 120;
  const drawn = $derived(strip.list.slice(-MOST));
  const n = $derived(strip.list.length);

  // The one in hand, and those marked: only what is still on it.
  const NONE: ReadonlySet<string> = new Set();
  let focus = $state<string | null>(null);
  let marks = $state.raw(NONE);
  const keys = $derived(strip.list.map(keyOf));
  const at = $derived(focus === null ? -1 : keys.indexOf(focus));
  const many = $derived(marks.size ? new Set(keys.filter((k) => marks.has(k))) : NONE);
  $effect(() => {
    if (at < 0) focus = null;
    if (many.size < marks.size) marks = many;
  });

  function mark(key: string, run: boolean) {
    const next = marked(keys, { at, many }, keys.indexOf(key), run);
    focus = keys[next.at] ?? null;
    marks = next.many;
  }
  function takeOff(gone: ReadonlySet<string>) {
    // After one the next is in hand, as under a photo; after several none is.
    const next = gone.size > 1 ? null : takenOff(strip.list, { at, many }, gone);
    strip.list = strip.list.filter((e) => !gone.has(keyOf(e)));
    focus = next && keyOf(next.list[next.at]);
    marks = next?.many ?? NONE;
  }
  /** The outline away (Escape): whether there was one. */
  export function letGo(): boolean {
    const had = at >= 0 || many.size > 0;
    focus = null;
    marks = NONE;
    return had;
  }
</script>

<div class="strip" out:tuck>
  {#if !n && !layouts.adding}
    <!-- The add tab's shape and shading (editor's EdgeTab) on its side, small:
         it comes out from behind the strip. -->
    <button class="tab away" onclick={away} onpointerdown={() => press(true)} onpointerup={() => press(false)} onpointercancel={() => press(false)} onpointerleave={() => press(false)} title="Stop selecting (Escape)" aria-label="Put the strip away">
      <svg viewBox="0 0 60 32" aria-hidden="true">
        <defs>
          <linearGradient id="away-dome" x1="0" x2="0" y1="0" y2="1">
            <stop offset="0" class="up-top" />
            <stop offset="0.5" class="no-light" />
            <stop offset="0.5" class="no-shade" />
            <stop offset="1" class="up-foot" />
          </linearGradient>
          <linearGradient id="away-lit" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="0" y2="26">
            <stop offset="0" class="lit-top" />
            <stop offset="1" class="no-light" />
          </linearGradient>
          <clipPath id="away-clip"><path d={outline} /></clipPath>
        </defs>
        <path class="face" d={outline} />
        <path fill="url(#away-dome)" d={outline} />
        <path fill="none" stroke="url(#away-lit)" stroke-width="2" clip-path="url(#away-clip)" d={outline} />
      </svg>
      <span class="glyph" style:translate="0 {top / 2}px"><X size={18} strokeWidth={2.5} /></span>
    </button>
  {/if}
  <FilmStrip
    list={drawn}
    key={keyOf}
    about={(e) => {
      const name = e.kind === 'photo' ? e.one.name : e.layout.name;
      return { name, url: e.kind === 'photo' ? thumbUrl(e.one, 'g') : thumbOf(e.layout), off: `Take ${name} off the strip` };
    }}
    at={focus}
    {many}
    before={n - drawn.length}
    ontap={(k) => (focus = focus === k ? null : k)}
    onmark={mark}
    onremove={takeOff}
    onclear={() => strip.clear()}
  >
    {#snippet empty()}<span class="hint">Tap photos to add to film strip</span>{/snippet}
    {#snippet end()}
      {#if layouts.adding}
        <button class="key call go" disabled={!n} onclick={onadd} title="Add them to {layouts.adding.name}" aria-label="Add them to {layouts.adding.name}"><Check size={22} strokeWidth={2.25} /></button>
      {:else}
        <button class="key call go" disabled={!strip.photos.length} onclick={onview} title="Go through them one by one" aria-label="Go through them one by one"><ArrowRight size={22} strokeWidth={2} /></button>
      {/if}
    {/snippet}
  </FilmStrip>
</div>

<style>
  .strip {
    position: relative;
    isolation: isolate;
    flex: none;
    color: var(--fg);
    box-shadow: 0 -4px 14px rgb(0 0 0 / 0.25);
  }

  .away {
    --light: var(--green-light);
    --shade: var(--green-shade);
    --curve: var(--scan-curve);
    --lit: var(--scan-lit);
    position: absolute;
    z-index: -1; /* behind the strip's own deck and its lit edge */
    left: 8px;
    bottom: calc(100% - 1.5px);
    display: grid;
    place-items: center;
    width: 60px;
    height: 32px;
    padding: 0;
    color: var(--accent-fg);
    touch-action: manipulation;
  }

  /* A bigger target than it looks. */
  .away::before {
    content: '';
    position: absolute;
    inset: -10px 0 0;
  }

  .away > svg:first-child {
    position: absolute;
    inset: 0;
  }

  .face {
    fill: var(--accent);
  }

  .glyph {
    position: relative;
    display: flex;
  }

  .hint {
    flex: none;
    padding: 0 6px;
    color: var(--key-ink);
    font-size: 0.86rem;
    white-space: nowrap;
    opacity: 0.5;
  }
</style>
