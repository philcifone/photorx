// What photoRx does not edit. glitchRx's projects (.glrx) are pictures here:
// photoRx shows, judges and exports them, and never edits one (SPEC 15.5; the
// server refuses it too). And a file it cannot open, damaged or of a sort it
// does not read, which its thumbnail was the first to find out. Edit and Turn,
// which is an edit, leave them out and say so with this.

import { SvelteSet } from 'svelte/reactivity';
import { thumbUrl } from './api';

type Kind = { id?: number; kind: string };

/** The photos whose files could not be opened, by id. */
const broken = new SvelteSet<number>();

/** Its picture did not come. The server says when that is the file's fault, and
 *  not a drive's that is away, or the network's. */
export async function askWhy(id: number): Promise<void> {
  try {
    const { status } = await fetch(thumbUrl({ id }, 'g'));
    if (status === 415) broken.add(id);
    else broken.delete(id);
  } catch {
    // No answer says nothing about the file.
  }
}
/** Its picture came: whatever was wrong is not any more. */
export const opens = (id: number) => void broken.delete(id);

const theirs = (p: Kind) => p.kind === 'glrx';
const shut = (p: Kind) => !theirs(p) && p.id !== undefined && broken.has(p.id);

/** Whether photoRx may edit it, and can. */
export const editable = (p: Kind) => !theirs(p) && !shut(p);

const SHUT = 'photoRx cannot open this file';
/** Why not, on its Edit key. */
export const whyNot = (p: Kind) => (theirs(p) ? 'Edited in glitchRx' : SHUT);

/** The note about the photos left out: its headline and its line. */
export function leftOut(photos: Kind[]): [string, string] | null {
  const [g, b] = [photos.filter(theirs).length, photos.filter(shut).length];
  if (!g && !b) return null;
  const projects = `${g} glitchRx ${g === 1 ? 'project' : 'projects'}`;
  if (g && b) return [`Left out ${g + b} photos`, `${projects}, to edit in glitchRx, and ${b} photoRx cannot open.`];
  const one = photos.length === 1;
  if (b) return [one ? SHUT : `Left out ${b} ${b === 1 ? 'file' : 'files'} photoRx cannot open`, 'Try a JPEG, PNG, TIFF, RAF, CR2 or DNG file.'];
  const it = g === 1 ? 'it' : 'them';
  return [one ? 'This is a glitchRx project' : `Left out ${projects}`, `Open ${it} in glitchRx to edit ${it}.`];
}
