// A picture taken out of the strip and put down on the page. A finger scrolls the
// strip, so it holds a picture a moment first, as it does a row of a list; a mouse
// has only to move.
import type { Attachment } from 'svelte/attachments';

/** Longer than a scroll's first touch, shorter than it feels. */
const LIFT_MS = 300;
/** Moving this much before that is a scroll. */
const SLOP = 10;
/** A mouse moves this far before a press is a drag, not a click. */
const CLICK = 6;

export interface Carry {
  /** It comes into the hand, taken at this point of the window. */
  onlift: (node: HTMLElement, x: number, y: number) => void;
  /** The hand is here now. */
  onmove: (x: number, y: number) => void;
  /** Let go here; null when it was never moved, or the system took the touch. */
  onend: (at: [number, number] | null) => void;
  /** A finger held it and let go without moving. */
  onheld: () => void;
}

export function carry(host: Carry): Attachment<HTMLElement> {
  return (node) => {
    let at: { id: number; x: number; y: number; touch: boolean } | null = null;
    let timer = 0;
    let lifted = false;
    let moved = false;

    function lift() {
      if (!at) return;
      lifted = true;
      node.setPointerCapture(at.id);
      host.onlift(node, at.x, at.y);
    }
    function stop(to: [number, number] | null) {
      clearTimeout(timer);
      at = null;
      if (!lifted) return;
      lifted = false;
      host.onend(moved ? to : null);
      if (to && !moved) host.onheld();
      // The click that follows is not a tap. There may be none.
      window.addEventListener('click', eat, { capture: true, once: true });
      setTimeout(() => window.removeEventListener('click', eat, true), 60);
    }
    const eat = (e: Event) => {
      e.preventDefault();
      e.stopPropagation();
    };
    const down = (e: PointerEvent) => {
      if (e.button !== 0 || !e.isPrimary) return;
      stop(null);
      moved = false;
      at = { id: e.pointerId, x: e.clientX, y: e.clientY, touch: e.pointerType !== 'mouse' };
      if (at.touch) timer = window.setTimeout(lift, LIFT_MS);
    };
    const move = (e: PointerEvent) => {
      if (!at || e.pointerId !== at.id) return;
      const far = Math.hypot(e.clientX - at.x, e.clientY - at.y);
      if (!lifted) {
        if (at.touch) return void (far > SLOP && stop(null));
        if (far < CLICK) return;
        lift();
      }
      moved ||= far > CLICK;
      host.onmove(e.clientX, e.clientY);
    };
    const up = (e: PointerEvent) => at?.id === e.pointerId && stop([e.clientX, e.clientY]);
    const lost = (e: PointerEvent) => at?.id === e.pointerId && stop(null);
    // Once it is in the hand the strip no longer scrolls. This can be said only by
    // a listener that was here when the touch began.
    const still = (e: TouchEvent) => lifted && e.cancelable && e.preventDefault();
    const menu = (e: Event) => at?.touch && e.preventDefault();

    node.addEventListener('pointerdown', down);
    // A quick mouse is off the picture before it is lifted.
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', lost);
    node.addEventListener('touchmove', still, { passive: false });
    node.addEventListener('contextmenu', menu);
    return () => {
      stop(null);
      node.removeEventListener('pointerdown', down);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', lost);
      node.removeEventListener('touchmove', still);
      node.removeEventListener('contextmenu', menu);
    };
  };
}
