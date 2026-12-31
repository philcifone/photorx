<!-- A photo of the strip in the hand, on its way to the page. It comes up from its own
     place, stays where it was taken hold of, and over the page grows to the size it
     will have there, so letting go changes nothing. Let go beside it, it goes back. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { prefersReducedMotion, Spring } from 'svelte/motion';
  import type { Pt } from 'rx-ui/shapes';

  let { url, from, start, at, land, back, onback }: {
    url: string;
    /** Its place in the strip, and where in the window it was taken. */
    from: DOMRect;
    start: Pt;
    /** The finger. */
    at: Pt;
    /** Over the page: its size there. */
    land: { w: number; h: number } | null;
    /** Let go, and not on the page. */
    back: boolean;
    onback: () => void;
  } = $props();

  /** In the hand it is a little nearer. */
  const LIFTED = 1.06;
  const BACK_MS = 320;
  const home = untrack(() => ({ w: from.width, h: from.height, dx: from.x + from.width / 2 - start[0], dy: from.y + from.height / 2 - start[1] }));
  /** Its size, and its middle from the finger. */
  const now = new Spring(home, { stiffness: 0.16, damping: 0.8 });
  $effect(() => {
    const to = back
      ? { ...home, dx: home.dx + start[0] - at[0], dy: home.dy + start[1] - at[1] }
      : land
        ? { ...land, dx: 0, dy: 0 }
        : { ...home, w: home.w * LIFTED, h: home.h * LIFTED };
    if (back) [now.stiffness, now.damping] = [0.26, 0.95]; // straight home
    void now.set(to, { instant: prefersReducedMotion.current });
  });
  $effect(() => {
    if (!back) return;
    const timer = setTimeout(onback, prefersReducedMotion.current ? 0 : BACK_MS);
    return () => clearTimeout(timer);
  });
</script>

<img
  class={{ back }}
  src={url}
  alt=""
  style:width="{now.current.w}px"
  style:height="{now.current.h}px"
  style:transform="translate({at[0] + now.current.dx - now.current.w / 2}px, {at[1] + now.current.dy - now.current.h / 2}px)"
/>

<style>
  img {
    position: fixed;
    z-index: 60;
    top: 0;
    left: 0;
    max-width: none;
    object-fit: cover;
    border-radius: 3px;
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.45);
    transition: box-shadow 0.2s;
    pointer-events: none;
  }

  .back {
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.45);
  }

  @starting-style {
    img {
      box-shadow: 0 2px 5px rgb(0 0 0 / 0.45);
    }
  }
</style>
