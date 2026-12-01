// A thumbnail that arrives fades in, briefly, instead of popping in (Phil,
// 2026-12-01: "subtle"). One the browser already had (scrolling back,
// a folder seen before) shows at once: a fade there would only make the
// grid flicker as it scrolls.

/** How long a load must take to count as arriving rather than cached. */
const CACHED_MS = 60;
const FADE = 'opacity 180ms ease-out';

/** Svelte action for a grid thumbnail. */
export function fadeIn(img: HTMLImageElement) {
  if (img.complete && img.naturalWidth > 0) return; // already here
  const started = performance.now();
  img.style.opacity = '0';
  const show = () => {
    const arrived = performance.now() - started > CACHED_MS;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (arrived && !still) img.style.transition = FADE;
    img.style.opacity = '1';
  };
  img.addEventListener('load', show, { once: true });
  img.addEventListener('error', show, { once: true });
}
