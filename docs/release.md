# Releasing photoRx

Read this only at a release. The rules (versions, who merges, pushes and tags) are in
`CLAUDE.md`, "Git".

## The release branch (agent)

On `release-X.Y.Z`, cut from `main`:

1. Write the CHANGELOG section for the version from the merges since the
   last release; update the README and the site where they change. Phil's own
   words, from the foot of `STATUS.md`, open the section as he wrote them: the
   GitHub Release shows that section. Then clear them from STATUS.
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
   Release). If that run fails for a reason outside our code (a mirror or
   GitHub down), the tag stays: `gh run rerun RUN-ID --failed` builds the
   same commit again. If our code is wrong, release X.Y.Z+1.

## The desktop package (Phil)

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
