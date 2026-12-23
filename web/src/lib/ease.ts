// The editor's settle (`--ease`, an iOS sheet's) for motion run from script:
// it gathers way for an instant, then glides to a stop.

/** CSS's cubic-bezier(x1, y1, x2, y2) as a function of time, 0 to 1. */
export function bezier(x1: number, y1: number, x2: number, y2: number): (x: number) => number {
  const at = (a: number, b: number, s: number) => 3 * a * s * (1 - s) ** 2 + 3 * b * s ** 2 * (1 - s) + s ** 3;
  return (x) => {
    if (x <= 0 || x >= 1) return x <= 0 ? 0 : 1;
    // x only ever grows along the curve, so halving finds the spot.
    let lo = 0;
    let hi = 1;
    for (let i = 0; i < 24; i++) {
      const mid = (lo + hi) / 2;
      if (at(x1, x2, mid) < x) lo = mid;
      else hi = mid;
    }
    return at(y1, y2, (lo + hi) / 2);
  };
}

export const settle = bezier(0.32, 0.72, 0, 1);
