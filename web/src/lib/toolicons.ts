// Edit mode's tool icons: glitchRx's for the same tools (its icons.ts), so
// the sister apps match. Lucide at the family's stroke, and glitchRx's own
// S-curve for curves.

import { ChartColumn, Eclipse, Palette, SlidersHorizontal, SunMoon } from '@lucide/svelte';
import type { Component } from 'svelte';
import CurvesIcon from '../components/CurvesIcon.svelte';

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type IconComponent = Component<any>;

const ICONS: Record<string, IconComponent> = {
  levels: ChartColumn as IconComponent,
  curves: CurvesIcon as IconComponent,
  hsl: Palette as IconComponent,
  balance: SunMoon as IconComponent,
  invert: Eclipse as IconComponent,
};

/** A tool's icon; sliders for any other (a glitchRx step). */
export const toolIcon = (id: string): IconComponent => ICONS[id] ?? (SlidersHorizontal as IconComponent);

/** The rail's groups (SPEC 15.6). Detail and Geometry join with photoRx's
 *  own tools. */
export const GROUPS: { name: string; tools: string[] }[] = [
  { name: 'Light', tools: ['levels', 'curves'] },
  { name: 'Color', tools: ['hsl', 'balance', 'invert'] },
];
