// The folders whose list of subfolders, above their photos, is folded away.
// Per device, in localStorage, as the grid's size is: a convenience, so a
// blocked or empty store only means every list is open.

import { SvelteSet } from 'svelte/reactivity';

const KEY = 'photorx.folded';

function read(): number[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(v) ? v.filter((id) => Number.isInteger(id)) : [];
  } catch {
    return [];
  }
}

/** By folder id. */
export const folded = new SvelteSet<number>(read());

export function toggleFolded(id: number): void {
  if (!folded.delete(id)) folded.add(id);
  try {
    if (folded.size) localStorage.setItem(KEY, JSON.stringify([...folded]));
    else localStorage.removeItem(KEY);
  } catch {
    // Not kept, then.
  }
}
