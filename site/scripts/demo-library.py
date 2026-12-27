#!/usr/bin/env python3
"""Make the demo library for the site's screenshots: a small, tidy choice of
Phil's own photos (docs/briefs/site.md, decision 2), copied out of a folder
of his into folders by year and shoot.

    python3 site/scripts/demo-library.py ~/Pictures/phrx-demo site/demo/photos

The photos are not in the repo, only the screenshots of them. The source is
only read. Chosen so that nothing private shows: no faces, license plates or
house numbers, and none has a GPS position. Check the same of any photo added.
One frame of each scene, so nothing is grouped as a burst.
"""

import shutil
import sys
from pathlib import Path


def some(prefix, ext, *numbers):
    return [f'{prefix}{n:04d}.{ext}' for n in numbers]


NIGHT, XMAS, NYC = '2014-10_night_nh', '2017-12-25_night', '2017-4-2_nyc'
YARD, ROCK = '2019-09-20_cars_penn', '2021-10-18_pulpit_rock'
CINEMA, WEST = '2021-10-18_mall_nyc_exhibit', '2022-07-22_montana_canada'

# The folder made, the folder it comes from, and the photos.
SHOOTS = [
    ('2014/10 After dark', NIGHT, some('_MG_', 'dng', 9437, 9464, 9472, 9474, 9481, 9485, 9489, 9495, 9502, 9504, 250, 239)),
    ('2014/10 After dark', NIGHT, some('_MG_', 'CR2', 110)),
    ('2014/11 Birch woods', NIGHT, some('_MG_', 'CR2', 9752, 9761, 9766, 9768, 9789, 9811, 9819, 9877, 9907, 9956)),
    ('2014/11 Birch woods', NIGHT, some('_MG_', 'dng', 1041, 1058, 1073)),
    ('2017/04 Central Park', NYC, some('_MG_', 'CR2', 8630, 8802, 8824)),
    ('2017/12 Concrete', XMAS, some('_MG_', 'CR2', 3953, 3956, 3966, 4043, 4045, 4048, 4050)),
    ('2019/09 Water towers', YARD, some('_MG_', 'CR2', 5872, 5884, 5908, 5912, 5948, 6100, 6128, 6136, 6148, 6164, 6172)),
    ('2021/10 Movie cameras', CINEMA, some('DSCF', 'RAF', 7562, 7565, 7566, 7598, 7604, 7607, 7625, 7629, 7645)),
    ('2021/10 Pulpit Rock', ROCK, some('DSCF', 'RAF', 7790, 7792, 7795, 7842, 7847, 7862, 7876, 7877, 7908, 7909, 7911, 8004)),
    ('2022/07 Montana', WEST, some('DSCF', 'RAF', 8112, 8117, 8121, 8124, 8128, 8129, 8150, 8156, 8171, 8174, 8177)),
    ('2022/07 Canada', WEST, some('DSCF', 'RAF', 8212, 8268)
        + some('_MG_', 'CR2', 9475, 9476, 9477, 9480, 9482, 9484, 9501, 9557, 9624, 9629, 9642, 9657)),
    ('Finished', 'phrx-finals', ['MC1021-2-1-edit.phrx'] + [f'_MG_{n}-edit.phrx' for n in (1036, 1073, 4050, 9436)]),
]


def main(source: Path, out: Path):
    total = 0
    for folder, came_from, names in SHOOTS:
        (out / folder).mkdir(parents=True, exist_ok=True)
        for name in names:
            to = out / folder / name
            if not to.exists():
                shutil.copy2(source / came_from / name, to)
            total += 1
    print(f'{total} photos in {out}')


if __name__ == '__main__':
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(Path(sys.argv[1]).expanduser(), Path(sys.argv[2]))
