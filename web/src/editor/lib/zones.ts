// Print's eleven zones, 0 (black) to X (paper white): equal steps of
// lightness, V middle gray (rx-develop, print.rs).

import type { DotScale } from './dots';

const NUMERALS = ['0', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X'];

/** The most a zone moves, at the top or bottom of the curve. */
const MOST = 2;

/** A gray of lightness `l` (0 to 1) as the screen shows it. */
function grayOf(l: number): string {
  const y = l > 0.08 ? ((l + 0.16) / 1.16) ** 3 : l / 9.033;
  const v = Math.round(255 * (y <= 0.0031308 ? 12.92 * y : 1.055 * y ** (1 / 2.4) - 0.055));
  return `rgb(${v} ${v} ${v})`;
}

/** A height on the curve as zones: "+0.8", "−1.5", "No change". */
export function zonesMoved(y: number): string {
  const by = Math.max(-MOST, Math.min(MOST, ((y - 128) / 127) * MOST));
  if (y === 128) return 'No change';
  return `${by > 0 ? '+' : '−'}${Math.abs(by).toFixed(1)}`;
}

export const ZONES: DotScale = {
  at: NUMERALS.map((_, i) => Math.round(i * 25.5)),
  round: false,
  spread: 'zones',
  ramp: NUMERALS.map((_, i) => grayOf(i / 10)),
  marks: NUMERALS,
  label: 'Zones from black to white',
  hint: 'Up brightens a zone.',
  say: (i, y) => ({ what: `Zone ${NUMERALS[i]}`, much: zonesMoved(y), color: grayOf(i / 10) }),
  place: (c) => c.zone ?? null,
};
