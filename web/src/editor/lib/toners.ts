// Toning's keys: a toner only moves the step's own sliders, so nothing is
// hidden behind one. Sepia's colors are from published measurements of sepia
// prints (US patent 6,479,225, CIE Lab); the others are by eye.
//
// The keys show the photo itself, small, in each toner: `toned` holds the
// same sums as rx-develop's toning.rs, for a gray. Change both (their tests
// share the values).

/** A toner's four sliders: hues in degrees, strengths 0 to 100. */
export interface Toner {
  id: string;
  name: string;
  /** Shadows' hue and strength, then the highlights'. */
  set: [number, number, number, number];
}

export const TONERS: Toner[] = [
  { id: 'none', name: 'None', set: [30, 0, 70, 0] },
  { id: 'selenium', name: 'Selenium', set: [345, 19, 20, 6] },
  { id: 'sepia', name: 'Sepia', set: [46, 54, 62, 35] },
  { id: 'platinum', name: 'Platinum', set: [62, 20, 80, 15] },
  { id: 'cyanotype', name: 'Cyanotype', set: [254, 74, 236, 32] },
];

/** The step's settings a toner moves, in `set`'s order. */
export const TONED = ['shadow_hue', 'shadow_strength', 'highlight_hue', 'highlight_strength'] as const;

/** The toner the sliders stand at, or null when they were moved from it. */
export function tonerOf(set: number[]): string | null {
  if (set[1] === 0 && set[3] === 0) return 'none';
  return TONERS.find((t) => t.set.every((v, i) => v === set[i]))?.id ?? null;
}

const PAPERS: Record<string, [number, number, number]> = {
  white: [1, 1, 1],
  warm: [1, 0.9591, 0.8969],
  cream: [1, 0.9146, 0.7827],
};

const smooth = (t: number) => {
  const x = Math.min(1, Math.max(0, t));
  return x * x * (3 - 2 * x);
};

/** What a gray (0 to 255) becomes, as red, green and blue. */
export function toned(gray: number, set: number[], balance = 0, paper = 'white'): [number, number, number] {
  const v = gray / 255;
  const y = v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  const o = y > 0.008856452 ? 1.16 * Math.cbrt(y) - 0.16 : 9.032963 * y;
  const high = smooth(o + balance * 0.004);
  const fade = smooth(o / 0.16) * (1 - smooth((o - 0.86) / 0.14));
  const color = (hue: number, strength: number) => {
    const h = (hue * Math.PI) / 180;
    return [strength * 0.001 * Math.cos(h), strength * 0.001 * Math.sin(h)];
  };
  const [s, l] = [color(set[0], set[1]), color(set[2], set[3])];
  const [a, b] = [0, 1].map((i) => fade * (s[i] + (l[i] - s[i]) * high));
  // OKLab back to linear light: a gray's lightness is the cube root of its light.
  const L = Math.cbrt(y);
  const p = (L + 0.39633778 * a + 0.21580376 * b) ** 3;
  const q = (L - 0.105561346 * a - 0.06385417 * b) ** 3;
  const r = (L - 0.08948418 * a - 1.2914855 * b) ** 3;
  const lin = [
    4.0767417 * p - 3.3077116 * q + 0.23096994 * r,
    -1.268438 * p + 2.6097574 * q - 0.34131938 * r,
    -0.0041960863 * p - 0.7034186 * q + 1.7076147 * r,
  ];
  const tint = PAPERS[paper] ?? PAPERS.white;
  return lin.map((c, i) => {
    const x = Math.min(1, Math.max(0, c)) * tint[i];
    return Math.round(255 * (x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055));
  }) as [number, number, number];
}
