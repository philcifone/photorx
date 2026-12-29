// What someone chooses in a folder before it becomes a library
// (AddLibrary.svelte): folders to leave out, folders to be libraries too.
// Paths are from the folder's top, with `/`.

export interface Choices {
  excluded: Set<string>;
  libraries: Set<string>;
}

/** Inside a folder that is left out: the folder settles it. */
export function covered(c: Choices, path: string): boolean {
  for (let i = path.lastIndexOf('/'); i > 0; i = path.lastIndexOf('/', i - 1))
    if (c.excluded.has(path.slice(0, i))) return true;
  return false;
}

/** Leave a folder out, or take it in again. Libraries in it go. */
export function toggleExcluded(c: Choices, path: string): Choices {
  const excluded = new Set(c.excluded);
  if (excluded.delete(path)) return { ...c, excluded };
  excluded.add(path);
  const libraries = [...c.libraries].filter((l) => l !== path && !l.startsWith(`${path}/`));
  return { excluded, libraries: new Set(libraries) };
}

export function toggleLibrary(c: Choices, path: string): Choices {
  const libraries = new Set(c.libraries);
  if (!libraries.delete(path)) libraries.add(path);
  return { ...c, libraries };
}

/** The choices in a few words, for the foot of the page. */
export function said(c: Choices): string {
  const out = [...c.excluded].filter((p) => !covered(c, p)).length;
  const inside = c.libraries.size;
  const parts = [
    out ? `${out.toLocaleString()} ${out === 1 ? 'folder' : 'folders'} excluded` : 'Everything in it',
    ...(inside ? [`${inside} ${inside === 1 ? 'library' : 'libraries'} inside`] : []),
  ];
  return parts.join(', ');
}

/** A renamed folder's old and new names: the last part of its path, or the
 *  whole path where it was moved and kept its name. */
export function newName(r: { from: string; to: string }): [string, string] {
  const last = (p: string) => p.slice(p.lastIndexOf('/') + 1);
  return last(r.from) === last(r.to) ? [r.from, r.to] : [last(r.from), last(r.to)];
}
