// Layouts unfolded in the grid: cells of their own after the photo they use.
//
// The grid's cells are its photos, by index, for culling, sweeping and the
// keyboard. These lie between them and are none of that, so the grid alone
// knows of them, and goes from a place in the rows to a photo's index here.

/** `n` more cells after photo `after`. In the photos' order. */
export interface Extra {
  after: number;
  n: number;
}

/** Where photo `i` is in the rows. */
export function placeOf(i: number, extras: readonly Extra[]): number {
  let at = i;
  for (const e of extras) if (e.after < i) at += e.n;
  return at;
}

/** What is at a place: photo `i`, or the `k`th cell after it. */
export function cellAt(place: number, extras: readonly Extra[]): { i: number; k: number | null; of: number } {
  let before = 0;
  for (let x = 0; x < extras.length; x++) {
    const e = extras[x];
    if (place <= e.after + before) break;
    if (place <= e.after + before + e.n) return { i: e.after, k: place - e.after - before - 1, of: x };
    before += e.n;
  }
  return { i: place - before, k: null, of: -1 };
}
