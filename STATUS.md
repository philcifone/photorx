# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-31.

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

- **0.21.0, to try on 7980** (branch `layouts`): everything picked in `docs/options/flow/` and
  `flow-2/`, with the changes from trying it. Newest: the Layouts page with more sheet sizes,
  bigger pictures in the strips, and the add tab and the Canvas keys (Crop, magnifier) on a layout's page, a photo held before it is dragged,
  strips that slide away, and a layout's page made like the edit page (the handle, the
  film key, Layers with an Edit mode, LED switches, a check in
  the strip to add photos), and its page's settings behind a Canvas key, in inches or
  centimeters, with None for the background. Then: the film key in the grid and nearly everywhere,
  photos taken off any strip alike, marks on the strip under a photo, the green tab without its
  arrow, and nothing dragged out of reach on a layout. Last: Export's PDF, a page for each photo
  or layout, in an order you set, or a contact sheet; and Export in the green tab's drawer. Newest: a Size in a
  layout's Export, the LED key for every switch, and layouts kept by Forget library and by a merge; `rx-ui` 0.14.0; and a lit "To layout" key while adding photos. Since then: things beside the page, a smaller
  photo card, Size on shapes, Opacity on everything, a card that says when photoRx cannot
  open a file, one edit for a photo, in the library and on every layout, and dupes: Duplicate
  under a photo (Ctrl+D) for a second edit, without copying the file. Newest: a dupe badge of its own on the
  grid, a Dupes filter, Duplicate on the strip's tab and by right click, and Create a dupe in Edit's Export. Merges when Phil says.

## Watching

- **RUSTSEC-2026-0724** (`zbus` 5, in the Linux desktop app): let through in
  `.cargo/audit.toml`. At each release and block of work, look for a stable
  `tauri-plugin-single-instance` that takes `zbus` 6.9 or later; then update,
  and take out the exception and the CHANGELOG's known issue.

## In progress

- **Layout and the strip**, branch `layouts`, green: built as picked in
  `docs/options/strip/`, `flow/` and `flow-2/`; Phil's notes are from a real phone. Left before a
  release: SPEC section 16, CHANGELOG, `just layers`.
- **RAW and JPEG labels** (each file of an unfolded shot says its own format): merged into
  `layouts`, ships with 0.21.0.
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

