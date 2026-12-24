// A file name too long for its line gives way in its middle: the start and
// the ending are drawn as two pieces, and only the start is cut short (CSS).
// The ending holds the frame's number and the format, which tell files apart.

/** How much of the end is always shown: "DSCF2043-2.JPG". */
const TAIL = 14;

export function splitName(name: string): [head: string, tail: string] {
  const chars = [...name]; // whole characters, never half of a pair
  const cut = Math.max(0, chars.length - TAIL);
  return [chars.slice(0, cut).join(''), chars.slice(cut).join('')];
}

/**
 * A name cut in its middle to fit `room`, as the Finder does: as much of
 * its start and its end as there is room for, a little more of the start.
 * `width` measures text.
 */
export function cutMiddle(name: string, room: number, width: (text: string) => number): string {
  if (width(name) <= room) return name;
  const chars = [...name];
  const cut = (n: number) => {
    const head = Math.ceil(n * 0.58);
    return `${chars.slice(0, head).join('').trimEnd()}\u2026${chars.slice(chars.length - (n - head)).join('').trimStart()}`;
  };
  let [lo, hi] = [2, chars.length - 1]; // letters kept: `lo` fits, or is the least shown
  while (lo < hi) {
    const n = Math.ceil((lo + hi) / 2);
    if (width(cut(n)) <= room) lo = n;
    else hi = n - 1;
  }
  return cut(lo);
}
