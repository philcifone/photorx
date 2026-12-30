# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-30.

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

- **0.21.0's options:** `docs/options/layouts/` (six picks) and `docs/options/messages/`
  (six picks), served on port 7995.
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

- **The switch key** (0.21.0): one piece, `SwitchKey`, on the branch `switch-key` in `rx-ui` and
  one of the same name here, both green and drawn exactly as before. This one needs the
  next `rx-ui` tag, and its pin moved, before it merges.
- Not tried in 0.20.0: a NAS that stops answering (a frozen mounted drive was), the
  desktop app's window with a drive gone, a Mac, and a rename made on the NAS or another
  computer, which photoRx sees at its next look, not at once.
- Not tried in 0.19.2: an import from your real card.
- Not tried in 0.19.1: the desktop app's real folder dialog opening in the library.
- Not tried in 0.19.0: a mask's name with an iPhone's keyboard up, the New
  token key, and the desktop editor's opened bottom bar with masks or Raw open.

## Next up

- **0.21.0** (ROADMAP): Layouts, a place to lay out several photos, and one template for
  each kind of message. Brainstormed; brief: `docs/briefs/layouts.md`. Built after Phil's picks.
- Any release: linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").

## Open questions

- None.
