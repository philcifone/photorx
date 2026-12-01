// Turning a photo's EXIF into the lines the loupe's info panel shows.
// Missing values drop out rather than showing as blanks.

import type { PhotoDetail } from './api';

export interface InfoRow {
  label: string;
  value: string;
}

/** "2020-04-26 18:45:59" (camera local time) -> "Apr 26, 2020, 6:45 PM".
 *  Built from the parts, so the browser's own time zone never shifts it. */
export function formatTaken(taken: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2}) (\d{2}):(\d{2})/.exec(taken);
  if (!m) return taken;
  const [, y, mo, d, h, mi] = m.map(Number);
  const date = new Date(Date.UTC(y, mo - 1, d, h, mi));
  return new Intl.DateTimeFormat('en-US', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'UTC',
  }).format(date);
}

/** Bytes as people read them: "24.1 MB". */
export function formatSize(bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB'];
  let v = bytes;
  let i = 0;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${i === 0 ? v : v.toFixed(1)} ${units[i]}`;
}

/** The camera's name, with the make only when the model leaves it out
 *  ("FUJIFILM X100V", but "Canon EOS 6D", not "Canon Canon EOS 6D"). */
export function cameraName(make: string | null, model: string | null): string | null {
  if (!model) return make;
  if (!make || model.toLowerCase().startsWith(make.toLowerCase().split(' ')[0])) return model;
  return `${make} ${model}`;
}

export function infoRows(p: PhotoDetail): InfoRow[] {
  const rows: InfoRow[] = [];
  const add = (label: string, value: string | null | undefined) => {
    if (value) rows.push({ label, value });
  };
  add('Taken', p.taken_at ? formatTaken(p.taken_at) : null);
  add('Camera', cameraName(p.make, p.model));
  add('Lens', p.lens);
  const exposure = [
    p.shutter,
    p.aperture ? `f/${+p.aperture.toFixed(1)}` : null,
    p.iso ? `ISO ${p.iso}` : null,
    p.focal_mm ? `${+p.focal_mm.toFixed(1)} mm` : null,
  ].filter(Boolean);
  add('Exposure', exposure.join('  ·  '));
  if (p.width && p.height) {
    // Orientations 5 to 8 turn the picture on its side.
    const turned = (p.orientation ?? 1) >= 5;
    const [w, h] = turned ? [p.height, p.width] : [p.width, p.height];
    add('Size', `${w} × ${h}  ·  ${((w * h) / 1e6).toFixed(1)} MP`);
  }
  add('File', `${p.kind.toUpperCase()}  ·  ${formatSize(p.size)}`);
  add('Folder', p.path.includes('/') ? p.path.slice(0, p.path.lastIndexOf('/')) : null);
  return rows;
}
