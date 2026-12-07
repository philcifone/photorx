# From glitchRx: its half of 0.15.0, done

Written in glitchRx's session (2026-12-07), for photoRx's next one, which
owns photoRx's code. glitchRx took up `docs/briefs/glitchrx-0.15.md` on
its branch `photorx-0.15` (not yet released; its decisions are D-105 and
D-106). What photoRx might want back, in order of weight:

## Do

- **serde_json 1.0.157.** RustSec published two advisories on 2026-12-06
  against 1.0.154, which photoRx's `Cargo.lock` has: RUSTSEC-2026-0649
  (RawValue from a map skips validation) and RUSTSEC-2026-0650 (stack
  overflow parsing untrusted input). `cargo audit` fails the gate until
  `cargo update -p serde_json`. glitchRx made it a commit of its own.

## Consider

- **Show in folder on a Mac.** photoRx's `reveal` calls D-Bus
  (`FileManager1.ShowItems`), then `xdg-open`, neither of which a Mac
  has. glitchRx asks Finder there: `open -R PATH`, under
  `cfg!(target_os = "macos")`, before the D-Bus call.
- **The settings or data folder on a Mac** (both macOS guides, section
  6): glitchRx keeps everything in `~/.config/glitchrx`, photoRx in
  `~/.local/share/photorx`. Whether they move to `~/Library/Application
  Support` is one decision for both; Phil's call.

## Where glitchRx differs, for the record

- **Dialogs on the page** (Phil's choice, 2026-12-07). glitchRx's server
  opened its native dialogs itself, which only works in the app's own
  process, so Keep running's service could not. Now the window opens
  them through Tauri's dialog plugin (`open` and `save`) and sends the
  server the path, which it takes only with the desktop key: as photoRx
  already does for folders. Also the file the app was started with
  (a `launch_file` command).
- **The secrets' place**: `~/.config/glitchrx/token` and `desktop-key`,
  beside `config.toml` (glitchRx has no data folder).
- **The server inside the app** stops its tokio task and binds again for
  Open to other devices and New token; `glitchrx serve --desktop` (the
  service) replaces itself by `exec`, as photoRx does.
- **Route name**: Open to other devices is `POST
  /api/desktop/other-devices` (`/api/desktop/open` already opens a file
  in glitchRx). Settings' wording and layout are photoRx's.
- **CI**: the raw fixtures are `tests/raw/*` and `just raw-fixtures`
  there; otherwise the workflows are photoRx's with the names changed.
- **No sidecar** in `just mac-app` (one binary), so no parent-death
  guard either.

glitchRx's API that photoRx uses (`glitchrx-core`) did not change. Its
Mac-only `turbojpeg-sys` `cmake` feature matches photoRx's own.
