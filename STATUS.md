# photoRx status

Where things stand, kept current by the agent at the end of every block of
work. Newest first. Synced two-way with the Obsidian vault
(`tech-docs/projects/photoraxia/claude-docs/`): edit it there or here.

Updated 2026-12-28.

## Released

- **0.19.0** (2026-12-28), tagged and pushed, GitHub Release up, alongside glitchRx
  0.13.0, on `rx-ui` 0.13.0 and `glitchrx-core` `v0.13.0`. This and every earlier
  release: `CHANGELOG.md`.
- **Your desktop (prod) runs 0.19.0**, installed with pacman from
  `~/aur/photorx`; the Keep running service runs it.
  `.phrx` files open in photoRx from the file manager.
- The old Arch LXC runs an older version and is retiring.

## Waiting on Phil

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

- Nothing. Not tried in 0.19.0: a mask's name with an iPhone's keyboard up, the New
  token key, and the desktop editor's opened bottom bar with masks or Raw open.

## Next up

- **0.20.0** (ROADMAP): gradients and flips, from the tools already there.
- Any release: linear output from `rx-raw`, for scanRx (ROADMAP, "From scanRx").

## Open questions

- None.

## Release runbook: the release branch (agent)

On `release-X.Y.Z`, cut from `main`:

1. Write the CHANGELOG section for the version from the merges since the
   last release; update the README and the site where they change.
2. If `web/package.json` links `rx-ui` by path, tag `rx-ui` (its
   README) and pin the tag's tarball (`npm install -D
   https://github.com/philcifone/rx-ui/archive/refs/tags/vX.Y.Z.tar.gz`;
   npm refuses a git dependency, and takes a URL one only because
   `web/.npmrc` says `allow-remote=root`); the gate
   warns until then.
3. Bump the version in `Cargo.toml` (every crate takes it from the
   workspace; then `cargo update --workspace --offline`),
   `crates/photorx-desktop/tauri.conf.json`, `web/package.json` and
   `web/package-lock.json` (two places).
4. Move the version's plan from `ROADMAP.md` to
   `docs/archive/build-plans.md`; open items stay under "Left from
   shipped releases".
5. `just check`, commit `chore(release): X.Y.Z`, then `just package-check`
   (it checks what is committed). When Phil asks: merge as
   `Merge branch 'release-X.Y.Z': photoRx X.Y.Z`. Do not tag yet.
6. A tag never moves once pushed, so prove the commit first. Phil, on `main`:

   ```bash
   git push origin main

   # The release build, without publishing: what failed for 0.17.0.
   gh workflow run release.yml --ref main

   # When both runs are done: all ok, or do not tag.
   just release-check

   # It prints these when they are safe.
   git tag -a vX.Y.Z -m "photoRx X.Y.Z"
   git push origin vX.Y.Z
   ```

   Pushing the tag runs `.github/workflows/release.yml` (the GitHub
   Release). If something is wrong after that, release X.Y.Z+1.

## Release runbook: the desktop package (Phil)

After you push a tag and the GitHub Release is up. Nothing goes to the
AUR: new-account registration is closed, so `~/aur/photorx` is a local
package build folder that pacman installs from.

```bash
# Once, ever: if an old ~/.local install exists, remove it (its launcher
# hides the package's). Lists nothing = skip this.
ls ~/.local/bin/photorx-desktop
cd ~/coding/photoraxia
just uninstall-desktop

# Every release.
cd ~/coding/photoraxia

# Update the PKGBUILD and copy it to ~/aur/photorx.
just aur X.Y.Z

cd ~/aur/photorx

# Build and install with pacman.
makepkg -si

# Run the new server under Keep running, then quit and reopen the app.
systemctl --user restart photorx.service

cd ~/coding/photoraxia

# Commit the updated PKGBUILD.
git add packaging/aur/PKGBUILD
git commit -m "chore(aur): X.Y.Z"
```
