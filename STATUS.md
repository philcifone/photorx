# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2027-01-01.

## Released

- **0.20.1** (2026-12-29), tagged and pushed: the light in the editor's switches is
  centered again, and `zbus` and `zvariant` updated for two advisories. No schema change.
- **0.20.0** (2026-12-29), tagged and pushed: a library inside another shares its stars
  and edits, a page for adding a library, the Libraries menu, connected drives in the
  folder picker, and a library that stays open without its drive. Schema 8, config 2.
- **0.19.2** (2026-12-29), tagged and pushed, GitHub Release up: quick scans, no
  scans by the clock, imports ahead of scans and listed as they land, the scan
  window behind the arrows, open cards compared again (SPEC 3.4, 9.1). Schema 7.
- **0.19.1** (2026-12-28), tagged and pushed: Import's Change picks a folder in a
  library outside home.
- **0.19.0** (2026-12-28), tagged and pushed, GitHub Release up, alongside glitchRx
  0.13.0, on `rx-ui` 0.13.0 and `glitchrx-core` `v0.13.0`. This and every earlier
  release: `CHANGELOG.md`.
- **Your desktop (prod) runs 0.20.1**, installed with pacman from `~/aur/photorx`; the
  Keep running service runs it. 0.20.0's first start brought ALL UPLOADS and analog into the
  photography library's database.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

- **Try `error-message-style-gallery-ui-tweak`** at http://192.168.1.239:7980: Settings, the
  messages, Edit's Export. The gallery: http://192.168.1.239:5190.
- **Then, to merge it:** tag `rx-ui`'s branch `style-gallery` and pin the tag in `web/package.json`,
  which now points at the folder beside this one.
- **Push `main`:** 0.21.0's work is merged there (layouts, the film strip, dupes, the filter bar),
  not pushed, tagged or released.

## Watching

- **RUSTSEC-2026-0724** (`zbus` 5, in the Linux desktop app): let through in
  `.cargo/audit.toml`. At each release and block of work, look for a stable
  `tauri-plugin-single-instance` that takes `zbus` 6.9 or later; then update,
  and take out the exception and the CHANGELOG's known issue.

## In progress

- Branch `error-message-style-gallery-ui-tweak` (Next up, 1): built as picked, gate green, not
  merged. With `rx-ui`'s branch `style-gallery`: the shared pieces and the gallery.
- Not tried on it: an iPhone, the desktop app, and a real card in Import.
- Not tried in 0.20.0: a NAS that stops answering (a frozen mounted drive was), the
  desktop app's window with a drive gone, a Mac, and a rename made on the NAS or another
  computer, which photoRx sees at its next look, not at once.
- Not tried in 0.19.2: an import from your real card.
- Not tried in 0.19.1: the desktop app's real folder dialog opening in the library.
- Not tried in 0.19.0: a mask's name with an iPhone's keyboard up, the New
  token key, and the desktop editor's opened bottom bar with masks or Raw open.

## Next up

Before 0.21.0 goes out, in this order, each on its own branch from `main`:

1. `error-message-style-gallery-ui-tweak`: Settings in groups, each with an icon and a Young
   Serif heading; the app's messages (`docs/options/messages/`); Edit's Export page put in
   order; and the start of the style gallery in `rx-ui` (ROADMAP, the design system). Only
   photoRx changes; glitchRx and scanRx take from the gallery when Phil updates them.
2. `bug-bash`: everything new since 0.20.1, gone through on a phone and a desktop.
3. The release: SPEC section 16, CHANGELOG, `just layers`, Phil's words, `docs/release.md`.

After it, the rest of the design system (ROADMAP).
- Any release: linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").

## Open questions

None.

## Your words for 0.21.0

Phil writes here; they open the release notes on GitHub, above the list of changes
(`docs/release.md`).

