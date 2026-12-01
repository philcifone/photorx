// The folder tree arrives a level at a time (GET /api/folders/{id}), with
// each folder's totals worked out by the server (crates/photorx/src/folders.rs).
// Only folders with photos somewhere below them are sent.

import type { Folder } from './api';

/** A folder's own name: the last part of its path. */
export function nameOf(path: string): string {
  return path.slice(path.lastIndexOf('/') + 1);
}

/** Folders by name, as people read numbers: part9 before part10. */
export function byName(folders: Folder[]): Folder[] {
  return [...folders].sort((a, b) =>
    nameOf(a.path).localeCompare(nameOf(b.path), undefined, { numeric: true }),
  );
}
