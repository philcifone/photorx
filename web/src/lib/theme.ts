// Light or dark. The app follows the system (CSS prefers-color-scheme)
// until the bar's toggle is used; then the choice is stored per browser
// and set on <html> as data-theme. Copied from glitchRx (lib/theme.ts,
// SPEC D-9), which also offers "system" in its settings; photoRx has no
// settings yet, so only the toggle.

export type Theme = 'dark' | 'light';
const KEY = 'photorx.theme';

/** Bar color per theme (--card), for the browser and iOS status bar. */
const BAR: Record<Theme, string> = { light: '#fbf7ec', dark: '#282828' };

/**
 * index.html has one theme-color per system scheme. When the toggle forces
 * a theme, point both at it, so the status bar matches the app.
 */
function syncThemeColor(t: Theme): void {
  document
    .querySelectorAll('meta[name="theme-color"]')
    .forEach((m) => m.setAttribute('content', BAR[t]));
}

/** The theme showing now, chosen or from the system. */
export function currentTheme(): Theme {
  const set = document.documentElement.dataset.theme;
  if (set === 'dark' || set === 'light') return set;
  return matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

/** Before the app mounts: apply a stored choice, so nothing flashes. */
export function applySavedTheme(): void {
  try {
    const t = localStorage.getItem(KEY);
    if (t === 'dark' || t === 'light') {
      document.documentElement.dataset.theme = t;
      syncThemeColor(t);
    }
  } catch {
    // Storage blocked: follow the system.
  }
}

/** Force a theme, and remember it. */
export function setTheme(t: Theme): void {
  try {
    localStorage.setItem(KEY, t);
  } catch {
    // Not remembered; fine.
  }
  document.documentElement.dataset.theme = t;
  syncThemeColor(t);
}
