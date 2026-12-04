// Zoom in the photo view (D-46): the math, kept apart from the component so
// it can be tested.
//
// The photo sits in a box (the stage between the header and the cull bar).
// Unzoomed, it is fitted: as large as fits, centered. A view is a scale
// relative to that fit (1 = fitted) and the photo's top-left corner in the
// box's coordinates, in CSS pixels. The photo is drawn at its scaled size
// (its width and height set, not a CSS transform), so the browser draws it
// from the full-size picture and it stays sharp.

export interface Size {
  w: number;
  h: number;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface View {
  /** 1 is fitted; 2 is twice the fitted size. */
  scale: number;
  /** The photo's top-left corner, relative to the box. */
  x: number;
  y: number;
}

/** Below this the photo counts as fitted (pinches end a little off). */
export const SNAP = 1.05;

/** The photo fitted into the box: as large as fits, centered. */
export function fit(box: Size, photo: Size): Rect {
  if (photo.w <= 0 || photo.h <= 0) return { x: 0, y: 0, w: box.w, h: box.h };
  const k = Math.min(box.w / photo.w, box.h / photo.h);
  const w = photo.w * k;
  const h = photo.h * k;
  return { x: (box.w - w) / 2, y: (box.h - h) / 2, w, h };
}

/** The fitted view. */
export function fitted(box: Size, photo: Size): View {
  const r = fit(box, photo);
  return { scale: 1, x: r.x, y: r.y };
}

/** Where the photo is drawn for a view. */
export function rect(view: View, box: Size, photo: Size): Rect {
  const r = fit(box, photo);
  return { x: view.x, y: view.y, w: r.w * view.scale, h: r.h * view.scale };
}

/** The scale at which one pixel of a picture `full` pixels wide covers one
 *  pixel of the screen: "100%". Screen pixels, not CSS pixels, so on a
 *  phone's 3x screen 100% really shows every pixel of the photo. */
export function actualScale(box: Size, photo: Size, full: Size, dpr: number): number {
  const r = fit(box, photo);
  return r.w > 0 ? full.w / (r.w * dpr) : 1;
}

/** Keep the photo covering the box where it is larger than the box, and
 *  centered where it is smaller, so it can never be dragged away. */
export function clamp(view: View, box: Size, photo: Size): View {
  const r = rect(view, box, photo);
  const axis = (pos: number, size: number, room: number) =>
    size <= room ? (room - size) / 2 : Math.min(0, Math.max(room - size, pos));
  return { scale: view.scale, x: axis(r.x, r.w, box.w), y: axis(r.y, r.h, box.h) };
}

/** Zoom to `scale`, keeping the point `at` (in box coordinates) over the
 *  same spot of the photo: the spot under the cursor or between the
 *  fingers stays put. */
export function zoomAt(view: View, scale: number, at: { x: number; y: number }, box: Size, photo: Size): View {
  const k = scale / view.scale;
  const next = { scale, x: at.x - (at.x - view.x) * k, y: at.y - (at.y - view.y) * k };
  return scale <= 1 ? fitted(box, photo) : clamp(next, box, photo);
}

/** Move the photo by a drag of (dx, dy). */
export function pan(view: View, dx: number, dy: number, box: Size, photo: Size): View {
  return clamp({ scale: view.scale, x: view.x + dx, y: view.y + dy }, box, photo);
}
