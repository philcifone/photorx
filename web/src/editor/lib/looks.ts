// Looks: groups of ordinary steps to put on a photo in one tap (SPEC 15).
// photoRx's own are looks.json: a new one is one more entry there. The
// user's are saved by the server (crates/photorx/src/edit/looks.rs).
//
// A look goes into the steps as a group named after it, whose opacity is
// its strength. From then on the steps are the photo's own: a look changed
// or removed later never changes an edit.

import { isPreset } from './groups';
import own from './looks.json';
import type { JamGroup, RecipeState, StepDto, StepState } from './types';

/** One of the user's looks, as the server has it. */
export interface SavedLook {
  name: string;
  /** Its strength, 0 to 1. */
  opacity: number;
  steps: StepDto[];
  /** Why this version cannot use it. */
  error?: string;
}

/** A look in the row. */
export interface Look extends SavedLook {
  /** Kept on the group it makes, to know it by: `photorx:ID` or `mine:NAME`. */
  key: string;
  about: string;
  shelf: Shelf;
}

type Shelf = 'mine' | 'general' | 'everyday' | 'subject' | 'retro' | 'film' | 'bw';

/** The row's parts, in order. */
export const SHELVES: { id: Shelf; label: string }[] = [
  { id: 'mine', label: 'Mine' },
  { id: 'general', label: 'General' },
  { id: 'everyday', label: 'Everyday' },
  { id: 'subject', label: 'Subject' },
  { id: 'retro', label: 'Retro' },
  { id: 'film', label: 'Film' },
  { id: 'bw', label: 'B & W' },
];

/** photoRx's own. The seed is only for the pictures in the row; a look put
 *  on a photo gets fresh ones. */
export const OWN: Look[] = own.map((l) => ({
  key: `photorx:${l.id}`,
  name: l.name,
  about: l.about,
  shelf: l.group as Shelf,
  opacity: 1,
  steps: l.steps.map((s) => ({ effect: s.effect, seed: '7', params: { ...s.params } as unknown as Record<string, string> })),
}));

export const mineKey = (name: string) => `mine:${name}`;

export const asLook = (l: SavedLook): Look => ({ ...l, key: mineKey(l.name), about: l.error ?? 'A look of yours', shelf: 'mine' });

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Whether photoRx has a look of that name: the user's may not take it. */
export const isOwnName = (name: string) => OWN.some((l) => same(l.name, name));

/**
 * The group a look made, if the photo has one: marked when it was put on (and
 * no longer once renamed, which makes it the user's), or
 * named after one of photoRx's (a project opened again keeps only names).
 */
export function lookGroup(r: Pick<RecipeState, 'groups'>): JamGroup | undefined {
  const all = (r.groups ?? []).filter((g): g is JamGroup => !isPreset(g));
  return all.find((g) => g.look) ?? all.find((g) => isOwnName(g.name));
}

/** The look a photo's group came from, by its key. */
export const keyOf = (g: JamGroup | undefined): string | undefined =>
  g?.look ?? (g && OWN.find((l) => same(l.name, g.name))?.key);

/**
 * The recipe with `look` on it: in the place of the look there is, keeping
 * that one's mask, or after every other step.
 */
export function withLook(r: RecipeState, look: Look, steps: StepState[], id: string): RecipeState {
  const had = lookGroup(r);
  const group: JamGroup = {
    id,
    name: look.name,
    look: look.key,
    ...(look.opacity < 1 ? { opacity: look.opacity } : {}),
    ...(had?.mask ? { mask: had.mask } : {}),
  };
  const mine = steps.map((s) => ({ ...s, group: id }));
  const at = had ? r.steps.findIndex((s) => s.group === had.id) : -1;
  const rest = had ? r.steps.filter((s) => s.group !== had.id) : r.steps;
  const cut = at < 0 ? rest.length : at;
  return {
    ...r,
    steps: [...rest.slice(0, cut), ...mine, ...rest.slice(cut)],
    groups: [...(r.groups ?? []).filter((g) => g.id !== had?.id), group],
  };
}

/** Steps made for one photo, which a saved look leaves out (as looks.rs). */
const ONE_PHOTO = new Set(['retouch', 'collage', 'lens']);
/** Steps that put one photo right: saved, but worth a word. */
const CORRECTS: Record<string, string> = { whitebalance: 'white balance', exposure: 'exposure' };

/** A group's steps as a look holds them: those that run and can go on
 *  another photo. */
export function forLook(steps: StepState[]): StepDto[] {
  return steps
    .filter((s) => s.enabled && !ONE_PHOTO.has(s.effect))
    .map(({ effect, effect_version, seed, name, params }) => ({
      effect,
      ...(effect_version === undefined ? {} : { effect_version }),
      seed,
      ...(name ? { name } : {}),
      params,
    }));
}

/** What to say before saving these steps as a look, if anything. */
export function caution(steps: StepState[], group: Pick<JamGroup, 'mask'>): string {
  const out: string[] = [];
  const on = steps.filter((s) => s.enabled);
  const left = [
    ...(group.mask || on.some((s) => s.mask) ? ['masks'] : []),
    ...(on.some((s) => ONE_PHOTO.has(s.effect)) ? ['retouching, collage and lens steps'] : []),
  ];
  if (left.length) out.push(`Left out, as they were made for this photo: ${left.join(', ')}.`);
  const fixes = Object.keys(CORRECTS).filter((e) => on.some((s) => s.effect === e));
  if (fixes.length) out.push(`This look will also set ${fixes.map((e) => CORRECTS[e]).join(' and ')}, which you chose for this photo.`);
  return out.join(' ');
}
