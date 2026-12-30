#!/usr/bin/env python3
"""The mockups' photos, from the demo set (not in the repo: see .gitignore).

    python3 docs/options/layouts/make-photos.py [~/Pictures/phrx-demo copy: site/demo/photos]

Each is the preview its raw carries, made small. One also gets a cutout, by
color, standing in for what the mask tools would draw."""
import io, pathlib, subprocess, sys
from PIL import Image, ImageFilter, ImageOps

here = pathlib.Path(__file__).resolve().parent
src = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else here.parents[2] / 'site/demo/photos'
out = here / 'photos'
out.mkdir(exist_ok=True)
# folder in the mockup -> the files
PICKS = {
    '2022/07 Montana': ['DSCF8129.RAF', 'DSCF8150.RAF', 'DSCF8112.RAF', 'DSCF8171.RAF'],
    '2022/07 Canada': ['DSCF8212.RAF', '_MG_9476.CR2', '_MG_9475.CR2', '_MG_9480.CR2'],
    '2014/11 Birch woods': ['_MG_9752.CR2', '_MG_9877.CR2', '_MG_9766.CR2', '_MG_9956.CR2'],
    '2019/09 Water towers': ['_MG_6136.CR2', '_MG_5912.CR2', '_MG_6100.CR2'],
    '2021/10 Movie cameras': ['DSCF7562.RAF', 'DSCF7604.RAF'],
}

def preview(path):
    for tag in ('-PreviewImage', '-JpgFromRaw'):
        data = subprocess.run(['exiftool', '-b', tag, str(path)], capture_output=True).stdout
        if data:
            turn = subprocess.run(['exiftool', '-n', '-s3', '-IFD0:Orientation', str(path)], capture_output=True, text=True).stdout.strip()
            im = Image.open(io.BytesIO(data))
            exif = im.getexif()
            if turn and 274 not in exif:
                exif[274] = int(turn)
                im.info['exif'] = exif.tobytes()
            return ImageOps.exif_transpose(im).convert('RGB')
    raise SystemExit(f'no preview in {path}')

for folder, names in PICKS.items():
    for name in names:
        im = preview(src / folder / name)
        im.thumbnail((900, 900), Image.LANCZOS)
        stem = name.split('.')[0]
        im.save(out / f'{stem}.webp', quality=78)
        print(stem, im.size)
        if stem == '_MG_9956':  # the yellow maple leaves on the brown ones
            hsv = im.convert('HSV')
            mask = Image.new('L', im.size)
            mask.putdata([255 if 32 <= h <= 62 and s > 105 and v > 120 else 0 for h, s, v in hsv.getdata()])
            for f in (3, 5):
                mask = mask.filter(ImageFilter.MedianFilter(f))
            mask = mask.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.MinFilter(7)).filter(ImageFilter.GaussianBlur(1))
            cut = im.convert('RGBA'); cut.putalpha(mask)
            box = mask.point(lambda v: 255 if v > 100 else 0).getbbox()
            cut.crop(box).save(out / f'{stem}-cut.webp', quality=82)
            print('cutout', cut.crop(box).size)
