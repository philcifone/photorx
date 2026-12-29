# FAQ

## Does photoRx change my photos?

No. Library files are opened read-only, and nothing in the library is ever
renamed, moved or deleted, sidecars included. Decisions and edits live in
photoRx's own data folder. The only files it adds are photos you import from
a card and new exports, each in the folder you choose, and neither ever
overwrites a photo.

## Do I have to import my photos?

Photos already in the library folder, or copied into it by any other
program, are indexed automatically: new, moved and deleted ones show up by
themselves. A moved or renamed photo keeps its decisions.

Photos on a camera's card can be imported: photoRx copies them into the
library. See [Import from a card](/docs/first-cull/#import-from-a-card).

## My drive is unplugged. Are my stars and edits gone?

They are not on that drive, unless you put photoRx's own data folder there: photoRx
keeps them on the computer it runs on, and copies them once a day. The library
stays open, nothing is marked missing, and photoRx carries on once the drive is
connected. If you moved the library to another place, press **Find it**.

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
