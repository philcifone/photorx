// A strip of photos put away: it slides down behind its own foot and fades, and
// what is over it takes its room as it goes. What stands on its top edge (the X
// tab) goes with it, so only its foot cuts it off.
import { sineInOut } from 'svelte/easing';
import { prefersReducedMotion } from 'svelte/motion';

export function tuck(node: HTMLElement) {
  const h = node.offsetHeight;
  return {
    duration: prefersReducedMotion.current ? 0 : 260,
    easing: sineInOut,
    css: (t: number) => `height: ${t * h}px; min-height: 0; opacity: ${t}; clip-path: inset(-60px 0 0)`,
  };
}
