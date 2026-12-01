# Hosting photoRx

photoRx is built for one person, on their own computer and their own
network. Section 1 runs it around the clock as a service on Linux; section
2 is a worked example, Phil's: an LXC container that also runs glitchRx,
with his photography dataset mounted. Both follow glitchRx's own hosting
guide, so the two services are set up the same way and sit side by side
(glitchRx on 7878, photoRx on 7979).

Sharing photoRx with other people is not covered: there are no accounts,
so anyone with the token culls your library as you. A separate server for
testers, holding nothing personal, is planned for later, as for glitchRx.

## 1. As a service on Linux

For photoRx that is always there, on a home server or in a container. The
examples use a user named `artist`; use your own.

**1. Build it** (see the README's Install), for example in `~/photorx`.

**2. Put your photos inside your home folder,** or mount them there. The
export folder picker only reaches folders inside the home folder of the
user running photoRx, and does not follow symlinks out of it. For example:

    ~/media/photography     your library, mounted read-only
    ~/media/photorx         where exports go, writable

Mounting the library read-only adds a second guard on top of photoRx never
changing a photo. The export folder may be inside the library's own
dataset or disk, reached through its own writable mount. Exports then show
up in the library as photos of their own, with decisions of their own,
apart from the originals they were copied from.

**3. Make a token,** readable only by you:

```sh
mkdir -p ~/.config/photorx
printf 'PHOTORX_TOKEN=%s\n' "$(openssl rand -hex 16)" > ~/.config/photorx/env
chmod 600 ~/.config/photorx/env
```

Not on the command line (`--token=...`): every user on the machine can read
a process's arguments with `ps`.

**4. Add a systemd service,** `/etc/systemd/system/photorx.service`:

```ini
[Unit]
Description=photoRx
After=network-online.target
Wants=network-online.target

[Service]
User=artist
EnvironmentFile=/home/artist/.config/photorx/env
ExecStart=/home/artist/photorx/target/release/photorx serve --host 0.0.0.0 --port 7979 --root /home/artist/media/photography
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectSystem=full
MemoryMax=2G

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now photorx
journalctl -u photorx -n 12      # the addresses it listens on (the token stays out of the log)
```

`MemoryMax` has systemd restart the service rather than let the machine run
out of memory. photoRx itself uses little; the most it needs is while it
makes thumbnails, a few photos at a time.

The log also says whether the library's mount is read-only ("both guards
on") and how many photos the first scan found. A large library may hit the
kernel's limit on watched folders; photoRx then says so and rescans every
15 minutes instead. Raise `fs.inotify.max_user_watches` to fix it (on the
host, for a container).

**5. Open it** at `http://SERVER-ADDRESS:7979/?token=YOUR-TOKEN` once on
each device. `cat ~/.config/photorx/env` shows the token. Then, in
Settings, choose the export folder (`~/media/photorx` above).

**Where photoRx keeps its data:** `~/.local/share/photorx`: the database
with every decision, its daily backups, and the thumbnail cache (which can
be deleted at any time). `--data DIR` puts it elsewhere. Back this folder
up with the rest of the machine.

**Updating:**

```sh
cd ~/photorx && git pull --ff-only && just build-all && sudo systemctl restart photorx
```

If a build fails, the old program keeps running until the restart, so
nothing is lost; fix the build (usually a newer Rust) and run the line
again.

**Changing the token:** write a new one into `~/.config/photorx/env` as in
step 3, restart the service, and open the new address on each device.

Reach it on the LAN or over WireGuard only: no port forwarding, no tunnel.

## 2. Phil's container, beside glitchRx

Phil's setup (2026-12-01): the Arch Linux LXC container that already runs
glitchRx (glitchRx's `docs/hosting.md`, section 8), on Proxmox. It clones
photoRx from GitHub, builds it, and runs it as a service for himself over
the LAN and WireGuard. Everything glitchRx needed is already there: the
packages, the user `phil`, the photography mount, and whichever fix for
user ids glitchRx's section 8.3 used, so the container can write to the
glitch folder.

### 2.1 Clone

A private repository needs a deploy key, and **GitHub lets a key be the
deploy key of one repository only**, so glitchRx's key cannot be reused.
Make a second key and give it its own host name, so git knows which key
goes with which repository:

```sh
ssh-keygen -t ed25519 -f ~/.ssh/photorx_deploy -N "" -C "photorx deploy key"
cat >> ~/.ssh/config <<'EOF'

Host github-photorx
    HostName github.com
    User git
    IdentityFile ~/.ssh/photorx_deploy
    IdentitiesOnly yes
EOF
cat ~/.ssh/photorx_deploy.pub
```

Add the printed public key to the repository as a **read-only** deploy key
(Settings, Deploy keys), then:

```sh
git clone git@github-photorx:philcifone/photorx.git ~/photorx
```

Once the repository is public, plain `git clone https://github.com/philcifone/photorx.git`
works too, with no key.

### 2.2 Mounts

On the Proxmox host. The photography dataset is already mounted read-only
for glitchRx (`mp0`), and the glitch folder inside it writable (`mp1`).
photoRx adds one writable mount for its export folder, also inside the
photography dataset:

```sh
sudo mkdir /samizdat/photography/photorx
sudo chown --reference=/samizdat/photography/glitchrx /samizdat/photography/photorx
sudo pct set ID -mp2 /samizdat/photography/photorx,mp=/home/phil/media/photorx
sudo pct reboot ID
```

The container's mounts are then:

    mp0: /samizdat/photography,mp=/home/phil/media/photography,ro=1
    mp1: /samizdat/photography/glitchrx,mp=/home/phil/media/glitch
    mp2: /samizdat/photography/photorx,mp=/home/phil/media/photorx

Proxmox makes the mount points inside the container. `chown --reference`
gives the new folder the glitch folder's owner, which the container can
already write to, whichever way its user ids are mapped.

Inside the library, photoRx sees both folders as ordinary folders,
`glitchrx/` and `photorx/`. `photorx/` fills with your exports, each a photo
of its own: culling a copy there leaves the original, and any other copy of
it, as they were. Export into a subfolder per project to keep them apart.

### 2.3 Build and run

```sh
cd ~/photorx
just build-all
mkdir -p ~/.config/photorx
printf 'PHOTORX_TOKEN=%s\n' "$(openssl rand -hex 16)" > ~/.config/photorx/env
chmod 600 ~/.config/photorx/env
```

`/etc/systemd/system/photorx.service`, section 1's with Phil's names:

```ini
[Unit]
Description=photoRx
After=network-online.target
Wants=network-online.target

[Service]
User=phil
EnvironmentFile=/home/phil/.config/photorx/env
ExecStart=/home/phil/photorx/target/release/photorx serve --host 0.0.0.0 --port 7979 --root /home/phil/media/photography
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectSystem=full
MemoryMax=2G

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload && sudo systemctl enable --now photorx
journalctl -u photorx -n 12
```

The first scan of the whole photography dataset reads every folder and,
in the background, every photo's capture date; thumbnails are made as you
browse. Then open `http://CONTAINER-IP:7979/?token=...` once on each
device, and in Settings set the export folder to `~/media/photorx`.

### 2.4 Updating

```sh
cd ~/photorx && git pull --ff-only && just build-all && sudo systemctl restart photorx
```

### 2.5 Backups

- The export folder is on the photography dataset, snapshotted with it.
- The database, its daily backups and the thumbnail cache live in the
  container, in `~/.local/share/photorx`. Include the container's root in
  snapshots, as for glitchRx's settings.

Checklist:

- [ ] Deploy key for photorx (its own key, its own `Host` in `~/.ssh/config`); clone in `~/photorx`
- [ ] `photography/photorx` made and owned like `glitchrx`; `mp2` added; container rebooted
- [ ] `just build-all`
- [ ] Token file, service enabled, journal shows "both guards on"
- [ ] URL opened once per device; export folder set to `~/media/photorx` in Settings
