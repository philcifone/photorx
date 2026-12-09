# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-09.

## Released

- **0.15.2** (2026-12-09), tagged and pushed. Open a `.phrx` from the
  desktop by double-click (D-86), Save over for any project, camera info
  in JPEG, PNG, TIFF and DNG exports, one **Include location** switch for
  every format, off by default (D-87), the default peek (D-85), rail and
  held-step scroll fixes, the Mac icon.
- Production (the Arch LXC) runs an older version; check the tags before
  assuming what is deployed.

## Waiting on Phil

- **AUR 0.15.2:** when the GitHub Release is up, `just aur 0.15.2`, check
  `~/aur/photorx`, push it; then commit the PKGBUILD as `chore(aur):
  0.15.2`.
- **Dev server on 7979** still runs the build from 2026-12-08. Stop it and
  run `just serve` for 0.15.2.
- **Desktop app:** reinstall (`scripts/install-desktop.sh` or the AUR
  package) for `.phrx` double-click on Linux; on the Mac, `just mac-app`
  and try a double-click with the app closed and open (that code has not
  been compiled yet).
- **A look at the Export sheet** (the Include location switch) on the
  phone and at desktop width: not seen in a browser yet.

## In progress

- Nothing on a branch.

## Next up (no order)

- The black and white group: three tools, brief and options round first
  (ROADMAP).
- Import a shoot or a card (ROADMAP, Later).
- PWA blur on iPhone: a gray band under the status bar to try (ROADMAP,
  Later).
- Several photos in one window, with glitchRx: single-instance plugin
  first (ROADMAP, Later).

## Open questions

- Versioning rule: Phil leaned toward patch for tweaks and small features,
  minor for big features and any format change. Not yet written into
  either CLAUDE.md.
