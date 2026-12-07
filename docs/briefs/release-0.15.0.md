# Brief: 0.15.0, CI, releases and the AUR, for both apps

Phil, 2026-12-07: "Then 0.15.0: CI, release and the AUR package, for
photoRx and glitchRx together, plus the shared-crate question (D-9). Also
in 0.15.0: Keep running and Open to other devices (option round C, built
for both apps there)." And: "Keep both PKGBUILDs, the CI workflows and the
release steps the same." Production is photoRx installed from the AUR on
Phil's desktop, used as any user would (the 0.14.0 brief, slice 6).
glitchRx's code is not changed from here; what it needs goes in
`docs/briefs/glitchrx-0.15.md` for its own session.

Options page: `docs/options/2026-12-07-release-0.15.0.html`.

## Size

A big feature, mostly infrastructure: two repositories, a CI service, a
package format kept forever (package and service names are public), and
one new screen section. Slices stand alone and stop for review.

## Problem

Neither app can be installed except by cloning it and running `just`.
Nothing checks a push but Phil's own `just check`, and a release is a tag
with nothing built behind it. The desktop app stops its server when its
window closes, and listens only on this computer, so it cannot be the
house's server.

## Moment of use

- Phil (or anyone on Arch): `yay -S photorx`, then photoRx in the
  launcher; a later `yay -Syu` brings the next release.
- Phil at his desk tags a release and pushes; a few minutes later the
  GitHub Release has its files, and he updates the AUR package with one
  command and a push.
- Phil on the phone, desktop in another room: photoRx answers at the
  desktop's address because Keep running is on, window closed.

## Done looks like

- Every push to either repository runs that repository's gate on GitHub.
- Every `vX.Y.Z` tag makes a GitHub Release: the source tarball, an
  x86_64 Linux tarball of the binaries, and `SHA256SUMS`.
- `photorx` and `glitchrx` on the AUR, built from source, each with its
  desktop app, installed and running on this desktop.
- In the desktop app's Settings: **Keep running** and **Open to other
  devices**, the same in both apps.

## Must keep

- `photorx serve` and `glitchrx serve` work as now; the packages add, never
  replace, the ways to run them.
- No network calls at runtime. Builds may fetch (see below); the apps may
  not.
- The library is never written; the data folder stays where it is
  (`~/.local/share/photorx`), so the installed app finds the data the
  `just install-desktop` build made.
- Never push, tag or deploy for Phil; the AUR push is his.

## Out of scope

- macOS (glitchRx tested a Mac build in its 0.6.1; photoRx's waits),
  Debian, Fedora, Flatpak, AppImage, a container image (ROADMAP, Later).
- A `-bin` AUR package, until the release tarballs have proven themselves
  over a release or two.
- The AUR push from CI (needs an AUR SSH key in GitHub's secrets); by hand
  first, as decided 2026-12-06.
- Moving the old LXC's data (Phil, 2026-12-07: "ignoring prod for both").

## What the packages need (from both repositories)

| | photoRx | glitchRx |
|---|---|---|
| Builds with | cargo and npm (`npm ci`); not `just` | the same |
| Fetches in `prepare()` | crates; `glitchrx-core` from glitchRx's git tag; npm | crates; `rx-raw` from photoRx's git tag; npm |
| Runtime | libjpeg-turbo (turbojpeg), glibc | libjpeg-turbo |
| Desktop app | `photorx-desktop`: webkit2gtk-4.1 | `glitchrx-desktop`: webkit2gtk-4.1 |
| Binaries | `photorx`, `photorx-desktop` | `glitchrx`, `glitchrx-desktop` |

Fetching in `prepare()` is what Arch's Rust and Node package guidelines
ask for (`cargo fetch --locked`, `npm ci`), so `build()` itself runs
offline. `--locked` and the tag pins make the build reproducible.

## Decided (Claude, for Phil's veto)

- **One layout in both repositories:** `.github/workflows/check.yml`,
  `.github/workflows/release.yml`, `packaging/aur/PKGBUILD`,
  `packaging/systemd/<app>.service`, and `just aur` (sets `pkgver` and
  the checksum from the release, writes `.SRCINFO`, copies both into the
  AUR clone at `~/aur/<app>`, prints the push line). The workflows and
  PKGBUILDs differ only in the app's name and its git dependency.
- **Release steps** gain one line in each CLAUDE.md: after the tag's
  release appears, `just aur`, check, push.
- **Ports (Phil, 2026-12-07):** the defaults become **4242** (photoRx)
  and **2323** (glitchRx), so the installed apps and the dev servers
  (7979 and 7980, 7878) never meet on one port (D-15). Development gives
  its port by hand (`just serve`). 2323 is also the usual alternate
  telnet port, which botnets scan on the open internet; it matters only
  if a port is forwarded from outside, which neither app's hosting guide
  does.
- **One cookie per port** (slice 5): browsers keep cookies per host, not
  per port, so the installed app on 4242 and a dev server on 7979 on the
  same desktop would sign each other out (each has its own token). The
  token cookie's name gains the port (`photorx_token_4242`), in both
  apps.
- **The token** for a kept-running server is stable: written once to the
  data folder (`token`, mode 0600), shown in Settings to copy, with a
  New token button. Today the desktop app makes a new one each launch.

## Decided in the options round (Phil, 2026-12-07: "Brief is good. Agree with your recs.")

1. **A**, the shared code keeps its git tag pins; a third `rx`
   repository stays D-9's destination, later.
2. **A**, GitHub's runners in an `archlinux:base-devel` container.
3. **A**, a split package: `photorx` and `photorx-desktop` (and
   `glitchrx`, `glitchrx-desktop`) from one PKGBUILD each.
4. **A**, the two switches at the top of Settings' Other devices, with
   the address, a QR code and the token below.

## Slices

| # | Slice | Repo |
|---|---|---|
| 1 | Move photoRx's `glitchrx-core` pin to v0.8.0 (groups of jams) | photoRx |
| 2 | `check.yml`: the gate on every push and pull request | both |
| 3 | `release.yml`: a GitHub Release on every tag | both |
| 4 | `PKGBUILD`, `just aur`, a clean-chroot build (`extra-x86_64-build`, Phil runs it: sudo) | both |
| 5 | Keep running and Open to other devices | photoRx first, glitchRx copies |
| 6 | First AUR push, installed on this desktop, used as prod | Phil |

glitchRx's half of 2 to 5 is written up in `docs/briefs/glitchrx-0.15.md`
as each slice lands here, for Phil to carry over.

## Reversibility

Hard to undo once published: the AUR package names, the systemd unit
name, the release file names (`photorx-X.Y.Z-x86_64-linux.tar.gz`), and
the stable token's file. Workflows and the screen are easy to change.
