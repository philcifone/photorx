<!-- The strip (SPEC 16): what is selected, from any folder, along the foot of
     the grid. A tap on a photo takes it off, the trash can, there
     from the fourth on, takes them all; the arrow goes to them one by one, where they are culled,
     exported and given keywords; picked for a layout, a check adds them to it. Edit
     and Layout are the green tab's. -->
<script lang="ts">
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import { onDestroy, tick, untrack } from 'svelte';
  import { flip } from 'svelte/animate';
  import { quartOut } from 'svelte/easing';
  import { prefersReducedMotion, Spring } from 'svelte/motion';
  import { TAB } from '../editor/lib/edgetab';
  import { thumbOf } from '../layouts/api';
  import { layouts } from '../layouts/layouts.svelte';
  import PhotoWell from '../layouts/PhotoWell.svelte';
  import { thumbUrl } from '../lib/api';
  import { strip } from '../lib/strip.svelte';
  import { tuck } from '../lib/tuck';
  import { keyOf } from '../lib/strip';
  import BinKey from './BinKey.svelte';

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

  /** From so many on, the trash can: fewer are as soon taken off one by one. */
  const ENOUGH = 4;

  /** The most drawn: a whole library may be on it. */
  const MOST = 120;
  const drawn = $derived(strip.list.slice(-MOST));
  const n = $derived(strip.list.length);

  // RX-UI: photos come and go as scanRx's do on its strip (DocumentStage). More
  // than a few at once are simply there, or gone.
  const FEW = 12;
  const ARRIVE_MS = 420;
  const APART_MS = 90;
  let had = 0;
  const still = () => prefersReducedMotion.current || Math.abs(strip.list.length - had) > FEW;
  /** Before its picture is here it is as wide as most. */
  const widthOf = (node: HTMLElement) => (node.querySelector('img')?.complete ? node.offsetWidth : 84);
  // Several at once come one after another.
  let arriving = 0;
  function arrivalDelay() {
    if (!arriving) setTimeout(() => (arriving = 0));
    return arriving++ * APART_MS;
  }
  function arrive(node: HTMLElement) {
    const w = widthOf(node);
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

  // The trash can waits for the photo that brings it to have settled, or the two
  // push each other as they come. The row then follows it into sight.
  let bin = $state(untrack(() => n >= ENOUGH));
  let drew = untrack(() => n);
  $effect(() => {
    const added = n - drew;
    drew = n;
    if (n < ENOUGH) bin = false;
    else if (!untrack(() => bin)) {
      const soon = prefersReducedMotion.current || added > FEW;
      const show = () => {
        bin = true;
        void tick().then(follow);
      };
      const timer = setTimeout(show, soon ? 0 : ARRIVE_MS + Math.max(0, added - 1) * APART_MS + 40);
      return () => clearTimeout(timer);
    }
  });

  // The last one put on it comes into sight, followed while the row grows.
  let foot = $state<HTMLElement>();
  let following = 0;
  function follow() {
    cancelAnimationFrame(following);
    const row = foot?.parentElement;
    if (!row) return;
    const until = performance.now() + 700;
    const step = () => {
      const by = row.scrollWidth - row.clientWidth - row.scrollLeft;
      if (by > 0) row.scrollLeft += prefersReducedMotion.current ? by : Math.max(1, by * 0.25);
      if (performance.now() < until) following = requestAnimationFrame(step);
    };
    following = requestAnimationFrame(step);
  }
  $effect(() => {
    const more = n > had;
    had = n;
    if (more) void tick().then(follow);
    return () => cancelAnimationFrame(following);
  });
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
  <PhotoWell>
    {#if n > MOST}<span class="hint">{(n - MOST).toLocaleString()} more</span>{/if}
    {#each drawn as e (keyOf(e))}
      {const name = $derived(e.kind === 'photo' ? e.one.name : e.layout.name)}
      <button class="th" onclick={() => strip.take(e)} title="Take {name} off" aria-label="Take {name} off" in:arrive out:leave animate:flip={{ duration: 200, easing: quartOut }}>
        <img src={e.kind === 'photo' ? thumbUrl(e.one, 'g') : thumbOf(e.layout)} alt="" draggable="false" />
        <span class="x"><X size={11} strokeWidth={2.5} /></span>
      </button>
    {/each}
    <i bind:this={foot}></i>
    {#if bin && n >= ENOUGH}<BinKey onremove={() => strip.clear()} />{/if}
    {#if !n}<span class="hint">Tap photos to add to film strip</span>{/if}
    {#snippet end()}
      {#if layouts.adding}
        <button class="key call go" disabled={!n} onclick={onadd} title="Add them to {layouts.adding.name}" aria-label="Add them to {layouts.adding.name}"><Check size={22} strokeWidth={2.25} /></button>
      {:else}
        <button class="key call go" disabled={!strip.photos.length} onclick={onview} title="Go through them one by one" aria-label="Go through them one by one"><ArrowRight size={22} strokeWidth={2} /></button>
      {/if}
    {/snippet}
  </PhotoWell>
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
