// Typed calls to the photorx server (crates/photorx/src/api.rs).

export interface Status {
  library: string;
  library_read_only: boolean;
  scanning: boolean;
  photos: number;
  /** Photos whose EXIF and fingerprint are not read yet. */
  headers_pending: number;
  /** Goes up when what the GUI shows may have changed; reload when it does. */
  generation: number;
  last_scan: { folders: number; photos: number; millis: number } | null;
}

export interface Folder {
  id: number;
  path: string; // relative to the library; '' is the root
  parent: number | null;
  count: number; // photos directly inside
}

export type Color = 'red' | 'yellow' | 'green' | 'blue' | 'purple';

/** A photo's culling decisions (SPEC D-5). */
export interface Decision {
  flag: -1 | 0 | 1; // reject, none, pick
  rating: number; // 0 to 5
  color: Color | null;
}

/** A change to a decision: absent fields stay; color null clears. */
export type DecisionPatch = Partial<Decision>;

export interface Photo extends Decision {
  id: number;
  name: string;
  kind: string;
}

/** Everything known about one photo (GET /api/photos/{id}). */
export interface PhotoDetail extends Photo {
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
}

async function getJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url}: ${res.status} ${await res.text()}`);
  return res.json() as Promise<T>;
}

export const getStatus = () => getJson<Status>('/api/status');
export const getFolders = () => getJson<Folder[]>('/api/folders');
export const getPhotos = (folder: number) => getJson<Photo[]>(`/api/folders/${folder}/photos`);
export async function updatePhoto(id: number, patch: DecisionPatch): Promise<Decision> {
  const res = await fetch(`/api/photos/${id}`, {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  });
  if (!res.ok) throw new Error(`saving failed: ${res.status} ${await res.text()}`);
  return res.json() as Promise<Decision>;
}

export const getPhoto = (id: number) => getJson<PhotoDetail>(`/api/photos/${id}`);
/** Settings that follow the user between devices (SPEC D-23). */
export interface Settings {
  auto_advance: boolean;
  backups: boolean;
}

export interface BackupFile {
  name: string;
  bytes: number;
  /** Unix ms. */
  at: number;
}

/** GET /api/settings: the settings, and what the backups card shows. */
export interface SettingsView {
  settings: Settings;
  backups: { dir: string; keep: number; files: BackupFile[] };
}

export const getSettings = () => getJson<SettingsView>('/api/settings');

export async function updateSettings(patch: Partial<Settings>): Promise<SettingsView> {
  const res = await fetch('/api/settings', {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

export async function backupNow(): Promise<SettingsView> {
  const res = await fetch('/api/backup', { method: 'POST' });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

export const rescan = () => fetch('/api/rescan', { method: 'POST' });

/** Thumbnail URL: 'g' for the grid (512 px), 'p' for the loupe (2048 px). */
export const thumbUrl = (id: number, tier: 'g' | 'p') => `/api/thumb/${id}/${tier}`;
