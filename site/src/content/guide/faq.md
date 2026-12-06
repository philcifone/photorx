# FAQ

## Does photoRx change my photos?

No. Library files are opened read-only, and nothing in the library is ever
renamed, moved or deleted, sidecars included. Decisions and edits live in
photoRx's own data folder. The only files it ever writes are new exports,
in the folder you choose, and it never overwrites one.

## Do I have to import my photos?

No. photoRx reads your folders as they are, and follows them: new, moved
and deleted photos show up by themselves. A moved or renamed photo keeps
its decisions.

## Does it need the internet?

No. It makes no outgoing connections, ever. Fonts, icons and scripts are
built into the program; there is no analytics and no tracking.

## Can I use it from my phone?

Yes: that is what it is for. Run it with `--host 0.0.0.0 --token` and open
the address it prints on your phone, on the same network or over a VPN.
Add it to the home screen and it opens like an app.

## Does it run on Windows or a Mac?

The server is developed and tested on Linux. The browser side runs
anywhere: a Mac, a Windows PC, an iPad or a phone can all use a photoRx
running on a Linux machine.

## Several people at once?

photoRx has one set of decisions per library, shared by everyone with the
token. It is made for one photographer's library, on any number of that
person's devices.

## Will it read my Lightroom or darktable decisions?

It reads the keywords other apps wrote. Ratings, flags and edits from other
apps are not read: photoRx keeps its own.

## Where are my edits?

In the data folder's database, as a list of steps. Export to get a
finished picture, or a project file to keep the edit with the photo.

## How is it related to glitchRx?

They are sister apps, from the same author, sharing a look and an editor.
[glitchRx](https://glitchrx.app) edits photos with audio effects; photoRx
culls, sorts and develops them. Each opens its own files, and a photo goes
from one to the other as an export.

## Is it finished?

No: photoRx is in early development. Your data folder always opens in a
newer version, but expect changes. [What's new](/docs/whats-new/) lists
every release.
