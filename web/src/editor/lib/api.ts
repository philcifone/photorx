// The editor's calls to the photoRx server (crates/photorx/src/api.rs, the
// edit mode section). The shapes are glitchRx's (types.ts, copied), so the
// editor components copied from glitchRx work unchanged; the routes are
// photoRx's, with a photo id where glitchRx has an open document.

import type { EffectInfo, RecipeDto, RecipeState } from './types';

/** Counts per level (256 each) of the picture as it reaches a step. */
export interface Histogram {
  red: number[];
  green: number[];
  blue: number[];
  luma: number[];
}

/** A photo's saved edit: the steps that render (a glitchRx recipe) and
 *  the editor's own list as it left it (steps switched off included). */
export interface SavedEdit {
  recipe: RecipeDto | null;
  state: Partial<RecipeState> | null;
  updated_at: number | null;
}

async function check(res: Response): Promise<Response> {
  if (!res.ok) throw new Error((await res.text()) || `${res.status} ${res.statusText}`);
  return res;
}

function post(url: string, body: unknown, method = 'POST'): Promise<Response> {
  return fetch(url, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  }).then(check);
}

/** The tools, as glitchRx lists its effects. */
export const getEffects = (): Promise<EffectInfo[]> =>
  fetch('/api/effects')
    .then(check)
    .then((r) => r.json());

export const getEdit = (id: number): Promise<SavedEdit> =>
  fetch(`/api/photos/${id}/edit`)
    .then(check)
    .then((r) => r.json());

/** Save a photo's edit. An empty recipe with no list takes the photo back
 *  to its original. */
export const saveEdit = (id: number, recipe: RecipeDto, state: RecipeState | null): Promise<SavedEdit> =>
  post(`/api/photos/${id}/edit`, { recipe, state }, 'PUT').then((r) => r.json());

/** A rendered preview and how long the server took. */
export interface Rendered {
  blob: Blob;
  width: number;
  height: number;
  ms: number;
}

/** The live preview: the recipe (not saved) on the photo's preview
 *  picture, or with `original`, the photo as it is. */
export async function preview(id: number, recipe: RecipeDto, original = false, signal?: AbortSignal): Promise<Rendered> {
  const res = await fetch(`/api/photos/${id}/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ recipe, original }),
    signal,
  }).then(check);
  return {
    blob: await res.blob(),
    width: Number(res.headers.get('x-width')),
    height: Number(res.headers.get('x-height')),
    ms: Number(res.headers.get('x-render-ms')),
  };
}

/** Histograms of the picture as it reaches step `step` (from 0). */
export const histogram = (id: number, recipe: RecipeDto, step: number): Promise<Histogram> =>
  post(`/api/photos/${id}/histogram`, { recipe, step }).then((r) => r.json());
