// Typed calls to the photorx server (crates/photorx/src/api.rs).

import { working } from './work.svelte';

export interface Status {
  /** The running server's version. */
  version: string;
  library: string;
  library_read_only: boolean;
  /** The library, or a folder with all below it, is being scanned. */
  scanning: boolean;
  scan: Scan | null;
  photos: number;
  /** Goes up when photos may have changed; reload the open folder. */
  generation: number;
  /** Goes up as a scan writes: the folder tree may have grown. */
  tree_generation: number;
  last_scan: LastScan | null;
  /** The library's drive is not there; its index is open all the same. */
  away: Away | null;
  /** Folders found under a new name, until `renamedRead`. */
  renamed: Renamed[];
  /** Marks being put back, or how it went, until `restoredRead`. */
  restoring: Restoring | null;
}

export interface Away {
  /** missing: its folder is not there; empty: it is, without the drive;
   *  silent: the drive does not answer. */
  why: 'missing' | 'empty' | 'silent';
  /** The folder, in full, and its name. */
  path: string;
  name: string;
  /** The external drive it is on, where its path says so. */
  drive: string | null;
  /** Given with --root: it cannot be looked for elsewhere here. */
  pinned: boolean;
}

export interface Renamed {
  from: string;
  to: string;
  photos: number;
}

export interface Restoring {
  /** The marks file. */
  file: string;
  /** Photos with marks in it, and those whose marks are back. */
  photos: number;
  found: number;
  /** The rest, once it is over; null until then. */
  missing: string[] | null;
}

/** Quick: only the folders whose time has changed. Full: every photo. */
export type Look = 'quick' | 'full';

/** The scan under way. */
export interface Scan {
  why: 'start' | 'back' | 'asked' | 'missed';
  look: Look;
  /** The folder scanned; '' for the library. */
  folder: string;
  /** Where it is. */
  current: string;
  /** Looked at so far, and how many the library is known to have (0 the
   *  first time). */
  folders: number;
  known: number;
  seconds: number;
  /** It waits for an import to finish. */
  paused: boolean;
}

/** The last scan of the whole library. */
export interface LastScan {
  look: Look;
  folders: number;
  added: number;
  stopped: boolean;
  /** How long it took, and how long ago it ended. */
  seconds: number;
  ago: number;
}

/** A folder, as the tree shows it. */
export interface Folder {
  id: number;
  path: string; // relative to the library; '' is the root
  parent: number | null;
  count: number; // photos directly inside
  total: number; // photos here and in every folder below
  subfolders: number; // subfolders with photos somewhere below them
}

/** A folder and its subfolders that hold photos: one level of the tree. */
export interface Level {
  folder: Folder;
  children: Folder[];
}

export type Color = 'red' | 'yellow' | 'green' | 'blue' | 'purple';

/** A photo's culling decisions (SPEC D-5). */
export interface Decision {
  flag: -1 | 0 | 1; // reject, none, pick
  rating: number; // 0 to 5
  color: Color | null;
}

/** What Phil wrote about a photo (SPEC 8, D-66). */
export interface Described {
  title: string | null;
  caption: string | null;
  notes: string | null;
  /** Levels joined by `/`, sorted without regard to case. */
  keywords: string[];
}

/** A change to a decision: absent fields stay; color null clears, and so
 *  does null or '' for a text. Keywords are added and removed by name, so
 *  a change to several photos never touches keywords it does not name. */
export type DecisionPatch = Partial<Decision> &
  Partial<Pick<Described, 'title' | 'caption' | 'notes'>> & {
    keywords_add?: string[];
    keywords_remove?: string[];
  };

/** What a change returns: the decision, and the texts and keywords when it
 *  touched them. */
export type Changed = { id: number } & Decision & Partial<Described>;

export interface Photo extends Decision {
  id: number;
  name: string;
  kind: string;
  /** In "All photos below" (D-39): the photo's folder, relative to the one shown. */
  folder?: string;
  /** For bursts (D-46): when it was taken, "YYYY-MM-DD HH:MM:SS"... */
  taken_at?: string | null;
  /** ...and its frame number in the camera's burst, when it says. */
  seq?: number | null;
  /** When its edit last changed (edit mode), if it has one. */
  edited?: number | null;
  /** The camera and lens, for the Find sheet (0.11.0): "FUJIFILM X100V". */
  camera?: string | null;
  lens?: string | null;
  /** A dupe (SPEC 3.10): the photo of the same file it is a dupe of. */
  dupe_of?: number | null;
}

/** Everything known about one photo (GET /api/photos/{id}). */
export interface PhotoDetail extends Photo, Described {
  path: string;
  size: number;
  taken_at: string | null;
  make: string | null;
  model: string | null;
  lens: string | null;
  iso: number | null;
  aperture: number | null;
  shutter: string | null;
  focal_mm: number | null;
  width: number | null;
  height: number | null;
  orientation: number | null;
  /** Bits per channel an edit runs at (16 or 8); only from `getPhoto(id, true)`. */
  depth?: number;
  /** A scanRx frame's facts (`.snrx`); absent for any other photo. */
  scan?: ScanFacts;
}

/** What scanRx recorded about a frame (its `conversion.toml`, scanRx SPEC
 *  6.1): read-only here, since converting again is scanRx's. Any of it
 *  may be missing. */
export interface ScanFacts {
  /** The scanRx that wrote it ("0.1.0"). */
  scanrx?: string | null;
  /** A project of an opened file, not a scan: that file's name. */
  made_from?: string | null;
  /** Quarter turns from the scan to the frame as it stands. */
  turns?: number | null;
  /** Only for a scan. `frame_mm`: left, top, width, height on the glass. */
  scan?: { dpi?: number | null; frame_mm?: [number, number, number, number] | null } | null;
  conversion?: {
    film?: string | null;
    method?: string | null;
    contrast?: number | null;
    density?: number | null;
    balance?: string | null;
    bw?: boolean | null;
  } | null;
}

async function getJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url}: ${res.status} ${await res.text()}`);
  return res.json() as Promise<T>;
}

export const getStatus = () => getJson<Status>('/api/status');
/** The library's root folder, with its subfolders. */
export const getRootFolder = () => getJson<Level>('/api/folders');
/** One folder, with its subfolders. The tree asks as folders open. */
export const getFolder = (id: number) => getJson<Level>(`/api/folders/${id}`);
/** The order of a photo list (0.4.0): by capture date, oldest or newest
 *  first. Photos with no capture date go last either way. */
export type Order = 'oldest' | 'newest';

export const getPhotos = (folder: number, order: Order = 'oldest') =>
  getJson<Photo[]>(`/api/folders/${folder}/photos?order=${order}`);
/** Change several photos at once, all or none (a stack, D-22). Each has
 *  its own patch. */
export async function updatePhotos(
  changes: ({ id: number } & DecisionPatch)[],
): Promise<Changed[]> {
  const res = await fetch('/api/photos', {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(changes),
  });
  if (!res.ok) throw new Error(`saving failed: ${res.status} ${await res.text()}`);
  return res.json();
}

/** Make a dupe of a photo: one more entry for its file, with its own edit and marks. */
export async function makeDupe(id: number): Promise<Photo> {
  const res = await fetch(`/api/photos/${id}/dupe`, { method: 'POST' });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

/** Remove a dupe, with its edit and marks. The photo and its file stay. */
export async function removeDupe(id: number): Promise<void> {
  const res = await fetch(`/api/photos/${id}/dupe`, { method: 'DELETE' });
  if (!res.ok) throw new Error(await res.text());
}

export async function updatePhoto(id: number, patch: DecisionPatch): Promise<Changed> {
  const res = await fetch(`/api/photos/${id}`, {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  });
  if (!res.ok) throw new Error(`saving failed: ${res.status} ${await res.text()}`);
  return res.json() as Promise<Changed>;
}

/** A keyword and how many photos (still on disk) have it. */
export interface KeywordCount {
  path: string;
  count: number;
}

/** Every keyword in the library, sorted without regard to case. */
export const getKeywords = () => getJson<KeywordCount[]>('/api/keywords');

async function postKeywords(path: string, body: object): Promise<number> {
  const res = await fetch(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`saving failed: ${res.status} ${await res.text()}`);
  return ((await res.json()) as { changed: number }).changed;
}

/** Rename a keyword everywhere (those under it too); onto one that exists, a merge. */
export const renameKeyword = (from: string, to: string) => postKeywords('/api/keywords/rename', { from, to });

/** Take a keyword, and those under it, off every photo. */
export const deleteKeyword = (path: string) => postKeywords('/api/keywords/delete', { path });

/** The Find sheet's words (0.11.0): the photos in a folder (or in it and
 *  every folder below it) whose names, texts, keywords, camera or lens
 *  match, by id. */
export const searchPhotos = (q: string, folder: number, below: boolean) =>
  getJson<number[]>(`/api/search?q=${encodeURIComponent(q)}&folder=${folder}&below=${below}`);

/** The photos with a keyword or one under it (the filter). */
export const keywordPhotos = (path: string) =>
  getJson<number[]>(`/api/keywords/photos?path=${encodeURIComponent(path)}`);

/** A keyword on some of a selection, and which photos have it. */
export interface KeywordHolders {
  path: string;
  ids: number[];
}

/** The keywords on any of these photos, each with the ones that have it. */
export async function keywordsOf(ids: number[]): Promise<KeywordHolders[]> {
  const res = await fetch('/api/keywords/of', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ids }),
  });
  if (!res.ok) throw new Error(`${res.status} ${await res.text()}`);
  return res.json();
}

/** One photo of /below, as sent: id, name, kind, flag, rating, color,
 *  folder id, capture time, burst frame, edit time, camera and lens
 *  numbers (absent from an older server). */
type BelowRow = [
  number,
  string,
  string,
  Decision['flag'],
  number,
  Color | null,
  number,
  string | null,
  number | null,
  number | null,
  (number | null)?,
  (number | null)?,
  (number | null)?,
];

/** Every photo in a folder and the folders below it, in `order` (D-39).
 *  The server sends a chunk per line; each is handed to `onchunk` as it
 *  arrives, so the grid fills while the rest is on its way. */
export async function streamBelow(
  folder: number,
  onchunk: (photos: Photo[]) => void,
  signal?: AbortSignal,
  order: Order = 'oldest',
): Promise<void> {
  const res = await fetch(`/api/folders/${folder}/below?order=${order}`, { signal });
  if (!res.ok || !res.body) throw new Error(`photos below: ${res.status} ${await res.text()}`);
  const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
  const names = new Map<number, string>(); // folder paths, sent once each
  const cameras = new Map<number, string>(); // and cameras and lenses
  const lenses = new Map<number, string>();
  const take = (line: string) => {
    if (!line) return;
    const chunk = JSON.parse(line) as {
      folders: Record<string, string>;
      cameras?: Record<string, string>;
      lenses?: Record<string, string>;
      photos: BelowRow[];
    };
    for (const [id, path] of Object.entries(chunk.folders)) names.set(Number(id), path);
    for (const [n, name] of Object.entries(chunk.cameras ?? {})) cameras.set(Number(n), name);
    for (const [n, name] of Object.entries(chunk.lenses ?? {})) lenses.set(Number(n), name);
    onchunk(
      chunk.photos.map(([id, name, kind, flag, rating, color, f, taken_at, seq, edited, cam, lens, dupe_of]) => ({
        id,
        name,
        kind,
        flag,
        rating,
        color,
        folder: names.get(f) ?? '',
        taken_at,
        seq,
        edited,
        camera: cam ? (cameras.get(cam) ?? null) : null,
        lens: lens ? (lenses.get(lens) ?? null) : null,
        dupe_of,
      })),
    );
  };
  let rest = '';
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    rest += value;
    let nl: number;
    while ((nl = rest.indexOf('\n')) >= 0) {
      take(rest.slice(0, nl));
      rest = rest.slice(nl + 1);
    }
  }
  take(rest);
}

/** The same, all at once (a reload, which swaps the whole list). */
export async function getBelow(folder: number, order: Order = 'oldest'): Promise<Photo[]> {
  const all: Photo[] = [];
  await streamBelow(
    folder,
    (chunk) => {
      for (const p of chunk) all.push(p);
    },
    undefined,
    order,
  );
  return all;
}

/** One photo's details; with `depth`, its bit depth too (the editor's bottom bar). */
export const getPhoto = (id: number, depth = false) =>
  getJson<PhotoDetail>(`/api/photos/${id}${depth ? '?depth=true' : ''}`);
import type { DoubleTap } from './cull';

/** Settings that follow the user between devices (SPEC D-23). */
export interface Settings {
  auto_advance: boolean;
  /** What a double tap does in the loupe (D-34). */
  double_tap: DoubleTap;
  backups: boolean;
  /** Full path of the chosen export folder; null for <data>/exports. */
  export_dir: string | null;
  /** The desktop app's Downloads folder (D-74); null for the system's. */
  downloads_dir: string | null;
  /** Folders left out of the library (D-38), relative to it. */
  excluded: string[];
  /** The grid's order (0.4.0). */
  order: Order;
  /** File kinds whose thumbnails wear a label (0.4.0). */
  labels: string[];
  /** One cell per shot: a RAW and its JPEG together (D-22). */
  stacks: boolean;
  /** One cell per burst, opened into compare (D-46). */
  bursts: boolean;
  /** What Export saves an edit as; null until chosen, and nothing saves then. */
  save_format: SaveFormat | null;
  /** What the canvas's size is shown in. */
  paper_unit: 'in' | 'cm';
  /** Where Import makes a shoot's folder, in the library; null for its top. */
  import_dir: string | null;
}

/** What an edit can be saved as, in the order the lists show them. */
export const SAVE_FORMATS = [
  { id: 'phrx', label: 'Project (.phrx)' },
  { id: 'tiff', label: 'TIFF' },
  { id: 'png', label: 'PNG' },
  { id: 'jpeg', label: 'JPEG' },
  { id: 'webp', label: 'WebP' },
  { id: 'avif', label: 'AVIF' },
  { id: 'dng', label: 'DNG' },
] as const;
export type SaveFormat = (typeof SAVE_FORMATS)[number]['id'];

/** Every file kind photoRx reads, in the order Settings lists them, and
 *  the label each wears. */
export const KINDS: { id: string; label: string }[] = [
  { id: 'jpeg', label: 'JPEG' },
  { id: 'raf', label: 'RAF' },
  { id: 'cr2', label: 'CR2' },
  { id: 'dng', label: 'DNG' },
  { id: 'png', label: 'PNG' },
  { id: 'webp', label: 'WEBP' },
  { id: 'avif', label: 'AVIF' },
  { id: 'tiff', label: 'TIFF' },
  { id: 'bmp', label: 'BMP' },
  { id: 'psd', label: 'PSD' },
  { id: 'glrx', label: 'GLRX' },
  { id: 'phrx', label: 'PHRX' },
  { id: 'snrx', label: 'SNRX' },
];

export interface BackupFile {
  name: string;
  bytes: number;
  /** Unix ms. */
  at: number;
}

/** A library photoRx knows, other than the open one. */
export interface KnownLibrary {
  path: string;
  name: string;
  /** Its folder is not there. */
  missing: boolean;
  /** It may be somewhere else (`movedLibrary`). */
  lost: boolean;
  /** The library it is inside, whose marks it shares. */
  inside: string | null;
  /** The libraries that still use its marks: it cannot be forgotten. */
  used_by: string[];
}

/** GET /api/settings: the settings, and what the backups card shows. */
export interface SettingsView {
  settings: Settings;
  /** The library card (D-41). */
  library: {
    /** none: photoRx has no library yet; gone: the chosen one's folder
     *  (`path`) is not there. */
    state: 'open' | 'none' | 'gone';
    /** The library in use, as a full path. */
    path: string;
    name: string;
    /** Given with --root: it cannot be switched here. */
    pinned: boolean;
    /** The same folder relative to home, for the folder browser. */
    rel: string | null;
    /** Other libraries photoRx knows, to switch back to. */
    others: KnownLibrary[];
    /** Taken off the list; their marks are kept. */
    removed: KnownLibrary[];
  };
  backups: { dir: string; keep: number; files: BackupFile[] };
  export: {
    /** The export folder in effect, as a full path. */
    dir: string;
    /** It is the default, <data>/exports. */
    default: boolean;
    /** The same folder relative to home, for the folder browser. */
    rel: string | null;
    can_browse: boolean;
  };
  /** The Downloads folder: in the desktop app only (D-74). */
  downloads: { dir: string; default: boolean; rel: string | null } | null;
  /** Desktop app only: folders beyond home other devices may browse (D-76). */
  browse?: { folders: string[]; drives: boolean };
  /** Desktop app only: how other devices reach this server (D-83). */
  serving?: ServingView;
}

/** How other devices reach the desktop app's server (D-83). */
export interface ServingView {
  /** Listening on the network (Open to other devices). */
  open: boolean;
  port: number;
  /** This computer's addresses for other devices, the LAN's first; empty
   *  while not open. */
  addresses: string[];
  token: string | null;
}

/** A POST to a desktop-only endpoint (only the app's window may). */
async function desktopPost<T>(url: string, body?: unknown): Promise<T> {
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body ?? {}),
  });
  if (!res.ok) throw new Error((await res.text()) || res.statusText);
  return res.json();
}

/** Open to other devices, on or off (D-83). The server starts again on the
 *  network, or on this computer only, when it changes (`restarting`). */
export const setOpen = (open: boolean) =>
  desktopPost<{ restarting: boolean }>('/api/desktop/open', { open });

/** A `.phrx` the desktop app was handed (D-86): the photo to open in
 *  Edit, the library's own when the file is in it. */
export const openProject = (path: string) => desktopPost<Photo>('/api/desktop/project', { path });

/** A new token: other devices sign in again. The server restarts. */
export const newToken = () => desktopPost<{ token: string }>('/api/desktop/token');

/** The QR code that signs a phone in at `address`, as an object URL for an
 *  image (fetched, as the request needs the window's key). */
export async function addressQr(address: string): Promise<string> {
  const res = await fetch(`/api/desktop/qr?address=${encodeURIComponent(address)}`);
  if (!res.ok) throw new Error((await res.text()) || res.statusText);
  return URL.createObjectURL(await res.blob());
}

/** After a restart: wait until the server answers again (or give up). */
export async function waitForServer(giveUpMs = 30_000): Promise<boolean> {
  const until = Date.now() + giveUpMs;
  await new Promise((ok) => setTimeout(ok, 600)); // let it stop first
  while (Date.now() < until) {
    try {
      const res = await fetch('/api/settings');
      if (res.ok) return true;
    } catch {
      // Not answering yet: it is starting.
    }
    await new Promise((ok) => setTimeout(ok, 400));
  }
  return false;
}

/** Desktop app only: set the folders beyond home other devices may browse, and
 *  whether the connected drives are among them. */
export const setBrowse = (folders: string[], drives: boolean) =>
  fetch('/api/browse', {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ folders, drives }),
  }).then(async (res) => {
    if (!res.ok) throw new Error((await res.text()) || res.statusText);
    return (await res.json()) as SettingsView;
  });

export const getSettings = () => getJson<SettingsView>('/api/settings');

/** Settings to change. `export_dir` is sent as a folder relative to
 *  home (from the folder browser), or null for the default. */
export async function updateSettings(patch: Partial<Settings>): Promise<SettingsView> {
  const res = await fetch('/api/settings', {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

/** The library to open: a folder from the folder browser (relative to home,
 *  or in full), with what was chosen in it, or a known one by its full path. */
export type OpenLibrary =
  | { path: string; excluded?: string[]; inside?: string[]; restore?: string | null }
  | { known: string };

/** Switch to a library (D-41), or add one. photoRx then starts again with it
 *  (`restarting`), at `path`. */
async function switchLibrary(to: OpenLibrary): Promise<{ restarting: boolean; name: string; path: string }> {
  const res = await fetch('/api/library', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(to),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

const SWITCH_GIVE_UP_MS = 30_000;

/** Load the page afresh, at the top (folder ids belong to one library), once
 *  the server is back and `there` says it is as it should be. */
export async function backWith(there: (l: SettingsView['library']) => boolean): Promise<void> {
  const until = Date.now() + SWITCH_GIVE_UP_MS;
  await new Promise((ok) => setTimeout(ok, 600)); // let it stop first
  while (Date.now() < until) {
    try {
      if (there((await getSettings()).library)) return location.replace(location.pathname);
    } catch {
      // Not answering yet: it is starting.
    }
    await new Promise((ok) => setTimeout(ok, 400));
  }
  throw new Error('photoRx did not come back. Check its log; the change applies at the next start.');
}

/** Open a library, and the page with it. `opening` hears its name once
 *  photoRx starts again; false: it is the one in use. */
export async function openLibrary(to: OpenLibrary, opening: (name: string) => void = () => {}): Promise<boolean> {
  const r = await switchLibrary(to);
  if (!r.restarting) return false;
  opening(r.name);
  await backWith((l) => l.path === r.path);
  return true;
}

/** A folder that may become a library, and the folders in it at `at`. */
export interface LibraryLook {
  name: string;
  /** In full. */
  path: string;
  /** It is a library already. */
  known: boolean;
  /** The library it is inside, whose scan it would share. */
  inside: string | null;
  /** Left out before, when it was a library. */
  excluded: string[];
  /** Marks files of this folder, the newest first. */
  marks: MarksFile[];
  dirs: LookDir[];
}

export interface LookDir {
  name: string;
  /** From the top of the folder to add. */
  path: string;
  /** There are folders in it. */
  more: boolean;
  /** It is a library already, or one deeper in it is. */
  library: boolean;
  holds: boolean;
}

export const lookAtFolder = (path: string, at = '') =>
  getJson<LibraryLook>(`/api/library/look?path=${encodeURIComponent(path)}&at=${encodeURIComponent(at)}`);

/** How many photos have stars, texts or edits, once the index they are in was
 *  read back from the disk and tested; null if that did not work. */
export const keptMarks = () => getJson<number | null>('/api/library/kept');

/** The library `known` is at `path` now. */
export const movedLibrary = (known: string, path: string) =>
  sendJson<SettingsView>('/api/library/moved', { known, path });

/** Take a library off the list; everything photoRx knows of it stays. */
export async function removeLibrary(known: string): Promise<SettingsView> {
  const res = await fetch('/api/library', {
    method: 'DELETE',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ known }),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

/** A file with a library's flags, stars, labels, texts, keywords, edits and layouts. */
export interface MarksFile {
  name: string;
  /** Its folder, in full. */
  library: string;
  written: string;
  /** Photos with marks, and how many of those have an edit. */
  photos: number;
  edits: number;
  layouts: number;
  excluded: string[];
  /** The libraries inside it. */
  libraries: string[];
}

/** Delete what photoRx knows of a removed library, after saving its marks in
 *  a file. */
export const forgetLibrary = (known: string) =>
  sendJson<{ marks: MarksFile | null; settings: SettingsView }>('/api/library/forget', { known });

export const listMarks = () => getJson<MarksFile[]>('/api/marks');
export const marksUrl = (name: string) => `/api/marks/${encodeURIComponent(name)}`;

/** A marks file from this device joins the others. */
export async function uploadMarks(file: File): Promise<MarksFile> {
  const res = await fetch('/api/marks', { method: 'PUT', body: file });
  if (!res.ok) throw new Error((await res.text()) || res.statusText);
  return res.json();
}

/** Put a marks file back into the open library; the status says how it goes. */
export async function restoreMarks(name: string): Promise<void> {
  const res = await postOnly('/api/marks/restore', { name });
  if (!res.ok) throw new Error((await res.text()) || res.statusText);
}

export const renamedRead = () => postOnly('/api/renamed/read', {});
export const restoredRead = () => postOnly('/api/restored/read', {});

export async function backupNow(): Promise<SettingsView> {
  const res = await fetch('/api/backup', { method: 'POST' });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

/** Scan the library, or one folder and all below it. */
export const rescan = (look: Look, folder: number | null = null) => postOnly('/api/rescan', { look, folder });
/** Someone is back at the page: the server looks again if it has been a while. */
export const cameBack = () => postOnly('/api/rescan', { back: true });
export const stopScan = () => postOnly('/api/rescan/stop', {});
/** A folder was opened: look at its own photos for any changed in place. */
export const lookInto = (folder: number) => postOnly(`/api/folders/${folder}/look`, {});

const postOnly = (url: string, body: unknown) =>
  fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });

/** Thumbnail URL: 'g' for the grid (512 px), 'p' for the loupe (2048 px). */
/** g: grid, p: the photo view, f: full size, for zoom (D-46). */
/** A photo's picture at a size. An edited photo's URL carries when its
 *  edit changed, so the browser's cached copy of the last one is not
 *  shown. */
export const thumbUrl = (p: { id: number; edited?: number | null }, tier: 'g' | 'p' | 'f') =>
  `/api/thumb/${p.id}/${tier}${p.edited ? `?e=${p.edited}` : ''}`;

// --- choosing a folder on the server (as glitchRx) -------------------------

/** The folders inside a folder the server lets the page open. */
export interface DirListing {
  /** Relative to home ('' is home itself), or in full in another place;
   *  relative to the library when that is what is browsed. */
  path: string;
  parent: string | null;
  /** The top of the place it is in ('' for home). */
  root: string;
  dirs: { name: string; path: string }[];
  /** Every place the browser may open, home first (D-76). */
  places: { name: string; path: string }[];
}

async function sendJson<T>(url: string, body: unknown): Promise<T> {
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json() as Promise<T>;
}

/** `library`: browse the library alone, not home. */
export const listDirs = (path: string, library = false) =>
  getJson<DirListing>(`/api/dirs?path=${encodeURIComponent(path)}&library=${library}`);
export const newDir = (path: string, name: string, library = false) =>
  sendJson<DirListing>('/api/dirs', { path, name, library });

// --- import (import.rs) ------------------------------------------------------

/** A card in the computer running photoRx. */
export interface Card {
  id: string;
  name: string;
  size: number;
  /** Not opened yet; can be read; unmounted by Eject, safe to take out. */
  state: 'found' | 'ready' | 'ejected';
  /** Photos the library does not have; null until the card was read. */
  new: number | null;
}

/** A photo or video on a card. */
export interface Shot {
  path: string;
  name: string;
  size: number;
  /** Null for a video. */
  kind: string | null;
  /** "2026-12-26 18:04:11" */
  taken: string;
  /** Not in the library; in it now; was once, and is gone. */
  known: 'new' | 'here' | 'before';
}

export interface CardPhotos {
  shots: Shot[];
  total: number;
  /** All of them are in `shots`. */
  read: boolean;
  room: number | null;
  read_only: boolean;
  /** Where the shoot's folder goes: in the library, and in full. */
  into: string;
  into_full: string;
}

export interface ImportProgress {
  /** One, or one for each month. */
  folders: string[];
  /** Theirs, each null until the scanner has found it. */
  folder_ids?: (number | null)[];
  total: number;
  total_bytes: number;
  copied: number;
  skipped: number;
  bytes: number;
  current: string;
  left: number;
  errors: [string, string][];
  stopped: 'asked' | 'card' | 'full' | null;
  finished: boolean;
}

/** A POST that answers with nothing. */
async function send(url: string): Promise<void> {
  const res = await fetch(url, { method: 'POST' });
  if (!res.ok) throw new Error(await res.text());
}

export const getCards = () => getJson<Card[]>('/api/cards');
export const openCard = (id: string) => send(`/api/cards/${encodeURIComponent(id)}/open`);
export const ejectCard = (id: string) => send(`/api/cards/${encodeURIComponent(id)}/eject`);
export const getCardPhotos = (id: string) => getJson<CardPhotos>(`/api/cards/${encodeURIComponent(id)}/photos`);
export const cardThumb = (id: string, path: string) =>
  `/api/cards/${encodeURIComponent(id)}/thumb?path=${encodeURIComponent(path)}`;
export const getImport = () => getJson<ImportProgress | null>('/api/import');
export const startImport = (to: { card: string; into: string | null; folders: { name: string; files: string[] }[] }) =>
  sendJson<ImportProgress>('/api/import', to);
export const importAgain = () => sendJson<ImportProgress>('/api/import/again', {});
export const cancelImport = () => send('/api/import/cancel');

// --- export (SPEC D-25, D-30) ----------------------------------------------

export interface ExportProgress {
  /** The folder being copied into, as a full path. */
  dest: string;
  total: number;
  done: number;
  copied: number;
  /** Copied under a new name (name-2.jpg): the name was taken. */
  renamed: number;
  /** Already there (same file): left alone. */
  skipped: number;
  sidecars: number;
  bytes: number;
  errors: string[];
  failed: number;
  cancelled: boolean;
  finished: boolean;
}

export const startExport = (ids: number[], subfolder: string, sidecars: boolean) =>
  sendJson<ExportProgress>('/api/export', { ids, subfolder, sidecars });
export const exportProgress = () => getJson<ExportProgress | null>('/api/export');
export const cancelExport = () => sendJson<ExportProgress | null>('/api/export/cancel', {});

// --- sidecars and lists (0.14.0, SPEC 9) -----------------------------------

export interface SidecarsDone {
  /** Written, or already up to date. */
  written: number;
  /** Old sidecars of ours removed: the photo has nothing to say now. */
  removed: number;
  /** Nothing to say, and no sidecar. */
  empty: number;
  /** The photo's file is missing: left alone. */
  missing: number;
  errors: string[];
  /** Where they are (`<data>/xmp`). */
  dir: string;
  library: string;
}

export interface ListLink {
  url: string;
  name: string;
}

// The waits you sit through show the working line (D-80).
export const writeSidecars = (ids: number[]) => working(sendJson<SidecarsDone>('/api/sidecars', { ids }));
export const listLink = (ids: number[], format: 'csv' | 'json', name: string) =>
  working(sendJson<ListLink>('/api/list', { ids, format, name }));

/** The contact sheet's layout as the server takes it (margin in points). */
export interface SheetRequest {
  ids: number[];
  paper: 'letter' | 'a4';
  landscape: boolean;
  columns: number;
  rows: number;
  margin: number;
  names: boolean;
  heading: string;
  subheading: string;
  heading_font: string;
  subheading_font: string;
  name: string;
}

export const sheetLink = (req: SheetRequest) => working(sendJson<ListLink>('/api/sheet', req));

/** What a page of a PDF shows (SPEC 9): a new kind of thing with pages is one more. */
export type PageOf = { photo: number } | { layout: number };
export interface BookRequest {
  pages: PageOf[];
  paper: 'photo' | 'letter' | 'a4';
  /** Not given: as each photo is. */
  landscape: boolean | null;
  name: string;
}
/** A PDF being made: how many of its pages are, and its link when all are. */
export interface Book {
  id: string;
  pages: number;
  done: number;
  link: ListLink | null;
  error: string | null;
}
export const startBook = (req: BookRequest) => sendJson<Book>('/api/book', req);
export const stopBook = (id: string) => fetch(`/api/book/${id}`, { method: 'DELETE' });
/** Null when nobody answered, as on a phone just woken: ask again. */
export async function askBook(id: string): Promise<Book | null> {
  const res = await fetch(`/api/book/${id}`).catch(() => null);
  if (res && !res.ok) throw new Error(await res.text());
  return res && ((await res.json()) as Book);
}

/** A file the desktop app saved (D-74). */
export interface SavedFile {
  path: string;
  dir: string;
  name: string;
}
/** Desktop app: save a download link's file into the Downloads folder. */
export const saveDownload = (url: string) => sendJson<SavedFile>('/api/save-download', { url });
/** Desktop app: open the file manager on a file just saved. */
export async function reveal(path: string): Promise<void> {
  const res = await fetch('/api/reveal', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path }),
  });
  if (!res.ok) throw new Error(await res.text());
}

/** A download's default name: `photorx-` and today's date (D-74). */
export function defaultName(d = new Date()): string {
  const day = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  return `photorx-${day}`;
}

/** A typed file name made safe, as the server does it: no slashes, no
 *  leading dot, trimmed; empty gives the default. */
export function cleanStem(typed: string): string {
  const s = typed.trim().replace(/[/\\]/g, '-').replace(/^\.+/, '');
  return s || defaultName();
}
