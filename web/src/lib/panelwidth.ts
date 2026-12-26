// RX-UI: a side panel's width by hand, from glitchRx's (its D-103), here for
// two panels, with Splitter.svelte as the divider.
// Kept per device in localStorage, as the theme is: a convenience, so a
// blocked or empty store just means the default.

/** A panel whose width can be dragged, in px. */
export interface Panel {
  key: string;
  start: number;
  min: number;
  /** Never wider than this, nor than leaves the photos `MIN_STAGE`. */
  max: number;
}
export const MIN_STAGE = 360;

/** The editor's steps. */
export const STEPS: Panel = { key: 'photorx.panelWidth', start: 380, min: 320, max: 760 };
/** The folder list. */
export const FOLDERS: Panel = { key: 'photorx.foldersWidth', start: 280, min: 200, max: 640 };

/** A width kept inside the limits for a window `viewport` px wide. */
export function clampWidth({ min, max }: Panel, w: number, viewport: number): number {
  const most = Math.max(min, Math.min(max, viewport - MIN_STAGE));
  return Math.round(Math.min(most, Math.max(min, w)));
}

export function savedWidth({ key, start }: Panel): number {
  try {
    const n = Number(localStorage.getItem(key));
    return Number.isFinite(n) && n > 0 ? n : start;
  } catch {
    return start;
  }
}

export function saveWidth({ key, start }: Panel, w: number): void {
  try {
    if (w === start) localStorage.removeItem(key);
    else localStorage.setItem(key, String(w));
  } catch {
    // Private window or blocked storage: the width lasts this visit.
  }
}
