// photoRx 0.14.0 (D-76): what the page does differently in the desktop
// app's window. The app gives this window's pages two things, and only
// pages from its own server get them:
//
// - `window.__PHOTORX_DESKTOP__.key`, a secret the server also holds. Sent
//   as `X-PhotoRx-Desktop` with every request to the server, it tells the
//   server the request comes from the person at this computer, who may
//   choose any folder and change the folders other devices may browse.
// - Tauri's IPC (`window.__TAURI_INTERNALS__`), allowed to call three
//   things: the system's folder dialog (the dialog plugin's `open`), and
//   the app's two Keep running commands (0.15.0, D-83).
//
// In a browser neither exists, and the page uses its own folder browser.

interface TauriInternals {
  invoke(cmd: string, args?: Record<string, unknown>): Promise<unknown>;
}

declare global {
  interface Window {
    __PHOTORX_DESKTOP__?: { key: string };
    __TAURI_INTERNALS__?: TauriInternals;
  }
}

const HEADER = 'X-PhotoRx-Desktop';

/** This window's key, or null outside the desktop app. */
export function desktopKey(): string | null {
  return typeof window === 'undefined' ? null : (window.__PHOTORX_DESKTOP__?.key ?? null);
}

/** Can folders be chosen with the system's dialog here? */
export function nativeFolders(): boolean {
  return desktopKey() !== null && typeof window.__TAURI_INTERNALS__?.invoke === 'function';
}

/**
 * The system's folder dialog: the folder chosen, in full, or null if
 * cancelled. `start` is where it opens (a full path), when known.
 */
export async function pickFolderNatively(title: string, start?: string | null): Promise<string | null> {
  const chosen = await window.__TAURI_INTERNALS__!.invoke('plugin:dialog|open', {
    options: {
      title,
      directory: true,
      multiple: false,
      canCreateDirectories: true,
      ...(start ? { defaultPath: start } : {}),
    },
  });
  return typeof chosen === 'string' ? chosen : null;
}

/**
 * In the desktop app, send the key with every request to this server: one
 * wrapper around `fetch`, so no call can forget it. Requests to anywhere
 * else (there are none at present) go as they are.
 */
export function sendDesktopKey() {
  const key = desktopKey();
  if (!key) return;
  const plain = window.fetch.bind(window);
  window.fetch = (input: RequestInfo | URL, init?: RequestInit) => {
    const url = new URL(input instanceof Request ? input.url : String(input), location.href);
    if (url.origin !== location.origin) return plain(input, init);
    const headers = new Headers(init?.headers ?? (input instanceof Request ? input.headers : undefined));
    headers.set(HEADER, key);
    return plain(input, { ...init, headers });
  };
}

/** Keep running (D-83): whether this app offers it, and whether it is on. */
export interface KeepRunning {
  available: boolean;
  on: boolean;
}

/** The file the app was started with (a double-clicked `.phrx`, D-86),
 *  once; null if none, or outside the desktop app. */
export async function launchFile(): Promise<string | null> {
  if (!nativeFolders()) return null;
  const path = await window.__TAURI_INTERNALS__!.invoke('launch_file');
  return typeof path === 'string' ? path : null;
}

/** Keep running's state, or null outside the desktop app. */
export async function keepRunning(): Promise<KeepRunning | null> {
  if (!nativeFolders()) return null;
  return (await window.__TAURI_INTERNALS__!.invoke('keep_running')) as KeepRunning;
}

/**
 * Turn Keep running on or off. The app hands the server over to the
 * systemd service, or back to itself; it resolves once the new one answers.
 */
export async function setKeepRunning(on: boolean): Promise<void> {
  await window.__TAURI_INTERNALS__!.invoke('set_keep_running', { on });
}
