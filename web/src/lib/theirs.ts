// glitchRx's projects (.glrx) are pictures here: photoRx shows, judges and
// exports them, and never edits one (SPEC 15.5; the server refuses it too).
// Edit and Turn, which is an edit, leave them out and say so with this.

type Kind = { kind: string };

/** Whether photoRx may edit it. */
export const editable = (p: Kind) => p.kind !== 'glrx';

/** The note about the photos left out: its headline and its line. */
export function leftOut(photos: Kind[]): [string, string] | null {
  const out = photos.filter((p) => !editable(p));
  if (!out.length) return null;
  const it = out.length === 1 ? 'it' : 'them';
  return [
    photos.length === 1
      ? 'This is a glitchRx project'
      : `Left out ${out.length} glitchRx ${out.length === 1 ? 'project' : 'projects'}`,
    `Open ${it} in glitchRx to edit ${it}.`,
  ];
}
