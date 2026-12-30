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
}
/** A photo of a layout: the library's, with the layout's own copy of its edit. */
export interface Slot {
  slot: string;
  photo_id: number;
  name: string;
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
  const res = await fetch(`/api/layouts${path}`, {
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
export const create = (page: Page, photos: number[]) => ask<Layout>('', 'POST', { page, photos });
export const read = (id: number) => ask<Layout>(`/${id}`);
export const save = (id: number, name: string, page: Page, base: number) => ask<{ updated_at: number }>(`/${id}`, 'PUT', { name, page, base }, true);
export const remove = (id: number) => ask<void>(`/${id}`, 'DELETE');
export const addPhoto = (id: number, photo: number) => ask<Slot>(`/${id}/photos`, 'POST', { photo });
export const update = (id: number, slot: string) => ask<Slot>(`/${id}/photos/${slot}/update`, 'POST');
export const exportAs = (id: number, as: Format, then: number[], beside: boolean) => ask<{ files: string[] }>(`/${id}/export`, 'POST', { as, then, beside });

export const pictureUrl = (id: number, s: Slot, long: number) => `/api/layouts/${id}/photos/${s.slot}/picture?long=${long}&e=${s.stamp}`;
export const thumbOf = (l: Listed) => `/api/layouts/${l.id}/thumb?e=${l.stamp}`;
export const editOf = (id: number, slot: string) => `/api/layouts/${id}/photos/${slot}/edit`;
