# Hosting

photoRx is a small web server: run it on the machine that holds your
photos, and open it from any device that can reach that machine. It makes
no outgoing connections, ever.

## The rules

- **Reach it on your own network, or over a VPN** such as WireGuard. Do not
  forward its port to the internet.
- **Use a token** whenever anything but the computer itself can reach it.
  There are no accounts: anyone who can reach the port can use it, and
  through it read folders in the server user's home folder and on connected
  drives, and write exports.
- **Mount the library read-only** if you can. photoRx never changes a
  photo; a read-only mount is a second guard, and photoRx says at startup
  whether it has it.

## A token that lasts

`--token` makes a new one at each start. To keep one across restarts, put
it in a file only you can read:

```sh
mkdir -p ~/.config/photorx
printf 'PHOTORX_TOKEN=%s\n' "$(openssl rand -hex 16)" > ~/.config/photorx/env
chmod 600 ~/.config/photorx/env
```

Not on the command line: every user on the machine can read a program's
arguments.

## As a service

`/etc/systemd/system/photorx.service`, for a user named `artist` (use your
own) with photoRx built in `~/photorx`:

```ini
[Unit]
Description=photoRx
After=network-online.target
Wants=network-online.target

[Service]
User=artist
EnvironmentFile=/home/artist/.config/photorx/env
ExecStart=/home/artist/photorx/target/release/photorx serve --host 0.0.0.0 --port 4242 --root /home/artist/media/photography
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
journalctl -u photorx -n 12      # the addresses it listens on
```

Then open `http://SERVER-ADDRESS:4242/?token=YOUR-TOKEN` once on each
device, and choose the export folder in Settings.

The folder picker reaches the home folder of the user running photoRx, the
library, and connected drives: network shares and disks of their own. To leave
the drives out, put `hide_drives = true` in `config.toml` in the data folder. In
a home folder, the two might be:

    ~/media/photography     the library, mounted read-only
    ~/media/photorx         where exports go, writable

## Its data

photoRx keeps everything it knows in `~/.local/share/photorx` (or wherever
`--data` says): the database with every decision and edit, a daily backup
of it, and the thumbnail cache. The cache can be deleted at any time; it
costs time, not data. Back the rest up with the machine.

## Updating

```sh
cd ~/photorx && git pull --ff-only && just build-all && sudo systemctl restart photorx
```

If a build fails, the old program keeps running. A data folder made by an
older version always opens in a newer one.

## Very large libraries

photoRx watches every folder for changes, and Linux limits how many folders
one user can watch. Past the limit photoRx says so once and carries on;
changes there show up when you open the folder, or at the next quick index,
instead of within seconds. So do changes another computer makes on a network
share. To raise the limit:

```sh
echo fs.inotify.max_user_watches=1048576 | sudo tee /etc/sysctl.d/90-inotify.conf
sudo sysctl --system
```
