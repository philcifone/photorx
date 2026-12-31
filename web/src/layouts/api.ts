// The layouts' part of the server's API (crates/photorx/src/api/layouts.rs).

import type { Page } from './page';

export interface Listed {
  id: number;
  name: string;
  w: number;
  h: number;
  updated_at: number;
  /** What its small picture shows. */
  stamp: number;
  /** Pictures exported from it, by their id in the index. */
  exports: number[];
  /** The photos on its page, through layouts placed on it too. */
  photos: number[];
}
/** A photo of a layout: the library's, with the layout's own copy of its edit; or
 *  another layout, as a picture. */
export interface Slot {
  slot: string;
  photo_id: number | null;
  layout_id: number | null;
  name: string;
  /** The photo's; null for a layout. */
  kind: string | null;
  missing: boolean;
  stamp: number;
  /** Its edit in the library is another by now. */
  changed: boolean;
}
export interface Layout {
  id: number;
  name: string;
  page: Page;
  updated_at: number;
  photos: Slot[];
}
export type Format = 'pdf' | 'jpeg' | 'png' | 'tiff';

export class LayoutError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message);
  }
}

async function ask<T>(path: string, method = 'GET', body?: unknown, keepalive = false): Promise<T> {
  const text = body === undefined ? undefined : JSON.stringify(body);
  const res = await fetch(path.startsWith('/api/') ? path : `/api/layouts${path}`, {
    method,
    headers: text === undefined ? undefined : { 'Content-Type': 'application/json' },
    body: text,
    // A browser sends at most 64 KB for a page that is going away.
    keepalive: keepalive && (text?.length ?? 0) < 30_000,
  });
  if (!res.ok) throw new LayoutError(res.status, (await res.text()) || `${res.status} ${res.statusText}`);
  return res.status === 204 ? (undefined as T) : res.json();
}

export const list = () => ask<Listed[]>('');
export const create = (page: Page, photos: number[], layouts: number[] = [], name = '') => ask<Layout>('', 'POST', { name, page, photos, layouts });
export const read = (id: number) => ask<Layout>(`/${id}`);
export const save = (id: number, name: string, page: Page, base: number) => ask<{ updated_at: number }>(`/${id}`, 'PUT', { name, page, base }, true);
export const remove = (id: number) => ask<void>(`/${id}`, 'DELETE');
export const add = (id: number, what: { photo: number } | { layout: number }) => ask<Slot>(`/${id}/photos`, 'POST', what);
/** How large a photo's finished picture is, in its own pixels. */
export const sizeOf = (id: number, slot: string) => ask<{ w: number; h: number }>(`/${id}/photos/${slot}/size`);
/** The same for a photo as the library has it, on no layout yet. */
export const sizeOfPhoto = (photo: number) => ask<{ w: number; h: number }>(`/api/photos/${photo}/size`);
export const update = (id: number, slot: string) => ask<Slot>(`/${id}/photos/${slot}/update`, 'POST');
/** `size`: another one, as it is said in the files' names, and every page laid out for it. */
export const exportAs = (id: number, as: Format, pages: number[], beside: boolean, size?: { name: string; pages: Record<number, Page> }) =>
  ask<{ files: string[] }>(`/${id}/export`, 'POST', { as, pages, beside, size });

export const pictureUrl = (id: number, s: Slot, long: number) => `/api/layouts/${id}/photos/${s.slot}/picture?long=${long}&e=${s.stamp}`;
export const thumbOf = (l: Listed) => `/api/layouts/${l.id}/thumb?e=${l.stamp}`;
export const editOf = (id: number, slot: string) => `/api/layouts/${id}/photos/${slot}/edit`;
