# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-29.

## Released

- **0.19.2** (2026-12-29), tagged and pushed, GitHub Release up: quick scans, no
  scans by the clock, imports ahead of scans and listed as they land, the scan
  window behind the arrows, open cards compared again (SPEC 3.4, 9.1). Schema 7.
- **0.19.1** (2026-12-28), tagged and pushed: Import's Change picks a folder in a
  library outside home.
- **0.19.0** (2026-12-28), tagged and pushed, GitHub Release up, alongside glitchRx
  0.13.0, on `rx-ui` 0.13.0 and `glitchrx-core` `v0.13.0`. This and every earlier
  release: `CHANGELOG.md`.
- **Your desktop (prod) runs 0.19.2**, installed with pacman from
  `~/aur/photorx`; the Keep running service runs it. Its first start updated the
  photography database (the copy: `libraries/5/backups/before-schema-7.db`) and
  read all 97,646 folders in 75 seconds.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

- **0.20.0:** your word to merge `release-0.20.0`, push and tag.
- **Toners by eye:** selenium, platinum and cyanotype against real prints.
- **Icons, for now:** film (B&W), a stamp (Print), a flask (Toning), a
  swatch book (Gray Mix), a row of pictures (Looks).
- **The Channel mixer's icon:** a blender for now.
- **On the phone, from the home-screen app:** the crop screen fills the
  screen, with the frame's top handles clear of the status bar and Crop clear
  of the home bar; Draw lines in Perspective lands under the finger.
- **Deploy the site** with `just site-deploy`, once your web server is up.

## Watching

- **RUSTSEC-2026-0724** (`zbus` 5, in the Linux desktop app): let through in
  `.cargo/audit.toml`. At each release and block of work, look for a stable
  `tauri-plugin-single-instance` that takes `zbus` 6.9 or later; then update,
  and take out the exception and the CHANGELOG's known issue.

## In progress

- **0.20.0** is on branch `release-0.20.0`: CHANGELOG, README, site and version done. Left:
  the merge, the push, the trial release build, the tag, then the desktop package.
  Rehearsed on a copy of the desktop's own databases with the real NAS: the first start
  took 2 seconds and lost nothing (122 photos with marks, 10 edits); with the share hidden
  from photoRx the notice came, and it went on by itself.
  Not tried: a NAS that stops answering (a frozen mounted drive was), the desktop app's
  window with a drive gone, a Mac, and a rename made on the NAS or another computer,
  which photoRx sees at its next look, not at once.
- Not tried in 0.19.2: an import from your real card.
- Not tried in 0.19.1: the desktop app's real folder dialog opening in the library.
- Not tried in 0.19.0: a mask's name with an iPhone's keyboard up, the New
  token key, and the desktop editor's opened bottom bar with masks or Raw open.

## Next up

- **0.21.0** (ROADMAP): gradients and flips, toward making cards; starts with a
  brainstorm with Phil.
- Any release: linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").

## Open questions

- None.
