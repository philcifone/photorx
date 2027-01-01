// RX-UI: export's kept choices, once a near copy of glitchRx's.
// photoRx: copied from glitchRx ec60229 (web/src/lib/exportprefs.ts), D-53.
//
// Each format's encoder settings, remembered per browser (a convenience, like
// the brush size), and turned into what the server takes: only the settings
// that apply to the format. Which format is not kept here: it is the save
// format in Settings (lib/api.ts), the same on every device.

import type { ExportFormat, ExportOptions } from './types';

export interface ExportPrefs {
  jpegQuality: number;
  webpQuality: number;
  webpLossless: boolean;
  avifQuality: number;
  avifSpeed: number;
  /** photoRx (D-87): the photo's GPS goes out with its camera info. Off
   *  until turned on, as phones do when sharing. */
  location: boolean;
  /** Where a file goes: this device, or a folder of the server's. */
  place: 'device' | 'server';
  /** The setlist is saved beside it there. */
  setlist: boolean;
}

/** The server's own defaults (core EncodeSettings). */
export const DEFAULT_PREFS: ExportPrefs = {
  jpegQuality: 95,
  webpQuality: 90,
  webpLossless: false,
  avifQuality: 80,
  avifSpeed: 6,
  location: false,
  place: 'device',
  setlist: false,
};

const whole = (v: unknown, lo: number, hi: number, fallback: number) =>
  typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, Math.round(v))) : fallback;

/** Settings from storage, with anything stale or broken replaced by defaults. */
export function cleanPrefs(saved: unknown): ExportPrefs {
  const s = (saved && typeof saved === 'object' ? saved : {}) as Partial<Record<keyof ExportPrefs, unknown>>;
  const d = DEFAULT_PREFS;
  return {
    jpegQuality: whole(s.jpegQuality, 1, 100, d.jpegQuality),
    webpQuality: whole(s.webpQuality, 1, 100, d.webpQuality),
    webpLossless: typeof s.webpLossless === 'boolean' ? s.webpLossless : d.webpLossless,
    avifQuality: whole(s.avifQuality, 1, 100, d.avifQuality),
    avifSpeed: whole(s.avifSpeed, 1, 10, d.avifSpeed),
    location: s.location === true,
    place: s.place === 'server' ? 'server' : 'device',
    setlist: s.setlist === true,
  };
}

/** photoRx (D-87): whether the export can carry where the photo was
 *  taken, and so whether Include location applies: every format but WebP
 *  and AVIF, which carry no metadata yet. */
export const carriesLocation = (f: ExportFormat) => f !== 'webp' && f !== 'avif';

/** What to send for an export. */
export function optionsOf(p: ExportPrefs, format: ExportFormat): ExportOptions {
  // Location only where it can go, and only when asked.
  const where = carriesLocation(format) && p.location ? { location: true } : {};
  switch (format) {
    case 'jpeg':
      return { format, quality: p.jpegQuality, ...where };
    case 'webp':
      return p.webpLossless ? { format, lossless: true } : { format, quality: p.webpQuality };
    case 'avif':
      return { format, quality: p.avifQuality, speed: p.avifSpeed };
    default:
      return { format, ...where };
  }
}

/** Whether the export throws detail away (and so smooths fine texture). */
export const isLossy = (p: ExportPrefs, format: ExportFormat) =>
  format === 'jpeg' || format === 'avif' || (format === 'webp' && !p.webpLossless);

/** The WebP format's limit on each side. */
export const WEBP_MAX_SIDE = 16383;
