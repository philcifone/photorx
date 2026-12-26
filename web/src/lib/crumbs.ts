// The breadcrumbs: where the open page is, as steps back to the folder list.

export interface Crumb {
  label: string;
  /** Where a tap goes; absent for the page itself. */
  href?: string;
  /** Leave the open photo for the page it was opened from. */
  back?: boolean;
  /** Said dimly after the label: the folder a photo is from. */
  from?: string;
}

/** Every folder above `path`, and itself: "a/b/c" is "a", "a/b", "a/b/c". */
export function steps(path: string): string[] {
  const parts = path.split('/').filter(Boolean);
  return parts.map((_, i) => parts.slice(0, i + 1).join('/'));
}

/**
 * The crumbs for a page. None on the folder list, nor on All photos, which
 * are not places in the library; a photo open in either has them.
 */
export function crumbsFor(at: {
  /** The open folder's path ('' is the library's root); null when none is. */
  path: string | null;
  /** All photos below it are shown (its address is `below`). */
  below: boolean;
  /** All photos of the whole library. */
  all: boolean;
  library: string;
  /** The photo open in the photo view or edit mode. */
  photo: { name: string; folder?: string } | null;
  /** A folder's id by its path, once known: until then it is no link. */
  idOf: (path: string) => number | undefined;
}): Crumb[] {
  if (!at.photo && (at.all || at.path === null)) return [];
  const crumbs: Crumb[] = [{ label: 'Folders', href: '#/' }];
  if (at.path !== null) {
    if (!at.all) {
      const to = (path: string, label: string): Crumb => {
        const id = at.idOf(path);
        return id === undefined ? { label } : { label, href: `#/f/${id}` };
      };
      if (at.path === '') crumbs.push(to('', at.library));
      for (const step of steps(at.path)) crumbs.push(to(step, step.slice(step.lastIndexOf('/') + 1)));
    }
    if (at.below || at.all) crumbs.push({ label: 'All photos' });
  }
  // The page a photo was opened from: gone back to, not opened afresh, so
  // its filter and its place are kept.
  const last = crumbs.length - 1;
  if (at.photo) {
    crumbs[last] = { label: crumbs[last].label, back: true };
    crumbs.push({ label: at.photo.name, from: at.photo.folder || undefined });
  } else {
    crumbs[last] = { label: crumbs[last].label };
  }
  return crumbs;
}
